//! SpacetimeDB integration.
//!
//! The client simulates the train locally and pushes snapshots through the
//! `sync_engineer` reducer. The `engineer` table doubles as the global rail
//! board, so the same subscription powers the leaderboard and restores a run
//! when the local save is behind the server.

use std::collections::HashMap;
use std::time::Duration;

use bevy::prelude::*;
use bevy_stdb::prelude::*;
use spacetimedb_sdk::Identity;

use crate::game::GameState;
use crate::module_bindings::{
    engineerQueryTableAccess, sync_engineer as SyncEngineerExt, DbConnection, Engineer,
    EngineerTableAccess, EngineerTableAccessor, RemoteModule,
};
use crate::save::{SaveState, DEFAULT_CALLSIGN};

const SYNC_INTERVAL_SECONDS: f32 = 1.0;
pub const LEADERBOARD_ROWS: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SubKey {
    Engineers,
}

pub type StdbConn = StdbConnection<DbConnection>;
pub type StdbSubs = StdbSubscriptions<SubKey, RemoteModule>;
pub type StdbCmds<'w, 's> = StdbCommands<'w, 's, DbConnection, RemoteModule>;

/// Settings taken from the environment and the local save.
#[derive(Clone, Debug)]
pub struct NetConfig {
    pub enabled: bool,
    pub uri: String,
    pub database: String,
    pub token: Option<String>,
}

impl NetConfig {
    pub fn from_env(token: Option<String>) -> Self {
        let enabled = std::env::var("CLEVELAND_STEAMER_OFFLINE")
            .map(|value| value != "1")
            .unwrap_or(true);
        let uri = std::env::var("CLEVELAND_STEAMER_URI")
            .unwrap_or_else(|_| "http://127.0.0.1:3000".to_string());
        let database = std::env::var("CLEVELAND_STEAMER_DB")
            .unwrap_or_else(|_| "cleveland-steamer".to_string());
        Self {
            enabled,
            uri,
            database,
            token,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetStatus {
    /// SpacetimeDB was disabled with `CLEVELAND_STEAMER_OFFLINE=1`.
    Offline,
    /// Connecting or waiting for the subscription.
    Connecting,
    /// A connection attempt failed or dropped; the client will keep retrying
    /// while the game stays fully playable locally.
    Retrying,
    /// Subscribed to the rail board and syncing progress.
    Online,
}

#[derive(Resource, Debug)]
pub struct NetState {
    pub status: NetStatus,
    pub identity: Option<Identity>,
    pub merged: bool,
    pub force_sync: bool,
    sync_timer: Timer,
}

impl NetState {
    fn new(status: NetStatus) -> Self {
        Self {
            status,
            identity: None,
            merged: false,
            force_sync: false,
            sync_timer: Timer::from_seconds(SYNC_INTERVAL_SECONDS, TimerMode::Repeating),
        }
    }

    pub fn syncing(&self) -> bool {
        self.status == NetStatus::Online && self.merged
    }

    pub fn status_label(&self) -> &'static str {
        match self.status {
            NetStatus::Offline => "OFFLINE MODE",
            NetStatus::Connecting => "CONNECTING...",
            NetStatus::Retrying => "SERVER OFFLINE - RETRYING",
            NetStatus::Online if self.merged => "RAIL BOARD ONLINE",
            NetStatus::Online => "SYNCING...",
        }
    }
}

/// All engineers mirrored from the SpacetimeDB `engineer` table.
#[derive(Resource, Default, Debug)]
pub struct RailBoard {
    pub rows: HashMap<Identity, Engineer>,
}

impl RailBoard {
    fn sorted(&self) -> Vec<&Engineer> {
        let mut rows: Vec<&Engineer> = self.rows.values().collect();
        rows.sort_by(|a, b| {
            b.distance
                .total_cmp(&a.distance)
                .then_with(|| a.callsign.cmp(&b.callsign))
        });
        rows
    }

    /// The longest journeys first, capped at `limit`.
    pub fn top(&self, limit: usize) -> Vec<&Engineer> {
        let mut rows = self.sorted();
        rows.truncate(limit);
        rows
    }

    /// Zero-based rank and row for one engineer, if they are on the board.
    pub fn rank_of(&self, identity: &Identity) -> Option<(usize, &Engineer)> {
        let rows = self.sorted();
        rows.iter()
            .position(|row| row.identity == *identity)
            .map(|index| (index, rows[index]))
    }
}

/// Register the SpacetimeDB plugin and systems, unless offline mode is set.
pub fn add_networking(app: &mut App, config: &NetConfig) {
    if !config.enabled {
        info!("SpacetimeDB disabled (CLEVELAND_STEAMER_OFFLINE=1); playing locally");
        app.insert_resource(NetState::new(NetStatus::Offline))
            .insert_resource(RailBoard::default());
        return;
    }

    info!(
        "connecting to SpacetimeDB at {} (database {})",
        config.uri, config.database
    );

    let mut plugin = StdbPlugin::<DbConnection, RemoteModule>::default()
        .with_database_name(config.database.clone())
        .with_uri(config.uri.clone())
        .with_eager_connection()
        .with_background_driver(DbConnection::run_threaded)
        .with_reconnect(StdbReconnectOptions {
            initial_delay: Duration::from_secs(1),
            backoff_factor: 1.5,
            max_delay: Duration::from_secs(10),
            max_attempts: 0,
        })
        .with_subscriptions::<SubKey>()
        .add_table::<EngineerTableAccessor>();

    if let Some(token) = config.token.clone() {
        plugin = plugin.with_token(token);
    }

    app.add_plugins(plugin)
        .insert_resource(NetState::new(NetStatus::Connecting))
        .insert_resource(RailBoard::default())
        .add_systems(
            Update,
            (
                on_connected,
                on_subscription_events,
                on_table_changes,
                on_disconnected,
                on_connection_errors,
                sync_progress,
            )
                .chain(),
        );
}

fn on_connected(
    mut connected: ReadStdbConnectedMessage,
    mut state: ResMut<NetState>,
    mut save: ResMut<SaveState>,
    mut subs: ResMut<StdbSubs>,
    mut cmds: StdbCmds<'_, '_>,
    mut board: ResMut<RailBoard>,
) {
    for message in connected.read() {
        info!(
            "connected to SpacetimeDB as {}",
            message.identity.to_abbreviated_hex()
        );
        state.status = NetStatus::Connecting;
        state.identity = Some(message.identity);
        state.merged = false;
        board.rows.clear();

        if save.token.as_deref() != Some(message.access_token.as_str()) {
            save.token = Some(message.access_token.clone());
            save.dirty = true;
        }
        cmds.set_token(message.access_token.clone());
        subs.subscribe_query(SubKey::Engineers, |q| q.from.engineer());
    }
}

fn on_subscription_events(
    mut applied: ReadStdbSubscriptionAppliedMessage<SubKey>,
    mut errors: ReadStdbSubscriptionErrorMessage<SubKey>,
    conn: Option<Res<StdbConn>>,
    mut state: ResMut<NetState>,
    mut game: ResMut<GameState>,
    mut save: ResMut<SaveState>,
    mut board: ResMut<RailBoard>,
) {
    for message in errors.read() {
        error!("SpacetimeDB subscription failed: {}", message.err);
        state.status = NetStatus::Connecting;
        state.merged = false;
    }

    for message in applied.read() {
        if !message.is(&SubKey::Engineers) {
            continue;
        }
        state.status = NetStatus::Online;
        state.merged = true;
        state.force_sync = true;

        let Some(conn) = conn.as_deref() else {
            continue;
        };
        let Some(identity) = conn.try_identity() else {
            continue;
        };

        if let Some(row) = conn.db().engineer().identity().find(&identity) {
            board.rows.insert(row.identity, row.clone());
            if game.merge_from_server(&row) {
                info!("adopted server progress: {:.0} m", row.distance);
            }
            if save.callsign == DEFAULT_CALLSIGN && row.callsign != DEFAULT_CALLSIGN {
                save.callsign = row.callsign.clone();
            }
        }

        if save.callsign == DEFAULT_CALLSIGN {
            save.callsign = format!("ENG-{}", short_identity(&identity));
        }
        save.dirty = true;
    }
}

fn on_table_changes(mut changes: ReadTableChangeMessage<Engineer>, mut board: ResMut<RailBoard>) {
    for change in changes.read() {
        match change {
            TableChange::Insert { row, .. } | TableChange::Update { new: row, .. } => {
                board.rows.insert(row.identity, row.clone());
            }
            TableChange::Delete { row, .. } => {
                board.rows.remove(&row.identity);
            }
        }
    }
}

fn on_disconnected(
    mut disconnected: ReadStdbDisconnectedMessage,
    mut state: ResMut<NetState>,
    mut board: ResMut<RailBoard>,
) {
    for message in disconnected.read() {
        match &message.result {
            Ok(DisconnectIntent::Requested) => {
                info!("disconnected from SpacetimeDB");
                state.status = NetStatus::Offline;
            }
            Ok(DisconnectIntent::Lost) => {
                warn!("lost SpacetimeDB connection; reconnecting");
                state.status = NetStatus::Retrying;
            }
            Err(err) => {
                warn!("SpacetimeDB connection closed: {err}");
                state.status = NetStatus::Retrying;
            }
        }
        state.merged = false;
        board.rows.clear();
    }
}

fn on_connection_errors(
    mut errors: ReadStdbConnectErrorMessage,
    mut exhausted: ReadStdbReconnectExhaustedMessage,
    mut state: ResMut<NetState>,
) {
    for message in errors.read() {
        debug!("SpacetimeDB connection attempt failed: {}", message.err);
        state.status = NetStatus::Retrying;
        state.merged = false;
    }
    for _ in exhausted.read() {
        warn!("gave up reconnecting to SpacetimeDB");
        state.status = NetStatus::Offline;
        state.merged = false;
    }
}

fn sync_progress(
    time: Res<Time<Real>>,
    game: Res<GameState>,
    mut state: ResMut<NetState>,
    save: Res<SaveState>,
    conn: Option<Res<StdbConn>>,
) {
    state.sync_timer.tick(time.delta());
    if !state.syncing() {
        return;
    }
    let Some(conn) = conn.as_ref() else {
        return;
    };
    if !conn.is_active() {
        return;
    }
    if !state.sync_timer.just_finished() && !state.force_sync {
        return;
    }

    let result = conn.reducers().sync_engineer(
        save.callsign.clone(),
        game.distance,
        game.coal,
        game.fare,
        game.shovels,
        game.shovel_level,
        game.fire_level,
        game.wheel_level,
        game.stoker_level,
        game.conductor_level,
    );

    match result {
        Ok(()) => {
            state.sync_timer.reset();
            state.force_sync = false;
        }
        Err(err) => {
            warn!("could not send sync_engineer: {err}");
        }
    }
}

fn short_identity(identity: &Identity) -> String {
    // SpacetimeDB identities share a fixed leading prefix, so take the next
    // four hex digits to give each engineer a distinct default callsign.
    identity
        .to_abbreviated_hex()
        .to_string()
        .chars()
        .skip(4)
        .take(4)
        .collect::<String>()
        .to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_names_are_short_and_uppercase() {
        let identity =
            Identity::from_hex("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
                .unwrap();
        let short = short_identity(&identity);
        assert_eq!(short, "4567");
        assert_eq!(short, short.to_uppercase());
    }
}
