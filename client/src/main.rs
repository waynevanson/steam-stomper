//! Train Ranch — a comic-strip game about a steam train, coal, and sparks.
//!
//! The game is playable offline. When a SpacetimeDB server is configured, run
//! summaries are also mirrored to the public Rail Board.

mod art;
mod data;
mod module_bindings;
mod online;
mod progress;
mod run;
mod scenes;
mod state;
mod theme;
mod ui;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use crate::state::{InputLock, Scene};

fn main() {
    App::new()
        .insert_resource(ClearColor(theme::INK))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "TRAIN RANCH".to_string(),
                        resolution: WindowResolution::new(1280.0, 720.0),
                        resizable: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .init_state::<Scene>()
        .enable_state_scoped_entities::<Scene>()
        .init_resource::<InputLock>()
        .init_resource::<run::RunState>()
        .add_systems(
            Startup,
            (
                setup_camera,
                theme::load_fonts,
                online::start_online,
                load_game,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (state::tick_input_lock, online::poll_online, close_on_escape),
        )
        .add_plugins(scenes::ScenesPlugin)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn load_game(mut commands: Commands) {
    commands.insert_resource(progress::load_progress());
}

fn close_on_escape(keys: Res<ButtonInput<KeyCode>>, mut exit: EventWriter<AppExit>) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}
