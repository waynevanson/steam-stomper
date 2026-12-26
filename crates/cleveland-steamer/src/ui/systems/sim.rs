//! Fixed-tick simulation driving, furnace hover states, and glow animation.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;

use crate::game::GameState;
use crate::net::NetState;
use crate::simulation::{advance_tick, FireSimulation, SimulationControl};

use super::super::components::{FurnaceButton, FurnaceGlow};
use super::super::resources::Toast;
use super::super::style::*;
use super::helpers::set_bg;

pub(in crate::ui) fn simulate(
    time: Res<Time>,
    state: Res<NetState>,
    mut control: ResMut<SimulationControl>,
    mut game: ResMut<GameState>,
    mut fire: ResMut<FireSimulation>,
    mut images: ResMut<Assets<Image>>,
) {
    if !state.can_play() {
        #[cfg(debug_assertions)]
        control.clear_pending_steps();
        return;
    }
    let steps = control.take_steps(time.delta_secs_f64());
    if steps == 0 {
        return;
    }
    for _ in 0..steps {
        advance_tick(&mut game, &mut fire);
    }
    fire.render(&mut images);
}

pub(in crate::ui) fn tick_toast(
    time: Res<Time>,
    #[cfg(debug_assertions)] control: Res<SimulationControl>,
    mut toast: ResMut<Toast>,
) {
    #[cfg(debug_assertions)]
    if control.is_paused() {
        return;
    }
    toast.tick(time.delta_secs());
}

type FurnaceButtonQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Hovered,
        Has<Pressed>,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    With<FurnaceButton>,
>;

pub(in crate::ui) fn update_furnace_button(mut buttons: FurnaceButtonQuery) {
    for (hovered, pressed, mut bg, mut border) in &mut buttons {
        let color = if pressed {
            FURNACE_CAB_PRESSED
        } else if hovered.get() {
            FURNACE_CAB_HOVER
        } else {
            FURNACE_CAB
        };
        set_bg(&mut bg, color);
        border.set_all(if pressed {
            BRASS
        } else if hovered.get() {
            BRASS.with_alpha(0.82)
        } else {
            INK_DARK
        });
    }
}

type FurnaceGlowQuery<'w, 's> = Query<'w, 's, &'static mut BackgroundColor, With<FurnaceGlow>>;

pub(in crate::ui) fn animate_furnace(
    time: Res<Time>,
    game: Res<GameState>,
    #[cfg(debug_assertions)] control: Res<SimulationControl>,
    mut glows: FurnaceGlowQuery,
) {
    #[cfg(debug_assertions)]
    let paused = control.is_paused();
    #[cfg(not(debug_assertions))]
    let paused = false;
    let elapsed = if paused { 0.0 } else { time.elapsed_secs() };
    let burning = game.is_burning();
    let heat = game.fire_heat.clamp(0.0, 1.0) as f32;

    for mut bg in &mut glows {
        let alpha = if burning {
            (0.10 + 0.24 * heat) + 0.06 * (elapsed * 4.5).sin() * heat
        } else {
            0.05
        };
        set_bg(&mut bg, FIRE_DEEP.with_alpha(alpha.clamp(0.0, 0.75)));
    }
}
