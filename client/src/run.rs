//! In-memory state for the current journey, ranch visit, and parlor game.
//!
//! Only `Progress` is written to disk. Everything in this module is rebuilt
//! when a journey starts or a ranch is reached.

use bevy::prelude::Resource;

use crate::data;
use crate::progress::{self, JourneyConfig, PayoutBreakdown, Progress, UpgradeKind};

#[derive(Debug, Clone, Default)]
pub struct VisitState {
    pub card_index: usize,
    pub selection: usize,
    pub rapport: i32,
    pub chosen: String,
    pub reaction: String,
    pub declined: bool,
}

impl VisitState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn rapport_needed(ranch_index: u8) -> i32 {
        1 + ranch_index as i32 / 2
    }

    pub fn passed(&self, ranch_index: u8) -> bool {
        self.rapport >= Self::rapport_needed(ranch_index)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JourneyOutcome {
    Running,
    Arrived,
    Stranded,
}

#[derive(Debug, Clone)]
pub struct JourneyState {
    pub coal: u32,
    pub coal_cap: u32,
    pub heat: f32,
    pub pressure: f32,
    pub distance: f32,
    pub goal: f32,
    pub top_speed: f32,
    pub heat_per_shovel: f32,
    pub fire_decay: f32,
    pub pressure_cap: f32,
    pub throttle: u8,
    pub speed: f32,
    pub shovel_cooldown: f32,
    pub arrived: bool,
    pub message: String,
}

impl Default for JourneyState {
    fn default() -> Self {
        let config = Progress::default().journey_config();
        Self::from_config(&config)
    }
}

impl JourneyState {
    pub fn from_progress(progress: &Progress) -> Self {
        Self::from_config(&progress.journey_config())
    }

    fn from_config(config: &JourneyConfig) -> Self {
        Self {
            coal: config.coal_cap,
            coal_cap: config.coal_cap,
            heat: 26.0,
            pressure: 16.0,
            distance: 0.0,
            goal: config.distance,
            top_speed: config.top_speed,
            heat_per_shovel: config.heat_per_shovel,
            fire_decay: config.fire_decay,
            pressure_cap: config.pressure_cap,
            throttle: 2,
            speed: 0.0,
            shovel_cooldown: 0.0,
            arrived: false,
            message: "Coal in the tender. Steam in the pipes. Let's roll.".to_string(),
        }
    }

    pub fn progress_fraction(&self) -> f32 {
        if self.goal <= 0.0 {
            1.0
        } else {
            (self.distance / self.goal).clamp(0.0, 1.0)
        }
    }

    pub fn pressure_fraction(&self) -> f32 {
        (self.pressure / self.pressure_cap.max(1.0)).clamp(0.0, 1.0)
    }

    pub fn coal_fraction(&self) -> f32 {
        self.coal as f32 / self.coal_cap.max(1) as f32
    }

    pub fn refill_for_rescue(&mut self) {
        self.coal = self.coal_cap.min(6);
        self.heat = 32.0;
        self.pressure = 24.0;
        self.speed = 0.0;
        self.throttle = 2;
        self.arrived = false;
        self.message = "A passing freight hands over a bucket of coal. Expensive, but kind.".into();
    }

    /// Advance one frame of the journey. `shoveling` is true while the player
    /// holds the shovel key. Returns whether the panel should transition.
    pub fn tick(&mut self, dt: f32, shoveling: bool, destination: &str) -> JourneyOutcome {
        let dt = dt.clamp(0.0, 0.1);
        self.shovel_cooldown = (self.shovel_cooldown - dt).max(0.0);

        if shoveling && self.shovel_cooldown <= 0.0 && self.coal > 0 && !self.arrived {
            self.coal -= 1;
            // The firebox can hold more heat than the pressure vessel will
            // take. Letting the excess accumulate means a shovel never waste
            // coal just because the needle is already at the red line.
            self.heat += self.heat_per_shovel;
            self.shovel_cooldown = 0.24;
            self.message = format!(
                "You bury the scoop. The firebox roars. {}/{} coal left.",
                self.coal, self.coal_cap
            );
        }

        if self.arrived {
            self.speed = 0.0;
            return JourneyOutcome::Arrived;
        }

        let throttle = self.throttle as f32;
        let burn = self.fire_decay * (0.55 + throttle * 0.15);
        self.heat = (self.heat - burn * dt).max(0.0);
        self.pressure += (self.heat.min(self.pressure_cap) - self.pressure) * 3.2 * dt;
        self.pressure = self.pressure.clamp(0.0, self.pressure_cap);

        let target_speed = if self.pressure < 4.0 {
            0.0
        } else {
            self.top_speed * (throttle / 3.0) * (0.25 + 0.75 * self.pressure_fraction())
        };
        self.speed += (target_speed - self.speed) * (dt * 2.4).min(1.0);
        self.distance += self.speed * dt;

        if self.distance >= self.goal {
            self.distance = self.goal;
            self.arrived = true;
            self.speed = 0.0;
            self.message = format!(
                "You ease into {destination}. The brakes hiss like applause. Press ENTER to step down."
            );
            return JourneyOutcome::Arrived;
        }

        if self.coal == 0 && self.heat <= 1.0 {
            self.speed = 0.0;
            self.message = "The fire is out and the tender is empty. The rails go quiet.".into();
            return JourneyOutcome::Stranded;
        }

        if self.pressure < 8.0 && self.heat < 8.0 {
            self.message = if self.coal > 0 {
                "The fire is down to embers. Hold SPACE to shovel coal.".into()
            } else {
                "The tender is empty. You are coasting on the last of the steam.".into()
            };
        }

        JourneyOutcome::Running
    }
}

#[derive(Debug, Clone)]
pub struct ChemistryState {
    pub trust: u8,
    pub need: u8,
    pub sparks: u16,
    pub goal: u16,
    pub small_talk: u8,
    pub partner_count: usize,
    pub message: String,
    pub finished: bool,
}

impl Default for ChemistryState {
    fn default() -> Self {
        Self {
            trust: 0,
            need: 2,
            sparks: 0,
            goal: 2,
            small_talk: 0,
            partner_count: 1,
            message: "Ask what they like. Then ask again.".to_string(),
            finished: false,
        }
    }
}

impl ChemistryState {
    pub fn new(progress: &Progress, visit: &VisitState) -> Self {
        let partner_count = data::partner_count(progress.ranch_index);
        let goal = partner_count as u16 + progress.ranch_index as u16 / 2 + 1;
        Self {
            trust: visit.rapport.clamp(0, 6) as u8,
            need: 2 + progress.ranch_index / 2,
            sparks: 0,
            goal,
            small_talk: 0,
            partner_count,
            message: "Everyone is here because they want to be. Ask, laugh, take your time.".into(),
            finished: false,
        }
    }

    pub fn partner_name(&self, ranch_index: u8) -> &'static str {
        let people: Vec<&'static data::Person> = data::all_people(ranch_index).collect();
        let idx = (self.sparks as usize).min(people.len().saturating_sub(1));
        people.get(idx).map(|p| p.name).unwrap_or("THE CREW")
    }

    pub fn patience(&self) -> u8 {
        (self.small_talk / 3).min(9)
    }
}

#[derive(Debug, Default, Resource)]
pub struct RunState {
    pub journey: JourneyState,
    pub visit: VisitState,
    pub chemistry: ChemistryState,
    pub payout: PayoutBreakdown,
    pub offers: Vec<UpgradeKind>,
    pub payout_recorded: bool,
    pub last_install: String,
}

impl RunState {
    pub fn begin_journey(&mut self, progress: &mut Progress) {
        progress.stage = progress.ranch_index.min(5);
        self.journey = JourneyState::from_progress(progress);
        self.visit = VisitState::new();
        self.chemistry = ChemistryState::default();
        self.payout = PayoutBreakdown::default();
        self.payout_recorded = false;
        self.last_install.clear();
    }

    pub fn begin_visit(&mut self) {
        self.visit = VisitState::new();
    }

    pub fn begin_chemistry(&mut self, progress: &Progress) {
        self.chemistry = ChemistryState::new(progress, &self.visit);
        self.payout = PayoutBreakdown::default();
        self.payout_recorded = false;
    }

    /// Turn the parlor result into a concrete payout. Returns `true` only on
    /// the first call, so the caller knows when to credit the bankroll.
    pub fn settle_payout(&mut self, progress: &Progress) -> bool {
        if self.payout_recorded {
            return false;
        }
        if self.visit.declined {
            self.payout = PayoutBreakdown::default();
        } else {
            self.payout = progress::calculate_payout(
                progress.ranch_index,
                &progress.upgrades,
                self.chemistry.sparks,
                self.visit.rapport,
                self.chemistry.patience(),
                data::partner_count(progress.ranch_index),
            );
        }
        self.payout_recorded = true;
        true
    }

    pub fn prepare_offers(&mut self, progress: &Progress) {
        self.offers = progress::upgrade_offers(progress);
        self.last_install.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rapport_threshold_hardens_with_the_line() {
        assert_eq!(VisitState::rapport_needed(0), 1);
        assert_eq!(VisitState::rapport_needed(5), 3);
        let visit = VisitState {
            rapport: 1,
            ..VisitState::default()
        };
        assert!(visit.passed(0));
        assert!(!visit.passed(5));
    }

    #[test]
    fn journey_inherits_the_tender_upgrade() {
        let mut progress = Progress::default();
        progress.upgrades.tender = 2;
        let journey = JourneyState::from_progress(&progress);
        assert_eq!(journey.coal, progress.coal_capacity());
        assert_eq!(journey.coal_cap, progress.coal_capacity());
        assert!(journey.goal > 0.0);
    }

    #[test]
    fn a_held_shovel_reaches_the_first_ranch() {
        let mut journey = JourneyState::from_progress(&Progress::default());
        let dt = 1.0 / 60.0;
        let mut outcome = JourneyOutcome::Running;

        for _ in 0..(90.0 / dt) as usize {
            outcome = journey.tick(dt, true, "Dusty Gulch");
            if outcome != JourneyOutcome::Running {
                break;
            }
        }

        assert_eq!(outcome, JourneyOutcome::Arrived);
        assert!(journey.distance >= journey.goal);
        assert_eq!(journey.speed, 0.0);
    }

    #[test]
    fn the_last_ranch_has_more_partners_and_sparks() {
        let progress = Progress {
            ranch_index: 5,
            ..Progress::default()
        };
        let early = ChemistryState::new(&Progress::default(), &VisitState::default());
        let late = ChemistryState::new(
            &progress,
            &VisitState {
                rapport: 6,
                ..VisitState::default()
            },
        );
        assert_eq!(early.partner_count, 1);
        assert_eq!(late.partner_count, 3);
        assert!(late.goal > early.goal);
        assert!(late.need > early.need);
    }

    #[test]
    fn payouts_are_only_settled_once() {
        let progress = Progress::default();
        let mut run = RunState::default();
        run.visit.rapport = 5;
        run.chemistry = ChemistryState::new(&progress, &run.visit);
        run.chemistry.sparks = 2;

        assert!(run.settle_payout(&progress));
        assert!(run.payout.total > 0);
        assert!(!run.settle_payout(&progress));
        assert_eq!(run.chemistry.sparks, 2);
    }
}
