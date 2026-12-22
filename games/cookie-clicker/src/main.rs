//! Tiny terminal demo for the Cookie Clicker reference game.
//!
//! Run with `cargo run -p cookie-clicker`. Type `help` for commands.

use std::io::{self, Write};

use clicker_core::{format_count, format_decimal, Cost};
use cookie_clicker::new_game;

fn main() -> io::Result<()> {
    let mut game = new_game();
    println!("COOKIE CLICKER // clicker-core reference demo");
    println!("Type `help` for commands.");
    print_status(&game);

    loop {
        print!("> ");
        io::stdout().flush()?;
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let Some(command) = parts.first().copied() else {
            continue;
        };
        match command {
            "click" => {
                let count = parse_count(parts.get(1));
                let mut total = 0.0;
                for _ in 0..count {
                    total += game.click().amount;
                }
                println!("Baked {} cookies ({} clicks).", format_count(total), count);
            }
            "buy" => {
                let Some(id) = parts.get(1).copied() else {
                    println!("usage: buy <building> [count]");
                    continue;
                };
                let count = parse_count(parts.get(2));
                for _ in 0..count {
                    match game.buy_producer(id) {
                        Ok(purchase) => {
                            println!(
                                "Bought {} (owned: {}) for {}.",
                                id,
                                purchase.owned,
                                format_costs(&purchase.cost)
                            );
                        }
                        Err(err) => {
                            println!("{err}");
                            break;
                        }
                    }
                }
            }
            "upgrade" => {
                let Some(id) = parts.get(1).copied() else {
                    println!("usage: upgrade <upgrade>");
                    continue;
                };
                match game.buy_upgrade(id) {
                    Ok(purchase) => {
                        println!(
                            "Bought {} (level {}) for {}.",
                            id,
                            purchase.level,
                            format_costs(&purchase.cost)
                        );
                    }
                    Err(err) => println!("{err}"),
                }
            }
            "wait" => {
                let seconds = parts
                    .get(1)
                    .and_then(|value| value.parse::<f64>().ok())
                    .unwrap_or(1.0);
                game.advance(seconds);
                println!("Waited {seconds}s.");
                print_status(&game);
            }
            "event" => match game.pending_event_ids().first().copied() {
                Some(id) => {
                    let id = id.to_string();
                    match game.consume_event(&id) {
                        Ok(outcome) => {
                            println!("{}: {}", outcome.event, outcome.reward);
                            for (resource, amount) in outcome.granted {
                                println!("  +{} {}", format_count(amount), resource);
                            }
                            for buff in outcome.buffs {
                                println!("  buff active: {buff}");
                            }
                        }
                        Err(err) => println!("{err}"),
                    }
                }
                None => println!("No event is waiting right now."),
            },
            "ascend" => match game.ascend() {
                Ok(outcome) => {
                    println!(
                        "Ascended to prestige level {} (+{} {}).",
                        outcome.level,
                        format_count(outcome.gained),
                        outcome.currency
                    );
                }
                Err(err) => println!("{err}"),
            },
            "status" => print_status(&game),
            "buildings" => print_buildings(&game),
            "upgrades" => print_upgrades(&game),
            "help" => print_help(),
            "quit" | "exit" => break,
            other => println!("Unknown command `{other}`. Type `help`."),
        }
    }
    Ok(())
}

fn parse_count(part: Option<&&str>) -> u32 {
    part.and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(1)
        .max(1)
}

fn format_costs(costs: &[Cost]) -> String {
    costs
        .iter()
        .map(|cost| format!("{} {}", format_count(cost.amount), cost.resource))
        .collect::<Vec<_>>()
        .join(", ")
}

fn cookies_per_second(game: &clicker_core::Clicker) -> f64 {
    game.production_per_second()
        .get("cookies")
        .copied()
        .unwrap_or(0.0)
}

fn print_status(game: &clicker_core::Clicker) {
    let cookies = game.state.resource("cookies");
    let chips = game.state.resource("heavenly_chips");
    println!(
        "Cookies: {} ({}/s) | per click: {}",
        format_decimal(cookies, 2),
        format_decimal(cookies_per_second(game), 2),
        format_decimal(game.click_power(), 2)
    );
    println!(
        "Prestige: {} (ascensions: {}) | chips: {}",
        game.state.prestige.level,
        game.state.prestige.ascensions,
        format_decimal(chips, 0)
    );
    if !game.state.buffs.is_empty() {
        let buffs: Vec<String> = game
            .state
            .buffs
            .iter()
            .map(|buff| format!("{} ({:.0}s)", buff.name, buff.remaining))
            .collect();
        println!("Buffs: {}", buffs.join(", "));
    }
    let pending = game.pending_event_ids();
    if !pending.is_empty() {
        println!("Golden cookie ready! Type `event` to claim it ({pending:?}).");
    }
}

fn print_buildings(game: &clicker_core::Clicker) {
    for def in game.available_producers() {
        let cost = game
            .producer_cost(&def.id)
            .map(|costs| format_costs(&costs))
            .unwrap_or_default();
        let owned = game.state.producer_count(&def.id);
        let output = def
            .base_output
            .iter()
            .map(|out| {
                format!(
                    "{} {}/s each",
                    format_decimal(out.amount_per_second, 2),
                    out.resource
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        println!(
            "{:<14} owned {:>4}  cost {:>18}  ({output})",
            def.id, owned, cost
        );
    }
}

fn print_upgrades(game: &clicker_core::Clicker) {
    let available = game.available_upgrades();
    if available.is_empty() {
        println!("No upgrades available yet.");
        return;
    }
    for def in available {
        let cost = game
            .upgrade_cost(&def.id)
            .map(|costs| format_costs(&costs))
            .unwrap_or_default();
        let marker = if game.can_buy_upgrade(&def.id) {
            "buy"
        } else {
            "   "
        };
        println!("[{marker}] {:<28} {cost}", def.id);
    }
}

fn print_help() {
    println!("Commands:");
    println!("  click [count]          bake cookies by hand");
    println!("  buy <building> [count] buy a building");
    println!("  upgrade <upgrade>      buy a one-off upgrade");
    println!("  wait <seconds>         advance time (spawns golden cookies)");
    println!("  event                  claim a pending golden cookie");
    println!("  buildings              list buildings and costs");
    println!("  upgrades               list available upgrades");
    println!("  status                 show the current run");
    println!("  ascend                 prestige for Heavenly Chips");
    println!("  quit                   leave the demo");
}
