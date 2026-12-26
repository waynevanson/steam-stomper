//! Pipes, rules, and hoses drawn between percentage points of the cab scene.

use bevy::prelude::*;
use bevy::ui::Val2;

use super::super::style::{IRON_BODY, IRON_LIGHT};
use super::units::{abs_node, spawn_circle};
use super::{SCENE_H, SCENE_W};

/// Turn two percentage points into the midpoint, pixel length, and rotation
/// of the rod joining them at the nominal scene size.
fn rod_geometry(a: (f32, f32), b: (f32, f32)) -> (f32, f32, f32, f32) {
    let ax = a.0 * 0.01 * SCENE_W;
    let ay = a.1 * 0.01 * SCENE_H;
    let bx = b.0 * 0.01 * SCENE_W;
    let by = b.1 * 0.01 * SCENE_H;
    let dx = bx - ax;
    let dy = by - ay;
    let length = dx.hypot(dy).max(1.0);
    let angle = dy.atan2(dx);
    ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5, length, angle)
}

/// A straight pipe or bar whose endpoints are given as percentages of the
/// scene, with a specular highlight running along its upper edge.
pub(super) fn spawn_rod(
    parent: &mut ChildSpawnerCommands,
    a: (f32, f32),
    b: (f32, f32),
    thickness: f32,
    color: Color,
    highlight: Color,
) {
    let (mx, my, length, angle) = rod_geometry(a, b);
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(mx),
                top: percent(my),
                width: px(length),
                height: px(thickness),
                border_radius: BorderRadius::all(px(thickness * 0.5)),
                ..default()
            },
            UiTransform {
                translation: Val2::px(-length * 0.5, -thickness * 0.5),
                rotation: Rot2::radians(angle),
                ..default()
            },
            BackgroundColor(color),
        ))
        .with_children(|rod| {
            if highlight != Color::NONE {
                rod.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(thickness * 0.55),
                        right: px(thickness * 0.55),
                        top: px(thickness * 0.24),
                        height: px((thickness * 0.24).max(1.0)),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(highlight),
                ));
            }
        });
}

/// A horizontal pipe spanning `x1..x2` percent at `y` percent.
pub(super) fn spawn_hpipe(
    parent: &mut ChildSpawnerCommands,
    x1: f32,
    x2: f32,
    y: f32,
    thickness: f32,
    color: Color,
    highlight: Color,
) {
    parent
        .spawn((
            Node {
                border_radius: BorderRadius::all(px(thickness * 0.5)),
                ..abs_node(
                    percent(x1),
                    percent(y),
                    percent((x2 - x1).max(0.0)),
                    px(thickness),
                )
            },
            UiTransform {
                translation: Val2::px(0.0, -thickness * 0.5),
                ..default()
            },
            BackgroundColor(color),
        ))
        .with_children(|pipe| {
            if highlight != Color::NONE {
                pipe.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(thickness * 0.55),
                        right: px(thickness * 0.55),
                        top: px(thickness * 0.24),
                        height: px((thickness * 0.24).max(1.0)),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(highlight),
                ));
            }
        });
}

/// A vertical pipe spanning `y1..y2` percent at `x` percent.
pub(super) fn spawn_vpipe(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y1: f32,
    y2: f32,
    thickness: f32,
    color: Color,
    highlight: Color,
) {
    parent
        .spawn((
            Node {
                border_radius: BorderRadius::all(px(thickness * 0.5)),
                ..abs_node(
                    percent(x),
                    percent(y1),
                    px(thickness),
                    percent((y2 - y1).max(0.0)),
                )
            },
            UiTransform {
                translation: Val2::px(-thickness * 0.5, 0.0),
                ..default()
            },
            BackgroundColor(color),
        ))
        .with_children(|pipe| {
            if highlight != Color::NONE {
                pipe.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(thickness * 0.24),
                        top: px(thickness * 0.55),
                        width: px((thickness * 0.24).max(1.0)),
                        bottom: px(thickness * 0.55),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(highlight),
                ));
            }
        });
}

/// A thin horizontal rule spanning `x1..x2` percent at `y` percent.
pub(super) fn spawn_rule(
    parent: &mut ChildSpawnerCommands,
    x1: f32,
    x2: f32,
    y: f32,
    thickness: f32,
    color: Color,
) {
    parent.spawn((
        abs_node(
            percent(x1),
            percent(y),
            percent((x2 - x1).max(0.0)),
            px(thickness),
        ),
        UiTransform {
            translation: Val2::px(0.0, -thickness * 0.5),
            ..default()
        },
        BackgroundColor(color),
    ));
}

/// A thin vertical rule spanning `y1..y2` percent at `x` percent.
pub(super) fn spawn_vrule(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y1: f32,
    y2: f32,
    thickness: f32,
    color: Color,
) {
    parent.spawn((
        abs_node(
            percent(x),
            percent(y1),
            px(thickness),
            percent((y2 - y1).max(0.0)),
        ),
        UiTransform {
            translation: Val2::px(-thickness * 0.5, 0.0),
            ..default()
        },
        BackgroundColor(color),
    ));
}

/// Launch a flexible hose through a polyline of percentage points, rounding
/// the elbows with same-coloured joints.
pub(super) fn spawn_hose(parent: &mut ChildSpawnerCommands, points: &[(f32, f32)]) {
    for pair in points.windows(2) {
        spawn_rod(
            parent,
            pair[0],
            pair[1],
            5.8,
            IRON_BODY,
            IRON_LIGHT.with_alpha(0.5),
        );
    }
    for &(x, y) in &points[1..points.len().saturating_sub(1)] {
        spawn_circle(parent, x, y, 5.8, IRON_BODY);
    }
}
