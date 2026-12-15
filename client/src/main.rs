//! Cleveland Steamer: an endless steam train clicker.
//!
//! Shovel coal into the firebox to keep the engine moving. Coal burns into
//! distance and fare; fare buys endlessly repeatable upgrades; the line never
//! ends. Online, players share a server-authoritative lobby train; offline
//! (`CLEVELAND_STEAMER_OFFLINE=1`) the game falls back to a local solo run.

mod game;
mod module_bindings;
mod net;
mod save;
mod ui;

use bevy::prelude::*;
use bevy::window::{WindowResizeConstraints, WindowResolution};

fn main() {
    let (save_state, initial_game) = save::SaveState::load();
    let net_config = net::NetConfig::from_env(save_state.token.clone());

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Cleveland Steamer - Endless Line".to_string(),
            resolution: WindowResolution::new(1280, 720),
            resize_constraints: WindowResizeConstraints {
                min_width: 1120.0,
                min_height: 700.0,
                ..default()
            },
            ..default()
        }),
        ..default()
    }))
    .insert_resource(ClearColor(Color::srgb(0.078, 0.137, 0.110)))
    .insert_resource(initial_game)
    .insert_resource(save_state);

    net::add_networking(&mut app, &net_config);
    ui::add_ui(&mut app);

    app.add_systems(Update, save::autosave_system)
        .add_systems(Last, save::save_on_exit_system)
        .run();
}
