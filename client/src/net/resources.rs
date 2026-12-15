//! Networking resources shared by the connection systems and the UI.

use std::collections::HashMap;

use bevy::prelude::*;
use spacetimedb_sdk::Identity;

use crate::module_bindings::Engineer;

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
    pub(super) sync_timer: Timer,
}

impl NetState {
    pub(super) fn new(status: NetStatus) -> Self {
        Self {
            status,
            identity: None,
            merged: false,
            force_sync: false,
            sync_timer: Timer::from_seconds(super::SYNC_INTERVAL_SECONDS, TimerMode::Repeating),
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
