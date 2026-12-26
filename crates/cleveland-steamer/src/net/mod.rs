//! SpacetimeDB integration.
//!
//! Lobbies are server-authoritative shared trains. Clients subscribe to the
//! caller-filtered `lobby_view` and `member_view` tables, send intents through
//! reducers, and mirror lobby snapshots into the local
//! [`GameState`](crate::game::GameState) for display and prediction.

mod actions;
mod resources;
mod systems;

use std::time::Duration;

use bevy::prelude::*;
use bevy_stdb::prelude::*;

use crate::module_bindings::{
    DbConnection, LobbyViewTableAccessor, MemberViewTableAccessor, RemoteModule,
};

pub use actions::{create_lobby, join_lobby, leave_lobby, shovel};
pub use resources::{LobbyBoard, NetState, NetStatus, ReducerFeedback};

const TICK_INTERVAL_SECONDS: f32 = 1.0;
/// Number of crew rows shown on the lobby leaderboard.
pub const LEADERBOARD_ROWS: usize = 8;

/// Subscription identifiers for the lobby tables.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SubKey {
    /// Subscription key for `lobby_view`.
    Lobbies,
    /// Subscription key for `member_view`.
    Members,
}

/// SpacetimeDB connection resource for the generated remote module.
pub type StdbConn = StdbConnection<DbConnection>;
/// Subscription tracker keyed by [`SubKey`].
pub type StdbSubs = StdbSubscriptions<SubKey, RemoteModule>;
/// System commands for managing SpacetimeDB subscriptions.
pub type StdbCmds<'w, 's> = StdbCommands<'w, 's, DbConnection, RemoteModule>;

/// Settings taken from the environment and the local save.
#[derive(Clone, Debug)]
pub struct NetConfig {
    /// Whether networking is enabled; offline mode sets this to false.
    pub enabled: bool,
    /// SpacetimeDB server URI.
    pub uri: String,
    /// Database name to connect to.
    pub database: String,
    /// Saved SpacetimeDB access token, if any.
    pub token: Option<String>,
}

impl NetConfig {
    /// Read networking settings from the environment, using `token` as the
    /// saved access token.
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

/// Register the SpacetimeDB plugin and systems, unless offline mode is set.
pub fn add_networking(app: &mut App, config: &NetConfig) {
    app.init_resource::<ReducerFeedback>();

    if !config.enabled {
        info!("SpacetimeDB disabled (CLEVELAND_STEAMER_OFFLINE=1); playing locally");
        app.insert_resource(NetState::new(NetStatus::Offline))
            .insert_resource(LobbyBoard::default());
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
        .add_table::<LobbyViewTableAccessor>()
        .add_table::<MemberViewTableAccessor>();

    if let Some(token) = config.token.clone() {
        plugin = plugin.with_token(token);
    }

    app.add_plugins(plugin)
        .insert_resource(NetState::new(NetStatus::Connecting))
        .insert_resource(LobbyBoard::default())
        .add_systems(
            Update,
            (
                systems::on_connected,
                systems::on_subscription_events,
                systems::on_lobby_changes,
                systems::on_member_changes,
                systems::on_disconnected,
                systems::on_connection_errors,
                systems::tick_lobby,
            )
                .chain(),
        );
}
