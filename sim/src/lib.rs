//! The clicker simulation shared by the client and the SpacetimeDB module.
//!
//! Everything here is pure game logic so it can be unit-tested without a
//! window, a renderer, or a SpacetimeDB connection.

use serde::{Deserialize, Serialize};

/// Metres between stations. Purely a progress marker on the endless line.
pub const STATION_SPACING: f64 = 1_000.0;

/// Base fare earned per metre travelled, before the conductor bonus.
pub const BASE_FARE_PER_METER: f64 = 0.25;

/// Water held by the boiler. One unit of water boils into one unit of steam.
pub const BOILER_CAPACITY: f64 = 20.0;

/// Water carried in the tender reservoir.
pub const TENDER_CAPACITY: f64 = 120.0;

/// Water moved from the tender into the boiler by one fill action.
pub const WATER_TRANSFER: f64 = 5.0;

/// Coal an unlit firebox accepts before the kindling is smothered.
pub const KINDLE_COAL_MAX: f64 = 4.0;

/// Coal the lit firebox can hold before it is completely full.
pub const FIREBOX_COAL_CAPACITY: f64 = 12.0;

/// Coal needed to support an even, full-heat fire.
pub const FIREBOX_EVEN_COAL: f64 = 5.0;

/// Coal above this level chokes the fire instead of feeding it.
pub const FIREBOX_OVERFEED: f64 = 6.0;

/// Heat right after the wool and oily rags catch.
pub const KINDLING_HEAT: f64 = 0.3;

/// Heat at or above which the fire is considered even and fully lit.
pub const EVEN_FIRE_HEAT: f64 = 0.95;

/// Airflow in the firebox, from a closed damper to a wide-open blast.
pub const AIRFLOW_CAPACITY: f64 = 100.0;

/// Airflow added or vented by one damper action.
pub const AIRFLOW_STEP: f64 = 25.0;

/// The neutral damper setting at which an even fire burns at its rated rate.
pub const AIRFLOW_NEUTRAL: f64 = 50.0;

/// The stronger draft recommended for an even coal bed.
pub const AIRFLOW_STRONG: f64 = 75.0;

/// Largest simulation step accepted from a single frame. A long stall (window
/// drag, suspended laptop) should not teleport the train down the line.
const MAX_TICK_SECONDS: f64 = 0.25;

/// Longest wall-clock gap a lobby catches up in one server call. Longer
/// absences are truncated rather than letting an idle stoker run away.
pub const MAX_CATCHUP_SECONDS: f64 = 300.0;

/// How fast the fire climbs toward its target heat, per second.
const HEAT_UP_RATE: f64 = 0.55;

/// How fast the fire cools when starved or choked, per second.
const HEAT_DOWN_RATE: f64 = 0.65;

/// Fraction of heat lost at a completely full firebox.
const OVERFEED_HEAT_PENALTY: f64 = 0.4;

/// Fraction of steam lost at a completely full firebox.
const OVERFEED_EFFICIENCY_PENALTY: f64 = 0.5;

/// Water boiled per coal burnt by a clean, even fire.
const WATER_PER_COAL: f64 = 1.0;

/// Extra coal burnt per second at a fully open damper, as a fraction of the
/// rated rate.
const AIR_BLAST_BURN_BONUS: f64 = 0.6;

/// Fraction of the rated burn left when the firebox is starved of air.
const AIR_STARVED_BURN_FLOOR: f64 = 0.25;

/// Efficiency lost when a fire is starved below its recommended airflow.
const AIR_STARVE_PENALTY: f64 = 0.65;

/// Efficiency lost when a fire is blasted above its recommended airflow.
const AIR_OVERDRAFT_PENALTY: f64 = 0.55;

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
            Self::Wheels => "+30% distance per steam",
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

    /// Stable index used when passing an upgrade to the server reducer.
    pub const fn index(self) -> u8 {
        match self {
            Self::Shovel => 0,
            Self::Fire => 1,
            Self::Wheels => 2,
            Self::Stoker => 3,
            Self::Conductor => 4,
        }
    }

    pub const fn from_index(index: u8) -> Option<Self> {
        Some(match index {
            0 => Self::Shovel,
            1 => Self::Fire,
            2 => Self::Wheels,
            3 => Self::Stoker,
            4 => Self::Conductor,
            _ => return None,
        })
    }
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
    /// Water currently in the boiler, waiting to be turned into steam.
    pub boiler_water: f64,
    /// Water remaining in the tender reservoir.
    pub tender_water: f64,
    /// Firebox heat in `0.0..=1.0`. Zero means the fire is out.
    pub fire_heat: f64,
    /// Airflow through the firebox damper in `0.0..=100.0`.
    pub air: f64,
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
            boiler_water: 0.0,
            tender_water: TENDER_CAPACITY,
            fire_heat: 0.0,
            air: AIRFLOW_NEUTRAL,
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
    pub water_used: f64,
    pub distance_gained: f64,
    pub fare_gained: f64,
}

impl GameState {
    /// Coal added to the firebox by one shovel, including upgrades.
    pub fn shovel_amount(&self) -> f64 {
        2.0 * 1.25_f64.powf(self.shovel_level as f64)
    }

    /// Coal consumed by the fire per second at an even fire with neutral air.
    pub fn burn_rate(&self) -> f64 {
        1.2_f64.powf(self.fire_level as f64)
    }

    /// How hard the current airflow drives the fire. A closed damper starves
    /// the bed, a neutral damper burns at the rated rate, and a wide-open
    /// damper blasts through coal faster.
    pub fn air_burn_factor(&self) -> f64 {
        let air = self.air.clamp(0.0, AIRFLOW_CAPACITY);
        if air <= AIRFLOW_NEUTRAL {
            AIR_STARVED_BURN_FLOOR + (1.0 - AIR_STARVED_BURN_FLOOR) * (air / AIRFLOW_NEUTRAL)
        } else {
            let open = (air - AIRFLOW_NEUTRAL) / (AIRFLOW_CAPACITY - AIRFLOW_NEUTRAL);
            1.0 + AIR_BLAST_BURN_BONUS * open
        }
    }

    /// Coal consumed per second at the current airflow.
    pub fn effective_burn_rate(&self) -> f64 {
        self.burn_rate() * self.air_burn_factor()
    }

    /// The damper setting that burns the current coal bed cleanly. A small
    /// bed wants a gentle draft, an even bed a strong one, and a choked bed the
    /// full blast to burn the excess coal down.
    pub fn recommended_air_range(&self) -> (f64, f64) {
        if self.is_lit() && self.coal > FIREBOX_OVERFEED {
            (AIRFLOW_STRONG, AIRFLOW_CAPACITY)
        } else if self.is_lit() && self.coal >= FIREBOX_EVEN_COAL {
            (AIRFLOW_NEUTRAL, AIRFLOW_STRONG)
        } else {
            (AIRFLOW_STEP, AIRFLOW_NEUTRAL)
        }
    }

    /// How much of the coal's heat is lost to bad draft: starved fires burn
    /// incompletely, while a blast above the recommended range sends heat up
    /// the stack.
    pub fn air_efficiency(&self) -> f64 {
        let (min, max) = self.recommended_air_range();
        let air = self.air.clamp(0.0, AIRFLOW_CAPACITY);
        if air < min - 1e-9 {
            let span = min.max(1e-9);
            1.0 - AIR_STARVE_PENALTY * ((min - air) / span).clamp(0.0, 1.0)
        } else if air > max + 1e-9 {
            let span = (AIRFLOW_CAPACITY - max).max(1e-9);
            1.0 - AIR_OVERDRAFT_PENALTY * ((air - max) / span).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Heat support from the available air. With the damper fully closed the
    /// fire is smothered; at the neutral setting and above it can reach its
    /// full heat target.
    fn air_heat_factor(&self) -> f64 {
        (self.air.clamp(0.0, AIRFLOW_CAPACITY) / AIRFLOW_NEUTRAL).clamp(0.0, 1.0)
    }

    /// Metres travelled per unit of water turned into steam.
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

    /// True while there is any heat left in the firebox.
    pub fn is_lit(&self) -> bool {
        self.fire_heat > 0.0
    }

    /// Alias kept for the UI and old callers: a lit firebox shows flames.
    pub fn is_burning(&self) -> bool {
        self.is_lit()
    }

    /// How cleanly the fire is burning. A choked fire turns less coal into
    /// steam, and a damper outside its recommended range wastes heat as well
    /// as slowing the engine.
    pub fn combustion_efficiency(&self) -> f64 {
        let coal_efficiency = if self.coal <= FIREBOX_OVERFEED {
            1.0
        } else {
            let over = ((self.coal - FIREBOX_OVERFEED)
                / (FIREBOX_COAL_CAPACITY - FIREBOX_OVERFEED))
                .clamp(0.0, 1.0);
            1.0 - OVERFEED_EFFICIENCY_PENALTY * over
        };
        coal_efficiency * self.air_efficiency()
    }

    /// The heat the fire is trying to reach with its current coal bed.
    /// Kindling carries a small fire; more coal builds it to an even fire.
    fn fire_heat_target(&self) -> f64 {
        let coal_target = if self.coal <= 0.0 {
            0.0
        } else if self.coal > FIREBOX_OVERFEED {
            let over = ((self.coal - FIREBOX_OVERFEED)
                / (FIREBOX_COAL_CAPACITY - FIREBOX_OVERFEED))
                .clamp(0.0, 1.0);
            1.0 - OVERFEED_HEAT_PENALTY * over
        } else {
            let bed = (self.coal / FIREBOX_EVEN_COAL).clamp(0.0, 1.0);
            KINDLING_HEAT + (1.0 - KINDLING_HEAT) * bed
        };
        coal_target * self.air_heat_factor()
    }

    pub fn fire_status(&self) -> FireStatus {
        if !self.is_lit() {
            FireStatus::Out
        } else if self.coal <= 0.0 {
            FireStatus::Dying
        } else if self.coal > FIREBOX_OVERFEED {
            FireStatus::Choked
        } else if self.fire_heat < 0.5 {
            FireStatus::Kindling
        } else if self.fire_heat < EVEN_FIRE_HEAT {
            FireStatus::Building
        } else {
            FireStatus::Even
        }
    }

    /// Cruising speed in metres per second at an even fire.
    pub fn cruising_speed(&self) -> f64 {
        self.burn_rate() * self.distance_per_coal()
    }

    /// Current speed: zero without heat, coal, or boiler water.
    pub fn current_speed(&self) -> f64 {
        if self.is_lit() && self.coal > 0.0 && self.boiler_water > 0.0 {
            self.effective_burn_rate()
                * self.fire_heat
                * self.distance_per_coal()
                * self.combustion_efficiency()
        } else {
            0.0
        }
    }

    /// Water turned into steam per second at the current fire and boiler.
    pub fn steam_rate(&self) -> f64 {
        if self.is_lit() && self.coal > 0.0 && self.boiler_water > 0.0 {
            self.effective_burn_rate()
                * self.fire_heat
                * WATER_PER_COAL
                * self.combustion_efficiency()
        } else {
            0.0
        }
    }

    /// Seconds of coal left at the current heat and airflow.
    pub fn coal_seconds_left(&self) -> f64 {
        let burn = self.effective_burn_rate() * self.fire_heat;
        if self.is_lit() && burn > 0.0 {
            self.coal / burn
        } else {
            0.0
        }
    }

    pub fn boiler_fraction(&self) -> f64 {
        (self.boiler_water / BOILER_CAPACITY).clamp(0.0, 1.0)
    }

    pub fn tender_fraction(&self) -> f64 {
        (self.tender_water / TENDER_CAPACITY).clamp(0.0, 1.0)
    }

    /// Coal the current firebox state wants: a small kindling bed before the
    /// fire is lit, an even bed while burning, and a burn-down range when
    /// choked.
    pub fn recommended_coal_range(&self) -> (f64, f64) {
        if !self.is_lit() {
            (1.0, KINDLE_COAL_MAX)
        } else if self.coal > FIREBOX_OVERFEED {
            (0.0, FIREBOX_OVERFEED)
        } else {
            (FIREBOX_EVEN_COAL, FIREBOX_OVERFEED)
        }
    }

    /// Safe boiler level: enough to light or keep steaming without running dry.
    pub fn recommended_boiler_range(&self) -> (f64, f64) {
        if self.is_lit() {
            (BOILER_CAPACITY * 0.5, BOILER_CAPACITY)
        } else {
            (WATER_TRANSFER, BOILER_CAPACITY)
        }
    }

    /// Tender water wanted to top up the boiler from its current level.
    pub fn recommended_tender_range(&self) -> (f64, f64) {
        let needed = (BOILER_CAPACITY - self.boiler_water).max(0.0);
        (needed.min(TENDER_CAPACITY), TENDER_CAPACITY)
    }

    /// Desired firebox heat: banked cold when unlit, an even fire once lit.
    pub fn recommended_heat_range(&self) -> (f64, f64) {
        if self.is_lit() {
            (EVEN_FIRE_HEAT, 1.0)
        } else {
            (0.0, KINDLING_HEAT)
        }
    }

    pub fn can_add_water(&self) -> bool {
        self.boiler_water < BOILER_CAPACITY - 1e-9 && self.tender_water > 1e-9
    }

    pub fn can_add_air(&self) -> bool {
        self.air < AIRFLOW_CAPACITY - 1e-9
    }

    pub fn can_vent_air(&self) -> bool {
        self.air > 1e-9
    }

    pub fn can_kindle(&self) -> bool {
        !self.is_lit()
            && self.boiler_water > 0.0
            && self.coal > 0.0
            && self.coal <= KINDLE_COAL_MAX + 1e-9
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

    /// Shovel coal into the firebox. An unlit firebox only takes a little coal
    /// so the kindling is not smothered; a lit firebox takes coal up to full.
    pub fn shovel(&mut self) -> Result<f64, &'static str> {
        let limit = if self.is_lit() {
            FIREBOX_COAL_CAPACITY
        } else {
            KINDLE_COAL_MAX
        };
        let room = (limit - self.coal).max(0.0);
        if room <= 1e-9 {
            return Err(if self.is_lit() {
                "The firebox is full - let it burn down"
            } else {
                "Too much coal for kindling - light the firebox"
            });
        }
        let added = self.shovel_amount().min(room);
        self.coal += added;
        self.shovels = self.shovels.saturating_add(1);
        Ok(added)
    }

    /// Open the firebox damper to let more air into the fire.
    pub fn add_air(&mut self) -> Result<f64, &'static str> {
        if !self.can_add_air() {
            return Err("The damper is already wide open");
        }
        let amount = AIRFLOW_STEP.min(AIRFLOW_CAPACITY - self.air);
        self.air += amount;
        Ok(amount)
    }

    /// Close the firebox damper to reduce the airflow.
    pub fn vent_air(&mut self) -> Result<f64, &'static str> {
        if !self.can_vent_air() {
            return Err("The damper is already closed");
        }
        let amount = AIRFLOW_STEP.min(self.air);
        self.air -= amount;
        if self.air < 1e-9 {
            self.air = 0.0;
        }
        Ok(amount)
    }

    /// Move water from the tender reservoir into the boiler.
    pub fn add_water(&mut self) -> Result<f64, &'static str> {
        if self.boiler_water >= BOILER_CAPACITY - 1e-9 {
            return Err("The boiler is full");
        }
        if self.tender_water <= 1e-9 {
            return Err("The tender is empty");
        }
        let amount = WATER_TRANSFER
            .min(BOILER_CAPACITY - self.boiler_water)
            .min(self.tender_water);
        self.boiler_water += amount;
        self.tender_water -= amount;
        if self.tender_water < 1e-9 {
            self.tender_water = 0.0;
        }
        Ok(amount)
    }

    /// Add wool and oily rags to a cold firebox and light it. The boiler must
    /// already hold water, and the coal must be just a little so it does not
    /// smother the kindling.
    pub fn kindle(&mut self) -> Result<(), &'static str> {
        if self.is_lit() {
            return Err("The firebox is already lit");
        }
        if self.boiler_water <= 0.0 {
            return Err("Fill the boiler with water first");
        }
        if self.coal <= 0.0 {
            return Err("Add a little coal to the firebox first");
        }
        if self.coal > KINDLE_COAL_MAX + 1e-9 {
            return Err("Too much coal smothers the kindling");
        }
        self.fire_heat = KINDLING_HEAT;
        Ok(())
    }

    /// Advance the simulation by `dt` seconds.
    pub fn tick(&mut self, dt: f64) -> TickOutcome {
        let dt = dt.clamp(0.0, MAX_TICK_SECONDS);
        if dt <= 0.0 || !self.is_lit() {
            return TickOutcome::default();
        }

        // The mechanical stoker feeds a lit fire, but never past an even bed.
        let auto = self.auto_stoker();
        let coal_added = if auto > 0.0 {
            let room = (FIREBOX_OVERFEED - self.coal).max(0.0);
            let added = (auto * dt).min(room);
            self.coal += added;
            added
        } else {
            0.0
        };

        let target = self.fire_heat_target();
        let rate = if target >= self.fire_heat {
            HEAT_UP_RATE
        } else {
            HEAT_DOWN_RATE
        };
        self.fire_heat = move_toward(self.fire_heat, target, rate * dt);
        if self.fire_heat < 1e-9 {
            self.fire_heat = 0.0;
        }

        let efficiency = self.combustion_efficiency();
        let wanted = self.effective_burn_rate() * self.fire_heat * dt;
        let coal_burned = self.coal.min(wanted);
        self.coal -= coal_burned;
        if self.coal < 1e-9 {
            self.coal = 0.0;
        }

        // Only boiler water becomes steam; a dry boiler wastes the coal's heat.
        let water_used = self
            .boiler_water
            .min(coal_burned * WATER_PER_COAL * efficiency);
        self.boiler_water -= water_used;
        if self.boiler_water < 1e-9 {
            self.boiler_water = 0.0;
        }

        let stations_before = self.stations_passed();
        let distance_gained = water_used * self.distance_per_coal();
        let fare_gained = distance_gained * self.fare_per_meter();
        self.distance += distance_gained;
        self.fare += fare_gained;

        // Passing a station tops up the tender from the water column.
        if self.stations_passed() > stations_before {
            self.tender_water = TENDER_CAPACITY;
        }

        TickOutcome {
            coal_added,
            coal_burned,
            water_used,
            distance_gained,
            fare_gained,
        }
    }

    /// Advance by wall-clock seconds in fixed substeps, respecting the
    /// per-step clamp in `tick`. Used by the server to catch a lobby up from
    /// its `updated_at` timestamp.
    pub fn advance(&mut self, seconds: f64) {
        let mut remaining = seconds.clamp(0.0, MAX_CATCHUP_SECONDS);
        while remaining > 1e-9 {
            let step = remaining.min(MAX_TICK_SECONDS);
            self.tick(step);
            remaining -= step;
        }
    }

    /// Clamp values that might have been corrupted in a save or sent by a peer.
    pub fn sanitize(&mut self) {
        self.coal = sanitize_non_negative(self.coal);
        self.boiler_water = sanitize_non_negative(self.boiler_water).min(BOILER_CAPACITY);
        self.tender_water = sanitize_non_negative(self.tender_water).min(TENDER_CAPACITY);
        self.fire_heat = sanitize_non_negative(self.fire_heat).min(1.0);
        self.air = sanitize_non_negative(self.air).min(AIRFLOW_CAPACITY);
        if self.fire_heat <= 0.0 {
            self.fire_heat = 0.0;
            // Old saves and corrupted rows may hold a huge unlit pile; keep
            // only what kindling can use so the firebox cannot soft-lock.
            self.coal = self.coal.min(KINDLE_COAL_MAX);
        } else {
            self.coal = self.coal.min(FIREBOX_COAL_CAPACITY);
        }
        self.distance = sanitize_non_negative(self.distance);
        self.fare = sanitize_non_negative(self.fare);
        self.shovel_level = self.shovel_level.min(100_000);
        self.fire_level = self.fire_level.min(100_000);
        self.wheel_level = self.wheel_level.min(100_000);
        self.stoker_level = self.stoker_level.min(100_000);
        self.conductor_level = self.conductor_level.min(100_000);
    }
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
        let added = game.shovel().unwrap();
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
            total.water_used += outcome.water_used;
            total.distance_gained += outcome.distance_gained;
            total.fare_gained += outcome.fare_gained;
            remaining -= step;
        }
        total
    }

    #[test]
    fn startup_needs_water_little_coal_and_kindling() {
        let mut game = GameState::default();
        assert_eq!(game.tender_water, TENDER_CAPACITY);
        assert_eq!(game.kindle(), Err("Fill the boiler with water first"));

        assert_eq!(game.add_water().unwrap(), WATER_TRANSFER);
        assert_eq!(game.kindle(), Err("Add a little coal to the firebox first"));

        assert_eq!(game.shovel().unwrap(), 2.0);
        assert!(game.can_kindle());
        assert_eq!(game.kindle(), Ok(()));
        assert!(game.is_lit());
        assert!((game.fire_heat - KINDLING_HEAT).abs() < 1e-9);
        assert_eq!(game.kindle(), Err("The firebox is already lit"));

        // A cold firebox only takes a little coal so kindling is not smothered.
        let mut cold = GameState::default();
        assert_eq!(cold.shovel().unwrap(), 2.0);
        assert_eq!(cold.shovel().unwrap(), 2.0);
        assert!(cold.shovel().is_err());
        assert_eq!(cold.coal, KINDLE_COAL_MAX);
    }

    #[test]
    fn water_moves_from_tender_to_boiler() {
        let mut game = GameState::default();
        for _ in 0..4 {
            assert!(game.add_water().is_ok());
        }
        assert_eq!(game.boiler_water, BOILER_CAPACITY);
        assert_eq!(game.tender_water, TENDER_CAPACITY - BOILER_CAPACITY);
        assert_eq!(game.add_water(), Err("The boiler is full"));
        assert_eq!(game.boiler_fraction(), 1.0);
    }

    #[test]
    fn steam_moves_the_train_and_earns_fare() {
        let mut game = GameState {
            coal: FIREBOX_OVERFEED,
            boiler_water: 2.0,
            fire_heat: 1.0,
            ..Default::default()
        };
        let outcome = tick_for(&mut game, 1.0);
        assert!((outcome.coal_burned - 1.0).abs() < 1e-9);
        assert!((outcome.water_used - 1.0).abs() < 1e-9);
        assert!((outcome.distance_gained - 10.0).abs() < 1e-9);
        assert!((outcome.fare_gained - 2.5).abs() < 1e-9);
        assert!((game.distance - 10.0).abs() < 1e-9);
        assert!((game.fare - 2.5).abs() < 1e-9);
        assert!((game.coal - (FIREBOX_OVERFEED - 1.0)).abs() < 1e-9);
        assert!((game.boiler_water - 1.0).abs() < 1e-9);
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
    fn a_dry_boiler_burns_coal_without_steam() {
        let mut game = GameState {
            coal: FIREBOX_OVERFEED,
            boiler_water: 0.0,
            fire_heat: 1.0,
            ..Default::default()
        };
        let outcome = tick_for(&mut game, 1.0);
        assert!((outcome.coal_burned - 1.0).abs() < 1e-9);
        assert_eq!(outcome.water_used, 0.0);
        assert_eq!(outcome.distance_gained, 0.0);
        assert_eq!(game.current_speed(), 0.0);
    }

    #[test]
    fn the_fire_only_burns_coal_that_is_in_the_firebox() {
        let mut game = GameState {
            coal: 0.25,
            boiler_water: 1.0,
            fire_heat: 1.0,
            ..Default::default()
        };
        let outcome = tick_for(&mut game, 1.0);
        assert!((outcome.coal_burned - 0.25).abs() < 1e-9);
        assert_eq!(game.coal, 0.0);
        assert!((outcome.water_used - 0.25).abs() < 1e-9);
        assert!((game.distance - 2.5).abs() < 1e-9);
    }

    #[test]
    fn long_frames_are_clamped_so_the_train_cannot_teleport() {
        let mut game = GameState {
            coal: FIREBOX_OVERFEED,
            boiler_water: 100.0,
            fire_heat: 1.0,
            ..Default::default()
        };
        game.tick(60.0);
        assert!((game.coal - (FIREBOX_OVERFEED - 0.25)).abs() < 1e-9);
        assert!((game.boiler_water - (100.0 - 0.25)).abs() < 1e-9);
    }

    #[test]
    fn advance_catches_up_in_substeps_and_caps_long_absences() {
        let mut advanced = GameState {
            coal: FIREBOX_OVERFEED,
            boiler_water: 100.0,
            fire_heat: 1.0,
            ..Default::default()
        };
        advanced.advance(1.0);
        assert!((advanced.coal - (FIREBOX_OVERFEED - 1.0)).abs() < 1e-9);
        assert!((advanced.boiler_water - 99.0).abs() < 1e-9);

        // A very strong stoker keeps the firebox at the even level so the
        // boiler water records exactly how long `advance` simulated.
        let mut capped = GameState {
            coal: FIREBOX_OVERFEED,
            boiler_water: 1_000.0,
            fire_heat: 1.0,
            stoker_level: 100,
            ..Default::default()
        };
        capped.advance(MAX_CATCHUP_SECONDS + 60.0);
        assert!((capped.boiler_water - (1_000.0 - MAX_CATCHUP_SECONDS)).abs() < 1e-6);
    }

    #[test]
    fn adding_coal_builds_an_even_fire_and_overfeeding_chokes_it() {
        let mut game = GameState {
            boiler_water: 10.0,
            ..Default::default()
        };
        game.shovel().unwrap();
        game.kindle().unwrap();
        assert_eq!(game.fire_status(), FireStatus::Kindling);

        tick_for(&mut game, 1.0);
        assert_eq!(game.fire_status(), FireStatus::Building);

        // The little kindling bed alone cannot reach an even fire.
        assert!(game.fire_heat < EVEN_FIRE_HEAT);
        while game.coal < FIREBOX_EVEN_COAL {
            game.shovel().unwrap();
        }
        tick_for(&mut game, 1.0);
        assert!(game.fire_heat >= EVEN_FIRE_HEAT);
        assert_eq!(game.fire_status(), FireStatus::Even);

        game.coal = FIREBOX_OVERFEED + (FIREBOX_COAL_CAPACITY - FIREBOX_OVERFEED) / 2.0;
        assert_eq!(game.fire_status(), FireStatus::Choked);
        assert!(game.combustion_efficiency() < 1.0);
        let before = game.fire_heat;
        tick_for(&mut game, 1.0);
        assert!(game.fire_heat < before);
    }

    #[test]
    fn a_mechanical_stoker_shovels_without_clicks() {
        let mut game = GameState {
            coal: FIREBOX_EVEN_COAL,
            boiler_water: 10.0,
            fire_heat: 1.0,
            stoker_level: 1,
            ..Default::default()
        };
        assert!((game.auto_stoker() - 0.5).abs() < 1e-9);
        let outcome = tick_for(&mut game, 1.0);
        assert!((outcome.coal_added - 0.5).abs() < 1e-9);
    }

    #[test]
    fn passing_a_station_refills_the_tender() {
        let mut game = GameState {
            distance: 995.0,
            coal: 10.0,
            boiler_water: BOILER_CAPACITY,
            tender_water: 5.0,
            fire_heat: 1.0,
            air: AIRFLOW_STRONG,
            ..Default::default()
        };
        let outcome = tick_for(&mut game, 1.0);
        assert!(outcome.distance_gained > 0.0);
        assert!(game.distance >= STATION_SPACING);
        assert_eq!(game.tender_water, TENDER_CAPACITY);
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
            assert_eq!(UpgradeKind::from_index(kind.index()), Some(kind));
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
    fn damper_opens_and_vents_between_its_limits() {
        let mut game = GameState::default();
        assert_eq!(game.air, AIRFLOW_NEUTRAL);
        assert_eq!(game.add_air().unwrap(), AIRFLOW_STEP);
        assert_eq!(game.air, AIRFLOW_STRONG);
        assert_eq!(game.add_air().unwrap(), AIRFLOW_STEP);
        assert_eq!(game.air, AIRFLOW_CAPACITY);
        assert_eq!(game.add_air(), Err("The damper is already wide open"));

        assert_eq!(game.vent_air().unwrap(), AIRFLOW_STEP);
        assert_eq!(game.air, AIRFLOW_STRONG);
        assert_eq!(game.vent_air().unwrap(), AIRFLOW_STEP);
        assert_eq!(game.vent_air().unwrap(), AIRFLOW_STEP);
        assert_eq!(game.vent_air().unwrap(), AIRFLOW_STEP);
        assert_eq!(game.air, 0.0);
        assert_eq!(game.vent_air(), Err("The damper is already closed"));
    }

    #[test]
    fn recommended_ranges_follow_the_firebox_state() {
        let mut game = GameState::default();
        assert_eq!(game.recommended_air_range(), (25.0, 50.0));
        assert_eq!(game.recommended_coal_range(), (1.0, KINDLE_COAL_MAX));
        assert_eq!(
            game.recommended_boiler_range(),
            (WATER_TRANSFER, BOILER_CAPACITY)
        );
        assert_eq!(
            game.recommended_tender_range(),
            (BOILER_CAPACITY, TENDER_CAPACITY)
        );
        assert_eq!(game.recommended_heat_range(), (0.0, KINDLING_HEAT));

        game.coal = 5.0;
        game.boiler_water = 10.0;
        game.fire_heat = 1.0;
        assert_eq!(game.recommended_air_range(), (50.0, 75.0));
        assert_eq!(
            game.recommended_coal_range(),
            (FIREBOX_EVEN_COAL, FIREBOX_OVERFEED)
        );
        assert_eq!(game.recommended_boiler_range(), (10.0, BOILER_CAPACITY));
        assert_eq!(game.recommended_tender_range(), (10.0, TENDER_CAPACITY));
        assert_eq!(game.recommended_heat_range(), (EVEN_FIRE_HEAT, 1.0));

        game.coal = FIREBOX_OVERFEED + 2.0;
        assert_eq!(game.recommended_air_range(), (75.0, AIRFLOW_CAPACITY));
        assert_eq!(game.recommended_coal_range(), (0.0, FIREBOX_OVERFEED));
    }

    #[test]
    fn more_air_burns_coal_faster_and_excess_air_wastes_heat() {
        let base = GameState {
            coal: FIREBOX_OVERFEED,
            boiler_water: 10.0,
            fire_heat: 1.0,
            ..Default::default()
        };
        let mut strong = base.clone();
        strong.air = AIRFLOW_STRONG;
        let mut blasted = base.clone();
        blasted.air = AIRFLOW_CAPACITY;
        let mut starved = base.clone();
        starved.air = AIRFLOW_STEP;

        assert!(strong.effective_burn_rate() > base.effective_burn_rate());
        assert!(blasted.effective_burn_rate() > strong.effective_burn_rate());
        assert!(starved.effective_burn_rate() < base.effective_burn_rate());

        // Both neutral and strong air are inside the even-fire recommendation.
        assert!((base.combustion_efficiency() - 1.0).abs() < 1e-9);
        assert!((strong.combustion_efficiency() - 1.0).abs() < 1e-9);
        assert!(blasted.combustion_efficiency() < 1.0);
        assert!(starved.combustion_efficiency() < 1.0);
        assert!(blasted.steam_rate() < strong.steam_rate());
        assert!(starved.steam_rate() < base.steam_rate());

        let mut strong_fire = strong.clone();
        let mut base_fire = base.clone();
        let strong_outcome = tick_for(&mut strong_fire, 1.0);
        let base_outcome = tick_for(&mut base_fire, 1.0);
        assert!(strong_outcome.coal_burned > base_outcome.coal_burned);
        assert!(strong_outcome.distance_gained > base_outcome.distance_gained);
    }

    #[test]
    fn a_closed_damper_smothers_the_fire() {
        let mut game = GameState {
            coal: FIREBOX_EVEN_COAL,
            boiler_water: 10.0,
            fire_heat: 1.0,
            air: 0.0,
            ..Default::default()
        };
        assert_eq!(game.air_heat_factor(), 0.0);
        assert!(game.fire_heat_target() == 0.0);
        let outcome = tick_for(&mut game, 2.0);
        assert!(outcome.distance_gained < 1.0);
        assert_eq!(game.fire_heat, 0.0);
        assert_eq!(game.fire_status(), FireStatus::Out);
    }

    #[test]
    fn sanitize_clears_bad_values() {
        let mut game = GameState {
            coal: f64::NAN,
            boiler_water: f64::NAN,
            tender_water: -4.0,
            fire_heat: f64::NAN,
            air: f64::NAN,
            distance: -4.0,
            fare: f64::INFINITY,
            shovel_level: u32::MAX,
            ..Default::default()
        };
        game.sanitize();
        assert_eq!(game.coal, 0.0);
        assert_eq!(game.boiler_water, 0.0);
        assert_eq!(game.tender_water, 0.0);
        assert_eq!(game.fire_heat, 0.0);
        assert_eq!(game.air, 0.0);
        assert_eq!(game.distance, 0.0);
        assert_eq!(game.fare, 0.0);
        assert_eq!(game.shovel_level, 100_000);

        let mut high = GameState {
            coal: 99.0,
            boiler_water: 99.0,
            tender_water: 500.0,
            fire_heat: 2.0,
            air: 500.0,
            ..Default::default()
        };
        high.sanitize();
        assert_eq!(high.fire_heat, 1.0);
        assert_eq!(high.air, AIRFLOW_CAPACITY);
        assert_eq!(high.coal, FIREBOX_COAL_CAPACITY);
        assert_eq!(high.boiler_water, BOILER_CAPACITY);
        assert_eq!(high.tender_water, TENDER_CAPACITY);
    }
}
