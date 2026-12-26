//! Bevy UI for the endless train clicker.
//!
//! The interface is styled as a late-Victorian railway parlour: bottle-green
//! striped walls, aged parchment cards with brass double rules, engraved
//! small-cap headings, and tall nineteenth-century serif figures. The journey
//! readout runs across the top, and the middle is the steam cab's boiler
//! backhead: riveted iron, brass gauges, red handwheel valves, and a firebox
//! door whose window shows the live fire simulation.
//!
//! The module is split by ECS role and screen: [`components`] holds UI
//! components, [`resources`] holds UI resources, [`cab`] builds the steam-cab
//! furnace scene, [`entities`] spawns the main game page, [`lobby`] and
//! [`options`] build the other pages, and [`systems`] contains the input,
//! observer, animation, and HUD systems. [`style`] holds the shared palette and
//! bundle constructors.

mod cab;
mod coal;
mod components;
mod entities;
mod lobby;
mod lobby_controls;
mod options;
mod resources;
pub(crate) mod style;
mod supersample;
mod systems;

use bevy::picking::cursor::CursorIconPlugin;
use bevy::prelude::*;

#[cfg(debug_assertions)]
pub(crate) use components::FurnaceButton;
#[cfg(debug_assertions)]
pub(crate) use resources::Fonts;
use resources::{LobbyUi, OptionsUi, Toast};

/// Maximum lobby rows shown in the depot browser.
pub(super) const MAX_LOBBY_ROWS: usize = 6;

/// Register the UI's resources, observers, and scheduled systems.
pub fn add_ui(app: &mut App) {
    supersample::install(app);
    app.add_plugins(CursorIconPlugin)
        .init_resource::<Toast>()
        .init_resource::<LobbyUi>()
        .init_resource::<OptionsUi>()
        .add_observer(systems::on_activate)
        .add_observer(systems::on_lobby_activate)
        .add_observer(systems::on_options_activate)
        .add_systems(Startup, entities::setup)
        .add_systems(
            Update,
            (
                systems::lobby_keyboard,
                systems::keyboard_input,
                systems::simulate,
                systems::tick_toast,
                systems::animate_furnace,
                systems::animate_coal,
                systems::spawn_coal_on_shovel,
                systems::update_furnace_button,
                systems::show_feedback,
                systems::update_options_ui,
                systems::update_lobby_ui,
                systems::update_hud,
                systems::quit_on_escape,
                systems::close_primary_window,
            )
                .chain(),
        );
}
