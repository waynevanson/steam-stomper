//! Persistent run state, upgrade maths, save/load, and journey tuning.

use std::{env, fs, path::PathBuf};

use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};

use crate::data;

pub const SAVE_VERSION: u8 = 1;

fn default_save_version() -> u8 {
    SAVE_VERSION
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct Upgrades {
    pub tender: u8,
    pub firebox: u8,
    pub injector: u8,
    pub safety: u8,
    pub bearings: u8,
    pub velvet: u8,
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Progress {
    #[serde(default = "default_save_version")]
    pub version: u8,
    pub callsign: String,
    pub age_ack: bool,
    pub cash: u32,
    /// Index of the next ranch to visit, 0..=6.
    pub ranch_index: u8,
    /// 0 = Old Bess ... 5 = Bullet Express.
    pub stage: u8,
    pub total_sparks: u32,
    pub best_sparks: u16,
    pub total_payout: u32,
    pub completed: bool,
    #[serde(default)]
    pub upgrades: Upgrades,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            callsign: "ENGINEER".to_string(),
            age_ack: false,
            cash: 0,
            ranch_index: 0,
            stage: 0,
            total_sparks: 0,
            best_sparks: 0,
            total_payout: 0,
            completed: false,
            upgrades: Upgrades::default(),
        }
    }
}

impl Progress {
    /// Keep the logbook signature and age acknowledgement, reset the journey.
    pub fn fresh_run_keeping_identity(&self) -> Self {
        Self {
            version: SAVE_VERSION,
            callsign: self.callsign.clone(),
            age_ack: self.age_ack,
            ..Self::default()
        }
    }

    pub fn normalise(&mut self) {
        self.version = SAVE_VERSION;
        self.callsign = clean_callsign(&self.callsign);
        self.ranch_index = self.ranch_index.min(data::RANCH_COUNT as u8);
        self.stage = self.stage.min(5);
        self.best_sparks = self.best_sparks.min(99);
    }

    pub fn stage_spec(&self) -> &'static data::StageSpec {
        data::stage(self.stage)
    }

    pub fn next_ranch(&self) -> &'static data::Ranch {
        data::ranch(self.ranch_index)
    }

    pub fn coal_capacity(&self) -> u32 {
        12 + self.stage as u32 * 2 + self.upgrades.tender as u32 * 4
    }

    pub fn heat_per_shovel(&self) -> f32 {
        16.0 + self.upgrades.firebox as f32 * 3.0
    }

    pub fn heat_retention(&self) -> f32 {
        (1.0 - self.upgrades.injector as f32 * 0.08).max(0.35)
    }

    pub fn pressure_cap(&self) -> f32 {
        100.0 + self.upgrades.safety as f32 * 18.0
    }

    pub fn top_speed(&self) -> f32 {
        self.stage_spec().speed * (1.0 + self.upgrades.bearings as f32 * 0.08)
    }

    pub fn journey_config(&self) -> JourneyConfig {
        let stage = self.stage_spec();
        JourneyConfig {
            coal_cap: self.coal_capacity(),
            heat_per_shovel: self.heat_per_shovel(),
            fire_decay: 6.0 * stage.burn * self.heat_retention(),
            pressure_cap: self.pressure_cap(),
            top_speed: self.top_speed(),
            distance: 1000.0 + self.ranch_index as f32 * 230.0,
        }
    }

    /// The furthest stop this run has reached, for the public rail board.
    pub fn online_highest_ranch(&self) -> u8 {
        if self.completed {
            5
        } else {
            self.ranch_index.min(5)
        }
    }

    pub fn buy_upgrade(&mut self, kind: UpgradeKind) -> bool {
        let cost = kind.cost(&self.upgrades);
        if kind.level(&self.upgrades) >= kind.max_level() || self.cash < cost {
            return false;
        }
        self.cash -= cost;
        let level = kind.level_mut(&mut self.upgrades);
        *level += 1;
        true
    }
}

pub struct JourneyConfig {
    pub coal_cap: u32,
    pub heat_per_shovel: f32,
    pub fire_decay: f32,
    pub pressure_cap: f32,
    pub top_speed: f32,
    pub distance: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeKind {
    Tender,
    Firebox,
    Injector,
    Safety,
    Bearings,
    Velvet,
}

impl UpgradeKind {
    pub const ALL: [UpgradeKind; 6] = [
        UpgradeKind::Tender,
        UpgradeKind::Firebox,
        UpgradeKind::Injector,
        UpgradeKind::Safety,
        UpgradeKind::Bearings,
        UpgradeKind::Velvet,
    ];

    pub fn name(self) -> &'static str {
        match self {
            UpgradeKind::Tender => "BIGGER TENDER",
            UpgradeKind::Firebox => "WIDER FIREBOX",
            UpgradeKind::Injector => "BRASS INJECTOR",
            UpgradeKind::Safety => "SAFETY VALVE",
            UpgradeKind::Bearings => "POLISHED BEARINGS",
            UpgradeKind::Velvet => "VELVET SEATS",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            UpgradeKind::Tender => "+4 coal capacity. Bring more fuel to the fire.",
            UpgradeKind::Firebox => "+3 heat per shovel. Make every scoop count.",
            UpgradeKind::Injector => "Keeps the fire hotter for longer. Less waste.",
            UpgradeKind::Safety => "+18 pressure ceiling. Fewer embarrassing blowdowns.",
            UpgradeKind::Bearings => "+8% top speed. The rails start to sing.",
            UpgradeKind::Velvet => "+10% ranch payouts. Charm pays, apparently.",
        }
    }

    pub fn base_cost(self) -> u32 {
        match self {
            UpgradeKind::Tender => 50,
            UpgradeKind::Firebox => 55,
            UpgradeKind::Injector => 60,
            UpgradeKind::Safety => 45,
            UpgradeKind::Bearings => 70,
            UpgradeKind::Velvet => 85,
        }
    }

    pub fn max_level(self) -> u8 {
        match self {
            UpgradeKind::Velvet => 1,
            _ => 2,
        }
    }

    pub fn level(self, upgrades: &Upgrades) -> u8 {
        match self {
            UpgradeKind::Tender => upgrades.tender,
            UpgradeKind::Firebox => upgrades.firebox,
            UpgradeKind::Injector => upgrades.injector,
            UpgradeKind::Safety => upgrades.safety,
            UpgradeKind::Bearings => upgrades.bearings,
            UpgradeKind::Velvet => upgrades.velvet,
        }
    }

    pub fn level_mut(self, upgrades: &mut Upgrades) -> &mut u8 {
        match self {
            UpgradeKind::Tender => &mut upgrades.tender,
            UpgradeKind::Firebox => &mut upgrades.firebox,
            UpgradeKind::Injector => &mut upgrades.injector,
            UpgradeKind::Safety => &mut upgrades.safety,
            UpgradeKind::Bearings => &mut upgrades.bearings,
            UpgradeKind::Velvet => &mut upgrades.velvet,
        }
    }

    pub fn cost(self, upgrades: &Upgrades) -> u32 {
        self.base_cost() + self.level(upgrades) as u32 * 20
    }
}

pub fn upgrade_offers(progress: &Progress) -> Vec<UpgradeKind> {
    let rotation = [
        [
            UpgradeKind::Tender,
            UpgradeKind::Firebox,
            UpgradeKind::Safety,
        ],
        [
            UpgradeKind::Injector,
            UpgradeKind::Bearings,
            UpgradeKind::Firebox,
        ],
        [
            UpgradeKind::Tender,
            UpgradeKind::Safety,
            UpgradeKind::Velvet,
        ],
        [
            UpgradeKind::Bearings,
            UpgradeKind::Injector,
            UpgradeKind::Tender,
        ],
        [
            UpgradeKind::Velvet,
            UpgradeKind::Firebox,
            UpgradeKind::Safety,
        ],
        [
            UpgradeKind::Bearings,
            UpgradeKind::Tender,
            UpgradeKind::Injector,
        ],
    ];

    let seed = progress.ranch_index as usize % rotation.len();
    let mut chosen: Vec<UpgradeKind> = rotation[seed]
        .into_iter()
        .filter(|kind| kind.level(&progress.upgrades) < kind.max_level())
        .collect();

    for kind in UpgradeKind::ALL {
        if chosen.len() >= 3 {
            break;
        }
        if kind.level(&progress.upgrades) < kind.max_level() && !chosen.contains(&kind) {
            chosen.push(kind);
        }
    }

    chosen.truncate(3);
    chosen
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PayoutBreakdown {
    pub base: u32,
    pub sparks_bonus: u32,
    pub rapport_bonus: u32,
    pub patience_bonus: u32,
    pub velvet_bonus: u32,
    pub total: u32,
}

pub fn calculate_payout(
    ranch_index: u8,
    upgrades: &Upgrades,
    sparks: u16,
    rapport: i32,
    patience: u8,
    partners: usize,
) -> PayoutBreakdown {
    let base = 45 + ranch_index as u32 * 22;
    let sparks_bonus = sparks as u32 * 7 * partners as u32;
    let rapport_bonus = rapport.max(0) as u32 * 4;
    let patience_bonus = patience as u32 * 6;
    let subtotal = base
        .saturating_add(sparks_bonus)
        .saturating_add(rapport_bonus)
        .saturating_add(patience_bonus)
        .max(25);
    let velvet_bonus = subtotal * upgrades.velvet as u32 / 10;
    PayoutBreakdown {
        base,
        sparks_bonus,
        rapport_bonus,
        patience_bonus,
        velvet_bonus,
        total: subtotal.saturating_add(velvet_bonus),
    }
}

pub fn clean_callsign(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '_' || *c == '-')
        .take(16)
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "ENGINEER".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn save_path() -> PathBuf {
    if let Some(path) = env::var_os("TRAIN_RANCH_SAVE") {
        return PathBuf::from(path);
    }

    if cfg!(target_os = "windows") {
        if let Some(appdata) = env::var_os("APPDATA") {
            return PathBuf::from(appdata).join("TrainRanch").join("save.json");
        }
    } else if cfg!(target_os = "macos") {
        if let Some(home) = env::var_os("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("TrainRanch")
                .join("save.json");
        }
    } else if let Some(data_home) = env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(data_home)
            .join("train-ranch")
            .join("save.json");
    } else if let Some(home) = env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("train-ranch")
            .join("save.json");
    }

    PathBuf::from("train-ranch-save.json")
}

pub fn load_progress() -> Progress {
    let path = save_path();
    match fs::read_to_string(&path) {
        Ok(raw) => match serde_json::from_str::<Progress>(&raw) {
            Ok(mut progress) => {
                progress.normalise();
                progress
            }
            Err(err) => {
                eprintln!(
                    "Could not parse save at {}: {err}. Starting fresh.",
                    path.display()
                );
                Progress::default()
            }
        },
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Progress::default(),
        Err(err) => {
            eprintln!(
                "Could not read save at {}: {err}. Starting fresh.",
                path.display()
            );
            Progress::default()
        }
    }
}

pub fn save_progress(progress: &Progress) {
    let path = save_path();
    if let Some(parent) = path.parent() {
        if let Err(err) = fs::create_dir_all(parent) {
            eprintln!(
                "Could not create save directory {}: {err}",
                parent.display()
            );
            return;
        }
    }

    match serde_json::to_string_pretty(progress) {
        Ok(json) => {
            if let Err(err) = fs::write(&path, json) {
                eprintln!("Could not write save at {}: {err}", path.display());
            }
        }
        Err(err) => eprintln!("Could not serialise save: {err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_run_keeps_identity_only() {
        let old = Progress {
            callsign: "SPARKY".into(),
            age_ack: true,
            cash: 999,
            ranch_index: 4,
            upgrades: Upgrades {
                firebox: 2,
                ..Upgrades::default()
            },
            ..Progress::default()
        };

        let fresh = old.fresh_run_keeping_identity();
        assert_eq!(fresh.callsign, "SPARKY");
        assert!(fresh.age_ack);
        assert_eq!(fresh.cash, 0);
        assert_eq!(fresh.ranch_index, 0);
        assert_eq!(fresh.upgrades, Upgrades::default());
    }

    #[test]
    fn upgrades_raise_derived_stats() {
        let mut progress = Progress::default();
        let baseline = progress.journey_config();
        progress.upgrades.tender = 2;
        progress.upgrades.firebox = 2;
        progress.upgrades.safety = 2;
        progress.upgrades.bearings = 2;
        progress.upgrades.injector = 2;
        let upgraded = progress.journey_config();

        assert!(upgraded.coal_cap > baseline.coal_cap);
        assert!(upgraded.heat_per_shovel > baseline.heat_per_shovel);
        assert!(upgraded.fire_decay < baseline.fire_decay);
        assert!(upgraded.pressure_cap > baseline.pressure_cap);
        assert!(upgraded.top_speed > baseline.top_speed);
    }

    #[test]
    fn offers_are_unique_and_purchasable() {
        let progress = Progress::default();
        let offers = upgrade_offers(&progress);
        assert_eq!(offers.len(), 3);
        for (i, kind) in offers.iter().enumerate() {
            assert!(!offers[..i].contains(kind));
            assert!(kind.level(&progress.upgrades) < kind.max_level());
        }
    }

    #[test]
    fn payout_scales_with_sparks_and_partners() {
        let upgrades = Upgrades::default();
        let quiet = calculate_payout(0, &upgrades, 0, 0, 0, 1);
        let lively = calculate_payout(0, &upgrades, 5, 6, 3, 3);
        assert!(lively.total > quiet.total);
        assert_eq!(lively.sparks_bonus, 5 * 7 * 3);
    }

    #[test]
    fn stage_five_unlocks_bullet_train() {
        let progress = Progress {
            stage: 5,
            ..Progress::default()
        };
        assert_eq!(progress.stage_spec().name, "BULLET EXPRESS");
    }
}
