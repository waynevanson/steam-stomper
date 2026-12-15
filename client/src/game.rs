//! The clicker simulation.
//!
//! Everything here is pure game logic so it can be unit-tested without a
//! window, a renderer, or a SpacetimeDB connection.

use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};

use crate::module_bindings::Engineer;

/// Metres between stations. Purely a progress marker on the endless line.
pub const STATION_SPACING: f64 = 1_000.0;

/// Base fare earned per metre travelled, before the conductor bonus.
pub const BASE_FARE_PER_METER: f64 = 0.25;

/// Largest simulation step accepted from a single frame. A long stall (window
/// drag, suspended laptop) should not teleport the train down the line.
const MAX_TICK_SECONDS: f64 = 0.25;

/// The five endlessly repeatable upgrades.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UpgradeKind {
    Shovel,
    Fire,
    Wheels,
    Stoker,
    Conductor,
}

pub const ALL_UPGRADES: [UpgradeKind; 5] = [
    UpgradeKind::Shovel,
    UpgradeKind::Fire,
    UpgradeKind::Wheels,
    UpgradeKind::Stoker,
    UpgradeKind::Conductor,
];

impl UpgradeKind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Shovel => "Bigger Shovel",
            Self::Fire => "Hotter Fire",
            Self::Wheels => "Greased Wheels",
            Self::Stoker => "Mechanical Stoker",
            Self::Conductor => "Fare Conductor",
        }
    }

    pub const fn blurb(self) -> &'static str {
        match self {
            Self::Shovel => "+25% coal per shovel",
            Self::Fire => "+20% coal burnt per second",
            Self::Wheels => "+30% distance per coal",
            Self::Stoker => "+25% automatic shovelling per second",
            Self::Conductor => "+30% fare per metre",
        }
    }

    pub const fn base_cost(self) -> f64 {
        match self {
            Self::Shovel => 25.0,
            Self::Fire => 40.0,
            Self::Wheels => 60.0,
            Self::Stoker => 100.0,
            Self::Conductor => 140.0,
        }
    }

    pub const fn cost_growth(self) -> f64 {
        match self {
            Self::Shovel => 1.6,
            Self::Fire => 1.68,
            Self::Wheels => 1.72,
            Self::Stoker => 1.66,
            Self::Conductor => 1.7,
        }
    }

    /// Cost in fare for the next level when the current level is `level`.
    pub fn cost(self, level: u32) -> f64 {
        (self.base_cost() * self.cost_growth().powf(level as f64)).floor()
    }
}

/// The whole save-worthy state of one endless run.
#[derive(Resource, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameState {
    /// Unburnt coal sitting in the firebox.
    pub coal: f64,
    /// Total metres travelled. Never resets.
    pub distance: f64,
    /// Fare collected and not yet spent.
    pub fare: f64,
    /// Total shovels of coal thrown into the firebox.
    pub shovels: u64,
    pub shovel_level: u32,
    pub fire_level: u32,
    pub wheel_level: u32,
    pub stoker_level: u32,
    pub conductor_level: u32,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            coal: 0.0,
            distance: 0.0,
            fare: 0.0,
            shovels: 0,
            shovel_level: 0,
            fire_level: 0,
            wheel_level: 0,
            stoker_level: 0,
            conductor_level: 0,
        }
    }
}

/// What one simulation step did. The fields are asserted by the simulation
/// tests and kept as a small event record for future feedback effects.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct TickOutcome {
    pub coal_added: f64,
    pub coal_burned: f64,
    pub distance_gained: f64,
    pub fare_gained: f64,
}

impl GameState {
    /// Coal added to the firebox by one shovel, including upgrades.
    pub fn shovel_amount(&self) -> f64 {
        2.0 * 1.25_f64.powf(self.shovel_level as f64)
    }

    /// Coal consumed by the fire per second while there is coal to burn.
    pub fn burn_rate(&self) -> f64 {
        1.2_f64.powf(self.fire_level as f64)
    }

    /// Metres travelled per coal burnt.
    pub fn distance_per_coal(&self) -> f64 {
        10.0 * 1.3_f64.powf(self.wheel_level as f64)
    }

    /// Coal shovelled automatically per second. Zero until the first stoker
    /// is bought, then each level adds 25% of the previous level's rate.
    pub fn auto_stoker(&self) -> f64 {
        if self.stoker_level == 0 {
            0.0
        } else {
            0.5 * 1.25_f64.powf((self.stoker_level - 1) as f64)
        }
    }

    /// Fare earned per metre travelled.
    pub fn fare_per_meter(&self) -> f64 {
        BASE_FARE_PER_METER * 1.3_f64.powf(self.conductor_level as f64)
    }

    /// Cruising speed in metres per second while the fire is lit.
    pub fn cruising_speed(&self) -> f64 {
        self.burn_rate() * self.distance_per_coal()
    }

    /// Current speed: zero when the firebox is empty.
    pub fn current_speed(&self) -> f64 {
        if self.coal > 0.0 {
            self.cruising_speed()
        } else {
            0.0
        }
    }

    pub fn is_burning(&self) -> bool {
        self.coal > 0.0
    }

    /// Seconds of fire left at the current burn rate.
    pub fn coal_seconds_left(&self) -> f64 {
        self.coal / self.burn_rate()
    }

    /// Whole stations passed so far.
    pub fn stations_passed(&self) -> u64 {
        (self.distance / STATION_SPACING).floor() as u64
    }

    /// Progress towards the next station, in `0.0..1.0`.
    pub fn station_progress(&self) -> f64 {
        (self.distance % STATION_SPACING) / STATION_SPACING
    }

    /// Metres remaining until the next station.
    pub fn metres_to_next_station(&self) -> f64 {
        STATION_SPACING - (self.distance % STATION_SPACING)
    }

    pub fn level(&self, kind: UpgradeKind) -> u32 {
        match kind {
            UpgradeKind::Shovel => self.shovel_level,
            UpgradeKind::Fire => self.fire_level,
            UpgradeKind::Wheels => self.wheel_level,
            UpgradeKind::Stoker => self.stoker_level,
            UpgradeKind::Conductor => self.conductor_level,
        }
    }

    pub fn level_mut(&mut self, kind: UpgradeKind) -> &mut u32 {
        match kind {
            UpgradeKind::Shovel => &mut self.shovel_level,
            UpgradeKind::Fire => &mut self.fire_level,
            UpgradeKind::Wheels => &mut self.wheel_level,
            UpgradeKind::Stoker => &mut self.stoker_level,
            UpgradeKind::Conductor => &mut self.conductor_level,
        }
    }

    pub fn upgrade_cost(&self, kind: UpgradeKind) -> f64 {
        kind.cost(self.level(kind))
    }

    pub fn can_afford(&self, kind: UpgradeKind) -> bool {
        self.fare >= self.upgrade_cost(kind)
    }

    /// Buy one level of an upgrade if the fare covers it.
    pub fn buy_upgrade(&mut self, kind: UpgradeKind) -> bool {
        let cost = self.upgrade_cost(kind);
        if self.fare + 1e-9 < cost {
            return false;
        }
        self.fare -= cost;
        *self.level_mut(kind) += 1;
        true
    }

    /// Shovel coal into the firebox. Returns how much coal was added.
    pub fn shovel(&mut self) -> f64 {
        let added = self.shovel_amount();
        self.coal += added;
        self.shovels = self.shovels.saturating_add(1);
        added
    }

    /// Advance the simulation by `dt` seconds.
    pub fn tick(&mut self, dt: f64) -> TickOutcome {
        let dt = dt.clamp(0.0, MAX_TICK_SECONDS);
        if dt <= 0.0 {
            return TickOutcome::default();
        }

        let coal_added = self.auto_stoker() * dt;
        self.coal += coal_added;

        let wanted = self.burn_rate() * dt;
        let coal_burned = self.coal.min(wanted);
        self.coal -= coal_burned;
        if self.coal < 1e-9 {
            self.coal = 0.0;
        }

        let distance_gained = coal_burned * self.distance_per_coal();
        let fare_gained = distance_gained * self.fare_per_meter();
        self.distance += distance_gained;
        self.fare += fare_gained;

        TickOutcome {
            coal_added,
            coal_burned,
            distance_gained,
            fare_gained,
        }
    }

    /// Build a local run from a SpacetimeDB row.
    pub fn from_engineer(row: &Engineer) -> Self {
        let mut state = Self {
            coal: row.coal,
            distance: row.distance,
            fare: row.fare,
            shovels: row.shovels,
            shovel_level: row.shovel_level,
            fire_level: row.fire_level,
            wheel_level: row.wheel_level,
            stoker_level: row.stoker_level,
            conductor_level: row.conductor_level,
        };
        state.sanitize();
        state
    }

    /// Adopt a server row if it has travelled further than this local run.
    ///
    /// Returns true when the local run was replaced, which means it should be
    /// saved and shown.
    pub fn merge_from_server(&mut self, row: &Engineer) -> bool {
        if row.distance > self.distance + 1e-6 {
            *self = Self::from_engineer(row);
            true
        } else {
            false
        }
    }

    /// Clamp values that might have been corrupted in a save or sent by a peer.
    pub fn sanitize(&mut self) {
        self.coal = sanitize_non_negative(self.coal);
        self.distance = sanitize_non_negative(self.distance);
        self.fare = sanitize_non_negative(self.fare);
        self.shovel_level = self.shovel_level.min(100_000);
        self.fire_level = self.fire_level.min(100_000);
        self.wheel_level = self.wheel_level.min(100_000);
        self.stoker_level = self.stoker_level.min(100_000);
        self.conductor_level = self.conductor_level.min(100_000);
    }
}

fn sanitize_non_negative(value: f64) -> f64 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

const SUFFIXES: [&str; 10] = ["", "K", "M", "B", "T", "Qa", "Qi", "Sx", "Sp", "Oc"];

/// Compact number with K/M/B/... suffixes, used for costs and large scores.
pub fn format_count(value: f64) -> String {
    if !value.is_finite() {
        return "MAX".to_string();
    }
    let value = value.max(0.0);
    if value < 1_000.0 {
        return format!("{value:.0}");
    }

    let mut tier = 0usize;
    let mut scale = 1.0_f64;
    while value >= scale * 1_000.0 && tier < SUFFIXES.len() - 1 {
        scale *= 1_000.0;
        tier += 1;
    }
    let scaled = value / scale;
    if scaled >= 1_000.0 {
        return format!("{value:.2e}");
    }

    format!("{}{}", trim_decimal(scaled, 2), SUFFIXES[tier])
}

/// One-decimal style amounts under 1000, compact suffix above that.
pub fn format_decimal(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return "MAX".to_string();
    }
    let value = value.max(0.0);
    if value < 1_000.0 {
        format!("{value:.decimals$}")
    } else {
        format_count(value)
    }
}

/// Distance with grouped metres below a million, then compact suffixes.
pub fn format_distance(distance: f64) -> String {
    if !distance.is_finite() {
        return "MAX m".to_string();
    }
    let distance = distance.max(0.0);
    if distance < 1_000_000.0 {
        format!("{} m", group_thousands(distance.floor() as u64))
    } else {
        format!("{} m", format_count(distance))
    }
}

/// Group an integer with commas, e.g. `12345` becomes `12,345`.
pub fn group_thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn trim_decimal(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    if !text.contains('.') {
        return text;
    }
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shovelling_adds_coal_and_counts_shovels() {
        let mut game = GameState::default();
        let added = game.shovel();
        assert_eq!(added, 2.0);
        assert_eq!(game.coal, 2.0);
        assert_eq!(game.shovels, 1);
    }

    fn tick_for(game: &mut GameState, seconds: f64) -> TickOutcome {
        let mut total = TickOutcome::default();
        let mut remaining = seconds;
        while remaining > 1e-9 {
            let step = remaining.min(MAX_TICK_SECONDS);
            let outcome = game.tick(step);
            total.coal_added += outcome.coal_added;
            total.coal_burned += outcome.coal_burned;
            total.distance_gained += outcome.distance_gained;
            total.fare_gained += outcome.fare_gained;
            remaining -= step;
        }
        total
    }

    #[test]
    fn burning_coal_moves_the_train_and_earns_fare() {
        let mut game = GameState::default();
        game.shovel();
        let outcome = tick_for(&mut game, 1.0);
        assert!((outcome.coal_burned - 1.0).abs() < 1e-9);
        assert!((outcome.distance_gained - 10.0).abs() < 1e-9);
        assert!((outcome.fare_gained - 2.5).abs() < 1e-9);
        assert!((game.distance - 10.0).abs() < 1e-9);
        assert!((game.fare - 2.5).abs() < 1e-9);
        assert!((game.coal - 1.0).abs() < 1e-9);
    }

    #[test]
    fn a_dead_fire_does_not_move_the_train() {
        let mut game = GameState::default();
        let outcome = game.tick(0.1);
        assert_eq!(outcome.distance_gained, 0.0);
        assert_eq!(game.distance, 0.0);
        assert_eq!(game.fare, 0.0);
        assert_eq!(game.current_speed(), 0.0);
    }

    #[test]
    fn the_fire_only_burns_coal_that_is_in_the_firebox() {
        let mut game = GameState {
            coal: 0.25,
            ..Default::default()
        };
        let outcome = tick_for(&mut game, 1.0);
        assert!((outcome.coal_burned - 0.25).abs() < 1e-9);
        assert_eq!(game.coal, 0.0);
        assert!((game.distance - 2.5).abs() < 1e-9);
    }

    #[test]
    fn long_frames_are_clamped_so_the_train_cannot_teleport() {
        let mut game = GameState {
            coal: 100.0,
            ..Default::default()
        };
        game.tick(60.0);
        assert!((game.coal - (100.0 - 0.25)).abs() < 1e-9);
    }

    #[test]
    fn a_mechanical_stoker_shovels_without_clicks() {
        let mut game = GameState {
            stoker_level: 1,
            ..Default::default()
        };
        assert!((game.auto_stoker() - 0.5).abs() < 1e-9);
        let outcome = tick_for(&mut game, 1.0);
        assert!((outcome.coal_added - 0.5).abs() < 1e-9);
    }

    #[test]
    fn upgrades_cost_escalating_fare_and_apply_their_effect() {
        let mut game = GameState::default();
        assert_eq!(game.upgrade_cost(UpgradeKind::Shovel), 25.0);
        assert!(!game.buy_upgrade(UpgradeKind::Shovel));

        game.fare = 25.0;
        assert!(game.buy_upgrade(UpgradeKind::Shovel));
        assert_eq!(game.shovel_level, 1);
        assert_eq!(game.fare, 0.0);
        assert!((game.shovel_amount() - 2.5).abs() < 1e-9);
        assert_eq!(game.upgrade_cost(UpgradeKind::Shovel), 40.0);
    }

    #[test]
    fn every_upgrade_changes_its_number() {
        let base = GameState::default();
        for kind in ALL_UPGRADES {
            let mut upgraded = base.clone();
            upgraded.fare = upgraded.upgrade_cost(kind);
            assert!(upgraded.buy_upgrade(kind), "{kind:?} should be affordable");
            assert!(
                upgraded.upgrade_cost(kind) > base.upgrade_cost(kind),
                "{kind:?} should get more expensive"
            );
        }
        let mut shovel = base.clone();
        shovel.shovel_level = 3;
        assert!(shovel.shovel_amount() > base.shovel_amount());

        let mut fire = base.clone();
        fire.fire_level = 3;
        assert!(fire.burn_rate() > base.burn_rate());

        let mut wheels = base.clone();
        wheels.wheel_level = 3;
        assert!(wheels.distance_per_coal() > base.distance_per_coal());

        let mut stoker = base.clone();
        stoker.stoker_level = 3;
        assert!(stoker.auto_stoker() > base.auto_stoker());

        let mut conductor = base.clone();
        conductor.conductor_level = 3;
        assert!(conductor.fare_per_meter() > base.fare_per_meter());
    }

    #[test]
    fn stations_are_counted_without_end() {
        let mut game = GameState {
            distance: 999.5,
            ..Default::default()
        };
        assert_eq!(game.stations_passed(), 0);
        assert!((game.metres_to_next_station() - 0.5).abs() < 1e-9);

        game.distance = 1_234.0;
        assert_eq!(game.stations_passed(), 1);
        assert!((game.metres_to_next_station() - 766.0).abs() < 1e-9);
        assert!((game.station_progress() - 0.234).abs() < 1e-9);

        game.distance = 123_456.0;
        assert_eq!(game.stations_passed(), 123);
    }

    #[test]
    fn sanitize_clears_bad_values() {
        let mut game = GameState {
            coal: f64::NAN,
            distance: -4.0,
            fare: f64::INFINITY,
            shovel_level: u32::MAX,
            ..Default::default()
        };
        game.sanitize();
        assert_eq!(game.coal, 0.0);
        assert_eq!(game.distance, 0.0);
        assert_eq!(game.fare, 0.0);
        assert_eq!(game.shovel_level, 100_000);
    }

    #[test]
    fn formatting_is_readable_at_every_scale() {
        assert_eq!(format_count(12.0), "12");
        assert_eq!(format_count(1_500.0), "1.5K");
        assert_eq!(format_count(2_500_000.0), "2.5M");
        assert_eq!(format_count(1.0e15), "1Qa");
        assert_eq!(format_count(1.0e18), "1Qi");
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(999), "999");
        assert_eq!(group_thousands(1_000), "1,000");
        assert_eq!(group_thousands(12_345_678), "12,345,678");
        assert_eq!(format_distance(12_345.6), "12,345 m");
        assert_eq!(format_distance(2_500_000.0), "2.5M m");
        assert_eq!(format_decimal(2.34, 1), "2.3");
        assert_eq!(format_decimal(0.0, 1), "0.0");
    }
}
