//! Injector cylinder, left cab handrail, braces, and lower support posts.

use bevy::prelude::*;

use super::super::style::*;
use super::rods::{spawn_rod, spawn_vpipe};
use super::units::{centered, hilite, spawn_capsule, spawn_rivet};

pub(super) fn spawn_cylinders_and_rails(parent: &mut ChildSpawnerCommands) {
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
