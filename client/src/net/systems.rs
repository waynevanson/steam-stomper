//! Systems that bridge SpacetimeDB messages into Bevy resources.

use bevy::prelude::*;
use bevy_stdb::prelude::*;
use spacetimedb_sdk::Identity;

use crate::game::GameState;
use crate::module_bindings::{
    engineerQueryTableAccess, sync_engineer as SyncEngineerExt, Engineer, EngineerTableAccess,
};
use crate::save::{SaveState, DEFAULT_CALLSIGN};

use super::resources::{NetState, NetStatus, RailBoard};
use super::{StdbCmds, StdbConn, StdbSubs, SubKey};

pub(super) fn on_connected(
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

pub(super) fn on_subscription_events(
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

pub(super) fn on_table_changes(
    mut changes: ReadTableChangeMessage<Engineer>,
    mut board: ResMut<RailBoard>,
) {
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

pub(super) fn on_disconnected(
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

pub(super) fn on_connection_errors(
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

pub(super) fn sync_progress(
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
