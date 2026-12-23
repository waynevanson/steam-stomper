//! Resources owned by the UI layer.

use std::collections::VecDeque;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::fire::{
    FireFluid, FireFluidSnapshot, FireInput, TEXTURE_BYTES, TEXTURE_HEIGHT, TEXTURE_WIDTH,
};

use super::components::LobbyField;

const TOAST_SECONDS: f32 = 1.7;
const FIXED_STEP_SECONDS: f32 = 1.0 / 60.0;
const MAX_STEPS_PER_FRAME: usize = 4;
const WARMUP_STEPS: usize = 60;
const MAX_TRANSPORT_HISTORY: usize = 1024;

#[derive(Resource, Clone)]
pub(super) struct Fonts {
    pub(super) heading: Handle<Font>,
    pub(super) body: Handle<Font>,
    pub(super) bold: Handle<Font>,
    pub(super) italic: Handle<Font>,
}

/// The live Eulerian fire simulation and the texture it renders into.
#[derive(Resource)]
pub(crate) struct FireSimulation {
    pub(crate) fluid: FireFluid,
    pub(crate) texture: Handle<Image>,
    pixels: Vec<u8>,
    accumulator: f32,
    warmed: bool,
    paused: bool,
    recording: bool,
    history: VecDeque<FireFluidSnapshot>,
    baseline: Option<(FireFluidSnapshot, bool)>,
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
            paused: false,
            recording: false,
            history: VecDeque::new(),
            baseline: None,
        }
    }

    /// Advance the simulation in fixed substeps and upload the rendered field.
    pub(crate) fn step(&mut self, dt: f32, input: FireInput, images: &mut Assets<Image>) {
        if self.paused {
            return;
        }
        let mut stepped = false;
        if !self.warmed {
            self.warmed = true;
            if input.burning {
                for _ in 0..WARMUP_STEPS {
                    self.simulate_fixed(&input);
                }
                stepped = true;
            }
        }
        self.accumulator =
            (self.accumulator + dt.max(0.0)).min(FIXED_STEP_SECONDS * MAX_STEPS_PER_FRAME as f32);
        let mut steps = 0;
        while self.accumulator >= FIXED_STEP_SECONDS && steps < MAX_STEPS_PER_FRAME {
            self.simulate_fixed(&input);
            self.accumulator -= FIXED_STEP_SECONDS;
            steps += 1;
            stepped = true;
        }
        if stepped {
            self.render(images);
        }
    }

    fn simulate_fixed(&mut self, input: &FireInput) {
        self.fluid.simulate(FIXED_STEP_SECONDS, input);
        self.record_state();
    }

    fn render(&mut self, images: &mut Assets<Image>) {
        self.fluid.render_into(&mut self.pixels);
        if let Some(mut image) = images.get_mut(&self.texture) {
            if let Some(data) = image.data.as_mut() {
                data.copy_from_slice(&self.pixels);
            }
        }
    }

    fn record_state(&mut self) {
        if !self.recording {
            return;
        }
        self.history.push_back(self.fluid.snapshot());
        while self.history.len() > MAX_TRANSPORT_HISTORY {
            self.history.pop_front();
        }
    }

    pub(crate) fn is_paused(&self) -> bool {
        self.paused
    }

    pub(crate) fn history_len(&self) -> usize {
        self.history.len()
    }

    pub(crate) fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        if paused {
            self.accumulator = 0.0;
        }
    }

    /// Keep or drop fixed-step snapshots for the dev transport. Recording
    /// starts from a fresh baseline at the current state.
    pub(crate) fn set_recording(&mut self, enabled: bool) {
        if self.recording == enabled {
            return;
        }
        self.recording = enabled;
        self.history.clear();
        self.baseline = None;
        if enabled {
            let snapshot = self.fluid.snapshot();
            self.baseline = Some((snapshot.clone(), self.warmed));
            self.history.push_back(snapshot);
        }
    }

    pub(crate) fn step_forward(
        &mut self,
        ticks: usize,
        input: FireInput,
        images: &mut Assets<Image>,
    ) {
        if ticks == 0 {
            return;
        }
        self.paused = true;
        self.accumulator = 0.0;
        if !self.warmed {
            self.warmed = true;
            if input.burning {
                for _ in 0..WARMUP_STEPS {
                    self.simulate_fixed(&input);
                }
            }
        }
        for _ in 0..ticks {
            self.simulate_fixed(&input);
        }
        self.render(images);
    }

    pub(crate) fn step_back(&mut self, ticks: usize, images: &mut Assets<Image>) {
        if ticks == 0 {
            return;
        }
        self.paused = true;
        self.accumulator = 0.0;
        let mut rewound = 0;
        while rewound < ticks && self.history.len() > 1 {
            self.history.pop_back();
            rewound += 1;
        }
        if rewound == 0 {
            return;
        }
        if let Some(snapshot) = self.history.back() {
            self.fluid.restore(snapshot);
        }
        self.render(images);
    }

    pub(crate) fn reset_to_baseline(&mut self, images: &mut Assets<Image>) {
        let Some((baseline, warmed)) = self.baseline.as_ref() else {
            return;
        };
        self.fluid.restore(baseline);
        self.warmed = *warmed;
        self.accumulator = 0.0;
        self.history.clear();
        self.history.push_back(baseline.clone());
        self.render(images);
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

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: FireInput = FireInput {
        burning: true,
        heat: 0.9,
        choke: 0.0,
    };

    #[test]
    fn transport_pauses_steps_and_resets_the_fire_simulation() {
        let mut images = Assets::<Image>::default();
        let mut fire = FireSimulation::new(&mut images);

        // Warm the fluid before recording so the baseline is a steady fire.
        fire.step(1.0, INPUT, &mut images);
        fire.set_recording(true);
        let baseline = fire.fluid.snapshot();
        fire.set_paused(true);

        // A paused real-time step does nothing.
        fire.step(1.0, INPUT, &mut images);
        assert_eq!(fire.fluid.snapshot(), baseline);

        fire.step_forward(10, INPUT, &mut images);
        assert_eq!(fire.history_len(), 11);
        let after_ten = fire.fluid.snapshot();

        fire.step_back(4, &mut images);
        assert_eq!(fire.history_len(), 7);
        fire.step_forward(4, INPUT, &mut images);
        assert_eq!(fire.fluid.snapshot(), after_ten);

        fire.reset_to_baseline(&mut images);
        assert_eq!(fire.fluid.snapshot(), baseline);
        assert_eq!(fire.history_len(), 1);

        fire.set_paused(false);
        assert!(!fire.is_paused());
        fire.step(FIXED_STEP_SECONDS, INPUT, &mut images);
        assert_ne!(fire.fluid.snapshot(), baseline);
    }
}
