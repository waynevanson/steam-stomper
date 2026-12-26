//! UI entity spawning: builds the screen hierarchy and the furnace entities.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use bevy::ui::Display;
use bevy::ui_widgets::{ActivateOnPress, Button};

use crate::net::LEADERBOARD_ROWS;
use crate::simulation::FireSimulation;

use super::cab;
use super::components::{
    FurnaceButton, GamePage, HudText, LeaveLobbyButton, LobbyButton, LobbyField, LobbyPage,
    LobbyRow, LobbyText, LobbyVisibilityButton, NetStatusDot, OptionsAction, OptionsOverlay,
    StationBarFill,
};
use super::resources::Fonts;
use super::style::*;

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
                spawn_stats(page, &fonts);
                spawn_furnace_panel(page, &fonts, &fire_texture);
                spawn_footer(page, &fonts);
            });

            spawn_lobby_page(root, &fonts);
            spawn_options_overlay(root, &fonts);
        });

    #[cfg(debug_assertions)]
    crate::dev::spawn_window(&mut commands, &fonts);
}

fn spawn_stats(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn((card_node(), paper_style()))
        .with_children(|card| {
            card.spawn(Node {
                width: percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(6.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn(Node {
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(0.0),
                    ..default()
                })
                .with_children(|col| {
                    col.spawn(heading_label("DISTANCE", fonts, MUTED, 17.0));
                    col.spawn(hud_text("0 m", &fonts.bold, 40.0, INK, HudText::Distance));
                });

                row.spawn(Node {
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    column_gap: px(6.0),
                    ..default()
                })
                .with_children(|stats| {
                    stats
                        .spawn(Node {
                            flex_shrink: 0.0,
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::End,
                            row_gap: px(0.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn(heading_label("SPEED", fonts, MUTED, 17.0));
                            col.spawn(hud_text("0.0 m/s", &fonts.bold, 25.0, INK, HudText::Speed));
                        });
                    stats
                        .spawn(Node {
                            flex_shrink: 0.0,
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::End,
                            row_gap: px(0.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn(heading_label("FARE", fonts, MUTED, 17.0));
                            col.spawn(hud_text("0", &fonts.bold, 25.0, GOLD, HudText::Fare));
                        });
                });

                row.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0.0),
                    min_width: px(0.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::End,
                    row_gap: px(2.0),
                    ..default()
                })
                .with_children(|station| {
                    station.spawn((
                        hud_heading(
                            "NEXT - STATION 1 IN 1,000 m",
                            fonts,
                            8.0,
                            MUTED,
                            HudText::Station,
                        ),
                        TextLayout::new(Justify::End, LineBreak::WordBoundary),
                    ));
                    station
                        .spawn((
                            Node {
                                width: percent(100.0),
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
            padding: UiRect::all(px(6.0)),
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
                border: UiRect::all(px(2.0)),
                border_radius: BorderRadius::all(px(8.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(FURNACE_CAB),
            BorderColor::all(INK_DARK),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.35),
                px(0.0),
                px(2.0),
                px(0.0),
                px(5.0),
            ),
        ))
        .with_children(|button| cab::spawn_furnace_scene(button, fonts, fire_texture));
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
                card.spawn(Node {
                    width: percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(6.0),
                    ..default()
                })
                .with_children(|row| {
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
