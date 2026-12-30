//! Fixed-tick simulation stepping and the resources that own it.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};

#[cfg(debug_assertions)]
use crate::fire::FireTuning;
use crate::fire::{FireInput, TEXTURE_HEIGHT, TEXTURE_WIDTH};
use crate::fire_gpu::GpuFire;
use crate::game::{GameState, FIREBOX_COAL_CAPACITY, FIREBOX_OVERFEED};

const SIM_TICK_SECONDS: f64 = 1.0 / 60.0;
pub(crate) const FIXED_STEP_SECONDS: f32 = SIM_TICK_SECONDS as f32;
const MAX_FRAME_TICKS: usize = 15;
const WARMUP_STEPS: usize = 60;

/// Register the simulation's resources.
pub fn add_simulation(app: &mut App) {
    app.init_resource::<SimulationControl>();
    app.add_plugins(crate::fire_gpu::FireGpuPlugin);
}

/// Debug information attached to [`SimulationControl`]: pause state and queued
/// step requests from the developer transport.
#[cfg(debug_assertions)]
#[derive(Default)]
struct SimulationDebug {
    paused: bool,
    pending_steps: usize,
}

/// Application-wide simulation fixed-tick accumulator.
#[derive(Resource, Default)]
pub(crate) struct SimulationControl {
    accumulator: f64,
    #[cfg(debug_assertions)]
    debug: SimulationDebug,
}

impl SimulationControl {
    /// Consume elapsed frame time and return how many fixed simulation ticks
    /// should run this frame, including any queued debug steps.
    pub(crate) fn take_steps(&mut self, dt: f64) -> usize {
        #[cfg(debug_assertions)]
        {
            let queued = std::mem::take(&mut self.debug.pending_steps);
            if self.debug.paused {
                self.accumulator = 0.0;
                return queued;
            }
            queued + self.advance_steps(dt)
        }
        #[cfg(not(debug_assertions))]
        {
            self.advance_steps(dt)
        }
    }

    fn advance_steps(&mut self, dt: f64) -> usize {
        self.accumulator =
            (self.accumulator + dt.max(0.0)).min(SIM_TICK_SECONDS * MAX_FRAME_TICKS as f64);
        let mut steps = 0;
        while self.accumulator >= SIM_TICK_SECONDS {
            self.accumulator -= SIM_TICK_SECONDS;
            steps += 1;
        }
        steps
    }

    /// Whether the developer transport has paused the game simulation.
    #[cfg(debug_assertions)]
    pub(crate) fn is_paused(&self) -> bool {
        self.debug.paused
    }

    /// Pause the simulation and discard partial frame time.
    #[cfg(debug_assertions)]
    pub(crate) fn pause(&mut self) {
        self.debug.paused = true;
        self.accumulator = 0.0;
    }

    /// Resume normal time-driven simulation.
    #[cfg(debug_assertions)]
    pub(crate) fn resume(&mut self) {
        self.debug.paused = false;
        self.accumulator = 0.0;
    }

    /// Pause and queue `ticks` fixed steps for the next [`Self::take_steps`].
    #[cfg(debug_assertions)]
    pub(crate) fn step(&mut self, ticks: usize) {
        self.pause();
        self.debug.pending_steps = self.debug.pending_steps.saturating_add(ticks);
    }

    /// Drop queued steps without running them.
    #[cfg(debug_assertions)]
    pub(crate) fn clear_pending_steps(&mut self) {
        self.debug.pending_steps = 0;
    }
}

/// The live Eulerian fire simulation and the texture it renders into.
#[derive(Resource)]
pub(crate) struct FireSimulation {
    pub(crate) texture: Handle<Image>,
    pub(crate) gpu: GpuFire,
}

impl FireSimulation {
    pub(crate) fn new(images: &mut Assets<Image>) -> Self {
        // The compute shader writes linear colour + alpha straight into this
        // texture; the UI samples Rgba16Float without an sRGB decode.
        let mut image = Image::new_uninit(
            Extent3d {
                width: TEXTURE_WIDTH,
                height: TEXTURE_HEIGHT,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            TextureFormat::Rgba16Float,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_descriptor.usage |= TextureUsages::STORAGE_BINDING | TextureUsages::COPY_SRC;
        image.sampler = ImageSampler::linear();
        Self {
            texture: images.add(image),
            gpu: GpuFire::new(),
        }
    }

    /// Advance the fluid by one fixed tick, warming it up on first use.
    pub(crate) fn advance_fixed(&mut self, input: FireInput) {
        if !self.gpu.warmed {
            self.gpu.warmed = true;
            if input.burning {
                self.gpu.tick += WARMUP_STEPS as u64;
            }
        }
        self.gpu.tick += 1;
        self.gpu.input = input;
    }

    /// The live tuning values driving this fire simulation.
    #[cfg(debug_assertions)]
    pub(crate) fn tuning(&self) -> FireTuning {
        self.gpu.tuning
    }

    /// Replace the live tuning values.
    #[cfg(debug_assertions)]
    pub(crate) fn set_tuning(&mut self, tuning: FireTuning) {
        self.gpu.tuning = tuning;
    }

    /// A raw copy of the last rendered temperature texture, for capture.
    #[cfg(debug_assertions)]
    pub(crate) fn snapshot(&self) -> Option<image::RgbaImage> {
        self.gpu.snapshot()
    }

    /// Decode an asynchronous readback of the GPU fire texture for capture.
    #[cfg(debug_assertions)]
    pub(crate) fn accept_gpu_readback(&mut self, data: &[u8]) {
        self.gpu
            .set_snapshot(crate::fire_gpu::decode_readback(data));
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
fn fire_input(game: &GameState) -> FireInput {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_steps_are_bounded_per_frame() {
        let mut control = SimulationControl::default();
        assert_eq!(control.take_steps(1.0), MAX_FRAME_TICKS);
        assert_eq!(control.take_steps(SIM_TICK_SECONDS * 2.0), 2);
    }

    #[cfg(debug_assertions)]
    #[test]
    fn paused_control_consumes_no_time() {
        let mut control = SimulationControl::default();
        control.pause();
        assert_eq!(control.take_steps(1.0), 0);
        control.resume();
        assert_eq!(control.take_steps(SIM_TICK_SECONDS * 0.5), 0);
        assert_eq!(control.take_steps(SIM_TICK_SECONDS * 0.5), 1);
    }

    #[cfg(debug_assertions)]
    #[test]
    fn queued_steps_run_while_paused() {
        let mut control = SimulationControl::default();
        control.step(25);
        assert!(control.is_paused());
        assert_eq!(control.take_steps(1.0), 25);
        assert_eq!(control.take_steps(1.0), 0);
    }

    #[cfg(debug_assertions)]
    #[test]
    fn pending_steps_can_be_cleared() {
        let mut control = SimulationControl::default();
        control.step(5);
        control.clear_pending_steps();
        assert_eq!(control.take_steps(1.0), 0);
    }
}
