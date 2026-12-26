//! Networking resources shared by the connection systems and the UI.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use spacetimedb_sdk::Identity;

use crate::module_bindings::{Lobby, Member};

/// Connection state of the SpacetimeDB client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetStatus {
    /// SpacetimeDB was disabled with `CLEVELAND_STEAMER_OFFLINE=1`.
    Offline,
    /// Connecting or waiting for the subscriptions.
    Connecting,
    /// A connection attempt failed or dropped; the client will keep retrying.
    Retrying,
    /// Subscribed to the lobby tables. The player may or may not be in a lobby.
    Online,
}

/// Connection state and lobby membership for the current client.
#[derive(Resource, Debug)]
pub struct NetState {
    /// Current connection state.
    pub status: NetStatus,
    /// SpacetimeDB identity assigned to this client, once known.
    pub identity: Option<Identity>,
    /// Join code of the lobby the player is in, if any.
    pub current_lobby: Option<String>,
    /// Timer that paces the server lobby tick while in a lobby.
    pub(super) tick_timer: Timer,
}

impl NetState {
    /// Create a connection state in `status` with no identity or lobby.
    pub(super) fn new(status: NetStatus) -> Self {
        Self {
            status,
            identity: None,
            current_lobby: None,
            tick_timer: Timer::from_seconds(super::TICK_INTERVAL_SECONDS, TimerMode::Repeating),
        }
    }

    /// Whether the game is running in local offline mode.
    pub fn is_offline(&self) -> bool {
        self.status == NetStatus::Offline
    }

    /// Whether the player is connected and in a lobby.
    pub fn in_lobby(&self) -> bool {
        self.status == NetStatus::Online && self.current_lobby.is_some()
    }

    /// Whether the simulation should run for the current state.
    pub fn can_play(&self) -> bool {
        self.is_offline() || self.in_lobby()
    }

    /// Whether the depot lobby browser should be shown.
    pub fn show_lobby_browser(&self) -> bool {
        !self.is_offline() && !self.in_lobby()
    }

    /// Display label for the current connection state.
    pub fn status_label(&self) -> &'static str {
        match self.status {
            NetStatus::Offline => "OFFLINE SOLO",
            NetStatus::Connecting => "CONNECTING...",
            NetStatus::Retrying => "SERVER OFFLINE - RETRYING",
            NetStatus::Online => "LOBBY ONLINE",
        }
    }
}

/// Reducer failures collected from SDK callbacks on the network thread and
/// drained on the main thread.
#[derive(Resource, Clone, Default, Debug)]
pub struct ReducerFeedback {
    errors: Arc<Mutex<Vec<String>>>,
}

impl ReducerFeedback {
    /// Record a reducer or connection error for the main thread.
    pub(super) fn push_error(&self, message: String) {
        if let Ok(mut errors) = self.errors.lock() {
            errors.push(message);
        }
    }

    /// Take all collected error messages.
    pub fn drain_errors(&self) -> Vec<String> {
        self.errors
            .lock()
            .map(|mut errors| std::mem::take(&mut *errors))
            .unwrap_or_default()
    }
}

/// All lobbies and member rows mirrored from SpacetimeDB.
#[derive(Resource, Default, Debug)]
pub struct LobbyBoard {
    /// Lobby rows mirrored from `lobby_view`, keyed by join code.
    pub lobbies: HashMap<String, Lobby>,
    /// Member rows mirrored from `member_view`, keyed by identity.
    pub members: HashMap<Identity, Member>,
}

impl LobbyBoard {
    /// Public lobbies furthest down the line first, then by name. Private
    /// lobbies are joined by code and never appear in the depot board.
    pub fn sorted_lobbies(&self) -> Vec<&Lobby> {
        let mut rows: Vec<&Lobby> = self
            .lobbies
            .values()
            .filter(|lobby| lobby.is_public)
            .collect();
        rows.sort_by(|a, b| {
            b.distance
                .total_cmp(&a.distance)
                .then_with(|| a.name.cmp(&b.name))
        });
        rows
    }

    /// Members of one lobby, biggest shovel contribution first.
    pub fn members_of(&self, code: &str) -> Vec<&Member> {
        let mut rows: Vec<&Member> = self
            .members
            .values()
            .filter(|member| member.lobby_code == code)
            .collect();
        rows.sort_by(|a, b| {
            b.shovels
                .cmp(&a.shovels)
                .then_with(|| a.callsign.cmp(&b.callsign))
        });
        rows
    }

    /// Number of members in lobby `code`.
    pub fn member_count(&self, code: &str) -> usize {
        self.members
            .values()
            .filter(|member| member.lobby_code == code)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use spacetimedb_sdk::Timestamp;

    fn lobby(code: &str, distance: f64, is_public: bool) -> Lobby {
        Lobby {
            code: code.to_string(),
            name: code.to_string(),
            host: Identity::from_hex("11".repeat(32)).unwrap(),
            is_public,
            created_at: Timestamp::UNIX_EPOCH,
            updated_at: Timestamp::UNIX_EPOCH,
            distance,
            coal: 0.0,
            fire_heat: 0.0,
            steam_pressure: 0.0,
            fare: 0.0,
            shovels: 0,
        }
    }

    #[test]
    fn only_public_lobbies_are_listed() {
        let mut board = LobbyBoard::default();
        board
            .lobbies
            .insert("PUB1".into(), lobby("PUB1", 100.0, true));
        board
            .lobbies
            .insert("PRIV1".into(), lobby("PRIV1", 500.0, false));

        let codes: Vec<&str> = board
            .sorted_lobbies()
            .into_iter()
            .map(|lobby| lobby.code.as_str())
            .collect();
        assert_eq!(codes, ["PUB1"]);
    }
}
