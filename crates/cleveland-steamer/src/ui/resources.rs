//! Resources owned by the UI layer.

use bevy::prelude::*;

use super::components::LobbyField;

const TOAST_SECONDS: f32 = 1.7;

#[derive(Resource, Clone)]
pub(crate) struct Fonts {
    pub(crate) heading: Handle<Font>,
    pub(crate) body: Handle<Font>,
    pub(crate) bold: Handle<Font>,
    pub(crate) italic: Handle<Font>,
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
