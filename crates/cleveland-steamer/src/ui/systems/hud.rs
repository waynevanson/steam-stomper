//! Journey stats, gauge needles, and gauge readout updates.

use bevy::prelude::*;

use crate::game::{
    format_count, format_decimal, format_distance, group_thousands, heat_to_celsius, GameState,
    MAX_FIRE_TEMP_C, SAFETY_VALVE_PRESSURE,
};
use crate::net::{LobbyBoard, NetState, NetStatus};
use crate::save::SaveState;

use super::super::components::{
    GaugeKind, GaugePart, GaugeRole, HudText, NetStatusDot, StationBarFill,
};
use super::super::style::*;
use super::helpers::{net_color, set_bg, set_color, set_text};

/// Smallest gauge maximum used to avoid dividing by zero when scaling a gauge.
const MIN_GAUGE_SCALE: f64 = 1e-9;
/// Tolerance applied when checking a gauge value against its recommended range.
const RECOMMENDED_RANGE_EPSILON: f64 = 1e-6;

type GaugePartQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static GaugePart,
        &'static mut BackgroundColor,
        &'static mut UiTransform,
    ),
    (Without<StationBarFill>, Without<NetStatusDot>),
>;

#[allow(clippy::too_many_arguments)]
pub(in crate::ui) fn update_hud(
    game: Res<GameState>,
    net: Res<NetState>,
    board: Res<LobbyBoard>,
    save: Res<SaveState>,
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
                let label = if matches!(kind, GaugeKind::Heat) {
                    format!("{:.0}/{:.0}°C", info.current, info.max)
                } else {
                    let unit = if matches!(kind, GaugeKind::Pressure) {
                        " psi"
                    } else {
                        ""
                    };
                    format!(
                        "{}/{}{}",
                        format_decimal(info.current, info.value_decimals),
                        format_decimal(info.max, info.max_decimals),
                        unit
                    )
                };
                set_text(&mut text, label);
                let tone = if in_recommended(info.current, info.recommended) {
                    PLAQUE_TEXT
                } else {
                    GAUGE_WARNING
                };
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
            HudText::ShovelHint => {
                set_text(
                    &mut text,
                    format!(
                        "+{} COAL - CLICK / SPACE",
                        format_count(game.shovel_amount())
                    ),
                );
                set_color(&mut color, BRASS);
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

    for (part, mut bg, mut transform) in &mut gauge_parts {
        let info = gauge_info(&game, part.kind);
        let denom = info.max.max(MIN_GAUGE_SCALE);
        let fraction = (info.current / denom).clamp(0.0, 1.0) as f32;
        let in_range = in_recommended(info.current, info.recommended);
        let warning_tone = if in_range { info.accent } else { GAUGE_WARNING };
        match part.role {
            GaugeRole::Needle => {
                let degrees = PRESSURE_START_DEG + PRESSURE_SWEEP_DEG * fraction;
                let rotation = Rot2::radians(degrees.to_radians());
                if transform.rotation != rotation {
                    transform.rotation = rotation;
                }
            }
            GaugeRole::NeedleInk => {
                set_bg(&mut bg, warning_tone);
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
        GaugeKind::Heat => {
            let (min, max) = game.recommended_heat_range();
            GaugeInfo {
                current: game.fire_temperature_c(),
                max: MAX_FIRE_TEMP_C,
                recommended: (heat_to_celsius(min), heat_to_celsius(max)),
                accent: GAUGE_HEAT,
                value_decimals: 0,
                max_decimals: 0,
            }
        }
        GaugeKind::Pressure => GaugeInfo {
            current: game.steam_pressure,
            max: SAFETY_VALVE_PRESSURE,
            recommended: game.recommended_pressure_range(),
            accent: GAUGE_PRESSURE,
            value_decimals: 0,
            max_decimals: 0,
        },
    }
}

fn in_recommended(value: f64, range: (f64, f64)) -> bool {
    value >= range.0 - RECOMMENDED_RANGE_EPSILON && value <= range.1 + RECOMMENDED_RANGE_EPSILON
}
