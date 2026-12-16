//! Client-side view of the shared simulation rules and number formatting.

pub use cleveland_steamer_sim::{
    FireStatus, GameState, UpgradeKind, AIRFLOW_CAPACITY, ALL_UPGRADES, BOILER_CAPACITY,
    EVEN_FIRE_HEAT, FIREBOX_COAL_CAPACITY, FIREBOX_OVERFEED, KINDLE_COAL_MAX, TENDER_CAPACITY,
};

use crate::module_bindings::Lobby;

/// Build the locally displayed run from an authoritative lobby row.
pub fn game_from_lobby(row: &Lobby) -> GameState {
    let mut game = GameState {
        coal: row.coal,
        boiler_water: row.boiler_water,
        tender_water: row.tender_water,
        fire_heat: row.fire_heat,
        air: row.air,
        distance: row.distance,
        fare: row.fare,
        shovels: row.shovels,
        shovel_level: row.shovel_level,
        fire_level: row.fire_level,
        wheel_level: row.wheel_level,
        stoker_level: row.stoker_level,
        conductor_level: row.conductor_level,
    };
    game.sanitize();
    game
}

const SUFFIXES: [&str; 10] = ["", "K", "M", "B", "T", "Qa", "Qi", "Sx", "Sp", "Oc"];

/// Compact number with K/M/B/... suffixes, used for costs and large scores.
pub fn format_count(value: f64) -> String {
    if !value.is_finite() {
        return "MAX".to_string();
    }
    let value = value.max(0.0);
    if value < 1_000.0 {
        return format!("{value:.0}");
    }

    let mut tier = 0usize;
    let mut scale = 1.0_f64;
    while value >= scale * 1_000.0 && tier < SUFFIXES.len() - 1 {
        scale *= 1_000.0;
        tier += 1;
    }
    let scaled = value / scale;
    if scaled >= 1_000.0 {
        return format!("{value:.2e}");
    }

    format!("{}{}", trim_decimal(scaled, 2), SUFFIXES[tier])
}

/// One-decimal style amounts under 1000, compact suffix above that.
pub fn format_decimal(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return "MAX".to_string();
    }
    let value = value.max(0.0);
    if value < 1_000.0 {
        format!("{value:.decimals$}")
    } else {
        format_count(value)
    }
}

/// Distance with grouped metres below a million, then compact suffixes.
pub fn format_distance(distance: f64) -> String {
    if !distance.is_finite() {
        return "MAX m".to_string();
    }
    let distance = distance.max(0.0);
    if distance < 1_000_000.0 {
        format!("{} m", group_thousands(distance.floor() as u64))
    } else {
        format!("{} m", format_count(distance))
    }
}

/// Group an integer with commas, e.g. `12345` becomes `12,345`.
pub fn group_thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn trim_decimal(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    if !text.contains('.') {
        return text;
    }
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatting_is_readable_at_every_scale() {
        assert_eq!(format_count(12.0), "12");
        assert_eq!(format_count(1_500.0), "1.5K");
        assert_eq!(format_count(2_500_000.0), "2.5M");
        assert_eq!(format_count(1.0e15), "1Qa");
        assert_eq!(format_count(1.0e18), "1Qi");
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(999), "999");
        assert_eq!(group_thousands(1_000), "1,000");
        assert_eq!(group_thousands(12_345_678), "12,345,678");
        assert_eq!(format_distance(12_345.6), "12,345 m");
        assert_eq!(format_distance(2_500_000.0), "2.5M m");
        assert_eq!(format_decimal(2.34, 1), "2.3");
        assert_eq!(format_decimal(0.0, 1), "0.0");
    }
}
