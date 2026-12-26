//! Geometry and tiny hardware primitives shared by the cab builders.

use bevy::prelude::*;
use bevy::ui::Val2;

use super::super::style::{IRON_LIGHT, IRON_SEAM};

/// A transform that pulls a node of size `w × h` back so its centre sits on
/// the point named by its `left`/`top`.
pub(super) fn centered(w: f32, h: f32) -> UiTransform {
    UiTransform {
        translation: Val2::px(-w * 0.5, -h * 0.5),
        ..default()
    }
}

pub(super) fn abs_node(left: Val, top: Val, width: Val, height: Val) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left,
        top,
        width,
        height,
        ..default()
    }
}

pub(super) fn spawn_circle(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    diameter: f32,
    color: Color,
) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(x),
            top: percent(y),
            width: px(diameter),
            height: px(diameter),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        centered(diameter, diameter),
        BackgroundColor(color),
    ));
}

pub(super) fn spawn_rivet(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    diameter: f32,
    color: Color,
) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(x),
            top: percent(y),
            width: px(diameter),
            height: px(diameter),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        centered(diameter, diameter),
        BackgroundColor(color),
        BorderColor::all(IRON_SEAM),
    ));
}

pub(super) fn spawn_rivet_row(
    parent: &mut ChildSpawnerCommands,
    xs: &[f32],
    y: f32,
    diameter: f32,
    color: Color,
) {
    for &x in xs {
        spawn_rivet(parent, x, y, diameter, color);
    }
}

/// A small rounded metal capsule used for valve bodies and cylinders.
pub(super) fn spawn_capsule(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: Color,
    border: Color,
) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(x),
            top: percent(y),
            width: px(w),
            height: px(h),
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(w.min(h) * 0.35)),
            ..default()
        },
        centered(w, h),
        BackgroundColor(color),
        BorderColor::all(border),
        BoxShadow::new(
            Color::srgba(0.0, 0.0, 0.0, 0.45),
            px(0.0),
            px(1.5),
            px(0.0),
            px(2.5),
        ),
    ));
}

pub(super) fn hilite() -> Color {
    IRON_LIGHT.with_alpha(0.55)
}
