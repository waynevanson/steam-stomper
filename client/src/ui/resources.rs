//! Resources owned by the UI layer.

use bevy::prelude::*;

use super::components::LobbyField;

const FEEDBACK_SECONDS: f32 = 0.55;
const TOAST_SECONDS: f32 = 1.7;

#[derive(Resource, Clone)]
pub(super) struct Fonts {
    pub(super) display: Handle<Font>,
    pub(super) heading: Handle<Font>,
    pub(super) body: Handle<Font>,
    pub(super) bold: Handle<Font>,
    pub(super) italic: Handle<Font>,
}

#[derive(Resource)]
pub(crate) struct ShovelFx {
    pub(super) timer: f32,
    pub(super) duration: f32,
    pub(super) amount: f64,
    pub(super) pulse: f32,
}

impl Default for ShovelFx {
    fn default() -> Self {
        Self {
            timer: 0.0,
            duration: FEEDBACK_SECONDS,
            amount: 0.0,
            pulse: 0.0,
        }
    }
}

impl ShovelFx {
    pub(crate) fn trigger(&mut self, amount: f64) {
        self.timer = self.duration;
        self.amount = amount;
        self.pulse = 1.0;
    }

    pub(super) fn tick(&mut self, dt: f32) {
        self.timer = (self.timer - dt).max(0.0);
        self.pulse = (self.pulse - dt * 5.0).max(0.0);
    }
}

/// Handles to the four procedurally generated flame textures, kept so the
/// capture loop can export the source images.
#[derive(Resource)]
pub(crate) struct FlameTextures(pub(crate) [Handle<Image>; 4]);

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
