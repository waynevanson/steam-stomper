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

use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;
use bevy::{app::MainScheduleOrder, window::WindowResolution};

use crate::state::{InputLock, Scene};

/// Startup work that must finish before the first [`StateTransition`]. Bevy runs
/// the initial state transition before the `Startup` schedules, but the first
/// scene's `OnEnter` systems need resources such as [`theme::Fonts`] and
/// [`progress::Progress`].
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct PreStateStartup;

fn main() {
    let mut app = App::new();

    app.insert_resource(ClearColor(theme::INK))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "TRAIN RANCH".to_string(),
                        resolution: WindowResolution::new(1280, 720),
                        resizable: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .init_state::<Scene>()
        .init_resource::<InputLock>()
        .init_resource::<run::RunState>()
        .add_systems(
            Update,
            (state::tick_input_lock, online::poll_online, close_on_escape),
        )
        .add_plugins(scenes::ScenesPlugin);

    app.add_systems(
        PreStateStartup,
        (
            setup_camera,
            theme::load_fonts,
            online::start_online,
            load_game,
        )
            .chain(),
    );
    app.world_mut()
        .resource_mut::<MainScheduleOrder>()
        .insert_startup_before(StateTransition, PreStateStartup);

    app.run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn load_game(mut commands: Commands) {
    commands.insert_resource(progress::load_progress());
}

fn close_on_escape(keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}
