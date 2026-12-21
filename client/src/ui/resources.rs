//! Resources owned by the UI layer.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::fire::{FireFluid, FireInput, TEXTURE_BYTES, TEXTURE_HEIGHT, TEXTURE_WIDTH};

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

/// The live Eulerian fire simulation and the texture it renders into.
#[derive(Resource)]
pub(crate) struct FireSimulation {
    pub(crate) fluid: FireFluid,
    pub(crate) texture: Handle<Image>,
    pixels: Vec<u8>,
    accumulator: f32,
    warmed: bool,
}

impl FireSimulation {
    pub(crate) fn new(images: &mut Assets<Image>) -> Self {
        let mut image = Image::new(
            Extent3d {
                width: TEXTURE_WIDTH,
                height: TEXTURE_HEIGHT,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            vec![0u8; TEXTURE_BYTES],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::linear();
        Self {
            fluid: FireFluid::default(),
            texture: images.add(image),
            pixels: vec![0u8; TEXTURE_BYTES],
            accumulator: 0.0,
            warmed: false,
        }
    }

    /// Advance the simulation in fixed substeps and upload the rendered field.
    pub(crate) fn step(&mut self, dt: f32, input: FireInput, images: &mut Assets<Image>) {
        const FIXED_DT: f32 = 1.0 / 60.0;
        const MAX_STEPS: usize = 4;
        const WARMUP_STEPS: usize = 60;
        let mut stepped = false;
        if !self.warmed {
            self.warmed = true;
            if input.burning {
                for _ in 0..WARMUP_STEPS {
                    self.fluid.simulate(FIXED_DT, &input);
                }
                stepped = true;
            }
        }
        self.accumulator = (self.accumulator + dt.max(0.0)).min(FIXED_DT * MAX_STEPS as f32);
        let mut steps = 0;
        while self.accumulator >= FIXED_DT && steps < MAX_STEPS {
            self.fluid.simulate(FIXED_DT, &input);
            self.accumulator -= FIXED_DT;
            steps += 1;
            stepped = true;
        }
        if !stepped {
            return;
        }
        self.fluid.render_into(&mut self.pixels);
        if let Some(mut image) = images.get_mut(&self.texture) {
            if let Some(data) = image.data.as_mut() {
                data.copy_from_slice(&self.pixels);
            }
        }
    }

    /// A raw copy of the last rendered temperature texture, for capture.
    pub(crate) fn snapshot(&self) -> Option<image::RgbaImage> {
        image::RgbaImage::from_raw(TEXTURE_WIDTH, TEXTURE_HEIGHT, self.pixels.clone())
    }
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

/// The debug-only fire tuning panel's open state. The panel itself is compiled
/// only in debug builds; the resource always exists so gameplay input can be
/// suppressed while the panel is open.
#[derive(Resource, Default)]
pub(crate) struct DevUi {
    pub(crate) open: bool,
}

impl DevUi {
    /// Read the initial panel visibility from `CLEVELAND_STEAMER_DEV_UI`.
    /// Release builds ignore it so a stray environment variable cannot
    /// suppress gameplay input.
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
