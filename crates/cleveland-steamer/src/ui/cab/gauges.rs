//! Gauge layout, housings, readout plates, and the brass valve manifold.

use bevy::prelude::*;

use super::super::components::{GaugeKind, HudText};
use super::super::resources::Fonts;
use super::super::style::*;
use super::dial::{spawn_dial, DialMode, DialSpec};
use super::rods::{spawn_rod, spawn_vpipe};
use super::units::{abs_node, centered, spawn_capsule, spawn_circle, spawn_rivet};

pub(super) fn spawn_gauges(parent: &mut ChildSpawnerCommands, fonts: &Fonts) {
    // Dark housings and pedestals behind the instruments.
    spawn_housing(parent, 47.5, 8.8, 54.0, 70.0, 22.0, IRON_DARK);
    spawn_housing(parent, 65.5, 7.8, 40.0, 44.0, 16.0, IRON_BODY);
    spawn_housing(parent, 88.5, 4.8, 22.0, 15.0, 4.0, IRON_DARK);

    // Central valve body connecting the pressure gauge to the pipe run.
    spawn_capsule(parent, 47.5, 29.2, 18.0, 30.0, IRON_DARK, IRON_SEAM);
    spawn_rivet(parent, 47.5, 27.6, 13.0, IRON_MID);
    spawn_rod(
        parent,
        (48.5, 30.2),
        (63.0, 30.6),
        4.4,
        IRON_BODY,
        IRON_LIGHT.with_alpha(0.6),
    );
    spawn_vpipe(
        parent,
        63.0,
        30.6,
        37.3,
        4.0,
        IRON_BODY,
        IRON_LIGHT.with_alpha(0.6),
    );

    spawn_dial(
        parent,
        fonts,
        DialSpec {
            x: 47.5,
            y: 13.2,
            diameter: 82.0,
            ticks: 10,
            major_every: 2,
            mode: DialMode::Live(GaugeKind::Pressure),
            label: Some("PSI"),
        },
    );
    spawn_dial(
        parent,
        fonts,
        DialSpec {
            x: 65.5,
            y: 10.4,
            diameter: 46.0,
            ticks: 8,
            major_every: 2,
            mode: DialMode::Live(GaugeKind::Heat),
            label: None,
        },
    );
    spawn_dial(
        parent,
        fonts,
        DialSpec {
            x: 88.5,
            y: 6.0,
            diameter: 23.0,
            ticks: 6,
            major_every: 2,
            mode: DialMode::Fixed(35.0),
            label: None,
        },
    );

    // Engraved plates carrying the live numeric readouts.
    spawn_gauge_plate(parent, fonts, GaugeKind::Pressure, 46.2, 22.2, 128.0, 34.0);
    spawn_gauge_plate(parent, fonts, GaugeKind::Heat, 67.6, 17.0, 96.0, 31.0);

    spawn_brass_manifold(parent);
}

fn spawn_housing(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    top_radius: f32,
    color: Color,
) {
    let highlight = if color == IRON_DARK {
        IRON_MID.with_alpha(0.75)
    } else {
        IRON_LIGHT.with_alpha(0.55)
    };
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(x),
                top: percent(y),
                width: px(w),
                height: px(h),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::px(top_radius, top_radius, 4.0, 4.0),
                ..default()
            },
            centered(w, h),
            BackgroundColor(color),
            BorderColor::all(IRON_SEAM),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.45),
                px(0.0),
                px(2.0),
                px(0.0),
                px(4.0),
            ),
        ))
        .with_children(|housing| {
            let inset = (w * 0.18).max(3.0);
            let strip = (w * 0.11).max(2.5);
            housing.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(inset),
                    top: px((h * 0.14).max(4.0)),
                    width: px(strip),
                    bottom: px((h * 0.16).max(4.0)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(highlight),
            ));
        });
}

fn spawn_gauge_plate(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    kind: GaugeKind,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) {
    let (heading, initial) = match kind {
        GaugeKind::Pressure => ("PRESSURE", "0/175 psi"),
        GaugeKind::Heat => ("HEAT", "0/1300°C"),
    };
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(x),
                top: percent(y),
                width: px(w),
                height: px(h),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(0.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(3.0)),
                ..default()
            },
            centered(w, h),
            BackgroundColor(PLAQUE_BG),
            BorderColor::all(PLAQUE_EDGE),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.5),
                px(0.0),
                px(1.5),
                px(0.0),
                px(3.0),
            ),
        ))
        .with_children(|plate| {
            plate.spawn(heading_label(heading, fonts, BRASS, 7.5));
            plate.spawn(hud_text(
                initial,
                &fonts.bold,
                13.0,
                PLAQUE_TEXT,
                HudText::GaugeValue(kind),
            ));
            for left in [4.0_f32, w - 8.0] {
                plate.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(left),
                        top: percent(50.0),
                        width: px(3.5),
                        height: px(3.5),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    UiTransform::from_translation(Val2::px(0.0, -1.75)),
                    BackgroundColor(BRASS_MID),
                ));
            }
        });
}

fn spawn_brass_manifold(parent: &mut ChildSpawnerCommands) {
    // Dark valve bodies above the brass manifold.
    spawn_capsule(parent, 80.0, 12.4, 16.0, 20.0, IRON_DARK, IRON_SEAM);
    spawn_capsule(parent, 87.4, 10.8, 12.0, 15.0, IRON_BODY, IRON_SEAM);
    // Horizontal brass manifold barrel.
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(86.5),
                top: percent(13.6),
                width: px(46.0),
                height: px(15.0),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            centered(46.0, 15.0),
            BackgroundColor(BRASS_MID),
            BorderColor::all(BRASS_SHADOW),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.5),
                px(0.0),
                px(1.5),
                px(0.0),
                px(3.0),
            ),
        ))
        .with_children(|barrel| {
            barrel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(5.0),
                    right: px(5.0),
                    top: px(2.5),
                    height: px(2.4),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(BRASS_HIGHLIGHT.with_alpha(0.85)),
            ));
            for x in [12.0_f32, 30.0] {
                barrel.spawn((
                    abs_node(px(x), px(0.0), px(3.0), percent(100.0)),
                    BackgroundColor(BRASS_SHADOW),
                ));
            }
        });
    // End caps.
    spawn_circle(parent, 79.2, 13.6, 12.0, BRASS_HIGHLIGHT);
    spawn_circle(parent, 93.8, 13.6, 12.0, BRASS_HIGHLIGHT);
}
