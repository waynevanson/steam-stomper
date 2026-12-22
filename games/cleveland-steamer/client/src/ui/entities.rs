//! UI entity spawning: builds the screen hierarchy and the furnace/scene entities.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use bevy::ui::Display;
use bevy::ui_widgets::{ActivateOnPress, Button};

use crate::net::LEADERBOARD_ROWS;

use super::components::{
    Cloud, CoalToss, FurnaceButton, FurnaceFlame, FurnaceGlow, GamePage, GaugeKind, GaugePart,
    GaugeRole, HudText, LeaveLobbyButton, LobbyButton, LobbyField, LobbyPage, LobbyRow, LobbyText,
    LobbyVisibilityButton, NetStatusDot, OptionsAction, OptionsOverlay, SmokePuff, StationBarFill,
    TrackLayer, TrainRoot, Wheel,
};
use super::resources::{FireSimulation, Fonts};
use super::style::*;

#[derive(Clone, Copy)]
struct CoalTossSpec {
    delay: f32,
    start: Vec2,
    end: Vec2,
    arc: f32,
    spin: f32,
    size: f32,
}

const COAL_TOSSES: [CoalTossSpec; 3] = [
    CoalTossSpec {
        delay: 0.0,
        start: Vec2::new(9.0, 58.0),
        end: Vec2::new(48.0, 56.0),
        arc: 13.0,
        spin: -2.6,
        size: 56.0,
    },
    CoalTossSpec {
        delay: 0.09,
        start: Vec2::new(12.0, 51.0),
        end: Vec2::new(51.0, 58.0),
        arc: 16.0,
        spin: 2.2,
        size: 52.0,
    },
    CoalTossSpec {
        delay: 0.18,
        start: Vec2::new(6.0, 63.0),
        end: Vec2::new(47.0, 55.0),
        arc: 12.0,
        spin: -1.8,
        size: 52.0,
    },
];

pub(super) fn setup(
    mut commands: Commands,
    mut fonts: ResMut<Assets<Font>>,
    mut images: ResMut<Assets<Image>>,
) {
    commands.spawn(Camera2d);

    let fire = FireSimulation::new(&mut images);
    let fire_texture = fire.texture.clone();
    commands.insert_resource(fire);

    let fonts = Fonts {
        display: fonts.add(Font::from_bytes(
            include_bytes!("../../assets/fonts/Rye-Regular.ttf").to_vec(),
        )),
        heading: fonts.add(Font::from_bytes(
            include_bytes!("../../assets/fonts/Cinzel.ttf").to_vec(),
        )),
        body: fonts.add(Font::from_bytes(
            include_bytes!("../../assets/fonts/Spectral-Regular.ttf").to_vec(),
        )),
        bold: fonts.add(Font::from_bytes(
            include_bytes!("../../assets/fonts/Spectral-SemiBold.ttf").to_vec(),
        )),
        italic: fonts.add(Font::from_bytes(
            include_bytes!("../../assets/fonts/Spectral-Italic.ttf").to_vec(),
        )),
    };

    commands
        .spawn((
            Node {
                width: percent(100.0),
                height: percent(100.0),
                ..default()
            },
            BackgroundColor(BG),
        ))
        .with_children(|root| {
            // Faint gilt pinstripes, like Victorian wall covering.
            for index in 0..40 {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(index as f32 * 2.5),
                        top: px(0.0),
                        width: px(1.0),
                        height: percent(100.0),
                        ..default()
                    },
                    BackgroundColor(BRASS.with_alpha(0.055)),
                ));
            }

            root.spawn((
                Node {
                    width: percent(100.0),
                    height: percent(100.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(px(PAGE_PADDING)),
                    row_gap: px(PAGE_GAP),
                    ..default()
                },
                GamePage,
            ))
            .with_children(|page| {
                spawn_header(page, &fonts);
                spawn_scene(page, &fonts);
                spawn_stats(page, &fonts);
                spawn_furnace_panel(page, &fonts, &fire_texture);
                spawn_footer(page, &fonts);
            });

            spawn_lobby_page(root, &fonts);
            spawn_options_overlay(root, &fonts);
        });

    #[cfg(debug_assertions)]
    super::dev::spawn_panel(&mut commands, &fonts);
}

fn spawn_header(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn((
        Node {
            width: percent(100.0),
            padding: UiRect {
                left: px(9.0),
                right: px(9.0),
                top: px(4.0),
                bottom: px(4.0),
            },
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(3.0)),
            ..default()
        },
        paper_style(),
    ))
    .with_children(|bar| {
        bar.spawn(Node {
            width: percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: px(1.0),
            ..default()
        })
        .with_children(|stack| {
            stack
                .spawn(Node {
                    width: percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new("CLEVELAND STEAMER"),
                        TextFont {
                            font: fonts.display.clone().into(),
                            font_size: FontSize::Px(17.0),
                            ..default()
                        },
                        TextColor(INK),
                    ));
                    row.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: px(4.0),
                        ..default()
                    })
                    .with_children(|line| {
                        line.spawn(heading_label("CALLSIGN", fonts, MUTED, 7.5));
                        line.spawn(hud_text(
                            "ENGINEER",
                            &fonts.bold,
                            10.0,
                            GOLD,
                            HudText::Callsign,
                        ));
                    });
                });

            stack
                .spawn(Node {
                    width: percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new("EST. 1887  ·  GRAND TRUNK RAILWAY"),
                        TextFont {
                            font: fonts.body.clone().into(),
                            font_size: FontSize::Px(8.0),
                            ..default()
                        },
                        TextColor(MUTED),
                        LetterSpacing::Px(0.2),
                    ));
                    row.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: px(4.0),
                        ..default()
                    })
                    .with_children(|status| {
                        status.spawn((
                            Node {
                                width: px(6.0),
                                height: px(6.0),
                                border: UiRect::all(px(1.0)),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BackgroundColor(GOLD),
                            BorderColor::all(INK_DARK),
                            NetStatusDot,
                        ));
                        status.spawn(hud_heading(
                            "CONNECTING...",
                            fonts,
                            8.5,
                            GOLD,
                            HudText::NetStatus,
                        ));
                    });
                });
        });
    });
}

fn spawn_scene(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn((
        Node {
            width: percent(100.0),
            height: px(SCENE_HEIGHT),
            overflow: Overflow::clip(),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(2.0)),
            ..default()
        },
        BackgroundColor(SKY),
        BorderColor::all(CARD_INNER),
    ))
    .with_children(|scene| {
        scene.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                bottom: px(22.0),
                width: percent(100.0),
                height: px(22.0),
                ..default()
            },
            BackgroundColor(SKY_HORIZON),
        ));

        // Layered hills, kept low so the sun and clouds stay visible.
        scene.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(26.0),
                bottom: px(22.0),
                width: percent(64.0),
                height: px(30.0),
                border_radius: BorderRadius::all(px(100.0)),
                ..default()
            },
            BackgroundColor(HILL_FAR),
        ));
        scene.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(-8.0),
                bottom: px(20.0),
                width: percent(48.0),
                height: px(23.0),
                border_radius: BorderRadius::all(px(90.0)),
                ..default()
            },
            BackgroundColor(HILL_NEAR),
        ));
        scene.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(70.0),
                bottom: px(20.0),
                width: percent(48.0),
                height: px(22.0),
                border_radius: BorderRadius::all(px(90.0)),
                ..default()
            },
            BackgroundColor(HILL_NEAR),
        ));

        // Sun low on the horizon, drawn over the hills with an engraved ring.
        scene.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(27.0),
                top: px(5.0),
                width: px(34.0),
                height: px(34.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(SUN.with_alpha(0.55)),
        ));
        scene.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(32.0),
                top: px(10.0),
                width: px(24.0),
                height: px(24.0),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(SUN),
        ));

        // Slow parallax clouds.
        for (base_left, top, width, speed) in [
            (30.0, 8.0, 46.0, 5.0),
            (164.0, 15.0, 34.0, 3.5),
            (292.0, 7.0, 54.0, 6.0),
        ] {
            scene.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(base_left),
                    top: px(top),
                    width: px(width),
                    height: px(width * 0.36),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(STEAM.with_alpha(0.55)),
                Cloud { base_left, speed },
            ));
        }

        // Poster caption, like the imprint on a railway lithograph.
        scene
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(7.0),
                    top: px(6.0),
                    padding: UiRect {
                        left: px(6.0),
                        right: px(6.0),
                        top: px(2.0),
                        bottom: px(2.0),
                    },
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(1.0)),
                    ..default()
                },
                BackgroundColor(BG.with_alpha(0.88)),
                BorderColor::all(BRASS_DEEP),
            ))
            .with_children(|plate| {
                plate.spawn((
                    Text::new("CLEVELAND & STEAMER"),
                    TextFont {
                        font: fonts.heading.clone().into(),
                        font_size: FontSize::Px(8.0),
                        weight: FontWeight::BOLD,
                        ..default()
                    },
                    TextColor(BRASS),
                    LetterSpacing::Px(0.4),
                ));
            });

        // Track: a repeated strip moved left by distance travelled.

        // Track: a repeated strip moved left by distance travelled.
        let track_width = STRIP_WIDTH * 2.0;
        scene
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    bottom: px(0.0),
                    width: px(track_width),
                    height: px(30.0),
                    ..default()
                },
                UiTransform::default(),
                TrackLayer,
            ))
            .with_children(|layer| {
                layer.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        bottom: px(0.0),
                        width: px(track_width),
                        height: px(30.0),
                        ..default()
                    },
                    BackgroundColor(TRACK_BASE),
                ));
                layer.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        top: px(8.0),
                        width: px(track_width),
                        height: px(3.0),
                        ..default()
                    },
                    BackgroundColor(TRACK_RAIL),
                ));
                for index in 0..SLEEPERS_PER_STRIP * 2 {
                    layer.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(index as f32 * SLEEPER_SPACING),
                            top: px(12.0),
                            width: px(20.0),
                            height: px(8.0),
                            border_radius: BorderRadius::all(px(2.0)),
                            ..default()
                        },
                        BackgroundColor(SLEEPER),
                    ));
                }
            });

        // The engine itself. Children are placed relative to the train root.
        // The root is scaled down to suit the compact mobile scene strip.
        scene
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(17.0),
                    bottom: px(-3.9),
                    width: px(300.0),
                    height: px(96.0),
                    ..default()
                },
                UiTransform {
                    scale: Vec2::splat(0.46),
                    ..default()
                },
                TrainRoot,
            ))
            .with_children(|train| {
                for x in [40.0, 104.0, 208.0] {
                    train
                        .spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(x),
                                bottom: px(0.0),
                                width: px(32.0),
                                height: px(32.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(px(3.0)),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BackgroundColor(OUTLINE),
                            BorderColor::all(TRAIN_METAL),
                            UiTransform::default(),
                            Wheel,
                        ))
                        .with_children(|wheel| {
                            wheel.spawn((
                                Node {
                                    width: px(4.0),
                                    height: px(20.0),
                                    border_radius: BorderRadius::all(px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(TRAIN_METAL),
                            ));
                        });
                }

                // Coupling rod across the wheels.
                train.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(50.0),
                        bottom: px(13.0),
                        width: px(198.0),
                        height: px(5.0),
                        border_radius: BorderRadius::all(px(2.0)),
                        ..default()
                    },
                    BackgroundColor(TRAIN_METAL),
                ));

                // Engine body and cab.
                train.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(34.0),
                        bottom: px(24.0),
                        width: px(192.0),
                        height: px(30.0),
                        border: UiRect::all(px(2.0)),
                        border_radius: BorderRadius::all(px(8.0)),
                        ..default()
                    },
                    BackgroundColor(TRAIN_DARK),
                    BorderColor::all(OUTLINE),
                ));
                train.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        bottom: px(24.0),
                        width: px(66.0),
                        height: px(64.0),
                        border: UiRect::all(px(2.0)),
                        border_radius: BorderRadius::all(px(8.0)),
                        ..default()
                    },
                    BackgroundColor(TRAIN_DARK),
                    BorderColor::all(OUTLINE),
                ));
                train.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(14.0),
                        bottom: px(56.0),
                        width: px(36.0),
                        height: px(20.0),
                        border_radius: BorderRadius::all(px(4.0)),
                        ..default()
                    },
                    BackgroundColor(BRASS),
                ));

                // Boiler and bands, drawn over the dark engine body.
                train.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(122.0),
                        bottom: px(30.0),
                        width: px(118.0),
                        height: px(38.0),
                        border: UiRect::all(px(2.0)),
                        border_radius: BorderRadius::all(px(18.0)),
                        ..default()
                    },
                    BackgroundColor(TRAIN_RED),
                    BorderColor::all(OUTLINE),
                ));
                for x in [146.0, 178.0, 210.0] {
                    train.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(x),
                            bottom: px(31.0),
                            width: px(5.0),
                            height: px(36.0),
                            ..default()
                        },
                        BackgroundColor(BRASS.with_alpha(0.85)),
                    ));
                }

                // Smokestack, dome, and headlight.
                train.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(190.0),
                        bottom: px(54.0),
                        width: px(20.0),
                        height: px(24.0),
                        border_radius: BorderRadius::all(px(3.0)),
                        ..default()
                    },
                    BackgroundColor(OUTLINE),
                ));
                train.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(184.0),
                        bottom: px(76.0),
                        width: px(32.0),
                        height: px(7.0),
                        border_radius: BorderRadius::all(px(3.0)),
                        ..default()
                    },
                    BackgroundColor(OUTLINE),
                ));
                train.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(162.0),
                        bottom: px(64.0),
                        width: px(18.0),
                        height: px(14.0),
                        border_radius: BorderRadius::all(px(8.0)),
                        ..default()
                    },
                    BackgroundColor(BRASS),
                ));
                train.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(234.0),
                        bottom: px(40.0),
                        width: px(14.0),
                        height: px(14.0),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(BRASS),
                ));

                // Smoke puffs, hidden until the fire is burning.
                for index in 0..7 {
                    train.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(194.0),
                            bottom: px(78.0),
                            width: px(16.0),
                            height: px(16.0),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(STEAM.with_alpha(0.0)),
                        UiTransform::default(),
                        SmokePuff {
                            phase: index as f32 / 7.0,
                        },
                    ));
                }
            });
    });
}

fn spawn_stats(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn((card_node(), paper_style()))
        .with_children(|card| {
            card.spawn(Node {
                width: percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(8.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(0.0),
                    ..default()
                })
                .with_children(|col| {
                    col.spawn(heading_label("DISTANCE", fonts, MUTED, 8.5));
                    col.spawn(hud_text("0 m", &fonts.bold, 20.0, INK, HudText::Distance));
                });

                row.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: px(12.0),
                    ..default()
                })
                .with_children(|stats| {
                    stats
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::End,
                            row_gap: px(0.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn(heading_label("SPEED", fonts, MUTED, 8.5));
                            col.spawn(hud_text("0.0 m/s", &fonts.bold, 12.5, INK, HudText::Speed));
                        });
                    stats
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::End,
                            row_gap: px(0.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn(heading_label("FARE", fonts, MUTED, 8.5));
                            col.spawn(hud_text("0", &fonts.bold, 12.5, GOLD, HudText::Fare));
                        });
                });
            });

            card.spawn(Node {
                width: percent(100.0),
                align_items: AlignItems::Center,
                column_gap: px(6.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn(hud_heading(
                    "NEXT - STATION 1 IN 1,000 m",
                    fonts,
                    8.0,
                    MUTED,
                    HudText::Station,
                ));
                row.spawn((
                    Node {
                        flex_grow: 1.0,
                        min_width: px(30.0),
                        height: px(6.0),
                        border: UiRect::all(px(1.0)),
                        border_radius: BorderRadius::all(px(1.0)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(PANEL_DIM),
                    BorderColor::all(CARD_INNER),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        Node {
                            width: percent(0.0),
                            height: percent(100.0),
                            ..default()
                        },
                        BackgroundColor(GOLD),
                        StationBarFill,
                    ));
                });
            });
        });
}

fn spawn_furnace_panel(
    root: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    fire_texture: &Handle<Image>,
) {
    root.spawn((
        Node {
            width: percent(100.0),
            flex_grow: 1.0,
            min_height: px(0.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(8.0)),
            row_gap: px(3.0),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(5.0)),
            ..default()
        },
        paper_style(),
    ))
    .with_children(|card| {
        spawn_ornament_rule(card, CARD_INNER);

        card.spawn((
            Button,
            ActivateOnPress,
            Hovered::default(),
            POINTER_CURSOR,
            FurnaceButton,
            Node {
                width: percent(100.0),
                flex_grow: 1.0,
                min_height: px(96.0),
                border: UiRect::all(px(3.0)),
                border_radius: BorderRadius::px(14.0, 14.0, 4.0, 4.0),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(FURNACE_BRICK),
            BorderColor::all(INK_DARK),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.35),
                px(0.0),
                px(2.0),
                px(0.0),
                px(5.0),
            ),
            UiTransform::default(),
        ))
        .with_children(|button| spawn_furnace(button, fonts, fire_texture));

        card.spawn(Node {
            width: percent(100.0),
            min_height: px(30.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                hud_heading(
                    "SHOVEL COAL TO LIGHT THE FIRE (SPACE)",
                    fonts,
                    20.0,
                    MUTED,
                    HudText::Feedback,
                ),
                TextLayout::new(Justify::Center, LineBreak::WordBoundary),
            ));
        });

        card.spawn(Node {
            width: percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(4.0),
            padding: UiRect {
                top: px(4.0),
                bottom: px(1.0),
                ..default()
            },
            ..default()
        })
        .with_children(|row| {
            spawn_coal_gauge(row, fonts);
            spawn_heat_gauge(row, fonts);
            spawn_pressure_gauge(row, fonts);
        });

        card.spawn(Node {
            width: percent(100.0),
            min_height: px(24.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new("Dead fire - shovel coal!"),
                TextFont {
                    font: fonts.italic.clone().into(),
                    font_size: FontSize::Px(21.0),
                    ..default()
                },
                TextColor(RED),
                HudText::Burn,
            ));
        });

        card.spawn(Node {
            width: percent(100.0),
            min_height: px(24.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new("Keep the fire even."),
                TextFont {
                    font: fonts.italic.clone().into(),
                    font_size: FontSize::Px(21.0),
                    ..default()
                },
                TextColor(MUTED),
                HudText::Toast,
            ));
        });
    });
}

fn spawn_heat_gauge(parent: &mut ChildSpawnerCommands, fonts: &Fonts) {
    parent
        .spawn(Node {
            width: px(106.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(2.0),
            ..default()
        })
        .with_children(|col| {
            col.spawn(heading_label("HEAT", fonts, MUTED, 18.0));
            col.spawn(Node {
                width: px(30.0),
                height: px(92.0),
                ..default()
            })
            .with_children(|holder| {
                // Scale ticks beside the tube.
                holder
                    .spawn(Node {
                        position_type: PositionType::Absolute,
                        right: px(1.0),
                        top: px(6.0),
                        width: px(8.0),
                        height: px(56.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::End,
                        ..default()
                    })
                    .with_children(|ticks| {
                        for index in 0..5 {
                            let major = index == 0 || index == 4;
                            ticks.spawn((
                                Node {
                                    width: px(if major { 7.0 } else { 4.0 }),
                                    height: px(1.0),
                                    ..default()
                                },
                                BackgroundColor(CARD_INNER),
                            ));
                        }
                    });

                // Glass tube with a mercury column rising from the bulb.
                holder
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(5.0),
                            top: px(2.0),
                            width: px(14.0),
                            height: px(80.0),
                            border: UiRect::all(px(2.0)),
                            border_radius: BorderRadius::MAX,
                            overflow: Overflow::clip(),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::FlexEnd,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(GAUGE_TRACK),
                        BorderColor::all(CARD_BORDER),
                    ))
                    .with_children(|tube| {
                        tube.spawn((
                            Node {
                                width: percent(100.0),
                                height: percent(0.0),
                                ..default()
                            },
                            BackgroundColor(GAUGE_HEAT),
                            UiTransform::default(),
                            GaugePart {
                                kind: GaugeKind::Heat,
                                role: GaugeRole::ThermometerFill,
                            },
                        ));
                    });

                holder.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(1.0),
                        bottom: px(0.0),
                        width: px(22.0),
                        height: px(22.0),
                        border: UiRect::all(px(2.0)),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(GAUGE_HEAT),
                    BorderColor::all(CARD_BORDER),
                    UiTransform::default(),
                    GaugePart {
                        kind: GaugeKind::Heat,
                        role: GaugeRole::ThermometerBulb,
                    },
                ));
            });
            col.spawn(hud_text(
                "0/1000°C",
                &fonts.bold,
                19.0,
                INK,
                HudText::GaugeValue(GaugeKind::Heat),
            ));
        });
}

fn spawn_pressure_gauge(parent: &mut ChildSpawnerCommands, fonts: &Fonts) {
    parent
        .spawn(Node {
            width: px(112.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(2.0),
            ..default()
        })
        .with_children(|col| {
            col.spawn(heading_label("PRESSURE", fonts, MUTED, 18.0));
            col.spawn((
                Node {
                    width: px(92.0),
                    height: px(92.0),
                    border: UiRect::all(px(5.0)),
                    border_radius: BorderRadius::MAX,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(PANEL_LIGHT),
                BorderColor::all(BRASS_DEEP),
                BoxShadow::new(
                    Color::srgba(0.02, 0.015, 0.01, 0.35),
                    px(0.0),
                    px(2.0),
                    px(0.0),
                    px(4.0),
                ),
            ))
            .with_children(|dial| {
                dial.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(3.0),
                        top: px(3.0),
                        right: px(3.0),
                        bottom: px(3.0),
                        border: UiRect::all(px(1.0)),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BorderColor::all(CARD_INNER.with_alpha(0.5)),
                ));

                // Radial ticks around the upper arc.
                for index in 0..=10 {
                    let fraction = index as f32 / 10.0;
                    let angle_deg = PRESSURE_START_DEG + PRESSURE_SWEEP_DEG * fraction;
                    let major = index % 2 == 0;
                    dial.spawn((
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
                                width: px(if major { 2.0 } else { 1.0 }),
                                height: px(if major { 8.0 } else { 5.0 }),
                                margin: UiRect {
                                    top: px(7.0),
                                    ..default()
                                },
                                ..default()
                            },
                            BackgroundColor(if major { INK } else { MUTED.with_alpha(0.65) }),
                        ));
                    });
                }

                // Needle pivot: the full-size wrapper rotates about the dial centre.
                dial.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(6.0),
                        top: px(6.0),
                        right: px(6.0),
                        bottom: px(6.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::FlexStart,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    UiTransform::default(),
                    GaugePart {
                        kind: GaugeKind::Pressure,
                        role: GaugeRole::PressureNeedle,
                    },
                ))
                .with_children(|pivot| {
                    pivot.spawn((
                        Node {
                            width: px(3.0),
                            height: percent(54.0),
                            margin: UiRect {
                                top: px(2.0),
                                ..default()
                            },
                            border_radius: BorderRadius::all(px(2.0)),
                            ..default()
                        },
                        BackgroundColor(GAUGE_PRESSURE),
                        UiTransform::default(),
                        GaugePart {
                            kind: GaugeKind::Pressure,
                            role: GaugeRole::PressureNeedleInk,
                        },
                    ));
                });

                // Brass centre hub over the needle.
                dial.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    width: percent(100.0),
                    height: percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|hub| {
                    hub.spawn((
                        Node {
                            width: px(13.0),
                            height: px(13.0),
                            border: UiRect::all(px(2.0)),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(BRASS),
                        BorderColor::all(INK_DARK),
                    ));
                });
            });
            col.spawn(hud_text(
                "0/175 psi",
                &fonts.bold,
                19.0,
                INK,
                HudText::GaugeValue(GaugeKind::Pressure),
            ));
        });
}

fn spawn_coal_gauge(parent: &mut ChildSpawnerCommands, fonts: &Fonts) {
    parent
        .spawn(Node {
            width: px(144.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            row_gap: px(2.0),
            ..default()
        })
        .with_children(|col| {
            col.spawn(Node {
                width: percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(4.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn(heading_label("COAL", fonts, MUTED, 18.0));
                row.spawn(hud_text(
                    "+0.5 coal",
                    &fonts.bold,
                    18.0,
                    INK,
                    HudText::PerShovel,
                ));
            });

            // Vertical coal sight glass, rising from the bottom.
            col.spawn(Node {
                width: percent(100.0),
                height: px(92.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(6.0),
                ..default()
            })
            .with_children(|body| {
                body.spawn((
                    Node {
                        width: px(58.0),
                        height: percent(100.0),
                        border: UiRect::all(px(2.0)),
                        border_radius: BorderRadius::all(px(8.0)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(GAUGE_TRACK),
                    BorderColor::all(CARD_BORDER),
                ))
                .with_children(|track| {
                    track.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0.0),
                            bottom: px(0.0),
                            width: percent(100.0),
                            height: percent(0.0),
                            ..default()
                        },
                        BackgroundColor(GAUGE_COAL),
                        UiTransform::default(),
                        GaugePart {
                            kind: GaugeKind::Coal,
                            role: GaugeRole::BarFill,
                        },
                    ));
                    for mark in [25.0_f32, 50.0, 75.0] {
                        track.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(0.0),
                                bottom: percent(mark),
                                width: percent(100.0),
                                height: px(1.0),
                                ..default()
                            },
                            BackgroundColor(PANEL_LIGHT.with_alpha(0.18)),
                        ));
                    }
                    track.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0.0),
                            bottom: percent(0.0),
                            width: percent(100.0),
                            height: px(2.0),
                            ..default()
                        },
                        BackgroundColor(GAUGE_NEEDLE),
                        UiTransform::default(),
                        GaugePart {
                            kind: GaugeKind::Coal,
                            role: GaugeRole::BarNeedle,
                        },
                    ));
                });

                body.spawn(Node {
                    height: px(68.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::FlexStart,
                    ..default()
                })
                .with_children(|ticks| {
                    for index in 0..5 {
                        let major = index == 0 || index == 4;
                        ticks.spawn((
                            Node {
                                width: px(if major { 9.0 } else { 5.0 }),
                                height: px(1.0),
                                ..default()
                            },
                            BackgroundColor(CARD_INNER),
                        ));
                    }
                });
            });

            col.spawn(Node {
                width: percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn(hud_text(
                    "0.0/12",
                    &fonts.bold,
                    20.0,
                    INK,
                    HudText::GaugeValue(GaugeKind::Coal),
                ));
            });
        });
}
fn spawn_menu_button(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    label: &str,
    action: OptionsAction,
) {
    parent
        .spawn((
            Button,
            ActivateOnPress,
            Hovered::default(),
            POINTER_CURSOR,
            action,
            Node {
                height: px(22.0),
                padding: UiRect {
                    left: px(8.0),
                    right: px(8.0),
                    top: px(0.0),
                    bottom: px(0.0),
                },
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(2.0)),
                ..default()
            },
            BackgroundColor(PANEL_DIM),
            BorderColor::all(CARD_BORDER),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font: fonts.heading.clone().into(),
                    font_size: FontSize::Px(9.0),
                    weight: FontWeight::BOLD,
                    ..default()
                },
                TextColor(EMBER),
                LetterSpacing::Px(0.6),
            ));
        });
}

fn spawn_options_overlay(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn((
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            left: px(0.0),
            top: px(0.0),
            width: percent(100.0),
            height: percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(px(12.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.035, 0.025, 0.72)),
        GlobalZIndex(50),
        OptionsOverlay,
    ))
    .with_children(|overlay| {
        overlay
            .spawn((
                Node {
                    width: percent(100.0),
                    max_width: px(420.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(px(10.0)),
                    row_gap: px(5.0),
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(4.0)),
                    ..default()
                },
                paper_style(),
            ))
            .with_children(|card| {
                card.spawn(Node {
                    width: percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(heading_label("OPTIONS", fonts, EMBER, 15.0));
                    spawn_menu_button(row, fonts, "CLOSE", OptionsAction::Close);
                });

                spawn_ornament_rule(card, CARD_INNER);

                card.spawn(heading_label("LOBBY", fonts, MUTED, 9.5));
                card.spawn((
                    Text::new("Connecting to the depot..."),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(11.0),
                        ..default()
                    },
                    TextColor(MUTED),
                    HudText::BoardSummary,
                ));
                card.spawn((
                    Text::new("You: 0 m (local)"),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(11.0),
                        ..default()
                    },
                    TextColor(GOLD),
                    HudText::LeaderSelf,
                ));
                card.spawn((
                    Button,
                    ActivateOnPress,
                    Hovered::default(),
                    POINTER_CURSOR,
                    LobbyButton::Leave,
                    LeaveLobbyButton,
                    Node {
                        display: Display::None,
                        width: percent(100.0),
                        height: px(32.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(px(1.0)),
                        border_radius: BorderRadius::all(px(2.0)),
                        ..default()
                    },
                    BackgroundColor(PANEL_DIM),
                    BorderColor::all(CARD_BORDER),
                ))
                .with_children(|button| {
                    button.spawn((
                        Text::new("LEAVE LOBBY"),
                        TextFont {
                            font: fonts.heading.clone().into(),
                            font_size: FontSize::Px(10.0),
                            weight: FontWeight::BOLD,
                            ..default()
                        },
                        TextColor(EMBER),
                        LetterSpacing::Px(0.7),
                    ));
                });

                spawn_ornament_rule(card, CARD_INNER);

                card.spawn(heading_label("CREW BOARD", fonts, EMBER, 11.0));
                card.spawn(Node {
                    width: percent(100.0),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(2.0),
                    ..default()
                })
                .with_children(|grid| {
                    for index in 0..LEADERBOARD_ROWS {
                        grid.spawn((
                            Node {
                                width: percent(50.0),
                                min_height: px(16.0),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                column_gap: px(5.0),
                                padding: UiRect {
                                    left: px(0.0),
                                    right: px(8.0),
                                    top: px(0.0),
                                    bottom: px(0.0),
                                },
                                border: UiRect {
                                    left: px(0.0),
                                    right: px(0.0),
                                    top: px(0.0),
                                    bottom: px(1.0),
                                },
                                ..default()
                            },
                            BorderColor::all(PAPER_EDGE.with_alpha(0.55)),
                        ))
                        .with_children(|cell| {
                            cell.spawn(hud_text(
                                format!("{}. -", index + 1),
                                &fonts.bold,
                                10.0,
                                DIM,
                                HudText::LeaderName(index),
                            ));
                            cell.spawn(hud_text(
                                "",
                                &fonts.body,
                                9.5,
                                DIM,
                                HudText::LeaderDistance(index),
                            ));
                        });
                    }
                });

                card.spawn((
                    Text::new("Press ESC or CLOSE to return to the engine."),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(9.0),
                        ..default()
                    },
                    TextColor(DIM),
                ));
            });
    });
}
fn spawn_furnace(button: &mut ChildSpawnerCommands, fonts: &Fonts, fire_texture: &Handle<Image>) {
    // Brick courses and staggered joints across the furnace body. Percent
    // positions let the brickwork stretch with the tall mobile furnace.
    for row in 0..9 {
        let top = 9.0 + row as f32 * 10.0;
        button.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: percent(top),
                width: percent(100.0),
                height: px(2.0),
                ..default()
            },
            BackgroundColor(FURNACE_MORTAR),
        ));
        for (index, x) in [7.0_f32, 25.0, 41.0, 59.0, 75.0, 93.0]
            .into_iter()
            .enumerate()
        {
            if (index + row) % 2 != 0 {
                continue;
            }
            button.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(x),
                    top: percent(top + 1.2),
                    width: px(2.0),
                    height: percent(7.5),
                    ..default()
                },
                BackgroundColor(FURNACE_MORTAR),
            ));
        }
    }

    // Cast-iron lintel and base with rivets.
    button.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            top: px(0.0),
            width: percent(100.0),
            height: px(16.0),
            ..default()
        },
        BackgroundColor(FURNACE_IRON),
    ));
    for index in 0..9 {
        button.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(5.0 + index as f32 * 11.25),
                top: px(5.0),
                width: px(6.0),
                height: px(6.0),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(BRASS),
        ));
    }
    button.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            bottom: px(0.0),
            width: percent(100.0),
            height: px(10.0),
            ..default()
        },
        BackgroundColor(FURNACE_IRON),
    ));

    // Arched firebox opening fills the space between lintel and nameplate.
    button
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            right: px(0.0),
            top: px(36.0),
            bottom: px(34.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|wrap| {
            wrap.spawn((
                Node {
                    width: percent(78.0),
                    height: percent(100.0),
                    border: UiRect::all(px(4.0)),
                    border_radius: BorderRadius::px(120.0, 120.0, 12.0, 12.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(FIREBOX_DARK),
                BorderColor::all(INK_DARK),
            ))
            .with_children(|firebox| {
                firebox.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(8.0),
                        top: percent(12.0),
                        width: percent(84.0),
                        height: percent(82.0),
                        border_radius: BorderRadius::MAX_ELLIPTICAL,
                        ..default()
                    },
                    BackgroundColor(EMBER.with_alpha(0.08)),
                    FurnaceGlow,
                ));

                // The live fluid field is rendered straight into this image,
                // from the bottom coal bed up into the firebox arch.
                firebox.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        top: px(0.0),
                        width: percent(100.0),
                        height: percent(100.0),
                        ..default()
                    },
                    ImageNode {
                        image: fire_texture.clone(),
                        image_mode: NodeImageMode::Stretch,
                        ..default()
                    },
                    FurnaceFlame,
                ));

                // (left %, width %, height %, bottom %)
                const LUMPS: [(f32, f32, f32, f32); 8] = [
                    (4.0, 8.0, 6.0, 12.0),
                    (14.0, 9.0, 5.5, 13.5),
                    (25.0, 7.0, 6.0, 11.5),
                    (34.0, 9.0, 5.5, 14.0),
                    (45.0, 8.0, 6.0, 12.0),
                    (56.0, 9.0, 5.5, 13.0),
                    (67.0, 7.0, 6.0, 12.5),
                    (78.0, 8.0, 5.5, 13.5),
                ];
                for (left, width, height, bottom) in LUMPS {
                    firebox.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(left),
                            bottom: percent(bottom),
                            width: percent(width),
                            height: percent(height),
                            border_radius: BorderRadius::px(9.0, 7.0, 9.0, 7.0),
                            ..default()
                        },
                        BackgroundColor(COAL_LUMP),
                    ));
                }

                firebox.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        bottom: px(0.0),
                        width: percent(100.0),
                        height: px(10.0),
                        border_radius: BorderRadius::px(4.0, 4.0, 0.0, 0.0),
                        ..default()
                    },
                    BackgroundColor(OUTLINE),
                ));
            });
        });

    // Nameplate under the firebox.
    button
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            bottom: px(11.0),
            width: percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    padding: UiRect {
                        left: px(9.0),
                        right: px(9.0),
                        top: px(2.0),
                        bottom: px(2.0),
                    },
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(2.0)),
                    ..default()
                },
                BackgroundColor(INK_DARK.with_alpha(0.92)),
                BorderColor::all(BRASS_DEEP),
            ))
            .with_children(|plate| {
                plate.spawn(hud_heading(
                    "+0.5 COAL - CLICK / SPACE",
                    fonts,
                    22.0,
                    BRASS,
                    HudText::ShovelHint,
                ));
            });
        });

    // Coal chunks thrown into the firebox when the furnace is clicked.
    for spec in COAL_TOSSES {
        button.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(spec.start.x),
                top: percent(spec.start.y),
                width: px(spec.size),
                height: px(spec.size * 0.8),
                border: UiRect::all(px(2.0)),
                border_radius: BorderRadius::px(
                    spec.size * 0.36,
                    spec.size * 0.22,
                    spec.size * 0.36,
                    spec.size * 0.22,
                ),
                ..default()
            },
            BackgroundColor(COAL_LUMP),
            BorderColor::all(COAL_EDGE),
            UiTransform {
                scale: Vec2::ZERO,
                ..default()
            },
            CoalToss {
                delay: spec.delay,
                start: spec.start,
                end: spec.end,
                arc: spec.arc,
                spin: spec.spin,
            },
        ));
    }
}
fn spawn_footer(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn(Node {
        width: percent(100.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        padding: UiRect {
            left: px(4.0),
            right: px(4.0),
            top: px(1.0),
            bottom: px(0.0),
        },
        ..default()
    })
    .with_children(|row| {
        row.spawn((
            Text::new("SPACE shovel   ·   ESC quit"),
            TextFont {
                font: fonts.heading.clone().into(),
                font_size: FontSize::Px(9.5),
                weight: FontWeight::SEMIBOLD,
                ..default()
            },
            TextColor(FOOTER_DIM),
            LetterSpacing::Px(0.4),
        ));
        spawn_menu_button(row, fonts, "OPTIONS", OptionsAction::Open);
    });
}
fn spawn_ornament_rule(parent: &mut ChildSpawnerCommands, color: Color) {
    parent
        .spawn(Node {
            width: percent(100.0),
            height: px(6.0),
            align_items: AlignItems::Center,
            column_gap: px(5.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    height: px(1.0),
                    ..default()
                },
                BackgroundColor(color),
            ));
            row.spawn((
                Node {
                    width: px(4.0),
                    height: px(4.0),
                    ..default()
                },
                BackgroundColor(color),
                UiTransform {
                    rotation: Rot2::radians(std::f32::consts::FRAC_PI_4),
                    ..default()
                },
            ));
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    height: px(1.0),
                    ..default()
                },
                BackgroundColor(color),
            ));
        });
}

fn spawn_lobby_page(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn((
        Node {
            display: Display::None,
            width: percent(100.0),
            height: percent(100.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(PAGE_PADDING)),
            row_gap: px(PAGE_GAP),
            ..default()
        },
        LobbyPage,
    ))
    .with_children(|page| {
        spawn_header(page, fonts);
        page.spawn(Node {
            width: percent(100.0),
            flex_grow: 1.0,
            min_height: px(0.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|body| {
            body.spawn((
                Node {
                    width: percent(100.0),
                    max_width: px(430.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(px(9.0)),
                    row_gap: px(4.0),
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(4.0)),
                    ..default()
                },
                paper_style(),
            ))
            .with_children(|card| {
                card.spawn(Node {
                    width: percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(heading_label("THE DEPOT", fonts, EMBER, 14.5));
                    row.spawn((
                        Text::new("Pick a train or start your own"),
                        TextFont {
                            font: fonts.italic.clone().into(),
                            font_size: FontSize::Px(10.0),
                            ..default()
                        },
                        TextColor(MUTED),
                    ));
                });

                card.spawn((
                    Text::new("Choose a public game or create your own."),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(10.5),
                        ..default()
                    },
                    TextColor(MUTED),
                    LobbyText::Status,
                ));

                spawn_ornament_rule(card, CARD_INNER);

                card.spawn(heading_label("NEW GAME", fonts, MUTED, 10.0));
                card.spawn(Node {
                    width: percent(100.0),
                    ..default()
                })
                .with_children(|row| {
                    spawn_lobby_field(row, fonts, LobbyField::Name, "LOBBY NAME (OPTIONAL)");
                });
                card.spawn(Node {
                    width: percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(5.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: px(4.0),
                        ..default()
                    })
                    .with_children(|toggles| {
                        spawn_visibility_button(toggles, fonts, "PUBLIC", true);
                        spawn_visibility_button(toggles, fonts, "PRIVATE", false);
                    });
                    spawn_lobby_button(row, fonts, "CREATE NEW GAME", LobbyButton::Create);
                });
                card.spawn((
                    Text::new(
                        "Public games are listed in the depot. Private games are joined by code.",
                    ),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(9.5),
                        ..default()
                    },
                    TextColor(DIM),
                ));

                card.spawn(heading_label("JOIN EXISTING", fonts, MUTED, 10.0));
                card.spawn(Node {
                    width: percent(100.0),
                    column_gap: px(5.0),
                    ..default()
                })
                .with_children(|row| {
                    spawn_lobby_field(row, fonts, LobbyField::Code, "JOIN CODE");
                    spawn_lobby_button(row, fonts, "JOIN BY CODE", LobbyButton::JoinCode);
                });

                spawn_ornament_rule(card, CARD_INNER);

                card.spawn(heading_label(
                    "PUBLIC GAMES - CLICK TO JOIN",
                    fonts,
                    MUTED,
                    10.0,
                ));
                card.spawn((
                    Text::new("No public trains are boarding yet - start the first game."),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(10.0),
                        ..default()
                    },
                    TextColor(MUTED),
                    LobbyText::BoardEmpty,
                ));
                for index in 0..super::MAX_LOBBY_ROWS {
                    card.spawn((
                        Button,
                        ActivateOnPress,
                        Hovered::default(),
                        POINTER_CURSOR,
                        LobbyButton::JoinRow(index),
                        LobbyRow(index),
                        Node {
                            display: Display::None,
                            width: percent(100.0),
                            height: px(34.0),
                            padding: UiRect {
                                left: px(8.0),
                                right: px(8.0),
                                top: px(0.0),
                                bottom: px(0.0),
                            },
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: px(6.0),
                            border: UiRect::all(px(1.0)),
                            border_radius: BorderRadius::all(px(2.0)),
                            ..default()
                        },
                        BackgroundColor(PANEL_LIGHT),
                        BorderColor::all(CARD_INNER),
                    ))
                    .with_children(|row| {
                        row.spawn((
                            Text::new(""),
                            TextFont {
                                font: fonts.bold.clone().into(),
                                font_size: FontSize::Px(11.5),
                                ..default()
                            },
                            TextColor(INK),
                            LobbyText::RowName(index),
                        ));
                        row.spawn((
                            Text::new(""),
                            TextFont {
                                font: fonts.body.clone().into(),
                                font_size: FontSize::Px(10.0),
                                ..default()
                            },
                            TextColor(MUTED),
                            LobbyText::RowMeta(index),
                        ));
                    });
                }

                card.spawn((
                    Text::new("Click a field and type to enter a name or code."),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(9.5),
                        ..default()
                    },
                    TextColor(DIM),
                ));
            });
        });
        spawn_lobby_footer(page, fonts);
    });
}

fn spawn_lobby_field(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    field: LobbyField,
    placeholder: &str,
) {
    parent
        .spawn((
            Button,
            ActivateOnPress,
            Hovered::default(),
            TEXT_CURSOR,
            LobbyButton::Focus(field),
            Node {
                flex_grow: 1.0,
                height: px(36.0),
                padding: UiRect {
                    left: px(8.0),
                    right: px(8.0),
                    ..default()
                },
                align_items: AlignItems::Center,
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(2.0)),
                ..default()
            },
            BackgroundColor(PANEL_LIGHT),
            BorderColor::all(CARD_INNER),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(placeholder),
                TextFont {
                    font: fonts.bold.clone().into(),
                    font_size: FontSize::Px(11.5),
                    ..default()
                },
                TextColor(DIM),
                LetterSpacing::Px(0.2),
                LobbyText::Input(field),
            ));
        });
}

fn spawn_visibility_button(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    label: &str,
    is_public: bool,
) {
    parent
        .spawn((
            Button,
            ActivateOnPress,
            Hovered::default(),
            POINTER_CURSOR,
            LobbyButton::Visibility(is_public),
            LobbyVisibilityButton(is_public),
            Node {
                height: px(36.0),
                padding: UiRect {
                    left: px(8.0),
                    right: px(8.0),
                    ..default()
                },
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(2.0)),
                ..default()
            },
            BackgroundColor(if is_public { PANEL_LIGHT } else { PANEL_DIM }),
            BorderColor::all(if is_public { CARD_BORDER } else { CARD_INNER }),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font: fonts.heading.clone().into(),
                    font_size: FontSize::Px(10.5),
                    weight: FontWeight::BOLD,
                    ..default()
                },
                TextColor(if is_public { EMBER } else { MUTED }),
                LetterSpacing::Px(0.5),
                LobbyText::Visibility(is_public),
            ));
        });
}

fn spawn_lobby_button(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    label: &str,
    action: LobbyButton,
) {
    parent
        .spawn((
            Button,
            ActivateOnPress,
            Hovered::default(),
            POINTER_CURSOR,
            action,
            Node {
                height: px(36.0),
                padding: UiRect {
                    left: px(10.0),
                    right: px(10.0),
                    ..default()
                },
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(2.0)),
                ..default()
            },
            BackgroundColor(PANEL_DIM),
            BorderColor::all(CARD_BORDER),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font: fonts.heading.clone().into(),
                    font_size: FontSize::Px(10.5),
                    weight: FontWeight::BOLD,
                    ..default()
                },
                TextColor(EMBER),
                LetterSpacing::Px(0.6),
            ));
        });
}

fn spawn_lobby_footer(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn(Node {
        width: percent(100.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        padding: UiRect {
            left: px(4.0),
            right: px(4.0),
            top: px(1.0),
            bottom: px(0.0),
        },
        ..default()
    })
    .with_children(|row| {
        row.spawn((
            Text::new("TYPE   ·   ENTER - create or join   ·   ESC - quit"),
            TextFont {
                font: fonts.heading.clone().into(),
                font_size: FontSize::Px(9.0),
                weight: FontWeight::SEMIBOLD,
                ..default()
            },
            TextColor(FOOTER_DIM),
            LetterSpacing::Px(0.3),
        ));
        spawn_menu_button(row, fonts, "OPTIONS", OptionsAction::Open);
    });
}
