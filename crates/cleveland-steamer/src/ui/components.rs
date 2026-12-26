//! Components attached to the game's UI entities.
//!
//! Marker components select entities for a system to update; data components
//! carry the per-entity parameters used by animation systems.

use bevy::prelude::*;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum HudText {
    Distance,
    Speed,
    Fare,
    Station,
    ShovelHint,
    GaugeValue(GaugeKind),
    NetStatus,
    Callsign,
    BoardSummary,
    LeaderName(usize),
    LeaderDistance(usize),
    LeaderSelf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GaugeKind {
    Heat,
    Pressure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GaugeRole {
    /// Rotating pivot for a gauge needle.
    Needle,
    /// Colour of a gauge needle itself.
    NeedleInk,
}

#[derive(Component, Clone, Copy)]
pub(super) struct GaugePart {
    pub(super) kind: GaugeKind,
    pub(super) role: GaugeRole,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LobbyField {
    Name,
    Code,
}

#[derive(Component)]
pub(super) struct LobbyPage;

#[derive(Component)]
pub(super) struct GamePage;

#[derive(Component, Clone, Copy)]
pub(super) enum LobbyText {
    Input(LobbyField),
    Status,
    BoardEmpty,
    RowName(usize),
    RowMeta(usize),
    Visibility(bool),
}

#[derive(Component)]
pub(super) struct LobbyRow(pub(super) usize);

#[derive(Component)]
pub(super) struct LeaveLobbyButton;

#[derive(Component, Clone, Copy)]
pub(super) enum LobbyButton {
    Create,
    JoinCode,
    JoinRow(usize),
    Leave,
    Focus(LobbyField),
    Visibility(bool),
}

#[derive(Component)]
pub(super) struct LobbyVisibilityButton(pub(super) bool);

/// Marker for the clickable firebox entry that shovels coal.
#[derive(Component)]
pub(crate) struct FurnaceButton;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OptionsAction {
    Open,
    Close,
}

#[derive(Component)]
pub(super) struct OptionsOverlay;

/// Marks the firebox image node fed by the Eulerian fire simulation.
#[derive(Component)]
pub(super) struct FurnaceFlame;

#[derive(Component)]
pub(super) struct FurnaceGlow;

/// Full-scene overlay that hosts coal blocks flying into the firebox.
#[derive(Component)]
pub(super) struct CoalOverlay;

/// A huge coal block tossed into the firebox on a shovel.
#[derive(Component)]
pub(super) struct CoalChunk {
    /// Scene fractions for the chunk centre at launch.
    pub(super) start: Vec2,
    /// Quadratic Bezier control point for the toss arc.
    pub(super) control: Vec2,
    /// Scene fractions where the chunk drops into the firebox.
    pub(super) end: Vec2,
    /// Logical pixel size of the block.
    pub(super) size: Vec2,
    /// Elapsed seconds since launch.
    pub(super) age: f32,
    /// Total flight time in seconds.
    pub(super) lifetime: f32,
    /// Angular velocity in radians per second.
    pub(super) spin: f32,
    /// Initial rotation in radians.
    pub(super) angle: f32,
}

#[derive(Component)]
pub(super) struct NetStatusDot;

#[derive(Component)]
pub(super) struct StationBarFill;
