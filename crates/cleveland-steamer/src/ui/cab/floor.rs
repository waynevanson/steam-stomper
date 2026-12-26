//! Steel cab floor and the engraved shovel plate.

use bevy::prelude::*;

use super::super::components::HudText;
use super::super::resources::Fonts;
use super::super::style::*;
use super::rods::{spawn_rule, spawn_vrule};
use super::units::spawn_rivet;

pub(super) fn spawn_floor_and_plate(parent: &mut ChildSpawnerCommands, fonts: &Fonts) {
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
