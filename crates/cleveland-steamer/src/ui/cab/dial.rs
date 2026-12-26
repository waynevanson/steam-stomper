//! Brass-cased dial face with tick marks and a needle the HUD drives.

use bevy::prelude::*;
use bevy::text::LetterSpacing;

use super::super::components::{GaugeKind, GaugePart, GaugeRole};
use super::super::resources::Fonts;
use super::super::style::*;
use super::units::centered;

#[derive(Clone, Copy)]
pub(super) enum DialMode {
    /// A live gauge driven by the HUD systems.
    Live(GaugeKind),
    /// A decorative dial with a fixed needle angle in degrees.
    Fixed(f32),
}

#[derive(Clone, Copy)]
pub(super) struct DialSpec {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) diameter: f32,
    pub(super) ticks: usize,
    pub(super) major_every: usize,
    pub(super) mode: DialMode,
    pub(super) label: Option<&'static str>,
}

pub(super) fn spawn_dial(parent: &mut ChildSpawnerCommands, fonts: &Fonts, spec: DialSpec) {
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
