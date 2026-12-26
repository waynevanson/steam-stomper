//! Huge coal blocks tossed into the firebox.
//!
//! Chunks are absolute UI nodes on a full-scene overlay so they can fly from
//! the cab floor into the firebox opening without being clipped by the door
//! frame. They ignore picking so the furnace button stays clickable.

use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::ui::Val2;

use super::components::{CoalChunk, CoalOverlay};

const COAL_EDGE: Color = Color::srgb(0.020, 0.020, 0.026);
const COAL_BODY: Color = Color::srgb(0.086, 0.090, 0.106);
const COAL_FACET: Color = Color::srgb(0.243, 0.255, 0.302);
const COAL_GLINT: Color = Color::srgb(0.475, 0.498, 0.565);
const COAL_CREASE: Color = Color::srgb(0.024, 0.024, 0.031);
const COAL_EMBER: Color = Color::srgb(0.420, 0.145, 0.060);

/// Spawn the transparent overlay above the cab hardware that hosts coal chunks.
pub(in crate::ui) fn spawn_coal_overlay(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            top: px(0.0),
            width: percent(100.0),
            height: percent(100.0),
            ..default()
        },
        Pickable::IGNORE,
        CoalOverlay,
    ));
}

/// Spawn one huge faceted coal block on the overlay.
pub(in crate::ui) fn spawn_coal_chunk(
    commands: &mut Commands,
    overlay: Entity,
    chunk: CoalChunk,
    lane: usize,
) {
    let width = chunk.size.x;
    let height = chunk.size.y;
    let radii = [
        BorderRadius::px(18.0, 7.0, 12.0, 22.0),
        BorderRadius::px(8.0, 20.0, 7.0, 15.0),
        BorderRadius::px(16.0, 6.0, 19.0, 9.0),
    ][lane % 3];
    commands
        .spawn((
            ChildOf(overlay),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: percent(chunk.start.x * 100.0),
                top: percent(chunk.start.y * 100.0),
                width: px(width),
                height: px(height),
                border: UiRect::all(px(1.5)),
                border_radius: radii,
                ..default()
            },
            UiTransform {
                translation: Val2::px(-width * 0.5, -height * 0.5),
                rotation: Rot2::radians(chunk.angle),
                ..default()
            },
            BackgroundColor(COAL_BODY),
            BorderColor::all(COAL_EDGE),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.42),
                px(0.0),
                px(3.0),
                px(0.0),
                px(5.0),
            ),
            chunk,
        ))
        .with_children(|block| {
            block.spawn((
                facet_node(12.0, 10.0, 48.0, 30.0, 5.0),
                UiTransform::from_rotation(Rot2::radians(-0.16 + lane as f32 * 0.13)),
                BackgroundColor(COAL_FACET.with_alpha(0.6)),
                Pickable::IGNORE,
            ));
            block.spawn((
                facet_node(17.0, 14.0, 22.0, 11.0, 3.0),
                UiTransform::from_rotation(Rot2::radians(-0.28)),
                BackgroundColor(COAL_GLINT.with_alpha(0.55)),
                Pickable::IGNORE,
            ));
            block.spawn((
                facet_node(56.0, 26.0, 32.0, 38.0, 6.0),
                UiTransform::from_rotation(Rot2::radians(0.22 - lane as f32 * 0.12)),
                BackgroundColor(COAL_EDGE.with_alpha(0.55)),
                Pickable::IGNORE,
            ));
            block.spawn((
                facet_node(8.0, 52.0, 58.0, 12.0, 4.0),
                UiTransform::from_rotation(Rot2::radians(0.14 - lane as f32 * 0.1)),
                BackgroundColor(COAL_CREASE.with_alpha(0.7)),
                Pickable::IGNORE,
            ));
            block.spawn((
                facet_node(20.0, 68.0, 58.0, 19.0, 4.0),
                UiTransform::from_rotation(Rot2::radians(0.08)),
                BackgroundColor(COAL_EMBER.with_alpha(0.45)),
                Pickable::IGNORE,
            ));
        });
}

fn facet_node(left: f32, top: f32, width: f32, height: f32, radius: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(left),
        top: percent(top),
        width: percent(width),
        height: percent(height),
        border_radius: BorderRadius::all(px(radius)),
        ..default()
    }
}
