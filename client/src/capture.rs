//! Deterministic visual capture for inspecting the game's images and animation.
//!
//! Setting `CLEVELAND_STEAMER_CAPTURE` to an output directory runs the client
//! offline in a scripted [`CaptureScenario`], exports the procedural flame
//! textures, screenshots a sequence of frames, and writes animated GIFs plus
//! contact sheets. Everything lands under the chosen directory so an agent or
//! developer can inspect the result with an image viewer or `read_file`.

use std::fs;
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, Frame, Rgba, RgbaImage};

use crate::game::GameState;
use crate::ui::{FlameTextures, FurnaceButton, ShovelFx};

const DEFAULT_FRAMES: usize = 24;
const DEFAULT_FPS: u32 = 12;
const DEFAULT_SETTLE_SECONDS: f32 = 0.8;
const GIF_WIDTH: u32 = 640;
const CONTACT_TILE_WIDTH: u32 = 320;
const CONTACT_COLUMNS: usize = 4;
const CONTACT_GAP: u32 = 4;
const CONTACT_MAX_TILES: usize = 12;
const FURNACE_PADDING: f32 = 24.0;
const FLAME_SCALE: u32 = 2;
const FLAME_GAP: u32 = 8;
const SHEET_BG: Rgba<u8> = Rgba([12, 18, 15, 255]);
const FIREBOX_BG: Rgba<u8> = Rgba([16, 11, 9, 255]);

/// A scripted starting state used to make different firebox looks reproducible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureScenario {
    Cold,
    Kindling,
    Building,
    Even,
    Choked,
}

impl CaptureScenario {
    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "cold" => Some(Self::Cold),
            "kindling" => Some(Self::Kindling),
            "building" => Some(Self::Building),
            "even" => Some(Self::Even),
            "choked" => Some(Self::Choked),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Cold => "cold",
            Self::Kindling => "kindling",
            Self::Building => "building",
            Self::Even => "even",
            Self::Choked => "choked",
        }
    }

    pub fn state(self) -> GameState {
        match self {
            Self::Cold => GameState::default(),
            Self::Kindling => GameState {
                coal: 1.6,
                boiler_water: 14.0,
                tender_water: 106.0,
                fire_heat: 0.3,
                distance: 420.0,
                fare: 64.0,
                shovels: 12,
                ..default()
            },
            Self::Building => GameState {
                coal: 3.4,
                boiler_water: 16.0,
                tender_water: 104.0,
                fire_heat: 0.72,
                distance: 860.0,
                fare: 130.0,
                shovels: 26,
                ..default()
            },
            Self::Even => GameState {
                coal: 4.4,
                boiler_water: 18.0,
                tender_water: 110.0,
                fire_heat: 0.98,
                distance: 1234.0,
                fare: 90.0,
                shovels: 48,
                wheel_level: 1,
                ..default()
            },
            Self::Choked => GameState {
                coal: 8.5,
                boiler_water: 17.0,
                tender_water: 108.0,
                fire_heat: 0.8,
                air: 75.0,
                distance: 2140.0,
                fare: 320.0,
                shovels: 71,
                shovel_level: 1,
                fire_level: 1,
                wheel_level: 1,
                ..default()
            },
        }
    }
}

/// Settings for an automated capture run, read from `CLEVELAND_STEAMER_CAPTURE*`.
#[derive(Resource, Clone, Debug)]
pub struct CaptureConfig {
    pub dir: PathBuf,
    pub scenario: CaptureScenario,
    pub frames: usize,
    pub fps: u32,
    pub settle_seconds: f32,
    pub shovel: bool,
}

impl CaptureConfig {
    pub fn from_env() -> Option<Self> {
        let dir = std::env::var("CLEVELAND_STEAMER_CAPTURE").ok()?;
        let dir = dir.trim();
        if dir.is_empty() {
            return None;
        }

        let scenario = match std::env::var("CLEVELAND_STEAMER_CAPTURE_SCENARIO") {
            Ok(value) => CaptureScenario::parse(&value).unwrap_or_else(|| {
                warn!("unknown CLEVELAND_STEAMER_CAPTURE_SCENARIO '{value}', using 'even'");
                CaptureScenario::Even
            }),
            Err(_) => CaptureScenario::Even,
        };
        let frames = env_parse::<usize>("CLEVELAND_STEAMER_CAPTURE_FRAMES")
            .unwrap_or(DEFAULT_FRAMES)
            .clamp(1, 240);
        let fps = env_parse::<u32>("CLEVELAND_STEAMER_CAPTURE_FPS")
            .unwrap_or(DEFAULT_FPS)
            .clamp(1, 60);
        let settle_seconds = env_parse::<f32>("CLEVELAND_STEAMER_CAPTURE_SETTLE")
            .unwrap_or(DEFAULT_SETTLE_SECONDS)
            .clamp(0.0, 10.0);
        let shovel = std::env::var("CLEVELAND_STEAMER_CAPTURE_SHOVEL")
            .map(|value| !matches!(value.trim(), "0" | "false" | "off"))
            .unwrap_or(true);

        Some(Self {
            dir: PathBuf::from(dir),
            scenario,
            frames,
            fps,
            settle_seconds,
            shovel,
        })
    }

    pub fn scenario_state(&self) -> GameState {
        self.scenario.state()
    }

    fn interval(&self) -> f32 {
        1.0 / self.fps.max(1) as f32
    }
}

fn env_parse<T: std::str::FromStr>(key: &str) -> Option<T> {
    std::env::var(key).ok()?.trim().parse().ok()
}

struct FrameRecord {
    small: RgbaImage,
    furnace: Option<RgbaImage>,
}

#[derive(Resource)]
struct CaptureState {
    config: CaptureConfig,
    started: bool,
    shovelled: bool,
    next_frame: usize,
    next_capture_time: f32,
    pending: usize,
    frames: Vec<Option<FrameRecord>>,
    timeout_at: f32,
    done: bool,
}

impl CaptureState {
    fn new(config: CaptureConfig) -> Self {
        let timeout_at = config.settle_seconds + config.frames as f32 * config.interval() + 20.0;
        Self {
            frames: (0..config.frames).map(|_| None).collect(),
            config,
            started: false,
            shovelled: false,
            next_frame: 0,
            next_capture_time: 0.0,
            pending: 0,
            timeout_at,
            done: false,
        }
    }

    fn receive_frame(&mut self, index: usize, image: &Image, furnace_rect: Option<Rect>) {
        self.pending = self.pending.saturating_sub(1);
        let rgba = match image.clone().try_into_dynamic() {
            Ok(dynamic) => dynamic.to_rgba8(),
            Err(err) => {
                error!("capture frame {index} could not be converted: {err}");
                return;
            }
        };

        let frame_path = self
            .config
            .dir
            .join("frames")
            .join(format!("frame-{index:03}.png"));
        if let Err(err) = save_rgba(&frame_path, &rgba) {
            error!("could not write {}: {err}", frame_path.display());
        }

        let small = if rgba.width() > GIF_WIDTH {
            let height = ((rgba.height() as f32) * (GIF_WIDTH as f32 / rgba.width() as f32))
                .round()
                .max(1.0) as u32;
            image::imageops::resize(
                &rgba,
                GIF_WIDTH,
                height,
                image::imageops::FilterType::Triangle,
            )
        } else {
            rgba.clone()
        };

        let furnace = furnace_rect.and_then(|rect| crop_rect(&rgba, rect));
        if let Some(crop) = &furnace {
            let crop_path = self
                .config
                .dir
                .join("furnace")
                .join(format!("frame-{index:03}.png"));
            if let Err(err) = save_rgba(&crop_path, crop) {
                error!("could not write {}: {err}", crop_path.display());
            }
        }

        if let Some(slot) = self.frames.get_mut(index) {
            *slot = Some(FrameRecord { small, furnace });
        }
    }

    fn finish(&self) -> std::io::Result<()> {
        let records: Vec<&FrameRecord> = self.frames.iter().flatten().collect();
        if records.is_empty() {
            return Err(std::io::Error::other("no frames were captured"));
        }

        let small: Vec<&RgbaImage> = records.iter().map(|record| &record.small).collect();
        write_gif(
            &self.config.dir.join("animation.gif"),
            &small,
            self.config.fps,
        )?;

        let crops: Vec<&RgbaImage> = records
            .iter()
            .filter_map(|record| record.furnace.as_ref())
            .collect();
        if !crops.is_empty() {
            write_gif(
                &self.config.dir.join("firebox.gif"),
                &crops,
                self.config.fps,
            )?;
        }

        let sheet_tiles: Vec<&RgbaImage> = sample_indices(records.len(), CONTACT_MAX_TILES)
            .into_iter()
            .map(|index| &records[index].small)
            .collect();
        write_full_contact_sheet(&self.config.dir.join("contact-sheet.png"), &sheet_tiles)?;

        if !crops.is_empty() {
            let crop_tiles: Vec<&RgbaImage> = sample_indices(crops.len(), CONTACT_MAX_TILES)
                .into_iter()
                .map(|index| crops[index])
                .collect();
            write_crop_contact_sheet(
                &self.config.dir.join("firebox-contact-sheet.png"),
                &crop_tiles,
            )?;
        }

        Ok(())
    }
}

/// Register the capture resources and systems. The app should already be
/// configured to run offline with the scenario's initial [`GameState`].
pub fn add_capture(app: &mut App, config: CaptureConfig) {
    if let Err(err) = prepare_output_dir(&config.dir) {
        error!(
            "could not prepare capture directory {}: {err}",
            config.dir.display()
        );
    }
    let state = CaptureState::new(config.clone());
    app.insert_resource(config)
        .insert_resource(state)
        .add_systems(PostStartup, export_textures)
        .add_systems(Last, drive_capture);
}

fn prepare_output_dir(dir: &Path) -> std::io::Result<()> {
    for sub in ["frames", "furnace", "textures"] {
        let path = dir.join(sub);
        fs::create_dir_all(&path)?;
        for entry in fs::read_dir(&path)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let stale = name.ends_with(".png")
                && (if sub == "textures" {
                    name.starts_with("flame-")
                } else {
                    name.starts_with("frame-")
                });
            if stale {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
    for name in [
        "animation.gif",
        "firebox.gif",
        "contact-sheet.png",
        "firebox-contact-sheet.png",
    ] {
        let path = dir.join(name);
        if path.is_file() {
            let _ = fs::remove_file(path);
        }
    }
    Ok(())
}

fn export_textures(
    config: Res<CaptureConfig>,
    textures: Res<FlameTextures>,
    images: Res<Assets<Image>>,
) {
    let textures_dir = config.dir.join("textures");
    let mut exported = Vec::new();
    for (index, handle) in textures.0.iter().enumerate() {
        let Some(image) = images.get(handle) else {
            warn!("flame texture {index} is not available yet");
            continue;
        };
        let Some(data) = image.data.as_deref() else {
            continue;
        };
        let path = textures_dir.join(format!("flame-{index}.png"));
        match image::save_buffer_with_format(
            &path,
            data,
            image.width(),
            image.height(),
            image::ColorType::Rgba8,
            image::ImageFormat::Png,
        ) {
            Ok(()) => exported.push(path),
            Err(err) => error!("could not write {}: {err}", path.display()),
        }
    }

    if !exported.is_empty() {
        if let Err(err) = write_flame_contact_sheet(&textures_dir, &exported) {
            error!("could not write flame contact sheet: {err}");
        }
    }
    info!(
        "captured {} procedural flame textures to {}",
        exported.len(),
        textures_dir.display()
    );
}

type FurnaceLayoutQuery<'w, 's> =
    Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform), With<FurnaceButton>>;

#[allow(clippy::too_many_arguments)]
fn drive_capture(
    time: Res<Time>,
    mut state: ResMut<CaptureState>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
    mut game: ResMut<GameState>,
    mut fx: ResMut<ShovelFx>,
    furnace: FurnaceLayoutQuery,
) {
    if state.done {
        return;
    }
    let elapsed = time.elapsed_secs();

    if elapsed > state.timeout_at {
        error!(
            "capture timed out after {elapsed:.1}s with {} of {} frames",
            state.frames.iter().flatten().count(),
            state.config.frames
        );
        state.done = true;
        exit.write(AppExit::error());
        return;
    }

    if !state.started {
        if elapsed < state.config.settle_seconds || furnace.is_empty() {
            return;
        }
        state.started = true;
        state.next_capture_time = elapsed;
        if state.config.shovel && !state.shovelled {
            state.shovelled = true;
            if let Ok(amount) = game.shovel() {
                fx.trigger(amount);
            }
        }
    }

    if state.next_frame < state.config.frames
        && state.pending == 0
        && elapsed >= state.next_capture_time
    {
        let index = state.next_frame;
        state.next_frame += 1;
        state.pending += 1;
        state.next_capture_time += state.config.interval();

        let furnace_rect = furnace.iter().next().map(|(node, transform)| {
            let center = transform.affine().translation;
            let size = node.size() + Vec2::splat(FURNACE_PADDING * 2.0);
            Rect::from_center_size(center, size)
        });

        commands.spawn(Screenshot::primary_window()).observe(
            move |trigger: On<ScreenshotCaptured>, mut state: ResMut<CaptureState>| {
                state.receive_frame(index, &trigger.image, furnace_rect);
            },
        );
    }

    if state.next_frame >= state.config.frames && state.pending == 0 {
        state.done = true;
        if let Err(err) = state.finish() {
            error!("capture failed while writing outputs: {err}");
            exit.write(AppExit::error());
        } else {
            info!(
                "capture complete: {} frames in {} -> {}",
                state.frames.iter().flatten().count(),
                state.config.scenario.name(),
                state.config.dir.display()
            );
            exit.write(AppExit::Success);
        }
    }
}

fn save_rgba(path: &Path, image: &RgbaImage) -> std::io::Result<()> {
    image::save_buffer_with_format(
        path,
        image.as_raw(),
        image.width(),
        image.height(),
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    )
    .map_err(std::io::Error::other)
}

fn crop_rect(image: &RgbaImage, rect: Rect) -> Option<RgbaImage> {
    let max_x = image.width() as f32;
    let max_y = image.height() as f32;
    let x0 = rect.min.x.clamp(0.0, max_x).floor() as u32;
    let y0 = rect.min.y.clamp(0.0, max_y).floor() as u32;
    let x1 = rect.max.x.clamp(0.0, max_x).ceil() as u32;
    let y1 = rect.max.y.clamp(0.0, max_y).ceil() as u32;
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some(image::imageops::crop_imm(image, x0, y0, x1 - x0, y1 - y0).to_image())
}

fn sample_indices(total: usize, max: usize) -> Vec<usize> {
    if total <= max {
        return (0..total).collect();
    }
    let mut out = Vec::with_capacity(max);
    for i in 0..max {
        let index = i * (total - 1) / (max - 1);
        if out.last() != Some(&index) {
            out.push(index);
        }
    }
    out
}

fn write_gif(path: &Path, frames: &[&RgbaImage], fps: u32) -> std::io::Result<()> {
    let file = fs::File::create(path)?;
    let mut encoder = GifEncoder::new_with_speed(std::io::BufWriter::new(file), 10);
    encoder
        .set_repeat(Repeat::Infinite)
        .map_err(std::io::Error::other)?;
    let delay = Delay::from_numer_denom_ms(1000, fps.max(1));
    for frame in frames {
        encoder
            .encode_frame(Frame::from_parts((*frame).clone(), 0, 0, delay))
            .map_err(std::io::Error::other)?;
    }
    Ok(())
}

fn write_full_contact_sheet(path: &Path, tiles: &[&RgbaImage]) -> std::io::Result<()> {
    if tiles.is_empty() {
        return Ok(());
    }
    let cols = CONTACT_COLUMNS.min(tiles.len());
    let rows = tiles.len().div_ceil(cols);
    let tile_w = CONTACT_TILE_WIDTH;
    let tile_h = ((tile_w as f32) * tiles[0].height() as f32 / tiles[0].width() as f32)
        .round()
        .max(1.0) as u32;
    let width = cols as u32 * tile_w + (cols as u32 - 1) * CONTACT_GAP;
    let height = rows as u32 * tile_h + (rows as u32 - 1) * CONTACT_GAP;
    let mut canvas = RgbaImage::from_pixel(width, height, SHEET_BG);
    for (index, tile) in tiles.iter().enumerate() {
        let resized =
            image::imageops::resize(*tile, tile_w, tile_h, image::imageops::FilterType::Triangle);
        let x = (index % cols) as u32 * (tile_w + CONTACT_GAP);
        let y = (index / cols) as u32 * (tile_h + CONTACT_GAP);
        image::imageops::replace(&mut canvas, &resized, i64::from(x), i64::from(y));
    }
    save_rgba(path, &canvas)
}

fn write_crop_contact_sheet(path: &Path, tiles: &[&RgbaImage]) -> std::io::Result<()> {
    if tiles.is_empty() {
        return Ok(());
    }
    let cols = CONTACT_COLUMNS.min(tiles.len());
    let rows = tiles.len().div_ceil(cols);
    let (src_w, src_h) = tiles[0].dimensions();
    let scale = (CONTACT_TILE_WIDTH as f32 / src_w as f32).min(1.0);
    let tile_w = (src_w as f32 * scale).round().max(1.0) as u32;
    let tile_h = (src_h as f32 * scale).round().max(1.0) as u32;
    let width = cols as u32 * tile_w + (cols as u32 - 1) * CONTACT_GAP;
    let height = rows as u32 * tile_h + (rows as u32 - 1) * CONTACT_GAP;
    let mut canvas = RgbaImage::from_pixel(width, height, SHEET_BG);
    for (index, tile) in tiles.iter().enumerate() {
        let resized = if (tile.width(), tile.height()) == (tile_w, tile_h) {
            (*tile).clone()
        } else {
            image::imageops::resize(*tile, tile_w, tile_h, image::imageops::FilterType::Triangle)
        };
        let x = (index % cols) as u32 * (tile_w + CONTACT_GAP);
        let y = (index / cols) as u32 * (tile_h + CONTACT_GAP);
        image::imageops::replace(&mut canvas, &resized, i64::from(x), i64::from(y));
    }
    save_rgba(path, &canvas)
}

fn write_flame_contact_sheet(dir: &Path, paths: &[PathBuf]) -> std::io::Result<()> {
    let mut textures = Vec::with_capacity(paths.len());
    for path in paths {
        let texture = image::open(path).map_err(std::io::Error::other)?.to_rgba8();
        textures.push(texture);
    }
    let Some(first) = textures.first() else {
        return Ok(());
    };
    let tile_w = first.width() * FLAME_SCALE;
    let tile_h = first.height() * FLAME_SCALE;
    let width = textures.len() as u32 * tile_w + (textures.len() as u32 - 1) * FLAME_GAP;
    let mut canvas = RgbaImage::from_pixel(width, tile_h, FIREBOX_BG);
    for (index, texture) in textures.iter().enumerate() {
        let resized = image::imageops::resize(
            texture,
            tile_w,
            tile_h,
            image::imageops::FilterType::Nearest,
        );
        let x = index as u32 * (tile_w + FLAME_GAP);
        composite_over(&mut canvas, &resized, x, 0);
    }
    save_rgba(&dir.join("flame-contact-sheet.png"), &canvas)
}

fn composite_over(bottom: &mut RgbaImage, top: &RgbaImage, x: u32, y: u32) {
    for (px, py, pixel) in top.enumerate_pixels() {
        let [r, g, b, a] = pixel.0;
        if a == 0 {
            continue;
        }
        let Some(dst) = bottom.get_pixel_mut_checked(x + px, y + py) else {
            continue;
        };
        let alpha = a as f32 / 255.0;
        dst.0[0] = (r as f32 * alpha + dst.0[0] as f32 * (1.0 - alpha)).round() as u8;
        dst.0[1] = (g as f32 * alpha + dst.0[1] as f32 * (1.0 - alpha)).round() as u8;
        dst.0[2] = (b as f32 * alpha + dst.0[2] as f32 * (1.0 - alpha)).round() as u8;
        dst.0[3] = 255;
    }
}
