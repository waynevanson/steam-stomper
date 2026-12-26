//! Options overlay: lobby status, crew board, and the shared menu button.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use bevy::ui::Display;
use bevy::ui_widgets::{ActivateOnPress, Button};

use crate::net::LEADERBOARD_ROWS;

use super::components::{
    HudText, LeaveLobbyButton, LobbyButton, NetStatusDot, OptionsAction, OptionsOverlay,
};
use super::resources::Fonts;
use super::style::*;

pub(super) fn spawn_menu_button(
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

pub(super) fn spawn_options_overlay(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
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
