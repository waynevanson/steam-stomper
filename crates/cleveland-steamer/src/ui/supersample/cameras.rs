//! Startup spawning for the supersampled UI render targets and cameras.

use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::ui::IsDefaultUiCamera;
use bevy::window::Window;

use super::{UiDisplaySprite, UiSupersampleCamera, UiSupersampleTarget, SCALE_F32};

/// Render layer reserved for the fullscreen display sprite so the UI camera
/// does not also draw it into its own render target.
const DISPLAY_LAYER: usize = 1;

/// Spawn the offscreen UI camera, the window display camera, and the sprite
/// that shows the supersampled image.
pub(crate) fn spawn_cameras(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    window: Option<&Window>,
) {
    let logical_size = window.map_or(Vec2::new(390.0, 844.0), |w| w.resolution.size());
    let scale_factor = window.map_or(1.0, |w| w.resolution.scale_factor()) * SCALE_F32;
    let physical = physical_size(logical_size, scale_factor);

    let image =
        Image::new_target_texture(physical.x, physical.y, TextureFormat::Rgba8UnormSrgb, None);
    let image = images.add(image);

    commands.spawn((
        Camera {
            order: 0,
            ..default()
        },
        Camera2d,
        RenderTarget::Image(ImageRenderTarget {
            handle: image.clone(),
            scale_factor,
        }),
        IsDefaultUiCamera,
        UiSupersampleCamera,
    ));

    commands.spawn((
        Camera {
            order: 1,
            ..default()
        },
        Camera2d,
        RenderLayers::layer(DISPLAY_LAYER),
    ));

    commands.spawn((
        Sprite {
            image: image.clone(),
            custom_size: Some(logical_size),
            ..default()
        },
        RenderLayers::layer(DISPLAY_LAYER),
        UiDisplaySprite,
    ));

    commands.insert_resource(UiSupersampleTarget {
        image,
        physical_size: physical,
        logical_size,
        scale_factor,
    });
}

pub(super) fn physical_size(logical_size: Vec2, scale_factor: f32) -> UVec2 {
    UVec2::new(
        (logical_size.x * scale_factor).round().max(1.0) as u32,
        (logical_size.y * scale_factor).round().max(1.0) as u32,
    )
}
