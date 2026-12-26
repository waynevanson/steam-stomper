//! Keeps pointer picking working when the UI camera targets an offscreen image.
//!
//! Pointer input is reported in logical window coordinates against the primary
//! window. Bevy's UI picking backend only considers cameras whose render target
//! matches the pointer's target, so retarget window pointers to the UI image.
//! The position stays in logical window coordinates and UI picking multiplies
//! it by the camera's target scale factor, which matches the supersampled UI's
//! physical layout.

use bevy::camera::{NormalizedRenderTarget, RenderTarget};
use bevy::picking::pointer::PointerLocation;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowRef};

use super::UiSupersampleCamera;

pub(super) fn retarget_pointers(
    mut pointers: Query<&mut PointerLocation>,
    ui_cameras: Query<&RenderTarget, With<UiSupersampleCamera>>,
    primary_window: Query<Entity, With<PrimaryWindow>>,
) {
    let Ok(primary) = primary_window.single() else {
        return;
    };
    let Some(window_target) = RenderTarget::Window(WindowRef::Primary).normalize(Some(primary))
    else {
        return;
    };
    let Some(image_target) =
        ui_cameras
            .iter()
            .find_map(|target| match target.normalize(Some(primary)) {
                Some(NormalizedRenderTarget::Image(image)) => Some(image),
                _ => None,
            })
    else {
        return;
    };

    for mut pointer in &mut pointers {
        let Some(location) = pointer.location.as_mut() else {
            continue;
        };
        if location.target == window_target {
            location.target = NormalizedRenderTarget::Image(image_target.clone());
        }
    }
}
