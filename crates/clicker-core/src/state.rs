//! Serializable runtime state for an incremental game.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::rng::Rng;
use crate::spec::{
    sanitize_interval, AchievementId, BuffId, Effect, EventId, GameSpec, ProducerId, ResourceId,
    UpgradeId,
};

pub(crate) fn sanitize_non_negative(value: f64) -> f64 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

/// Cumulative counters that survive prestige resets.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub clicks: u64,
    pub purchases: u64,
    pub play_time: f64,
    /// Lifetime gross gains per resource, used by achievements and prestige.
    pub lifetime_earned: BTreeMap<ResourceId, f64>,
    /// Lifetime spending per resource.
    pub lifetime_spent: BTreeMap<ResourceId, f64>,
}

impl Stats {
    pub fn earned(&self, resource: &str) -> f64 {
        self.lifetime_earned.get(resource).copied().unwrap_or(0.0)
    }

    pub fn spent(&self, resource: &str) -> f64 {
        self.lifetime_spent.get(resource).copied().unwrap_or(0.0)
    }
}

/// Prestige progress that survives resets.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PrestigeState {
    /// Highest total prestige level reached.
    pub level: f64,
    pub ascensions: u32,
}

/// A temporary effect bundle granted by a timed event.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActiveBuff {
    pub id: BuffId,
    pub name: String,
    pub remaining: f64,
    pub effects: Vec<Effect>,
}

/// Per-event countdown: time until the next spawn and how long the current
/// event remains clickable.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EventTimer {
    pub next_in: f64,
    pub pending_remaining: Option<f64>,
}

/// The full saveable state of an incremental game.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IncrementalState {
    pub resources: BTreeMap<ResourceId, f64>,
    pub producers: BTreeMap<ProducerId, u64>,
    pub upgrades: BTreeMap<UpgradeId, u32>,
    pub achievements: BTreeSet<AchievementId>,
    pub stats: Stats,
    pub prestige: PrestigeState,
    pub buffs: Vec<ActiveBuff>,
    pub events: BTreeMap<EventId, EventTimer>,
    pub rng: Rng,
}

impl IncrementalState {
    pub fn resource(&self, id: &str) -> f64 {
        self.resources.get(id).copied().unwrap_or(0.0)
    }

    pub fn producer_count(&self, id: &str) -> u64 {
        self.producers.get(id).copied().unwrap_or(0)
    }

    pub fn total_producers(&self) -> u64 {
        self.producers
            .values()
            .fold(0u64, |total, count| total.saturating_add(*count))
    }

    pub fn upgrade_count(&self, id: &str) -> u32 {
        self.upgrades.get(id).copied().unwrap_or(0)
    }

    pub fn has_achievement(&self, id: &str) -> bool {
        self.achievements.contains(id)
    }

    pub fn earned(&self, resource: &str) -> f64 {
        self.stats.earned(resource)
    }

    /// Repair values that may have been corrupted in a save, fill in resources
    /// and event timers for newly added definitions, and drop entries that no
    /// longer exist in the spec.
    pub fn sanitize(&mut self, spec: &GameSpec) {
        for def in &spec.resources {
            self.resources
                .entry(def.id.clone())
                .or_insert_with(|| sanitize_non_negative(def.starting_amount));
        }
        self.resources
            .entry(spec.click.resource.clone())
            .or_insert(0.0);
        if let Some(prestige) = &spec.prestige {
            let starting = spec
                .resource(&prestige.currency)
                .map(|def| sanitize_non_negative(def.starting_amount))
                .unwrap_or(0.0);
            self.resources
                .entry(prestige.currency.clone())
                .or_insert(starting);
        }
        for value in self.resources.values_mut() {
            *value = sanitize_non_negative(*value);
        }
        let click_resource = &spec.click.resource;
        self.resources.retain(|id, _| {
            spec.resource(id).is_some()
                || id == click_resource
                || spec
                    .prestige
                    .as_ref()
                    .is_some_and(|prestige| prestige.currency == *id)
        });
        self.producers.retain(|id, _| spec.producer(id).is_some());
        self.upgrades.retain(|id, count| {
            spec.upgrade(id)
                .is_some_and(|def| *count > 0 && *count <= def.max_times())
        });
        self.achievements
            .retain(|id| spec.achievement(id).is_some());

        self.buffs.retain_mut(|buff| {
            buff.remaining = if buff.remaining.is_finite() {
                buff.remaining.max(0.0)
            } else {
                0.0
            };
            buff.remaining > 0.0
        });

        self.events.retain(|id, _| spec.event(id).is_some());
        for def in &spec.events {
            let interval = sanitize_interval(def.interval);
            if !self.events.contains_key(&def.id) {
                let next_in = self.rng.range(interval.0, interval.1);
                self.events.insert(
                    def.id.clone(),
                    EventTimer {
                        next_in,
                        pending_remaining: None,
                    },
                );
            }
            let invalid_next = self
                .events
                .get(&def.id)
                .is_some_and(|timer| !timer.next_in.is_finite() || timer.next_in < 0.0);
            if invalid_next {
                let next_in = self.rng.range(interval.0, interval.1);
                if let Some(timer) = self.events.get_mut(&def.id) {
                    timer.next_in = next_in;
                }
            }
            let lifetime = if def.lifetime.is_finite() {
                def.lifetime.max(0.0)
            } else {
                0.0
            };
            if let Some(timer) = self.events.get_mut(&def.id) {
                timer.pending_remaining = timer.pending_remaining.and_then(|remaining| {
                    if remaining.is_finite() && remaining > 0.0 {
                        Some(remaining.min(lifetime))
                    } else {
                        None
                    }
                });
            }
        }

        self.stats.play_time = sanitize_non_negative(self.stats.play_time);
        for value in self.stats.lifetime_earned.values_mut() {
            *value = sanitize_non_negative(*value);
        }
        for value in self.stats.lifetime_spent.values_mut() {
            *value = sanitize_non_negative(*value);
        }
        self.prestige.level = sanitize_non_negative(self.prestige.level);
    }
}
