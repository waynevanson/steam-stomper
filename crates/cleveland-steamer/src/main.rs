//! Cleveland Steamer: an endless steam train clicker.
//!
//! Shovel coal into the firebox to keep the engine moving. Coal burns into
//! distance and fare; the line never ends. Online, players share a
//! server-authoritative lobby train; offline (`CLEVELAND_STEAMER_OFFLINE=1`)
//! the game falls back to a local solo run.

mod capture;
mod fire;
mod game;
mod module_bindings;
mod net;
mod save;
mod simulation;
mod ui;

use bevy::prelude::*;
use bevy::window::{WindowPosition, WindowResizeConstraints, WindowResolution};
use bevy::winit::WinitSettings;

fn main() {
    #[cfg(debug_assertions)]
    prefer_x11_for_devtools();

    let capture = capture::CaptureConfig::from_env();
    let (save_state, initial_game) = match &capture {
        Some(config) => (save::SaveState::capture(), config.scenario_state()),
        None => save::SaveState::load(),
    };
    let mut net_config = net::NetConfig::from_env(save_state.token.clone());
    if capture.is_some() {
        net_config.enabled = false;
    }

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Cleveland Steamer".to_string(),
            // Mobile portrait first: the layout is designed for a phone-sized
            // viewport, though it remains fluid if the window is resized.
            resolution: WindowResolution::new(390, 844),
            position: primary_window_position(),
            resize_constraints: WindowResizeConstraints {
                min_width: 360.0,
                min_height: 640.0,
                ..default()
            },
            ..default()
        }),
        // Close requests are handled by the UI so the devtools window can hide
        // without being destroyed, and the primary window still exits cleanly.
        close_when_requested: false,
        ..default()
    }))
    .insert_resource(ClearColor(Color::srgb(0.078, 0.137, 0.110)))
    .insert_resource(initial_game)
    .insert_resource(save_state);

    if capture.is_some() {
        // Capture runs must keep ticking even when the window is not focused.
        app.insert_resource(WinitSettings::continuous());
    }

    net::add_networking(&mut app, &net_config);
    simulation::add_simulation(&mut app);
    ui::add_ui(&mut app);

    if let Some(config) = capture {
        capture::add_capture(&mut app, config);
    } else {
        app.add_systems(Update, save::autosave_system)
            .add_systems(Last, save::save_on_exit_system);
    }

    app.run();
}

fn primary_window_position() -> WindowPosition {
    #[cfg(debug_assertions)]
    {
        // Predictable placement in debug builds so the dev window can sit beside it.
        WindowPosition::Centered(bevy::window::MonitorSelection::Primary)
    }
    #[cfg(not(debug_assertions))]
    {
        WindowPosition::Automatic
    }
}

/// Wayland compositors do not let clients position top-level windows, so the
/// devtools window would always land on top of the game window. Debug builds
/// include the devtools, so prefer X11 (through XWayland when available) where
/// explicit window placement works; fall back to Wayland when only it exists.
#[cfg(debug_assertions)]
fn prefer_x11_for_devtools() {
    let has_display = std::env::var_os("DISPLAY").is_some_and(|value| !value.is_empty());
    let has_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|value| !value.is_empty());
    if has_display && has_wayland {
        std::env::remove_var("WAYLAND_DISPLAY");
        std::env::remove_var("WAYLAND_SOCKET");
    }
}
