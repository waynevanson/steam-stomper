//! Shovel input, keyboard navigation, window close, and quit handling.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bevy::window::{PrimaryWindow, WindowCloseRequested};

use crate::game::GameState;
use crate::net::{NetState, ReducerFeedback, StdbConn};
use crate::save::SaveState;
#[cfg(debug_assertions)]
use crate::simulation::SimulationControl;

use super::super::components::{FurnaceButton, LobbyField};
use super::super::resources::{LobbyUi, OptionsUi, Toast};

const HOLD_SHOVEL_INTERVAL: f32 = 0.12;

#[allow(clippy::too_many_arguments)]
pub(in crate::ui) fn on_activate(
    activate: On<Activate>,
    furnace_buttons: Query<(), With<FurnaceButton>>,
    state: Res<NetState>,
    #[cfg(debug_assertions)] control: Res<SimulationControl>,
    mut game: ResMut<GameState>,
    mut toast: ResMut<Toast>,
    conn: Option<Res<StdbConn>>,
    feedback: Res<ReducerFeedback>,
) {
    if !state.can_play() {
        return;
    }
    #[cfg(debug_assertions)]
    if control.is_paused() {
        return;
    }
    if furnace_buttons.contains(activate.entity) {
        shovel_once(&mut game, &mut toast, &state, conn.as_deref(), &feedback);
    }
}

fn shovel_once(
    game: &mut GameState,
    toast: &mut Toast,
    state: &NetState,
    conn: Option<&StdbConn>,
    feedback: &ReducerFeedback,
) {
    match game.shovel() {
        Ok(_) => {
            if state.in_lobby() {
                if let Some(conn) = conn {
                    crate::net::shovel(conn, feedback);
                }
            }
        }
        Err(message) => toast.show(message, false),
    }
}

#[allow(clippy::too_many_arguments)]
pub(in crate::ui) fn keyboard_input(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut hold: Local<f32>,
    state: Res<NetState>,
    #[cfg(debug_assertions)] control: Res<SimulationControl>,
    options: Res<OptionsUi>,
    primary: Query<&Window, With<PrimaryWindow>>,
    mut game: ResMut<GameState>,
    mut toast: ResMut<Toast>,
    conn: Option<Res<StdbConn>>,
    feedback: Res<ReducerFeedback>,
) {
    let primary_focused = primary.iter().next().is_some_and(|window| window.focused);
    #[cfg(debug_assertions)]
    let paused = control.is_paused();
    #[cfg(not(debug_assertions))]
    let paused = false;
    if !state.can_play() || paused || !primary_focused || options.open {
        *hold = 0.0;
        return;
    }

    let mut shovels = 0u32;
    if keys.just_pressed(KeyCode::Space) {
        match game.shovel() {
            Ok(_) => shovels = 1,
            Err(message) => toast.show(message, false),
        }
        *hold = 0.0;
    } else if keys.pressed(KeyCode::Space) {
        *hold += time.delta_secs();
        while *hold >= HOLD_SHOVEL_INTERVAL {
            *hold -= HOLD_SHOVEL_INTERVAL;
            match game.shovel() {
                Ok(_) => shovels += 1,
                Err(_) => {
                    *hold = 0.0;
                    break;
                }
            }
        }
    } else {
        *hold = 0.0;
    }
    if let Some(conn) = conn.as_deref().filter(|_| shovels > 0 && state.in_lobby()) {
        for _ in 0..shovels {
            crate::net::shovel(conn, &feedback);
        }
    }
}

pub(in crate::ui) fn quit_on_escape(
    keys: Res<ButtonInput<KeyCode>>,
    mut options: ResMut<OptionsUi>,
    mut exit: MessageWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        if options.open {
            options.open = false;
        } else {
            exit.write(AppExit::Success);
        }
    }
}

pub(in crate::ui) fn close_primary_window(
    mut requests: MessageReader<WindowCloseRequested>,
    primary: Query<(), With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) {
    for request in requests.read() {
        if primary.contains(request.window) {
            exit.write(AppExit::Success);
        }
    }
}

const TEXT_KEYS: &[(KeyCode, char)] = &[
    (KeyCode::KeyA, 'A'),
    (KeyCode::KeyB, 'B'),
    (KeyCode::KeyC, 'C'),
    (KeyCode::KeyD, 'D'),
    (KeyCode::KeyE, 'E'),
    (KeyCode::KeyF, 'F'),
    (KeyCode::KeyG, 'G'),
    (KeyCode::KeyH, 'H'),
    (KeyCode::KeyI, 'I'),
    (KeyCode::KeyJ, 'J'),
    (KeyCode::KeyK, 'K'),
    (KeyCode::KeyL, 'L'),
    (KeyCode::KeyM, 'M'),
    (KeyCode::KeyN, 'N'),
    (KeyCode::KeyO, 'O'),
    (KeyCode::KeyP, 'P'),
    (KeyCode::KeyQ, 'Q'),
    (KeyCode::KeyR, 'R'),
    (KeyCode::KeyS, 'S'),
    (KeyCode::KeyT, 'T'),
    (KeyCode::KeyU, 'U'),
    (KeyCode::KeyV, 'V'),
    (KeyCode::KeyW, 'W'),
    (KeyCode::KeyX, 'X'),
    (KeyCode::KeyY, 'Y'),
    (KeyCode::KeyZ, 'Z'),
    (KeyCode::Digit0, '0'),
    (KeyCode::Digit1, '1'),
    (KeyCode::Digit2, '2'),
    (KeyCode::Digit3, '3'),
    (KeyCode::Digit4, '4'),
    (KeyCode::Digit5, '5'),
    (KeyCode::Digit6, '6'),
    (KeyCode::Digit7, '7'),
    (KeyCode::Digit8, '8'),
    (KeyCode::Digit9, '9'),
    (KeyCode::Numpad0, '0'),
    (KeyCode::Numpad1, '1'),
    (KeyCode::Numpad2, '2'),
    (KeyCode::Numpad3, '3'),
    (KeyCode::Numpad4, '4'),
    (KeyCode::Numpad5, '5'),
    (KeyCode::Numpad6, '6'),
    (KeyCode::Numpad7, '7'),
    (KeyCode::Numpad8, '8'),
    (KeyCode::Numpad9, '9'),
    (KeyCode::Space, ' '),
    (KeyCode::Minus, '-'),
];

pub(in crate::ui) fn lobby_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<NetState>,
    options: Res<OptionsUi>,
    mut ui: ResMut<LobbyUi>,
    save: Res<SaveState>,
    conn: Option<Res<StdbConn>>,
    feedback: Res<ReducerFeedback>,
) {
    if !state.show_lobby_browser() || options.open {
        return;
    }
    let Some(field) = ui.focus else {
        return;
    };

    if keys.just_pressed(KeyCode::Backspace) {
        match field {
            LobbyField::Name => {
                ui.name.pop();
            }
            LobbyField::Code => {
                ui.join_code.pop();
            }
        }
    }
    if keys.just_pressed(KeyCode::Enter) {
        if let Some(conn) = conn.as_deref() {
            match field {
                LobbyField::Name => crate::net::create_lobby(
                    conn,
                    &feedback,
                    ui.name.clone(),
                    save.callsign.clone(),
                    ui.is_public,
                ),
                LobbyField::Code => crate::net::join_lobby(
                    conn,
                    &feedback,
                    ui.join_code.clone(),
                    save.callsign.clone(),
                ),
            }
        }
    }
    for &(key, ch) in TEXT_KEYS {
        if !keys.just_pressed(key) {
            continue;
        }
        if field == LobbyField::Code && !ch.is_ascii_alphanumeric() {
            continue;
        }
        let (value, max_len) = match field {
            LobbyField::Name => (&mut ui.name, 24),
            LobbyField::Code => (&mut ui.join_code, 8),
        };
        if value.chars().count() < max_len {
            value.push(ch);
        }
    }
}
