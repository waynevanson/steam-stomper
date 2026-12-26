//! Resources owned by the UI layer.

use bevy::prelude::*;

use super::components::LobbyField;

const TOAST_SECONDS: f32 = 1.7;

#[derive(Resource, Clone)]
pub(super) struct Fonts {
    pub(super) heading: Handle<Font>,
    pub(super) body: Handle<Font>,
    pub(super) bold: Handle<Font>,
    pub(super) italic: Handle<Font>,
}

#[derive(Resource)]
pub(super) struct LobbyUi {
    pub(super) name: String,
    pub(super) join_code: String,
    pub(super) focus: Option<LobbyField>,
    pub(super) is_public: bool,
}

impl Default for LobbyUi {
    fn default() -> Self {
        Self {
            name: String::new(),
            join_code: String::new(),
            focus: None,
            is_public: true,
        }
    }
}

/// The debug-only fire tuning window's open state. The window itself is compiled
/// only in debug builds; the resource always exists so the dev module can sync
/// its visibility.
#[derive(Resource, Default)]
pub(crate) struct DevUi {
    pub(crate) open: bool,
}

impl DevUi {
    /// Read the initial window visibility from `CLEVELAND_STEAMER_DEV_UI`.
    /// Release builds ignore it so a stray environment variable cannot spawn
    /// the debug window.
    pub(crate) fn from_env() -> Self {
        let open = {
            #[cfg(debug_assertions)]
            {
                std::env::var("CLEVELAND_STEAMER_DEV_UI")
                    .map(|value| matches!(value.trim(), "1" | "true" | "on"))
                    .unwrap_or(false)
            }
            #[cfg(not(debug_assertions))]
            {
                false
            }
        };
        Self { open }
    }
}

#[derive(Resource, Default)]
pub(super) struct OptionsUi {
    pub(super) open: bool,
}

#[derive(Resource)]
pub(super) struct Toast {
    pub(super) message: String,
    pub(super) timer: f32,
    pub(super) ok: bool,
}

impl Default for Toast {
    fn default() -> Self {
        Self {
            message: String::new(),
            timer: 0.0,
            ok: true,
        }
    }
}

impl Toast {
    pub(super) fn show(&mut self, message: impl Into<String>, ok: bool) {
        self.message = message.into();
        self.timer = TOAST_SECONDS;
        self.ok = ok;
    }

    pub(super) fn tick(&mut self, dt: f32) {
        self.timer = (self.timer - dt).max(0.0);
    }
}
