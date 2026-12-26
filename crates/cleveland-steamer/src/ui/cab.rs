//! Steam-cab furnace scene: a riveted boiler backhead with live gauges, brass
//! pipework, red handwheel valves, and a firebox door whose opening shows the
//! simulated fire.
//!
//! Positions are expressed as percentages of the scene so the cab stretches
//! with the window. Hardware sizes are logical pixels laid out against the
//! nominal portrait scene below, which matches the default window closely.

use bevy::prelude::*;
use bevy::text::LetterSpacing;
use bevy::ui::Val2;

use super::components::{FurnaceFlame, FurnaceGlow, GaugeKind, GaugePart, GaugeRole, HudText};
use super::resources::Fonts;
use super::style::*;

/// Nominal scene size used to turn percentage endpoints of rotated rods into
/// pixel lengths and angles that line up at the default window size.
const SCENE_W: f32 = 372.0;
const SCENE_H: f32 = 704.0;

/// Valve handwheels: `(x %, y %, diameter px, spoke phase deg)`.
const HANDWHEELS: &[(f32, f32, f32, f32)] = &[
    // Top brass fittings beside the gauges.
    (76.0, 6.8, 18.0, 12.0),
    (81.0, 12.8, 21.0, 30.0),
    (87.4, 11.4, 14.0, 0.0),
    // Left bank.
    (25.4, 14.3, 19.0, 18.0),
    (39.5, 19.0, 21.0, 40.0),
    (20.0, 24.4, 21.0, 8.0),
    (37.8, 31.2, 21.0, 10.0),
    (24.1, 39.5, 16.0, 20.0),
    (17.0, 42.6, 28.0, 0.0),
    (28.5, 45.1, 16.0, 12.0),
    // Right bank sweeping down the shoulder.
    (72.5, 23.2, 20.0, 22.0),
    (76.4, 24.4, 20.0, 5.0),
    (80.0, 25.5, 18.0, 35.0),
    (77.4, 27.6, 20.0, 15.0),
    (81.8, 30.0, 20.0, 28.0),
    (79.0, 43.8, 21.0, 22.0),
    // Flanking the injector cylinder.
    (69.2, 50.6, 17.0, 8.0),
    (69.8, 54.8, 15.0, 30.0),
];

/// Build the complete steam-cab scene inside the furnace button.
pub(super) fn spawn_furnace_scene(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    fire_texture: &Handle<Image>,
) {
    spawn_cab_shell(parent);
    spawn_backhead(parent);
    spawn_pipework(parent);
    spawn_firebox_door(parent, fire_texture);
    spawn_cylinders_and_rails(parent);
    spawn_gauges(parent, fonts);
    spawn_handwheels(parent);
    spawn_floor_and_plate(parent, fonts);
}

// ---------------------------------------------------------------------------
// Geometry helpers
// ---------------------------------------------------------------------------

/// A transform that pulls a node of size `w × h` back so its centre sits on
/// the point named by its `left`/`top`.
fn centered(w: f32, h: f32) -> UiTransform {
    UiTransform {
        translation: Val2::px(-w * 0.5, -h * 0.5),
        ..default()
    }
}

fn abs_node(left: Val, top: Val, width: Val, height: Val) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left,
        top,
        width,
        height,
        ..default()
    }
}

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

fn spawn_circle(parent: &mut ChildSpawnerCommands, x: f32, y: f32, diameter: f32, color: Color) {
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

fn spawn_rivet(parent: &mut ChildSpawnerCommands, x: f32, y: f32, diameter: f32, color: Color) {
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

fn spawn_rivet_row(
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

/// A straight pipe or bar whose endpoints are given as percentages of the
/// scene, with a specular highlight running along its upper edge.
fn spawn_rod(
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
fn spawn_hpipe(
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
fn spawn_vpipe(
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
fn spawn_rule(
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
fn spawn_vrule(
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
fn spawn_hose(parent: &mut ChildSpawnerCommands, points: &[(f32, f32)]) {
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

// ---------------------------------------------------------------------------
// Cab shell
// ---------------------------------------------------------------------------

fn spawn_cab_shell(parent: &mut ChildSpawnerCommands) {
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

// ---------------------------------------------------------------------------
// Backhead
// ---------------------------------------------------------------------------

fn spawn_backhead(parent: &mut ChildSpawnerCommands) {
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

// ---------------------------------------------------------------------------
// Pipework and top lever
// ---------------------------------------------------------------------------

fn spawn_pipework(parent: &mut ChildSpawnerCommands) {
    let body = IRON_BODY;
    let dark = IRON_DARK;
    let hilite = IRON_LIGHT.with_alpha(0.6);
    let dull = IRON_LIGHT.with_alpha(0.4);

    // Long horizontal pipes across the backhead.
    spawn_hpipe(parent, 22.5, 82.5, 43.2, 5.0, body, hilite);
    spawn_hpipe(parent, 23.5, 80.0, 47.0, 4.4, body, hilite);
    spawn_hpipe(parent, 22.0, 73.0, 54.9, 4.4, body, hilite);
    spawn_hpipe(parent, 29.5, 70.0, 56.9, 3.8, body, hilite);
    spawn_rod(parent, (62.0, 37.4), (88.6, 35.1), 4.0, body, hilite);
    spawn_rod(parent, (70.2, 51.0), (84.2, 51.4), 3.8, body, hilite);

    // Vertical risers feeding the wheels and injector.
    spawn_vpipe(parent, 37.8, 30.0, 43.4, 4.4, body, hilite);
    spawn_vpipe(parent, 24.4, 33.5, 47.0, 4.4, body, hilite);
    spawn_vpipe(parent, 28.4, 44.2, 54.9, 3.8, body, hilite);
    spawn_vpipe(parent, 79.2, 28.0, 47.2, 4.4, body, hilite);
    spawn_vpipe(parent, 83.8, 20.5, 56.0, 4.0, body, hilite);
    spawn_vpipe(parent, 88.2, 17.5, 68.0, 4.0, body, hilite);
    spawn_vpipe(parent, 90.7, 32.0, 79.0, 3.4, body, dull);
    spawn_vpipe(parent, 69.2, 50.5, 55.0, 3.8, body, hilite);
    spawn_vpipe(parent, 47.5, 24.8, 43.0, 4.4, body, hilite);
    spawn_vpipe(parent, 75.6, 44.5, 53.5, 3.8, body, hilite);
    spawn_vpipe(parent, 86.5, 14.2, 35.4, 4.0, body, hilite);

    // Tee fittings where the risers meet the main runs.
    for &(x, y) in &[
        (37.8, 43.2),
        (24.4, 47.0),
        (28.4, 54.9),
        (79.2, 47.0),
        (83.8, 56.0),
        (69.2, 55.0),
        (47.5, 43.2),
        (26.5, 43.0),
        (86.5, 35.4),
    ] {
        spawn_rivet(parent, x, y, 7.0, IRON_MID);
    }

    // Ribbed hoses curving down the left flank.
    spawn_hose(
        parent,
        &[
            (25.0, 33.8),
            (22.8, 42.8),
            (20.9, 52.0),
            (18.9, 62.5),
            (17.2, 73.0),
            (16.6, 81.0),
            (17.6, 87.5),
            (20.0, 91.4),
        ],
    );
    spawn_hose(
        parent,
        &[(26.6, 34.2), (24.6, 44.0), (23.0, 54.0), (21.6, 65.5)],
    );

    // Green-painted stays rising into the roof behind the gauges.
    spawn_rod(
        parent,
        (38.5, 1.5),
        (42.2, 16.5),
        9.0,
        CAB_GREEN_LIGHT,
        CAB_GREEN_TRIM.with_alpha(0.75),
    );
    spawn_rod(
        parent,
        (69.5, 0.8),
        (65.2, 11.2),
        8.0,
        CAB_GREEN_LIGHT,
        CAB_GREEN_TRIM.with_alpha(0.75),
    );

    // Dark reversing rod slanting past the gauges.
    spawn_rod(parent, (70.0, 1.0), (57.8, 21.5), 6.0, dark, dull);

    // Long curved regulator lever reaching to the right edge, with its shiny
    // steel grip.
    spawn_rod(parent, (62.0, 20.8), (72.0, 19.0), 7.0, body, hilite);
    spawn_rod(parent, (72.0, 19.0), (85.0, 19.3), 7.0, body, hilite);
    spawn_rod(parent, (85.0, 19.3), (95.0, 20.1), 6.4, body, hilite);
    spawn_rod(
        parent,
        (94.6, 20.05),
        (99.2, 20.9),
        6.0,
        IRON_GLINT,
        Color::WHITE.with_alpha(0.65),
    );
    spawn_vpipe(parent, 78.2, 19.6, 25.5, 5.0, dark, dull);
}

// ---------------------------------------------------------------------------
// Firebox door
// ---------------------------------------------------------------------------

fn spawn_firebox_door(parent: &mut ChildSpawnerCommands, fire_texture: &Handle<Image>) {
    // Horizontal cast-iron lintel and sill around the door.
    spawn_hpipe(
        parent,
        29.5,
        72.0,
        60.3,
        12.0,
        CAST_IRON,
        CAST_IRON_LIGHT.with_alpha(0.5),
    );
    spawn_hpipe(
        parent,
        28.5,
        73.5,
        79.4,
        11.0,
        CAST_IRON,
        CAST_IRON_LIGHT.with_alpha(0.5),
    );
    for x in [32.5_f32, 44.5, 57.0, 69.5] {
        spawn_rivet(parent, x, 60.3, 6.0, IRON_LIGHT);
    }
    for x in [31.0_f32, 42.0, 54.0, 68.0] {
        spawn_rivet(parent, x, 79.4, 6.0, IRON_LIGHT);
    }

    // Grainy cast-iron cheek plates framing the opening.
    spawn_door_plate(parent, 33.6, 60.9, 7.1, 20.2);
    spawn_door_plate(parent, 63.4, 60.9, 7.1, 20.2);

    // Heavy iron door frame holding the live firebox opening.
    let frame_w = 104.0;
    let frame_h = 118.0;
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(52.0),
                top: percent(70.6),
                width: px(frame_w),
                height: px(frame_h),
                border: UiRect::all(px(2.0)),
                border_radius: BorderRadius::px(18.0, 18.0, 8.0, 8.0),
                ..default()
            },
            centered(frame_w, frame_h),
            BackgroundColor(IRON_BODY),
            BorderColor::all(INK_DARK),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.62),
                px(0.0),
                px(2.0),
                px(0.0),
                px(5.0),
            ),
        ))
        .with_children(|frame| {
            frame.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(4.0),
                    top: px(4.0),
                    right: px(4.0),
                    bottom: px(4.0),
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::px(14.0, 14.0, 6.0, 6.0),
                    ..default()
                },
                BackgroundColor(IRON_DARK),
                BorderColor::all(CAST_IRON_LIGHT.with_alpha(0.35)),
            ));

            let open_w = 84.0;
            let open_h = 100.0;
            frame
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(50.0),
                        top: percent(50.0),
                        width: px(open_w),
                        height: px(open_h),
                        border: UiRect::all(px(4.0)),
                        border_radius: BorderRadius::px(12.0, 12.0, 4.0, 4.0),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    centered(open_w, open_h),
                    BackgroundColor(FIREBOX_DARK),
                    BorderColor::all(IRON_SEAM),
                ))
                .with_children(|opening| {
                    opening.spawn((
                        abs_node(px(0.0), px(0.0), percent(100.0), percent(100.0)),
                        BackgroundColor(EMBER.with_alpha(0.08)),
                        FurnaceGlow,
                    ));
                    opening.spawn((
                        abs_node(px(0.0), px(0.0), percent(100.0), percent(100.0)),
                        ImageNode {
                            image: fire_texture.clone(),
                            image_mode: NodeImageMode::Stretch,
                            ..default()
                        },
                        FurnaceFlame,
                    ));
                    // A hint of shadow under the top lintel seats the fire.
                    opening.spawn((
                        abs_node(px(0.0), px(0.0), percent(100.0), px(7.0)),
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.35)),
                    ));
                });
        });

    // Hinged latch bars flanking the door.
    spawn_latch_bar(parent, 37.2, 71.0, 12.0, 70.0);
    spawn_rivet(parent, 37.2, 65.8, 16.0, IRON_LIGHT);
    spawn_rivet(parent, 37.2, 83.2, 15.0, IRON_LIGHT);
    spawn_latch_bar(parent, 37.2, 79.8, 11.0, 42.0);
    spawn_diamond(parent, 37.2, 79.4, 8.0);

    spawn_latch_bar(parent, 66.4, 71.6, 12.0, 74.0);
    spawn_rivet(parent, 66.4, 66.2, 17.0, IRON_LIGHT);
    spawn_rivet(parent, 66.4, 77.2, 12.0, IRON_LIGHT);
    spawn_rivet(parent, 66.4, 85.2, 15.0, IRON_LIGHT);
    spawn_latch_bar(parent, 66.4, 80.8, 11.0, 44.0);
    spawn_diamond(parent, 66.4, 80.6, 8.5);
    spawn_rod(parent, (66.4, 86.0), (67.3, 89.2), 5.0, IRON_MID, hilite());
    spawn_rivet(parent, 66.8, 89.4, 11.0, IRON_LIGHT);

    // Long diagonal lever sweeping under the door.
    spawn_rod(parent, (37.6, 84.1), (67.6, 88.6), 6.2, IRON_BODY, hilite());
    spawn_rivet(parent, 37.2, 83.8, 15.0, IRON_LIGHT);
    spawn_rivet(parent, 67.6, 88.6, 13.0, IRON_LIGHT);

    // Small drain cock and linkage below the door.
    spawn_rod(parent, (38.0, 86.4), (43.2, 86.4), 4.0, IRON_BODY, hilite());
    spawn_capsule(parent, 43.2, 85.4, 12.0, 30.0, IRON_MID, IRON_SEAM);
    spawn_rivet(parent, 43.2, 83.4, 12.0, IRON_LIGHT);
}

fn hilite() -> Color {
    IRON_LIGHT.with_alpha(0.55)
}

fn spawn_door_plate(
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
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::all(px(4.0)),
                ..default()
            },
            BackgroundColor(CAST_IRON),
            BorderColor::all(IRON_SEAM),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.45),
                px(0.0),
                px(1.5),
                px(0.0),
                px(3.0),
            ),
        ))
        .with_children(|plate| {
            plate.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(2.5),
                    top: px(2.5),
                    right: px(2.5),
                    bottom: px(2.5),
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(3.0)),
                    ..default()
                },
                BorderColor::all(CAST_IRON_LIGHT.with_alpha(0.5)),
            ));
            for &(x, y) in &[(16.0_f32, 7.0_f32), (84.0, 7.0), (16.0, 93.0), (84.0, 93.0)] {
                spawn_rivet(plate, x, y, 5.0, IRON_LIGHT);
            }
        });
}

fn spawn_latch_bar(parent: &mut ChildSpawnerCommands, x: f32, y: f32, w: f32, h: f32) {
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(x),
                top: percent(y),
                width: px(w),
                height: px(h),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::all(px(5.5)),
                ..default()
            },
            centered(w, h),
            BackgroundColor(IRON_MID),
            BorderColor::all(IRON_SEAM),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.5),
                px(0.0),
                px(1.5),
                px(0.0),
                px(3.0),
            ),
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(2.5),
                    top: px(4.0),
                    width: px(3.0),
                    bottom: px(4.0),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(IRON_LIGHT.with_alpha(0.7)),
            ));
        });
}

fn spawn_diamond(parent: &mut ChildSpawnerCommands, x: f32, y: f32, size: f32) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(x),
            top: percent(y),
            width: px(size),
            height: px(size),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(1.0)),
            ..default()
        },
        UiTransform {
            translation: Val2::px(-size * 0.5, -size * 0.5),
            rotation: Rot2::radians(std::f32::consts::FRAC_PI_4),
            ..default()
        },
        BackgroundColor(IRON_LIGHT.with_alpha(0.65)),
        BorderColor::all(IRON_SEAM),
    ));
}

/// A small rounded metal capsule used for valve bodies and cylinders.
fn spawn_capsule(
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

// ---------------------------------------------------------------------------
// Cylinders, rails, and cab braces
// ---------------------------------------------------------------------------

fn spawn_cylinders_and_rails(parent: &mut ChildSpawnerCommands) {
    let dark_hilite = IRON_LIGHT.with_alpha(0.6);

    // Left cab handrail with a short curved head.
    spawn_vpipe(parent, 17.3, 13.6, 82.6, 7.2, IRON_BODY, dark_hilite);
    spawn_rod(
        parent,
        (17.3, 14.0),
        (21.8, 12.8),
        6.0,
        IRON_BODY,
        dark_hilite,
    );
    spawn_rivet(parent, 17.3, 13.6, 9.0, IRON_LIGHT);
    spawn_rivet(parent, 17.3, 44.0, 10.0, IRON_MID);
    spawn_rivet(parent, 17.3, 67.5, 10.0, IRON_MID);

    // Cabinet-side diagonal brace in the lower-left corner.
    spawn_rod(
        parent,
        (10.5, 63.5),
        (20.0, 85.0),
        7.0,
        IRON_DARK,
        IRON_LIGHT.with_alpha(0.45),
    );

    // Tall injector cylinder to the right of the firebox door.
    let cyl_w = 30.0;
    let cyl_h = 142.0;
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(76.5),
                top: percent(63.0),
                width: px(cyl_w),
                height: px(cyl_h),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::px(13.0, 13.0, 6.0, 6.0),
                ..default()
            },
            centered(cyl_w, cyl_h),
            BackgroundColor(IRON_DARK),
            BorderColor::all(IRON_SEAM),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.55),
                px(0.0),
                px(2.0),
                px(0.0),
                px(4.0),
            ),
        ))
        .with_children(|body| {
            body.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(5.0),
                    top: px(9.0),
                    width: px(5.0),
                    height: px(112.0),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(IRON_LIGHT.with_alpha(0.55)),
            ));
            body.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(6.5),
                    top: px(14.0),
                    width: px(2.0),
                    height: px(46.0),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(IRON_GLINT.with_alpha(0.8)),
            ));
            // Upper and lower bands.
            body.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    right: px(0.0),
                    top: px(16.0),
                    height: px(5.0),
                    border: UiRect {
                        top: px(1.0),
                        bottom: px(1.0),
                        ..default()
                    },
                    ..default()
                },
                BackgroundColor(IRON_MID),
                BorderColor::all(IRON_SEAM),
            ));
            body.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(-3.0),
                    right: px(-3.0),
                    top: px(102.0),
                    height: px(9.0),
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(2.0)),
                    ..default()
                },
                BackgroundColor(IRON_LIGHT),
                BorderColor::all(IRON_SEAM),
            ));
            body.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(-4.0),
                    right: px(-4.0),
                    top: px(130.0),
                    height: px(10.0),
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(2.0)),
                    ..default()
                },
                BackgroundColor(IRON_MID),
                BorderColor::all(IRON_SEAM),
            ));
        });

    // Plunger dropping from the cylinder into its lower linkage.
    spawn_capsule(parent, 76.5, 79.6, 8.0, 86.0, IRON_MID, IRON_SEAM);
    spawn_capsule(parent, 76.5, 73.4, 15.0, 8.0, IRON_LIGHT, IRON_SEAM);
    let bracket_w = 16.0;
    let bracket_h = 22.0;
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(76.6),
            top: percent(86.6),
            width: px(bracket_w),
            height: px(bracket_h),
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(4.0)),
            ..default()
        },
        UiTransform {
            translation: Val2::px(-bracket_w * 0.5, -bracket_h * 0.5),
            rotation: Rot2::radians((-8.0_f32).to_radians()),
            ..default()
        },
        BackgroundColor(CAST_IRON),
        BorderColor::all(IRON_SEAM),
    ));
    spawn_rivet(parent, 76.5, 88.4, 11.0, IRON_LIGHT);
    spawn_rod(parent, (76.5, 88.8), (80.2, 92.2), 5.0, IRON_MID, hilite());

    // Slim support posts framing the floor.
    spawn_rod(
        parent,
        (12.2, 88.0),
        (13.0, 93.6),
        6.0,
        IRON_DARK,
        IRON_LIGHT.with_alpha(0.4),
    );
    spawn_rod(
        parent,
        (87.8, 86.0),
        (87.0, 93.6),
        6.0,
        IRON_DARK,
        IRON_LIGHT.with_alpha(0.4),
    );
}

// ---------------------------------------------------------------------------
// Gauges
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum DialMode {
    /// A live gauge driven by the HUD systems.
    Live(GaugeKind),
    /// A decorative dial with a fixed needle angle in degrees.
    Fixed(f32),
}

#[derive(Clone, Copy)]
struct DialSpec {
    x: f32,
    y: f32,
    diameter: f32,
    ticks: usize,
    major_every: usize,
    mode: DialMode,
    label: Option<&'static str>,
}

fn spawn_gauges(parent: &mut ChildSpawnerCommands, fonts: &Fonts) {
    // Dark housings and pedestals behind the instruments.
    spawn_housing(parent, 47.5, 8.8, 54.0, 70.0, 22.0, IRON_DARK);
    spawn_housing(parent, 65.5, 7.8, 40.0, 44.0, 16.0, IRON_BODY);
    spawn_housing(parent, 88.5, 4.8, 22.0, 15.0, 4.0, IRON_DARK);

    // Central valve body connecting the pressure gauge to the pipe run.
    spawn_capsule(parent, 47.5, 29.2, 18.0, 30.0, IRON_DARK, IRON_SEAM);
    spawn_rivet(parent, 47.5, 27.6, 13.0, IRON_MID);
    spawn_rod(
        parent,
        (48.5, 30.2),
        (63.0, 30.6),
        4.4,
        IRON_BODY,
        IRON_LIGHT.with_alpha(0.6),
    );
    spawn_vpipe(
        parent,
        63.0,
        30.6,
        37.3,
        4.0,
        IRON_BODY,
        IRON_LIGHT.with_alpha(0.6),
    );

    spawn_dial(
        parent,
        fonts,
        DialSpec {
            x: 47.5,
            y: 13.2,
            diameter: 82.0,
            ticks: 10,
            major_every: 2,
            mode: DialMode::Live(GaugeKind::Pressure),
            label: Some("PSI"),
        },
    );
    spawn_dial(
        parent,
        fonts,
        DialSpec {
            x: 65.5,
            y: 10.4,
            diameter: 46.0,
            ticks: 8,
            major_every: 2,
            mode: DialMode::Live(GaugeKind::Heat),
            label: None,
        },
    );
    spawn_dial(
        parent,
        fonts,
        DialSpec {
            x: 88.5,
            y: 6.0,
            diameter: 23.0,
            ticks: 6,
            major_every: 2,
            mode: DialMode::Fixed(35.0),
            label: None,
        },
    );

    // Engraved plates carrying the live numeric readouts.
    spawn_gauge_plate(parent, fonts, GaugeKind::Pressure, 46.2, 22.2, 128.0, 34.0);
    spawn_gauge_plate(parent, fonts, GaugeKind::Heat, 67.6, 17.0, 96.0, 31.0);

    spawn_brass_manifold(parent);
}

fn spawn_housing(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    top_radius: f32,
    color: Color,
) {
    let highlight = if color == IRON_DARK {
        IRON_MID.with_alpha(0.75)
    } else {
        IRON_LIGHT.with_alpha(0.55)
    };
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(x),
                top: percent(y),
                width: px(w),
                height: px(h),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::px(top_radius, top_radius, 4.0, 4.0),
                ..default()
            },
            centered(w, h),
            BackgroundColor(color),
            BorderColor::all(IRON_SEAM),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.45),
                px(0.0),
                px(2.0),
                px(0.0),
                px(4.0),
            ),
        ))
        .with_children(|housing| {
            let inset = (w * 0.18).max(3.0);
            let strip = (w * 0.11).max(2.5);
            housing.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(inset),
                    top: px((h * 0.14).max(4.0)),
                    width: px(strip),
                    bottom: px((h * 0.16).max(4.0)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(highlight),
            ));
        });
}

fn spawn_dial(parent: &mut ChildSpawnerCommands, fonts: &Fonts, spec: DialSpec) {
    let d = spec.diameter;
    let rim = (d * 0.045).max(1.4);
    let bezel_inset = (d * 0.025).max(1.0);
    let face_inset = (d * 0.17).max(4.0);
    let needle_width = (d * 0.038).max(1.6);

    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(spec.x),
                top: percent(spec.y),
                width: px(d),
                height: px(d),
                border: UiRect::all(px(rim)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            centered(d, d),
            BackgroundColor(BRASS_SHADOW),
            BorderColor::all(INK_DARK),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.55),
                px(0.0),
                px(2.0),
                px(0.0),
                px(3.5),
            ),
        ))
        .with_children(|outer| {
            // Brass bezel ring.
            outer.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(bezel_inset),
                    top: px(bezel_inset),
                    right: px(bezel_inset),
                    bottom: px(bezel_inset),
                    border: UiRect::all(px((d * 0.018).max(1.0))),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(BRASS_MID),
                BorderColor::all(BRASS_HIGHLIGHT),
            ));

            // Cream dial face recessed into the bezel.
            outer
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(face_inset),
                        top: px(face_inset),
                        right: px(face_inset),
                        bottom: px(face_inset),
                        border: UiRect::all(px((d * 0.02).max(1.0))),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(GAUGE_FACE),
                    BorderColor::all(BRASS_SHADOW),
                ))
                .with_children(|face| {
                    // Radial tick marks over the 240-degree sweep.
                    for index in 0..=spec.ticks {
                        let fraction = index as f32 / spec.ticks.max(1) as f32;
                        let angle_deg = PRESSURE_START_DEG + PRESSURE_SWEEP_DEG * fraction;
                        let major = spec.major_every > 0 && index % spec.major_every == 0;
                        let length = if major {
                            (d * 0.085).max(3.0)
                        } else {
                            (d * 0.045).max(1.8)
                        };
                        face.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(0.0),
                                top: px(0.0),
                                width: percent(100.0),
                                height: percent(100.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::FlexStart,
                                ..default()
                            },
                            UiTransform::from_rotation(Rot2::radians(angle_deg.to_radians())),
                        ))
                        .with_children(|tick| {
                            tick.spawn((
                                Node {
                                    width: px(if major { (d * 0.022).max(1.2) } else { 1.0 }),
                                    height: px(length),
                                    margin: UiRect {
                                        top: px((d * 0.055).max(1.5)),
                                        ..default()
                                    },
                                    ..default()
                                },
                                BackgroundColor(if major {
                                    GAUGE_INK
                                } else {
                                    GAUGE_INK.with_alpha(0.65)
                                }),
                            ));
                        });
                    }

                    if let Some(label) = spec.label {
                        face.spawn(Node {
                            position_type: PositionType::Absolute,
                            left: px(0.0),
                            right: px(0.0),
                            top: percent(58.0),
                            justify_content: JustifyContent::Center,
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                Text::new(label),
                                TextFont {
                                    font: fonts.heading.clone().into(),
                                    font_size: FontSize::Px((d * 0.105).max(4.5)),
                                    weight: FontWeight::BOLD,
                                    ..default()
                                },
                                TextColor(GAUGE_INK.with_alpha(0.85)),
                                LetterSpacing::Px(0.3),
                            ));
                        });
                    }

                    // Glass glint across the upper face.
                    face.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(16.0),
                            top: percent(12.0),
                            width: percent(56.0),
                            height: percent(24.0),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.16)),
                        UiTransform::from_rotation(Rot2::radians(-0.35)),
                    ));

                    // Needle pivot rotating about the dial centre.
                    let needle_color = match spec.mode {
                        DialMode::Live(GaugeKind::Heat) => GAUGE_HEAT,
                        DialMode::Live(GaugeKind::Pressure) => GAUGE_PRESSURE,
                        DialMode::Fixed(_) => GAUGE_INK,
                    };
                    let initial_deg = match spec.mode {
                        DialMode::Live(_) => PRESSURE_START_DEG,
                        DialMode::Fixed(angle) => angle,
                    };
                    let mut pivot = face.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px((d * 0.02).max(1.0)),
                            top: px((d * 0.02).max(1.0)),
                            right: px((d * 0.02).max(1.0)),
                            bottom: px((d * 0.02).max(1.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::FlexStart,
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        UiTransform::from_rotation(Rot2::radians(initial_deg.to_radians())),
                    ));
                    if let DialMode::Live(kind) = spec.mode {
                        pivot.insert(GaugePart {
                            kind,
                            role: GaugeRole::Needle,
                        });
                    }
                    pivot.with_children(|pivot| {
                        let mut needle = pivot.spawn((
                            Node {
                                width: px(needle_width),
                                height: percent(45.0),
                                margin: UiRect {
                                    top: px((d * 0.015).max(1.0)),
                                    ..default()
                                },
                                border_radius: BorderRadius::all(px(needle_width * 0.5)),
                                ..default()
                            },
                            BackgroundColor(needle_color),
                        ));
                        if let DialMode::Live(kind) = spec.mode {
                            needle.insert(GaugePart {
                                kind,
                                role: GaugeRole::NeedleInk,
                            });
                        }
                    });

                    // Brass centre hub over the needle.
                    face.spawn(Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        top: px(0.0),
                        width: percent(100.0),
                        height: percent(100.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|center| {
                        let hub = (d * 0.14).max(4.0);
                        center.spawn((
                            Node {
                                width: px(hub),
                                height: px(hub),
                                border: UiRect::all(px(1.0)),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BackgroundColor(BRASS_MID),
                            BorderColor::all(GAUGE_INK),
                        ));
                    });
                });
        });
}

fn spawn_gauge_plate(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    kind: GaugeKind,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) {
    let (heading, initial) = match kind {
        GaugeKind::Pressure => ("PRESSURE", "0/175 psi"),
        GaugeKind::Heat => ("HEAT", "0/1300°C"),
    };
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(x),
                top: percent(y),
                width: px(w),
                height: px(h),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(0.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(3.0)),
                ..default()
            },
            centered(w, h),
            BackgroundColor(PLAQUE_BG),
            BorderColor::all(PLAQUE_EDGE),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.5),
                px(0.0),
                px(1.5),
                px(0.0),
                px(3.0),
            ),
        ))
        .with_children(|plate| {
            plate.spawn(heading_label(heading, fonts, BRASS, 7.5));
            plate.spawn(hud_text(
                initial,
                &fonts.bold,
                13.0,
                PLAQUE_TEXT,
                HudText::GaugeValue(kind),
            ));
            for left in [4.0_f32, w - 8.0] {
                plate.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(left),
                        top: percent(50.0),
                        width: px(3.5),
                        height: px(3.5),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    UiTransform::from_translation(Val2::px(0.0, -1.75)),
                    BackgroundColor(BRASS_MID),
                ));
            }
        });
}

fn spawn_brass_manifold(parent: &mut ChildSpawnerCommands) {
    // Dark valve bodies above the brass manifold.
    spawn_capsule(parent, 80.0, 12.4, 16.0, 20.0, IRON_DARK, IRON_SEAM);
    spawn_capsule(parent, 87.4, 10.8, 12.0, 15.0, IRON_BODY, IRON_SEAM);
    // Horizontal brass manifold barrel.
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(86.5),
                top: percent(13.6),
                width: px(46.0),
                height: px(15.0),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            centered(46.0, 15.0),
            BackgroundColor(BRASS_MID),
            BorderColor::all(BRASS_SHADOW),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.5),
                px(0.0),
                px(1.5),
                px(0.0),
                px(3.0),
            ),
        ))
        .with_children(|barrel| {
            barrel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(5.0),
                    right: px(5.0),
                    top: px(2.5),
                    height: px(2.4),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(BRASS_HIGHLIGHT.with_alpha(0.85)),
            ));
            for x in [12.0_f32, 30.0] {
                barrel.spawn((
                    abs_node(px(x), px(0.0), px(3.0), percent(100.0)),
                    BackgroundColor(BRASS_SHADOW),
                ));
            }
        });
    // End caps.
    spawn_circle(parent, 79.2, 13.6, 12.0, BRASS_HIGHLIGHT);
    spawn_circle(parent, 93.8, 13.6, 12.0, BRASS_HIGHLIGHT);
}

// ---------------------------------------------------------------------------
// Handwheels
// ---------------------------------------------------------------------------

fn spawn_handwheels(parent: &mut ChildSpawnerCommands) {
    for &(x, y, diameter, phase) in HANDWHEELS {
        spawn_handwheel(parent, x, y, diameter, phase);
    }
}

fn spawn_handwheel(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    diameter: f32,
    phase_deg: f32,
) {
    // Dark valve stem hanging beneath the wheel.
    let stem_w = (diameter * 0.24).max(4.0);
    let stem_h = diameter * 0.95;
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(x),
            top: percent(y + stem_h * 0.5 / SCENE_H * 100.0),
            width: px(stem_w),
            height: px(stem_h),
            border_radius: BorderRadius::all(px(stem_w * 0.4)),
            ..default()
        },
        centered(stem_w, stem_h),
        BackgroundColor(IRON_DARK),
    ));

    let rim = (diameter * 0.15).max(1.6);
    let spoke_len = diameter * 0.8;
    let spoke_w = (diameter * 0.115).max(1.6);
    let hub = (diameter * 0.28).max(4.0);

    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(x),
                top: percent(y),
                width: px(diameter),
                height: px(diameter),
                border: UiRect::all(px(rim)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            centered(diameter, diameter),
            BackgroundColor(Color::NONE),
            BorderColor::all(WHEEL_RED),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.55),
                px(0.0),
                px(1.2),
                px(0.0),
                px(2.0),
            ),
        ))
        .with_children(|wheel| {
            for offset in [0.0_f32, 60.0, 120.0] {
                let angle = (phase_deg + offset).to_radians();
                wheel.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(50.0),
                        top: percent(50.0),
                        width: px(spoke_len),
                        height: px(spoke_w),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    UiTransform {
                        translation: Val2::px(-spoke_len * 0.5, -spoke_w * 0.5),
                        rotation: Rot2::radians(angle),
                        ..default()
                    },
                    BackgroundColor(WHEEL_RED),
                ));
            }
            wheel
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    width: percent(100.0),
                    height: percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|center| {
                    center.spawn((
                        Node {
                            width: px(hub),
                            height: px(hub),
                            border: UiRect::all(px(1.0)),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(WHEEL_RED_BRIGHT),
                        BorderColor::all(WHEEL_RED_DARK),
                    ));
                });
        });
}

// ---------------------------------------------------------------------------
// Floor and shovel plate
// ---------------------------------------------------------------------------

fn spawn_floor_and_plate(parent: &mut ChildSpawnerCommands, fonts: &Fonts) {
    // Steel cab floor.
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            bottom: px(0.0),
            width: percent(100.0),
            height: percent(6.4),
            border: UiRect {
                top: px(2.0),
                ..default()
            },
            ..default()
        },
        BackgroundColor(FLOOR_STEEL),
        BorderColor::all(FLOOR_HIGHLIGHT),
    ));
    for x in [28.5_f32, 52.0, 74.5] {
        spawn_vrule(
            parent,
            x,
            93.8,
            100.0,
            1.6,
            STEEL_PLATE_EDGE.with_alpha(0.7),
        );
    }
    spawn_rule(
        parent,
        0.0,
        100.0,
        97.0,
        1.4,
        STEEL_PLATE_EDGE.with_alpha(0.5),
    );
    for x in [18.0_f32, 36.0, 61.0, 82.0] {
        spawn_rivet(parent, x, 95.0, 4.6, FLOOR_HIGHLIGHT);
    }

    // Engraved shovel plate resting on the floor.
    parent
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            right: px(0.0),
            bottom: px(11.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    padding: UiRect {
                        left: px(10.0),
                        right: px(10.0),
                        top: px(3.0),
                        bottom: px(3.0),
                    },
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(2.0)),
                    ..default()
                },
                BackgroundColor(PLAQUE_BG),
                BorderColor::all(PLAQUE_EDGE),
                BoxShadow::new(
                    Color::srgba(0.0, 0.0, 0.0, 0.55),
                    px(0.0),
                    px(1.5),
                    px(0.0),
                    px(3.0),
                ),
            ))
            .with_children(|plate| {
                plate.spawn(hud_heading(
                    "+1 COAL - CLICK / SPACE",
                    fonts,
                    13.0,
                    BRASS,
                    HudText::ShovelHint,
                ));
            });
        });
}
