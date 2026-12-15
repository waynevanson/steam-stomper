//! SpacetimeDB integration.
//!
//! The client simulates the train locally and pushes snapshots through the
//! `sync_engineer` reducer. The `engineer` table doubles as the global rail
//! board, so the same subscription powers the leaderboard and restores a run
//! when the local save is behind the server.
//!
//! The module is split by ECS role: [`resources`] holds connection and rail
//! board state, while [`systems`] turns SpacetimeDB messages into resource
//! updates and pushes progress snapshots.

mod resources;
mod systems;

use std::time::Duration;

use bevy::prelude::*;
use bevy_stdb::prelude::*;

use crate::module_bindings::{DbConnection, EngineerTableAccessor, RemoteModule};

pub use resources::{NetState, NetStatus, RailBoard};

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
                systems::on_connected,
                systems::on_subscription_events,
                systems::on_table_changes,
                systems::on_disconnected,
                systems::on_connection_errors,
                systems::sync_progress,
            )
                .chain(),
        );
}
