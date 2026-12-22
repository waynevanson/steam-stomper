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
    Burn,
    Station,
    PerShovel,
    ShovelHint,
    Feedback,
    GaugeValue(GaugeKind),
    NetStatus,
    Callsign,
    BoardSummary,
    LeaderName(usize),
    LeaderDistance(usize),
    LeaderSelf,
    Toast,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GaugeKind {
    Coal,
    Heat,
    Pressure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GaugeRole {
    /// Vertical fill bar, sized by height percent.
    BarFill,
    /// Horizontal marker on the vertical fill bar, positioned by bottom percent.
    BarNeedle,
    /// Mercury column inside the thermometer, sized by height percent.
    ThermometerFill,
    /// Colour of the thermometer bulb.
    ThermometerBulb,
    /// Rotating pivot for the pressure gauge needle.
    PressureNeedle,
    /// Colour of the pressure gauge needle itself.
    PressureNeedleInk,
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

#[derive(Component)]
pub(super) struct CoalToss {
    pub(super) delay: f32,
    pub(super) start: Vec2,
    pub(super) end: Vec2,
    pub(super) arc: f32,
    pub(super) spin: f32,
}

#[derive(Component)]
pub(super) struct NetStatusDot;

#[derive(Component)]
pub(super) struct StationBarFill;

#[derive(Component)]
pub(super) struct TrackLayer;

#[derive(Component)]
pub(super) struct TrainRoot;

#[derive(Component)]
pub(super) struct Wheel;

#[derive(Component)]
pub(super) struct SmokePuff {
    pub(super) phase: f32,
}

#[derive(Component)]
pub(super) struct Cloud {
    pub(super) base_left: f32,
    pub(super) speed: f32,
}
