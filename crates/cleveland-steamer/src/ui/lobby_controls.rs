//! Reusable controls for the depot lobby browser: fields, toggles, buttons.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use bevy::ui_widgets::{ActivateOnPress, Button};

use super::components::{LobbyButton, LobbyField, LobbyText, LobbyVisibilityButton, OptionsAction};
use super::options::spawn_menu_button;
use super::resources::Fonts;
use super::style::*;

pub(super) fn spawn_lobby_field(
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

pub(super) fn spawn_visibility_button(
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

pub(super) fn spawn_lobby_button(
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

pub(super) fn spawn_lobby_footer(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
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
