//! Resources owned by the UI layer.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::fire::{
    FireFluid, FireFluidSnapshot, FireInput, TEXTURE_BYTES, TEXTURE_HEIGHT, TEXTURE_WIDTH,
};
use crate::game::{GameState, FIREBOX_COAL_CAPACITY, FIREBOX_OVERFEED};

use super::components::LobbyField;

const TOAST_SECONDS: f32 = 1.7;
pub(crate) const SIM_TICK_SECONDS: f64 = 1.0 / 60.0;
const FIXED_STEP_SECONDS: f32 = SIM_TICK_SECONDS as f32;
const MAX_FRAME_TICKS: usize = 15;
const WARMUP_STEPS: usize = 60;

#[derive(Resource, Clone)]
pub(super) struct Fonts {
    pub(super) heading: Handle<Font>,
    pub(super) body: Handle<Font>,
    pub(super) bold: Handle<Font>,
    pub(super) italic: Handle<Font>,
}

/// Application-wide simulation run/pause state and fixed-tick accumulator.
#[derive(Resource, Default)]
pub(crate) struct SimulationControl {
    paused: bool,
    accumulator: f64,
}

impl SimulationControl {
    pub(crate) fn is_paused(&self) -> bool {
        self.paused
    }

    #[cfg_attr(not(debug_assertions), allow(dead_code))]
    pub(crate) fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        if paused {
            self.accumulator = 0.0;
        }
    }

    #[cfg_attr(not(debug_assertions), allow(dead_code))]
    pub(crate) fn reset_accumulator(&mut self) {
        self.accumulator = 0.0;
    }

    /// Consume elapsed frame time and return how many fixed simulation ticks
    /// should run this frame.
    pub(crate) fn take_steps(&mut self, dt: f64) -> usize {
        if self.paused {
            self.accumulator = 0.0;
            return 0;
        }
        self.accumulator =
            (self.accumulator + dt.max(0.0)).min(SIM_TICK_SECONDS * MAX_FRAME_TICKS as f64);
        let mut steps = 0;
        while self.accumulator >= SIM_TICK_SECONDS {
            self.accumulator -= SIM_TICK_SECONDS;
            steps += 1;
        }
        steps
    }
}

/// The live Eulerian fire simulation and the texture it renders into.
#[derive(Resource)]
pub(crate) struct FireSimulation {
    pub(crate) fluid: FireFluid,
    pub(crate) texture: Handle<Image>,
    pixels: Vec<u8>,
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
            warmed: false,
        }
    }

    /// Advance the fluid by one fixed tick, warming it up on first use.
    pub(crate) fn advance_fixed(&mut self, input: FireInput) {
        if !self.warmed {
            self.warmed = true;
            if input.burning {
                for _ in 0..WARMUP_STEPS {
                    self.fluid.simulate(FIXED_STEP_SECONDS, &input);
                }
            }
        }
        self.fluid.simulate(FIXED_STEP_SECONDS, &input);
    }

    pub(crate) fn render(&mut self, images: &mut Assets<Image>) {
        self.fluid.render_into(&mut self.pixels);
        if let Some(mut image) = images.get_mut(&self.texture) {
            if let Some(data) = image.data.as_mut() {
                data.copy_from_slice(&self.pixels);
            }
        }
    }

    #[cfg_attr(not(debug_assertions), allow(dead_code))]
    pub(crate) fn warmed(&self) -> bool {
        self.warmed
    }

    #[cfg_attr(not(debug_assertions), allow(dead_code))]
    pub(crate) fn restore_state(&mut self, fluid: &FireFluidSnapshot, warmed: bool) {
        self.fluid.restore(fluid);
        self.warmed = warmed;
    }

    /// A raw copy of the last rendered temperature texture, for capture.
    pub(crate) fn snapshot(&self) -> Option<image::RgbaImage> {
        image::RgbaImage::from_raw(TEXTURE_WIDTH, TEXTURE_HEIGHT, self.pixels.clone())
    }
}

/// Advance both the game rules and the fire fluid by one fixed tick.
pub(crate) fn advance_tick(game: &mut GameState, fire: &mut FireSimulation) {
    if game.is_burning() || game.steam_pressure > 0.0 {
        game.tick(SIM_TICK_SECONDS);
    }
    let input = fire_input(game);
    fire.advance_fixed(input);
}

/// Build the fluid input for the current game state.
pub(crate) fn fire_input(game: &GameState) -> FireInput {
    let choke = if game.coal > FIREBOX_OVERFEED {
        ((game.coal - FIREBOX_OVERFEED) / (FIREBOX_COAL_CAPACITY - FIREBOX_OVERFEED))
            .clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    FireInput {
        burning: game.is_burning(),
        heat: game.fire_heat.clamp(0.0, 1.0) as f32,
        choke,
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

    #[test]
    fn paused_control_consumes_no_time() {
        let mut control = SimulationControl::default();
        control.set_paused(true);
        assert_eq!(control.take_steps(1.0), 0);
        control.set_paused(false);
        assert_eq!(control.take_steps(SIM_TICK_SECONDS * 0.5), 0);
        assert_eq!(control.take_steps(SIM_TICK_SECONDS * 0.5), 1);
    }

    #[test]
    fn fixed_steps_are_bounded_per_frame() {
        let mut control = SimulationControl::default();
        assert_eq!(control.take_steps(1.0), MAX_FRAME_TICKS);
        assert_eq!(control.take_steps(SIM_TICK_SECONDS * 2.0), 2);
    }

    #[test]
    fn reset_accumulator_discards_partial_time() {
        let mut control = SimulationControl::default();
        assert_eq!(control.take_steps(SIM_TICK_SECONDS * 0.75), 0);
        control.reset_accumulator();
        assert_eq!(control.take_steps(SIM_TICK_SECONDS * 0.75), 0);
        assert_eq!(control.take_steps(SIM_TICK_SECONDS * 0.75), 1);
    }
}
