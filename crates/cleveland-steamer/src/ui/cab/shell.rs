//! Green cab walls, louvered roof, and side windows around the boiler.

use bevy::prelude::*;

use super::super::style::*;
use super::rods::{spawn_rod, spawn_rule, spawn_vrule};
use super::units::abs_node;

pub(super) fn spawn_cab_shell(parent: &mut ChildSpawnerCommands) {
    // Bottle-green cab side walls.
    for left in [0.0_f32, 90.0] {
        parent.spawn((
            abs_node(percent(left), px(0.0), percent(10.0), percent(100.0)),
            BackgroundColor(CAB_GREEN),
        ));
    }
    for (x, color) in [
        (3.2, CAB_GREEN_DEEP),
        (6.4, CAB_GREEN_DEEP),
        (8.9, CAB_GREEN_MID),
        (91.2, CAB_GREEN_MID),
        (93.8, CAB_GREEN_DEEP),
        (96.8, CAB_GREEN_DEEP),
    ] {
        spawn_vrule(parent, x, 0.0, 100.0, 1.4, color.with_alpha(0.85));
    }

    // Roof boards and louvered vent in the upper-left corner.
    parent.spawn((
        abs_node(px(0.0), px(0.0), percent(100.0), percent(14.0)),
        BackgroundColor(CAB_GREEN_DEEP),
    ));
    parent.spawn((
        abs_node(percent(0.0), percent(0.8), percent(22.0), percent(12.0)),
        BackgroundColor(CAB_GREEN),
    ));
    for index in 0..6 {
        let y = 1.8 + index as f32 * 1.9;
        spawn_rule(parent, 0.6, 21.4, y, 2.6, CAB_GREEN_MID);
        spawn_rule(
            parent,
            0.6,
            21.4,
            y + 1.0,
            1.2,
            CAB_GREEN_LIGHT.with_alpha(0.55),
        );
    }
    for x in [
        25.0_f32, 31.0, 37.0, 43.0, 49.0, 55.0, 61.0, 67.0, 73.0, 79.0, 85.0,
    ] {
        spawn_vrule(parent, x, 0.4, 12.6, 1.4, CAB_GREEN_MID.with_alpha(0.5));
    }
    spawn_rod(
        parent,
        (21.0, 13.8),
        (35.0, 0.5),
        10.0,
        CAB_GREEN_MID,
        CAB_GREEN_TRIM.with_alpha(0.65),
    );
    spawn_rod(
        parent,
        (79.0, 13.8),
        (65.0, 0.5),
        10.0,
        CAB_GREEN_MID,
        CAB_GREEN_TRIM.with_alpha(0.65),
    );

    // Side windows with green frames and cream daylight panes.
    spawn_window(parent, 0.9, 31.0, 6.4, 9.5);
    spawn_window(parent, 92.7, 30.5, 6.4, 10.0);
    spawn_rule(parent, 0.0, 9.5, 41.2, 3.0, CAB_GREEN_TRIM.with_alpha(0.8));
    spawn_rule(
        parent,
        90.5,
        100.0,
        41.2,
        3.0,
        CAB_GREEN_TRIM.with_alpha(0.8),
    );
    spawn_rule(parent, 0.0, 9.5, 30.4, 2.4, CAB_GREEN_MID);
    spawn_rule(parent, 90.5, 100.0, 29.9, 2.4, CAB_GREEN_MID);
}

fn spawn_window(
    parent: &mut ChildSpawnerCommands,
    left: f32,
    top: f32,
    width_pct: f32,
    height_pct: f32,
) {
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(left),
                top: percent(top),
                width: percent(width_pct),
                height: percent(height_pct),
                border: UiRect::all(px(2.5)),
                border_radius: BorderRadius::all(px(2.0)),
                ..default()
            },
            BackgroundColor(CAB_WINDOW),
            BorderColor::all(CAB_GREEN_LIGHT),
        ))
        .with_children(|pane| {
            // Cross mullions.
            pane.spawn((
                abs_node(px(0.0), percent(48.0), percent(100.0), px(2.4)),
                BackgroundColor(CAB_GREEN_MID),
            ));
            pane.spawn((
                abs_node(percent(46.0), px(0.0), px(2.2), percent(100.0)),
                BackgroundColor(CAB_GREEN_MID),
            ));
            // Dim lower pane and a bright sky glint above it.
            pane.spawn((
                abs_node(px(0.0), percent(52.0), percent(100.0), percent(46.0)),
                BackgroundColor(CAB_GREEN_DEEP.with_alpha(0.28)),
            ));
            pane.spawn((
                Node {
                    border_radius: BorderRadius::all(px(1.0)),
                    ..abs_node(percent(14.0), percent(12.0), percent(44.0), percent(24.0))
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.35)),
            ));
        });
}
