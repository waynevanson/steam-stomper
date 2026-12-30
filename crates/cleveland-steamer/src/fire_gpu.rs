//! WGSL compute implementation of the Eulerian fire simulation.
//!
//! The CPU solver in `fire.rs` is retained as the tested reference; this
//! module mirrors its phases as compute entry points in `assets/fire_gpu.wgsl`,
//! ping-pongs the state buffers between passes, and writes the colour-ramped
//! firebox texture directly on the GPU. The main world only forwards fixed-tick
//! inputs and reads back the texture when capture mode asks for a snapshot.

use std::borrow::Cow;

use bevy::core_pipeline::schedule::camera_driver;
use bevy::prelude::*;
use bevy::render::{
    render_asset::RenderAssets,
    render_resource::{
        binding_types::{storage_buffer_sized, texture_storage_2d, uniform_buffer},
        BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, Buffer,
        BufferDescriptor, BufferUsages, CachedComputePipelineId, CachedPipelineState,
        ComputePassDescriptor, ComputePipeline, ComputePipelineDescriptor, PipelineCache,
        ShaderStages, ShaderType, StorageTextureAccess, TextureFormat, UniformBuffer,
    },
    renderer::{RenderContext, RenderDevice, RenderGraph, RenderQueue},
    texture::GpuImage,
    Extract, ExtractSchedule, Render, RenderApp, RenderStartup, RenderSystems,
};
use bevy::shader::ShaderCacheError;

use crate::fire::{
    FireInput, FireTuning, GRID_COLS, GRID_ROWS, MAX_SWIRLS, SIM_HEIGHT, TEXTURE_HEIGHT,
    TEXTURE_WIDTH,
};
use crate::simulation::{FireSimulation, FIXED_STEP_SECONDS};

const SHADER_PATH: &str = "fire_gpu.wgsl";
const WORKGROUP_SIZE: u32 = 64;
const NUM_SOLVE_ITERATIONS: u32 = 10;
/// Upper bound on ticks replayed per rendered frame. Warm-up queues 61 ticks
/// at once; anything beyond this is carried into the next frame.
const MAX_STEPS_PER_FRAME: u64 = 128;

/// Padded grid dimensions, mirrored from `fire.rs`.
const NUM_X: u32 = (GRID_COLS + 2) as u32;
const NUM_Y: u32 = (GRID_ROWS + 2) as u32;
const CELLS: u32 = NUM_X * NUM_Y;
// Mirrored in the shader and checked by `shader_constants_match_rust_grid`.
#[allow(dead_code)]
const COLS: u32 = GRID_COLS as u32;
const ROWS: u32 = GRID_ROWS as u32;

/// Bytes in one `State` storage buffer (u, v and t).
const STATE_BYTES: u64 = CELLS as u64 * 3 * 4;
/// Bytes in the `Control` storage buffer (swirls, cursor and tick).
const CONTROL_BYTES: u64 = (MAX_SWIRLS as u64 * 6 + 2) * 4;

// --- Main-world queue --------------------------------------------------------

/// GPU-backend bookkeeping owned by [`FireSimulation`].
pub(crate) struct GpuFire {
    /// Monotonic count of fixed ticks requested by the game loop.
    pub(crate) tick: u64,
    pub(crate) input: FireInput,
    pub(crate) tuning: FireTuning,
    pub(crate) warmed: bool,
    #[cfg(debug_assertions)]
    snapshot: Option<image::RgbaImage>,
}

impl GpuFire {
    pub(crate) fn new() -> Self {
        Self {
            tick: 0,
            input: FireInput::default(),
            tuning: FireTuning::default(),
            warmed: false,
            #[cfg(debug_assertions)]
            snapshot: None,
        }
    }

    #[cfg(debug_assertions)]
    pub(crate) fn snapshot(&self) -> Option<image::RgbaImage> {
        self.snapshot.clone()
    }

    #[cfg(debug_assertions)]
    pub(crate) fn set_snapshot(&mut self, snapshot: Option<image::RgbaImage>) {
        self.snapshot = snapshot;
    }
}

// --- Shader parameters (encase uniform layout matching `struct Params`) ------

#[derive(ShaderType, Clone, Copy, Debug)]
struct FireGpuParams {
    dt: f32,
    h: f32,
    burning: f32,
    heat: f32,
    choke: f32,
    gravity: f32,
    swirl_time_span: f32,
    swirl_omega: f32,
    swirl_damping_rate: f32,
    swirl_probability: f32,
    swirl_radius: f32,
    fire_cooling_rate: f32,
    smoke_cooling_rate: f32,
    lift: f32,
    bed_coverage: f32,
    acceleration_rate: f32,
    firebox_draft: f32,
}

impl FireGpuParams {
    fn new(input: FireInput, tuning: FireTuning, dt: f32) -> Self {
        Self {
            dt,
            h: SIM_HEIGHT / ROWS as f32,
            burning: if input.burning { 1.0 } else { 0.0 },
            heat: input.heat.clamp(0.0, 1.0),
            choke: input.choke.clamp(0.0, 1.0),
            gravity: tuning.gravity,
            swirl_time_span: tuning.swirl_time_span,
            swirl_omega: tuning.swirl_omega,
            swirl_damping_rate: tuning.swirl_damping_rate,
            swirl_probability: tuning.swirl_probability,
            swirl_radius: tuning.swirl_radius,
            fire_cooling_rate: tuning.fire_cooling_rate,
            smoke_cooling_rate: tuning.smoke_cooling_rate,
            lift: tuning.lift,
            bed_coverage: tuning.bed_coverage,
            acceleration_rate: tuning.acceleration_rate,
            firebox_draft: tuning.firebox_draft,
        }
    }
}

impl Default for FireGpuParams {
    fn default() -> Self {
        Self::new(FireInput::default(), FireTuning::default(), 1.0 / 60.0)
    }
}

// --- Render-world resources --------------------------------------------------

#[derive(Resource)]
struct FireGpuPipelines {
    layout: BindGroupLayoutDescriptor,
    inc_tick: CachedComputePipelineId,
    integrate: CachedComputePipelineId,
    solve_red: CachedComputePipelineId,
    solve_blue: CachedComputePipelineId,
    extrapolate: CachedComputePipelineId,
    advect_vel: CachedComputePipelineId,
    advect_temp: CachedComputePipelineId,
    age_swirls: CachedComputePipelineId,
    splat_swirls: CachedComputePipelineId,
    ignite: CachedComputePipelineId,
    lift_draft: CachedComputePipelineId,
    smooth: CachedComputePipelineId,
    ramp: CachedComputePipelineId,
}

impl FireGpuPipelines {
    fn ids(&self) -> [CachedComputePipelineId; 13] {
        [
            self.inc_tick,
            self.integrate,
            self.solve_red,
            self.solve_blue,
            self.extrapolate,
            self.advect_vel,
            self.advect_temp,
            self.age_swirls,
            self.splat_swirls,
            self.ignite,
            self.lift_draft,
            self.smooth,
            self.ramp,
        ]
    }
}

#[derive(Resource)]
struct FireGpuBuffers {
    state_a: Buffer,
    state_b: Buffer,
    control: Buffer,
}

/// Per-frame inputs extracted from the main world.
#[derive(Resource, Default)]
struct FireGpuFrame {
    texture: Option<Handle<Image>>,
    tick: u64,
    params: Option<FireGpuParams>,
}

struct FireGpuBindGroups {
    /// `parity[p]` binds buffer p as `cur` and the other state buffer as `nxt`.
    parity: [BindGroup; 2],
    texture: Handle<Image>,
}

#[derive(Resource)]
struct FireGpuRenderState {
    last_tick: u64,
    parity: u32,
    params: UniformBuffer<FireGpuParams>,
    bind_groups: Option<FireGpuBindGroups>,
    reported_shader_error: bool,
}

impl Default for FireGpuRenderState {
    fn default() -> Self {
        Self {
            last_tick: 0,
            parity: 0,
            params: UniformBuffer::from(FireGpuParams::default()),
            bind_groups: None,
            reported_shader_error: false,
        }
    }
}

/// Adds the compute pipeline, extraction, preparation and graph node that run
/// the fire simulation on the GPU.
pub(crate) struct FireGpuPlugin;

impl Plugin for FireGpuPlugin {
    fn build(&self, app: &mut App) {
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .init_resource::<FireGpuFrame>()
            .init_resource::<FireGpuRenderState>()
            .add_systems(RenderStartup, init_fire_gpu)
            .add_systems(ExtractSchedule, extract_fire_gpu)
            .add_systems(
                Render,
                prepare_fire_gpu.in_set(RenderSystems::PrepareBindGroups),
            )
            .add_systems(RenderGraph, run_fire_gpu.before(camera_driver));
    }
}

// --- Render systems ----------------------------------------------------------

fn init_fire_gpu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    pipeline_cache: Res<PipelineCache>,
    render_device: Res<RenderDevice>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "fire_gpu_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                storage_buffer_sized(false, None),
                storage_buffer_sized(false, None),
                storage_buffer_sized(false, None),
                uniform_buffer::<FireGpuParams>(false),
                texture_storage_2d(TextureFormat::Rgba16Float, StorageTextureAccess::WriteOnly),
            ),
        ),
    );
    let shader = asset_server.load(SHADER_PATH);
    let queue = |entry: &'static str| {
        pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
            label: Some(format!("fire_gpu_{entry}").into()),
            layout: vec![layout.clone()],
            shader: shader.clone(),
            entry_point: Some(Cow::from(entry)),
            ..default()
        })
    };
    commands.insert_resource(FireGpuPipelines {
        layout: layout.clone(),
        inc_tick: queue("inc_tick"),
        integrate: queue("integrate"),
        solve_red: queue("solve_red"),
        solve_blue: queue("solve_blue"),
        extrapolate: queue("extrapolate"),
        advect_vel: queue("advect_vel"),
        advect_temp: queue("advect_temp"),
        age_swirls: queue("age_swirls"),
        splat_swirls: queue("splat_swirls"),
        ignite: queue("cool_ignite_spawn"),
        lift_draft: queue("lift_draft"),
        smooth: queue("smooth_front"),
        ramp: queue("ramp"),
    });

    let make_buffer = |label: &str, size: u64| {
        render_device.create_buffer(&BufferDescriptor {
            label: Some(label),
            size,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        })
    };
    commands.insert_resource(FireGpuBuffers {
        state_a: make_buffer("fire_gpu_state_a", STATE_BYTES),
        state_b: make_buffer("fire_gpu_state_b", STATE_BYTES),
        control: make_buffer("fire_gpu_control", CONTROL_BYTES),
    });
}

fn extract_fire_gpu(mut frame: ResMut<FireGpuFrame>, fire: Extract<Option<Res<FireSimulation>>>) {
    let Some(fire) = fire.as_ref() else {
        frame.texture = None;
        return;
    };
    frame.texture = Some(fire.texture.clone());
    frame.tick = fire.gpu.tick;
    frame.params = Some(FireGpuParams::new(
        fire.gpu.input,
        fire.gpu.tuning,
        FIXED_STEP_SECONDS,
    ));
}

#[allow(clippy::too_many_arguments)]
fn prepare_fire_gpu(
    mut state: ResMut<FireGpuRenderState>,
    frame: Res<FireGpuFrame>,
    buffers: Option<Res<FireGpuBuffers>>,
    pipelines: Option<Res<FireGpuPipelines>>,
    gpu_images: Res<RenderAssets<GpuImage>>,
    render_device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    pipeline_cache: Res<PipelineCache>,
) {
    let (Some(buffers), Some(pipelines)) = (buffers, pipelines) else {
        return;
    };
    if !state.reported_shader_error {
        for id in pipelines.ids() {
            match pipeline_cache.get_compute_pipeline_state(id) {
                CachedPipelineState::Err(
                    ShaderCacheError::ShaderNotLoaded(_)
                    | ShaderCacheError::ShaderImportNotYetAvailable,
                ) => {}
                CachedPipelineState::Err(err) => {
                    error!("fire GPU shader pipeline failed: {err}");
                    state.reported_shader_error = true;
                }
                _ => {}
            }
        }
    }
    let Some(params) = frame.params else {
        return;
    };
    state.params.set(params);
    state.params.write_buffer(&render_device, &queue);

    let Some(texture) = frame.texture.as_ref() else {
        return;
    };
    if state
        .bind_groups
        .as_ref()
        .is_some_and(|groups| &groups.texture == texture)
    {
        return;
    }
    let Some(gpu_image) = gpu_images.get(texture) else {
        return;
    };
    let layout = pipeline_cache.get_bind_group_layout(&pipelines.layout);
    let make = |cur: &Buffer, nxt: &Buffer| {
        render_device.create_bind_group(
            None,
            &layout,
            &BindGroupEntries::sequential((
                cur.as_entire_buffer_binding(),
                nxt.as_entire_buffer_binding(),
                buffers.control.as_entire_buffer_binding(),
                &state.params,
                &gpu_image.texture_view,
            )),
        )
    };
    let parity_a = make(&buffers.state_a, &buffers.state_b);
    let parity_b = make(&buffers.state_b, &buffers.state_a);
    state.bind_groups = Some(FireGpuBindGroups {
        parity: [parity_a, parity_b],
        texture: texture.clone(),
    });
}

struct ResolvedPipelines<'a> {
    inc_tick: &'a ComputePipeline,
    integrate: &'a ComputePipeline,
    solve_red: &'a ComputePipeline,
    solve_blue: &'a ComputePipeline,
    extrapolate: &'a ComputePipeline,
    advect_vel: &'a ComputePipeline,
    advect_temp: &'a ComputePipeline,
    age_swirls: &'a ComputePipeline,
    splat_swirls: &'a ComputePipeline,
    ignite: &'a ComputePipeline,
    lift_draft: &'a ComputePipeline,
    smooth: &'a ComputePipeline,
    ramp: &'a ComputePipeline,
}

impl<'a> ResolvedPipelines<'a> {
    fn resolve(cache: &'a PipelineCache, ids: &FireGpuPipelines) -> Option<Self> {
        Some(Self {
            inc_tick: cache.get_compute_pipeline(ids.inc_tick)?,
            integrate: cache.get_compute_pipeline(ids.integrate)?,
            solve_red: cache.get_compute_pipeline(ids.solve_red)?,
            solve_blue: cache.get_compute_pipeline(ids.solve_blue)?,
            extrapolate: cache.get_compute_pipeline(ids.extrapolate)?,
            advect_vel: cache.get_compute_pipeline(ids.advect_vel)?,
            advect_temp: cache.get_compute_pipeline(ids.advect_temp)?,
            age_swirls: cache.get_compute_pipeline(ids.age_swirls)?,
            splat_swirls: cache.get_compute_pipeline(ids.splat_swirls)?,
            ignite: cache.get_compute_pipeline(ids.ignite)?,
            lift_draft: cache.get_compute_pipeline(ids.lift_draft)?,
            smooth: cache.get_compute_pipeline(ids.smooth)?,
            ramp: cache.get_compute_pipeline(ids.ramp)?,
        })
    }
}

fn run_fire_gpu(
    mut render_context: RenderContext,
    pipelines: Option<Res<FireGpuPipelines>>,
    buffers: Option<Res<FireGpuBuffers>>,
    mut state: ResMut<FireGpuRenderState>,
    frame: Res<FireGpuFrame>,
    pipeline_cache: Res<PipelineCache>,
) {
    let (Some(pipelines), Some(_buffers)) = (pipelines, buffers) else {
        return;
    };
    let Some(resolved) = ResolvedPipelines::resolve(&pipeline_cache, &pipelines) else {
        return;
    };
    let pending = frame.tick.saturating_sub(state.last_tick);
    if pending == 0 {
        return;
    }
    let Some(groups) = state.bind_groups.as_ref() else {
        return;
    };
    let steps = pending.min(MAX_STEPS_PER_FRAME) as u32;
    let parity = encode_fire_gpu(
        &mut render_context,
        &resolved,
        &groups.parity,
        steps,
        state.parity,
    );
    state.parity = parity;
    state.last_tick += steps as u64;
}

fn encode_fire_gpu(
    render_context: &mut RenderContext<'_, '_>,
    p: &ResolvedPipelines,
    groups: &[BindGroup; 2],
    steps: u32,
    mut parity: u32,
) -> u32 {
    let cell_groups = CELLS.div_ceil(WORKGROUP_SIZE);
    let swirl_groups = (MAX_SWIRLS as u32).div_ceil(WORKGROUP_SIZE);
    let pixel_groups = (TEXTURE_WIDTH * TEXTURE_HEIGHT).div_ceil(WORKGROUP_SIZE);

    let encoder = render_context.command_encoder();
    let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
        label: Some("fire_gpu"),
        ..default()
    });

    macro_rules! run {
        ($pipeline:expr, $groups:expr) => {{
            pass.set_pipeline($pipeline);
            pass.dispatch_workgroups($groups, 1, 1);
        }};
    }
    macro_rules! bind {
        () => {
            pass.set_bind_group(0, &groups[parity as usize], &[]);
        };
    }

    for _ in 0..steps {
        bind!();
        run!(p.inc_tick, 1);
        run!(p.integrate, cell_groups);
        for _ in 0..NUM_SOLVE_ITERATIONS {
            run!(p.solve_red, cell_groups);
            run!(p.solve_blue, cell_groups);
        }
        run!(p.extrapolate, cell_groups);

        // advect_vel writes `nxt`, then the roles swap.
        run!(p.advect_vel, cell_groups);
        parity ^= 1;
        bind!();
        // advect_temp writes `nxt`, then the roles swap.
        run!(p.advect_temp, cell_groups);
        parity ^= 1;
        bind!();

        // In-place fire update passes on the new current state.
        run!(p.age_swirls, swirl_groups);
        run!(p.splat_swirls, cell_groups);
        run!(p.ignite, cell_groups);
        run!(p.lift_draft, cell_groups);
        // smooth copies `cur` into `nxt` with the flame-front blend, then swaps.
        run!(p.smooth, cell_groups);
        parity ^= 1;
        bind!();
    }

    run!(p.ramp, pixel_groups);
    drop(pass);
    parity
}

// --- Capture readback ---------------------------------------------------------

/// Convert a readback of the `Rgba16Float` fire texture into the sRGB-encoded
/// RGBA image that capture mode writes to disk.
#[cfg(debug_assertions)]
pub(crate) fn decode_readback(data: &[u8]) -> Option<image::RgbaImage> {
    let pixels = (TEXTURE_WIDTH * TEXTURE_HEIGHT) as usize;
    if data.len() < pixels * 8 {
        return None;
    }
    let mut bytes = Vec::with_capacity(pixels * 4);
    for pixel in data[..pixels * 8].chunks_exact(8) {
        for channel in 0..4 {
            let lo = pixel[channel * 2] as u16;
            let hi = pixel[channel * 2 + 1] as u16;
            let value = f16_to_f32(lo | (hi << 8));
            let encoded = if channel < 3 {
                linear_to_srgb(value)
            } else {
                value
            };
            bytes.push((encoded.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
        }
    }
    image::RgbaImage::from_raw(TEXTURE_WIDTH, TEXTURE_HEIGHT, bytes)
}

#[cfg(debug_assertions)]
fn f16_to_f32(bits: u16) -> f32 {
    let sign = if bits & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exponent = (bits >> 10) & 0x1f;
    let fraction = bits & 0x3ff;
    let magnitude = if exponent == 0 {
        if fraction == 0 {
            0.0
        } else {
            fraction as f32 * 2.0_f32.powi(-24)
        }
    } else if exponent == 31 {
        if fraction == 0 {
            f32::INFINITY
        } else {
            f32::NAN
        }
    } else {
        (1.0 + fraction as f32 / 1024.0) * 2.0_f32.powi(exponent as i32 - 15)
    };
    sign * magnitude
}

#[cfg(debug_assertions)]
fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

// Ensure the shader source matched the last edit.
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::render_resource::encase;
    use bevy::tasks::block_on;
    use std::time::Instant;

    const TEST_DT: f32 = 1.0 / 60.0;

    #[test]
    fn shader_constants_match_rust_grid() {
        let shader = include_str!("../assets/fire_gpu.wgsl");
        for expected in [
            format!("const NUM_X: u32 = {NUM_X}u;"),
            format!("const NUM_Y: u32 = {NUM_Y}u;"),
            format!("const CELLS: u32 = {CELLS}u;"),
            format!("const COLS: u32 = {COLS}u;"),
            format!("const ROWS: u32 = {ROWS}u;"),
            format!("const MAX_SWIRLS: u32 = {MAX_SWIRLS}u;"),
            format!("const TEXTURE_WIDTH: u32 = {TEXTURE_WIDTH}u;"),
            format!("const TEXTURE_HEIGHT: u32 = {TEXTURE_HEIGHT}u;"),
        ] {
            assert!(shader.contains(&expected), "shader missing `{expected}`");
        }
    }

    #[cfg(debug_assertions)]
    #[test]
    fn half_float_decoding_round_trips_known_values() {
        assert_eq!(f16_to_f32(0x0000), 0.0);
        assert_eq!(f16_to_f32(0x3c00), 1.0);
        assert_eq!(f16_to_f32(0xbc00), -1.0);
        assert!((f16_to_f32(0x3800) - 0.5).abs() < 1e-6);
        assert!((linear_to_srgb(f16_to_f32(0x3c00)) - 1.0).abs() < 1e-5);
    }

    // --- Headless raw-wgpu harness (ignored: needs a GPU adapter) -----------

    struct Pipelines {
        inc_tick: wgpu::ComputePipeline,
        integrate: wgpu::ComputePipeline,
        solve_red: wgpu::ComputePipeline,
        solve_blue: wgpu::ComputePipeline,
        extrapolate: wgpu::ComputePipeline,
        advect_vel: wgpu::ComputePipeline,
        advect_temp: wgpu::ComputePipeline,
        age_swirls: wgpu::ComputePipeline,
        splat_swirls: wgpu::ComputePipeline,
        ignite: wgpu::ComputePipeline,
        lift_draft: wgpu::ComputePipeline,
        smooth: wgpu::ComputePipeline,
        ramp: wgpu::ComputePipeline,
    }

    struct GpuHarness {
        device: wgpu::Device,
        queue: wgpu::Queue,
        state_a: wgpu::Buffer,
        state_b: wgpu::Buffer,
        #[allow(dead_code)]
        control: wgpu::Buffer,
        params: wgpu::Buffer,
        bind_groups: [wgpu::BindGroup; 2],
        pipelines: Pipelines,
        parity: u32,
    }

    impl GpuHarness {
        fn new() -> Self {
            let instance =
                wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
            let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                ..Default::default()
            }))
            .expect("no GPU adapter available for fire_gpu tests");
            let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                label: Some("fire_gpu_test"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                experimental_features: Default::default(),
                memory_hints: Default::default(),
                trace: Default::default(),
            }))
            .expect("could not create fire_gpu test device");

            let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("fire_gpu"),
                source: wgpu::ShaderSource::Wgsl(include_str!("../assets/fire_gpu.wgsl").into()),
            });
            let storage_entry = |binding| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            };
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("fire_gpu_layout"),
                entries: &[
                    storage_entry(0),
                    storage_entry(1),
                    storage_entry(2),
                    wgpu::BindGroupLayoutEntry {
                        binding: 3,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 4,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::StorageTexture {
                            access: wgpu::StorageTextureAccess::WriteOnly,
                            format: wgpu::TextureFormat::Rgba16Float,
                            view_dimension: wgpu::TextureViewDimension::D2,
                        },
                        count: None,
                    },
                ],
            });
            let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("fire_gpu"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
            let make_pipeline = |entry: &'static str| {
                device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: Some(entry),
                    layout: Some(&pipeline_layout),
                    module: &shader,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    cache: None,
                })
            };
            let pipelines = Pipelines {
                inc_tick: make_pipeline("inc_tick"),
                integrate: make_pipeline("integrate"),
                solve_red: make_pipeline("solve_red"),
                solve_blue: make_pipeline("solve_blue"),
                extrapolate: make_pipeline("extrapolate"),
                advect_vel: make_pipeline("advect_vel"),
                advect_temp: make_pipeline("advect_temp"),
                age_swirls: make_pipeline("age_swirls"),
                splat_swirls: make_pipeline("splat_swirls"),
                ignite: make_pipeline("cool_ignite_spawn"),
                lift_draft: make_pipeline("lift_draft"),
                smooth: make_pipeline("smooth_front"),
                ramp: make_pipeline("ramp"),
            };

            let make_buffer = |label: &'static str, size: u64| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some(label),
                    size,
                    usage: wgpu::BufferUsages::STORAGE
                        | wgpu::BufferUsages::COPY_DST
                        | wgpu::BufferUsages::COPY_SRC,
                    mapped_at_creation: false,
                })
            };
            let state_a = make_buffer("state_a", STATE_BYTES);
            let state_b = make_buffer("state_b", STATE_BYTES);
            let control = make_buffer("control", CONTROL_BYTES);
            let params = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("params"),
                size: 128,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let output = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("fire_gpu_out"),
                size: wgpu::Extent3d {
                    width: TEXTURE_WIDTH,
                    height: TEXTURE_HEIGHT,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba16Float,
                usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let output_view = output.create_view(&wgpu::TextureViewDescriptor::default());
            let make_bind_group = |cur: &wgpu::Buffer, nxt: &wgpu::Buffer| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("fire_gpu"),
                    layout: &layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: cur.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: nxt.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: control.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: params.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 4,
                            resource: wgpu::BindingResource::TextureView(&output_view),
                        },
                    ],
                })
            };
            let bind_groups = [
                make_bind_group(&state_a, &state_b),
                make_bind_group(&state_b, &state_a),
            ];
            Self {
                device,
                queue,
                state_a,
                state_b,
                control,
                params,
                bind_groups,
                pipelines,
                parity: 0,
            }
        }

        fn set_params(&self, input: FireInput, tuning: FireTuning, dt: f32) {
            let params = FireGpuParams::new(input, tuning, dt);
            let mut buffer = encase::UniformBuffer::new(Vec::new());
            buffer.write(&params).expect("encode params");
            self.queue.write_buffer(&self.params, 0, buffer.as_ref());
        }

        /// Encode `steps` full simulation steps (optionally with a colour ramp
        /// pass after each step) and update the ping-pong parity.
        fn encode(&mut self, steps: u32, ramp_each_step: bool) -> wgpu::CommandBuffer {
            let cell_groups = CELLS.div_ceil(WORKGROUP_SIZE);
            let swirl_groups = (MAX_SWIRLS as u32).div_ceil(WORKGROUP_SIZE);
            let pixel_groups = (TEXTURE_WIDTH * TEXTURE_HEIGHT).div_ceil(WORKGROUP_SIZE);
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("fire_gpu_encode"),
                });
            {
                let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
                let mut parity = self.parity;
                macro_rules! run {
                    ($pipeline:expr, $groups:expr) => {{
                        pass.set_pipeline($pipeline);
                        pass.dispatch_workgroups($groups, 1, 1);
                    }};
                }
                macro_rules! bind {
                    () => {
                        pass.set_bind_group(0, &self.bind_groups[parity as usize], &[]);
                    };
                }
                for _ in 0..steps {
                    bind!();
                    run!(&self.pipelines.inc_tick, 1);
                    run!(&self.pipelines.integrate, cell_groups);
                    for _ in 0..NUM_SOLVE_ITERATIONS {
                        run!(&self.pipelines.solve_red, cell_groups);
                        run!(&self.pipelines.solve_blue, cell_groups);
                    }
                    run!(&self.pipelines.extrapolate, cell_groups);
                    run!(&self.pipelines.advect_vel, cell_groups);
                    parity ^= 1;
                    bind!();
                    run!(&self.pipelines.advect_temp, cell_groups);
                    parity ^= 1;
                    bind!();
                    run!(&self.pipelines.age_swirls, swirl_groups);
                    run!(&self.pipelines.splat_swirls, cell_groups);
                    run!(&self.pipelines.ignite, cell_groups);
                    run!(&self.pipelines.lift_draft, cell_groups);
                    run!(&self.pipelines.smooth, cell_groups);
                    parity ^= 1;
                    bind!();
                    if ramp_each_step {
                        run!(&self.pipelines.ramp, pixel_groups);
                    }
                }
                self.parity = parity;
            }
            encoder.finish()
        }

        fn submit_and_wait(&self, buffer: wgpu::CommandBuffer) {
            self.queue.submit([buffer]);
            self.device
                .poll(wgpu::PollType::wait_indefinitely())
                .expect("poll device");
        }

        fn read_buffer(&self, buffer: &wgpu::Buffer, size: u64) -> Vec<u8> {
            let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("readback"),
                size,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("readback"),
                });
            encoder.copy_buffer_to_buffer(buffer, 0, &readback, 0, size);
            self.queue.submit([encoder.finish()]);
            readback
                .slice(..)
                .map_async(wgpu::MapMode::Read, |result| result.expect("map readback"));
            self.device
                .poll(wgpu::PollType::wait_indefinitely())
                .expect("poll device");
            readback
                .slice(..)
                .get_mapped_range()
                .expect("mapped readback")
                .to_vec()
        }

        fn current_state(&self) -> &wgpu::Buffer {
            if self.parity == 0 {
                &self.state_a
            } else {
                &self.state_b
            }
        }
    }

    fn decode_floats(bytes: &[u8]) -> Vec<f32> {
        bytes
            .chunks_exact(4)
            .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
            .collect()
    }

    fn max_divergence(state: &[f32]) -> f32 {
        let (u, rest) = state.split_at(CELLS as usize);
        let (v, _) = rest.split_at(CELLS as usize);
        let n = NUM_Y as usize;
        let mut max = 0.0_f32;
        for i in 1..(NUM_X as usize - 1) {
            for j in 1..(NUM_Y as usize - 1) {
                let idx = i * n + j;
                let div = u[(i + 1) * n + j] - u[idx] + v[idx + 1] - v[idx];
                max = max.max(div.abs());
            }
        }
        max
    }

    #[test]
    #[ignore = "requires a GPU adapter; run with `cargo test -- --ignored`"]
    fn gpu_projection_reduces_divergence() {
        let h = GpuHarness::new();
        h.set_params(FireInput::default(), FireTuning::default(), TEST_DT);

        let n = NUM_Y as usize;
        let cells = CELLS as usize;
        let mut u = vec![0.0_f32; cells];
        let mut v = vec![0.0_f32; cells];
        for i in 2..NUM_X as usize - 2 {
            for j in 2..NUM_Y as usize - 2 {
                let idx = i * n + j;
                u[idx] = if i % 2 == 0 { 1.5 } else { -0.5 };
                v[idx] = if j % 2 == 0 { -0.8 } else { 0.4 };
            }
        }
        let mut bytes = Vec::with_capacity(STATE_BYTES as usize);
        for value in u
            .iter()
            .chain(v.iter())
            .chain(std::iter::repeat_n(&0.0_f32, cells))
        {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        h.queue.write_buffer(&h.state_a, 0, &bytes);
        let before = decode_floats(&h.read_buffer(&h.state_a, STATE_BYTES));
        let before = max_divergence(&before);

        let mut encoder = h
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
            pass.set_bind_group(0, &h.bind_groups[0], &[]);
            let cell_groups = CELLS.div_ceil(WORKGROUP_SIZE);
            for _ in 0..40 {
                pass.set_pipeline(&h.pipelines.solve_red);
                pass.dispatch_workgroups(cell_groups, 1, 1);
                pass.set_pipeline(&h.pipelines.solve_blue);
                pass.dispatch_workgroups(cell_groups, 1, 1);
            }
        }
        h.submit_and_wait(encoder.finish());
        let after = decode_floats(&h.read_buffer(&h.state_a, STATE_BYTES));
        let after = max_divergence(&after);
        assert!(before > 0.5, "expected initial divergence, got {before}");
        assert!(
            after < before * 0.5,
            "projection should reduce divergence ({after} vs {before})"
        );
    }

    #[test]
    #[ignore = "requires a GPU adapter; run with `cargo test -- --ignored`"]
    fn gpu_fire_steps_and_benchmark() {
        let mut h = GpuHarness::new();
        let input = FireInput {
            burning: true,
            heat: 0.98,
            choke: 0.0,
        };
        h.set_params(input, FireTuning::default(), TEST_DT);

        let warmup = h.encode(60, true);
        h.submit_and_wait(warmup);
        let state = decode_floats(&h.read_buffer(h.current_state(), STATE_BYTES));
        let cells = CELLS as usize;
        let t = &state[2 * cells..];
        assert!(t.iter().all(|value| value.is_finite()));
        assert!(t.iter().all(|value| (0.0..=1.0).contains(value)));
        let n = NUM_Y as usize;
        let center = (NUM_X as usize / 2) * n;
        assert!(t[center + 1] > 0.99, "coal bed should be burning");
        let mid_row = NUM_Y as usize / 2;
        let upper_heat = (0..COLS as usize)
            .map(|col| t[(col + 1) * n + mid_row])
            .fold(0.0_f32, f32::max);
        assert!(
            upper_heat > 0.05,
            "heat should advect up into the firebox, got {upper_heat}"
        );

        // Warm the GPU clocks and caches before timing.
        let warm = h.encode(300, true);
        h.submit_and_wait(warm);

        // Steady-state pattern: one tick plus one colour ramp per frame.
        const STEPS: u32 = 600;
        for trial in 0..2 {
            let encode_start = Instant::now();
            let buffer = h.encode(STEPS, true);
            let encode = encode_start.elapsed();
            let submit_start = Instant::now();
            h.queue.submit([buffer]);
            h.device
                .poll(wgpu::PollType::wait_indefinitely())
                .expect("poll device");
            let execute = submit_start.elapsed();
            println!(
                "fire_gpu trial {trial}: encode {:.1} us/step, execute {:.1} us/step, total {:.1} us/step ({} steps)",
                encode.as_secs_f64() * 1e6 / STEPS as f64,
                execute.as_secs_f64() * 1e6 / STEPS as f64,
                (encode + execute).as_secs_f64() * 1e6 / STEPS as f64,
                STEPS
            );
        }

        // Simulation passes only, without the per-frame colour ramp.
        let encode_start = Instant::now();
        let buffer = h.encode(STEPS, false);
        let encode = encode_start.elapsed();
        let submit_start = Instant::now();
        h.queue.submit([buffer]);
        h.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll device");
        let execute = submit_start.elapsed();
        println!(
            "fire_gpu sim-only: encode {:.1} us/step, execute {:.1} us/step, total {:.1} us/step",
            encode.as_secs_f64() * 1e6 / STEPS as f64,
            execute.as_secs_f64() * 1e6 / STEPS as f64,
            (encode + execute).as_secs_f64() * 1e6 / STEPS as f64,
        );

        // Per-frame round trip (encode + submit + wait) for comparison.
        const FRAMES: u32 = 200;
        let start = Instant::now();
        for _ in 0..FRAMES {
            let buffer = h.encode(1, true);
            h.submit_and_wait(buffer);
        }
        let per_frame = start.elapsed();
        println!(
            "fire_gpu: synchronized 1-step frame {:.1} us/frame ({} frames)",
            per_frame.as_secs_f64() * 1e6 / FRAMES as f64,
            FRAMES
        );
    }
}
