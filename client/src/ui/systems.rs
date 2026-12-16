//! UI systems: input, observers, simulation, animation, and HUD updates.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::{Display, Pressed};
use bevy::ui_widgets::Activate;

use crate::game::{
    format_count, format_decimal, format_distance, group_thousands, FireStatus, GameState,
    UpgradeKind, AIRFLOW_CAPACITY, BOILER_CAPACITY, EVEN_FIRE_HEAT, FIREBOX_COAL_CAPACITY,
    FIREBOX_OVERFEED, KINDLE_COAL_MAX, TENDER_CAPACITY,
};
use crate::net::{LobbyBoard, NetState, NetStatus, ReducerFeedback, StdbConn};
use crate::save::SaveState;

use super::components::{
    ActionButton, Cloud, CoalToss, FurnaceButton, FurnaceFlame, FurnaceGlow, GamePage, GaugeKind,
    GaugePart, GaugeRole, HudText, LeaveLobbyButton, LobbyButton, LobbyField, LobbyPage, LobbyRow,
    LobbyText, LobbyVisibilityButton, NetStatusDot, SmokePuff, StationBarFill, TrackLayer,
    TrainRoot, UpgradeButton, Wheel,
};
use super::resources::{LobbyUi, ShovelFx, Toast};
use super::style::*;
use super::MAX_LOBBY_ROWS;

// ---------------------------------------------------------------------------
// Input and observers
// ---------------------------------------------------------------------------

const HOLD_SHOVEL_INTERVAL: f32 = 0.12;
const COAL_TOSS_FLIGHT: f32 = 0.36;

#[allow(clippy::too_many_arguments)]
pub(super) fn on_activate(
    activate: On<Activate>,
    furnace_buttons: Query<(), With<FurnaceButton>>,
    action_buttons: Query<&ActionButton>,
    upgrade_buttons: Query<&UpgradeButton>,
    state: Res<NetState>,
    mut game: ResMut<GameState>,
    mut fx: ResMut<ShovelFx>,
    mut toast: ResMut<Toast>,
    conn: Option<Res<StdbConn>>,
    feedback: Res<ReducerFeedback>,
) {
    if !state.can_play() {
        return;
    }
    if furnace_buttons.contains(activate.entity) {
        shovel_once(
            &mut game,
            &mut fx,
            &mut toast,
            &state,
            conn.as_deref(),
            &feedback,
        );
    } else if let Ok(action) = action_buttons.get(activate.entity) {
        match *action {
            ActionButton::Water => {
                add_water_once(&mut game, &mut toast, &state, conn.as_deref(), &feedback)
            }
            ActionButton::Air => {
                add_air_once(&mut game, &mut toast, &state, conn.as_deref(), &feedback)
            }
            ActionButton::Vent => {
                vent_air_once(&mut game, &mut toast, &state, conn.as_deref(), &feedback)
            }
            ActionButton::Kindle => {
                kindle_once(&mut game, &mut toast, &state, conn.as_deref(), &feedback)
            }
        }
    } else if let Ok(upgrade) = upgrade_buttons.get(activate.entity) {
        try_purchase(
            upgrade.0,
            &mut game,
            &mut toast,
            &state,
            conn.as_deref(),
            &feedback,
        );
    }
}

fn shovel_once(
    game: &mut GameState,
    fx: &mut ShovelFx,
    toast: &mut Toast,
    state: &NetState,
    conn: Option<&StdbConn>,
    feedback: &ReducerFeedback,
) {
    match game.shovel() {
        Ok(amount) => {
            fx.trigger(amount);
            if state.in_lobby() {
                if let Some(conn) = conn {
                    crate::net::shovel(conn, feedback);
                }
            }
        }
        Err(message) => toast.show(message, false),
    }
}

fn add_water_once(
    game: &mut GameState,
    toast: &mut Toast,
    state: &NetState,
    conn: Option<&StdbConn>,
    feedback: &ReducerFeedback,
) {
    match game.add_water() {
        Ok(amount) => {
            toast.show(
                format!("Added {} water to the boiler", format_decimal(amount, 0)),
                true,
            );
            if state.in_lobby() {
                if let Some(conn) = conn {
                    crate::net::add_water(conn, feedback);
                }
            }
        }
        Err(message) => toast.show(message, false),
    }
}

fn add_air_once(
    game: &mut GameState,
    toast: &mut Toast,
    state: &NetState,
    conn: Option<&StdbConn>,
    feedback: &ReducerFeedback,
) {
    match game.add_air() {
        Ok(_) => {
            toast.show(
                format!("Damper opened to {}%", format_decimal(game.air, 0)),
                true,
            );
            if state.in_lobby() {
                if let Some(conn) = conn {
                    crate::net::add_air(conn, feedback);
                }
            }
        }
        Err(message) => toast.show(message, false),
    }
}

fn vent_air_once(
    game: &mut GameState,
    toast: &mut Toast,
    state: &NetState,
    conn: Option<&StdbConn>,
    feedback: &ReducerFeedback,
) {
    match game.vent_air() {
        Ok(_) => {
            toast.show(
                format!("Damper closed to {}%", format_decimal(game.air, 0)),
                true,
            );
            if state.in_lobby() {
                if let Some(conn) = conn {
                    crate::net::vent_air(conn, feedback);
                }
            }
        }
        Err(message) => toast.show(message, false),
    }
}

fn kindle_once(
    game: &mut GameState,
    toast: &mut Toast,
    state: &NetState,
    conn: Option<&StdbConn>,
    feedback: &ReducerFeedback,
) {
    match game.kindle() {
        Ok(()) => {
            toast.show("Wool and oily rags lit the firebox", true);
            if state.in_lobby() {
                if let Some(conn) = conn {
                    crate::net::kindle(conn, feedback);
                }
            }
        }
        Err(message) => toast.show(message, false),
    }
}

fn try_purchase(
    kind: UpgradeKind,
    game: &mut GameState,
    toast: &mut Toast,
    state: &NetState,
    conn: Option<&StdbConn>,
    feedback: &ReducerFeedback,
) {
    if !state.can_play() {
        return;
    }
    if game.buy_upgrade(kind) {
        toast.show(
            format!("{} is now level {}", kind.name(), game.level(kind)),
            true,
        );
        if state.in_lobby() {
            if let Some(conn) = conn {
                crate::net::buy_upgrade(conn, feedback, kind);
            }
        }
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

#[allow(clippy::too_many_arguments)]
pub(super) fn keyboard_input(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut hold: Local<f32>,
    state: Res<NetState>,
    mut game: ResMut<GameState>,
    mut fx: ResMut<ShovelFx>,
    mut toast: ResMut<Toast>,
    conn: Option<Res<StdbConn>>,
    feedback: Res<ReducerFeedback>,
) {
    if !state.can_play() {
        *hold = 0.0;
        return;
    }
    if keys.just_pressed(KeyCode::KeyW) {
        add_water_once(&mut game, &mut toast, &state, conn.as_deref(), &feedback);
    }
    if keys.just_pressed(KeyCode::KeyK) {
        kindle_once(&mut game, &mut toast, &state, conn.as_deref(), &feedback);
    }
    if keys.just_pressed(KeyCode::KeyA) {
        add_air_once(&mut game, &mut toast, &state, conn.as_deref(), &feedback);
    }
    if keys.just_pressed(KeyCode::KeyS) {
        vent_air_once(&mut game, &mut toast, &state, conn.as_deref(), &feedback);
    }

    let mut shovels = 0u32;
    let mut added = 0.0;
    if keys.just_pressed(KeyCode::Space) {
        match game.shovel() {
            Ok(amount) => {
                added += amount;
                shovels = 1;
            }
            Err(message) => toast.show(message, false),
        }
        *hold = 0.0;
    } else if keys.pressed(KeyCode::Space) {
        *hold += time.delta_secs();
        while *hold >= HOLD_SHOVEL_INTERVAL {
            *hold -= HOLD_SHOVEL_INTERVAL;
            match game.shovel() {
                Ok(amount) => {
                    added += amount;
                    shovels += 1;
                }
                Err(_) => {
                    *hold = 0.0;
                    break;
                }
            }
        }
    } else {
        *hold = 0.0;
    }
    if shovels > 0 {
        fx.trigger(added);
        if state.in_lobby() {
            if let Some(conn) = conn.as_deref() {
                for _ in 0..shovels {
                    crate::net::shovel(conn, &feedback);
                }
            }
        }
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
            try_purchase(
                kind,
                &mut game,
                &mut toast,
                &state,
                conn.as_deref(),
                &feedback,
            );
        }
    }
}

pub(super) fn quit_on_escape(keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn on_lobby_activate(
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

pub(super) fn lobby_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<NetState>,
    mut ui: ResMut<LobbyUi>,
    save: Res<SaveState>,
    conn: Option<Res<StdbConn>>,
    feedback: Res<ReducerFeedback>,
) {
    if !state.show_lobby_browser() {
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

pub(super) fn show_feedback(feedback: Res<ReducerFeedback>, mut toast: ResMut<Toast>) {
    for message in feedback.drain_errors() {
        toast.show(message, false);
    }
}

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
pub(super) fn update_lobby_ui(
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

// ---------------------------------------------------------------------------
// Simulation and animation systems
// ---------------------------------------------------------------------------

pub(super) fn simulate(time: Res<Time>, state: Res<NetState>, mut game: ResMut<GameState>) {
    if !state.can_play() {
        return;
    }
    if game.is_burning() {
        let dt = time.delta_secs_f64();
        game.tick(dt);
    }
}

pub(super) fn tick_ui_fx(time: Res<Time>, mut fx: ResMut<ShovelFx>, mut toast: ResMut<Toast>) {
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

type GaugePartQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static GaugePart,
        &'static mut Node,
        &'static mut BackgroundColor,
    ),
    (Without<StationBarFill>, Without<NetStatusDot>),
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

pub(super) fn update_furnace_button(fx: Res<ShovelFx>, mut buttons: FurnaceButtonQuery) {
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

type ActionButtonQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static ActionButton,
        &'static Hovered,
        Has<Pressed>,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
        &'static mut UiTransform,
    ),
>;

pub(super) fn update_action_buttons(game: Res<GameState>, mut buttons: ActionButtonQuery) {
    for (action, hovered, pressed, mut bg, mut border, mut transform) in &mut buttons {
        let available = match action {
            ActionButton::Water => game.can_add_water(),
            ActionButton::Air => game.can_add_air(),
            ActionButton::Vent => game.can_vent_air(),
            ActionButton::Kindle => game.can_kindle(),
        };
        let (base, hover, down) = match action {
            ActionButton::Water => (WATER_BUTTON, WATER_BUTTON_HOVER, WATER_BUTTON_PRESSED),
            ActionButton::Air | ActionButton::Vent => {
                (AIR_BUTTON, AIR_BUTTON_HOVER, AIR_BUTTON_PRESSED)
            }
            ActionButton::Kindle => (KINDLE_BUTTON, KINDLE_BUTTON_HOVER, KINDLE_BUTTON_PRESSED),
        };
        let color = if !available {
            ACTION_BUTTON_DISABLED
        } else if pressed {
            down
        } else if hovered.get() {
            hover
        } else {
            base
        };
        set_bg(&mut bg, color);
        border.set_all(if pressed && available {
            BRASS
        } else if hovered.get() && available {
            BRASS.with_alpha(0.82)
        } else {
            INK_DARK
        });
        let scale = if pressed && available {
            Vec2::splat(0.985)
        } else {
            Vec2::ONE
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
        &'static mut ImageNode,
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

pub(super) fn animate_furnace(
    time: Res<Time>,
    game: Res<GameState>,
    fx: Res<ShovelFx>,
    mut flames: FurnaceFlameQuery,
    mut glows: FurnaceGlowQuery,
    mut tosses: CoalTossQuery,
) {
    let elapsed = time.elapsed_secs();
    let burning = game.is_burning();
    let heat = game.fire_heat.clamp(0.0, 1.0) as f32;
    let boost = fx.pulse;

    for (flame, mut image, mut transform) in &mut flames {
        if !burning || heat <= 0.0 {
            if transform.scale != Vec2::ZERO {
                transform.scale = Vec2::ZERO;
            }
            if image.color != flame.color.with_alpha(0.0) {
                image.color = flame.color.with_alpha(0.0);
            }
            continue;
        }
        let strength = 0.35 + 0.65 * heat;
        let t = elapsed * flame.speed + flame.phase;
        // Two unsynchronised oscillations per flame keep the motion from
        // reading as a regular sine wave.
        let sway = t.sin() * 0.62 + (t * 0.53 + 1.3).sin() * 0.38;
        let flicker = (t * 1.9).sin() * 0.55 + (t * 3.1 + 0.7).sin() * 0.45;
        let stretch = (t * 1.1 + 0.5).sin();
        let scale_y =
            ((0.92 + 0.10 * stretch + 0.07 * flicker + 0.22 * boost) * strength).max(0.06);
        let scale_x = ((1.0 - 0.10 * stretch + 0.05 * flicker + 0.10 * boost)
            * (0.78 + 0.22 * strength))
            .max(0.06);
        let rotation = Rot2::radians(sway * 0.12);
        // Pivot around the base so the coals keep the flame rooted.
        let half_h = flame.height * 0.5 * scale_y;
        let anchor_x = rotation.sin * half_h + flicker * 1.2;
        let anchor_y = flame.height * 0.5 - rotation.cos * half_h - boost * 2.0;
        let translation = Val2::px(anchor_x, anchor_y);
        if transform.translation != translation {
            transform.translation = translation;
        }
        if transform.rotation != rotation {
            transform.rotation = rotation;
        }
        let scale = Vec2::new(scale_x, scale_y);
        if transform.scale != scale {
            transform.scale = scale;
        }
        let alpha =
            (flame.alpha * (0.86 + 0.14 * flicker) * strength + 0.18 * boost).clamp(0.0, 1.0);
        let color = flame.color.with_alpha(alpha);
        if image.color != color {
            image.color = color;
        }
    }

    for mut bg in &mut glows {
        let alpha = if burning {
            (0.10 + 0.24 * heat) + 0.06 * (elapsed * 4.5).sin() * heat + 0.28 * boost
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

pub(super) fn update_upgrade_buttons(game: Res<GameState>, mut buttons: UpgradeButtonQuery) {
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

pub(super) fn animate_scene(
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
pub(super) fn update_hud(
    game: Res<GameState>,
    net: Res<NetState>,
    board: Res<LobbyBoard>,
    save: Res<SaveState>,
    fx: Res<ShovelFx>,
    toast: Res<Toast>,
    mut texts: Query<(&HudText, &mut Text, &mut TextColor)>,
    mut status_dots: Query<&mut BackgroundColor, (With<NetStatusDot>, Without<GaugePart>)>,
    mut station_bars: Query<&mut Node, (With<StationBarFill>, Without<GaugePart>)>,
    mut gauge_parts: GaugePartQuery,
) {
    let crew = net
        .current_lobby
        .as_deref()
        .map(|code| board.members_of(code))
        .unwrap_or_default();
    let identity = net.identity;
    let own_rank = identity.and_then(|id| {
        crew.iter()
            .position(|member| member.identity == id)
            .map(|rank| (rank, crew[rank]))
    });

    for (hud, mut text, mut color) in &mut texts {
        match *hud {
            HudText::Distance => {
                set_text(&mut text, format_distance(game.distance));
                set_color(&mut color, INK);
            }
            HudText::Speed => {
                let speed = format!("{} m/s", format_decimal(game.current_speed(), 1));
                set_text(&mut text, speed);
                set_color(
                    &mut color,
                    if game.current_speed() > 0.0 { INK } else { DIM },
                );
            }
            HudText::Fare => {
                set_text(&mut text, format_count(game.fare.floor()));
                set_color(&mut color, GOLD);
            }
            HudText::GaugeValue(kind) => {
                let info = gauge_info(&game, kind);
                set_text(
                    &mut text,
                    format!(
                        "{}/{}",
                        format_decimal(info.current, info.value_decimals),
                        format_decimal(info.max, info.max_decimals)
                    ),
                );
                let tone = if in_recommended(info.current, info.recommended) {
                    INK
                } else {
                    RED
                };
                set_color(&mut color, tone);
            }
            HudText::Burn => {
                let air_range = game.recommended_air_range();
                let air_low = game.air < air_range.0 - 1e-9;
                let air_high = game.air > air_range.1 + 1e-9;
                let (message, tone) = match game.fire_status() {
                    FireStatus::Out if game.coal > 0.0 => {
                        ("Fire out - add wool & oily rags".to_string(), RED)
                    }
                    FireStatus::Out => ("Dead fire - shovel coal!".to_string(), RED),
                    FireStatus::Dying => ("Dying - shovel coal!".to_string(), RED),
                    FireStatus::Choked if air_low => {
                        ("Choked - open the damper (A)".to_string(), RED)
                    }
                    FireStatus::Choked => ("Choked - too much coal".to_string(), RED),
                    _ if air_low => ("Starved of air - open the damper (A)".to_string(), RED),
                    _ if air_high => ("Too much draft - vent the damper (S)".to_string(), RED),
                    FireStatus::Kindling => ("Kindling - add coal".to_string(), GOLD),
                    FireStatus::Building => ("Fire building - add coal".to_string(), GOLD),
                    FireStatus::Even if game.boiler_water <= 0.0 => {
                        ("Dry boiler - add water!".to_string(), RED)
                    }
                    FireStatus::Even => (
                        format!(
                            "Even fire - {}s coal left",
                            format_decimal(game.coal_seconds_left(), 1)
                        ),
                        GOLD,
                    ),
                };
                set_text(&mut text, message);
                set_color(&mut color, tone);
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
            HudText::WaterDetail => {
                set_text(
                    &mut text,
                    format!(
                        "Boiler {}/{}  ·  Tender {}/{}",
                        format_decimal(game.boiler_water, 0),
                        format_decimal(BOILER_CAPACITY, 0),
                        format_decimal(game.tender_water, 0),
                        format_decimal(TENDER_CAPACITY, 0),
                    ),
                );
                let tone = if game.boiler_water <= 0.0 {
                    FIRE_HOT
                } else if !game.can_add_water() {
                    FOOTER_DIM
                } else {
                    PANEL_LIGHT
                };
                set_color(&mut color, tone);
            }
            HudText::AirDetail => {
                let range = game.recommended_air_range();
                set_text(
                    &mut text,
                    format!(
                        "{}/{}  ·  rec {:.0}-{:.0}",
                        format_decimal(game.air, 0),
                        format_decimal(AIRFLOW_CAPACITY, 0),
                        range.0,
                        range.1
                    ),
                );
                let tone = if in_recommended(game.air, range) {
                    PANEL_LIGHT
                } else {
                    FIRE_HOT
                };
                set_color(&mut color, tone);
            }
            HudText::VentDetail => {
                let range = game.recommended_air_range();
                let (message, tone) = if game.air <= 1e-9 {
                    ("Damper closed".to_string(), FOOTER_DIM)
                } else if game.air > range.1 + 1e-9 {
                    ("Too much draft - vent".to_string(), FIRE_HOT)
                } else if game.air < range.0 - 1e-9 {
                    ("Air is starved".to_string(), BRASS)
                } else {
                    ("Close the damper".to_string(), PANEL_LIGHT)
                };
                set_text(&mut text, message);
                set_color(&mut color, tone);
            }
            HudText::KindleDetail => {
                let (message, tone) = if game.is_lit() {
                    ("Firebox lit".to_string(), FOOTER_DIM)
                } else if game.can_kindle() {
                    (
                        "Wool & oily rags light the firebox".to_string(),
                        PANEL_LIGHT,
                    )
                } else if game.boiler_water <= 0.0 {
                    ("Add water to the boiler first".to_string(), BRASS)
                } else if game.coal <= 0.0 {
                    ("Shovel a little coal first".to_string(), BRASS)
                } else if game.coal > KINDLE_COAL_MAX {
                    ("Too much coal - light the firebox".to_string(), FIRE_HOT)
                } else {
                    ("Light the firebox".to_string(), PANEL_LIGHT)
                };
                set_text(&mut text, message);
                set_color(&mut color, tone);
            }
            HudText::Feedback => {
                if fx.timer > 0.0 {
                    let alpha = (fx.timer / fx.duration).clamp(0.0, 1.0);
                    set_text(&mut text, format!("+{} COAL", format_decimal(fx.amount, 1)));
                    set_color(&mut color, GOLD.with_alpha(alpha));
                } else {
                    let air_range = game.recommended_air_range();
                    let air_low = game.air < air_range.0 - 1e-9;
                    let air_high = game.air > air_range.1 + 1e-9;
                    let (hint, tone) = if !game.is_lit() {
                        if game.boiler_water <= 0.0 {
                            ("ADD WATER TO THE BOILER (W)", MUTED)
                        } else if game.coal <= 0.0 {
                            ("SHOVEL A LITTLE COAL (SPACE)", MUTED)
                        } else if game.coal > KINDLE_COAL_MAX {
                            ("TOO MUCH COAL - LIGHT THE FIREBOX (K)", RED)
                        } else if air_low {
                            ("OPEN THE DAMPER TO LET THE KINDLING CATCH (A)", RED)
                        } else if air_high {
                            ("DAMPER TOO WIDE FOR A COLD FIREBOX (S)", GOLD)
                        } else {
                            ("ADD WOOL & OILY RAGS TO LIGHT THE FIRE (K)", MUTED)
                        }
                    } else if game.coal <= 0.0 {
                        ("DYING FIRE - SHOVEL COAL (SPACE)", RED)
                    } else if air_low && game.coal > FIREBOX_OVERFEED {
                        ("CHOKED - OPEN THE DAMPER TO CLEAR IT (A)", RED)
                    } else if air_low {
                        ("STARVED OF AIR - OPEN THE DAMPER (A)", RED)
                    } else if air_high {
                        ("TOO MUCH DRAFT - VENT THE DAMPER (S)", RED)
                    } else if game.coal > FIREBOX_OVERFEED {
                        ("TOO MUCH COAL - LET THE FIRE BURN DOWN", RED)
                    } else if game.fire_heat < EVEN_FIRE_HEAT {
                        ("ADD MORE COAL FOR A BIGGER EVEN FIRE", MUTED)
                    } else if game.boiler_water <= 0.0 {
                        ("BOILER DRY - ADD WATER (W)", RED)
                    } else if game.boiler_water < 5.0 {
                        ("BOILER RUNNING LOW - ADD WATER (W)", GOLD)
                    } else {
                        ("KEEP COAL AND WATER UP - CLICK OR SPACE", MUTED)
                    };
                    set_text(&mut text, hint);
                    set_color(&mut color, tone);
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
                    NetStatus::Offline => "Local run - playing solo".to_string(),
                    NetStatus::Connecting => "Connecting to the depot...".to_string(),
                    NetStatus::Retrying => "Server offline - retrying".to_string(),
                    NetStatus::Online => match net
                        .current_lobby
                        .as_deref()
                        .and_then(|code| board.lobbies.get(code))
                    {
                        Some(lobby) => {
                            let visibility = if lobby.is_public { "PUBLIC" } else { "PRIVATE" };
                            format!(
                                "{visibility}  ·  {}  ·  {}",
                                lobby.name.to_uppercase(),
                                lobby.code
                            )
                        }
                        None => "Choose a lobby to play".to_string(),
                    },
                };
                set_text(&mut text, summary);
                set_color(&mut color, MUTED);
            }
            HudText::LeaderName(index) => {
                if let Some(member) = crew.get(index) {
                    let own = identity.is_some_and(|id| id == member.identity);
                    set_text(
                        &mut text,
                        format!("{}. {}", index + 1, member.callsign.to_uppercase()),
                    );
                    set_color(&mut color, if own { GOLD } else { INK });
                } else {
                    set_text(&mut text, format!("{}. -", index + 1));
                    set_color(&mut color, DIM);
                }
            }
            HudText::LeaderDistance(index) => {
                if let Some(member) = crew.get(index) {
                    let own = identity.is_some_and(|id| id == member.identity);
                    set_text(
                        &mut text,
                        format!("{} shovels", group_thousands(member.shovels)),
                    );
                    set_color(&mut color, if own { GOLD } else { MUTED });
                } else {
                    set_text(&mut text, "");
                    set_color(&mut color, DIM);
                }
            }
            HudText::LeaderSelf => match own_rank {
                Some((rank, member)) => {
                    set_text(
                        &mut text,
                        format!(
                            "You: #{} - {} shovels",
                            rank + 1,
                            group_thousands(member.shovels)
                        ),
                    );
                    set_color(&mut color, GOLD);
                }
                None if net.in_lobby() => {
                    set_text(&mut text, "You: unranked");
                    set_color(&mut color, GOLD);
                }
                None if net.is_offline() => {
                    set_text(
                        &mut text,
                        format!("You: {} (solo)", format_distance(game.distance)),
                    );
                    set_color(&mut color, GOLD);
                }
                None => {
                    set_text(&mut text, "Join a lobby to get shovelling");
                    set_color(&mut color, MUTED);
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

    for (part, mut node, mut bg) in &mut gauge_parts {
        let info = gauge_info(&game, part.kind);
        let denom = info.max.max(1e-9);
        let fraction = (info.current / denom).clamp(0.0, 1.0) as f32;
        match part.role {
            GaugeRole::Fill => {
                let width = percent(fraction * 100.0);
                if node.width != width {
                    node.width = width;
                }
                set_bg(&mut bg, info.accent);
            }
            GaugeRole::Band => {
                let start = (info.recommended.0 / denom).clamp(0.0, 1.0) as f32;
                let end = (info.recommended.1 / denom).clamp(0.0, 1.0) as f32;
                let left = percent(start * 100.0);
                let width = percent((end - start).max(0.0) * 100.0);
                if node.left != left {
                    node.left = left;
                }
                if node.width != width {
                    node.width = width;
                }
                let tone = if end > start {
                    GAUGE_RECOMMENDED.with_alpha(0.42)
                } else {
                    Color::NONE
                };
                set_bg(&mut bg, tone);
            }
            GaugeRole::Needle => {
                let left = percent(fraction * 100.0);
                if node.left != left {
                    node.left = left;
                }
                let tone = if in_recommended(info.current, info.recommended) {
                    GAUGE_NEEDLE
                } else {
                    GAUGE_WARNING
                };
                set_bg(&mut bg, tone);
            }
        }
    }
}

struct GaugeInfo {
    current: f64,
    max: f64,
    recommended: (f64, f64),
    accent: Color,
    value_decimals: usize,
    max_decimals: usize,
}

fn gauge_info(game: &GameState, kind: GaugeKind) -> GaugeInfo {
    match kind {
        GaugeKind::Air => GaugeInfo {
            current: game.air,
            max: AIRFLOW_CAPACITY,
            recommended: game.recommended_air_range(),
            accent: GAUGE_AIR,
            value_decimals: 0,
            max_decimals: 0,
        },
        GaugeKind::Coal => GaugeInfo {
            current: game.coal,
            max: FIREBOX_COAL_CAPACITY,
            recommended: game.recommended_coal_range(),
            accent: GAUGE_COAL,
            value_decimals: 1,
            max_decimals: 0,
        },
        GaugeKind::Boiler => GaugeInfo {
            current: game.boiler_water,
            max: BOILER_CAPACITY,
            recommended: game.recommended_boiler_range(),
            accent: GAUGE_BOILER,
            value_decimals: 0,
            max_decimals: 0,
        },
        GaugeKind::Tender => GaugeInfo {
            current: game.tender_water,
            max: TENDER_CAPACITY,
            recommended: game.recommended_tender_range(),
            accent: GAUGE_TENDER,
            value_decimals: 0,
            max_decimals: 0,
        },
        GaugeKind::Heat => GaugeInfo {
            current: game.fire_heat,
            max: 1.0,
            recommended: game.recommended_heat_range(),
            accent: GAUGE_HEAT,
            value_decimals: 2,
            max_decimals: 2,
        },
    }
}

fn in_recommended(value: f64, range: (f64, f64)) -> bool {
    value >= range.0 - 1e-6 && value <= range.1 + 1e-6
}

fn net_color(net: &NetState) -> Color {
    match net.status {
        NetStatus::Online => GREEN,
        NetStatus::Connecting => GOLD,
        NetStatus::Retrying => RED,
        NetStatus::Offline => DIM,
    }
}

fn set_display(node: &mut Node, value: Display) {
    if node.display != value {
        node.display = value;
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

fn set_border(border: &mut BorderColor, value: Color) {
    if border.top != value
        || border.right != value
        || border.bottom != value
        || border.left != value
    {
        *border = BorderColor::all(value);
    }
}
