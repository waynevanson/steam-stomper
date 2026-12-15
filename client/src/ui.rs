//! Bevy UI for the endless train clicker.
//!
//! Everything is built from flat, ink-outlined UI nodes: an animated strip of
//! track and train at the top, engine gauges on the left, the big shovel
//! button in the middle, repeatable upgrades on the right, and the SpacetimeDB
//! rail board underneath the gauges.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, ActivateOnPress, Button};

use crate::game::{
    format_count, format_decimal, format_distance, group_thousands, GameState, UpgradeKind,
    ALL_UPGRADES,
};
use crate::net::{NetState, NetStatus, RailBoard, LEADERBOARD_ROWS};
use crate::save::SaveState;

const BG: Color = Color::srgb(0.045, 0.052, 0.075);
const PANEL: Color = Color::srgb(0.085, 0.10, 0.145);
const PANEL_LIGHT: Color = Color::srgb(0.12, 0.145, 0.205);
const PANEL_HOVER: Color = Color::srgb(0.155, 0.185, 0.26);
const PANEL_DIM: Color = Color::srgb(0.065, 0.078, 0.112);
const PANEL_PRESSED: Color = Color::srgb(0.16, 0.19, 0.26);
const CARD_BORDER: Color = Color::srgb(0.22, 0.26, 0.35);

const INK: Color = Color::srgb(0.94, 0.91, 0.83);
const INK_DARK: Color = Color::srgb(0.07, 0.055, 0.045);
const MUTED: Color = Color::srgb(0.58, 0.63, 0.72);
const DIM: Color = Color::srgb(0.38, 0.42, 0.50);

const EMBER: Color = Color::srgb(0.96, 0.42, 0.16);
const EMBER_HOVER: Color = Color::srgb(1.0, 0.52, 0.22);
const EMBER_PRESSED: Color = Color::srgb(0.84, 0.32, 0.10);
const GOLD: Color = Color::srgb(1.0, 0.78, 0.30);
const GREEN: Color = Color::srgb(0.36, 0.82, 0.55);
const RED: Color = Color::srgb(0.96, 0.36, 0.36);

const SKY: Color = Color::srgb(0.08, 0.11, 0.20);
const SKY_HORIZON: Color = Color::srgb(0.20, 0.15, 0.23);
const HILL_FAR: Color = Color::srgb(0.12, 0.16, 0.26);
const HILL_NEAR: Color = Color::srgb(0.085, 0.12, 0.185);
const TRACK_BASE: Color = Color::srgb(0.14, 0.11, 0.10);
const TRACK_RAIL: Color = Color::srgb(0.36, 0.39, 0.46);
const SLEEPER: Color = Color::srgb(0.28, 0.20, 0.14);
const STEAM: Color = Color::srgb(0.80, 0.86, 0.94);

const TRAIN_DARK: Color = Color::srgb(0.12, 0.14, 0.18);
const TRAIN_RED: Color = Color::srgb(0.58, 0.14, 0.11);
const TRAIN_METAL: Color = Color::srgb(0.34, 0.38, 0.46);
const OUTLINE: Color = Color::srgb(0.02, 0.025, 0.035);

const SCENE_HEIGHT: f32 = 128.0;
const SCENE_BORDER: f32 = 2.0;
const SLEEPER_SPACING: f32 = 56.0;
const SLEEPERS_PER_STRIP: usize = 48;
const STRIP_WIDTH: f32 = SLEEPER_SPACING * SLEEPERS_PER_STRIP as f32;
const PIXELS_PER_METER: f64 = 12.0;
const CLOUD_SPAN: f32 = 1_600.0;

const HOLD_SHOVEL_INTERVAL: f32 = 0.12;
const FEEDBACK_SECONDS: f32 = 0.55;
const TOAST_SECONDS: f32 = 1.7;

// ---------------------------------------------------------------------------
// Components and resources
// ---------------------------------------------------------------------------

#[derive(Resource, Clone)]
struct Fonts {
    bold: Handle<Font>,
    regular: Handle<Font>,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum HudText {
    Distance,
    Speed,
    Fare,
    Coal,
    Burn,
    Station,
    PerShovel,
    AutoStoker,
    ShovelHint,
    Feedback,
    NetStatus,
    Callsign,
    BoardSummary,
    LeaderName(usize),
    LeaderDistance(usize),
    LeaderSelf,
    UpgradeLevel(UpgradeKind),
    UpgradeCost(UpgradeKind),
    Toast,
}

#[derive(Component)]
struct ShovelButton;

#[derive(Component)]
struct UpgradeButton(UpgradeKind);

#[derive(Component)]
struct NetStatusDot;

#[derive(Component)]
struct StationBarFill;

#[derive(Component)]
struct TrackLayer;

#[derive(Component)]
struct TrainRoot;

#[derive(Component)]
struct Wheel;

#[derive(Component)]
struct SmokePuff {
    phase: f32,
}

#[derive(Component)]
struct Cloud {
    base_left: f32,
    speed: f32,
}

#[derive(Resource)]
struct ShovelFx {
    timer: f32,
    duration: f32,
    amount: f64,
    pulse: f32,
}

impl Default for ShovelFx {
    fn default() -> Self {
        Self {
            timer: 0.0,
            duration: FEEDBACK_SECONDS,
            amount: 0.0,
            pulse: 0.0,
        }
    }
}

impl ShovelFx {
    fn trigger(&mut self, amount: f64) {
        self.timer = self.duration;
        self.amount = amount;
        self.pulse = 1.0;
    }

    fn tick(&mut self, dt: f32) {
        self.timer = (self.timer - dt).max(0.0);
        self.pulse = (self.pulse - dt * 5.0).max(0.0);
    }
}

#[derive(Resource)]
struct Toast {
    message: String,
    timer: f32,
    ok: bool,
}

impl Default for Toast {
    fn default() -> Self {
        Self {
            message: String::new(),
            timer: 0.0,
            ok: true,
        }
    }
}

impl Toast {
    fn show(&mut self, message: impl Into<String>, ok: bool) {
        self.message = message.into();
        self.timer = TOAST_SECONDS;
        self.ok = ok;
    }

    fn tick(&mut self, dt: f32) {
        self.timer = (self.timer - dt).max(0.0);
    }
}

// ---------------------------------------------------------------------------
// App wiring
// ---------------------------------------------------------------------------

pub fn add_ui(app: &mut App) {
    app.init_resource::<ShovelFx>()
        .init_resource::<Toast>()
        .add_observer(on_activate)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                keyboard_input,
                simulate,
                tick_ui_fx,
                animate_scene,
                update_shovel_button,
                update_upgrade_buttons,
                update_hud,
                quit_on_escape,
            )
                .chain(),
        );
}

// ---------------------------------------------------------------------------
// Setup
// ---------------------------------------------------------------------------

fn setup(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    commands.spawn(Camera2d);

    let fonts = Fonts {
        bold: fonts.add(Font::from_bytes(
            include_bytes!("../assets/fonts/ComicNeue-Bold.ttf").to_vec(),
        )),
        regular: fonts.add(Font::from_bytes(
            include_bytes!("../assets/fonts/ComicNeue-Regular.ttf").to_vec(),
        )),
    };

    commands
        .spawn((
            Node {
                width: percent(100.0),
                height: percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(14.0)),
                row_gap: px(10.0),
                ..default()
            },
            BackgroundColor(BG),
        ))
        .with_children(|root| {
            spawn_header(root, &fonts);
            spawn_scene(root);
            root.spawn(Node {
                width: percent(100.0),
                flex_grow: 1.0,
                min_height: px(0.0),
                flex_direction: FlexDirection::Row,
                column_gap: px(12.0),
                ..default()
            })
            .with_children(|main| {
                spawn_left_column(main, &fonts);
                spawn_center_column(main, &fonts);
                spawn_upgrades_column(main, &fonts);
            });
            spawn_footer(root, &fonts);
        });
}

fn spawn_header(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn(Node {
        width: percent(100.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        ..default()
    })
    .with_children(|row| {
        row.spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(12.0),
            ..default()
        })
        .with_children(|left| {
            left.spawn((
                Text::new("CLEVELAND STEAMER"),
                TextFont {
                    font: fonts.bold.clone().into(),
                    font_size: FontSize::Px(30.0),
                    ..default()
                },
                TextColor(INK),
            ));
            left.spawn((
                Text::new("ENDLESS LINE"),
                TextFont {
                    font: fonts.regular.clone().into(),
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(EMBER),
            ));
        });

        row.spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(10.0),
            ..default()
        })
        .with_children(|right| {
            right.spawn(label_text("CALLSIGN", &fonts.regular, MUTED, 11.0));
            right.spawn(hud_text(
                "ENGINEER",
                &fonts.bold,
                15.0,
                GOLD,
                HudText::Callsign,
            ));
            right.spawn((
                Node {
                    width: px(5.0),
                    height: px(5.0),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(DIM),
            ));
            right.spawn((
                Node {
                    width: px(9.0),
                    height: px(9.0),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(GOLD),
                NetStatusDot,
            ));
            right.spawn(hud_text(
                "CONNECTING...",
                &fonts.bold,
                13.0,
                GOLD,
                HudText::NetStatus,
            ));
        });
    });
}

fn spawn_scene(root: &mut ChildSpawnerCommands) {
    root.spawn((
        Node {
            width: percent(100.0),
            height: px(SCENE_HEIGHT),
            overflow: Overflow::clip(),
            border: UiRect::all(px(SCENE_BORDER)),
            border_radius: BorderRadius::all(px(14.0)),
            ..default()
        },
        BackgroundColor(SKY),
        BorderColor::all(CARD_BORDER),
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

        // Sun low on the horizon, drawn over the hills.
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
            BackgroundColor(GOLD.with_alpha(0.9)),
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
                BackgroundColor(STEAM.with_alpha(0.22)),
                Cloud { base_left, speed },
            ));
        }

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
                    BackgroundColor(GOLD),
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
                        BackgroundColor(GOLD.with_alpha(0.85)),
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
                    BackgroundColor(GOLD),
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
                    BackgroundColor(GOLD),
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
            row_gap: px(10.0),
            ..default()
        })
        .with_children(|column| {
            // Engine gauges.
            column
                .spawn((
                    card_node(),
                    BackgroundColor(PANEL),
                    BorderColor::all(CARD_BORDER),
                ))
                .with_children(|card| {
                    card.spawn(label_text("DISTANCE", &fonts.regular, MUTED, 11.0));
                    card.spawn(hud_text("0 m", &fonts.bold, 32.0, INK, HudText::Distance));
                    card.spawn(divider());

                    card.spawn(Node {
                        width: percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: px(10.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: px(1.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn(label_text("SPEED", &fonts.regular, MUTED, 11.0));
                            col.spawn(hud_text("0.0 m/s", &fonts.bold, 17.0, INK, HudText::Speed));
                        });

                        row.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::End,
                            row_gap: px(1.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn(label_text("FARE", &fonts.regular, MUTED, 11.0));
                            col.spawn(hud_text("0", &fonts.bold, 17.0, GOLD, HudText::Fare));
                        });
                    });

                    card.spawn(divider());

                    card.spawn(Node {
                        width: percent(100.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(label_text("FIREBOX COAL", &fonts.regular, MUTED, 11.0));
                        row.spawn(hud_text("0.0", &fonts.bold, 20.0, INK, HudText::Coal));
                    });
                    card.spawn(hud_text(
                        "DEAD FIRE - shovel coal!",
                        &fonts.bold,
                        12.0,
                        RED,
                        HudText::Burn,
                    ));

                    card.spawn(divider());

                    card.spawn(hud_text(
                        "NEXT - STATION 1 IN 1,000 m",
                        &fonts.regular,
                        12.0,
                        MUTED,
                        HudText::Station,
                    ));
                    card.spawn((
                        Node {
                            width: percent(100.0),
                            height: px(8.0),
                            border_radius: BorderRadius::MAX,
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(BG),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            Node {
                                width: percent(0.0),
                                height: percent(100.0),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BackgroundColor(GOLD),
                            StationBarFill,
                        ));
                    });
                });

            // Rail board.
            column
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        padding: UiRect::all(px(12.0)),
                        row_gap: px(4.0),
                        border: UiRect::all(px(2.0)),
                        border_radius: BorderRadius::all(px(12.0)),
                        ..default()
                    },
                    BackgroundColor(PANEL),
                    BorderColor::all(CARD_BORDER),
                ))
                .with_children(|card| {
                    card.spawn(label_text("RAIL BOARD", &fonts.bold, EMBER, 12.0));
                    card.spawn(hud_text(
                        "CONNECTING TO THE DEPOT...",
                        &fonts.regular,
                        11.0,
                        MUTED,
                        HudText::BoardSummary,
                    ));

                    for index in 0..LEADERBOARD_ROWS {
                        card.spawn(Node {
                            width: percent(100.0),
                            height: px(21.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: px(6.0),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn(hud_text(
                                format!("{}. -", index + 1),
                                &fonts.bold,
                                13.0,
                                DIM,
                                HudText::LeaderName(index),
                            ));
                            row.spawn(hud_text(
                                "",
                                &fonts.regular,
                                12.0,
                                DIM,
                                HudText::LeaderDistance(index),
                            ));
                        });
                    }

                    card.spawn(hud_text(
                        "YOU: 0 m (local)",
                        &fonts.regular,
                        12.0,
                        GOLD,
                        HudText::LeaderSelf,
                    ));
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
                padding: UiRect::all(px(16.0)),
                row_gap: px(10.0),
                border: UiRect::all(px(2.0)),
                border_radius: BorderRadius::all(px(12.0)),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(CARD_BORDER),
        ))
        .with_children(|card| {
            card.spawn(Node {
                width: percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|row| {
                row.spawn(label_text("FIREBOX", &fonts.bold, EMBER, 12.0));
                row.spawn(label_text("KEEP HER ROLLING", &fonts.regular, MUTED, 12.0));
            });

            card.spawn((
                Button,
                ActivateOnPress,
                Hovered::default(),
                ShovelButton,
                Node {
                    width: percent(100.0),
                    height: px(158.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: px(4.0),
                    border: UiRect::all(px(4.0)),
                    border_radius: BorderRadius::all(px(18.0)),
                    ..default()
                },
                BackgroundColor(EMBER),
                BorderColor::all(INK_DARK),
                UiTransform::default(),
            ))
            .with_children(|button| {
                button.spawn((
                    Text::new("SHOVEL COAL"),
                    TextFont {
                        font: fonts.bold.clone().into(),
                        font_size: FontSize::Px(34.0),
                        ..default()
                    },
                    TextColor(INK_DARK),
                ));
                button.spawn(hud_text(
                    "+2.0 COAL - CLICK / SPACE",
                    &fonts.bold,
                    15.0,
                    INK_DARK.with_alpha(0.82),
                    HudText::ShovelHint,
                ));
            });

            card.spawn(Node {
                width: percent(100.0),
                height: px(26.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn(hud_text(
                    "CLICK OR PRESS SPACE TO STOKE THE FIRE",
                    &fonts.bold,
                    14.0,
                    MUTED,
                    HudText::Feedback,
                ));
            });

            card.spawn(Node {
                width: percent(100.0),
                column_gap: px(10.0),
                ..default()
            })
            .with_children(|row| {
                spawn_center_stat(
                    row,
                    fonts,
                    "PER SHOVEL",
                    "+2.0 coal",
                    INK,
                    HudText::PerShovel,
                );
                spawn_center_stat(
                    row,
                    fonts,
                    "AUTO STOKER",
                    "+0.00/s",
                    GREEN,
                    HudText::AutoStoker,
                );
            });

            card.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });

            card.spawn(Node {
                width: percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new("Hold SPACE to keep shovelling  |  1-5 buys upgrades"),
                    TextFont {
                        font: fonts.regular.clone().into(),
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(DIM),
                ));
            });
        });
}

fn spawn_center_stat(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    label: &str,
    value: &str,
    color: Color,
    hud: HudText,
) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(2.0),
                padding: UiRect::all(px(10.0)),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(10.0)),
                ..default()
            },
            BackgroundColor(PANEL_LIGHT),
            BorderColor::all(CARD_BORDER),
        ))
        .with_children(|tile| {
            tile.spawn(label_text(label, &fonts.regular, MUTED, 11.0));
            tile.spawn(hud_text(value, &fonts.bold, 20.0, color, hud));
        });
}

fn spawn_upgrades_column(parent: &mut ChildSpawnerCommands, fonts: &Fonts) {
    parent
        .spawn((
            Node {
                width: px(446.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(12.0)),
                row_gap: px(8.0),
                border: UiRect::all(px(2.0)),
                border_radius: BorderRadius::all(px(12.0)),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(CARD_BORDER),
        ))
        .with_children(|card| {
            card.spawn(Node {
                width: percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|row| {
                row.spawn(label_text("UPGRADES", &fonts.bold, EMBER, 12.0));
                row.spawn(label_text(
                    "SPEND FARE - NEVER STOP",
                    &fonts.regular,
                    MUTED,
                    11.0,
                ));
            });

            card.spawn(Node {
                width: percent(100.0),
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                row_gap: px(6.0),
                ..default()
            })
            .with_children(|list| {
                for (index, kind) in ALL_UPGRADES.into_iter().enumerate() {
                    list.spawn((
                        Button,
                        ActivateOnPress,
                        Hovered::default(),
                        UpgradeButton(kind),
                        Node {
                            width: percent(100.0),
                            height: px(72.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(10.0),
                            padding: UiRect {
                                left: px(10.0),
                                right: px(10.0),
                                top: px(7.0),
                                bottom: px(7.0),
                            },
                            border: UiRect::all(px(2.0)),
                            border_radius: BorderRadius::all(px(10.0)),
                            ..default()
                        },
                        BackgroundColor(PANEL_LIGHT),
                        BorderColor::all(CARD_BORDER),
                        UiTransform::default(),
                    ))
                    .with_children(|button| {
                        button.spawn((
                            Node {
                                width: px(6.0),
                                height: px(44.0),
                                border_radius: BorderRadius::all(px(3.0)),
                                ..default()
                            },
                            BackgroundColor(upgrade_color(kind)),
                        ));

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
                                    column_gap: px(8.0),
                                    ..default()
                                })
                                .with_children(|row| {
                                    row.spawn((
                                        Text::new(kind.name()),
                                        TextFont {
                                            font: fonts.bold.clone().into(),
                                            font_size: FontSize::Px(19.0),
                                            ..default()
                                        },
                                        TextColor(INK),
                                    ));
                                    row.spawn(hud_text(
                                        "LV 0",
                                        &fonts.regular,
                                        12.0,
                                        GOLD,
                                        HudText::UpgradeLevel(kind),
                                    ));
                                });
                                col.spawn((
                                    Text::new(kind.blurb()),
                                    TextFont {
                                        font: fonts.regular.clone().into(),
                                        font_size: FontSize::Px(13.0),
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
                                    17.0,
                                    GREEN,
                                    HudText::UpgradeCost(kind),
                                ));
                                col.spawn((
                                    Text::new(format!("BUY - {}", index + 1)),
                                    TextFont {
                                        font: fonts.regular.clone().into(),
                                        font_size: FontSize::Px(10.0),
                                        ..default()
                                    },
                                    TextColor(DIM),
                                ));
                            });
                    });
                }
            });

            card.spawn(hud_text(
                "Every upgrade repeats forever. The line has no end.",
                &fonts.regular,
                12.0,
                MUTED,
                HudText::Toast,
            ));
        });
}

fn spawn_footer(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn(Node {
        width: percent(100.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        ..default()
    })
    .with_children(|row| {
        row.spawn((
            Text::new("SPACE hold - shovel   |   1-5 - buy upgrade   |   ESC - quit"),
            TextFont {
                font: fonts.regular.clone().into(),
                font_size: FontSize::Px(12.0),
                ..default()
            },
            TextColor(DIM),
        ));
        row.spawn((
            Text::new("NO END. JUST THE LINE."),
            TextFont {
                font: fonts.bold.clone().into(),
                font_size: FontSize::Px(12.0),
                ..default()
            },
            TextColor(EMBER),
        ));
    });
}

// ---------------------------------------------------------------------------
// Small UI helpers
// ---------------------------------------------------------------------------

fn card_node() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(px(12.0)),
        row_gap: px(6.0),
        border: UiRect::all(px(2.0)),
        border_radius: BorderRadius::all(px(12.0)),
        ..default()
    }
}

fn hud_text(
    value: impl Into<String>,
    font: &Handle<Font>,
    size: f32,
    color: Color,
    hud: HudText,
) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        hud,
    )
}

fn label_text(value: &str, font: &Handle<Font>, color: Color, size: f32) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

fn divider() -> impl Bundle {
    (
        Node {
            width: percent(100.0),
            height: px(1.0),
            ..default()
        },
        BackgroundColor(CARD_BORDER),
    )
}

fn upgrade_color(kind: UpgradeKind) -> Color {
    match kind {
        UpgradeKind::Shovel => EMBER,
        UpgradeKind::Fire => GOLD,
        UpgradeKind::Wheels => GREEN,
        UpgradeKind::Stoker => Color::srgb(0.42, 0.68, 1.0),
        UpgradeKind::Conductor => Color::srgb(0.85, 0.48, 0.95),
    }
}

// ---------------------------------------------------------------------------
// Input and observers
// ---------------------------------------------------------------------------

fn on_activate(
    activate: On<Activate>,
    shovel_buttons: Query<(), With<ShovelButton>>,
    upgrade_buttons: Query<&UpgradeButton>,
    mut game: ResMut<GameState>,
    mut fx: ResMut<ShovelFx>,
    mut toast: ResMut<Toast>,
    mut net: ResMut<NetState>,
) {
    if shovel_buttons.contains(activate.entity) {
        let amount = game.shovel();
        fx.trigger(amount);
    } else if let Ok(upgrade) = upgrade_buttons.get(activate.entity) {
        try_purchase(upgrade.0, &mut game, &mut toast, &mut net);
    }
}

fn try_purchase(kind: UpgradeKind, game: &mut GameState, toast: &mut Toast, net: &mut NetState) {
    if game.buy_upgrade(kind) {
        toast.show(
            format!("{} is now level {}", kind.name(), game.level(kind)),
            true,
        );
        net.force_sync = true;
    } else {
        let shortfall = (game.upgrade_cost(kind) - game.fare).ceil().max(0.0);
        toast.show(
            format!(
                "Need {} more fare for {}",
                format_count(shortfall),
                kind.name()
            ),
            false,
        );
    }
}

fn keyboard_input(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut hold: Local<f32>,
    mut game: ResMut<GameState>,
    mut fx: ResMut<ShovelFx>,
    mut toast: ResMut<Toast>,
    mut net: ResMut<NetState>,
) {
    let mut shovelled = None;
    if keys.just_pressed(KeyCode::Space) {
        shovelled = Some(game.shovel());
        *hold = 0.0;
    } else if keys.pressed(KeyCode::Space) {
        *hold += time.delta_secs();
        while *hold >= HOLD_SHOVEL_INTERVAL {
            *hold -= HOLD_SHOVEL_INTERVAL;
            shovelled = Some(game.shovel());
        }
    } else {
        *hold = 0.0;
    }
    if let Some(amount) = shovelled {
        fx.trigger(amount);
    }

    const SHORTCUTS: [(KeyCode, UpgradeKind); 10] = [
        (KeyCode::Digit1, UpgradeKind::Shovel),
        (KeyCode::Digit2, UpgradeKind::Fire),
        (KeyCode::Digit3, UpgradeKind::Wheels),
        (KeyCode::Digit4, UpgradeKind::Stoker),
        (KeyCode::Digit5, UpgradeKind::Conductor),
        (KeyCode::Numpad1, UpgradeKind::Shovel),
        (KeyCode::Numpad2, UpgradeKind::Fire),
        (KeyCode::Numpad3, UpgradeKind::Wheels),
        (KeyCode::Numpad4, UpgradeKind::Stoker),
        (KeyCode::Numpad5, UpgradeKind::Conductor),
    ];
    for (key, kind) in SHORTCUTS {
        if keys.just_pressed(key) {
            try_purchase(kind, &mut game, &mut toast, &mut net);
        }
    }
}

fn quit_on_escape(keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}

// ---------------------------------------------------------------------------
// Simulation and animation systems
// ---------------------------------------------------------------------------

fn simulate(time: Res<Time>, mut game: ResMut<GameState>) {
    if game.is_burning() || game.auto_stoker() > 0.0 {
        let dt = time.delta_secs_f64();
        game.tick(dt);
    }
}

fn tick_ui_fx(time: Res<Time>, mut fx: ResMut<ShovelFx>, mut toast: ResMut<Toast>) {
    let dt = time.delta_secs();
    fx.tick(dt);
    toast.tick(dt);
}

type ShovelButtonQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Hovered,
        Has<Pressed>,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
        &'static mut UiTransform,
    ),
    (With<ShovelButton>, Without<UpgradeButton>),
>;

type UpgradeButtonQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static UpgradeButton,
        &'static Hovered,
        Has<Pressed>,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
        &'static mut UiTransform,
    ),
>;

type TrackQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut UiTransform,
    (
        With<TrackLayer>,
        Without<TrainRoot>,
        Without<Wheel>,
        Without<SmokePuff>,
    ),
>;

type TrainQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut UiTransform,
    (
        With<TrainRoot>,
        Without<TrackLayer>,
        Without<Wheel>,
        Without<SmokePuff>,
    ),
>;

type WheelQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut UiTransform,
    (
        With<Wheel>,
        Without<TrackLayer>,
        Without<TrainRoot>,
        Without<SmokePuff>,
    ),
>;

type PuffQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static SmokePuff,
        &'static mut BackgroundColor,
        &'static mut UiTransform,
    ),
    (
        With<SmokePuff>,
        Without<TrackLayer>,
        Without<TrainRoot>,
        Without<Wheel>,
    ),
>;

fn update_shovel_button(fx: Res<ShovelFx>, mut buttons: ShovelButtonQuery) {
    let pulse = 1.0 + 0.035 * fx.pulse;
    for (hovered, pressed, mut bg, mut border, mut transform) in &mut buttons {
        let color = if pressed {
            EMBER_PRESSED
        } else if hovered.get() {
            EMBER_HOVER
        } else {
            EMBER
        };
        set_bg(&mut bg, color);
        border.set_all(if pressed { GOLD } else { OUTLINE });
        let scale = if pressed {
            Vec2::splat(0.975)
        } else {
            Vec2::splat(pulse)
        };
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

fn update_upgrade_buttons(game: Res<GameState>, mut buttons: UpgradeButtonQuery) {
    for (upgrade, hovered, pressed, mut bg, mut border, mut transform) in &mut buttons {
        let affordable = game.can_afford(upgrade.0);
        let bg_color = if pressed {
            PANEL_PRESSED
        } else if hovered.get() && affordable {
            PANEL_HOVER
        } else if affordable {
            PANEL_LIGHT
        } else {
            PANEL_DIM
        };
        set_bg(&mut bg, bg_color);
        border.set_all(if pressed {
            GOLD
        } else if hovered.get() && affordable {
            GOLD.with_alpha(0.8)
        } else if affordable {
            GREEN.with_alpha(0.55)
        } else {
            CARD_BORDER
        });
        let scale = if pressed {
            Vec2::splat(0.99)
        } else {
            Vec2::ONE
        };
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

fn animate_scene(
    time: Res<Time>,
    game: Res<GameState>,
    mut clouds: Query<(&Cloud, &mut Node)>,
    mut track: TrackQuery,
    mut train: TrainQuery,
    mut wheels: WheelQuery,
    mut puffs: PuffQuery,
) {
    let distance = game.distance;
    let moving = game.current_speed() > 0.0;
    let elapsed = time.elapsed_secs();

    // Slide the repeated track strip left as the train travels.
    let scroll = ((distance * PIXELS_PER_METER) % STRIP_WIDTH as f64) as f32;
    for mut transform in &mut track {
        transform.translation = Val2::px(-scroll, 0.0);
    }

    // Slow drifting clouds.
    for (cloud, mut node) in &mut clouds {
        let drift =
            cloud.base_left - elapsed * cloud.speed - (distance as f32 * cloud.speed * 0.015);
        let left = px(drift.rem_euclid(CLOUD_SPAN) - 120.0);
        if node.left != left {
            node.left = left;
        }
    }

    // Gentle bob while rolling.
    let bob = if moving {
        (elapsed * 13.0).sin() * 1.2
    } else {
        0.0
    };
    for mut transform in &mut train {
        let translation = Val2::px(0.0, bob);
        if transform.translation != translation {
            transform.translation = translation;
        }
    }

    // Wheels turn in proportion to distance.
    let rotation = Rot2::radians((distance as f32 * 1.6).rem_euclid(std::f32::consts::TAU));
    for mut transform in &mut wheels {
        if transform.rotation != rotation {
            transform.rotation = rotation;
        }
    }

    // Puffs rise from the stack while there is fire.
    for (puff, mut bg, mut transform) in &mut puffs {
        if !moving {
            set_bg(&mut bg, STEAM.with_alpha(0.0));
            continue;
        }
        let cycle = (elapsed * 0.9 + puff.phase).fract();
        let x = (cycle * 5.0 + puff.phase * 6.3).sin() * 5.0 - cycle * 14.0;
        let translation = Val2::px(x, -cycle * 28.0);
        if transform.translation != translation {
            transform.translation = translation;
        }
        let scale = Vec2::splat(0.5 + cycle * 1.0);
        if transform.scale != scale {
            transform.scale = scale;
        }
        set_bg(&mut bg, STEAM.with_alpha((1.0 - cycle) * 0.6));
    }
}

#[allow(clippy::too_many_arguments)]
fn update_hud(
    game: Res<GameState>,
    net: Res<NetState>,
    board: Res<RailBoard>,
    save: Res<SaveState>,
    fx: Res<ShovelFx>,
    toast: Res<Toast>,
    mut texts: Query<(&HudText, &mut Text, &mut TextColor)>,
    mut status_dots: Query<&mut BackgroundColor, With<NetStatusDot>>,
    mut station_bars: Query<&mut Node, With<StationBarFill>>,
) {
    let top = board.top(LEADERBOARD_ROWS);
    let identity = net.identity;
    let own_rank = identity.as_ref().and_then(|id| board.rank_of(id));

    for (hud, mut text, mut color) in &mut texts {
        match *hud {
            HudText::Distance => {
                set_text(&mut text, format_distance(game.distance));
                set_color(&mut color, INK);
            }
            HudText::Speed => {
                let speed = format!("{} m/s", format_decimal(game.current_speed(), 1));
                set_text(&mut text, speed);
                set_color(&mut color, if game.is_burning() { INK } else { DIM });
            }
            HudText::Fare => {
                set_text(&mut text, format_count(game.fare.floor()));
                set_color(&mut color, GOLD);
            }
            HudText::Coal => {
                set_text(&mut text, format_decimal(game.coal, 1));
                set_color(&mut color, INK);
            }
            HudText::Burn => {
                if game.is_burning() {
                    set_text(
                        &mut text,
                        format!(
                            "BURNING - {}s of fire left",
                            format_decimal(game.coal_seconds_left(), 1)
                        ),
                    );
                    set_color(&mut color, GOLD);
                } else {
                    set_text(&mut text, "DEAD FIRE - shovel coal!");
                    set_color(&mut color, RED);
                }
            }
            HudText::Station => {
                set_text(
                    &mut text,
                    format!(
                        "NEXT - STATION {} IN {} m",
                        game.stations_passed() + 1,
                        group_thousands(game.metres_to_next_station().ceil() as u64)
                    ),
                );
                set_color(&mut color, MUTED);
            }
            HudText::PerShovel => {
                set_text(
                    &mut text,
                    format!("+{} coal", format_decimal(game.shovel_amount(), 1)),
                );
                set_color(&mut color, INK);
            }
            HudText::AutoStoker => {
                set_text(
                    &mut text,
                    format!("+{}/s", format_decimal(game.auto_stoker(), 2)),
                );
                set_color(&mut color, GREEN);
            }
            HudText::ShovelHint => {
                set_text(
                    &mut text,
                    format!(
                        "+{} COAL - CLICK / SPACE",
                        format_decimal(game.shovel_amount(), 1)
                    ),
                );
                set_color(&mut color, INK_DARK.with_alpha(0.82));
            }
            HudText::Feedback => {
                if fx.timer > 0.0 {
                    let alpha = (fx.timer / fx.duration).clamp(0.0, 1.0);
                    set_text(&mut text, format!("+{} COAL", format_decimal(fx.amount, 1)));
                    set_color(&mut color, GOLD.with_alpha(alpha));
                } else {
                    set_text(&mut text, "CLICK OR PRESS SPACE TO STOKE THE FIRE");
                    set_color(&mut color, MUTED);
                }
            }
            HudText::NetStatus => {
                set_text(&mut text, net.status_label());
                set_color(&mut color, net_color(&net));
            }
            HudText::Callsign => {
                set_text(&mut text, save.callsign.clone());
                set_color(&mut color, GOLD);
            }
            HudText::BoardSummary => {
                let summary = match net.status {
                    NetStatus::Offline => "LOCAL RUN - NOT ON THE BOARD".to_string(),
                    NetStatus::Connecting => "CONNECTING TO THE DEPOT...".to_string(),
                    NetStatus::Retrying => "SERVER OFFLINE - PLAYING LOCALLY".to_string(),
                    NetStatus::Online if net.merged => {
                        format!("{} ENGINEERS ON THE LINE", board.rows.len())
                    }
                    NetStatus::Online => "SYNCING...".to_string(),
                };
                set_text(&mut text, summary);
                set_color(&mut color, MUTED);
            }
            HudText::LeaderName(index) => {
                if let Some(row) = top.get(index) {
                    let own = identity.is_some_and(|id| id == row.identity);
                    set_text(
                        &mut text,
                        format!("{}. {}", index + 1, row.callsign.to_uppercase()),
                    );
                    set_color(&mut color, if own { GOLD } else { INK });
                } else {
                    set_text(&mut text, format!("{}. -", index + 1));
                    set_color(&mut color, DIM);
                }
            }
            HudText::LeaderDistance(index) => {
                if let Some(row) = top.get(index) {
                    let own = identity.is_some_and(|id| id == row.identity);
                    set_text(&mut text, format_distance(row.distance));
                    set_color(&mut color, if own { GOLD } else { MUTED });
                } else {
                    set_text(&mut text, "");
                    set_color(&mut color, DIM);
                }
            }
            HudText::LeaderSelf => match own_rank {
                Some((rank, row)) => {
                    set_text(
                        &mut text,
                        format!("YOU: #{} - {}", rank + 1, format_distance(row.distance)),
                    );
                    set_color(&mut color, GOLD);
                }
                None if net.syncing() => {
                    set_text(
                        &mut text,
                        format!("YOU: not synced yet - {}", format_distance(game.distance)),
                    );
                    set_color(&mut color, MUTED);
                }
                None => {
                    set_text(
                        &mut text,
                        format!("YOU: {} (local)", format_distance(game.distance)),
                    );
                    set_color(&mut color, GOLD);
                }
            },
            HudText::UpgradeLevel(kind) => {
                set_text(&mut text, format!("LV {}", game.level(kind)));
                set_color(&mut color, GOLD);
            }
            HudText::UpgradeCost(kind) => {
                set_text(
                    &mut text,
                    format!("{} FARE", format_count(game.upgrade_cost(kind))),
                );
                set_color(&mut color, if game.can_afford(kind) { GREEN } else { RED });
            }
            HudText::Toast => {
                if toast.timer > 0.0 {
                    set_text(&mut text, toast.message.clone());
                    set_color(&mut color, if toast.ok { GREEN } else { RED });
                } else {
                    set_text(
                        &mut text,
                        "Every upgrade repeats forever. The line has no end.",
                    );
                    set_color(&mut color, MUTED);
                }
            }
        }
    }

    let dot_color = net_color(&net);
    for mut bg in &mut status_dots {
        set_bg(&mut bg, dot_color);
    }

    let progress = percent((game.station_progress() * 100.0) as f32);
    for mut node in &mut station_bars {
        if node.width != progress {
            node.width = progress;
        }
    }
}

fn net_color(net: &NetState) -> Color {
    match net.status {
        NetStatus::Online if net.merged => GREEN,
        NetStatus::Online | NetStatus::Connecting => GOLD,
        NetStatus::Retrying => RED,
        NetStatus::Offline => DIM,
    }
}

fn set_text(text: &mut Text, value: impl Into<String>) {
    let value = value.into();
    if text.0 != value {
        text.0 = value;
    }
}

fn set_color(color: &mut TextColor, value: Color) {
    if color.0 != value {
        color.0 = value;
    }
}

fn set_bg(bg: &mut BackgroundColor, value: Color) {
    if bg.0 != value {
        bg.0 = value;
    }
}
