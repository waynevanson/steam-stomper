//! Options and lobby activation observers plus shared feedback handling.

use bevy::prelude::*;
use bevy::ui::Display;
use bevy::ui_widgets::Activate;

use crate::net::{LobbyBoard, NetState, ReducerFeedback, StdbConn};
use crate::save::SaveState;
#[cfg(debug_assertions)]
use crate::simulation::SimulationControl;

use super::super::components::{LobbyButton, OptionsAction, OptionsOverlay};
use super::super::resources::{LobbyUi, OptionsUi, Toast};
use super::helpers::set_display;

pub(in crate::ui) fn update_options_ui(
    options: Res<OptionsUi>,
    mut overlays: Query<&mut Node, With<OptionsOverlay>>,
) {
    let display = if options.open {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut overlays {
        set_display(&mut node, display);
    }
}

pub(in crate::ui) fn on_options_activate(
    activate: On<Activate>,
    buttons: Query<&OptionsAction>,
    mut options: ResMut<OptionsUi>,
) {
    let Ok(action) = buttons.get(activate.entity) else {
        return;
    };
    options.open = matches!(*action, OptionsAction::Open);
}

#[allow(clippy::too_many_arguments)]
pub(in crate::ui) fn on_lobby_activate(
    activate: On<Activate>,
    buttons: Query<&LobbyButton>,
    mut ui: ResMut<LobbyUi>,
    state: Res<NetState>,
    save: Res<SaveState>,
    board: Res<LobbyBoard>,
    conn: Option<Res<StdbConn>>,
    feedback: Res<ReducerFeedback>,
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    match *button {
        LobbyButton::Focus(field) => {
            ui.focus = Some(field);
        }
        LobbyButton::Leave => {
            if !state.in_lobby() {
                return;
            }
            if let Some(conn) = conn.as_deref() {
                crate::net::leave_lobby(conn, &feedback);
            }
        }
        LobbyButton::Create => {
            if !state.show_lobby_browser() {
                return;
            }
            if let Some(conn) = conn.as_deref() {
                crate::net::create_lobby(
                    conn,
                    &feedback,
                    ui.name.clone(),
                    save.callsign.clone(),
                    ui.is_public,
                );
            }
        }
        LobbyButton::Visibility(is_public) => {
            ui.is_public = is_public;
        }
        LobbyButton::JoinCode => {
            if !state.show_lobby_browser() {
                return;
            }
            if let Some(conn) = conn.as_deref() {
                crate::net::join_lobby(
                    conn,
                    &feedback,
                    ui.join_code.clone(),
                    save.callsign.clone(),
                );
            }
        }
        LobbyButton::JoinRow(index) => {
            if !state.show_lobby_browser() {
                return;
            }
            if let Some(lobby) = board.sorted_lobbies().get(index) {
                if let Some(conn) = conn.as_deref() {
                    crate::net::join_lobby(
                        conn,
                        &feedback,
                        lobby.code.clone(),
                        save.callsign.clone(),
                    );
                }
            }
        }
    }
}

pub(in crate::ui) fn show_feedback(
    feedback: Res<ReducerFeedback>,
    #[cfg(debug_assertions)] control: Res<SimulationControl>,
    mut toast: ResMut<Toast>,
) {
    #[cfg(debug_assertions)]
    if control.is_paused() {
        return;
    }
    for message in feedback.drain_errors() {
        toast.show(message, false);
    }
}
