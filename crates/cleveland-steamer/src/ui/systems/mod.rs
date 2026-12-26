//! UI systems: input, observers, simulation, animation, and HUD updates.
//!
//! The systems are split by concern: `input` and `observers` handle player
//! actions, `lobby_ui` and `hud` refresh visible state, `sim` advances the
//! fixed-tick run, and `helpers` holds shared UI mutation utilities.

mod coal;
mod helpers;
mod hud;
mod input;
mod lobby_ui;
mod observers;
mod sim;

pub(super) use coal::{animate_coal, spawn_coal_on_shovel};
pub(super) use hud::update_hud;
pub(super) use input::{
    close_primary_window, keyboard_input, lobby_keyboard, on_activate, quit_on_escape,
};
pub(super) use lobby_ui::update_lobby_ui;
pub(super) use observers::{
    on_lobby_activate, on_options_activate, show_feedback, update_options_ui,
};
pub(super) use sim::{animate_furnace, simulate, tick_toast, update_furnace_button};
