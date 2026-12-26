//! Firebox door: cast-iron plates, frame, live fire window, latches, levers.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{ActivateOnPress, Button};

use super::super::components::{FurnaceButton, FurnaceFlame, FurnaceGlow};
use super::super::style::*;
use super::rods::{spawn_hpipe, spawn_rod};
use super::units::{abs_node, centered, hilite, spawn_capsule, spawn_rivet};

pub(super) fn spawn_firebox_door(parent: &mut ChildSpawnerCommands, fire_texture: &Handle<Image>) {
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

            // Only the firebox entry is interactive; the surrounding cab is
            // scenery. The opening itself is the furnace button.
            let open_w = 84.0;
            let open_h = 100.0;
            frame
                .spawn((
                    Button,
                    ActivateOnPress,
                    Hovered::default(),
                    POINTER_CURSOR,
                    FurnaceButton,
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
                        rounded_node(
                            abs_node(px(0.0), px(0.0), percent(100.0), percent(100.0)),
                            BorderRadius::px(8.0, 8.0, 0.0, 0.0),
                        ),
                        ImageNode {
                            image: fire_texture.clone(),
                            image_mode: NodeImageMode::Stretch,
                            ..default()
                        },
                        FurnaceFlame,
                    ));
                    // A hint of shadow under the top lintel seats the fire.
                    opening.spawn((
                        rounded_node(
                            abs_node(px(0.0), px(0.0), percent(100.0), px(7.0)),
                            BorderRadius::px(8.0, 8.0, 0.0, 0.0),
                        ),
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

fn rounded_node(mut node: Node, radius: BorderRadius) -> Node {
    node.border_radius = radius;
    node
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
