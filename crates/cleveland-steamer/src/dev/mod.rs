//! Developer-only tooling, compiled only into debug builds.
//!
//! The module owns the live fire-tuning and transport window, the deterministic
//! capture harness, and the window-management helpers that only exist so the
//! tuning window can sit beside the game. Release builds omit this module
//! entirely.

mod capture;
mod transport;
mod ui;

use bevy::prelude::*;
use bevy::window::{MonitorSelection, WindowPosition};

pub(crate) use capture::{add_capture, CaptureConfig};
pub(crate) use transport::DevTransport;
pub(crate) use ui::spawn_window;

/// The debug-only fire tuning window's open state.
#[derive(Resource, Default)]
pub(super) struct DevUi {
    pub(super) open: bool,
}

impl DevUi {
    /// Read the initial window visibility from `CLEVELAND_STEAMER_DEV_UI`.
    fn from_env() -> Self {
        let open = std::env::var("CLEVELAND_STEAMER_DEV_UI")
            .map(|value| matches!(value.trim(), "1" | "true" | "on"))
            .unwrap_or(false);
        Self { open }
    }
}

/// Register the developer tools' resources, systems, and observers.
pub(crate) fn add_dev(app: &mut App) {
    app.init_resource::<DevTransport>()
        .insert_resource(DevUi::from_env());

    ui::add_dev_ui(app);
}

/// Wayland compositors do not let clients position top-level windows, so the
/// devtools window would always land on top of the game window. Debug builds
/// include the devtools, so prefer X11 (through XWayland when available) where
/// explicit window placement works; fall back to Wayland when only it exists.
pub(crate) fn prefer_x11_for_devtools() {
    let has_display = std::env::var_os("DISPLAY").is_some_and(|value| !value.is_empty());
    let has_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|value| !value.is_empty());
    if has_display && has_wayland {
        std::env::remove_var("WAYLAND_DISPLAY");
        std::env::remove_var("WAYLAND_SOCKET");
    }
}

/// Predictable placement in debug builds so the dev window can sit beside the
/// game window.
pub(crate) fn primary_window_position() -> WindowPosition {
    WindowPosition::Centered(MonitorSelection::Primary)
}
