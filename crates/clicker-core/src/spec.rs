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

/// Identifier of a resource tracked by the game.
pub type ResourceId = String;
/// Identifier of a producer.
pub type ProducerId = String;
/// Identifier of an upgrade.
pub type UpgradeId = String;
/// Identifier of an achievement.
pub type AchievementId = String;
/// Identifier of a timed event.
pub type EventId = String;
/// Identifier of a temporary buff.
pub type BuffId = String;

/// One resource cost, e.g. 15 cookies.
#[derive(Clone, Debug, PartialEq)]
pub struct Cost {
    /// Resource required.
    pub resource: ResourceId,
    /// Amount required.
    pub amount: f64,
}

impl Cost {
    /// Create a cost of `amount` units of `resource`.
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
    /// Resource produced.
    pub resource: ResourceId,
    /// Units produced per second per owned unit.
    pub amount_per_second: f64,
}

impl Output {
    /// Create an output producing `amount_per_second` units of `resource` per
    /// owned unit.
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
    /// Keep the computed fractional cost.
    Exact,
    /// Round up to the next whole unit.
    Ceil,
    /// Round down to a whole unit.
    Floor,
    /// Round to the nearest whole unit.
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
    /// Identifier used in saves and requirements.
    pub id: ResourceId,
    /// Display name.
    pub name: String,
    /// Optional display description.
    pub description: String,
    /// Initial amount granted when the game starts or resets.
    pub starting_amount: f64,
}

impl ResourceDef {
    /// Create a resource with no description and a zero starting amount.
    pub fn new(id: impl Into<ResourceId>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: String::new(),
            starting_amount: 0.0,
        }
    }

    /// Set the display description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Set the non-negative starting amount.
    pub fn with_starting_amount(mut self, amount: f64) -> Self {
        self.starting_amount = amount.max(0.0);
        self
    }
}

/// What one click (the primary button) does.
#[derive(Clone, Debug)]
pub struct ClickDef {
    /// Resource granted by a click.
    pub resource: ResourceId,
    /// Amount granted per click before modifiers.
    pub base_amount: f64,
    /// Label for the click action in the UI.
    pub action_label: String,
}

impl ClickDef {
    /// Create a click action granting `base_amount` of `resource`.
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
    /// Requires at least `amount` of `resource` currently held.
    ResourceAtLeast {
        /// Resource to check.
        resource: ResourceId,
        /// Minimum amount held.
        amount: f64,
    },
    /// Requires at least `amount` of `resource` earned over the run.
    ResourceEarnedAtLeast {
        /// Resource to check.
        resource: ResourceId,
        /// Minimum lifetime amount earned.
        amount: f64,
    },
    /// Requires at least `count` units of `producer` owned.
    ProducerAtLeast {
        /// Producer to check.
        producer: ProducerId,
        /// Minimum owned count.
        count: u64,
    },
    /// Requires at least `count` producer units owned in total.
    TotalProducersAtLeast {
        /// Minimum total owned count.
        count: u64,
    },
    /// Requires `achievement` to be unlocked.
    AchievementUnlocked {
        /// Achievement that must be unlocked.
        achievement: AchievementId,
    },
    /// Requires a prestige level of at least `level`.
    PrestigeLevelAtLeast {
        /// Minimum prestige level.
        level: f64,
    },
}

impl Requirement {
    /// Require holding at least `amount` of `resource`.
    pub fn resource_at_least(resource: impl Into<ResourceId>, amount: f64) -> Self {
        Self::ResourceAtLeast {
            resource: resource.into(),
            amount,
        }
    }

    /// Require earning at least `amount` of `resource` over the run.
    pub fn earned_at_least(resource: impl Into<ResourceId>, amount: f64) -> Self {
        Self::ResourceEarnedAtLeast {
            resource: resource.into(),
            amount,
        }
    }

    /// Require owning at least `count` units of `producer`.
    pub fn producer_at_least(producer: impl Into<ProducerId>, count: u64) -> Self {
        Self::ProducerAtLeast {
            producer: producer.into(),
            count,
        }
    }

    /// Require owning at least `count` producers in total.
    pub fn total_producers_at_least(count: u64) -> Self {
        Self::TotalProducersAtLeast { count }
    }

    /// Require `achievement` to be unlocked.
    pub fn achievement_unlocked(achievement: impl Into<AchievementId>) -> Self {
        Self::AchievementUnlocked {
            achievement: achievement.into(),
        }
    }

    /// Require a prestige level of at least `level`.
    pub fn prestige_level_at_least(level: f64) -> Self {
        Self::PrestigeLevelAtLeast { level }
    }

    /// Check whether `state` satisfies this requirement.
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
    /// Identifier used in saves and effects.
    pub id: ProducerId,
    /// Display name.
    pub name: String,
    /// Optional display description.
    pub description: String,
    /// Cost of the first unit.
    pub base_cost: Vec<Cost>,
    /// Multiplier applied per owned unit (`base_cost * cost_growth^owned`).
    pub cost_growth: f64,
    /// How computed costs are rounded.
    pub cost_rounding: CostRounding,
    /// Resources produced per second per owned unit before modifiers.
    pub base_output: Vec<Output>,
    /// Optional requirement that must be met before buying.
    pub unlock: Option<Requirement>,
}

impl ProducerDef {
    /// Create a producer with one base cost and one base output. The default
    /// cost growth is 1.15 and costs round up.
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

    /// Set the display description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Set the per-unit cost multiplier.
    pub fn with_cost_growth(mut self, growth: f64) -> Self {
        self.cost_growth = growth;
        self
    }

    /// Set how computed costs are rounded.
    pub fn with_cost_rounding(mut self, rounding: CostRounding) -> Self {
        self.cost_rounding = rounding;
        self
    }

    /// Add another resource output per owned unit.
    pub fn with_output(mut self, output: Output) -> Self {
        self.base_output.push(output);
        self
    }

    /// Require `requirement` before the producer can be bought.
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
    /// Add the wrapped amount to the base value.
    Add(f64),
    /// Multiply the base value by the wrapped factor.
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
        /// Producer to modify, or `None` for every producer.
        producer: Option<ProducerId>,
        /// Operation applied to the output.
        op: ModifierOp,
    },
    /// Modifies all production globally. The effective multiplier starts at 1.0.
    GlobalOutput(ModifierOp),
    /// Modifies producer costs. `None` targets every producer.
    Cost {
        /// Producer to modify, or `None` for every producer.
        producer: Option<ProducerId>,
        /// Operation applied to the cost.
        op: ModifierOp,
    },
}

impl Effect {
    /// Add a flat amount to each click.
    pub fn click_add(amount: f64) -> Self {
        Self::Click(ModifierOp::Add(amount))
    }

    /// Multiply each click amount by `factor`.
    pub fn click_multiply(factor: f64) -> Self {
        Self::Click(ModifierOp::Multiply(factor))
    }

    /// Add a flat amount to `producer`'s output per owned unit.
    pub fn producer_add(producer: impl Into<ProducerId>, amount: f64) -> Self {
        Self::ProducerOutput {
            producer: Some(producer.into()),
            op: ModifierOp::Add(amount),
        }
    }

    /// Multiply `producer`'s output per owned unit by `factor`.
    pub fn producer_multiply(producer: impl Into<ProducerId>, factor: f64) -> Self {
        Self::ProducerOutput {
            producer: Some(producer.into()),
            op: ModifierOp::Multiply(factor),
        }
    }

    /// Add a flat amount to every producer's output per owned unit.
    pub fn all_producers_add(amount: f64) -> Self {
        Self::ProducerOutput {
            producer: None,
            op: ModifierOp::Add(amount),
        }
    }

    /// Multiply every producer's output per owned unit by `factor`.
    pub fn all_producers_multiply(factor: f64) -> Self {
        Self::ProducerOutput {
            producer: None,
            op: ModifierOp::Multiply(factor),
        }
    }

    /// Add a flat amount to global production.
    pub fn global_add(amount: f64) -> Self {
        Self::GlobalOutput(ModifierOp::Add(amount))
    }

    /// Multiply global production by `factor`.
    pub fn global_multiply(factor: f64) -> Self {
        Self::GlobalOutput(ModifierOp::Multiply(factor))
    }

    /// Add a flat amount to every producer's cost.
    pub fn cost_add(amount: f64) -> Self {
        Self::Cost {
            producer: None,
            op: ModifierOp::Add(amount),
        }
    }

    /// Multiply every producer's cost by `factor`.
    pub fn cost_multiply(factor: f64) -> Self {
        Self::Cost {
            producer: None,
            op: ModifierOp::Multiply(factor),
        }
    }

    /// Multiply `producer`'s cost by `factor`.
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
    /// Identifier used in saves and effects.
    pub id: UpgradeId,
    /// Display name.
    pub name: String,
    /// Optional display description.
    pub description: String,
    /// Base cost of the first level.
    pub cost: Vec<Cost>,
    /// Requirements that must all be met before buying.
    pub requires: Vec<Requirement>,
    /// Effects granted per purchased level.
    pub effects: Vec<Effect>,
    /// Maximum purchasable levels, or `None` for a single purchase.
    pub max_times: Option<u32>,
    /// Multiplier applied to the cost per purchased level.
    pub cost_growth: f64,
    /// How computed costs are rounded.
    pub cost_rounding: CostRounding,
    /// Persistent upgrades survive prestige resets (for example, upgrades
    /// bought with a prestige currency).
    pub persistent: bool,
}

impl UpgradeDef {
    /// Create an upgrade with the given cost and effects.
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

    /// Set the display description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Add one purchase requirement.
    pub fn with_requirement(mut self, requirement: Requirement) -> Self {
        self.requires.push(requirement);
        self
    }

    /// Add several purchase requirements.
    pub fn with_requirements(
        mut self,
        requirements: impl IntoIterator<Item = Requirement>,
    ) -> Self {
        self.requires.extend(requirements);
        self
    }

    /// Set the maximum number of purchasable levels.
    pub fn with_max_times(mut self, max_times: u32) -> Self {
        self.max_times = Some(max_times);
        self
    }

    /// Set the per-level cost multiplier.
    pub fn with_cost_growth(mut self, growth: f64) -> Self {
        self.cost_growth = growth;
        self
    }

    /// Set how computed costs are rounded.
    pub fn with_cost_rounding(mut self, rounding: CostRounding) -> Self {
        self.cost_rounding = rounding;
        self
    }

    /// Keep this upgrade across prestige resets.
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
    /// Requires at least `amount` of `resource` earned over the run.
    ResourceEarnedAtLeast {
        /// Resource to check.
        resource: ResourceId,
        /// Minimum lifetime amount earned.
        amount: f64,
    },
    /// Requires at least `amount` of `resource` currently held.
    ResourceAtLeast {
        /// Resource to check.
        resource: ResourceId,
        /// Minimum amount held.
        amount: f64,
    },
    /// Requires at least `count` primary clicks.
    ClickCountAtLeast {
        /// Minimum click count.
        count: u64,
    },
    /// Requires at least `count` units of `producer` owned.
    ProducerAtLeast {
        /// Producer to check.
        producer: ProducerId,
        /// Minimum owned count.
        count: u64,
    },
    /// Requires at least `count` producer units owned in total.
    TotalProducersAtLeast {
        /// Minimum total owned count.
        count: u64,
    },
    /// Requires a prestige level of at least `level`.
    PrestigeLevelAtLeast {
        /// Minimum prestige level.
        level: f64,
    },
}

impl AchievementCondition {
    /// Require earning at least `amount` of `resource` over the run.
    pub fn earned_at_least(resource: impl Into<ResourceId>, amount: f64) -> Self {
        Self::ResourceEarnedAtLeast {
            resource: resource.into(),
            amount,
        }
    }

    /// Require holding at least `amount` of `resource`.
    pub fn resource_at_least(resource: impl Into<ResourceId>, amount: f64) -> Self {
        Self::ResourceAtLeast {
            resource: resource.into(),
            amount,
        }
    }

    /// Require at least `count` primary clicks.
    pub fn clicks_at_least(count: u64) -> Self {
        Self::ClickCountAtLeast { count }
    }

    /// Require owning at least `count` units of `producer`.
    pub fn producer_at_least(producer: impl Into<ProducerId>, count: u64) -> Self {
        Self::ProducerAtLeast {
            producer: producer.into(),
            count,
        }
    }

    /// Require owning at least `count` producers in total.
    pub fn total_producers_at_least(count: u64) -> Self {
        Self::TotalProducersAtLeast { count }
    }

    /// Require a prestige level of at least `level`.
    pub fn prestige_level_at_least(level: f64) -> Self {
        Self::PrestigeLevelAtLeast { level }
    }

    /// Check whether `state` satisfies this condition.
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
    /// Identifier used in saves and requirements.
    pub id: AchievementId,
    /// Display name.
    pub name: String,
    /// Optional display description.
    pub description: String,
    /// Threshold that unlocks the achievement.
    pub condition: AchievementCondition,
    /// Effects applied while the achievement is unlocked.
    pub effects: Vec<Effect>,
}

impl AchievementDef {
    /// Create an achievement with no description or effects.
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

    /// Set the display description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Add one effect.
    pub fn with_effect(mut self, effect: Effect) -> Self {
        self.effects.push(effect);
        self
    }

    /// Add several effects.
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
    /// Display name for the prestige layer.
    pub name: String,
    /// Maps lifetime earnings of `tracked_resource` to total prestige level.
    pub level_formula: fn(f64) -> f64,
}

impl PrestigeDef {
    /// Create a prestige layer that converts lifetime `tracked_resource`
    /// earnings into `currency` using `level_formula`.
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

    /// Set the display name.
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
        /// Buff identifier used to refresh an existing buff.
        id: BuffId,
        /// Display name.
        name: String,
        /// Duration in seconds.
        duration: f64,
        /// Effects applied while the buff is active.
        effects: Vec<Effect>,
    },
    /// Grants a flat amount of a resource.
    GrantResource {
        /// Resource to grant.
        resource: ResourceId,
        /// Amount to grant.
        amount: f64,
    },
    /// Grants `min(max, current * fraction) + flat`, for rewards such as Cookie
    /// Clicker's Lucky golden cookie.
    GrantFraction {
        /// Resource to grant.
        resource: ResourceId,
        /// Fraction of the current amount to grant.
        fraction: f64,
        /// Flat amount added after the fraction.
        flat: f64,
        /// Optional cap on the fractional part.
        max: Option<f64>,
    },
}

impl Reward {
    /// Create a buff reward lasting `duration` seconds.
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

    /// Create a flat resource grant.
    pub fn grant(resource: impl Into<ResourceId>, amount: f64) -> Self {
        Self::GrantResource {
            resource: resource.into(),
            amount: amount.max(0.0),
        }
    }

    /// Create a reward granting a fraction of the current resource, plus a flat
    /// bonus and an optional cap on the fractional part.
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
    /// Relative weight used when choosing among rewards.
    pub weight: f64,
    /// Display name shown when this reward is granted.
    pub name: String,
    /// Rewards granted together when this option is chosen.
    pub rewards: Vec<Reward>,
}

impl WeightedReward {
    /// Create a weighted reward option.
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
    /// Identifier used in saves and event lookups.
    pub id: EventId,
    /// Display name.
    pub name: String,
    /// Optional display description.
    pub description: String,
    /// Minimum and maximum seconds between spawns.
    pub interval: (f64, f64),
    /// Seconds the event remains available before it disappears.
    pub lifetime: f64,
    /// Weighted reward options chosen when the event is consumed.
    pub rewards: Vec<WeightedReward>,
}

impl TimedEventDef {
    /// Create a timed event with the given spawn interval, lifetime, and
    /// rewards.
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

    /// Set the display description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }
}

/// Hook type for effects computed from the whole state each time stats are
/// evaluated (milk from achievements, prestige bonuses, synergy upgrades).
pub type DynamicEffects = fn(&IncrementalState) -> Vec<Effect>;

/// The complete declarative description of an incremental game.
///
/// ```
/// use clicker_core::{ClickDef, Cost, GameSpec, Output, ProducerDef, ResourceDef};
///
/// let spec = GameSpec::new(ClickDef::new("gold", 1.0, "Mine gold"))
///     .with_resource(ResourceDef::new("gold", "Gold"))
///     .with_producer(ProducerDef::new(
///         "miner",
///         "Miner",
///         Cost::new("gold", 10.0),
///         Output::new("gold", 1.0),
///     ));
/// assert!(spec.producer("miner").is_some());
/// ```
#[derive(Clone, Debug)]
pub struct GameSpec {
    /// Resource definitions.
    pub resources: Vec<ResourceDef>,
    /// Primary click action.
    pub click: ClickDef,
    /// Repeatable producer definitions.
    pub producers: Vec<ProducerDef>,
    /// Upgrade definitions.
    pub upgrades: Vec<UpgradeDef>,
    /// Achievement definitions.
    pub achievements: Vec<AchievementDef>,
    /// Optional prestige layer.
    pub prestige: Option<PrestigeDef>,
    /// Timed event definitions.
    pub events: Vec<TimedEventDef>,
    /// Arbitrary formula hook evaluated whenever modifiers are queried.
    pub dynamic_effects: Option<DynamicEffects>,
    /// Fixed-step limits used by [`crate::Clicker::tick`] and
    /// [`crate::Clicker::advance`].
    pub step: StepConfig,
}

impl GameSpec {
    /// Create a spec containing only the click action.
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

    /// Add a resource definition.
    pub fn with_resource(mut self, resource: ResourceDef) -> Self {
        self.resources.push(resource);
        self
    }

    /// Add a producer definition.
    pub fn with_producer(mut self, producer: ProducerDef) -> Self {
        self.producers.push(producer);
        self
    }

    /// Add several producer definitions.
    pub fn with_producers(mut self, producers: impl IntoIterator<Item = ProducerDef>) -> Self {
        self.producers.extend(producers);
        self
    }

    /// Add an upgrade definition.
    pub fn with_upgrade(mut self, upgrade: UpgradeDef) -> Self {
        self.upgrades.push(upgrade);
        self
    }

    /// Add several upgrade definitions.
    pub fn with_upgrades(mut self, upgrades: impl IntoIterator<Item = UpgradeDef>) -> Self {
        self.upgrades.extend(upgrades);
        self
    }

    /// Add an achievement definition.
    pub fn with_achievement(mut self, achievement: AchievementDef) -> Self {
        self.achievements.push(achievement);
        self
    }

    /// Add several achievement definitions.
    pub fn with_achievements(
        mut self,
        achievements: impl IntoIterator<Item = AchievementDef>,
    ) -> Self {
        self.achievements.extend(achievements);
        self
    }

    /// Set the prestige layer.
    pub fn with_prestige(mut self, prestige: PrestigeDef) -> Self {
        self.prestige = Some(prestige);
        self
    }

    /// Add a timed event definition.
    pub fn with_event(mut self, event: TimedEventDef) -> Self {
        self.events.push(event);
        self
    }

    /// Add several timed event definitions.
    pub fn with_events(mut self, events: impl IntoIterator<Item = TimedEventDef>) -> Self {
        self.events.extend(events);
        self
    }

    /// Set the dynamic effects hook.
    pub fn with_dynamic_effects(mut self, hook: DynamicEffects) -> Self {
        self.dynamic_effects = Some(hook);
        self
    }

    /// Set the fixed-step limits.
    pub fn with_step_config(mut self, step: StepConfig) -> Self {
        self.step = step;
        self
    }

    /// Look up a resource definition by ID.
    pub fn resource(&self, id: &str) -> Option<&ResourceDef> {
        self.resources.iter().find(|def| def.id == id)
    }

    /// Look up a producer definition by ID.
    pub fn producer(&self, id: &str) -> Option<&ProducerDef> {
        self.producers.iter().find(|def| def.id == id)
    }

    /// Look up an upgrade definition by ID.
    pub fn upgrade(&self, id: &str) -> Option<&UpgradeDef> {
        self.upgrades.iter().find(|def| def.id == id)
    }

    /// Look up an achievement definition by ID.
    pub fn achievement(&self, id: &str) -> Option<&AchievementDef> {
        self.achievements.iter().find(|def| def.id == id)
    }

    /// Look up a timed event definition by ID.
    pub fn event(&self, id: &str) -> Option<&TimedEventDef> {
        self.events.iter().find(|def| def.id == id)
    }
}
