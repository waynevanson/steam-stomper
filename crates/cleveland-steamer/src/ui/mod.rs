//! Bevy UI for the endless train clicker.
//!
//! The interface is styled as a late-Victorian railway parlour: bottle-green
//! striped walls, aged parchment cards with brass double rules, engraved
//! small-cap headings, and tall nineteenth-century serif figures. The journey
//! readout runs across the top, the firebox furnace fills the middle, and the
//! coal, heat, and pressure gauges sit underneath it.
//!
//! The module is split by ECS role: [`components`] holds UI components,
//! [`resources`] holds UI resources, [`entities`] spawns the UI hierarchy, and
//! [`systems`] contains the input, observer, animation, and HUD systems.
//! [`style`] holds the shared palette and bundle constructors.

mod components;
#[cfg(debug_assertions)]
mod dev;
mod entities;
#[cfg(debug_assertions)]
mod playback;
mod resources;
mod style;
mod systems;

use bevy::picking::cursor::CursorIconPlugin;
use bevy::prelude::*;

pub(crate) use components::FurnaceButton;
use resources::{DevUi, LobbyUi, OptionsUi, Toast};
pub(crate) use resources::{FireSimulation, SimulationControl};

/// Maximum lobby rows shown in the depot browser.
pub(super) const MAX_LOBBY_ROWS: usize = 6;

/// Register the UI's resources, observers, and scheduled systems.
pub fn add_ui(app: &mut App) {
    app.add_plugins(CursorIconPlugin)
        .init_resource::<Toast>()
        .init_resource::<LobbyUi>()
        .init_resource::<OptionsUi>()
        .init_resource::<SimulationControl>()
        .insert_resource(DevUi::from_env())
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

    #[cfg(debug_assertions)]
    {
        app.init_resource::<playback::DevPlayback>();
        dev::add_dev_ui(app);
    }
}
