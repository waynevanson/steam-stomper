//! Offscreen supersampling for the UI.
//!
//! Bevy UI draws in an unsampled pass, and its built-in SDF antialiasing only
//! covers about one pixel, so curves, gauge rims, and rotated rods still show
//! stair-steps at 1x. Instead of drawing straight to the window, the UI camera
//! renders into an image at [`SCALE`] times the window resolution with a
//! matching logical size. A second camera displays that image fullscreen; the
//! linear 2:1 downscale averages each 2x2 block into one smooth pixel.

mod cameras;
mod picking;
mod resize;

use bevy::picking::pointer::PointerInput;
use bevy::picking::PickingSystems;
use bevy::prelude::*;

pub(crate) use cameras::spawn_cameras;

/// Supersampling factor relative to the window's physical pixels.
pub(super) const SCALE: u32 = 2;

/// Supersampling factor as a float for the UI camera's logical scale.
pub(super) const SCALE_F32: f32 = SCALE as f32;

/// Marker for the camera that renders the UI into the supersampled image.
#[derive(Component)]
pub(super) struct UiSupersampleCamera;

/// Marker for the fullscreen sprite that displays the supersampled image.
#[derive(Component)]
pub(super) struct UiDisplaySprite;

/// The offscreen target backing the supersampled UI.
#[derive(Resource)]
pub(super) struct UiSupersampleTarget {
    pub(super) image: Handle<Image>,
    pub(super) physical_size: UVec2,
    pub(super) logical_size: Vec2,
    pub(super) scale_factor: f32,
}

/// Register the resize and pointer-routing systems.
pub(super) fn install(app: &mut App) {
    app.add_systems(Update, resize::resize_target).add_systems(
        PreUpdate,
        picking::retarget_pointers
            .after(PointerInput::receive)
            .before(PickingSystems::Backend),
    );
}
