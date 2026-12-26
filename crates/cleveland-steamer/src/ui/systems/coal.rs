//! Spawns and animates huge coal blocks tossed into the firebox.

use bevy::prelude::*;
use bevy::ui::Val2;

use crate::game::GameState;

use super::super::coal::spawn_coal_chunk;
use super::super::components::{CoalChunk, CoalOverlay};

/// Base block width in logical pixels; each launch varies slightly around it.
const BASE_WIDTH: f32 = 60.0;
const MAX_CHUNKS_PER_FRAME: u64 = 4;
const FLIGHT_SECONDS: f32 = 0.62;

pub(in crate::ui) fn spawn_coal_on_shovel(
    mut commands: Commands,
    game: Res<GameState>,
    overlay: Query<Entity, With<CoalOverlay>>,
    mut seen_shovels: Local<Option<u64>>,
    mut seed: Local<u32>,
) {
    let Ok(overlay) = overlay.single() else {
        return;
    };
    let Some(previous) = seen_shovels.replace(game.shovels) else {
        return;
    };
    if game.shovels <= previous {
        return;
    }
    let chunks = (game.shovels - previous).min(MAX_CHUNKS_PER_FRAME);
    for _ in 0..chunks {
        *seed = seed.wrapping_add(1);
        let chunk = chunk_spec(*seed);
        spawn_coal_chunk(&mut commands, overlay, chunk, *seed as usize % 3);
    }
}

pub(in crate::ui) fn animate_coal(
    time: Res<Time>,
    mut commands: Commands,
    mut chunks: Query<(Entity, &mut CoalChunk, &mut Node, &mut UiTransform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut chunk, mut node, mut transform) in &mut chunks {
        chunk.age += dt;
        let t = chunk.age / chunk.lifetime;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let position = bezier(chunk.start, chunk.control, chunk.end, t);
        node.left = percent(position.x * 100.0);
        node.top = percent(position.y * 100.0);

        let shrink = if t > 0.78 {
            let s = (t - 0.78) / 0.22;
            1.0 - 0.72 * s * s
        } else {
            1.0
        };
        transform.translation = Val2::px(-chunk.size.x * 0.5, -chunk.size.y * 0.5);
        transform.rotation = Rot2::radians(chunk.angle + chunk.spin * chunk.age);
        transform.scale = Vec2::splat(shrink);
    }
}

fn chunk_spec(seed: u32) -> CoalChunk {
    let r = |salt: u32| rand01(seed, salt);
    let width = BASE_WIDTH * (0.92 + r(11) * 0.16);
    let height = width * (0.82 + r(12) * 0.10);
    let start = Vec2::new(0.12 + r(1) * 0.16, 0.91 + r(3) * 0.06);
    let end = Vec2::new(0.44 + r(2) * 0.12, 0.68 + r(5) * 0.07);
    let control = Vec2::new(0.08 + r(4) * 0.14, 0.20 + r(6) * 0.12);
    CoalChunk {
        start,
        control,
        end,
        size: Vec2::new(width, height),
        age: r(8) * 0.015,
        lifetime: FLIGHT_SECONDS + r(9) * 0.08,
        spin: (r(7) * 2.0 - 1.0) * 5.5,
        angle: (r(10) * 2.0 - 1.0) * 0.9,
    }
}

fn bezier(start: Vec2, control: Vec2, end: Vec2, t: f32) -> Vec2 {
    let u = 1.0 - t;
    start * (u * u) + control * (2.0 * u * t) + end * (t * t)
}

fn rand01(seed: u32, salt: u32) -> f32 {
    let mut x = seed
        .wrapping_mul(747_796_405)
        .wrapping_add(salt.wrapping_mul(2_891_336_453));
    x ^= x >> 15;
    x = x.wrapping_mul(2_246_822_519);
    x ^= x >> 13;
    (x & 0xffff) as f32 / 65535.0
}
