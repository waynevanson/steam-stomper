//! Depot lobby browser updates: visibility, rows, fields, and status text.

use bevy::prelude::*;
use bevy::ui::Display;

use crate::game::format_distance;
use crate::net::{LobbyBoard, NetState, NetStatus};

use super::super::components::{
    GamePage, LeaveLobbyButton, LobbyField, LobbyPage, LobbyRow, LobbyText, LobbyVisibilityButton,
};
use super::super::resources::{LobbyUi, Toast};
use super::super::style::*;
use super::super::MAX_LOBBY_ROWS;
use super::helpers::{set_bg, set_border, set_color, set_display, set_text};

type LobbyPageQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<LobbyPage>,
        Without<GamePage>,
        Without<LobbyRow>,
        Without<LeaveLobbyButton>,
    ),
>;

type GamePageQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<GamePage>,
        Without<LobbyPage>,
        Without<LobbyRow>,
        Without<LeaveLobbyButton>,
    ),
>;

type LeaveLobbyButtonQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<LeaveLobbyButton>,
        Without<LobbyPage>,
        Without<GamePage>,
        Without<LobbyRow>,
    ),
>;

type LobbyRowQuery<'w, 's> = Query<
    'w,
    's,
    (&'static LobbyRow, &'static mut Node),
    (
        Without<LobbyPage>,
        Without<GamePage>,
        Without<LeaveLobbyButton>,
    ),
>;

#[allow(clippy::too_many_arguments)]
pub(in crate::ui) fn update_lobby_ui(
    state: Res<NetState>,
    board: Res<LobbyBoard>,
    ui: Res<LobbyUi>,
    toast: Res<Toast>,
    mut lobby_pages: LobbyPageQuery,
    mut game_pages: GamePageQuery,
    mut leave_buttons: LeaveLobbyButtonQuery,
    mut rows: LobbyRowQuery,
    mut visibility_buttons: Query<(
        &LobbyVisibilityButton,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut texts: Query<(&LobbyText, &mut Text, &mut TextColor)>,
) {
    let show_browser = state.show_lobby_browser();
    for mut node in &mut lobby_pages {
        set_display(
            &mut node,
            if show_browser {
                Display::Flex
            } else {
                Display::None
            },
        );
    }
    for mut node in &mut game_pages {
        set_display(
            &mut node,
            if show_browser {
                Display::None
            } else {
                Display::Flex
            },
        );
    }
    let show_leave = state.in_lobby();
    for mut node in &mut leave_buttons {
        set_display(
            &mut node,
            if show_leave {
                Display::Flex
            } else {
                Display::None
            },
        );
    }

    let lobbies = board.sorted_lobbies();
    for (row, mut node) in &mut rows {
        let visible = show_browser && row.0 < lobbies.len() && row.0 < MAX_LOBBY_ROWS;
        set_display(
            &mut node,
            if visible {
                Display::Flex
            } else {
                Display::None
            },
        );
    }

    for (option, mut bg, mut border) in &mut visibility_buttons {
        let selected = option.0 == ui.is_public;
        set_bg(&mut bg, if selected { PANEL_LIGHT } else { PANEL_DIM });
        set_border(&mut border, if selected { CARD_BORDER } else { CARD_INNER });
    }

    for (label, mut text, mut color) in &mut texts {
        match *label {
            LobbyText::Input(field) => {
                let (value, placeholder, focused) = match field {
                    LobbyField::Name => (
                        &ui.name,
                        "LOBBY NAME (OPTIONAL)",
                        ui.focus == Some(LobbyField::Name),
                    ),
                    LobbyField::Code => (
                        &ui.join_code,
                        "JOIN CODE",
                        ui.focus == Some(LobbyField::Code),
                    ),
                };
                let shown = if value.is_empty() {
                    placeholder.to_string()
                } else if focused {
                    format!("{value}_")
                } else {
                    value.clone()
                };
                set_text(&mut text, shown);
                set_color(
                    &mut color,
                    if focused {
                        EMBER
                    } else if value.is_empty() {
                        DIM
                    } else {
                        INK
                    },
                );
            }
            LobbyText::Status => {
                if toast.timer > 0.0 {
                    set_text(&mut text, toast.message.clone());
                    set_color(&mut color, if toast.ok { GREEN } else { RED });
                } else {
                    let message = match state.status {
                        NetStatus::Connecting => "Connecting to the depot...".to_string(),
                        NetStatus::Retrying => "Server offline - retrying...".to_string(),
                        NetStatus::Online => "Choose a public game or create your own.".to_string(),
                        NetStatus::Offline => "Playing offline solo.".to_string(),
                    };
                    set_text(&mut text, message);
                    set_color(&mut color, MUTED);
                }
            }
            LobbyText::BoardEmpty => {
                if lobbies.is_empty() {
                    set_text(
                        &mut text,
                        "No public trains are boarding yet - start the first game.",
                    );
                    set_color(&mut color, MUTED);
                } else {
                    set_text(
                        &mut text,
                        "Click a public lobby to join its crew, or enter a private code.",
                    );
                    set_color(&mut color, DIM);
                }
            }
            LobbyText::RowName(index) => {
                if let Some(lobby) = lobbies.get(index) {
                    set_text(
                        &mut text,
                        format!("{}  ·  {}", lobby.name.to_uppercase(), lobby.code),
                    );
                    set_color(&mut color, INK);
                } else {
                    set_text(&mut text, "");
                    set_color(&mut color, DIM);
                }
            }
            LobbyText::RowMeta(index) => {
                if let Some(lobby) = lobbies.get(index) {
                    set_text(
                        &mut text,
                        format!(
                            "{} · {} crew",
                            format_distance(lobby.distance),
                            board.member_count(&lobby.code)
                        ),
                    );
                    set_color(&mut color, MUTED);
                } else {
                    set_text(&mut text, "");
                    set_color(&mut color, DIM);
                }
            }
            LobbyText::Visibility(is_public) => {
                let selected = is_public == ui.is_public;
                set_text(&mut text, if is_public { "PUBLIC" } else { "PRIVATE" });
                set_color(&mut color, if selected { EMBER } else { MUTED });
            }
        }
    }
}
