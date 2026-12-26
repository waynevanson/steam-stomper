//! Integration tests for the `clicker-core` evaluation engine.

use std::collections::BTreeSet;

use clicker_core::{
    AchievementCondition, AchievementDef, ActiveBuff, ClickDef, Clicker, Cost, Effect, EventError,
    EventTimer, GameSpec, IncrementalState, Output, PrestigeDef, PrestigeError, ProducerDef,
    PurchaseError, Requirement, ResourceDef, Reward, StepConfig, TimedEventDef, UpgradeDef,
    WeightedReward,
};

fn dynamic_bonus(state: &IncrementalState) -> Vec<Effect> {
    if state.prestige.level > 0.0 {
        vec![Effect::global_add(0.1 * state.prestige.level)]
    } else {
        Vec::new()
    }
}

fn comet_rewards() -> WeightedReward {
    WeightedReward::new(
        1.0,
        "Rush",
        [Reward::buff(
            "rush",
            "Rush",
            2.0,
            [Effect::global_multiply(3.0), Effect::click_add(4.0)],
        )],
    )
}

fn test_spec() -> GameSpec {
    GameSpec::new(ClickDef::new("gold", 1.0, "Mine gold"))
        .with_resource(ResourceDef::new("gold", "Gold"))
        .with_resource(ResourceDef::new("gems", "Gems").with_starting_amount(2.0))
        .with_producer(
            ProducerDef::new(
                "miner",
                "Miner",
                Cost::new("gold", 10.0),
                Output::new("gold", 1.0),
            )
            .with_unlock(Requirement::earned_at_least("gold", 5.0)),
        )
        .with_producer(
            ProducerDef::new(
                "drill",
                "Drill",
                Cost::new("gold", 100.0),
                Output::new("gems", 0.5),
            )
            .with_unlock(Requirement::total_producers_at_least(1)),
        )
        .with_upgrade(
            UpgradeDef::new(
                "strong_pick",
                "Strong pick",
                [Cost::new("gold", 50.0)],
                [Effect::click_multiply(2.0)],
            )
            .with_requirement(Requirement::producer_at_least("miner", 1)),
        )
        .with_upgrade(UpgradeDef::new(
            "gear",
            "Gear",
            [Cost::new("gold", 25.0)],
            [Effect::producer_multiply("miner", 2.0)],
        ))
        .with_upgrade(UpgradeDef::new(
            "global",
            "Global",
            [Cost::new("gold", 30.0)],
            [Effect::global_multiply(1.5)],
        ))
        .with_upgrade(
            UpgradeDef::new(
                "repeatable",
                "Repeatable",
                [Cost::new("gold", 10.0)],
                [Effect::click_add(1.0)],
            )
            .with_max_times(3)
            .with_cost_growth(2.0),
        )
        .with_upgrade(UpgradeDef::new(
            "discount",
            "Discount",
            [Cost::new("gold", 5.0)],
            [Effect::cost_multiply(0.5)],
        ))
        .with_upgrade(
            UpgradeDef::new(
                "persistent",
                "Persistent",
                [Cost::new("gems", 1.0)],
                [Effect::global_add(0.25)],
            )
            .persistent(),
        )
        .with_achievement(
            AchievementDef::new(
                "first_gold",
                "First gold",
                AchievementCondition::earned_at_least("gold", 100.0),
            )
            .with_effect(Effect::click_add(5.0)),
        )
        .with_achievement(AchievementDef::new(
            "ten_clicks",
            "Ten clicks",
            AchievementCondition::clicks_at_least(10),
        ))
        .with_achievement(AchievementDef::new(
            "collector",
            "Collector",
            AchievementCondition::producer_at_least("miner", 3),
        ))
        .with_achievement(AchievementDef::new(
            "total_three",
            "Three producers",
            AchievementCondition::total_producers_at_least(3),
        ))
        .with_prestige(
            PrestigeDef::new("gems", "gold", |total| (total / 100.0).floor()).with_name("Reset"),
        )
        .with_event(TimedEventDef::new(
            "comet",
            "Comet",
            (100.0, 100.0),
            3.0,
            [comet_rewards()],
        ))
        .with_dynamic_effects(dynamic_bonus)
        .with_step_config(StepConfig::new(0.5, 10.0))
}

fn game_with_gold(gold: f64, earned: f64) -> Clicker {
    let mut game = Clicker::with_seed(test_spec(), 1);
    game.state.resources.insert("gold".to_string(), gold);
    game.state
        .stats
        .lifetime_earned
        .insert("gold".to_string(), earned);
    game
}

fn event_spec(event: TimedEventDef) -> GameSpec {
    GameSpec::new(ClickDef::new("gold", 1.0, "Mine gold"))
        .with_resource(ResourceDef::new("gold", "Gold"))
        .with_producer(ProducerDef::new(
            "miner",
            "Miner",
            Cost::new("gold", 1.0),
            Output::new("gold", 1.0),
        ))
        .with_event(event)
        .with_step_config(StepConfig::new(0.5, 10.0))
}

fn spawn_event_game(event: TimedEventDef) -> Clicker {
    let mut game = Clicker::with_seed(event_spec(event), 5);
    game.state.resources.insert("gold".to_string(), 100.0);
    game.state
        .stats
        .lifetime_earned
        .insert("gold".to_string(), 100.0);
    game.buy_producer("miner").unwrap();
    game.state.events.insert(
        "e".to_string(),
        EventTimer {
            next_in: 0.5,
            pending_remaining: None,
        },
    );
    let outcome = game.tick(0.5);
    assert!(outcome.spawned_events.contains(&"e".to_string()));
    game
}

#[test]
fn clicking_grants_resource_counts_clicks_and_unlocks_achievements() {
    let mut game = Clicker::with_seed(test_spec(), 1);
    assert_eq!(game.state.resource("gold"), 0.0);
    assert_eq!(game.state.resource("gems"), 2.0);

    let outcome = game.click();
    assert_eq!(outcome.resource, "gold");
    assert_eq!(outcome.amount, 1.0);
    assert!(outcome.unlocked_achievements.is_empty());
    assert_eq!(game.state.resource("gold"), 1.0);
    assert_eq!(game.state.stats.clicks, 1);
    assert_eq!(game.state.earned("gold"), 1.0);

    for _ in 1..10 {
        game.click();
    }
    assert!(game.state.has_achievement("ten_clicks"));

    game.state
        .stats
        .lifetime_earned
        .insert("gold".to_string(), 100.0);
    game.state.resources.insert("gold".to_string(), 100.0);
    let unlocked = game.unlock_achievements();
    assert!(unlocked.contains(&"first_gold".to_string()));
    // Base click 1 + First gold's additive +5.
    assert!((game.click_power() - 6.0).abs() < 1e-9);
}

#[test]
fn producer_costs_grow_and_production_ticks_in_substeps() {
    let mut game = game_with_gold(1_000.0, 5.0);
    assert_eq!(game.producer_cost("miner").unwrap()[0].amount, 10.0);
    game.buy_producer("miner").unwrap();
    assert_eq!(game.producer_cost("miner").unwrap()[0].amount, 12.0);
    game.buy_producer("miner").unwrap();
    assert_eq!(game.producer_cost("miner").unwrap()[0].amount, 14.0);
    assert_eq!(game.state.producer_count("miner"), 2);
    assert!((game.production_per_second()["gold"] - 2.0).abs() < 1e-9);

    // tick clamps to the spec's 0.5 second max step.
    let outcome = game.tick(5.0);
    assert!((outcome.produced["gold"] - 1.0).abs() < 1e-9);
    assert_eq!(game.state.stats.play_time, 0.5);
    assert!((game.state.resource("gold") - 979.0).abs() < 1e-9);

    game.advance(1.0);
    assert_eq!(game.state.stats.play_time, 1.5);
    assert!((game.state.resource("gold") - 981.0).abs() < 1e-9);

    // Long gaps are capped at max_catchup (10 seconds).
    game.advance(60.0);
    assert!((game.state.stats.play_time - 11.5).abs() < 1e-9);
}

#[test]
fn requirements_and_affordability_gate_purchases() {
    let mut game = Clicker::with_seed(test_spec(), 1);
    assert!(matches!(
        game.buy_producer("miner"),
        Err(PurchaseError::Locked)
    ));
    assert!(matches!(
        game.buy_producer("nope"),
        Err(PurchaseError::UnknownProducer(id)) if id == "nope"
    ));
    assert!(matches!(
        game.buy_upgrade("nope"),
        Err(PurchaseError::UnknownUpgrade(id)) if id == "nope"
    ));

    for _ in 0..5 {
        game.click();
    }
    assert!(matches!(
        game.buy_producer("miner"),
        Err(PurchaseError::CannotAfford { missing }) if missing == vec![Cost::new("gold", 5.0)]
    ));
    for _ in 0..5 {
        game.click();
    }
    assert!(game.buy_producer("miner").is_ok());
    assert!(game
        .available_producers()
        .iter()
        .any(|def| def.id == "drill"));
    assert!(!game.can_buy_producer("drill"));
    game.state.resources.insert("gold".to_string(), 100.0);
    assert!(game.can_buy_producer("drill"));
    game.buy_producer("drill").unwrap();

    assert!(matches!(
        game.buy_upgrade("strong_pick"),
        Err(PurchaseError::CannotAfford { .. })
    ));
    game.state.resources.insert("gold".to_string(), 100.0);
    game.buy_upgrade("strong_pick").unwrap();
    assert!(matches!(
        game.buy_upgrade("strong_pick"),
        Err(PurchaseError::AlreadyOwned)
    ));
    assert!(!game
        .available_upgrades()
        .iter()
        .any(|def| def.id == "strong_pick"));
}

#[test]
fn all_requirement_kinds_are_checked() {
    let spec = GameSpec::new(ClickDef::new("gold", 1.0, "Mine"))
        .with_resource(ResourceDef::new("gold", "Gold").with_starting_amount(50.0))
        .with_upgrade(
            UpgradeDef::new(
                "has_resource",
                "R",
                [Cost::new("gold", 1.0)],
                [Effect::click_add(1.0)],
            )
            .with_requirement(Requirement::resource_at_least("gold", 50.0)),
        )
        .with_upgrade(
            UpgradeDef::new(
                "has_achievement",
                "A",
                [Cost::new("gold", 1.0)],
                [Effect::click_add(1.0)],
            )
            .with_requirement(Requirement::achievement_unlocked("first")),
        )
        .with_upgrade(
            UpgradeDef::new(
                "has_prestige",
                "P",
                [Cost::new("gold", 1.0)],
                [Effect::click_add(1.0)],
            )
            .with_requirement(Requirement::prestige_level_at_least(2.0)),
        )
        .with_achievement(AchievementDef::new(
            "first",
            "First",
            AchievementCondition::resource_at_least("gold", 50.0),
        ));
    let mut game = Clicker::new(spec);
    assert!(game
        .available_upgrades()
        .iter()
        .any(|def| def.id == "has_resource"));
    assert!(!game
        .available_upgrades()
        .iter()
        .any(|def| def.id == "has_achievement"));
    assert!(!game
        .available_upgrades()
        .iter()
        .any(|def| def.id == "has_prestige"));

    game.unlock_achievements();
    assert!(game
        .available_upgrades()
        .iter()
        .any(|def| def.id == "has_achievement"));
    game.state.prestige.level = 2.0;
    assert!(game
        .available_upgrades()
        .iter()
        .any(|def| def.id == "has_prestige"));
}

#[test]
fn modifiers_stack_additively_then_multiplicatively() {
    let mut game = game_with_gold(10_000.0, 5.0);
    game.buy_producer("miner").unwrap();
    assert!((game.click_power() - 1.0).abs() < 1e-9);
    assert!((game.production_per_second()["gold"] - 1.0).abs() < 1e-9);

    game.buy_upgrade("strong_pick").unwrap();
    game.buy_upgrade("gear").unwrap();
    game.buy_upgrade("global").unwrap();
    assert!((game.click_power() - 2.0).abs() < 1e-9);
    assert!((game.production_per_second()["gold"] - 3.0).abs() < 1e-9);

    game.buy_upgrade("repeatable").unwrap();
    game.buy_upgrade("repeatable").unwrap();
    assert_eq!(game.upgrade_cost("repeatable").unwrap()[0].amount, 40.0);
    // Click: (base 1 + two additive levels) * 2 multiplicative = 6.
    assert!((game.click_power() - 6.0).abs() < 1e-9);
    // Global does not affect clicking.
    assert!((game.production_per_second()["gold"] - 3.0).abs() < 1e-9);

    game.buy_upgrade("repeatable").unwrap();
    assert!((game.click_power() - 8.0).abs() < 1e-9);
    assert!(matches!(
        game.buy_upgrade("repeatable"),
        Err(PurchaseError::AlreadyOwned)
    ));

    // Cost modifier: ceil(10 * 1.15 * 0.5) = ceil(5.75) = 6.
    assert_eq!(game.producer_cost("miner").unwrap()[0].amount, 12.0);
    game.buy_upgrade("discount").unwrap();
    assert_eq!(game.producer_cost("miner").unwrap()[0].amount, 6.0);
}

#[test]
fn producer_wide_modifiers_apply_to_every_producer() {
    let spec = GameSpec::new(ClickDef::new("gold", 1.0, "Mine"))
        .with_resource(ResourceDef::new("gold", "Gold"))
        .with_producer(ProducerDef::new(
            "a",
            "A",
            Cost::new("gold", 1.0),
            Output::new("gold", 1.0),
        ))
        .with_producer(ProducerDef::new(
            "b",
            "B",
            Cost::new("gold", 1.0),
            Output::new("gold", 2.0),
        ))
        .with_upgrade(UpgradeDef::new(
            "wide_add",
            "Wide add",
            [Cost::new("gold", 1.0)],
            [Effect::all_producers_add(1.0)],
        ))
        .with_upgrade(UpgradeDef::new(
            "wide_mult",
            "Wide mult",
            [Cost::new("gold", 1.0)],
            [Effect::all_producers_multiply(2.0)],
        ));
    let mut game = Clicker::new(spec);
    game.state.resources.insert("gold".to_string(), 100.0);
    game.state
        .stats
        .lifetime_earned
        .insert("gold".to_string(), 100.0);
    game.buy_producer("a").unwrap();
    game.buy_producer("b").unwrap();
    assert!((game.production_per_second()["gold"] - 3.0).abs() < 1e-9);

    game.buy_upgrade("wide_add").unwrap();
    game.buy_upgrade("wide_mult").unwrap();
    // a: (1 + 1) * 2 = 4; b: (2 + 1) * 2 = 6; total 10.
    assert!((game.production_per_second()["gold"] - 10.0).abs() < 1e-9);
}

#[test]
fn production_triggers_achievements_and_their_effects_apply() {
    let mut game = game_with_gold(1_000.0, 5.0);
    game.buy_producer("miner").unwrap();
    let mut unlocked = Vec::new();
    for _ in 0..200 {
        let outcome = game.tick(0.5);
        unlocked.extend(outcome.unlocked_achievements);
    }
    assert!(game.state.has_achievement("first_gold"));
    assert!(unlocked.contains(&"first_gold".to_string()));
    assert!((game.click_power() - 6.0).abs() < 1e-9);
}

#[test]
fn timed_event_buff_modifies_stats_and_expires() {
    let event = TimedEventDef::new(
        "e",
        "Comet",
        (100.0, 100.0),
        3.0,
        [WeightedReward::new(
            1.0,
            "Rush",
            [Reward::buff(
                "rush",
                "Rush",
                2.0,
                [Effect::global_multiply(3.0), Effect::click_add(4.0)],
            )],
        )],
    );
    let mut game = spawn_event_game(event);
    assert!((game.click_power() - 1.0).abs() < 1e-9);
    assert!((game.production_per_second()["gold"] - 1.0).abs() < 1e-9);

    let outcome = game.consume_event("e").unwrap();
    assert_eq!(outcome.reward, "Rush");
    assert_eq!(outcome.buffs, ["rush"]);
    assert_eq!(game.pending_event("e"), None);
    assert_eq!(game.active_buffs().len(), 1);
    assert!((game.click_power() - 5.0).abs() < 1e-9);
    assert!((game.production_per_second()["gold"] - 3.0).abs() < 1e-9);

    let mut total_produced = 0.0;
    let mut expired_seen = false;
    for _ in 0..4 {
        let tick = game.tick(0.5);
        total_produced += tick.produced["gold"];
        if tick.expired_buffs.contains(&"rush".to_string()) {
            expired_seen = true;
        }
    }
    assert!((total_produced - 6.0).abs() < 1e-9);
    assert!(expired_seen);
    assert!(game.active_buffs().is_empty());
    assert!((game.click_power() - 1.0).abs() < 1e-9);
    assert!((game.production_per_second()["gold"] - 1.0).abs() < 1e-9);
}

#[test]
fn pending_event_expires_after_its_lifetime() {
    let event = TimedEventDef::new(
        "e",
        "Comet",
        (100.0, 100.0),
        1.0,
        [WeightedReward::new(
            1.0,
            "Gift",
            [Reward::grant("gold", 5.0)],
        )],
    );
    let mut game = spawn_event_game(event);
    assert!(game.pending_event("e").is_some());
    let outcome = game.tick(0.5);
    assert!(outcome.expired_events.is_empty());
    assert!(game.pending_event("e").is_some());
    let outcome = game.tick(0.5);
    assert_eq!(outcome.expired_events, ["e"]);
    assert_eq!(game.pending_event("e"), None);
    assert!(game.pending_event_ids().is_empty());
    assert!(matches!(
        game.consume_event("e"),
        Err(EventError::NoPendingEvent)
    ));
    assert!(matches!(
        game.consume_event("missing"),
        Err(EventError::UnknownEvent(id)) if id == "missing"
    ));
}

#[test]
fn fraction_rewards_cap_the_bank_share_and_add_the_flat_bonus() {
    let event = || {
        TimedEventDef::new(
            "e",
            "Comet",
            (100.0, 100.0),
            3.0,
            [WeightedReward::new(
                1.0,
                "Lucky",
                [Reward::grant_fraction("gold", 0.5, 10.0, Some(40.0))],
            )],
        )
    };

    let mut rich = spawn_event_game(event());
    let before = rich.state.resource("gold");
    assert!((before - 99.5).abs() < 1e-9);
    let outcome = rich.consume_event("e").unwrap();
    assert_eq!(outcome.granted, vec![("gold".to_string(), 50.0)]);
    assert!((rich.state.resource("gold") - (before + 50.0)).abs() < 1e-9);

    let mut small = spawn_event_game(event());
    small.state.resources.insert("gold".to_string(), 20.0);
    let outcome = small.consume_event("e").unwrap();
    assert_eq!(outcome.granted, vec![("gold".to_string(), 20.0)]);
}

#[test]
fn weighted_rewards_choose_among_configured_options() {
    let event = || {
        TimedEventDef::new(
            "e",
            "Comet",
            (100.0, 100.0),
            3.0,
            [
                WeightedReward::new(1.0, "One", [Reward::grant("gold", 1.0)]),
                WeightedReward::new(1.0, "Two", [Reward::grant("gold", 2.0)]),
            ],
        )
    };
    let mut seen = BTreeSet::new();
    for seed in 1..64 {
        let mut game = Clicker::with_seed(event_spec(event()), seed);
        game.state.events.insert(
            "e".to_string(),
            EventTimer {
                next_in: 0.5,
                pending_remaining: None,
            },
        );
        game.tick(0.5);
        seen.insert(game.consume_event("e").unwrap().reward);
    }
    let expected: BTreeSet<String> = ["One".to_string(), "Two".to_string()].into_iter().collect();
    assert_eq!(seen, expected);
}

#[test]
fn event_without_weighted_rewards_errors() {
    let event = TimedEventDef::new(
        "e",
        "Comet",
        (100.0, 100.0),
        3.0,
        Vec::<WeightedReward>::new(),
    );
    let mut game = spawn_event_game(event);
    assert!(matches!(game.consume_event("e"), Err(EventError::NoReward)));
}

#[test]
fn prestige_resets_run_and_keeps_achievements_persistent_upgrades_and_stats() {
    let mut game = game_with_gold(1_000.0, 250.0);
    game.buy_producer("miner").unwrap();
    game.buy_upgrade("strong_pick").unwrap();
    game.buy_upgrade("persistent").unwrap();
    assert_eq!(game.state.resource("gems"), 1.0);
    game.unlock_achievements();
    assert!(game.state.has_achievement("first_gold"));
    game.state.buffs.push(ActiveBuff {
        id: "rush".to_string(),
        name: "Rush".to_string(),
        remaining: 5.0,
        effects: vec![Effect::click_add(2.0)],
    });

    let outcome = game.ascend().unwrap();
    assert_eq!(outcome.level, 2.0);
    assert_eq!(outcome.gained, 2.0);
    assert_eq!(outcome.expired_buffs, ["rush"]);
    assert_eq!(game.state.resource("gems"), 3.0);
    assert_eq!(game.state.resource("gold"), 0.0);
    assert!(game.state.producers.is_empty());
    assert!(!game.state.upgrades.contains_key("strong_pick"));
    assert!(game.state.upgrades.contains_key("persistent"));
    assert!(game.state.has_achievement("first_gold"));
    assert!(game.state.buffs.is_empty());
    assert_eq!(game.state.stats.earned("gold"), 250.0);
    assert_eq!(game.state.prestige.level, 2.0);
    assert_eq!(game.state.prestige.ascensions, 1);
    assert!((game.click_power() - 6.0).abs() < 1e-9);

    assert_eq!(game.ascend(), Err(PrestigeError::NoGain));
    game.state
        .stats
        .lifetime_earned
        .insert("gold".to_string(), 400.0);
    let again = game.ascend().unwrap();
    assert_eq!(again.level, 4.0);
    assert_eq!(again.gained, 2.0);
    assert_eq!(game.state.resource("gems"), 5.0);
}

#[test]
fn prestige_without_configuration_errors() {
    let spec = GameSpec::new(ClickDef::new("gold", 1.0, "Mine"))
        .with_resource(ResourceDef::new("gold", "Gold"));
    let mut game = Clicker::new(spec);
    assert_eq!(game.ascend(), Err(PrestigeError::NotAvailable));
}

#[test]
fn dynamic_effects_hook_recomputes_from_state() {
    let mut game = game_with_gold(1_000.0, 5.0);
    game.buy_producer("miner").unwrap();
    assert!((game.production_per_second()["gold"] - 1.0).abs() < 1e-9);
    game.state.prestige.level = 2.0;
    assert!((game.production_per_second()["gold"] - 1.2).abs() < 1e-9);
    game.state.prestige.level = 5.0;
    assert!((game.production_per_second()["gold"] - 1.5).abs() < 1e-9);
}

#[test]
fn sanitize_repairs_corrupt_state_and_matches_the_spec() {
    let spec = test_spec();
    let mut state = IncrementalState::default();
    state.resources.insert("gold".to_string(), f64::NAN);
    state.resources.insert("gems".to_string(), -5.0);
    state.resources.insert("unknown".to_string(), 7.0);
    state
        .resources
        .insert("unlisted".to_string(), f64::INFINITY);
    state.producers.insert("miner".to_string(), 2);
    state.producers.insert("ghost".to_string(), 9);
    state.upgrades.insert("strong_pick".to_string(), 5);
    state.upgrades.insert("repeatable".to_string(), 2);
    state.upgrades.insert("ghost".to_string(), 1);
    state.achievements.insert("first_gold".to_string());
    state.achievements.insert("ghost".to_string());
    state.buffs.push(ActiveBuff {
        id: "bad".to_string(),
        name: "Bad".to_string(),
        remaining: f64::NAN,
        effects: Vec::new(),
    });
    state.buffs.push(ActiveBuff {
        id: "keep".to_string(),
        name: "Keep".to_string(),
        remaining: 3.0,
        effects: Vec::new(),
    });
    state.events.insert(
        "comet".to_string(),
        EventTimer {
            next_in: -1.0,
            pending_remaining: Some(99.0),
        },
    );
    state.events.insert(
        "ghost".to_string(),
        EventTimer {
            next_in: 1.0,
            pending_remaining: None,
        },
    );
    state.stats.play_time = f64::NAN;
    state
        .stats
        .lifetime_earned
        .insert("gold".to_string(), f64::INFINITY);
    state.prestige.level = -2.0;

    let game = Clicker::from_state(spec, state);
    assert_eq!(game.state.resource("gold"), 0.0);
    assert_eq!(game.state.resource("gems"), 0.0);
    assert!(!game.state.resources.contains_key("unknown"));
    assert!(!game.state.resources.contains_key("unlisted"));
    assert_eq!(game.state.producer_count("miner"), 2);
    assert!(!game.state.producers.contains_key("ghost"));
    assert!(!game.state.upgrades.contains_key("strong_pick"));
    assert_eq!(game.state.upgrade_count("repeatable"), 2);
    assert!(!game.state.upgrades.contains_key("ghost"));
    assert!(game.state.has_achievement("first_gold"));
    assert!(!game.state.achievements.contains("ghost"));
    assert_eq!(game.state.buffs.len(), 1);
    assert_eq!(game.state.buffs[0].id, "keep");
    assert!(!game.state.events.contains_key("ghost"));
    let timer = game.state.events.get("comet").unwrap();
    assert_eq!(timer.next_in, 100.0);
    assert_eq!(timer.pending_remaining, Some(3.0));
    assert_eq!(game.state.stats.play_time, 0.0);
    assert_eq!(game.state.earned("gold"), 0.0);
    assert_eq!(game.state.prestige.level, 0.0);
}

#[test]
fn game_state_round_trips_through_json() {
    let spec = test_spec();
    let mut game = Clicker::with_seed(spec.clone(), 13);
    for _ in 0..5 {
        game.click();
    }
    game.state.resources.insert("gold".to_string(), 100.0);
    game.buy_producer("miner").unwrap();
    game.buy_upgrade("repeatable").unwrap();
    game.advance(2.0);

    let json = serde_json::to_string(&game.state).unwrap();
    let loaded: IncrementalState = serde_json::from_str(&json).unwrap();
    let restored = Clicker::from_state(spec.clone(), loaded);
    assert_eq!(restored.state, game.state);

    let empty: IncrementalState = serde_json::from_str("{}").unwrap();
    let fresh = Clicker::from_state(spec, empty);
    assert_eq!(fresh.state.resource("gems"), 2.0);
    assert!(fresh.state.events.contains_key("comet"));
}
