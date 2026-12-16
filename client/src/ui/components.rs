//! Components attached to the game's UI entities.
//!
//! Marker components select entities for a system to update; data components
//! carry the per-entity parameters used by animation systems.

use bevy::prelude::*;

use crate::game::UpgradeKind;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum HudText {
    Distance,
    Speed,
    Fare,
    Burn,
    Station,
    PerShovel,
    AutoStoker,
    ShovelHint,
    WaterDetail,
    AirDetail,
    VentDetail,
    KindleDetail,
    Feedback,
    GaugeValue(GaugeKind),
    NetStatus,
    Callsign,
    BoardSummary,
    LeaderName(usize),
    LeaderDistance(usize),
    LeaderSelf,
    UpgradeLevel(UpgradeKind),
    UpgradeCost(UpgradeKind),
    Toast,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GaugeKind {
    Air,
    Coal,
    Boiler,
    Tender,
    Heat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GaugeRole {
    Fill,
    Band,
    Needle,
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

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum ActionButton {
    Water,
    Air,
    Vent,
    Kindle,
}

#[derive(Component)]
pub(super) struct FurnaceFlame {
    pub(super) phase: f32,
    pub(super) speed: f32,
    pub(super) height: f32,
    pub(super) color: Color,
    pub(super) alpha: f32,
}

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
pub(super) struct UpgradeButton(pub(super) UpgradeKind);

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
