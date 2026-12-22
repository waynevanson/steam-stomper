//! Declarative game definitions: resources, producers, upgrades, achievements,
//! prestige, and timed events.
//!
//! A [`GameSpec`] is plain data (plus a couple of function hooks for non-linear
//! rules). Games describe their economy once and the [`crate::Clicker`] engine
//! runs it: clicking, production, purchases, modifiers, achievements, ascension,
//! and timed events.

use serde::{Deserialize, Serialize};

use crate::state::IncrementalState;
use crate::step::StepConfig;

pub type ResourceId = String;
pub type ProducerId = String;
pub type UpgradeId = String;
pub type AchievementId = String;
pub type EventId = String;
pub type BuffId = String;

/// One resource cost, e.g. 15 cookies.
#[derive(Clone, Debug, PartialEq)]
pub struct Cost {
    pub resource: ResourceId,
    pub amount: f64,
}

impl Cost {
    pub fn new(resource: impl Into<ResourceId>, amount: f64) -> Self {
        Self {
            resource: resource.into(),
            amount,
        }
    }
}

/// One resource stream produced by a producer, per unit owned, per second.
#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    pub resource: ResourceId,
    pub amount_per_second: f64,
}

impl Output {
    pub fn new(resource: impl Into<ResourceId>, amount_per_second: f64) -> Self {
        Self {
            resource: resource.into(),
            amount_per_second,
        }
    }
}

/// How a computed cost is rounded after growth and cost modifiers are applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CostRounding {
    Exact,
    Ceil,
    Floor,
    Nearest,
}

pub(crate) fn round_cost(value: f64, rounding: CostRounding) -> f64 {
    let value = if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    };
    match rounding {
        CostRounding::Exact => value,
        CostRounding::Ceil => value.ceil(),
        CostRounding::Floor => value.floor(),
        CostRounding::Nearest => value.round(),
    }
}

pub(crate) fn sanitize_interval(interval: (f64, f64)) -> (f64, f64) {
    let min = if interval.0.is_finite() {
        interval.0.max(0.0)
    } else {
        0.0
    };
    let max = if interval.1.is_finite() {
        interval.1.max(min)
    } else {
        min
    };
    (min, max)
}

/// A named store of value the game tracks, such as cookies or coal.
#[derive(Clone, Debug)]
pub struct ResourceDef {
    pub id: ResourceId,
    pub name: String,
    pub description: String,
    pub starting_amount: f64,
}

impl ResourceDef {
    pub fn new(id: impl Into<ResourceId>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: String::new(),
            starting_amount: 0.0,
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    pub fn with_starting_amount(mut self, amount: f64) -> Self {
        self.starting_amount = amount.max(0.0);
        self
    }
}

/// What one click (the primary button) does.
#[derive(Clone, Debug)]
pub struct ClickDef {
    pub resource: ResourceId,
    pub base_amount: f64,
    pub action_label: String,
}

impl ClickDef {
    pub fn new(
        resource: impl Into<ResourceId>,
        base_amount: f64,
        action_label: impl Into<String>,
    ) -> Self {
        Self {
            resource: resource.into(),
            base_amount,
            action_label: action_label.into(),
        }
    }
}

/// A prerequisite checked against the current state before a purchase or
/// display is allowed. A list of requirements means all must be met.
#[derive(Clone, Debug)]
pub enum Requirement {
    ResourceAtLeast { resource: ResourceId, amount: f64 },
    ResourceEarnedAtLeast { resource: ResourceId, amount: f64 },
    ProducerAtLeast { producer: ProducerId, count: u64 },
    TotalProducersAtLeast { count: u64 },
    AchievementUnlocked { achievement: AchievementId },
    PrestigeLevelAtLeast { level: f64 },
}

impl Requirement {
    pub fn resource_at_least(resource: impl Into<ResourceId>, amount: f64) -> Self {
        Self::ResourceAtLeast {
            resource: resource.into(),
            amount,
        }
    }

    pub fn earned_at_least(resource: impl Into<ResourceId>, amount: f64) -> Self {
        Self::ResourceEarnedAtLeast {
            resource: resource.into(),
            amount,
        }
    }

    pub fn producer_at_least(producer: impl Into<ProducerId>, count: u64) -> Self {
        Self::ProducerAtLeast {
            producer: producer.into(),
            count,
        }
    }

    pub fn total_producers_at_least(count: u64) -> Self {
        Self::TotalProducersAtLeast { count }
    }

    pub fn achievement_unlocked(achievement: impl Into<AchievementId>) -> Self {
        Self::AchievementUnlocked {
            achievement: achievement.into(),
        }
    }

    pub fn prestige_level_at_least(level: f64) -> Self {
        Self::PrestigeLevelAtLeast { level }
    }

    pub fn met(&self, state: &IncrementalState) -> bool {
        match self {
            Self::ResourceAtLeast { resource, amount } => state.resource(resource) >= *amount,
            Self::ResourceEarnedAtLeast { resource, amount } => {
                state.stats.earned(resource) >= *amount
            }
            Self::ProducerAtLeast { producer, count } => state.producer_count(producer) >= *count,
            Self::TotalProducersAtLeast { count } => state.total_producers() >= *count,
            Self::AchievementUnlocked { achievement } => state.has_achievement(achievement),
            Self::PrestigeLevelAtLeast { level } => state.prestige.level >= *level,
        }
    }
}

/// A repeatable producer, such as a Cookie Clicker building.
///
/// Buying one increases its owned count by one. Its cost is
/// `base_cost * cost_growth^owned` (rounded by `cost_rounding`), and each one
/// produces `base_output` per second before modifiers.
#[derive(Clone, Debug)]
pub struct ProducerDef {
    pub id: ProducerId,
    pub name: String,
    pub description: String,
    pub base_cost: Vec<Cost>,
    pub cost_growth: f64,
    pub cost_rounding: CostRounding,
    pub base_output: Vec<Output>,
    pub unlock: Option<Requirement>,
}

impl ProducerDef {
    pub fn new(
        id: impl Into<ProducerId>,
        name: impl Into<String>,
        base_cost: Cost,
        base_output: Output,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: String::new(),
            base_cost: vec![base_cost],
            cost_growth: 1.15,
            cost_rounding: CostRounding::Ceil,
            base_output: vec![base_output],
            unlock: None,
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    pub fn with_cost_growth(mut self, growth: f64) -> Self {
        self.cost_growth = growth;
        self
    }

    pub fn with_cost_rounding(mut self, rounding: CostRounding) -> Self {
        self.cost_rounding = rounding;
        self
    }

    pub fn with_output(mut self, output: Output) -> Self {
        self.base_output.push(output);
        self
    }

    pub fn with_unlock(mut self, requirement: Requirement) -> Self {
        self.unlock = Some(requirement);
        self
    }

    /// The unmodified cost of the next unit when `owned` are already owned.
    pub fn cost_at(&self, owned: u64) -> Vec<Cost> {
        let growth = if self.cost_growth.is_finite() {
            self.cost_growth.max(0.0)
        } else {
            1.0
        };
        let scale = growth.powf(owned as f64);
        self.base_cost
            .iter()
            .map(|cost| Cost {
                resource: cost.resource.clone(),
                amount: round_cost(cost.amount * scale, self.cost_rounding),
            })
            .collect()
    }
}

/// A modifier operator. Additive operations are summed, then multiplicative
/// operations are multiplied together: `(base + sum(adds)) * product(mults)`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum ModifierOp {
    Add(f64),
    Multiply(f64),
}

/// An effect contributed by an upgrade, achievement, buff, or dynamic hook.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Effect {
    /// Modifies the amount granted by one click.
    Click(ModifierOp),
    /// Modifies a producer's output per unit owned. `None` targets every
    /// producer.
    ProducerOutput {
        producer: Option<ProducerId>,
        op: ModifierOp,
    },
    /// Modifies all production globally. The effective multiplier starts at 1.0.
    GlobalOutput(ModifierOp),
    /// Modifies producer costs. `None` targets every producer.
    Cost {
        producer: Option<ProducerId>,
        op: ModifierOp,
    },
}

impl Effect {
    pub fn click_add(amount: f64) -> Self {
        Self::Click(ModifierOp::Add(amount))
    }

    pub fn click_multiply(factor: f64) -> Self {
        Self::Click(ModifierOp::Multiply(factor))
    }

    pub fn producer_add(producer: impl Into<ProducerId>, amount: f64) -> Self {
        Self::ProducerOutput {
            producer: Some(producer.into()),
            op: ModifierOp::Add(amount),
        }
    }

    pub fn producer_multiply(producer: impl Into<ProducerId>, factor: f64) -> Self {
        Self::ProducerOutput {
            producer: Some(producer.into()),
            op: ModifierOp::Multiply(factor),
        }
    }

    pub fn all_producers_add(amount: f64) -> Self {
        Self::ProducerOutput {
            producer: None,
            op: ModifierOp::Add(amount),
        }
    }

    pub fn all_producers_multiply(factor: f64) -> Self {
        Self::ProducerOutput {
            producer: None,
            op: ModifierOp::Multiply(factor),
        }
    }

    pub fn global_add(amount: f64) -> Self {
        Self::GlobalOutput(ModifierOp::Add(amount))
    }

    pub fn global_multiply(factor: f64) -> Self {
        Self::GlobalOutput(ModifierOp::Multiply(factor))
    }

    pub fn cost_add(amount: f64) -> Self {
        Self::Cost {
            producer: None,
            op: ModifierOp::Add(amount),
        }
    }

    pub fn cost_multiply(factor: f64) -> Self {
        Self::Cost {
            producer: None,
            op: ModifierOp::Multiply(factor),
        }
    }

    pub fn producer_cost_multiply(producer: impl Into<ProducerId>, factor: f64) -> Self {
        Self::Cost {
            producer: Some(producer.into()),
            op: ModifierOp::Multiply(factor),
        }
    }
}

/// A purchasable upgrade. By default an upgrade can be bought once; set
/// `max_times` to make it repeatable (its effects apply once per level and its
/// cost grows by `cost_growth` per level).
#[derive(Clone, Debug)]
pub struct UpgradeDef {
    pub id: UpgradeId,
    pub name: String,
    pub description: String,
    pub cost: Vec<Cost>,
    pub requires: Vec<Requirement>,
    pub effects: Vec<Effect>,
    pub max_times: Option<u32>,
    pub cost_growth: f64,
    pub cost_rounding: CostRounding,
    /// Persistent upgrades survive prestige resets (for example, upgrades
    /// bought with a prestige currency).
    pub persistent: bool,
}

impl UpgradeDef {
    pub fn new(
        id: impl Into<UpgradeId>,
        name: impl Into<String>,
        cost: impl IntoIterator<Item = Cost>,
        effects: impl IntoIterator<Item = Effect>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: String::new(),
            cost: cost.into_iter().collect(),
            requires: Vec::new(),
            effects: effects.into_iter().collect(),
            max_times: None,
            cost_growth: 1.0,
            cost_rounding: CostRounding::Ceil,
            persistent: false,
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    pub fn with_requirement(mut self, requirement: Requirement) -> Self {
        self.requires.push(requirement);
        self
    }

    pub fn with_requirements(
        mut self,
        requirements: impl IntoIterator<Item = Requirement>,
    ) -> Self {
        self.requires.extend(requirements);
        self
    }

    pub fn with_max_times(mut self, max_times: u32) -> Self {
        self.max_times = Some(max_times);
        self
    }

    pub fn with_cost_growth(mut self, growth: f64) -> Self {
        self.cost_growth = growth;
        self
    }

    pub fn with_cost_rounding(mut self, rounding: CostRounding) -> Self {
        self.cost_rounding = rounding;
        self
    }

    pub fn persistent(mut self) -> Self {
        self.persistent = true;
        self
    }

    /// How many times this upgrade may be bought in total.
    pub fn max_times(&self) -> u32 {
        self.max_times.unwrap_or(1)
    }

    /// The cost of the next level when `owned` levels have been bought.
    pub fn cost_at(&self, owned: u32) -> Vec<Cost> {
        let growth = if self.cost_growth.is_finite() {
            self.cost_growth.max(0.0)
        } else {
            1.0
        };
        let scale = growth.powf(owned as f64);
        self.cost
            .iter()
            .map(|cost| Cost {
                resource: cost.resource.clone(),
                amount: round_cost(cost.amount * scale, self.cost_rounding),
            })
            .collect()
    }
}

/// A threshold that unlocks an achievement automatically.
#[derive(Clone, Debug)]
pub enum AchievementCondition {
    ResourceEarnedAtLeast { resource: ResourceId, amount: f64 },
    ResourceAtLeast { resource: ResourceId, amount: f64 },
    ClickCountAtLeast { count: u64 },
    ProducerAtLeast { producer: ProducerId, count: u64 },
    TotalProducersAtLeast { count: u64 },
    PrestigeLevelAtLeast { level: f64 },
}

impl AchievementCondition {
    pub fn earned_at_least(resource: impl Into<ResourceId>, amount: f64) -> Self {
        Self::ResourceEarnedAtLeast {
            resource: resource.into(),
            amount,
        }
    }

    pub fn resource_at_least(resource: impl Into<ResourceId>, amount: f64) -> Self {
        Self::ResourceAtLeast {
            resource: resource.into(),
            amount,
        }
    }

    pub fn clicks_at_least(count: u64) -> Self {
        Self::ClickCountAtLeast { count }
    }

    pub fn producer_at_least(producer: impl Into<ProducerId>, count: u64) -> Self {
        Self::ProducerAtLeast {
            producer: producer.into(),
            count,
        }
    }

    pub fn total_producers_at_least(count: u64) -> Self {
        Self::TotalProducersAtLeast { count }
    }

    pub fn prestige_level_at_least(level: f64) -> Self {
        Self::PrestigeLevelAtLeast { level }
    }

    pub fn met(&self, state: &IncrementalState) -> bool {
        match self {
            Self::ResourceEarnedAtLeast { resource, amount } => {
                state.stats.earned(resource) >= *amount
            }
            Self::ResourceAtLeast { resource, amount } => state.resource(resource) >= *amount,
            Self::ClickCountAtLeast { count } => state.stats.clicks >= *count,
            Self::ProducerAtLeast { producer, count } => state.producer_count(producer) >= *count,
            Self::TotalProducersAtLeast { count } => state.total_producers() >= *count,
            Self::PrestigeLevelAtLeast { level } => state.prestige.level >= *level,
        }
    }
}

/// An achievement that unlocks once its condition is met. Its effects stay
/// active forever, including across prestige resets.
#[derive(Clone, Debug)]
pub struct AchievementDef {
    pub id: AchievementId,
    pub name: String,
    pub description: String,
    pub condition: AchievementCondition,
    pub effects: Vec<Effect>,
}

impl AchievementDef {
    pub fn new(
        id: impl Into<AchievementId>,
        name: impl Into<String>,
        condition: AchievementCondition,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: String::new(),
            condition,
            effects: Vec::new(),
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    pub fn with_effect(mut self, effect: Effect) -> Self {
        self.effects.push(effect);
        self
    }

    pub fn with_effects(mut self, effects: impl IntoIterator<Item = Effect>) -> Self {
        self.effects.extend(effects);
        self
    }
}

/// A prestige/ascension layer: resets the run and grants a permanent currency
/// based on lifetime earnings.
#[derive(Clone, Debug)]
pub struct PrestigeDef {
    /// Resource that stores the spendable prestige currency.
    pub currency: ResourceId,
    /// Resource whose lifetime earnings feed the level formula.
    pub tracked_resource: ResourceId,
    pub name: String,
    /// Maps lifetime earnings of `tracked_resource` to total prestige level.
    pub level_formula: fn(f64) -> f64,
}

impl PrestigeDef {
    pub fn new(
        currency: impl Into<ResourceId>,
        tracked_resource: impl Into<ResourceId>,
        level_formula: fn(f64) -> f64,
    ) -> Self {
        Self {
            currency: currency.into(),
            tracked_resource: tracked_resource.into(),
            name: "Prestige".to_string(),
            level_formula,
        }
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
}

/// One possible reward from consuming a timed event.
#[derive(Clone, Debug)]
pub enum Reward {
    /// Temporarily applies effects for `duration` seconds.
    Buff {
        id: BuffId,
        name: String,
        duration: f64,
        effects: Vec<Effect>,
    },
    /// Grants a flat amount of a resource.
    GrantResource { resource: ResourceId, amount: f64 },
    /// Grants `min(max, current * fraction) + flat`, for rewards such as Cookie
    /// Clicker's Lucky golden cookie.
    GrantFraction {
        resource: ResourceId,
        fraction: f64,
        flat: f64,
        max: Option<f64>,
    },
}

impl Reward {
    pub fn buff(
        id: impl Into<BuffId>,
        name: impl Into<String>,
        duration: f64,
        effects: impl IntoIterator<Item = Effect>,
    ) -> Self {
        Self::Buff {
            id: id.into(),
            name: name.into(),
            duration: duration.max(0.0),
            effects: effects.into_iter().collect(),
        }
    }

    pub fn grant(resource: impl Into<ResourceId>, amount: f64) -> Self {
        Self::GrantResource {
            resource: resource.into(),
            amount: amount.max(0.0),
        }
    }

    pub fn grant_fraction(
        resource: impl Into<ResourceId>,
        fraction: f64,
        flat: f64,
        max: Option<f64>,
    ) -> Self {
        Self::GrantFraction {
            resource: resource.into(),
            fraction: fraction.max(0.0),
            flat: flat.max(0.0),
            max,
        }
    }
}

/// A named reward option chosen with a probability proportional to `weight`.
#[derive(Clone, Debug)]
pub struct WeightedReward {
    pub weight: f64,
    pub name: String,
    pub rewards: Vec<Reward>,
}

impl WeightedReward {
    pub fn new(
        weight: f64,
        name: impl Into<String>,
        rewards: impl IntoIterator<Item = Reward>,
    ) -> Self {
        Self {
            weight,
            name: name.into(),
            rewards: rewards.into_iter().collect(),
        }
    }
}

/// A timed event that appears periodically (like a golden cookie), waits for
/// the player to consume it within `lifetime` seconds, and grants one of its
/// weighted rewards.
#[derive(Clone, Debug)]
pub struct TimedEventDef {
    pub id: EventId,
    pub name: String,
    pub description: String,
    /// Minimum and maximum seconds between spawns.
    pub interval: (f64, f64),
    /// Seconds the event remains available before it disappears.
    pub lifetime: f64,
    pub rewards: Vec<WeightedReward>,
}

impl TimedEventDef {
    pub fn new(
        id: impl Into<EventId>,
        name: impl Into<String>,
        interval: (f64, f64),
        lifetime: f64,
        rewards: impl IntoIterator<Item = WeightedReward>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: String::new(),
            interval,
            lifetime: lifetime.max(0.0),
            rewards: rewards.into_iter().collect(),
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }
}

/// Hook type for effects computed from the whole state each time stats are
/// evaluated (milk from achievements, prestige bonuses, synergy upgrades).
pub type DynamicEffects = fn(&IncrementalState) -> Vec<Effect>;

/// The complete declarative description of an incremental game.
#[derive(Clone, Debug)]
pub struct GameSpec {
    pub resources: Vec<ResourceDef>,
    pub click: ClickDef,
    pub producers: Vec<ProducerDef>,
    pub upgrades: Vec<UpgradeDef>,
    pub achievements: Vec<AchievementDef>,
    pub prestige: Option<PrestigeDef>,
    pub events: Vec<TimedEventDef>,
    /// Arbitrary formula hook evaluated whenever modifiers are queried.
    pub dynamic_effects: Option<DynamicEffects>,
    pub step: StepConfig,
}

impl GameSpec {
    pub fn new(click: ClickDef) -> Self {
        Self {
            resources: Vec::new(),
            click,
            producers: Vec::new(),
            upgrades: Vec::new(),
            achievements: Vec::new(),
            prestige: None,
            events: Vec::new(),
            dynamic_effects: None,
            step: StepConfig::default(),
        }
    }

    pub fn with_resource(mut self, resource: ResourceDef) -> Self {
        self.resources.push(resource);
        self
    }

    pub fn with_producer(mut self, producer: ProducerDef) -> Self {
        self.producers.push(producer);
        self
    }

    pub fn with_producers(mut self, producers: impl IntoIterator<Item = ProducerDef>) -> Self {
        self.producers.extend(producers);
        self
    }

    pub fn with_upgrade(mut self, upgrade: UpgradeDef) -> Self {
        self.upgrades.push(upgrade);
        self
    }

    pub fn with_upgrades(mut self, upgrades: impl IntoIterator<Item = UpgradeDef>) -> Self {
        self.upgrades.extend(upgrades);
        self
    }

    pub fn with_achievement(mut self, achievement: AchievementDef) -> Self {
        self.achievements.push(achievement);
        self
    }

    pub fn with_achievements(
        mut self,
        achievements: impl IntoIterator<Item = AchievementDef>,
    ) -> Self {
        self.achievements.extend(achievements);
        self
    }

    pub fn with_prestige(mut self, prestige: PrestigeDef) -> Self {
        self.prestige = Some(prestige);
        self
    }

    pub fn with_event(mut self, event: TimedEventDef) -> Self {
        self.events.push(event);
        self
    }

    pub fn with_events(mut self, events: impl IntoIterator<Item = TimedEventDef>) -> Self {
        self.events.extend(events);
        self
    }

    pub fn with_dynamic_effects(mut self, hook: DynamicEffects) -> Self {
        self.dynamic_effects = Some(hook);
        self
    }

    pub fn with_step_config(mut self, step: StepConfig) -> Self {
        self.step = step;
        self
    }

    pub fn resource(&self, id: &str) -> Option<&ResourceDef> {
        self.resources.iter().find(|def| def.id == id)
    }

    pub fn producer(&self, id: &str) -> Option<&ProducerDef> {
        self.producers.iter().find(|def| def.id == id)
    }

    pub fn upgrade(&self, id: &str) -> Option<&UpgradeDef> {
        self.upgrades.iter().find(|def| def.id == id)
    }

    pub fn achievement(&self, id: &str) -> Option<&AchievementDef> {
        self.achievements.iter().find(|def| def.id == id)
    }

    pub fn event(&self, id: &str) -> Option<&TimedEventDef> {
        self.events.iter().find(|def| def.id == id)
    }
}
