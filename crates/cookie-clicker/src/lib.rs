//! A reference Cookie Clicker-style game expressed as data on top of
//! [`clicker_core`].
//!
//! The spec models the canonical incremental loop: a cookie click, repeatable
//! buildings with `1.15^n` costs, one-off upgrades that multiply click power or
//! a building's output, achievements that feed a milk bonus through the dynamic
//! effects hook, golden-cookie events with Frenzy / Click Frenzy / Lucky
//! rewards, and ascension into Heavenly Chips.
//!
//! This crate is deliberately headless: it is the shared simulation any future
//! Bevy or SpacetimeDB client can wrap.

use clicker_core::{
    AchievementCondition, AchievementDef, ClickDef, Clicker, Cost, Effect, GameSpec,
    IncrementalState, Output, PrestigeDef, ProducerDef, Requirement, ResourceDef, Reward,
    StepConfig, TimedEventDef, UpgradeDef, WeightedReward,
};

/// Achievements each contribute 4% milk toward kitten upgrades.
pub const MILK_PER_ACHIEVEMENT: f64 = 0.04;

/// Building definitions: `(id, name, base cost in cookies, cookies per second)`.
pub const BUILDINGS: [(&str, &str, f64, f64); 10] = [
    ("cursor", "Cursor", 15.0, 0.1),
    ("grandma", "Grandma", 100.0, 1.0),
    ("farm", "Farm", 1_100.0, 8.0),
    ("mine", "Mine", 12_000.0, 47.0),
    ("factory", "Factory", 130_000.0, 260.0),
    ("bank", "Bank", 1_400_000.0, 1_400.0),
    ("temple", "Temple", 20_000_000.0, 7_800.0),
    ("wizard_tower", "Wizard tower", 330_000_000.0, 44_000.0),
    ("shipment", "Shipment", 5_100_000_000.0, 260_000.0),
    ("alchemy_lab", "Alchemy lab", 75_000_000_000.0, 1_600_000.0),
];

fn buildings() -> Vec<ProducerDef> {
    BUILDINGS
        .iter()
        .map(|&(id, name, cost, cps)| {
            ProducerDef::new(
                id,
                name,
                Cost::new("cookies", cost),
                Output::new("cookies", cps),
            )
            .with_unlock(Requirement::earned_at_least("cookies", cost))
            .with_description(format!("Produces {cps} cookies per second."))
        })
        .collect()
}

fn cursor_upgrade(id: &str, name: &str, cost: f64, cursors: u64) -> UpgradeDef {
    UpgradeDef::new(
        id,
        name,
        [Cost::new("cookies", cost)],
        [
            Effect::click_multiply(2.0),
            Effect::producer_multiply("cursor", 2.0),
        ],
    )
    .with_requirement(Requirement::producer_at_least("cursor", cursors))
    .with_description("The mouse and cursors are twice as efficient.")
}

fn building_upgrade(id: &str, name: &str, cost: f64, producer: &str, required: u64) -> UpgradeDef {
    UpgradeDef::new(
        id,
        name,
        [Cost::new("cookies", cost)],
        [Effect::producer_multiply(producer, 2.0)],
    )
    .with_requirement(Requirement::producer_at_least(producer, required))
    .with_description(format!("{producer} production is doubled."))
}

fn upgrades() -> Vec<UpgradeDef> {
    let mut upgrades = vec![
        cursor_upgrade(
            "reinforced_index_finger",
            "Reinforced index finger",
            100.0,
            1,
        ),
        cursor_upgrade(
            "carpal_tunnel_prevention_cream",
            "Carpal tunnel prevention cream",
            500.0,
            5,
        ),
        cursor_upgrade("ambidextrous", "Ambidextrous", 10_000.0, 25),
        UpgradeDef::new(
            "thousand_fingers",
            "Thousand fingers",
            [Cost::new("cookies", 100_000.0)],
            Vec::<Effect>::new(),
        )
        .with_requirement(Requirement::producer_at_least("cursor", 25))
        .with_description("Clicking and cursors gain +0.1 per non-cursor building owned."),
        building_upgrade(
            "forwards_from_grandma",
            "Forwards from grandma",
            1_000.0,
            "grandma",
            1,
        ),
        building_upgrade(
            "steel_plated_rolling_pins",
            "Steel-plated rolling pins",
            5_000.0,
            "grandma",
            5,
        ),
        building_upgrade(
            "lubricated_dentures",
            "Lubricated dentures",
            50_000.0,
            "grandma",
            25,
        ),
        building_upgrade("cheap_hoes", "Cheap hoes", 11_000.0, "farm", 1),
        building_upgrade("fertilizer", "Fertilizer", 55_000.0, "farm", 5),
        building_upgrade("cookie_trees", "Cookie trees", 550_000.0, "farm", 25),
        building_upgrade("miners_mallets", "Miner's mallets", 110_000.0, "mine", 1),
        building_upgrade(
            "reinforced_bowling_balls",
            "Reinforced bowling balls",
            500_000.0,
            "mine",
            5,
        ),
        UpgradeDef::new(
            "kitten_helpers",
            "Kitten helpers",
            [Cost::new("cookies", 9_000_000.0)],
            Vec::<Effect>::new(),
        )
        .with_requirement(Requirement::achievement_unlocked("first_batch"))
        .with_description("Gain more CpS the more milk you have (+0.1% per 1% milk)."),
        UpgradeDef::new(
            "kitten_workers",
            "Kitten workers",
            [Cost::new("cookies", 9_000_000_000.0)],
            Vec::<Effect>::new(),
        )
        .with_requirement(Requirement::achievement_unlocked("millionaire"))
        .with_description("Gain more CpS the more milk you have (+0.125% per 1% milk)."),
        UpgradeDef::new(
            "kitten_engineers",
            "Kitten engineers",
            [Cost::new("cookies", 90_000_000_000_000.0)],
            Vec::<Effect>::new(),
        )
        .with_requirement(Requirement::achievement_unlocked("billionaire"))
        .with_description("Gain more CpS the more milk you have (+0.15% per 1% milk)."),
        UpgradeDef::new(
            "heavenly_chip_secret",
            "Heavenly chip secret",
            [Cost::new("heavenly_chips", 1.0)],
            [Effect::global_multiply(1.05)],
        )
        .with_requirement(Requirement::prestige_level_at_least(1.0))
        .with_description("Permanent +5% CpS, kept through ascension.")
        .persistent(),
        UpgradeDef::new(
            "heavenly_cookie_jar",
            "Heavenly cookie jar",
            [Cost::new("heavenly_chips", 5.0)],
            [Effect::global_multiply(1.1)],
        )
        .with_requirement(Requirement::prestige_level_at_least(5.0))
        .with_description("Permanent +10% CpS, kept through ascension.")
        .persistent(),
    ];
    upgrades.sort_by(|a, b| a.id.cmp(&b.id));
    upgrades
}

fn achievements() -> Vec<AchievementDef> {
    vec![
        AchievementDef::new(
            "first_batch",
            "First batch",
            AchievementCondition::earned_at_least("cookies", 1_000.0),
        )
        .with_description("Bake 1,000 cookies."),
        AchievementDef::new(
            "millionaire",
            "Millionaire",
            AchievementCondition::earned_at_least("cookies", 1_000_000.0),
        )
        .with_description("Bake 1,000,000 cookies."),
        AchievementDef::new(
            "billionaire",
            "Billionaire",
            AchievementCondition::earned_at_least("cookies", 1_000_000_000.0),
        )
        .with_description("Bake 1,000,000,000 cookies."),
        AchievementDef::new(
            "trillionaire",
            "Trillionaire",
            AchievementCondition::earned_at_least("cookies", 1_000_000_000_000.0),
        )
        .with_description("Bake 1,000,000,000,000 cookies."),
        AchievementDef::new(
            "click_100",
            "Click 100 times",
            AchievementCondition::clicks_at_least(100),
        )
        .with_description("Click the big cookie 100 times."),
        AchievementDef::new(
            "click_1000",
            "Click 1,000 times",
            AchievementCondition::clicks_at_least(1_000),
        )
        .with_description("Click the big cookie 1,000 times."),
        AchievementDef::new(
            "cursor_squad",
            "Cursor squad",
            AchievementCondition::producer_at_least("cursor", 10),
        )
        .with_description("Own 10 cursors."),
        AchievementDef::new(
            "grandma_army",
            "Grandma army",
            AchievementCondition::producer_at_least("grandma", 10),
        )
        .with_description("Own 10 grandmas."),
        AchievementDef::new(
            "factory_floor",
            "Factory floor",
            AchievementCondition::producer_at_least("factory", 1),
        )
        .with_description("Own a factory."),
        AchievementDef::new(
            "bakery_empire",
            "Bakery empire",
            AchievementCondition::total_producers_at_least(100),
        )
        .with_description("Own 100 buildings in total."),
        AchievementDef::new(
            "ascended",
            "Ascended",
            AchievementCondition::prestige_level_at_least(1.0),
        )
        .with_description("Reach prestige level 1."),
    ]
}

/// Cookie Clicker's prestige formula: the cube root of total cookies baked
/// divided by one trillion, rounded down.
pub fn prestige_level(total_cookies: f64) -> f64 {
    if !total_cookies.is_finite() || total_cookies <= 0.0 {
        0.0
    } else {
        (total_cookies / 1_000_000_000_000.0).cbrt().floor()
    }
}

fn golden_cookie() -> TimedEventDef {
    TimedEventDef::new(
        "golden_cookie",
        "Golden cookie",
        (60.0, 180.0),
        13.0,
        [
            WeightedReward::new(
                1.0,
                "Frenzy",
                [Reward::buff(
                    "frenzy",
                    "Frenzy",
                    77.0,
                    [Effect::global_multiply(7.0)],
                )],
            ),
            WeightedReward::new(
                1.0,
                "Click frenzy",
                [Reward::buff(
                    "click_frenzy",
                    "Click frenzy",
                    13.0,
                    [Effect::click_multiply(777.0)],
                )],
            ),
            WeightedReward::new(
                1.0,
                "Lucky",
                [Reward::grant_fraction("cookies", 0.15, 13.0, Some(900.0))],
            ),
        ],
    )
    .with_description("A golden cookie. Click it before it fades for a burst of luck.")
}

/// Dynamic formulas that depend on the whole state: milk and kitten upgrades,
/// the prestige CpS bonus, and Thousand fingers.
fn dynamic_effects(state: &IncrementalState) -> Vec<Effect> {
    let mut effects = Vec::new();

    let milk = state.achievements.len() as f64 * MILK_PER_ACHIEVEMENT;
    let helpers = state.upgrade_count("kitten_helpers") as f64;
    let workers = state.upgrade_count("kitten_workers") as f64;
    let engineers = state.upgrade_count("kitten_engineers") as f64;
    let kitten_bonus = milk * (0.1 * helpers + 0.125 * workers + 0.15 * engineers);
    if kitten_bonus > 0.0 {
        effects.push(Effect::global_add(kitten_bonus));
    }

    if state.prestige.level > 0.0 {
        effects.push(Effect::global_add(0.01 * state.prestige.level));
    }

    let fingers = state.upgrade_count("thousand_fingers") as f64;
    if fingers > 0.0 {
        let non_cursor: u64 = state
            .producers
            .iter()
            .filter(|(id, _)| id.as_str() != "cursor")
            .map(|(_, count)| *count)
            .sum();
        let bonus = fingers * 0.1 * non_cursor as f64;
        if bonus > 0.0 {
            effects.push(Effect::click_add(bonus));
            effects.push(Effect::producer_add("cursor", bonus));
        }
    }

    effects
}

/// The complete Cookie Clicker reference spec.
pub fn spec() -> GameSpec {
    GameSpec::new(ClickDef::new("cookies", 1.0, "Bake a cookie"))
        .with_resource(
            ResourceDef::new("cookies", "Cookies")
                .with_description("Baked goods, and the currency of the bakery."),
        )
        .with_resource(
            ResourceDef::new("heavenly_chips", "Heavenly Chips")
                .with_description("Permanent prestige currency earned by ascending."),
        )
        .with_producers(buildings())
        .with_upgrades(upgrades())
        .with_achievements(achievements())
        .with_prestige(
            PrestigeDef::new("heavenly_chips", "cookies", prestige_level).with_name("Ascension"),
        )
        .with_event(golden_cookie())
        .with_dynamic_effects(dynamic_effects)
        // Offline progress catches up in one-second steps for up to eight hours.
        .with_step_config(StepConfig::new(1.0, 8.0 * 3600.0))
}

pub fn new_game() -> Clicker {
    Clicker::new(spec())
}

pub fn new_game_with_seed(seed: u64) -> Clicker {
    Clicker::with_seed(spec(), seed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use clicker_core::PrestigeError;

    fn game_with_cookies(cookies: f64) -> Clicker {
        let mut game = new_game_with_seed(7);
        game.state.resources.insert("cookies".to_string(), cookies);
        game.state
            .stats
            .lifetime_earned
            .insert("cookies".to_string(), cookies);
        game
    }

    #[test]
    fn clicking_bakes_one_cookie_and_counts_clicks() {
        let mut game = new_game_with_seed(1);
        let outcome = game.click();
        assert_eq!(outcome.resource, "cookies");
        assert_eq!(outcome.amount, 1.0);
        assert_eq!(game.state.resource("cookies"), 1.0);
        assert_eq!(game.state.stats.clicks, 1);
    }

    #[test]
    fn cursor_costs_grow_by_1_15_and_round_up() {
        let mut game = game_with_cookies(100.0);
        let costs: Vec<f64> = (0..4)
            .map(|_| {
                let cost = game.producer_cost("cursor").unwrap()[0].amount;
                game.buy_producer("cursor").unwrap();
                cost
            })
            .collect();
        assert_eq!(costs, [15.0, 18.0, 20.0, 23.0]);
    }

    #[test]
    fn buying_cursors_produces_cookies_over_time() {
        let mut game = game_with_cookies(15.0);
        game.buy_producer("cursor").unwrap();
        assert_eq!(game.state.resource("cookies"), 0.0);
        assert!((game.production_per_second()["cookies"] - 0.1).abs() < 1e-9);

        let outcome = game.tick(10.0);
        // tick clamps to one second, so ten calls make ten seconds.
        let mut produced = outcome.produced["cookies"];
        for _ in 0..9 {
            produced += game.tick(1.0).produced["cookies"];
        }
        assert!((produced - 1.0).abs() < 1e-9);
        assert!((game.state.resource("cookies") - 1.0).abs() < 1e-9);
    }

    #[test]
    fn upgrades_stack_additive_and_multiplicative_modifiers() {
        let mut game = game_with_cookies(100_000.0);
        game.buy_producer("cursor").unwrap();
        assert!((game.click_power() - 1.0).abs() < 1e-9);

        game.buy_upgrade("reinforced_index_finger").unwrap();
        assert!((game.click_power() - 2.0).abs() < 1e-9);
        assert!((game.production_per_second()["cookies"] - 0.2).abs() < 1e-9);

        // The second cursor upgrade needs five cursors.
        for _ in 0..4 {
            game.buy_producer("cursor").unwrap();
        }
        game.buy_upgrade("carpal_tunnel_prevention_cream").unwrap();
        assert!((game.click_power() - 4.0).abs() < 1e-9);
        assert!((game.production_per_second()["cookies"] - 2.0).abs() < 1e-9);
    }

    #[test]
    fn locked_and_unaffordable_purchases_are_rejected() {
        let mut game = new_game_with_seed(3);
        assert!(matches!(
            game.buy_producer("cursor"),
            Err(clicker_core::PurchaseError::Locked)
        ));

        let mut rich = game_with_cookies(100.0);
        assert!(matches!(
            rich.buy_upgrade("kitten_helpers"),
            Err(clicker_core::PurchaseError::Locked)
        ));

        let mut poor = game_with_cookies(100.0);
        poor.buy_producer("cursor").unwrap();
        assert!(matches!(
            poor.buy_producer("grandma"),
            Err(clicker_core::PurchaseError::CannotAfford { .. })
        ));
    }

    #[test]
    fn achievements_feed_milk_into_kitten_upgrades() {
        let mut game = new_game_with_seed(7);
        game.state
            .resources
            .insert("cookies".to_string(), 1_000_000.0);
        game.state
            .stats
            .lifetime_earned
            .insert("cookies".to_string(), 1_000.0);
        game.unlock_achievements();
        assert!(game.state.has_achievement("first_batch"));
        assert_eq!(game.state.achievements.len(), 1);

        let before = game
            .production_per_second()
            .get("cookies")
            .copied()
            .unwrap_or(0.0);
        assert_eq!(before, 0.0);

        game.buy_producer("cursor").unwrap();
        let base = game.production_per_second()["cookies"];
        assert!((base - 0.1).abs() < 1e-9);

        game.state
            .resources
            .insert("cookies".to_string(), 9_000_000.0);
        game.buy_upgrade("kitten_helpers").unwrap();
        // One achievement = 4% milk; kitten helpers adds 0.1 * milk = 0.4%.
        let boosted = game.production_per_second()["cookies"];
        assert!((boosted - 0.1 * 1.004).abs() < 1e-9);
    }

    #[test]
    fn thousand_fingers_scales_with_non_cursor_buildings() {
        let mut game = game_with_cookies(1_000_000.0);
        for _ in 0..25 {
            game.state
                .resources
                .insert("cookies".to_string(), 1_000_000.0);
            game.buy_producer("cursor").unwrap();
        }
        for _ in 0..5 {
            game.state
                .resources
                .insert("cookies".to_string(), 1_000_000.0);
            game.buy_producer("grandma").unwrap();
        }
        game.state
            .resources
            .insert("cookies".to_string(), 100_000.0);
        game.buy_upgrade("thousand_fingers").unwrap();
        // 5 non-cursor buildings => +0.5 click power and +0.5 cursor output.
        assert!((game.click_power() - 1.5).abs() < 1e-9);
        // 25 cursors * (0.1 + 0.5) = 15 cookies/sec, plus 5 grandmas at 1/sec.
        assert!((game.production_per_second()["cookies"] - 20.0).abs() < 1e-9);
    }

    #[test]
    fn golden_cookie_spawns_and_can_be_consumed() {
        let mut game = new_game_with_seed(11);
        game.state.events.insert(
            "golden_cookie".to_string(),
            clicker_core::EventTimer {
                next_in: 0.5,
                pending_remaining: None,
            },
        );
        let outcome = game.tick(1.0);
        assert_eq!(outcome.spawned_events, ["golden_cookie"]);
        assert!(game.pending_event("golden_cookie").is_some());

        let reward = game.consume_event("golden_cookie").unwrap();
        assert_eq!(reward.event, "golden_cookie");
        assert!(game.pending_event("golden_cookie").is_none());
        assert!(matches!(
            game.consume_event("golden_cookie"),
            Err(clicker_core::EventError::NoPendingEvent)
        ));
    }

    #[test]
    fn ascending_grants_chips_resets_the_run_and_keeps_persistent_upgrades() {
        let mut game = game_with_cookies(0.0);
        game.state
            .stats
            .lifetime_earned
            .insert("cookies".to_string(), 8_000_000_000_000.0);
        game.state.resources.insert("cookies".to_string(), 500.0);
        game.buy_producer("cursor").unwrap();
        game.buy_upgrade("reinforced_index_finger").unwrap();

        let first = game.ascend().unwrap();
        assert_eq!(first.level, 2.0);
        assert_eq!(first.gained, 2.0);
        assert_eq!(game.state.resource("heavenly_chips"), 2.0);
        assert_eq!(game.state.resource("cookies"), 0.0);
        assert!(game.state.producers.is_empty());
        assert!(game.state.upgrades.is_empty());
        assert!(game.state.has_achievement("trillionaire"));

        // A persistent upgrade costs a chip and survives the next ascension.
        game.buy_upgrade("heavenly_chip_secret").unwrap();
        assert_eq!(game.state.resource("heavenly_chips"), 1.0);
        assert!(game.state.upgrades.contains_key("heavenly_chip_secret"));

        game.state
            .stats
            .lifetime_earned
            .insert("cookies".to_string(), 27_000_000_000_000.0);
        let second = game.ascend().unwrap();
        assert_eq!(second.level, 3.0);
        assert_eq!(second.gained, 1.0);
        assert_eq!(game.state.resource("heavenly_chips"), 2.0);
        assert!(game.state.upgrades.contains_key("heavenly_chip_secret"));

        assert!(matches!(game.ascend(), Err(PrestigeError::NoGain)));
    }

    #[test]
    fn prestige_level_grants_a_global_cps_bonus() {
        let mut game = game_with_cookies(15.0);
        game.buy_producer("cursor").unwrap();
        game.state.prestige.level = 10.0;
        let rate = game.production_per_second()["cookies"];
        assert!((rate - 0.1 * 1.1).abs() < 1e-9);
    }

    #[test]
    fn offline_advance_respects_the_catchup_cap() {
        let mut game = game_with_cookies(15.0);
        game.buy_producer("cursor").unwrap();
        game.advance(600.0);
        assert!((game.state.resource("cookies") - 60.0).abs() < 1.0);

        let mut capped = game_with_cookies(15.0);
        capped.buy_producer("cursor").unwrap();
        capped.advance(20.0 * 3600.0);
        let mut exact = game_with_cookies(15.0);
        exact.buy_producer("cursor").unwrap();
        exact.advance(8.0 * 3600.0);
        assert!((capped.state.resource("cookies") - exact.state.resource("cookies")).abs() < 1e-6);
    }
}
