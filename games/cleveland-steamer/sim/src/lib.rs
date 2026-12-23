//! The clicker simulation shared by the client and the SpacetimeDB module.
//!
//! Everything here is pure game logic so it can be unit-tested without a
//! window, a renderer, or a SpacetimeDB connection.

use clicker_core::StepConfig;
use serde::{Deserialize, Serialize};

/// Metres between stations. Purely a progress marker on the endless line.
pub const STATION_SPACING: f64 = 1_000.0;

/// Fare earned per metre travelled.
pub const BASE_FARE_PER_METER: f64 = 0.25;

/// Relative energy carried by one unit of coal. Coal units are ten times finer
/// than the original balance, so it takes ten units to match the old unit.
pub const COAL_POTENCY: f64 = 0.1;

/// The firebox hold has been halved so a full load depletes in half the time.
const FIREBOX_HOLD_SCALE: f64 = 0.5;

/// Coal a cold firebox can hold before it is lit; keeps a legacy unlit pile
/// small enough to light on the next shovel.
pub const UNLIT_COAL_MAX: f64 = 4.0 * FIREBOX_HOLD_SCALE / COAL_POTENCY;

/// Coal the lit firebox can hold before it is completely full.
pub const FIREBOX_COAL_CAPACITY: f64 = 12.0 * FIREBOX_HOLD_SCALE / COAL_POTENCY;

/// Coal needed to support an even, full-heat fire.
pub const FIREBOX_EVEN_COAL: f64 = 5.0 * FIREBOX_HOLD_SCALE / COAL_POTENCY;

/// Coal above this level chokes the fire instead of feeding it.
pub const FIREBOX_OVERFEED: f64 = 6.0 * FIREBOX_HOLD_SCALE / COAL_POTENCY;

/// Peak firebox temperature during char burning, in degrees Celsius.
pub const MAX_FIRE_TEMP_C: f64 = 1_300.0;

/// Heat at the end of the heating and drying stage, in degrees Celsius.
pub const KINDLING_HEAT: f64 = 400.0 / MAX_FIRE_TEMP_C;

/// Heat at which the coal reaches char burning, in degrees Celsius.
pub const EVEN_FIRE_HEAT: f64 = 900.0 / MAX_FIRE_TEMP_C;

/// Boiler pressure at which the safety valve lifts, in psi.
pub const SAFETY_VALVE_PRESSURE: f64 = 175.0;

/// Pressure vented from the boiler each time the safety valve lifts, in psi.
pub const SAFETY_VALVE_DROP: f64 = 30.0;

/// Boiler pressure produced per unit of coal burnt cleanly into steam, in psi.
/// Calibrated so a 1,000°C coal fire produces the same pressure as before.
const PRESSURE_PER_COAL: f64 = 45.0 * MAX_FIRE_TEMP_C / 1_000.0 * COAL_POTENCY;

/// Fraction of the boiler pressure the engine uses each second while rolling.
const PRESSURE_USE_RATE: f64 = 0.2;

/// Below this many psi the engine stalls and pressure reads zero.
const STALL_PRESSURE: f64 = 0.01;

/// Largest simulation step accepted from a single frame. A long stall (window
/// drag, suspended laptop) should not teleport the train down the line.
const MAX_TICK_SECONDS: f64 = 0.25;

/// Longest wall-clock gap a lobby catches up in one server call. Longer
/// absences are truncated rather than simulating a long absence all at once.
pub const MAX_CATCHUP_SECONDS: f64 = 300.0;

/// Fraction of steam lost at a completely full firebox.
const OVERFEED_EFFICIENCY_PENALTY: f64 = 0.5;

/// Duration of one coal combustion cycle in the game, in seconds.
pub const COAL_BURN_CYCLE_SECONDS: f64 = 30.0;

/// The source coal table describes a 45-minute cycle; compress it into 30 s.
const COAL_TIME_FACTOR: f64 = 45.0 * 60.0 / COAL_BURN_CYCLE_SECONDS;

const fn table_seconds(minutes: f64) -> f64 {
    minutes * 60.0 / COAL_TIME_FACTOR
}

const HEATING_DRYING_END: f64 = table_seconds(2.0);
const VOLATILES_END: f64 = table_seconds(5.0);
const CHAR_BURNING_END: f64 = table_seconds(20.0);
const BURNING_DOWN_END: f64 = table_seconds(40.0);

const COAL_START_TEMP_C: f64 = 20.0;
const HEATING_DRYING_TEMP_C: f64 = 400.0;
const VOLATILES_TEMP_C: f64 = 900.0;
const CHAR_BURNING_TEMP_C: f64 = 1_300.0;
const BURNING_DOWN_START_TEMP_C: f64 = 1_000.0;
const BURNING_DOWN_TEMP_C: f64 = 600.0;
const COOLING_TEMP_C: f64 = 0.0;

/// How fast an unfuelled firebox cools, matching the cooling-down stage.
const COOLING_RATE_HEAT_PER_SECOND: f64 = (BURNING_DOWN_TEMP_C - COOLING_TEMP_C)
    / (COAL_BURN_CYCLE_SECONDS - BURNING_DOWN_END)
    / MAX_FIRE_TEMP_C;

/// The combustion stage of coal in the furnace during one burn cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoalStage {
    HeatingAndDrying,
    VolatilesBurning,
    CharBurning,
    BurningDown,
    CoolingDown,
}

impl CoalStage {
    /// The stage at a point in the compressed burn cycle.
    pub fn at(elapsed_seconds: f64) -> Self {
        if elapsed_seconds < HEATING_DRYING_END {
            Self::HeatingAndDrying
        } else if elapsed_seconds < VOLATILES_END {
            Self::VolatilesBurning
        } else if elapsed_seconds < CHAR_BURNING_END {
            Self::CharBurning
        } else if elapsed_seconds < BURNING_DOWN_END {
            Self::BurningDown
        } else {
            Self::CoolingDown
        }
    }

    pub fn start_seconds(self) -> f64 {
        match self {
            Self::HeatingAndDrying => 0.0,
            Self::VolatilesBurning => HEATING_DRYING_END,
            Self::CharBurning => VOLATILES_END,
            Self::BurningDown => CHAR_BURNING_END,
            Self::CoolingDown => BURNING_DOWN_END,
        }
    }

    pub fn end_seconds(self) -> f64 {
        match self {
            Self::HeatingAndDrying => HEATING_DRYING_END,
            Self::VolatilesBurning => VOLATILES_END,
            Self::CharBurning => CHAR_BURNING_END,
            Self::BurningDown => BURNING_DOWN_END,
            Self::CoolingDown => COAL_BURN_CYCLE_SECONDS,
        }
    }

    pub fn start_temperature_c(self) -> f64 {
        match self {
            Self::HeatingAndDrying => COAL_START_TEMP_C,
            Self::VolatilesBurning => HEATING_DRYING_TEMP_C,
            Self::CharBurning => VOLATILES_TEMP_C,
            Self::BurningDown => BURNING_DOWN_START_TEMP_C,
            Self::CoolingDown => BURNING_DOWN_TEMP_C,
        }
    }

    pub fn end_temperature_c(self) -> f64 {
        match self {
            Self::HeatingAndDrying => HEATING_DRYING_TEMP_C,
            Self::VolatilesBurning => VOLATILES_TEMP_C,
            Self::CharBurning => CHAR_BURNING_TEMP_C,
            Self::BurningDown => BURNING_DOWN_TEMP_C,
            Self::CoolingDown => COOLING_TEMP_C,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::HeatingAndDrying => "Heating and drying",
            Self::VolatilesBurning => "Volatiles burning",
            Self::CharBurning => "Char burning",
            Self::BurningDown => "Burning down",
            Self::CoolingDown => "Cooling down",
        }
    }
}

/// Approximate coal temperature at a point in the compressed burn cycle.
pub fn coal_temperature_c(elapsed_seconds: f64) -> f64 {
    let elapsed = elapsed_seconds.clamp(0.0, COAL_BURN_CYCLE_SECONDS);
    let stage = CoalStage::at(elapsed);
    let start = stage.start_seconds();
    let end = stage.end_seconds();
    let progress = if end > start {
        ((elapsed - start) / (end - start)).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let start_temp = stage.start_temperature_c();
    let end_temp = stage.end_temperature_c();
    start_temp + (end_temp - start_temp) * progress
}

/// The state of the firebox, derived from its coal and heat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FireStatus {
    Out,
    Dying,
    Choked,
    Kindling,
    Building,
    Even,
}

/// The whole state of one endless run.
#[cfg_attr(feature = "bevy", derive(bevy_ecs::prelude::Resource))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameState {
    /// Unburnt coal sitting in the firebox.
    pub coal: f64,
    /// Firebox heat in `0.0..=1.0`. Zero means the fire is out.
    /// Use [`Self::fire_temperature_c`] to display it in degrees Celsius.
    pub fire_heat: f64,
    /// Seconds elapsed in the current compressed coal burn cycle.
    pub burn_time: f64,
    /// Steam pressure in the boiler, in psi.
    pub steam_pressure: f64,
    /// Total metres travelled. Never resets.
    pub distance: f64,
    /// Fare collected so far.
    pub fare: f64,
    /// Total shovels of coal thrown into the firebox.
    pub shovels: u64,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            coal: 0.0,
            fire_heat: 0.0,
            burn_time: 0.0,
            steam_pressure: 0.0,
            distance: 0.0,
            fare: 0.0,
            shovels: 0,
        }
    }
}

/// What one simulation step did. The fields are asserted by the simulation
/// tests and kept as a small event record for future feedback effects.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct TickOutcome {
    pub coal_burned: f64,
    pub steam_generated: f64,
    pub distance_gained: f64,
    pub fare_gained: f64,
    pub safety_valve_opened: bool,
}

impl GameState {
    /// Coal added to the firebox by one shovel.
    pub fn shovel_amount(&self) -> f64 {
        1.0
    }

    /// Firebox temperature in degrees Celsius.
    pub fn fire_temperature_c(&self) -> f64 {
        heat_to_celsius(self.fire_heat)
    }

    /// Coal consumed by the fire per second at an even fire. Burning ten
    /// smaller units per second matches the old single unit's fire power.
    pub fn burn_rate(&self) -> f64 {
        1.0 / COAL_POTENCY
    }

    /// Nominal metres per unit of coal burnt cleanly at the safety valve
    /// pressure. Boiler pressure scales this baseline into the actual speed.
    pub fn distance_per_coal(&self) -> f64 {
        10.0 * COAL_POTENCY
    }

    /// Fare earned per metre travelled.
    pub fn fare_per_meter(&self) -> f64 {
        BASE_FARE_PER_METER
    }

    /// True while there is any heat left in the firebox.
    pub fn is_lit(&self) -> bool {
        self.fire_heat > 0.0
    }

    /// Alias kept for the UI and old callers: a lit firebox shows flames.
    pub fn is_burning(&self) -> bool {
        self.is_lit()
    }

    /// How cleanly the fire is burning. A choked fire turns less coal into
    /// steam.
    pub fn combustion_efficiency(&self) -> f64 {
        if self.coal <= FIREBOX_OVERFEED {
            1.0
        } else {
            let over = ((self.coal - FIREBOX_OVERFEED)
                / (FIREBOX_COAL_CAPACITY - FIREBOX_OVERFEED))
                .clamp(0.0, 1.0);
            1.0 - OVERFEED_EFFICIENCY_PENALTY * over
        }
    }

    /// The current combustion stage of the coal, once the fire is lit.
    pub fn coal_stage(&self) -> Option<CoalStage> {
        if self.is_lit() && self.coal > 0.0 {
            Some(CoalStage::at(self.burn_time))
        } else {
            None
        }
    }

    pub fn fire_status(&self) -> FireStatus {
        if !self.is_lit() {
            FireStatus::Out
        } else if self.coal <= 0.0 {
            FireStatus::Dying
        } else if self.coal > FIREBOX_OVERFEED {
            FireStatus::Choked
        } else if self.fire_heat < KINDLING_HEAT {
            FireStatus::Kindling
        } else if self.fire_heat < EVEN_FIRE_HEAT {
            FireStatus::Building
        } else {
            FireStatus::Even
        }
    }

    /// Speed in metres per second at the safety valve pressure with an even
    /// fire.
    pub fn cruising_speed(&self) -> f64 {
        self.burn_rate() * self.distance_per_coal()
    }

    /// Speed the boiler pressure drives the train to, in metres per second.
    fn speed_for_pressure(&self, pressure: f64) -> f64 {
        (pressure.max(0.0) / SAFETY_VALVE_PRESSURE) * self.cruising_speed()
    }

    /// Current speed: steam pressure is the driving force, so a cold boiler
    /// with no stored pressure does not move the train even if coal remains.
    pub fn current_speed(&self) -> f64 {
        self.speed_for_pressure(self.steam_pressure)
    }

    /// Steam generated per second at the current fire.
    pub fn steam_rate(&self) -> f64 {
        if self.is_lit() && self.coal > 0.0 {
            self.burn_rate() * self.fire_heat * self.combustion_efficiency()
        } else {
            0.0
        }
    }

    /// Seconds of coal left at the current heat.
    pub fn coal_seconds_left(&self) -> f64 {
        let burn = self.burn_rate() * self.fire_heat;
        if self.is_lit() && burn > 0.0 {
            self.coal / burn
        } else {
            0.0
        }
    }

    /// Coal the current firebox state wants: a small bed before the fire is
    /// lit, an even bed while burning, and a burn-down range when choked.
    pub fn recommended_coal_range(&self) -> (f64, f64) {
        if !self.is_lit() {
            (1.0, UNLIT_COAL_MAX)
        } else if self.coal > FIREBOX_OVERFEED {
            (0.0, FIREBOX_OVERFEED)
        } else {
            (FIREBOX_EVEN_COAL, FIREBOX_OVERFEED)
        }
    }

    /// Desired firebox heat: banked cold when unlit, an even fire once lit.
    pub fn recommended_heat_range(&self) -> (f64, f64) {
        if self.is_lit() {
            (EVEN_FIRE_HEAT, 1.0)
        } else {
            (0.0, KINDLING_HEAT)
        }
    }

    /// Working boiler pressure band. A lit firebox should keep the needle
    /// between one safety-valve vent and the valve limit.
    pub fn recommended_pressure_range(&self) -> (f64, f64) {
        if self.is_lit() {
            (
                SAFETY_VALVE_PRESSURE - SAFETY_VALVE_DROP,
                SAFETY_VALVE_PRESSURE,
            )
        } else {
            (0.0, SAFETY_VALVE_PRESSURE)
        }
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

    /// Shovel coal into the firebox. Adding coal to a cold firebox lights it;
    /// a lit firebox takes coal up to full.
    pub fn shovel(&mut self) -> Result<f64, &'static str> {
        let room = (FIREBOX_COAL_CAPACITY - self.coal).max(0.0);
        if room <= 1e-9 {
            return Err("The firebox is full - let it burn down");
        }
        let added = self.shovel_amount().min(room);
        self.coal += added;
        self.shovels = self.shovels.saturating_add(1);
        if !self.is_lit() {
            self.burn_time = 0.0;
            self.fire_heat = COAL_START_TEMP_C / MAX_FIRE_TEMP_C;
        }
        Ok(added)
    }

    /// Advance the simulation by `dt` seconds.
    ///
    /// Fire heat turns boiler water into steam, raising `steam_pressure`. The
    /// safety valve lifts above [`SAFETY_VALVE_PRESSURE`] and vents
    /// [`SAFETY_VALVE_DROP`] psi. Pressure drives the train and bleeds off as
    /// the engine uses steam, so the boiler can coast after the fire dies.
    pub fn tick(&mut self, dt: f64) -> TickOutcome {
        let dt = dt.clamp(0.0, MAX_TICK_SECONDS);
        if dt <= 0.0 {
            return TickOutcome::default();
        }

        let mut outcome = TickOutcome::default();

        // Old pressure is spent by the engine over the step.
        let decay = 1.0 - PRESSURE_USE_RATE * dt;
        self.steam_pressure = (self.steam_pressure * decay).max(0.0);

        if self.is_lit() {
            if self.coal <= 0.0 {
                self.fire_heat =
                    move_toward(self.fire_heat, 0.0, COOLING_RATE_HEAT_PER_SECOND * dt);
                if self.fire_heat < 1e-9 {
                    self.fire_heat = 0.0;
                    self.burn_time = 0.0;
                }
            } else {
                self.burn_time += dt;
                if self.burn_time >= COAL_BURN_CYCLE_SECONDS {
                    self.burn_time -= COAL_BURN_CYCLE_SECONDS;
                }
                self.fire_heat =
                    (coal_temperature_c(self.burn_time) / MAX_FIRE_TEMP_C).clamp(0.0, 1.0);

                let efficiency = self.combustion_efficiency();
                let wanted = self.burn_rate() * self.fire_heat * dt;
                let coal_burned = self.coal.min(wanted);
                self.coal -= coal_burned;
                if self.coal < 1e-9 {
                    self.coal = 0.0;
                }

                let steam_generated = coal_burned * efficiency;
                self.steam_pressure += steam_generated * PRESSURE_PER_COAL;
                if self.steam_pressure > SAFETY_VALVE_PRESSURE {
                    self.steam_pressure -= SAFETY_VALVE_DROP;
                    outcome.safety_valve_opened = true;
                }
                outcome.coal_burned = coal_burned;
                outcome.steam_generated = steam_generated;
            }
        }

        if self.steam_pressure < STALL_PRESSURE {
            self.steam_pressure = 0.0;
        }

        let distance_gained = self.current_speed() * dt;
        let fare_gained = distance_gained * self.fare_per_meter();
        self.distance += distance_gained;
        self.fare += fare_gained;

        outcome.distance_gained = distance_gained;
        outcome.fare_gained = fare_gained;
        outcome
    }

    /// Advance by wall-clock seconds in fixed substeps, respecting the
    /// per-step clamp in `tick`. Used by the server to catch a lobby up from
    /// its `updated_at` timestamp.
    pub fn advance(&mut self, seconds: f64) {
        let config = StepConfig::new(MAX_TICK_SECONDS, MAX_CATCHUP_SECONDS);
        config.advance(seconds, |step| {
            self.tick(step);
        });
    }

    /// Clamp values that might have been corrupted in a save or sent by a peer.
    pub fn sanitize(&mut self) {
        self.coal = sanitize_non_negative(self.coal);
        self.fire_heat = sanitize_non_negative(self.fire_heat).min(1.0);
        self.burn_time = sanitize_non_negative(self.burn_time).min(COAL_BURN_CYCLE_SECONDS);
        self.steam_pressure = sanitize_non_negative(self.steam_pressure).min(SAFETY_VALVE_PRESSURE);
        if self.fire_heat <= 0.0 {
            self.fire_heat = 0.0;
            self.burn_time = 0.0;
            // Old saves and corrupted rows may hold a huge unlit pile; keep
            // room to shovel so adding coal can light the firebox.
            self.coal = self.coal.min(UNLIT_COAL_MAX);
        } else {
            self.coal = self.coal.min(FIREBOX_COAL_CAPACITY);
        }
        self.distance = sanitize_non_negative(self.distance);
        self.fare = sanitize_non_negative(self.fare);
    }
}

/// Convert a normalised firebox heat value to degrees Celsius.
pub fn heat_to_celsius(heat: f64) -> f64 {
    heat.clamp(0.0, 1.0) * MAX_FIRE_TEMP_C
}

fn move_toward(current: f64, target: f64, max_delta: f64) -> f64 {
    if (target - current).abs() <= max_delta {
        target
    } else if target > current {
        current + max_delta
    } else {
        current - max_delta
    }
}

fn sanitize_non_negative(value: f64) -> f64 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shovelling_adds_coal_and_counts_shovels() {
        let mut game = GameState::default();
        assert_eq!(game.shovel_amount(), 1.0);
        assert_eq!(game.burn_rate(), 10.0);
        assert_eq!(game.distance_per_coal(), 1.0);
        let added = game.shovel().unwrap();
        assert_eq!(added, 1.0);
        assert_eq!(game.coal, 1.0);
        assert_eq!(game.shovels, 1);
    }

    fn tick_for(game: &mut GameState, seconds: f64) -> TickOutcome {
        let mut total = TickOutcome::default();
        let mut remaining = seconds;
        while remaining > 1e-9 {
            let step = remaining.min(MAX_TICK_SECONDS);
            let outcome = game.tick(step);
            total.coal_burned += outcome.coal_burned;
            total.steam_generated += outcome.steam_generated;
            total.distance_gained += outcome.distance_gained;
            total.fare_gained += outcome.fare_gained;
            total.safety_valve_opened |= outcome.safety_valve_opened;
            remaining -= step;
        }
        total
    }

    #[test]
    fn shovelling_coal_lights_the_fire_and_fills_the_firebox() {
        let mut game = GameState::default();
        assert!(!game.is_lit());

        assert_eq!(game.shovel().unwrap(), 1.0);
        assert!(game.is_lit());
        assert!((game.fire_heat - COAL_START_TEMP_C / MAX_FIRE_TEMP_C).abs() < 1e-9);
        assert_eq!(game.burn_time, 0.0);
        assert_eq!(game.coal_stage(), Some(CoalStage::HeatingAndDrying));

        // Once lit, the firebox takes coal up to capacity.
        while game.coal < FIREBOX_COAL_CAPACITY {
            game.shovel().unwrap();
        }
        assert_eq!(game.coal, FIREBOX_COAL_CAPACITY);
        assert!(game.shovel().is_err());

        // Feeding a warm fire does not reset its burn cycle.
        let mut warm = GameState {
            coal: 40.0,
            fire_heat: 0.8,
            burn_time: 5.0,
            ..Default::default()
        };
        assert_eq!(warm.shovel().unwrap(), 1.0);
        assert_eq!(warm.fire_heat, 0.8);
        assert_eq!(warm.burn_time, 5.0);
    }

    #[test]
    fn steam_moves_the_train_and_earns_fare() {
        let burn_time = 5.0;
        let mut game = GameState {
            coal: FIREBOX_OVERFEED,
            burn_time,
            fire_heat: coal_temperature_c(burn_time) / MAX_FIRE_TEMP_C,
            ..Default::default()
        };
        let outcome = tick_for(&mut game, 1.0);
        assert!(outcome.coal_burned > 5.0);
        assert!((outcome.steam_generated - outcome.coal_burned).abs() < 1e-9);
        assert!(game.steam_pressure > 20.0 && game.steam_pressure < SAFETY_VALVE_PRESSURE);
        assert!(outcome.distance_gained > 0.0);
        assert!((outcome.fare_gained - outcome.distance_gained * 0.25).abs() < 1e-9);
        assert!((game.distance - outcome.distance_gained).abs() < 1e-9);
        assert!((game.fare - outcome.fare_gained).abs() < 1e-9);
        assert!((game.coal - (FIREBOX_OVERFEED - outcome.coal_burned)).abs() < 1e-9);
        assert!(game.current_speed() > 0.0);
    }

    #[test]
    fn boiler_pressure_is_the_driving_force() {
        let mut game = GameState::default();
        assert_eq!(game.current_speed(), 0.0);

        game.steam_pressure = SAFETY_VALVE_PRESSURE / 2.0;
        assert!((game.current_speed() - game.cruising_speed() / 2.0).abs() < 1e-9);

        game.steam_pressure = SAFETY_VALVE_PRESSURE;
        assert!((game.current_speed() - game.cruising_speed()).abs() < 1e-9);
    }

    #[test]
    fn fire_heat_raises_steam_pressure() {
        let mut game = GameState::default();
        game.shovel().unwrap();
        assert_eq!(game.steam_pressure, 0.0);

        let outcome = tick_for(&mut game, 0.5);
        assert!(outcome.steam_generated > 0.0);
        assert!(game.steam_pressure > 0.0);
        assert!(game.current_speed() > 0.0);
    }

    #[test]
    fn the_safety_valve_lifts_above_175_psi_and_drops_pressure_by_30() {
        let burn_time = VOLATILES_END + (CHAR_BURNING_END - VOLATILES_END) * 0.8;
        let mut game = GameState {
            coal: FIREBOX_OVERFEED,
            burn_time,
            fire_heat: coal_temperature_c(burn_time) / MAX_FIRE_TEMP_C,
            steam_pressure: SAFETY_VALVE_PRESSURE - 1.0,
            ..Default::default()
        };
        let outcome = game.tick(MAX_TICK_SECONDS);
        assert!(outcome.safety_valve_opened);

        let heat = coal_temperature_c(burn_time + MAX_TICK_SECONDS) / MAX_FIRE_TEMP_C;
        let decayed = (SAFETY_VALVE_PRESSURE - 1.0) * (1.0 - PRESSURE_USE_RATE * MAX_TICK_SECONDS);
        let raised = decayed + MAX_TICK_SECONDS * heat * game.burn_rate() * PRESSURE_PER_COAL;
        let expected = raised - SAFETY_VALVE_DROP;
        assert!((game.steam_pressure - expected).abs() < 1e-9);
        assert!(game.steam_pressure < SAFETY_VALVE_PRESSURE);
        assert!(game.steam_pressure >= SAFETY_VALVE_PRESSURE - SAFETY_VALVE_DROP);
    }

    #[test]
    fn pressure_builds_without_lifting_the_safety_valve_below_the_limit() {
        let burn_time = 5.0;
        let mut game = GameState {
            coal: FIREBOX_OVERFEED,
            burn_time,
            fire_heat: coal_temperature_c(burn_time) / MAX_FIRE_TEMP_C,
            steam_pressure: 100.0,
            ..Default::default()
        };
        let outcome = game.tick(MAX_TICK_SECONDS);
        assert!(!outcome.safety_valve_opened);
        assert!(game.steam_pressure > 100.0);
        assert!(game.steam_pressure < SAFETY_VALVE_PRESSURE);
    }

    #[test]
    fn an_even_fire_builds_enough_pressure_to_lift_the_safety_valve() {
        let mut game = GameState {
            coal: FIREBOX_EVEN_COAL,
            burn_time: VOLATILES_END,
            fire_heat: coal_temperature_c(VOLATILES_END) / MAX_FIRE_TEMP_C,
            ..Default::default()
        };
        let mut lifted = false;
        for _ in 0..60 {
            // Keep the even coal bed stoked while the boiler comes up to pressure.
            game.coal = FIREBOX_EVEN_COAL;
            if game.tick(MAX_TICK_SECONDS).safety_valve_opened {
                lifted = true;
                break;
            }
        }
        assert!(lifted, "an even fire should reach the safety valve limit");
        assert!(game.steam_pressure <= SAFETY_VALVE_PRESSURE);
        assert!(game.steam_pressure >= SAFETY_VALVE_PRESSURE - SAFETY_VALVE_DROP - 1e-9);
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
    fn distance_stays_when_the_fire_dies() {
        let mut game = GameState {
            coal: 2.5,
            fire_heat: 1.0,
            distance: 480.0,
            fare: 120.0,
            ..Default::default()
        };
        tick_for(&mut game, 60.0);
        assert_eq!(game.coal, 0.0);
        assert_eq!(game.fire_heat, 0.0);
        assert_eq!(game.steam_pressure, 0.0);
        assert_eq!(game.current_speed(), 0.0);

        // The stored boiler pressure let the train coast before it stopped,
        // but a stopped train must keep the distance it already travelled.
        let stopped_at = game.distance;
        assert!(stopped_at > 480.0);
        tick_for(&mut game, 10.0);
        assert_eq!(game.distance, stopped_at);
    }

    #[test]
    fn the_fire_only_burns_coal_that_is_in_the_firebox() {
        let burn_time = 5.0;
        let mut game = GameState {
            coal: 0.25,
            burn_time,
            fire_heat: coal_temperature_c(burn_time) / MAX_FIRE_TEMP_C,
            ..Default::default()
        };
        let outcome = tick_for(&mut game, 1.0);
        assert!((outcome.coal_burned - 0.25).abs() < 1e-9);
        assert_eq!(game.coal, 0.0);
        assert!((outcome.steam_generated - 0.25).abs() < 1e-9);
        assert!(outcome.distance_gained > 0.0);
        assert!(game.distance > 0.0);
    }

    #[test]
    fn long_frames_are_clamped_so_the_train_cannot_teleport() {
        let mut game = GameState {
            coal: FIREBOX_OVERFEED,
            fire_heat: 1.0,
            ..Default::default()
        };
        let mut expected = game.clone();
        game.tick(60.0);
        expected.tick(MAX_TICK_SECONDS);
        assert_eq!(game, expected);
        let heat = coal_temperature_c(MAX_TICK_SECONDS) / MAX_FIRE_TEMP_C;
        let burned = MAX_TICK_SECONDS * heat * game.burn_rate();
        assert!((game.coal - (FIREBOX_OVERFEED - burned)).abs() < 1e-9);
    }

    #[test]
    fn advance_catches_up_in_substeps() {
        let mut advanced = GameState {
            coal: FIREBOX_OVERFEED,
            fire_heat: 1.0,
            ..Default::default()
        };
        let mut stepped = advanced.clone();
        for _ in 0..4 {
            stepped.tick(MAX_TICK_SECONDS);
        }
        advanced.advance(1.0);
        assert_eq!(advanced, stepped);

        // A very long absence is capped, so extra time has no effect.
        let mut capped = GameState {
            coal: FIREBOX_COAL_CAPACITY,
            fire_heat: 1.0,
            ..Default::default()
        };
        capped.advance(MAX_CATCHUP_SECONDS + 60.0);
        let mut cut_off = GameState {
            coal: FIREBOX_COAL_CAPACITY,
            fire_heat: 1.0,
            ..Default::default()
        };
        cut_off.advance(MAX_CATCHUP_SECONDS);
        assert_eq!(capped, cut_off);
    }

    #[test]
    fn coal_moves_through_the_fire_stages_and_overfeeding_chokes_it() {
        let mut game = GameState::default();
        game.shovel().unwrap();
        assert_eq!(game.fire_status(), FireStatus::Kindling);
        assert_eq!(game.coal_stage(), Some(CoalStage::HeatingAndDrying));

        game.coal = FIREBOX_EVEN_COAL;
        game.burn_time = HEATING_DRYING_END + 0.1;
        game.fire_heat = coal_temperature_c(game.burn_time) / MAX_FIRE_TEMP_C;
        assert_eq!(game.coal_stage(), Some(CoalStage::VolatilesBurning));
        assert_eq!(game.fire_status(), FireStatus::Building);

        game.burn_time = VOLATILES_END + 0.1;
        game.fire_heat = coal_temperature_c(game.burn_time) / MAX_FIRE_TEMP_C;
        assert_eq!(game.coal_stage(), Some(CoalStage::CharBurning));
        assert_eq!(game.fire_status(), FireStatus::Even);

        game.coal = FIREBOX_OVERFEED + (FIREBOX_COAL_CAPACITY - FIREBOX_OVERFEED) / 2.0;
        assert_eq!(game.fire_status(), FireStatus::Choked);
        assert!(game.combustion_efficiency() < 1.0);
    }

    #[test]
    fn coal_burn_cycle_matches_the_scaled_stage_table() {
        assert_eq!(COAL_BURN_CYCLE_SECONDS, 30.0);
        assert!((HEATING_DRYING_END - 4.0 / 3.0).abs() < 1e-9);
        assert!((VOLATILES_END - 10.0 / 3.0).abs() < 1e-9);
        assert!((CHAR_BURNING_END - 40.0 / 3.0).abs() < 1e-9);
        assert!((BURNING_DOWN_END - 80.0 / 3.0).abs() < 1e-9);

        assert_eq!(CoalStage::at(0.0), CoalStage::HeatingAndDrying);
        assert_eq!(
            CoalStage::at(HEATING_DRYING_END),
            CoalStage::VolatilesBurning
        );
        assert_eq!(CoalStage::at(VOLATILES_END), CoalStage::CharBurning);
        assert_eq!(CoalStage::at(CHAR_BURNING_END), CoalStage::BurningDown);
        assert_eq!(CoalStage::at(BURNING_DOWN_END), CoalStage::CoolingDown);

        assert!((coal_temperature_c(0.0) - 20.0).abs() < 1e-9);
        assert!((coal_temperature_c(HEATING_DRYING_END) - 400.0).abs() < 1e-9);
        assert!((coal_temperature_c(VOLATILES_END) - 900.0).abs() < 1e-9);
        let char_mid = (VOLATILES_END + CHAR_BURNING_END) * 0.5;
        assert!((coal_temperature_c(char_mid) - 1_100.0).abs() < 1e-9);
        assert!((coal_temperature_c(CHAR_BURNING_END) - 1_000.0).abs() < 1e-9);
        assert!((coal_temperature_c(BURNING_DOWN_END) - 600.0).abs() < 1e-9);
        assert!((coal_temperature_c(COAL_BURN_CYCLE_SECONDS) - 0.0).abs() < 1e-9);
    }

    #[test]
    fn a_fed_fire_wraps_after_the_30_second_cycle() {
        let mut game = GameState {
            coal: FIREBOX_COAL_CAPACITY,
            fire_heat: COAL_START_TEMP_C / MAX_FIRE_TEMP_C,
            ..Default::default()
        };
        let mut elapsed = 0.0;
        while elapsed + MAX_TICK_SECONDS <= COAL_BURN_CYCLE_SECONDS {
            game.coal = FIREBOX_COAL_CAPACITY;
            game.tick(MAX_TICK_SECONDS);
            elapsed += MAX_TICK_SECONDS;
        }
        assert!((game.burn_time - 0.0).abs() < 1e-9);
        assert!((game.fire_heat - COAL_START_TEMP_C / MAX_FIRE_TEMP_C).abs() < 1e-9);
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
    fn recommended_ranges_follow_the_firebox_state() {
        let mut game = GameState::default();
        assert_eq!(game.recommended_coal_range(), (1.0, UNLIT_COAL_MAX));
        assert_eq!(game.recommended_heat_range(), (0.0, KINDLING_HEAT));
        assert_eq!(
            game.recommended_pressure_range(),
            (0.0, SAFETY_VALVE_PRESSURE)
        );

        game.coal = FIREBOX_EVEN_COAL;
        game.fire_heat = 1.0;
        assert_eq!(
            game.recommended_coal_range(),
            (FIREBOX_EVEN_COAL, FIREBOX_OVERFEED)
        );
        assert_eq!(game.recommended_heat_range(), (EVEN_FIRE_HEAT, 1.0));
        assert_eq!(
            game.recommended_pressure_range(),
            (
                SAFETY_VALVE_PRESSURE - SAFETY_VALVE_DROP,
                SAFETY_VALVE_PRESSURE
            )
        );

        game.coal = FIREBOX_OVERFEED + 2.0;
        assert_eq!(game.recommended_coal_range(), (0.0, FIREBOX_OVERFEED));
    }

    #[test]
    fn fire_heat_is_reported_in_celsius() {
        let mut game = GameState::default();
        assert_eq!(game.fire_temperature_c(), 0.0);

        game.fire_heat = EVEN_FIRE_HEAT;
        assert!((game.fire_temperature_c() - 900.0).abs() < 1e-9);

        game.fire_heat = 1.0;
        assert_eq!(game.fire_temperature_c(), MAX_FIRE_TEMP_C);
        assert_eq!(heat_to_celsius(2.0), MAX_FIRE_TEMP_C);
    }

    #[test]
    fn sanitize_clears_bad_values() {
        let mut game = GameState {
            coal: f64::NAN,
            fire_heat: f64::NAN,
            burn_time: f64::NAN,
            steam_pressure: f64::NAN,
            distance: -4.0,
            fare: f64::INFINITY,
            ..Default::default()
        };
        game.sanitize();
        assert_eq!(game.coal, 0.0);
        assert_eq!(game.fire_heat, 0.0);
        assert_eq!(game.burn_time, 0.0);
        assert_eq!(game.steam_pressure, 0.0);
        assert_eq!(game.distance, 0.0);
        assert_eq!(game.fare, 0.0);

        let mut high = GameState {
            coal: 999.0,
            fire_heat: 2.0,
            burn_time: 99.0,
            steam_pressure: 999.0,
            ..Default::default()
        };
        high.sanitize();
        assert_eq!(high.fire_heat, 1.0);
        assert_eq!(high.burn_time, COAL_BURN_CYCLE_SECONDS);
        assert_eq!(high.coal, FIREBOX_COAL_CAPACITY);
        assert_eq!(high.steam_pressure, SAFETY_VALVE_PRESSURE);
    }
}
