//! UI entity spawning: builds the screen hierarchy and the furnace/scene entities.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use bevy::ui::Display;
use bevy::ui_widgets::{ActivateOnPress, Button};

use crate::game::ALL_UPGRADES;
use crate::net::LEADERBOARD_ROWS;

use super::components::{
    ActionButton, Cloud, CoalToss, FurnaceButton, FurnaceFlame, FurnaceGlow, GamePage, GaugeKind,
    GaugePart, GaugeRole, HudText, LeaveLobbyButton, LobbyButton, LobbyField, LobbyPage, LobbyRow,
    LobbyText, LobbyVisibilityButton, NetStatusDot, SmokePuff, StationBarFill, TrackLayer,
    TrainRoot, UpgradeButton, Wheel,
};
use super::resources::Fonts;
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
        start: Vec2::new(16.0, 16.0),
        end: Vec2::new(49.0, 62.0),
        arc: 17.0,
        spin: -2.6,
        size: 16.0,
    },
    CoalTossSpec {
        delay: 0.09,
        start: Vec2::new(24.0, 9.0),
        end: Vec2::new(52.0, 64.0),
        arc: 20.0,
        spin: 2.2,
        size: 14.0,
    },
    CoalTossSpec {
        delay: 0.18,
        start: Vec2::new(11.0, 25.0),
        end: Vec2::new(50.0, 61.0),
        arc: 15.0,
        spin: -1.8,
        size: 15.0,
    },
];

pub(super) fn setup(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    commands.spawn(Camera2d);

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
                    padding: UiRect::all(px(10.0)),
                    row_gap: px(6.0),
                    ..default()
                },
                GamePage,
            ))
            .with_children(|page| {
                spawn_header(page, &fonts);
                spawn_scene(page, &fonts);
                page.spawn(Node {
                    width: percent(100.0),
                    flex_grow: 1.0,
                    min_height: px(0.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: px(10.0),
                    ..default()
                })
                .with_children(|main| {
                    spawn_left_column(main, &fonts);
                    spawn_center_column(main, &fonts);
                    spawn_upgrades_column(main, &fonts);
                });
                spawn_footer(page, &fonts);
            });

            spawn_lobby_page(root, &fonts);
        });
}

fn spawn_header(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn((
        Node {
            width: percent(100.0),
            padding: UiRect {
                left: px(16.0),
                right: px(16.0),
                top: px(5.0),
                bottom: px(5.0),
            },
            border: UiRect::all(px(2.0)),
            border_radius: BorderRadius::all(px(3.0)),
            ..default()
        },
        paper_style(),
    ))
    .with_children(|bar| {
        bar.spawn(Node {
            width: percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|row| {
            row.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(14.0),
                ..default()
            })
            .with_children(|left| {
                left.spawn((
                    Text::new("CLEVELAND STEAMER"),
                    TextFont {
                        font: fonts.display.clone().into(),
                        font_size: FontSize::Px(34.0),
                        ..default()
                    },
                    TextColor(INK),
                ));
                left.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(1.0),
                    ..default()
                })
                .with_children(|stack| {
                    stack.spawn((
                        Text::new("THE ENDLESS LINE"),
                        TextFont {
                            font: fonts.heading.clone().into(),
                            font_size: FontSize::Px(14.0),
                            weight: FontWeight::BOLD,
                            ..default()
                        },
                        TextColor(EMBER),
                        LetterSpacing::Px(1.4),
                    ));
                    stack.spawn((
                        Text::new("EST. 1887  ·  GRAND TRUNK RAILWAY"),
                        TextFont {
                            font: fonts.body.clone().into(),
                            font_size: FontSize::Px(14.5),
                            ..default()
                        },
                        TextColor(MUTED),
                        LetterSpacing::Px(0.2),
                    ));
                });
            });

            row.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(10.0),
                ..default()
            })
            .with_children(|right| {
                right
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::End,
                        row_gap: px(1.0),
                        ..default()
                    })
                    .with_children(|stack| {
                        stack.spawn(heading_label("CALLSIGN", fonts, MUTED, 12.5));
                        stack.spawn(hud_text(
                            "ENGINEER",
                            &fonts.bold,
                            17.0,
                            GOLD,
                            HudText::Callsign,
                        ));
                    });
                right.spawn((
                    Node {
                        width: px(1.0),
                        height: px(24.0),
                        ..default()
                    },
                    BackgroundColor(CARD_INNER),
                ));
                right
                    .spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: px(6.0),
                        ..default()
                    })
                    .with_children(|status| {
                        status.spawn((
                            Node {
                                width: px(7.0),
                                height: px(7.0),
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
                            14.0,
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
            border: UiRect::all(px(SCENE_BORDER)),
            border_radius: BorderRadius::all(px(2.0)),
            ..default()
        },
        BackgroundColor(SKY),
        BorderColor::all(CARD_BORDER),
        Outline::new(px(2.0), px(1.0), WOOD),
        BoxShadow::new(
            Color::srgba(0.0, 0.0, 0.0, 0.40),
            px(0.0),
            px(3.0),
            px(0.0),
            px(6.0),
        ),
    ))
    .with_children(|scene| {
        scene.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                bottom: px(28.0),
                width: percent(100.0),
                height: px(30.0),
                ..default()
            },
            BackgroundColor(SKY_HORIZON),
        ));

        // Layered hills, kept low so the sun and clouds stay visible.
        scene.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(430.0),
                bottom: px(28.0),
                width: px(620.0),
                height: px(54.0),
                border_radius: BorderRadius::all(px(120.0)),
                ..default()
            },
            BackgroundColor(HILL_FAR),
        ));
        scene.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(-90.0),
                bottom: px(26.0),
                width: px(520.0),
                height: px(44.0),
                border_radius: BorderRadius::all(px(100.0)),
                ..default()
            },
            BackgroundColor(HILL_NEAR),
        ));
        scene.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(960.0),
                bottom: px(26.0),
                width: px(500.0),
                height: px(42.0),
                border_radius: BorderRadius::all(px(100.0)),
                ..default()
            },
            BackgroundColor(HILL_NEAR),
        ));

        // Sun low on the horizon, drawn over the hills with an engraved ring.
        scene.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(113.0),
                top: px(7.0),
                width: px(54.0),
                height: px(54.0),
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
                right: px(120.0),
                top: px(14.0),
                width: px(40.0),
                height: px(40.0),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(SUN),
        ));

        // Slow parallax clouds.
        for (base_left, top, width, speed) in [
            (140.0, 14.0, 72.0, 5.0),
            (520.0, 26.0, 56.0, 3.5),
            (860.0, 10.0, 88.0, 6.0),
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
                    left: px(12.0),
                    top: px(10.0),
                    padding: UiRect {
                        left: px(9.0),
                        right: px(9.0),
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
                    Text::new("CLEVELAND & STEAMER RLY. CO."),
                    TextFont {
                        font: fonts.heading.clone().into(),
                        font_size: FontSize::Px(12.5),
                        weight: FontWeight::BOLD,
                        ..default()
                    },
                    TextColor(BRASS),
                    LetterSpacing::Px(0.6),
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
                    height: px(38.0),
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
                        height: px(38.0),
                        ..default()
                    },
                    BackgroundColor(TRACK_BASE),
                ));
                layer.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        top: px(11.0),
                        width: px(track_width),
                        height: px(4.0),
                        ..default()
                    },
                    BackgroundColor(TRACK_RAIL),
                ));
                for index in 0..SLEEPERS_PER_STRIP * 2 {
                    layer.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(index as f32 * SLEEPER_SPACING),
                            top: px(16.0),
                            width: px(26.0),
                            height: px(10.0),
                            border_radius: BorderRadius::all(px(2.0)),
                            ..default()
                        },
                        BackgroundColor(SLEEPER),
                    ));
                }
            });

        // The engine itself. Children are placed relative to the train root.
        scene
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(200.0),
                    bottom: px(24.0),
                    width: px(300.0),
                    height: px(96.0),
                    ..default()
                },
                UiTransform::default(),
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

fn spawn_left_column(parent: &mut ChildSpawnerCommands, fonts: &Fonts) {
    parent
        .spawn(Node {
            width: px(296.0),
            flex_direction: FlexDirection::Column,
            row_gap: px(8.0),
            ..default()
        })
        .with_children(|column| {
            // Engine gauges.
            column
                .spawn((card_node(), paper_style()))
                .with_children(|card| {
                    card.spawn(Node {
                        width: percent(100.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: px(10.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: px(0.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn(heading_label("DISTANCE", fonts, MUTED, 12.5));
                            col.spawn(hud_text("0 m", &fonts.bold, 30.0, INK, HudText::Distance));
                        });

                        row.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::End,
                            row_gap: px(2.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: px(6.0),
                                ..default()
                            })
                            .with_children(|line| {
                                line.spawn(heading_label("SPEED", fonts, MUTED, 11.5));
                                line.spawn(hud_text(
                                    "0.0 m/s",
                                    &fonts.bold,
                                    16.0,
                                    INK,
                                    HudText::Speed,
                                ));
                            });
                            col.spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: px(6.0),
                                ..default()
                            })
                            .with_children(|line| {
                                line.spawn(heading_label("FARE", fonts, MUTED, 11.5));
                                line.spawn(hud_text("0", &fonts.bold, 16.0, GOLD, HudText::Fare));
                            });
                        });
                    });

                    spawn_ornament_rule(card, CARD_INNER);

                    card.spawn(Node {
                        width: percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(2.0),
                        ..default()
                    })
                    .with_children(|stats| {
                        stats
                            .spawn(Node {
                                width: percent(100.0),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                ..default()
                            })
                            .with_children(|row| {
                                row.spawn(heading_label("PER SHOVEL", fonts, MUTED, 11.5));
                                row.spawn(hud_text(
                                    "+2.0 coal",
                                    &fonts.bold,
                                    15.0,
                                    INK,
                                    HudText::PerShovel,
                                ));
                            });
                        stats
                            .spawn(Node {
                                width: percent(100.0),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                ..default()
                            })
                            .with_children(|row| {
                                row.spawn(heading_label("AUTO STOKER", fonts, MUTED, 11.5));
                                row.spawn(hud_text(
                                    "+0.00/s",
                                    &fonts.bold,
                                    15.0,
                                    GREEN,
                                    HudText::AutoStoker,
                                ));
                            });
                    });

                    spawn_ornament_rule(card, CARD_INNER);

                    card.spawn(hud_heading(
                        "NEXT - STATION 1 IN 1,000 m",
                        fonts,
                        12.5,
                        MUTED,
                        HudText::Station,
                    ));
                    card.spawn((
                        Node {
                            width: percent(100.0),
                            height: px(9.0),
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

            // Rail board, set like a ruled ledger page.
            column
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        padding: UiRect::all(px(8.0)),
                        row_gap: px(1.0),
                        border: UiRect::all(px(2.0)),
                        border_radius: BorderRadius::all(px(3.0)),
                        ..default()
                    },
                    paper_style(),
                ))
                .with_children(|card| {
                    card.spawn(heading_label("CREW BOARD", fonts, EMBER, 15.5));
                    spawn_ornament_rule(card, CARD_INNER);
                    card.spawn((
                        Text::new("Connecting to the depot..."),
                        TextFont {
                            font: fonts.italic.clone().into(),
                            font_size: FontSize::Px(15.0),
                            ..default()
                        },
                        TextColor(MUTED),
                        HudText::BoardSummary,
                    ));

                    for index in 0..LEADERBOARD_ROWS {
                        card.spawn((
                            Node {
                                width: percent(100.0),
                                min_height: px(22.0),
                                flex_grow: 1.0,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                column_gap: px(6.0),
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
                        .with_children(|row| {
                            row.spawn(hud_text(
                                format!("{}. -", index + 1),
                                &fonts.bold,
                                16.5,
                                DIM,
                                HudText::LeaderName(index),
                            ));
                            row.spawn(hud_text(
                                "",
                                &fonts.body,
                                15.5,
                                DIM,
                                HudText::LeaderDistance(index),
                            ));
                        });
                    }

                    card.spawn((
                        Text::new("You: 0 m (local)"),
                        TextFont {
                            font: fonts.italic.clone().into(),
                            font_size: FontSize::Px(15.5),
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
                            height: px(28.0),
                            margin: UiRect {
                                top: px(4.0),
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
                            Text::new("LEAVE LOBBY"),
                            TextFont {
                                font: fonts.heading.clone().into(),
                                font_size: FontSize::Px(14.0),
                                weight: FontWeight::BOLD,
                                ..default()
                            },
                            TextColor(EMBER),
                            LetterSpacing::Px(0.8),
                        ));
                    });
                });
        });
}

fn spawn_center_column(parent: &mut ChildSpawnerCommands, fonts: &Fonts) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: px(300.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(12.0)),
                row_gap: px(3.0),
                border: UiRect::all(px(2.0)),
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
                ..default()
            })
            .with_children(|row| {
                row.spawn(heading_label("FIREBOX", fonts, EMBER, 15.5));
                row.spawn((
                    Text::new("Keep her rolling"),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(15.5),
                        ..default()
                    },
                    TextColor(MUTED),
                ));
            });

            spawn_ornament_rule(card, CARD_INNER);

            card.spawn((
                Button,
                ActivateOnPress,
                Hovered::default(),
                POINTER_CURSOR,
                FurnaceButton,
                Node {
                    width: percent(100.0),
                    height: px(214.0),
                    border: UiRect::all(px(3.0)),
                    border_radius: BorderRadius::px(16.0, 16.0, 4.0, 4.0),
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
            .with_children(|button| spawn_furnace(button, fonts));

            card.spawn(Node {
                width: percent(100.0),
                height: px(20.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn(hud_heading(
                    "ADD WATER TO THE BOILER (W)",
                    fonts,
                    14.0,
                    MUTED,
                    HudText::Feedback,
                ));
            });

            card.spawn(Node {
                width: percent(100.0),
                column_gap: px(8.0),
                align_items: AlignItems::FlexStart,
                ..default()
            })
            .with_children(|row| {
                // Engine gauges beside the action buttons they report on.
                row.spawn(Node {
                    flex_grow: 1.0,
                    min_width: px(0.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2.0),
                    ..default()
                })
                .with_children(|gauges| {
                    gauges.spawn(heading_label("ENGINE GAUGES", fonts, EMBER, 12.5));
                    gauges
                        .spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: px(4.0),
                            ..default()
                        })
                        .with_children(|legend| {
                            legend.spawn((
                                Node {
                                    width: px(10.0),
                                    height: px(10.0),
                                    border_radius: BorderRadius::all(px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(GAUGE_RECOMMENDED.with_alpha(0.7)),
                            ));
                            legend.spawn((
                                Text::new("RECOMMENDED"),
                                TextFont {
                                    font: fonts.heading.clone().into(),
                                    font_size: FontSize::Px(11.5),
                                    weight: FontWeight::SEMIBOLD,
                                    ..default()
                                },
                                TextColor(MUTED),
                                LetterSpacing::Px(0.4),
                            ));
                        });

                    spawn_gauge(
                        gauges,
                        fonts,
                        GaugeKind::Coal,
                        "COAL",
                        "0.0/12",
                        HudText::GaugeValue(GaugeKind::Coal),
                        GAUGE_COAL,
                    );
                    gauges.spawn((
                        Text::new("Dead fire - add wool & oily rags"),
                        TextFont {
                            font: fonts.italic.clone().into(),
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(RED),
                        HudText::Burn,
                    ));
                    spawn_gauge(
                        gauges,
                        fonts,
                        GaugeKind::Air,
                        "AIRFLOW",
                        "50/100",
                        HudText::GaugeValue(GaugeKind::Air),
                        GAUGE_AIR,
                    );
                    spawn_gauge(
                        gauges,
                        fonts,
                        GaugeKind::Heat,
                        "HEAT",
                        "0.00/1.00",
                        HudText::GaugeValue(GaugeKind::Heat),
                        GAUGE_HEAT,
                    );
                    spawn_gauge(
                        gauges,
                        fonts,
                        GaugeKind::Boiler,
                        "BOILER",
                        "0/20",
                        HudText::GaugeValue(GaugeKind::Boiler),
                        GAUGE_BOILER,
                    );
                    spawn_gauge(
                        gauges,
                        fonts,
                        GaugeKind::Tender,
                        "TENDER",
                        "120/120",
                        HudText::GaugeValue(GaugeKind::Tender),
                        GAUGE_TENDER,
                    );
                });

                row.spawn(Node {
                    width: px(220.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(3.0),
                    ..default()
                })
                .with_children(|buttons| {
                    spawn_action_button(
                        buttons,
                        fonts,
                        ActionButton::Water,
                        "ADD WATER  ·  W",
                        "Boiler 0/20  ·  Tender 120/120",
                        HudText::WaterDetail,
                        WATER_BUTTON,
                    );
                    spawn_action_button(
                        buttons,
                        fonts,
                        ActionButton::Kindle,
                        "WOOL & OILY RAGS  ·  K",
                        "Light the firebox",
                        HudText::KindleDetail,
                        KINDLE_BUTTON,
                    );
                    spawn_action_button(
                        buttons,
                        fonts,
                        ActionButton::Air,
                        "ADD AIR  ·  A",
                        "50/100  ·  rec 25-50",
                        HudText::AirDetail,
                        AIR_BUTTON,
                    );
                    spawn_action_button(
                        buttons,
                        fonts,
                        ActionButton::Vent,
                        "VENT AIR  ·  S",
                        "Close the damper",
                        HudText::VentDetail,
                        AIR_BUTTON,
                    );
                });
            });
        });
}

fn spawn_furnace(button: &mut ChildSpawnerCommands, fonts: &Fonts) {
    // Brick courses and staggered joints across the furnace body.
    for row in 0..6 {
        let top = 18.0 + row as f32 * 31.0;
        button.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(top),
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
                    top: px(top + 4.0),
                    width: px(2.0),
                    height: px(23.0),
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

    // Arched firebox opening with glowing coals and flickering flames.
    button
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            top: px(44.0),
            width: percent(100.0),
            height: px(132.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|wrap| {
            wrap.spawn((
                Node {
                    width: px(236.0),
                    height: px(132.0),
                    border: UiRect::all(px(5.0)),
                    border_radius: BorderRadius::px(110.0, 110.0, 12.0, 12.0),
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

                const FLAMES: [(f32, f32, f32, Color, f32, f32, f32); 9] = [
                    (88.0, 40.0, 66.0, FIRE_DEEP, 0.0, 7.5, 0.72),
                    (140.0, 38.0, 58.0, FIRE_DEEP, 2.1, 8.2, 0.72),
                    (98.0, 36.0, 86.0, EMBER, 1.2, 9.4, 0.88),
                    (130.0, 38.0, 78.0, EMBER, 3.0, 10.1, 0.88),
                    (102.0, 26.0, 58.0, FIRE_HOT, 0.5, 12.0, 0.92),
                    (126.0, 26.0, 62.0, FIRE_HOT, 2.6, 11.4, 0.92),
                    (96.0, 22.0, 44.0, FIRE_CORE, 1.8, 13.2, 0.95),
                    (118.0, 22.0, 46.0, FIRE_CORE, 3.4, 12.8, 0.95),
                    (106.0, 24.0, 54.0, FIRE_CORE, 0.9, 14.0, 0.95),
                ];
                for (center_x, width, height, color, phase, speed, alpha) in FLAMES {
                    firebox.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(center_x - width * 0.5),
                            bottom: px(12.0),
                            width: px(width),
                            height: px(height),
                            border_radius: BorderRadius::px(width * 0.5, width * 0.5, 4.0, 4.0),
                            ..default()
                        },
                        BackgroundColor(color.with_alpha(0.0)),
                        UiTransform::default(),
                        FurnaceFlame {
                            phase,
                            speed,
                            height,
                            color,
                            alpha,
                        },
                    ));
                }

                const LUMPS: [(f32, f32, f32, f32); 7] = [
                    (14.0, 30.0, 14.0, 8.0),
                    (40.0, 26.0, 18.0, 7.0),
                    (62.0, 34.0, 13.0, 8.0),
                    (92.0, 28.0, 17.0, 7.0),
                    (118.0, 32.0, 14.0, 8.0),
                    (146.0, 28.0, 18.0, 7.0),
                    (172.0, 34.0, 13.0, 8.0),
                ];
                for (left, width, height, bottom) in LUMPS {
                    firebox.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(left),
                            bottom: px(bottom),
                            width: px(width),
                            height: px(height),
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
            bottom: px(10.0),
            width: percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    padding: UiRect {
                        left: px(11.0),
                        right: px(11.0),
                        top: px(3.0),
                        bottom: px(3.0),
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
                    "+2.0 COAL - CLICK / SPACE",
                    fonts,
                    14.0,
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
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::px(5.0, 3.0, 5.0, 3.0),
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

fn spawn_action_button(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    action: ActionButton,
    title: &str,
    detail: &str,
    hud: HudText,
    background: Color,
) {
    parent
        .spawn((
            Button,
            ActivateOnPress,
            Hovered::default(),
            POINTER_CURSOR,
            action,
            Node {
                width: percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect {
                    left: px(6.0),
                    right: px(6.0),
                    top: px(3.0),
                    bottom: px(3.0),
                },
                row_gap: px(1.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(2.0)),
                ..default()
            },
            BackgroundColor(background),
            BorderColor::all(INK_DARK),
            BoxShadow::new(
                Color::srgba(0.02, 0.015, 0.01, 0.28),
                px(0.0),
                px(1.0),
                px(0.0),
                px(3.0),
            ),
            UiTransform::default(),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(title),
                TextFont {
                    font: fonts.heading.clone().into(),
                    font_size: FontSize::Px(13.5),
                    weight: FontWeight::BOLD,
                    ..default()
                },
                TextColor(PANEL_LIGHT),
                LetterSpacing::Px(0.5),
            ));
            button.spawn(hud_text(detail, &fonts.body, 14.0, PANEL_LIGHT, hud));
        });
}

fn spawn_gauge(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    kind: GaugeKind,
    label: &str,
    value: &str,
    hud: HudText,
    accent: Color,
) {
    parent
        .spawn(Node {
            width: percent(100.0),
            height: px(20.0),
            align_items: AlignItems::Center,
            column_gap: px(5.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn(Node {
                width: px(66.0),
                ..default()
            })
            .with_children(|name| {
                name.spawn(heading_label(label, fonts, MUTED, 12.5));
            });

            row.spawn((
                Node {
                    flex_grow: 1.0,
                    height: px(13.0),
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(2.0)),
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
                        top: px(0.0),
                        width: percent(0.0),
                        height: percent(100.0),
                        ..default()
                    },
                    BackgroundColor(accent),
                    GaugePart {
                        kind,
                        role: GaugeRole::Fill,
                    },
                ));
                track.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(0.0),
                        top: px(0.0),
                        width: percent(0.0),
                        height: percent(100.0),
                        ..default()
                    },
                    BackgroundColor(GAUGE_RECOMMENDED.with_alpha(0.42)),
                    GaugePart {
                        kind,
                        role: GaugeRole::Band,
                    },
                ));
                for mark in [25.0_f32, 50.0, 75.0] {
                    track.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(mark),
                            top: px(0.0),
                            width: px(1.0),
                            height: percent(100.0),
                            ..default()
                        },
                        BackgroundColor(PANEL_LIGHT.with_alpha(0.16)),
                    ));
                }
                track.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(0.0),
                        top: px(0.0),
                        width: px(2.0),
                        height: percent(100.0),
                        ..default()
                    },
                    BackgroundColor(GAUGE_NEEDLE),
                    GaugePart {
                        kind,
                        role: GaugeRole::Needle,
                    },
                ));
            });

            row.spawn(Node {
                width: px(62.0),
                justify_content: JustifyContent::End,
                ..default()
            })
            .with_children(|readout| {
                readout.spawn(hud_text(value, &fonts.bold, 13.0, INK, hud));
            });
        });
}

fn spawn_upgrades_column(parent: &mut ChildSpawnerCommands, fonts: &Fonts) {
    parent
        .spawn((
            Node {
                width: px(446.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(8.0)),
                row_gap: px(5.0),
                border: UiRect::all(px(2.0)),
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
                ..default()
            })
            .with_children(|row| {
                row.spawn(heading_label("UPGRADES", fonts, EMBER, 15.5));
                row.spawn((
                    Text::new("Spend fare - never stop"),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(15.5),
                        ..default()
                    },
                    TextColor(MUTED),
                ));
            });

            spawn_ornament_rule(card, CARD_INNER);

            card.spawn(Node {
                width: percent(100.0),
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                row_gap: px(4.0),
                ..default()
            })
            .with_children(|list| {
                const ROMAN: [&str; 5] = ["I", "II", "III", "IV", "V"];
                for (index, kind) in ALL_UPGRADES.into_iter().enumerate() {
                    list.spawn((
                        Button,
                        ActivateOnPress,
                        Hovered::default(),
                        POINTER_CURSOR,
                        UpgradeButton(kind),
                        Node {
                            width: percent(100.0),
                            height: px(72.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(6.0),
                            padding: UiRect {
                                left: px(6.0),
                                right: px(7.0),
                                top: px(3.0),
                                bottom: px(3.0),
                            },
                            border: UiRect::all(px(2.0)),
                            border_radius: BorderRadius::all(px(2.0)),
                            ..default()
                        },
                        BackgroundColor(PANEL_LIGHT),
                        BorderColor::all(CARD_INNER),
                        BoxShadow::new(
                            Color::srgba(0.02, 0.015, 0.01, 0.28),
                            px(0.0),
                            px(1.0),
                            px(0.0),
                            px(3.0),
                        ),
                        UiTransform::default(),
                    ))
                    .with_children(|button| {
                        // Wax-seal medallion carrying the upgrade's Roman numeral.
                        button
                            .spawn((
                                Node {
                                    width: px(32.0),
                                    height: px(32.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(px(1.0)),
                                    border_radius: BorderRadius::MAX,
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                BackgroundColor(upgrade_color(kind)),
                                BorderColor::all(INK_DARK),
                            ))
                            .with_children(|seal| {
                                seal.spawn((
                                    Text::new(ROMAN[index]),
                                    TextFont {
                                        font: fonts.bold.clone().into(),
                                        font_size: FontSize::Px(16.5),
                                        ..default()
                                    },
                                    TextColor(PANEL_LIGHT),
                                ));
                            });

                        button
                            .spawn(Node {
                                flex_grow: 1.0,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(1.0),
                                ..default()
                            })
                            .with_children(|col| {
                                col.spawn(Node {
                                    align_items: AlignItems::Center,
                                    column_gap: px(7.0),
                                    ..default()
                                })
                                .with_children(|row| {
                                    row.spawn((
                                        Text::new(kind.name()),
                                        TextFont {
                                            font: fonts.heading.clone().into(),
                                            font_size: FontSize::Px(17.5),
                                            weight: FontWeight::BOLD,
                                            ..default()
                                        },
                                        TextColor(INK),
                                        LetterSpacing::Px(0.2),
                                    ));
                                    row.spawn(hud_text(
                                        "LV 0",
                                        &fonts.bold,
                                        15.0,
                                        GOLD,
                                        HudText::UpgradeLevel(kind),
                                    ));
                                });
                                col.spawn((
                                    Text::new(kind.blurb()),
                                    TextFont {
                                        font: fonts.italic.clone().into(),
                                        font_size: FontSize::Px(15.5),
                                        ..default()
                                    },
                                    TextColor(MUTED),
                                ));
                            });

                        button
                            .spawn(Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::End,
                                row_gap: px(1.0),
                                ..default()
                            })
                            .with_children(|col| {
                                col.spawn(hud_text(
                                    "25 FARE",
                                    &fonts.bold,
                                    18.0,
                                    GREEN,
                                    HudText::UpgradeCost(kind),
                                ));
                                col.spawn((
                                    Text::new(format!("BUY - {}", index + 1)),
                                    TextFont {
                                        font: fonts.heading.clone().into(),
                                        font_size: FontSize::Px(13.0),
                                        weight: FontWeight::SEMIBOLD,
                                        ..default()
                                    },
                                    TextColor(DIM),
                                    LetterSpacing::Px(0.5),
                                ));
                            });
                    });
                }
            });

            card.spawn((
                Text::new("Every upgrade repeats forever. The line has no end."),
                TextFont {
                    font: fonts.italic.clone().into(),
                    font_size: FontSize::Px(15.5),
                    ..default()
                },
                TextColor(MUTED),
                HudText::Toast,
            ));
        });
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
            Text::new(
                "SPACE shovel   ·   W water   ·   K kindling   ·   A/S air   ·   1–5 upgrade   ·   ESC quit",
            ),
            TextFont {
                font: fonts.heading.clone().into(),
                font_size: FontSize::Px(13.5),
                weight: FontWeight::SEMIBOLD,
                ..default()
            },
            TextColor(FOOTER_DIM),
            LetterSpacing::Px(0.5),
        ));
        row.spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(8.0),
            ..default()
        })
        .with_children(|ornament| {
            ornament.spawn((
                Node {
                    width: px(36.0),
                    height: px(1.0),
                    ..default()
                },
                BackgroundColor(BRASS_DEEP.with_alpha(0.6)),
            ));
            ornament.spawn((
                Node {
                    width: px(4.0),
                    height: px(4.0),
                    ..default()
                },
                BackgroundColor(BRASS_DEEP),
                UiTransform {
                    rotation: Rot2::radians(std::f32::consts::FRAC_PI_4),
                    ..default()
                },
            ));
            ornament.spawn((
                Node {
                    width: px(36.0),
                    height: px(1.0),
                    ..default()
                },
                BackgroundColor(BRASS_DEEP.with_alpha(0.6)),
            ));
        });
        row.spawn((
            Text::new("NO END. JUST THE LINE."),
            TextFont {
                font: fonts.heading.clone().into(),
                font_size: FontSize::Px(14.0),
                weight: FontWeight::BOLD,
                ..default()
            },
            TextColor(BRASS),
            LetterSpacing::Px(1.2),
        ));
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
            padding: UiRect::all(px(10.0)),
            row_gap: px(6.0),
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
                    width: px(760.0),
                    max_width: percent(100.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(px(12.0)),
                    row_gap: px(4.0),
                    border: UiRect::all(px(2.0)),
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
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(heading_label("THE DEPOT", fonts, EMBER, 17.0));
                    row.spawn((
                        Text::new("All aboard - pick a train or start your own"),
                        TextFont {
                            font: fonts.italic.clone().into(),
                            font_size: FontSize::Px(15.5),
                            ..default()
                        },
                        TextColor(MUTED),
                    ));
                });

                card.spawn((
                    Text::new("Choose a public game or create your own."),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(15.5),
                        ..default()
                    },
                    TextColor(MUTED),
                    LobbyText::Status,
                ));

                spawn_ornament_rule(card, CARD_INNER);

                card.spawn(heading_label("NEW GAME", fonts, MUTED, 13.5));
                card.spawn(Node {
                    width: percent(100.0),
                    column_gap: px(8.0),
                    ..default()
                })
                .with_children(|row| {
                    spawn_lobby_field(row, fonts, LobbyField::Name, "LOBBY NAME (OPTIONAL)");
                    spawn_visibility_button(row, fonts, "PUBLIC", true);
                    spawn_visibility_button(row, fonts, "PRIVATE", false);
                    spawn_lobby_button(row, fonts, "CREATE NEW GAME", LobbyButton::Create);
                });
                card.spawn((
                    Text::new(
                        "Public games are listed in the depot. Private games are joined by code.",
                    ),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(15.0),
                        ..default()
                    },
                    TextColor(DIM),
                ));

                card.spawn(heading_label("JOIN EXISTING", fonts, MUTED, 13.5));
                card.spawn(Node {
                    width: percent(100.0),
                    column_gap: px(8.0),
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
                    13.5,
                ));
                card.spawn((
                    Text::new("No public trains are boarding yet - start the first game."),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(15.0),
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
                            height: px(40.0),
                            padding: UiRect {
                                left: px(10.0),
                                right: px(10.0),
                                top: px(0.0),
                                bottom: px(0.0),
                            },
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: px(8.0),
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
                                font_size: FontSize::Px(16.0),
                                ..default()
                            },
                            TextColor(INK),
                            LobbyText::RowName(index),
                        ));
                        row.spawn((
                            Text::new(""),
                            TextFont {
                                font: fonts.body.clone().into(),
                                font_size: FontSize::Px(15.5),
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
                        font_size: FontSize::Px(15.0),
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
                height: px(40.0),
                padding: UiRect {
                    left: px(10.0),
                    right: px(10.0),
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
                    font_size: FontSize::Px(15.5),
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
                height: px(40.0),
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
            BackgroundColor(if is_public { PANEL_LIGHT } else { PANEL_DIM }),
            BorderColor::all(if is_public { CARD_BORDER } else { CARD_INNER }),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font: fonts.heading.clone().into(),
                    font_size: FontSize::Px(14.0),
                    weight: FontWeight::BOLD,
                    ..default()
                },
                TextColor(if is_public { EMBER } else { MUTED }),
                LetterSpacing::Px(0.7),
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
                height: px(40.0),
                padding: UiRect {
                    left: px(14.0),
                    right: px(14.0),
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
                    font_size: FontSize::Px(14.0),
                    weight: FontWeight::BOLD,
                    ..default()
                },
                TextColor(EMBER),
                LetterSpacing::Px(0.8),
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
            Text::new("CLICK A FIELD AND TYPE   ·   ENTER - create or join   ·   ESC - quit"),
            TextFont {
                font: fonts.heading.clone().into(),
                font_size: FontSize::Px(13.5),
                weight: FontWeight::SEMIBOLD,
                ..default()
            },
            TextColor(FOOTER_DIM),
            LetterSpacing::Px(0.5),
        ));
        row.spawn((
            Text::new("PICK A LINE. START A CREW."),
            TextFont {
                font: fonts.heading.clone().into(),
                font_size: FontSize::Px(14.0),
                weight: FontWeight::BOLD,
                ..default()
            },
            TextColor(BRASS),
            LetterSpacing::Px(1.2),
        ));
    });
}
