//! Runtime evaluation of a [`GameSpec`]: clicking, production, purchases,
//! modifiers, achievements, timed events, and prestige.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::rng::Rng;
use crate::spec::{
    round_cost, sanitize_interval, AchievementDef, AchievementId, BuffId, Cost, Effect, EventId,
    GameSpec, ModifierOp, ProducerDef, ProducerId, ResourceId, Reward, UpgradeDef, UpgradeId,
};
use crate::state::{ActiveBuff, EventTimer, IncrementalState};

/// Tolerance used when comparing resource amounts for affordability.
const COST_EPSILON: f64 = 1e-9;

/// A live game: a [`GameSpec`] plus its saveable [`IncrementalState`].
#[derive(Clone, Debug)]
pub struct Clicker {
    /// Game rules and economy definitions.
    pub spec: GameSpec,
    /// Saveable runtime state.
    pub state: IncrementalState,
}

/// What one primary click did.
#[derive(Clone, Debug, PartialEq)]
pub struct ClickOutcome {
    /// Resource granted.
    pub resource: ResourceId,
    /// Amount granted.
    pub amount: f64,
    /// Achievements newly unlocked by the click.
    pub unlocked_achievements: Vec<AchievementId>,
}

/// What one simulation step did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TickOutcome {
    /// Total resources produced during the step, keyed by resource.
    pub produced: BTreeMap<ResourceId, f64>,
    /// Buffs that expired during the step.
    pub expired_buffs: Vec<BuffId>,
    /// Events that spawned during the step.
    pub spawned_events: Vec<EventId>,
    /// Events that expired unconsumed during the step.
    pub expired_events: Vec<EventId>,
    /// Achievements newly unlocked by the step.
    pub unlocked_achievements: Vec<AchievementId>,
}

/// A successful producer purchase.
#[derive(Clone, Debug, PartialEq)]
pub struct ProducerPurchase {
    /// Producer bought.
    pub id: ProducerId,
    /// Total owned count after the purchase.
    pub owned: u64,
    /// Cost paid.
    pub cost: Vec<Cost>,
    /// Achievements newly unlocked by the purchase.
    pub unlocked_achievements: Vec<AchievementId>,
}

/// A successful upgrade purchase.
#[derive(Clone, Debug, PartialEq)]
pub struct UpgradePurchase {
    /// Upgrade bought.
    pub id: UpgradeId,
    /// Purchased level after the purchase.
    pub level: u32,
    /// Cost paid.
    pub cost: Vec<Cost>,
    /// Achievements newly unlocked by the purchase.
    pub unlocked_achievements: Vec<AchievementId>,
}

/// A consumed timed event and the reward it granted.
#[derive(Clone, Debug, PartialEq)]
pub struct EventOutcome {
    /// Event that was consumed.
    pub event: EventId,
    /// Name of the chosen weighted reward.
    pub reward: String,
    /// Resources granted, as pairs of resource ID and amount.
    pub granted: Vec<(ResourceId, f64)>,
    /// Buffs granted or refreshed.
    pub buffs: Vec<BuffId>,
    /// Achievements newly unlocked by consuming the event.
    pub unlocked_achievements: Vec<AchievementId>,
}

/// The result of ascending.
#[derive(Clone, Debug, PartialEq)]
pub struct PrestigeOutcome {
    /// Prestige level after ascending.
    pub level: f64,
    /// Prestige levels gained.
    pub gained: f64,
    /// Resource holding the prestige currency.
    pub currency: ResourceId,
    /// Buffs removed by the reset.
    pub expired_buffs: Vec<BuffId>,
    /// Achievements newly unlocked after the reset.
    pub unlocked_achievements: Vec<AchievementId>,
}

/// Why a producer or upgrade purchase failed.
#[derive(Clone, Debug, PartialEq)]
pub enum PurchaseError {
    /// No producer with this ID exists in the spec.
    UnknownProducer(ProducerId),
    /// No upgrade with this ID exists in the spec.
    UnknownUpgrade(UpgradeId),
    /// A requirement for the purchase is not met.
    Locked,
    /// The upgrade has already reached its maximum level.
    AlreadyOwned,
    /// The player is short of one or more resources.
    CannotAfford {
        /// Shortfall per resource.
        missing: Vec<Cost>,
    },
}

impl fmt::Display for PurchaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownProducer(id) => write!(f, "unknown producer: {id}"),
            Self::UnknownUpgrade(id) => write!(f, "unknown upgrade: {id}"),
            Self::Locked => write!(f, "locked"),
            Self::AlreadyOwned => write!(f, "already fully owned"),
            Self::CannotAfford { missing } => {
                let parts: Vec<String> = missing
                    .iter()
                    .map(|cost| format!("{} {}", cost.amount, cost.resource))
                    .collect();
                write!(f, "cannot afford: {}", parts.join(", "))
            }
        }
    }
}

impl std::error::Error for PurchaseError {}

/// Why consuming a timed event failed.
#[derive(Clone, Debug, PartialEq)]
pub enum EventError {
    /// No event with this ID exists in the spec.
    UnknownEvent(EventId),
    /// No event with this ID is currently waiting to be consumed.
    NoPendingEvent,
    /// The event has no reward option with a positive weight.
    NoReward,
}

impl fmt::Display for EventError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownEvent(id) => write!(f, "unknown event: {id}"),
            Self::NoPendingEvent => write!(f, "no event is waiting to be consumed"),
            Self::NoReward => write!(f, "event has no reward with a positive weight"),
        }
    }
}

impl std::error::Error for EventError {}

/// Why ascending failed.
#[derive(Clone, Debug, PartialEq)]
pub enum PrestigeError {
    /// The game has no prestige layer configured.
    NotAvailable,
    /// Ascending would not increase the prestige level.
    NoGain,
}

impl fmt::Display for PrestigeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAvailable => write!(f, "this game has no prestige layer"),
            Self::NoGain => write!(f, "ascending would not grant any prestige currency"),
        }
    }
}

impl std::error::Error for PrestigeError {}

impl Clicker {
    /// Create a fresh run for `spec` with default state.
    pub fn new(spec: GameSpec) -> Self {
        let mut state = IncrementalState::default();
        state.sanitize(&spec);
        Self { spec, state }
    }

    /// Create a fresh run using `seed` for random event timers.
    pub fn with_seed(spec: GameSpec, seed: u64) -> Self {
        let mut state = IncrementalState {
            rng: Rng::new(seed),
            ..IncrementalState::default()
        };
        state.sanitize(&spec);
        Self { spec, state }
    }

    /// Load a saved state, repairing it against the current spec.
    pub fn from_state(spec: GameSpec, mut state: IncrementalState) -> Self {
        state.sanitize(&spec);
        Self { spec, state }
    }

    /// Repair the current state against the spec.
    pub fn sanitize(&mut self) {
        self.state.sanitize(&self.spec);
    }

    fn effects(&self) -> Vec<Effect> {
        let mut effects = Vec::new();
        for def in &self.spec.upgrades {
            let count = self.state.upgrade_count(&def.id);
            for _ in 0..count {
                effects.extend(def.effects.iter().cloned());
            }
        }
        for def in &self.spec.achievements {
            if self.state.achievements.contains(&def.id) {
                effects.extend(def.effects.iter().cloned());
            }
        }
        for buff in &self.state.buffs {
            effects.extend(buff.effects.iter().cloned());
        }
        if let Some(hook) = self.spec.dynamic_effects {
            effects.extend(hook(&self.state));
        }
        effects
    }

    /// The amount one click currently grants, after click modifiers.
    pub fn click_power(&self) -> f64 {
        let effects = self.effects();
        fold_modifiers(
            &effects,
            |effect| match effect {
                Effect::Click(op) => Some(*op),
                _ => None,
            },
            self.spec.click.base_amount,
        )
    }

    /// Total production per second for every resource, after modifiers.
    pub fn production_per_second(&self) -> BTreeMap<ResourceId, f64> {
        let effects = self.effects();
        let global = fold_modifiers(
            &effects,
            |effect| match effect {
                Effect::GlobalOutput(op) => Some(*op),
                _ => None,
            },
            1.0,
        );
        let mut rates: BTreeMap<ResourceId, f64> = BTreeMap::new();
        if global <= 0.0 {
            return rates;
        }
        for def in &self.spec.producers {
            let owned = self.state.producer_count(&def.id) as f64;
            if owned <= 0.0 {
                continue;
            }
            for output in &def.base_output {
                let per_unit = fold_modifiers(
                    &effects,
                    |effect| match effect {
                        Effect::ProducerOutput { producer, op }
                            if producer
                                .as_deref()
                                .is_none_or(|target| target == def.id.as_str()) =>
                        {
                            Some(*op)
                        }
                        _ => None,
                    },
                    output.amount_per_second,
                );
                let rate = per_unit * owned * global;
                if rate > 0.0 {
                    *rates.entry(output.resource.clone()).or_insert(0.0) += rate;
                }
            }
        }
        rates
    }

    /// The current cost of the next unit of a producer, including cost
    /// modifiers.
    pub fn producer_cost(&self, id: &str) -> Option<Vec<Cost>> {
        let def = self.spec.producer(id)?;
        let effects = self.effects();
        let multiplier = fold_modifiers(
            &effects,
            |effect| match effect {
                Effect::Cost { producer, op }
                    if producer.as_deref().is_none_or(|target| target == id) =>
                {
                    Some(*op)
                }
                _ => None,
            },
            1.0,
        );
        let growth = if def.cost_growth.is_finite() {
            def.cost_growth.max(0.0)
        } else {
            1.0
        };
        let scale = growth.powf(self.state.producer_count(id) as f64) * multiplier;
        Some(
            def.base_cost
                .iter()
                .map(|cost| Cost {
                    resource: cost.resource.clone(),
                    amount: round_cost(cost.amount * scale, def.cost_rounding),
                })
                .collect(),
        )
    }

    /// The current cost of the next level of upgrade `id`, or `None` if it is
    /// unknown.
    pub fn upgrade_cost(&self, id: &str) -> Option<Vec<Cost>> {
        let def = self.spec.upgrade(id)?;
        Some(def.cost_at(self.state.upgrade_count(id)))
    }

    /// Whether the current resources cover every cost in `costs`.
    pub fn can_afford(&self, costs: &[Cost]) -> bool {
        self.missing_costs(costs).is_empty()
    }

    fn missing_costs(&self, costs: &[Cost]) -> Vec<Cost> {
        costs
            .iter()
            .filter_map(|cost| {
                let shortfall = cost.amount - self.state.resource(&cost.resource);
                if shortfall > COST_EPSILON {
                    Some(Cost {
                        resource: cost.resource.clone(),
                        amount: shortfall,
                    })
                } else {
                    None
                }
            })
            .collect()
    }

    fn pay(&mut self, costs: &[Cost]) {
        for cost in costs {
            let current = self
                .state
                .resources
                .entry(cost.resource.clone())
                .or_insert(0.0);
            *current = (*current - cost.amount).max(0.0);
            let spent = self
                .state
                .stats
                .lifetime_spent
                .entry(cost.resource.clone())
                .or_insert(0.0);
            *spent += cost.amount;
        }
    }

    fn grant(&mut self, resource: &str, amount: f64) {
        if !amount.is_finite() || amount <= 0.0 {
            return;
        }
        let current = self
            .state
            .resources
            .entry(resource.to_string())
            .or_insert(0.0);
        let next = *current + amount;
        *current = if next.is_finite() { next } else { f64::MAX };

        let earned = self
            .state
            .stats
            .lifetime_earned
            .entry(resource.to_string())
            .or_insert(0.0);
        let next = *earned + amount;
        *earned = if next.is_finite() { next } else { f64::MAX };
    }

    /// Whether producer `id` is unlocked and affordable.
    pub fn can_buy_producer(&self, id: &str) -> bool {
        let Some(def) = self.spec.producer(id) else {
            return false;
        };
        if let Some(unlock) = &def.unlock {
            if !unlock.met(&self.state) {
                return false;
            }
        }
        self.producer_cost(id)
            .is_some_and(|costs| self.can_afford(&costs))
    }

    /// Whether upgrade `id` meets its requirements and is affordable.
    pub fn can_buy_upgrade(&self, id: &str) -> bool {
        let Some(def) = self.spec.upgrade(id) else {
            return false;
        };
        if self.state.upgrade_count(id) >= def.max_times() {
            return false;
        }
        if !def.requires.iter().all(|req| req.met(&self.state)) {
            return false;
        }
        self.upgrade_cost(id)
            .is_some_and(|costs| self.can_afford(&costs))
    }

    /// Producers whose unlock requirement is met.
    pub fn available_producers(&self) -> Vec<&ProducerDef> {
        self.spec
            .producers
            .iter()
            .filter(|def| {
                def.unlock
                    .as_ref()
                    .is_none_or(|requirement| requirement.met(&self.state))
            })
            .collect()
    }

    /// Upgrades whose requirements are met and which can still be bought.
    pub fn available_upgrades(&self) -> Vec<&UpgradeDef> {
        self.spec
            .upgrades
            .iter()
            .filter(|def| {
                self.state.upgrade_count(&def.id) < def.max_times()
                    && def.requires.iter().all(|req| req.met(&self.state))
            })
            .collect()
    }

    /// Buy one unit of producer `id` and return what changed.
    pub fn buy_producer(&mut self, id: &str) -> Result<ProducerPurchase, PurchaseError> {
        let Some(def) = self.spec.producer(id) else {
            return Err(PurchaseError::UnknownProducer(id.to_string()));
        };
        if let Some(unlock) = &def.unlock {
            if !unlock.met(&self.state) {
                return Err(PurchaseError::Locked);
            }
        }
        let cost = self
            .producer_cost(id)
            .ok_or_else(|| PurchaseError::UnknownProducer(id.to_string()))?;
        let missing = self.missing_costs(&cost);
        if !missing.is_empty() {
            return Err(PurchaseError::CannotAfford { missing });
        }
        self.pay(&cost);
        let owned = {
            let entry = self.state.producers.entry(id.to_string()).or_insert(0);
            *entry = entry.saturating_add(1);
            *entry
        };
        self.state.stats.purchases = self.state.stats.purchases.saturating_add(1);
        let unlocked_achievements = self.unlock_achievements();
        Ok(ProducerPurchase {
            id: id.to_string(),
            owned,
            cost,
            unlocked_achievements,
        })
    }

    /// Buy one level of upgrade `id` and return what changed.
    pub fn buy_upgrade(&mut self, id: &str) -> Result<UpgradePurchase, PurchaseError> {
        let Some(def) = self.spec.upgrade(id) else {
            return Err(PurchaseError::UnknownUpgrade(id.to_string()));
        };
        if self.state.upgrade_count(id) >= def.max_times() {
            return Err(PurchaseError::AlreadyOwned);
        }
        if !def.requires.iter().all(|req| req.met(&self.state)) {
            return Err(PurchaseError::Locked);
        }
        let cost = self
            .upgrade_cost(id)
            .ok_or_else(|| PurchaseError::UnknownUpgrade(id.to_string()))?;
        let missing = self.missing_costs(&cost);
        if !missing.is_empty() {
            return Err(PurchaseError::CannotAfford { missing });
        }
        self.pay(&cost);
        let level = {
            let entry = self.state.upgrades.entry(id.to_string()).or_insert(0);
            *entry = entry.saturating_add(1);
            *entry
        };
        self.state.stats.purchases = self.state.stats.purchases.saturating_add(1);
        let unlocked_achievements = self.unlock_achievements();
        Ok(UpgradePurchase {
            id: id.to_string(),
            level,
            cost,
            unlocked_achievements,
        })
    }

    /// Perform a primary click (for example, baking one cookie).
    pub fn click(&mut self) -> ClickOutcome {
        let resource = self.spec.click.resource.clone();
        let amount = self.click_power();
        self.grant(&resource, amount);
        self.state.stats.clicks = self.state.stats.clicks.saturating_add(1);
        let unlocked_achievements = self.unlock_achievements();
        ClickOutcome {
            resource,
            amount,
            unlocked_achievements,
        }
    }

    /// Advance by one step, clamped to the spec's `max_step`.
    pub fn tick(&mut self, dt: f64) -> TickOutcome {
        let mut outcome = TickOutcome::default();
        if !dt.is_finite() || dt <= 0.0 {
            return outcome;
        }
        let dt = dt.min(self.spec.step.effective_max_step());
        self.state.stats.play_time += dt;

        let rates = self.production_per_second();
        for (resource, rate) in rates {
            let gain = rate * dt;
            if gain > 0.0 && gain.is_finite() {
                self.grant(&resource, gain);
                *outcome.produced.entry(resource).or_insert(0.0) += gain;
            }
        }

        let mut expired_buffs = Vec::new();
        self.state.buffs.retain_mut(|buff| {
            buff.remaining -= dt;
            if buff.remaining > 0.0 {
                true
            } else {
                expired_buffs.push(buff.id.clone());
                false
            }
        });
        outcome.expired_buffs = expired_buffs;

        for def in &self.spec.events {
            let interval = sanitize_interval(def.interval);
            if !self.state.events.contains_key(&def.id) {
                let next_in = self.state.rng.range(interval.0, interval.1);
                self.state.events.insert(
                    def.id.clone(),
                    EventTimer {
                        next_in,
                        pending_remaining: None,
                    },
                );
            }
            let lifetime = if def.lifetime.is_finite() {
                def.lifetime.max(0.0)
            } else {
                0.0
            };
            let mut spawned = false;
            let mut expired = false;
            if let Some(timer) = self.state.events.get_mut(&def.id) {
                if let Some(remaining) = timer.pending_remaining.as_mut() {
                    *remaining -= dt;
                    if *remaining <= 0.0 {
                        timer.pending_remaining = None;
                        expired = true;
                    }
                } else {
                    timer.next_in -= dt;
                    if timer.next_in <= 0.0 {
                        timer.pending_remaining = Some(lifetime);
                        spawned = true;
                    }
                }
            }
            if spawned {
                let next_in = self.state.rng.range(interval.0, interval.1);
                if let Some(timer) = self.state.events.get_mut(&def.id) {
                    timer.next_in = next_in;
                }
                outcome.spawned_events.push(def.id.clone());
            }
            if expired {
                outcome.expired_events.push(def.id.clone());
            }
        }

        outcome.unlocked_achievements = self.unlock_achievements();
        outcome
    }

    /// Advance by wall-clock seconds in fixed substeps, capped at `max_catchup`.
    pub fn advance(&mut self, seconds: f64) {
        let config = self.spec.step;
        config.advance(seconds, |step| {
            self.tick(step);
        });
    }

    /// Seconds remaining before a pending event disappears, if it is present.
    pub fn pending_event(&self, event_id: &str) -> Option<f64> {
        self.state
            .events
            .get(event_id)
            .and_then(|timer| timer.pending_remaining)
            .filter(|remaining| *remaining > 0.0)
    }

    /// All events currently waiting to be consumed.
    pub fn pending_event_ids(&self) -> Vec<&str> {
        self.spec
            .events
            .iter()
            .filter(|def| self.pending_event(&def.id).is_some())
            .map(|def| def.id.as_str())
            .collect()
    }

    /// Buffs currently active on the run.
    pub fn active_buffs(&self) -> &[ActiveBuff] {
        &self.state.buffs
    }

    /// Consume a pending timed event and apply one of its weighted rewards.
    pub fn consume_event(&mut self, event_id: &str) -> Result<EventOutcome, EventError> {
        let Some(def) = self.spec.event(event_id).cloned() else {
            return Err(EventError::UnknownEvent(event_id.to_string()));
        };
        let had_pending = self
            .state
            .events
            .get_mut(event_id)
            .and_then(|timer| timer.pending_remaining.take())
            .is_some_and(|remaining| remaining > 0.0);
        if !had_pending {
            return Err(EventError::NoPendingEvent);
        }

        let weights: Vec<f64> = def.rewards.iter().map(|reward| reward.weight).collect();
        let Some(index) = self.state.rng.weighted_index(&weights) else {
            return Err(EventError::NoReward);
        };
        let chosen = def.rewards[index].clone();

        let mut granted = Vec::new();
        let mut buffs = Vec::new();
        for reward in chosen.rewards {
            match reward {
                Reward::Buff {
                    id,
                    name,
                    duration,
                    effects,
                } => {
                    if duration > 0.0 {
                        match self.state.buffs.iter_mut().find(|buff| buff.id == id) {
                            Some(existing) => {
                                existing.remaining = existing.remaining.max(duration);
                                existing.name = name;
                                existing.effects = effects;
                            }
                            None => self.state.buffs.push(ActiveBuff {
                                id: id.clone(),
                                name,
                                remaining: duration,
                                effects,
                            }),
                        }
                        buffs.push(id);
                    }
                }
                Reward::GrantResource { resource, amount } => {
                    let amount = amount.max(0.0);
                    self.grant(&resource, amount);
                    granted.push((resource, amount));
                }
                Reward::GrantFraction {
                    resource,
                    fraction,
                    flat,
                    max,
                } => {
                    let current = self.state.resource(&resource);
                    let mut amount = current * fraction.max(0.0);
                    if let Some(cap) = max {
                        amount = amount.min(cap.max(0.0));
                    }
                    let amount = (amount + flat.max(0.0)).max(0.0);
                    self.grant(&resource, amount);
                    granted.push((resource, amount));
                }
            }
        }

        let unlocked_achievements = self.unlock_achievements();
        Ok(EventOutcome {
            event: def.id,
            reward: chosen.name,
            granted,
            buffs,
            unlocked_achievements,
        })
    }

    /// Unlock every achievement whose condition is now met.
    pub fn unlock_achievements(&mut self) -> Vec<AchievementId> {
        let mut newly = Vec::new();
        for index in 0..self.spec.achievements.len() {
            let def = &self.spec.achievements[index];
            if self.state.achievements.contains(&def.id) {
                continue;
            }
            if def.condition.met(&self.state) {
                self.state.achievements.insert(def.id.clone());
                newly.push(def.id.clone());
            }
        }
        newly
    }

    /// Achievements for display, including locked ones.
    pub fn achievements(&self) -> &[AchievementDef] {
        &self.spec.achievements
    }

    /// Ascend: reset the run, keep achievements and persistent upgrades, and
    /// add newly earned prestige currency.
    pub fn ascend(&mut self) -> Result<PrestigeOutcome, PrestigeError> {
        let Some(prestige) = self.spec.prestige.clone() else {
            return Err(PrestigeError::NotAvailable);
        };
        let earned = self.state.stats.earned(&prestige.tracked_resource);
        let raw_level = (prestige.level_formula)(earned);
        if !raw_level.is_finite() {
            return Err(PrestigeError::NoGain);
        }
        let new_level = raw_level.floor().max(self.state.prestige.level);
        if new_level <= self.state.prestige.level {
            return Err(PrestigeError::NoGain);
        }
        let gained = new_level - self.state.prestige.level;
        self.state.prestige.level = new_level;
        self.state.prestige.ascensions = self.state.prestige.ascensions.saturating_add(1);

        let kept_currency = self.state.resource(&prestige.currency) + gained;
        self.state.resources.clear();
        for def in &self.spec.resources {
            let amount = if def.id == prestige.currency {
                kept_currency
            } else if def.starting_amount.is_finite() {
                def.starting_amount.max(0.0)
            } else {
                0.0
            };
            self.state.resources.insert(def.id.clone(), amount);
        }
        self.state
            .resources
            .entry(prestige.currency.clone())
            .or_insert(kept_currency);
        self.state
            .resources
            .entry(self.spec.click.resource.clone())
            .or_insert(0.0);

        self.state.producers.clear();
        let persistent: BTreeSet<UpgradeId> = self
            .spec
            .upgrades
            .iter()
            .filter(|def| def.persistent)
            .map(|def| def.id.clone())
            .collect();
        self.state.upgrades.retain(|id, _| persistent.contains(id));
        let expired_buffs = self.state.buffs.drain(..).map(|buff| buff.id).collect();
        self.state.events.clear();
        for def in &self.spec.events {
            let interval = sanitize_interval(def.interval);
            let next_in = self.state.rng.range(interval.0, interval.1);
            self.state.events.insert(
                def.id.clone(),
                EventTimer {
                    next_in,
                    pending_remaining: None,
                },
            );
        }

        let unlocked_achievements = self.unlock_achievements();
        Ok(PrestigeOutcome {
            level: new_level,
            gained,
            currency: prestige.currency,
            expired_buffs,
            unlocked_achievements,
        })
    }
}

fn fold_modifiers(
    effects: &[Effect],
    select: impl Fn(&Effect) -> Option<ModifierOp>,
    base: f64,
) -> f64 {
    let mut adds = 0.0;
    let mut mult = 1.0;
    for effect in effects {
        if let Some(op) = select(effect) {
            match op {
                ModifierOp::Add(value) if value.is_finite() => adds += value,
                ModifierOp::Multiply(value) if value.is_finite() => mult *= value,
                _ => {}
            }
        }
    }
    ((base + adds) * mult).max(0.0)
}
