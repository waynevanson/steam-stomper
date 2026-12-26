//! Keeps the supersampled UI target matched to the primary window.

use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::Extent3d;
use bevy::window::{PrimaryWindow, Window};

use super::cameras::physical_size;
use super::{UiDisplaySprite, UiSupersampleCamera, UiSupersampleTarget, SCALE_F32};

pub(super) fn resize_target(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    mut target: ResMut<UiSupersampleTarget>,
    mut camera_targets: Query<&mut RenderTarget, With<UiSupersampleCamera>>,
    mut sprites: Query<&mut Sprite, With<UiDisplaySprite>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let logical_size = window.resolution.size();
    let scale_factor = window.resolution.scale_factor() * SCALE_F32;
    let physical = physical_size(logical_size, scale_factor);

    let scale_changed = target.scale_factor != scale_factor;
    let size_changed = target.physical_size != physical;
    let logical_changed = target.logical_size != logical_size;
    if !scale_changed && !size_changed && !logical_changed {
        return;
    }

    target.physical_size = physical;
    target.logical_size = logical_size;
    target.scale_factor = scale_factor;

    if size_changed {
        if let Some(mut image) = images.get_mut(&target.image) {
            image.resize(Extent3d {
                width: physical.x,
                height: physical.y,
                depth_or_array_layers: 1,
            });
        }
    }

    if scale_changed {
        for mut render_target in &mut camera_targets {
            *render_target = RenderTarget::Image(ImageRenderTarget {
                handle: target.image.clone(),
                scale_factor,
            });
        }
    }

    if size_changed || logical_changed {
        for mut sprite in &mut sprites {
            sprite.custom_size = Some(logical_size);
        }
    }
}
