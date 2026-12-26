//! Riveted black boiler backhead: silhouette, seams, rivets, plugs, peephole.

use bevy::prelude::*;

use super::super::style::*;
use super::rods::{spawn_rule, spawn_vrule};
use super::units::{abs_node, centered, spawn_rivet, spawn_rivet_row};

pub(super) fn spawn_backhead(parent: &mut ChildSpawnerCommands) {
    // Main boiler body with rounded shoulders, flaring toward the floor.
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(8.0),
            top: percent(29.0),
            width: percent(84.0),
            height: percent(64.2),
            border_radius: BorderRadius::px(66.0, 66.0, 14.0, 14.0),
            ..default()
        },
        BackgroundColor(BACKHEAD),
        BoxShadow::new(
            Color::srgba(0.0, 0.0, 0.0, 0.62),
            px(0.0),
            px(3.0),
            px(0.0),
            px(12.0),
        ),
    ));

    // Upper boiler dome behind the gauges.
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(24.5),
            top: percent(13.0),
            width: percent(51.0),
            height: percent(31.0),
            border_radius: BorderRadius::px(94.0, 94.0, 14.0, 14.0),
            ..default()
        },
        BackgroundColor(BACKHEAD),
        BoxShadow::new(
            Color::srgba(0.0, 0.0, 0.0, 0.55),
            px(0.0),
            px(2.0),
            px(0.0),
            px(8.0),
        ),
    ));

    // Soft sheen that hints at the curved iron surface.
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(29.0),
            top: percent(15.5),
            width: percent(42.0),
            height: percent(24.0),
            border_radius: BorderRadius::px(82.0, 82.0, 12.0, 12.0),
            ..default()
        },
        BackgroundColor(BACKHEAD_MID.with_alpha(0.75)),
    ));
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(11.8),
            top: percent(35.0),
            width: percent(5.5),
            height: percent(42.0),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(BACKHEAD_MID.with_alpha(0.55)),
    ));
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(77.5),
            top: percent(34.0),
            width: percent(5.0),
            height: percent(36.0),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(BACKHEAD_MID.with_alpha(0.4)),
    ));

    // Horizontal boiler plate seams.
    for (y, x1, x2) in [
        (47.8_f32, 12.0_f32, 88.0_f32),
        (52.3, 11.0, 89.0),
        (58.8, 13.0, 87.0),
        (82.2, 11.5, 88.5),
        (90.3, 10.0, 90.0),
    ] {
        spawn_rule(parent, x1, x2, y, 2.2, IRON_SEAM.with_alpha(0.88));
        spawn_rule(
            parent,
            x1,
            x2,
            y + 0.42,
            1.2,
            BACKHEAD_LIGHT.with_alpha(0.35),
        );
    }
    spawn_vrule(parent, 50.8, 23.0, 58.8, 2.0, IRON_SEAM.with_alpha(0.8));
    spawn_vrule(
        parent,
        51.3,
        23.0,
        58.8,
        1.2,
        BACKHEAD_LIGHT.with_alpha(0.25),
    );

    // Rows of rivets following the plate seams.
    spawn_rivet_row(
        parent,
        &[32.5, 45.5, 57.5, 70.5, 81.0],
        52.3,
        4.8,
        IRON_LIGHT,
    );
    spawn_rivet_row(parent, &[30.5, 43.0, 56.0, 69.0], 58.7, 4.8, IRON_LIGHT);
    spawn_rivet_row(
        parent,
        &[21.0, 30.0, 43.0, 57.0, 71.0, 80.5],
        82.2,
        4.8,
        IRON_LIGHT,
    );
    spawn_rivet_row(
        parent,
        &[15.5, 24.0, 32.5, 41.0, 50.0, 59.0, 67.5, 76.0, 84.5],
        89.9,
        4.8,
        IRON_LIGHT,
    );
    for &(x, y) in &[
        (51.5, 31.8),
        (33.5, 30.6),
        (69.5, 31.4),
        (45.0, 37.6),
        (58.0, 37.8),
        (51.0, 45.2),
        (44.0, 56.4),
        (58.5, 56.5),
        (27.0, 63.2),
        (76.0, 79.5),
        (10.8, 66.0),
        (89.2, 66.0),
        (10.8, 74.0),
        (89.2, 74.0),
        (10.8, 86.0),
        (89.2, 86.0),
    ] {
        spawn_rivet(parent, x, y, 4.8, IRON_LIGHT);
    }

    // Round boiler inspection plugs.
    spawn_boss(parent, 33.2, 37.0, 26.0);
    spawn_boss(parent, 71.8, 41.0, 28.0);
    spawn_boss(parent, 50.4, 57.8, 22.0);

    // Small rectangular peephole with a ribbed block inside.
    spawn_peephole(parent, 51.6, 34.4, 38.0, 24.0);
}

fn spawn_boss(parent: &mut ChildSpawnerCommands, x: f32, y: f32, diameter: f32) {
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(x),
                top: percent(y),
                width: px(diameter),
                height: px(diameter),
                border: UiRect::all(px(2.0)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            centered(diameter, diameter),
            BackgroundColor(BACKHEAD_LIGHT),
            BorderColor::all(IRON_SEAM),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.45),
                px(0.0),
                px(1.5),
                px(0.0),
                px(2.5),
            ),
        ))
        .with_children(|boss| {
            let inner = diameter * 0.56;
            boss.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50.0),
                    top: percent(50.0),
                    width: px(inner),
                    height: px(inner),
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                centered(inner, inner),
                BackgroundColor(BACKHEAD_MID),
                BorderColor::all(IRON_DARK),
            ));
        });
}

fn spawn_peephole(parent: &mut ChildSpawnerCommands, x: f32, y: f32, w: f32, h: f32) {
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(x),
                top: percent(y),
                width: px(w),
                height: px(h),
                border: UiRect::all(px(2.0)),
                border_radius: BorderRadius::all(px(2.0)),
                ..default()
            },
            centered(w, h),
            BackgroundColor(IRON_DARK),
            BorderColor::all(IRON_SEAM),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.5),
                px(0.0),
                px(1.5),
                px(0.0),
                px(2.5),
            ),
        ))
        .with_children(|block| {
            block.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(4.0),
                    top: px(4.0),
                    right: px(4.0),
                    bottom: px(4.0),
                    border_radius: BorderRadius::all(px(1.0)),
                    ..default()
                },
                BackgroundColor(CAST_IRON_LIGHT),
            ));
            for x in [22.0_f32, 42.0, 62.0, 82.0] {
                block.spawn((
                    abs_node(percent(x), px(6.0), px(1.6), percent(58.0)),
                    BackgroundColor(IRON_MID.with_alpha(0.8)),
                ));
            }
        });
}
