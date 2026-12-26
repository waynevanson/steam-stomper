//! Steam-cab furnace scene: a riveted boiler backhead with live gauges, brass
//! pipework, red handwheel valves, and a firebox door whose opening shows the
//! simulated fire.
//!
//! Positions are expressed as percentages of the scene so the cab stretches
//! with the window. Hardware sizes are logical pixels laid out against the
//! nominal portrait scene below, which matches the default window closely.
//!
//! The builder is split by cab hardware: `shell`, `backhead`, `pipework`,
//! `door`, `injector`, `gauges`, `wheels`, and `floor`, with shared geometry in
//! `units` and `rods`.

use bevy::prelude::*;

use super::resources::Fonts;

mod backhead;
mod dial;
mod door;
mod floor;
mod gauges;
mod injector;
mod pipework;
mod rods;
mod shell;
mod units;
mod wheels;

/// Nominal scene size used to turn percentage endpoints of rotated rods into
/// pixel lengths and angles that line up at the default window size.
const SCENE_W: f32 = 372.0;
const SCENE_H: f32 = 704.0;

/// Build the complete steam-cab scene inside the furnace panel.
pub(super) fn spawn_furnace_scene(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    fire_texture: &Handle<Image>,
) {
    shell::spawn_cab_shell(parent);
    backhead::spawn_backhead(parent);
    pipework::spawn_pipework(parent);
    door::spawn_firebox_door(parent, fire_texture);
    injector::spawn_cylinders_and_rails(parent);
    gauges::spawn_gauges(parent, fonts);
    wheels::spawn_handwheels(parent);
    floor::spawn_floor_and_plate(parent, fonts);
    super::coal::spawn_coal_overlay(parent);
}
