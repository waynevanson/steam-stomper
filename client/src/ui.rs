//! Bevy UI for the endless train clicker.
//!
//! The interface is styled as a late-Victorian railway parlour: bottle-green
//! striped walls, aged parchment cards with brass double rules, engraved
//! small-cap headings, and tall nineteenth-century serif figures. An animated
//! lithograph strip of track and train runs across the top, engine gauges sit
//! on the left, the firebox furnace in the middle, repeatable upgrades on the
//! right, and the SpacetimeDB rail board underneath the gauges.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, ActivateOnPress, Button};

use crate::game::{
    format_count, format_decimal, format_distance, group_thousands, GameState, UpgradeKind,
    ALL_UPGRADES,
};
use crate::net::{NetState, NetStatus, RailBoard, LEADERBOARD_ROWS};
use crate::save::SaveState;

// Heritage palette: bottled greens, dark walnut, aged parchment, oxblood and
// antique brass, drawn from late-nineteenth-century railway posters and ledgers.
const BG: Color = Color::srgb(0.078, 0.137, 0.110);
const WOOD: Color = Color::srgb(0.180, 0.129, 0.094);
const BRASS: Color = Color::srgb(0.824, 0.682, 0.388);
const BRASS_DEEP: Color = Color::srgb(0.612, 0.478, 0.227);
const FOOTER_DIM: Color = Color::srgb(0.663, 0.608, 0.494);

// Parchment panels and cards.
const PANEL: Color = Color::srgb(0.929, 0.882, 0.761);
const PANEL_LIGHT: Color = Color::srgb(0.961, 0.925, 0.835);
const PANEL_HOVER: Color = Color::srgb(0.984, 0.957, 0.886);
const PANEL_DIM: Color = Color::srgb(0.878, 0.827, 0.706);
const PANEL_PRESSED: Color = Color::srgb(0.910, 0.863, 0.753);
const CARD_BORDER: Color = Color::srgb(0.482, 0.357, 0.169);
const CARD_INNER: Color = Color::srgb(0.706, 0.604, 0.404);
const PAPER_EDGE: Color = Color::srgb(0.784, 0.710, 0.549);

// Sepia inks for use on paper.
const INK: Color = Color::srgb(0.165, 0.114, 0.075);
const INK_DARK: Color = Color::srgb(0.090, 0.059, 0.039);
const MUTED: Color = Color::srgb(0.353, 0.278, 0.200);
const DIM: Color = Color::srgb(0.478, 0.400, 0.298);

const EMBER: Color = Color::srgb(0.490, 0.145, 0.090);
const GOLD: Color = Color::srgb(0.486, 0.357, 0.125);
const GREEN: Color = Color::srgb(0.165, 0.353, 0.227);
const RED: Color = Color::srgb(0.549, 0.141, 0.110);

// The scene is a tinted Victorian railway lithograph.
const SKY: Color = Color::srgb(0.788, 0.682, 0.486);
const SKY_HORIZON: Color = Color::srgb(0.745, 0.498, 0.294);
const HILL_FAR: Color = Color::srgb(0.561, 0.478, 0.322);
const HILL_NEAR: Color = Color::srgb(0.369, 0.361, 0.231);
const TRACK_BASE: Color = Color::srgb(0.247, 0.184, 0.125);
const TRACK_RAIL: Color = Color::srgb(0.663, 0.514, 0.243);
const SLEEPER: Color = Color::srgb(0.322, 0.196, 0.122);
const STEAM: Color = Color::srgb(0.961, 0.925, 0.847);
const SUN: Color = Color::srgb(0.722, 0.290, 0.141);

const TRAIN_DARK: Color = Color::srgb(0.169, 0.129, 0.102);
const TRAIN_RED: Color = Color::srgb(0.494, 0.145, 0.098);
const TRAIN_METAL: Color = Color::srgb(0.718, 0.573, 0.294);
const OUTLINE: Color = Color::srgb(0.106, 0.071, 0.047);

const FURNACE_BRICK: Color = Color::srgb(0.435, 0.184, 0.129);
const FURNACE_BRICK_HOVER: Color = Color::srgb(0.502, 0.220, 0.149);
const FURNACE_BRICK_PRESSED: Color = Color::srgb(0.349, 0.141, 0.098);
const FURNACE_MORTAR: Color = Color::srgb(0.235, 0.122, 0.086);
const FURNACE_IRON: Color = Color::srgb(0.165, 0.141, 0.125);
const FIREBOX_DARK: Color = Color::srgb(0.063, 0.043, 0.035);
const FIRE_DEEP: Color = Color::srgb(0.639, 0.165, 0.063);
const FIRE_HOT: Color = Color::srgb(0.949, 0.639, 0.180);
const FIRE_CORE: Color = Color::srgb(1.0, 0.914, 0.651);
const COAL_LUMP: Color = Color::srgb(0.090, 0.075, 0.078);
const COAL_EDGE: Color = Color::srgb(0.290, 0.251, 0.235);

const SCENE_HEIGHT: f32 = 128.0;
const SCENE_BORDER: f32 = 3.0;
const SLEEPER_SPACING: f32 = 56.0;
const SLEEPERS_PER_STRIP: usize = 48;
const STRIP_WIDTH: f32 = SLEEPER_SPACING * SLEEPERS_PER_STRIP as f32;
const PIXELS_PER_METER: f64 = 12.0;
const CLOUD_SPAN: f32 = 1_600.0;

const HOLD_SHOVEL_INTERVAL: f32 = 0.12;
const FEEDBACK_SECONDS: f32 = 0.55;
const TOAST_SECONDS: f32 = 1.7;
const COAL_TOSS_FLIGHT: f32 = 0.36;

// ---------------------------------------------------------------------------
// Components and resources
// ---------------------------------------------------------------------------

#[derive(Resource, Clone)]
struct Fonts {
    display: Handle<Font>,
    heading: Handle<Font>,
    body: Handle<Font>,
    bold: Handle<Font>,
    italic: Handle<Font>,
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
struct FurnaceButton;

#[derive(Component)]
struct FurnaceFlame {
    phase: f32,
    speed: f32,
    height: f32,
    color: Color,
    alpha: f32,
}

#[derive(Component)]
struct FurnaceGlow;

#[derive(Component)]
struct CoalToss {
    delay: f32,
    start: Vec2,
    end: Vec2,
    arc: f32,
    spin: f32,
}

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
                animate_furnace,
                update_furnace_button,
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
        display: fonts.add(Font::from_bytes(
            include_bytes!("../assets/fonts/Rye-Regular.ttf").to_vec(),
        )),
        heading: fonts.add(Font::from_bytes(
            include_bytes!("../assets/fonts/Cinzel.ttf").to_vec(),
        )),
        body: fonts.add(Font::from_bytes(
            include_bytes!("../assets/fonts/OldStandard-Regular.ttf").to_vec(),
        )),
        bold: fonts.add(Font::from_bytes(
            include_bytes!("../assets/fonts/OldStandard-Bold.ttf").to_vec(),
        )),
        italic: fonts.add(Font::from_bytes(
            include_bytes!("../assets/fonts/OldStandard-Italic.ttf").to_vec(),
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

            root.spawn(Node {
                width: percent(100.0),
                height: percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(12.0)),
                row_gap: px(8.0),
                ..default()
            })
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
        });
}

fn spawn_header(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn((
        Node {
            width: percent(100.0),
            padding: UiRect {
                left: px(16.0),
                right: px(16.0),
                top: px(7.0),
                bottom: px(7.0),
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
                        font_size: FontSize::Px(28.0),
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
                            font_size: FontSize::Px(10.0),
                            weight: FontWeight::BOLD,
                            ..default()
                        },
                        TextColor(EMBER),
                        LetterSpacing::Px(2.2),
                    ));
                    stack.spawn((
                        Text::new("EST. 1887  ·  GRAND TRUNK RAILWAY"),
                        TextFont {
                            font: fonts.body.clone().into(),
                            font_size: FontSize::Px(10.5),
                            ..default()
                        },
                        TextColor(MUTED),
                        LetterSpacing::Px(0.5),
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
                        stack.spawn(heading_label("CALLSIGN", fonts, MUTED, 8.5));
                        stack.spawn(hud_text(
                            "ENGINEER",
                            &fonts.bold,
                            14.0,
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
                            9.5,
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
                        font_size: FontSize::Px(8.5),
                        weight: FontWeight::BOLD,
                        ..default()
                    },
                    TextColor(BRASS),
                    LetterSpacing::Px(1.3),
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
                    card.spawn(heading_label("DISTANCE", fonts, MUTED, 9.5));
                    card.spawn(hud_text("0 m", &fonts.bold, 30.0, INK, HudText::Distance));
                    spawn_ornament_rule(card, CARD_INNER);

                    card.spawn(Node {
                        width: percent(100.0),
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
                            col.spawn(heading_label("SPEED", fonts, MUTED, 8.0));
                            col.spawn(hud_text("0.0 m/s", &fonts.bold, 16.0, INK, HudText::Speed));
                        });

                        row.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::End,
                            row_gap: px(0.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn(heading_label("FARE", fonts, MUTED, 8.0));
                            col.spawn(hud_text("0", &fonts.bold, 16.0, GOLD, HudText::Fare));
                        });
                    });

                    spawn_ornament_rule(card, CARD_INNER);

                    card.spawn(Node {
                        width: percent(100.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(heading_label("FIREBOX COAL", fonts, MUTED, 8.0));
                        row.spawn(hud_text("0.0", &fonts.bold, 19.0, INK, HudText::Coal));
                    });
                    card.spawn((
                        Text::new("Dead fire - shovel coal!"),
                        TextFont {
                            font: fonts.italic.clone().into(),
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(RED),
                        HudText::Burn,
                    ));

                    spawn_ornament_rule(card, CARD_INNER);

                    card.spawn(hud_heading(
                        "NEXT - STATION 1 IN 1,000 m",
                        fonts,
                        8.5,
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
                        padding: UiRect::all(px(10.0)),
                        row_gap: px(3.0),
                        border: UiRect::all(px(2.0)),
                        border_radius: BorderRadius::all(px(3.0)),
                        ..default()
                    },
                    paper_style(),
                ))
                .with_children(|card| {
                    card.spawn(heading_label("RAIL BOARD", fonts, EMBER, 11.5));
                    spawn_ornament_rule(card, CARD_INNER);
                    card.spawn((
                        Text::new("Connecting to the depot..."),
                        TextFont {
                            font: fonts.italic.clone().into(),
                            font_size: FontSize::Px(10.5),
                            ..default()
                        },
                        TextColor(MUTED),
                        HudText::BoardSummary,
                    ));

                    for index in 0..LEADERBOARD_ROWS {
                        card.spawn((
                            Node {
                                width: percent(100.0),
                                height: px(22.0),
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
                                13.0,
                                DIM,
                                HudText::LeaderName(index),
                            ));
                            row.spawn(hud_text(
                                "",
                                &fonts.body,
                                12.0,
                                DIM,
                                HudText::LeaderDistance(index),
                            ));
                        });
                    }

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
                padding: UiRect::all(px(14.0)),
                row_gap: px(8.0),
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
                row.spawn(heading_label("FIREBOX", fonts, EMBER, 11.5));
                row.spawn((
                    Text::new("Keep her rolling"),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(12.0),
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
                height: px(24.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn(hud_heading(
                    "CLICK FURNACE OR PRESS SPACE TO STOKE",
                    fonts,
                    9.5,
                    MUTED,
                    HudText::Feedback,
                ));
            });

            card.spawn(Node {
                width: percent(100.0),
                column_gap: px(8.0),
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
                    Text::new("Click the furnace or hold SPACE  ·  1–5 buys upgrades"),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(DIM),
                ));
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
                    9.5,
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
                row_gap: px(1.0),
                padding: UiRect::all(px(8.0)),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(2.0)),
                ..default()
            },
            BackgroundColor(PANEL_DIM),
            BorderColor::all(CARD_INNER),
        ))
        .with_children(|tile| {
            tile.spawn(heading_label(label, fonts, MUTED, 8.5));
            tile.spawn(hud_text(value, &fonts.bold, 19.0, color, hud));
        });
}

fn spawn_upgrades_column(parent: &mut ChildSpawnerCommands, fonts: &Fonts) {
    parent
        .spawn((
            Node {
                width: px(446.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(10.0)),
                row_gap: px(6.0),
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
                row.spawn(heading_label("UPGRADES", fonts, EMBER, 11.5));
                row.spawn((
                    Text::new("Spend fare - never stop"),
                    TextFont {
                        font: fonts.italic.clone().into(),
                        font_size: FontSize::Px(11.5),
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
                row_gap: px(5.0),
                ..default()
            })
            .with_children(|list| {
                const ROMAN: [&str; 5] = ["I", "II", "III", "IV", "V"];
                for (index, kind) in ALL_UPGRADES.into_iter().enumerate() {
                    list.spawn((
                        Button,
                        ActivateOnPress,
                        Hovered::default(),
                        UpgradeButton(kind),
                        Node {
                            width: percent(100.0),
                            height: px(66.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(9.0),
                            padding: UiRect {
                                left: px(8.0),
                                right: px(9.0),
                                top: px(5.0),
                                bottom: px(5.0),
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
                                        font_size: FontSize::Px(13.0),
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
                                            font_size: FontSize::Px(14.5),
                                            weight: FontWeight::BOLD,
                                            ..default()
                                        },
                                        TextColor(INK),
                                        LetterSpacing::Px(0.5),
                                    ));
                                    row.spawn(hud_text(
                                        "LV 0",
                                        &fonts.bold,
                                        11.0,
                                        GOLD,
                                        HudText::UpgradeLevel(kind),
                                    ));
                                });
                                col.spawn((
                                    Text::new(kind.blurb()),
                                    TextFont {
                                        font: fonts.italic.clone().into(),
                                        font_size: FontSize::Px(12.0),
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
                                    15.0,
                                    GREEN,
                                    HudText::UpgradeCost(kind),
                                ));
                                col.spawn((
                                    Text::new(format!("BUY - {}", index + 1)),
                                    TextFont {
                                        font: fonts.heading.clone().into(),
                                        font_size: FontSize::Px(8.0),
                                        weight: FontWeight::MEDIUM,
                                        ..default()
                                    },
                                    TextColor(DIM),
                                    LetterSpacing::Px(1.0),
                                ));
                            });
                    });
                }
            });

            card.spawn((
                Text::new("Every upgrade repeats forever. The line has no end."),
                TextFont {
                    font: fonts.italic.clone().into(),
                    font_size: FontSize::Px(11.5),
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
            Text::new("SPACE hold - shovel   ·   1–5 - buy upgrade   ·   ESC - quit"),
            TextFont {
                font: fonts.heading.clone().into(),
                font_size: FontSize::Px(9.0),
                weight: FontWeight::MEDIUM,
                ..default()
            },
            TextColor(FOOTER_DIM),
            LetterSpacing::Px(1.1),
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
                font_size: FontSize::Px(9.5),
                weight: FontWeight::BOLD,
                ..default()
            },
            TextColor(BRASS),
            LetterSpacing::Px(1.8),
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
        row_gap: px(5.0),
        border: UiRect::all(px(2.0)),
        border_radius: BorderRadius::all(px(4.0)),
        ..default()
    }
}

fn paper_style() -> impl Bundle {
    (
        BackgroundColor(PANEL),
        BorderColor::all(CARD_BORDER),
        Outline::new(px(1.0), px(3.0), CARD_INNER),
        BoxShadow::new(
            Color::srgba(0.01, 0.015, 0.01, 0.45),
            px(0.0),
            px(3.0),
            px(0.0),
            px(8.0),
        ),
    )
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
        LetterSpacing::Px(0.3),
        hud,
    )
}

fn hud_heading(
    value: impl Into<String>,
    fonts: &Fonts,
    size: f32,
    color: Color,
    hud: HudText,
) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font: fonts.heading.clone().into(),
            font_size: FontSize::Px(size),
            weight: FontWeight::MEDIUM,
            ..default()
        },
        TextColor(color),
        LetterSpacing::Px((size * 0.13).clamp(0.8, 2.2)),
        hud,
    )
}

fn heading_label(value: &str, fonts: &Fonts, color: Color, size: f32) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font: fonts.heading.clone().into(),
            font_size: FontSize::Px(size),
            weight: FontWeight::BOLD,
            ..default()
        },
        TextColor(color),
        LetterSpacing::Px((size * 0.15).clamp(0.8, 2.2)),
    )
}

/// A nineteenth-century typographic rule: a hairline broken by a small lozenge.
fn spawn_ornament_rule(parent: &mut ChildSpawnerCommands, color: Color) {
    parent
        .spawn(Node {
            width: percent(100.0),
            height: px(7.0),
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

fn upgrade_color(kind: UpgradeKind) -> Color {
    match kind {
        UpgradeKind::Shovel => Color::srgb(0.530, 0.170, 0.110),
        UpgradeKind::Fire => Color::srgb(0.550, 0.350, 0.080),
        UpgradeKind::Wheels => Color::srgb(0.165, 0.353, 0.227),
        UpgradeKind::Stoker => Color::srgb(0.155, 0.280, 0.390),
        UpgradeKind::Conductor => Color::srgb(0.340, 0.170, 0.350),
    }
}

// ---------------------------------------------------------------------------
// Input and observers
// ---------------------------------------------------------------------------

fn on_activate(
    activate: On<Activate>,
    furnace_buttons: Query<(), With<FurnaceButton>>,
    upgrade_buttons: Query<&UpgradeButton>,
    mut game: ResMut<GameState>,
    mut fx: ResMut<ShovelFx>,
    mut toast: ResMut<Toast>,
    mut net: ResMut<NetState>,
) {
    if furnace_buttons.contains(activate.entity) {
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

type FurnaceButtonQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Hovered,
        Has<Pressed>,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
        &'static mut UiTransform,
    ),
    (With<FurnaceButton>, Without<UpgradeButton>),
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

fn update_furnace_button(fx: Res<ShovelFx>, mut buttons: FurnaceButtonQuery) {
    let pulse = 1.0 + 0.02 * fx.pulse;
    for (hovered, pressed, mut bg, mut border, mut transform) in &mut buttons {
        let color = if pressed {
            FURNACE_BRICK_PRESSED
        } else if hovered.get() {
            FURNACE_BRICK_HOVER
        } else {
            FURNACE_BRICK
        };
        set_bg(&mut bg, color);
        border.set_all(if pressed {
            BRASS
        } else if hovered.get() {
            BRASS.with_alpha(0.82)
        } else {
            INK_DARK
        });
        let scale = if pressed {
            Vec2::splat(0.985)
        } else {
            Vec2::splat(pulse)
        };
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

type FurnaceFlameQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static FurnaceFlame,
        &'static mut BackgroundColor,
        &'static mut UiTransform,
    ),
    (With<FurnaceFlame>, Without<FurnaceGlow>, Without<CoalToss>),
>;

type FurnaceGlowQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut BackgroundColor,
    (With<FurnaceGlow>, Without<FurnaceFlame>, Without<CoalToss>),
>;

type CoalTossQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static CoalToss,
        &'static mut Node,
        &'static mut UiTransform,
    ),
    (With<CoalToss>, Without<FurnaceFlame>, Without<FurnaceGlow>),
>;

fn animate_furnace(
    time: Res<Time>,
    game: Res<GameState>,
    fx: Res<ShovelFx>,
    mut flames: FurnaceFlameQuery,
    mut glows: FurnaceGlowQuery,
    mut tosses: CoalTossQuery,
) {
    let elapsed = time.elapsed_secs();
    let burning = game.is_burning();
    let boost = fx.pulse;

    for (flame, mut bg, mut transform) in &mut flames {
        if !burning {
            if transform.scale != Vec2::ZERO {
                transform.scale = Vec2::ZERO;
            }
            set_bg(&mut bg, flame.color.with_alpha(0.0));
            continue;
        }
        let wave = (elapsed * flame.speed + flame.phase).sin();
        let flicker = (elapsed * flame.speed * 1.7 + flame.phase * 2.0).sin();
        let scale_y = (0.84 + 0.16 * wave + 0.05 * flicker + 0.22 * boost).max(0.05);
        let scale_x = (0.94 + 0.06 * flicker + 0.10 * boost).max(0.05);
        let anchor_y = -flame.height * 0.5 * (scale_y - 1.0);
        let translation = Val2::px(flicker * 2.2, anchor_y - boost * 2.0);
        if transform.translation != translation {
            transform.translation = translation;
        }
        let rotation = Rot2::radians(wave * 0.08);
        if transform.rotation != rotation {
            transform.rotation = rotation;
        }
        let scale = Vec2::new(scale_x, scale_y);
        if transform.scale != scale {
            transform.scale = scale;
        }
        let alpha = (flame.alpha * (0.82 + 0.18 * wave) + 0.15 * boost).clamp(0.0, 1.0);
        set_bg(&mut bg, flame.color.with_alpha(alpha));
    }

    for mut bg in &mut glows {
        let alpha = if burning {
            0.34 + 0.08 * (elapsed * 4.5).sin() + 0.28 * boost
        } else {
            0.05
        };
        set_bg(&mut bg, FIRE_DEEP.with_alpha(alpha.clamp(0.0, 0.75)));
    }

    let progress = if fx.duration > 0.0 {
        (1.0 - fx.timer / fx.duration).clamp(0.0, 1.0)
    } else {
        1.0
    };
    for (toss, mut node, mut transform) in &mut tosses {
        let local_start = toss.delay;
        let local_end = toss.delay + COAL_TOSS_FLIGHT;
        let active = fx.timer > 0.0 && progress >= local_start && progress <= local_end;
        if !active {
            if transform.scale != Vec2::ZERO {
                transform.scale = Vec2::ZERO;
            }
            continue;
        }
        let u = ((progress - local_start) / COAL_TOSS_FLIGHT).clamp(0.0, 1.0);
        let x = toss.start.x + (toss.end.x - toss.start.x) * u;
        let y = toss.start.y + (toss.end.y - toss.start.y) * u
            - toss.arc * (std::f32::consts::PI * u).sin();
        let left = percent(x);
        let top = percent(y);
        if node.left != left {
            node.left = left;
        }
        if node.top != top {
            node.top = top;
        }
        let scale = if u > 0.85 {
            ((1.0 - u) / 0.15).max(0.0)
        } else {
            0.9 + 0.1 * (u * std::f32::consts::PI).sin()
        };
        let scale_vec = Vec2::splat(scale);
        if transform.scale != scale_vec {
            transform.scale = scale_vec;
        }
        let rotation = Rot2::radians(toss.spin * u);
        if transform.rotation != rotation {
            transform.rotation = rotation;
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
            EMBER
        } else if hovered.get() && affordable {
            GOLD
        } else if affordable {
            GREEN.with_alpha(0.70)
        } else {
            CARD_INNER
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
                            "Burning - {}s of fire left",
                            format_decimal(game.coal_seconds_left(), 1)
                        ),
                    );
                    set_color(&mut color, GOLD);
                } else {
                    set_text(&mut text, "Dead fire - shovel coal!");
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
                set_color(&mut color, BRASS);
            }
            HudText::Feedback => {
                if fx.timer > 0.0 {
                    let alpha = (fx.timer / fx.duration).clamp(0.0, 1.0);
                    set_text(&mut text, format!("+{} COAL", format_decimal(fx.amount, 1)));
                    set_color(&mut color, GOLD.with_alpha(alpha));
                } else {
                    set_text(&mut text, "CLICK FURNACE OR PRESS SPACE TO STOKE");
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
                    NetStatus::Offline => "Local run - not on the board".to_string(),
                    NetStatus::Connecting => "Connecting to the depot...".to_string(),
                    NetStatus::Retrying => "Server offline - playing locally".to_string(),
                    NetStatus::Online if net.merged => {
                        format!("{} engineers on the line", board.rows.len())
                    }
                    NetStatus::Online => "Syncing...".to_string(),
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
                        format!("You: #{} - {}", rank + 1, format_distance(row.distance)),
                    );
                    set_color(&mut color, GOLD);
                }
                None if net.syncing() => {
                    set_text(
                        &mut text,
                        format!("You: not synced yet - {}", format_distance(game.distance)),
                    );
                    set_color(&mut color, MUTED);
                }
                None => {
                    set_text(
                        &mut text,
                        format!("You: {} (local)", format_distance(game.distance)),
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
