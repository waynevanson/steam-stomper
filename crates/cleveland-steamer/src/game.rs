//! Client-side view of the shared simulation rules and number formatting.

#[cfg(debug_assertions)]
pub use cleveland_steamer_sim::coal_temperature_c;
pub use cleveland_steamer_sim::{
    heat_to_celsius, GameState, FIREBOX_COAL_CAPACITY, FIREBOX_OVERFEED, MAX_FIRE_TEMP_C,
    SAFETY_VALVE_PRESSURE,
};
pub use clicker_core::format::{format_count, format_decimal, group_thousands};

use crate::module_bindings::Lobby;

/// Build the locally displayed run from an authoritative lobby row.
pub fn game_from_lobby(row: &Lobby) -> GameState {
    let mut game = GameState {
        coal: row.coal,
        fire_heat: row.fire_heat,
        steam_pressure: row.steam_pressure,
        distance: row.distance,
        fare: row.fare,
        shovels: row.shovels,
    };
    game.sanitize();
    game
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_uses_grouped_metres_then_suffixes() {
        assert_eq!(format_distance(0.0), "0 m");
        assert_eq!(format_distance(12_345.6), "12,345 m");
        assert_eq!(format_distance(2_500_000.0), "2.5M m");
        assert_eq!(format_distance(f64::NAN), "MAX m");
    }
}
