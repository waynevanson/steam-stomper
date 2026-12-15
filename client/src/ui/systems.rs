//! UI systems: input, observers, simulation, animation, and HUD updates.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::Activate;

use crate::game::{
    format_count, format_decimal, format_distance, group_thousands, GameState, UpgradeKind,
};
use crate::net::{NetState, NetStatus, RailBoard, LEADERBOARD_ROWS};
use crate::save::SaveState;

use super::components::{
    Cloud, CoalToss, FurnaceButton, FurnaceFlame, FurnaceGlow, HudText, NetStatusDot, SmokePuff,
    StationBarFill, TrackLayer, TrainRoot, UpgradeButton, Wheel,
};
use super::resources::{ShovelFx, Toast};
use super::style::*;

// ---------------------------------------------------------------------------
// Input and observers
// ---------------------------------------------------------------------------

const HOLD_SHOVEL_INTERVAL: f32 = 0.12;
const COAL_TOSS_FLIGHT: f32 = 0.36;

pub(super) fn on_activate(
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

pub(super) fn keyboard_input(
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

pub(super) fn quit_on_escape(keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}

// ---------------------------------------------------------------------------
// Simulation and animation systems
// ---------------------------------------------------------------------------

pub(super) fn simulate(time: Res<Time>, mut game: ResMut<GameState>) {
    if game.is_burning() || game.auto_stoker() > 0.0 {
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
