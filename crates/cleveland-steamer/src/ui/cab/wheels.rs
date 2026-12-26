//! Red spoked valve handwheels scattered across the backhead.

use bevy::prelude::*;
use bevy::ui::Val2;

use super::super::style::*;
use super::units::centered;
use super::SCENE_H;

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

pub(super) fn spawn_handwheels(parent: &mut ChildSpawnerCommands) {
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
