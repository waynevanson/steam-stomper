//! Data-driven incremental-game kernel shared by clicker games.
//!
//! A game is described by a [`GameSpec`]: resources, the click action,
//! repeatable producers, one-off or repeatable upgrades, achievements, an
//! optional prestige layer, and timed events. [`Clicker`] evaluates that spec
//! and keeps a serialisable [`IncrementalState`].
//!
//! The kernel covers the common Cookie Clicker-style loop:
//!
//! - click for a primary resource with additive and multiplicative modifiers;
//! - producers with cost growth (`base * growth^owned`) and per-unit output;
//! - upgrades and achievements contributing scoped modifiers;
//! - a dynamic effects hook for state-dependent formulas such as milk, synergy
//!   upgrades, or prestige bonuses;
//! - timed spawnable events with weighted rewards (buffs, flat grants, or
//!   bank-fraction grants like a Lucky golden cookie);
//! - prestige resets that keep achievements, persistent upgrades, and stats.
//!
//! Everything is deterministic and headless-testable; no window, renderer, or
//! database is required. [`step::StepConfig`], [`rng::Rng`], and [`mod@format`]
//! are also usable on their own by games with bespoke simulations.
//!
//! # Example
//!
//! ```
//! use clicker_core::{ClickDef, Clicker, Cost, GameSpec, Output, ProducerDef};
//!
//! let spec = GameSpec::new(ClickDef::new("gold", 1.0, "Mine gold"))
//!     .with_producer(ProducerDef::new(
//!         "miner",
//!         "Miner",
//!         Cost::new("gold", 10.0),
//!         Output::new("gold", 1.0),
//!     ));
//! let mut game = Clicker::new(spec);
//! for _ in 0..10 {
//!     game.click();
//! }
//! game.buy_producer("miner").unwrap();
//! game.tick(0.25);
//! assert_eq!(game.state.resource("gold"), 0.25);
//! ```

#![warn(missing_docs)]

pub mod format;
pub mod rng;
pub mod spec;
pub mod state;
pub mod step;

mod engine;

pub use engine::{
    ClickOutcome, Clicker, EventError, EventOutcome, PrestigeError, PrestigeOutcome,
    ProducerPurchase, PurchaseError, TickOutcome, UpgradePurchase,
};
pub use format::{format_count, format_decimal, group_thousands};
pub use rng::Rng;
pub use spec::{
    AchievementCondition, AchievementDef, AchievementId, BuffId, ClickDef, Cost, CostRounding,
    DynamicEffects, Effect, EventId, GameSpec, ModifierOp, Output, PrestigeDef, ProducerDef,
    ProducerId, Requirement, ResourceDef, ResourceId, Reward, TimedEventDef, UpgradeDef, UpgradeId,
    WeightedReward,
};
pub use state::{ActiveBuff, EventTimer, IncrementalState, PrestigeState, Stats};
pub use step::StepConfig;
