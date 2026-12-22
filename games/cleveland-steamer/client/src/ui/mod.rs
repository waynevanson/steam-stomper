//! Bevy UI for the endless train clicker.
//!
//! The interface is styled as a late-Victorian railway parlour: bottle-green
//! striped walls, aged parchment cards with brass double rules, engraved
//! small-cap headings, and tall nineteenth-century serif figures. An animated
//! lithograph strip of track and train runs across the top, engine gauges sit
//! on the left, the firebox furnace in the middle, and the SpacetimeDB rail
//! board underneath the gauges.
//!
//! The module is split by ECS role: [`components`] holds UI components,
//! [`resources`] holds UI resources, [`entities`] spawns the UI hierarchy, and
//! [`systems`] contains the input, observer, animation, and HUD systems.
//! [`style`] holds the shared palette and bundle constructors.

mod components;
#[cfg(debug_assertions)]
mod dev;
mod entities;
mod resources;
mod style;
mod systems;

use bevy::picking::cursor::CursorIconPlugin;
use bevy::prelude::*;

pub(crate) use components::FurnaceButton;
use resources::{DevUi, LobbyUi, OptionsUi, Toast};
pub(crate) use resources::{FireSimulation, ShovelFx};

pub(super) const MAX_LOBBY_ROWS: usize = 6;

/// Register the UI's resources, observers, and scheduled systems.
pub fn add_ui(app: &mut App) {
    app.add_plugins(CursorIconPlugin)
        .init_resource::<ShovelFx>()
        .init_resource::<Toast>()
        .init_resource::<LobbyUi>()
        .init_resource::<OptionsUi>()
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
                systems::simulate_fire,
                systems::tick_ui_fx,
                systems::animate_scene,
                systems::animate_furnace,
                systems::update_furnace_button,
                systems::show_feedback,
                systems::update_options_ui,
                systems::update_lobby_ui,
                systems::update_hud,
                systems::quit_on_escape,
            )
                .chain(),
        );

    #[cfg(debug_assertions)]
    dev::add_dev_ui(app);
}
