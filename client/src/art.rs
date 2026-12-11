//! Procedural comic-panel art. No external image assets, no animation:
//! everything is flat ink-outlined shapes, like a cheap and cheerful comic.

use bevy::prelude::*;

use crate::data::{self, Accessory, HairStyle, Hat, Person, Ranch};
use crate::theme;
use crate::ui;

pub fn tuple(rgb: (u8, u8, u8)) -> Color {
    theme::rgb(rgb.0, rgb.1, rgb.2)
}

fn darker(rgb: (u8, u8, u8), factor: f32) -> Color {
    Color::srgb(
        rgb.0 as f32 / 255.0 * factor,
        rgb.1 as f32 / 255.0 * factor,
        rgb.2 as f32 / 255.0 * factor,
    )
}

/// Draw a side-on train, facing left. `x`/`y` are relative to the parent.
pub fn train(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    scale: f32,
    stage_index: u8,
) -> Entity {
    let s = scale.max(0.2);
    let width = 390.0 * s;
    let height = 175.0 * s;
    let container = parent
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x),
            top: Val::Px(y),
            width: Val::Px(width),
            height: Val::Px(height),
            ..default()
        })
        .id();

    let stage = data::stage(stage_index);
    let body = tuple(stage.body);
    let accent = tuple(stage.accent);

    parent.commands().entity(container).with_children(|p| {
        // Track and ground shadow.
        ui::abs(p, 0.0, 150.0 * s, width, 8.0 * s, theme::INK);
        for i in 0..9 {
            ui::abs(
                p,
                8.0 * s + i as f32 * 42.0 * s,
                157.0 * s,
                15.0 * s,
                7.0 * s,
                theme::INK_SOFT,
            );
        }
        ui::comic_rect(
            p,
            25.0 * s,
            142.0 * s,
            330.0 * s,
            12.0 * s,
            theme::SHADOW,
            4.0,
        );
        ui::abs(
            p,
            40.0 * s,
            148.0 * s,
            300.0 * s,
            14.0 * s,
            theme::PAPER_LIGHT,
        );

        if stage_index >= 5 {
            // The bullet: one long capsule with a white nose and red stripe.
            ui::abs(p, 230.0 * s, 60.0 * s, 130.0 * s, 6.0 * s, theme::NEON);
            ui::abs(p, 250.0 * s, 80.0 * s, 110.0 * s, 4.0 * s, theme::SKY);
            ui::comic_rect(p, 34.0 * s, 62.0 * s, 330.0 * s, 58.0 * s, body, 28.0 * s);
            ui::comic_rect(p, 8.0 * s, 74.0 * s, 90.0 * s, 46.0 * s, body, 23.0 * s);
            ui::abs(p, 72.0 * s, 76.0 * s, 278.0 * s, 13.0 * s, accent);
            ui::comic_rect(
                p,
                238.0 * s,
                70.0 * s,
                72.0 * s,
                24.0 * s,
                theme::NIGHT,
                6.0,
            );
            ui::abs(p, 246.0 * s, 75.0 * s, 55.0 * s, 5.0 * s, theme::SKY);
            ui::comic_rect(
                p,
                90.0 * s,
                91.0 * s,
                64.0 * s,
                8.0 * s,
                theme::INK_SOFT,
                3.0,
            );
            ui::comic_rect(
                p,
                172.0 * s,
                91.0 * s,
                64.0 * s,
                8.0 * s,
                theme::INK_SOFT,
                3.0,
            );
            for wx in [90.0, 180.0, 285.0] {
                ui::circle(p, wx * s, 112.0 * s, 30.0 * s, theme::INK);
                ui::circle(p, (wx + 6.0) * s, 118.0 * s, 18.0 * s, theme::SHADOW);
            }
            return;
        }

        if stage_index == 4 {
            // Electric locomotive with pantograph and catenary.
            ui::abs(p, 0.0, 10.0 * s, width, 4.0 * s, theme::INK);
            ui::abs(p, 70.0 * s, 10.0 * s, 4.0 * s, 40.0 * s, theme::INK);
            ui::abs(p, 235.0 * s, 20.0 * s, 4.0 * s, 40.0 * s, theme::INK);
            ui::abs(p, 110.0 * s, 20.0 * s, 160.0 * s, 4.0 * s, theme::INK);
            ui::abs(p, 150.0 * s, 24.0 * s, 4.0 * s, 25.0 * s, theme::INK);

            ui::comic_rect(p, 58.0 * s, 58.0 * s, 235.0 * s, 56.0 * s, body, 10.0);
            ui::comic_rect(p, 84.0 * s, 36.0 * s, 108.0 * s, 34.0 * s, body, 8.0);
            ui::comic_rect(p, 268.0 * s, 26.0 * s, 74.0 * s, 88.0 * s, body, 8.0);
            ui::abs(p, 72.0 * s, 82.0 * s, 208.0 * s, 12.0 * s, accent);
            ui::comic_rect(
                p,
                286.0 * s,
                42.0 * s,
                42.0 * s,
                28.0 * s,
                theme::NIGHT,
                4.0,
            );
            ui::abs(p, 292.0 * s, 47.0 * s, 29.0 * s, 5.0 * s, theme::NEON);
            ui::comic_rect(
                p,
                146.0 * s,
                42.0 * s,
                28.0 * s,
                16.0 * s,
                theme::NIGHT,
                3.0,
            );
            ui::abs(p, 151.0 * s, 48.0 * s, 18.0 * s, 4.0 * s, theme::NEON);
            for wx in [100.0, 180.0, 292.0] {
                ui::circle(p, wx * s, 112.0 * s, 30.0 * s, theme::INK);
                ui::circle(p, (wx + 6.0) * s, 118.0 * s, 18.0 * s, theme::SHADOW);
            }
            return;
        }

        if stage_index == 3 {
            // Diesel: long, smooth, a little smug.
            ui::comic_rect(p, 58.0 * s, 56.0 * s, 250.0 * s, 58.0 * s, body, 8.0);
            ui::comic_rect(p, 275.0 * s, 26.0 * s, 70.0 * s, 88.0 * s, body, 8.0);
            ui::abs(p, 72.0 * s, 82.0 * s, 222.0 * s, 12.0 * s, accent);
            ui::comic_rect(
                p,
                292.0 * s,
                42.0 * s,
                38.0 * s,
                28.0 * s,
                theme::NIGHT,
                4.0,
            );
            ui::abs(p, 298.0 * s, 47.0 * s, 26.0 * s, 5.0 * s, theme::SKY);
            for (vx, vy, vw, vh) in [
                (92.0, 68.0, 34.0, 8.0),
                (136.0, 68.0, 34.0, 8.0),
                (180.0, 68.0, 34.0, 8.0),
                (92.0, 96.0, 20.0, 6.0),
                (136.0, 96.0, 20.0, 6.0),
                (180.0, 96.0, 20.0, 6.0),
            ] {
                ui::abs(p, vx * s, vy * s, vw * s, vh * s, theme::INK_SOFT);
            }
            ui::circle(p, 74.0 * s, 28.0 * s, 18.0 * s, theme::SHADOW);
            ui::circle(p, 95.0 * s, 22.0 * s, 22.0 * s, theme::PAPER_LIGHT);
            for wx in [100.0, 175.0, 285.0] {
                ui::circle(p, wx * s, 112.0 * s, 30.0 * s, theme::INK);
                ui::circle(p, (wx + 6.0) * s, 118.0 * s, 18.0 * s, theme::SHADOW);
            }
            return;
        }

        // Steam locomotives.
        ui::comic_rect(p, 62.0 * s, 60.0 * s, 200.0 * s, 52.0 * s, body, 22.0);
        ui::comic_rect(p, 45.0 * s, 68.0 * s, 26.0 * s, 36.0 * s, body, 4.0);
        ui::comic_rect(p, 238.0 * s, 24.0 * s, 78.0 * s, 92.0 * s, body, 7.0);
        ui::abs(p, 70.0 * s, 80.0 * s, 190.0 * s, 10.0 * s, accent);
        ui::comic_rect(
            p,
            255.0 * s,
            40.0 * s,
            44.0 * s,
            30.0 * s,
            theme::NIGHT,
            4.0,
        );
        ui::abs(p, 260.0 * s, 45.0 * s, 33.0 * s, 5.0 * s, theme::SKY);

        let stack_count = if stage_index == 0 { 1 } else { 2 };
        for i in 0..stack_count {
            let sx = 92.0 + i as f32 * 37.0;
            ui::comic_rect(
                p,
                sx * s,
                28.0 * s,
                22.0 * s,
                38.0 * s,
                theme::INK_SOFT,
                4.0,
            );
            ui::comic_rect(p, (sx - 4.0) * s, 22.0 * s, 30.0 * s, 10.0 * s, accent, 2.0);
        }

        // Cowcatcher, drawn as chunky steps.
        for i in 0..3 {
            ui::comic_rect(
                p,
                (30.0 - i as f32 * 7.0) * s,
                (96.0 + i as f32 * 10.0) * s,
                (20.0 + i as f32 * 4.0) * s,
                8.0 * s,
                theme::INK_SOFT,
                2.0,
            );
        }

        for wx in [88.0, 150.0, 250.0] {
            ui::circle(p, wx * s, 110.0 * s, 34.0 * s, theme::INK);
            ui::circle(p, (wx + 7.0) * s, 117.0 * s, 20.0 * s, theme::SHADOW);
        }
        ui::abs(p, 88.0 * s, 125.0 * s, 178.0 * s, 5.0 * s, theme::RUST_DARK);

        // Smoke: flat circles, bigger and lighter as they rise.
        let puffs = 3 + stage_index as usize;
        for i in 0..puffs {
            let d = (16.0 + i as f32 * 5.0) * s;
            let px = (96.0 + i as f32 * 15.0) * s;
            let py = (22.0 - i as f32 * 14.0) * s;
            let shade = if i % 2 == 0 {
                theme::SHADOW
            } else {
                theme::PAPER_LIGHT
            };
            ui::circle(p, px, py, d, shade);
        }
    });

    container
}

/// A ranch establishing shot: sky, hills, building, fence, cactus, and the
/// occasional suspiciously large cow.
pub fn ranch_art(
    parent: &mut ChildSpawnerCommands,
    ranch: &Ranch,
    width: Val,
    height: Val,
) -> Entity {
    let art = ranch.art;
    let frame = ui::art_frame(parent, width, height, tuple(art.sky));

    parent.commands().entity(frame).with_children(|p| {
        let night = art.sky.0 < 90;
        if night {
            for (x, y, d) in [
                (50.0, 20.0, 4.0),
                (140.0, 48.0, 3.0),
                (260.0, 18.0, 4.0),
                (330.0, 60.0, 3.0),
                (480.0, 24.0, 5.0),
                (610.0, 52.0, 3.0),
                (730.0, 18.0, 4.0),
                (900.0, 38.0, 3.0),
                (980.0, 16.0, 4.0),
            ] {
                ui::circle(p, x, y, d, theme::CREAM);
            }
        }

        ui::circle(p, 795.0, 24.0, 62.0, tuple(art.sun));
        ui::circle(p, 818.0, 47.0, 16.0, tuple(art.sun));
        ui::comic_rect(p, 380.0, 20.0, 100.0, 26.0, theme::PAPER_LIGHT, 13.0);
        ui::circle(p, 360.0, 28.0, 28.0, theme::PAPER_LIGHT);
        ui::circle(p, 440.0, 24.0, 30.0, theme::PAPER_LIGHT);

        ui::comic_rect(p, -60.0, 140.0, 430.0, 190.0, tuple(art.hill_back), 70.0);
        ui::comic_rect(p, 330.0, 120.0, 510.0, 210.0, tuple(art.hill_back), 90.0);
        ui::comic_rect(p, 760.0, 155.0, 360.0, 180.0, tuple(art.hill_front), 60.0);
        ui::comic_rect(p, 60.0, 185.0, 1000.0, 130.0, tuple(art.hill_front), 40.0);

        // Barn / ranch house.
        ui::comic_rect(p, 560.0, 118.0, 250.0, 100.0, tuple(art.building), 4.0);
        for i in 0..6 {
            let step = i as f32;
            ui::comic_rect(
                p,
                552.0 + step * 10.0,
                108.0 - step * 13.0,
                266.0 - step * 20.0,
                14.0,
                tuple(art.roof),
                2.0,
            );
        }
        ui::comic_rect(p, 642.0, 152.0, 62.0, 66.0, tuple(art.roof), 2.0);
        ui::comic_rect(p, 655.0, 166.0, 35.0, 38.0, tuple(art.accent), 2.0);
        ui::comic_rect(p, 580.0, 142.0, 34.0, 28.0, theme::NIGHT, 2.0);
        ui::abs(p, 588.0, 148.0, 18.0, 8.0, tuple(art.accent));
        ui::comic_rect(p, 744.0, 142.0, 34.0, 28.0, theme::NIGHT, 2.0);
        ui::abs(p, 752.0, 148.0, 18.0, 8.0, tuple(art.accent));

        // Chimney and smoke.
        ui::comic_rect(p, 748.0, 62.0, 26.0, 58.0, tuple(art.roof), 2.0);
        ui::circle(p, 760.0, 46.0, 20.0, theme::SHADOW);
        ui::circle(p, 780.0, 28.0, 26.0, theme::PAPER_LIGHT);

        // Cactus / sign / water tower.
        if ranch.name == "CACTUS BLUFF" {
            ui::comic_rect(p, 868.0, 118.0, 22.0, 104.0, theme::GREEN, 11.0);
            ui::comic_rect(p, 842.0, 148.0, 30.0, 16.0, theme::GREEN, 8.0);
            ui::comic_rect(p, 842.0, 128.0, 12.0, 34.0, theme::GREEN, 6.0);
            ui::comic_rect(p, 888.0, 162.0, 28.0, 14.0, theme::GREEN, 7.0);
            ui::comic_rect(p, 904.0, 140.0, 12.0, 32.0, theme::GREEN, 6.0);
        } else if night {
            // Neon skyline behind the old ranch.
            for (x, w, h) in [
                (30.0, 58.0, 120.0),
                (95.0, 42.0, 80.0),
                (915.0, 54.0, 98.0),
                (978.0, 42.0, 70.0),
            ] {
                ui::comic_rect(p, x, 222.0 - h, w, h, theme::NIGHT, 2.0);
                ui::abs(p, x + 10.0, 222.0 - h + 12.0, 8.0, 8.0, theme::NEON);
                ui::abs(p, x + 28.0, 222.0 - h + 32.0, 8.0, 8.0, theme::ROSE);
            }
        } else {
            // Water tower: a western essential.
            ui::comic_rect(p, 870.0, 128.0, 88.0, 44.0, theme::RUST, 22.0);
            ui::comic_rect(p, 882.0, 172.0, 8.0, 46.0, theme::INK_SOFT, 2.0);
            ui::comic_rect(p, 938.0, 172.0, 8.0, 46.0, theme::INK_SOFT, 2.0);
            ui::abs(p, 876.0, 142.0, 76.0, 6.0, theme::INK_SOFT);
        }

        // Fence.
        for i in 0..13 {
            let x = 20.0 + i as f32 * 80.0;
            ui::comic_rect(p, x, 218.0, 7.0, 46.0, theme::INK_SOFT, 2.0);
        }
        ui::abs(p, 12.0, 228.0, 1000.0, 5.0, theme::INK_SOFT);
        ui::abs(p, 12.0, 248.0, 1000.0, 5.0, theme::INK_SOFT);

        // A large, entirely innocent cow.
        ui::comic_rect(p, 300.0, 214.0, 118.0, 48.0, theme::PAPER_LIGHT, 20.0);
        ui::comic_rect(p, 396.0, 202.0, 34.0, 34.0, theme::PAPER_LIGHT, 14.0);
        ui::abs(p, 382.0, 194.0, 10.0, 14.0, theme::INK_SOFT);
        ui::abs(p, 420.0, 210.0, 32.0, 4.0, theme::INK);
        for lx in [318.0, 348.0, 382.0] {
            ui::comic_rect(p, lx, 256.0, 7.0, 30.0, theme::INK_SOFT, 2.0);
        }
        ui::abs(p, 330.0, 228.0, 30.0, 6.0, theme::INK_SOFT);
        ui::abs(p, 360.0, 240.0, 22.0, 6.0, theme::INK_SOFT);

        if night {
            ui::abs(p, 500.0, 160.0, 330.0, 4.0, theme::NEON);
            for (x, y) in [(540.0, 168.0), (650.0, 168.0), (760.0, 168.0)] {
                ui::circle(p, x, y, 8.0, theme::NEON);
            }
        }
    });

    frame
}

/// A flat comic portrait built from rectangles and ellipses.
pub fn portrait(parent: &mut ChildSpawnerCommands, person: &Person, size: f32) -> Entity {
    let w = size.max(100.0);
    let h = w * 1.16;
    let card = parent
        .spawn((
            Node {
                width: Val::Px(w),
                height: Val::Px(h),
                position_type: PositionType::Relative,
                overflow: Overflow::clip(),
                border: UiRect::all(Val::Px(4.0)),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(theme::PAPER_LIGHT),
            BorderColor::all(theme::INK),
        ))
        .id();

    let skin = tuple(person.look.skin);
    let hair = tuple(person.look.hair);
    let shirt = tuple(person.look.shirt);
    let ink = theme::INK;
    let hat = match person.look.hat {
        Hat::HardHat => theme::MUSTARD,
        Hat::SilverBrim => theme::SHADOW,
        Hat::SunHat => theme::GOLD,
        _ => theme::INK_SOFT,
    };

    parent.commands().entity(card).with_children(|p| {
        // Background stripes (cheap halftone suggestion).
        for i in 0..5 {
            ui::abs(p, 0.0, h * 0.74 + i as f32 * 17.0, w, 3.0, theme::SHADOW);
        }

        // Shoulders and neck.
        ui::comic_rect(p, w * 0.08, h * 0.77, w * 0.84, h * 0.3, shirt, 20.0);
        ui::comic_rect(p, w * 0.43, h * 0.65, w * 0.14, h * 0.16, skin, 4.0);

        // Hair behind the face.
        match person.look.hair_style {
            HairStyle::Long => {
                ui::comic_rect(p, w * 0.18, h * 0.19, w * 0.64, h * 0.52, hair, 40.0);
            }
            HairStyle::Curls => {
                ui::circle(p, w * 0.2, h * 0.2, w * 0.26, hair);
                ui::circle(p, w * 0.52, h * 0.16, w * 0.3, hair);
                ui::circle(p, w * 0.04, h * 0.38, w * 0.24, hair);
                ui::circle(p, w * 0.72, h * 0.34, w * 0.24, hair);
            }
            HairStyle::Bun => {
                ui::circle(p, w * 0.39, h * 0.08, w * 0.24, hair);
            }
            HairStyle::Bob => {
                ui::comic_rect(p, w * 0.2, h * 0.2, w * 0.6, h * 0.34, hair, 30.0);
            }
            HairStyle::Bald | HairStyle::Short => {}
        }

        // Face and ears.
        ui::comic_rect(p, w * 0.22, h * 0.2, w * 0.56, h * 0.52, skin, w * 0.28);
        ui::circle(p, w * 0.18, h * 0.4, w * 0.09, skin);
        ui::circle(p, w * 0.73, h * 0.4, w * 0.09, skin);

        // Hair front.
        match person.look.hair_style {
            HairStyle::Short | HairStyle::Long | HairStyle::Bob => {
                ui::comic_rect(p, w * 0.23, h * 0.19, w * 0.54, h * 0.1, hair, 6.0);
            }
            HairStyle::Curls => {
                ui::circle(p, w * 0.28, h * 0.18, w * 0.2, hair);
                ui::circle(p, w * 0.5, h * 0.17, w * 0.2, hair);
            }
            HairStyle::Bun => {
                ui::comic_rect(p, w * 0.23, h * 0.2, w * 0.5, h * 0.07, hair, 4.0);
            }
            HairStyle::Bald => {}
        }

        // Brows, eyes, nose, mouth.
        ui::abs(p, w * 0.32, h * 0.4, w * 0.13, 3.0, ink);
        ui::abs(p, w * 0.55, h * 0.4, w * 0.13, 3.0, ink);
        ui::circle(p, w * 0.35, h * 0.44, w * 0.05, ink);
        ui::circle(p, w * 0.58, h * 0.44, w * 0.05, ink);
        ui::abs(
            p,
            w * 0.47,
            h * 0.5,
            w * 0.06,
            4.0,
            darker(person.look.skin, 0.72),
        );
        ui::abs(p, w * 0.4, h * 0.59, w * 0.18, 4.0, theme::ROSE);

        // Blush.
        ui::circle(p, w * 0.27, h * 0.55, w * 0.06, theme::ROSE);
        ui::circle(p, w * 0.66, h * 0.55, w * 0.06, theme::ROSE);

        // Accessories.
        match person.look.accessory {
            Accessory::Glasses => {
                ui::comic_rect(p, w * 0.3, h * 0.41, w * 0.15, w * 0.12, Color::NONE, 3.0);
                ui::comic_rect(p, w * 0.53, h * 0.41, w * 0.15, w * 0.12, Color::NONE, 3.0);
                ui::abs(p, w * 0.45, h * 0.465, w * 0.08, 3.0, ink);
            }
            Accessory::Bandana => {
                ui::comic_rect(p, w * 0.38, h * 0.7, w * 0.24, h * 0.07, theme::RUST, 3.0);
            }
            Accessory::Earring => {
                ui::circle(p, w * 0.74, h * 0.51, w * 0.04, theme::GOLD);
            }
            Accessory::Tie => {
                ui::comic_rect(
                    p,
                    w * 0.47,
                    h * 0.77,
                    w * 0.06,
                    h * 0.12,
                    theme::RUST_DARK,
                    2.0,
                );
            }
            Accessory::Flower => {
                ui::circle(p, w * 0.77, h * 0.2, w * 0.09, theme::ROSE);
                ui::circle(p, w * 0.79, h * 0.22, w * 0.035, theme::GOLD);
            }
            Accessory::None => {}
        }

        // Hat.
        match person.look.hat {
            Hat::WideBrim => {
                ui::comic_rect(p, w * 0.06, h * 0.17, w * 0.88, h * 0.07, hat, 3.0);
                ui::comic_rect(p, w * 0.28, h * 0.03, w * 0.44, h * 0.16, hat, 8.0);
                ui::abs(p, w * 0.3, h * 0.15, w * 0.4, 5.0, theme::MUSTARD);
            }
            Hat::Newsboy => {
                ui::comic_rect(p, w * 0.24, h * 0.12, w * 0.54, h * 0.1, hat, 12.0);
                ui::comic_rect(p, w * 0.2, h * 0.18, w * 0.62, h * 0.04, hat, 2.0);
            }
            Hat::HardHat => {
                ui::comic_rect(p, w * 0.22, h * 0.08, w * 0.56, h * 0.13, hat, 24.0);
                ui::comic_rect(p, w * 0.15, h * 0.18, w * 0.7, h * 0.035, hat, 2.0);
            }
            Hat::SilverBrim => {
                ui::comic_rect(p, w * 0.04, h * 0.15, w * 0.92, h * 0.055, hat, 3.0);
                ui::comic_rect(p, w * 0.3, h * 0.03, w * 0.4, h * 0.14, hat, 5.0);
                ui::abs(p, w * 0.32, h * 0.14, w * 0.36, 4.0, theme::TEAL);
            }
            Hat::SunHat => {
                ui::comic_rect(p, w * 0.02, h * 0.16, w * 0.96, h * 0.07, hat, 3.0);
                ui::comic_rect(p, w * 0.28, h * 0.05, w * 0.44, h * 0.14, hat, 12.0);
            }
            Hat::Goggles => {
                ui::abs(p, w * 0.2, h * 0.23, w * 0.6, h * 0.045, theme::INK);
                ui::circle(p, w * 0.33, h * 0.17, w * 0.13, theme::TEAL);
                ui::circle(p, w * 0.55, h * 0.17, w * 0.13, theme::TEAL);
                ui::circle(p, w * 0.365, h * 0.205, w * 0.06, theme::CREAM);
                ui::circle(p, w * 0.585, h * 0.205, w * 0.06, theme::CREAM);
            }
            Hat::None => {}
        }

        // A little sparkle for everyone.
        ui::abs(p, w * 0.08, h * 0.08, w * 0.06, 3.0, theme::MUSTARD);
        ui::abs(p, w * 0.095, h * 0.05, 3.0, w * 0.12, theme::MUSTARD);
    });

    card
}

pub fn person_card(parent: &mut ChildSpawnerCommands, person: &Person, size: f32) -> Entity {
    let id = parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(4.0),
            padding: UiRect::all(Val::Px(5.0)),
            ..default()
        })
        .id();

    parent.commands().entity(id).with_children(|p| {
        portrait(p, person, size);
    });

    id
}

/// Stylised curtains and sparks for the chemistry panel. Explicitly abstract.
pub fn curtain_art(parent: &mut ChildSpawnerCommands, width: Val, height: Val) -> Entity {
    let frame = ui::art_frame(parent, width, height, theme::NIGHT);

    parent.commands().entity(frame).with_children(|p| {
        // Stage glow.
        ui::comic_rect(p, 330.0, 88.0, 440.0, 170.0, theme::CURTAIN, 70.0);
        ui::abs(p, 380.0, 150.0, 340.0, 4.0, theme::GOLD);
        ui::abs(p, 420.0, 196.0, 260.0, 4.0, theme::GOLD);

        // Curtains.
        ui::comic_rect(p, -40.0, -20.0, 300.0, 270.0, theme::CURTAIN, 10.0);
        ui::comic_rect(p, 840.0, -20.0, 300.0, 270.0, theme::CURTAIN, 10.0);
        for i in 0..5 {
            ui::abs(p, 20.0 + i as f32 * 46.0, 0.0, 5.0, 240.0, theme::RUST_DARK);
            ui::abs(
                p,
                890.0 + i as f32 * 40.0,
                0.0,
                5.0,
                240.0,
                theme::RUST_DARK,
            );
        }

        // Valance.
        ui::comic_rect(p, 220.0, -30.0, 660.0, 70.0, theme::CURTAIN, 6.0);
        for i in 0..10 {
            ui::circle(p, 235.0 + i as f32 * 65.0, 28.0, 44.0, theme::CURTAIN);
        }

        // Sparks, because this is a suggestive comic, not a biology lesson.
        for (x, y, s) in [
            (450.0, 72.0, 18.0),
            (520.0, 44.0, 12.0),
            (600.0, 82.0, 22.0),
            (680.0, 48.0, 14.0),
            (740.0, 96.0, 10.0),
            (400.0, 112.0, 10.0),
        ] {
            ui::abs(p, x, y + s / 2.0, s, 4.0, theme::GOLD);
            ui::abs(p, x + s / 2.0, y, 4.0, s, theme::GOLD);
            ui::circle(p, x + s * 0.3, y + s * 0.3, s * 0.4, theme::PAPER_LIGHT);
        }

        // A heart-ish knot of two circles and a diamond, no rotation required.
        ui::circle(p, 540.0, 102.0, 42.0, theme::ROSE);
        ui::circle(p, 574.0, 102.0, 42.0, theme::ROSE);
        ui::comic_rect(p, 553.0, 125.0, 52.0, 52.0, theme::ROSE, 6.0);
        ui::abs(p, 568.0, 136.0, 20.0, 4.0, theme::PAPER_LIGHT);
    });

    frame
}

pub fn night_sky(parent: &mut ChildSpawnerCommands, width: Val, height: Val) -> Entity {
    let frame = ui::art_frame(parent, width, height, theme::NIGHT);

    parent.commands().entity(frame).with_children(|p| {
        ui::circle(p, 760.0, 20.0, 120.0, theme::CREAM);
        ui::circle(p, 800.0, 45.0, 90.0, theme::NIGHT);

        for (x, y, d) in [
            (50.0, 24.0, 4.0),
            (120.0, 62.0, 3.0),
            (210.0, 16.0, 5.0),
            (300.0, 52.0, 3.0),
            (390.0, 22.0, 4.0),
            (500.0, 58.0, 3.0),
            (610.0, 18.0, 4.0),
            (870.0, 40.0, 3.0),
            (940.0, 16.0, 5.0),
        ] {
            ui::circle(p, x, y, d, theme::CREAM);
        }

        // Neon skyline.
        for (x, y, w, h, color) in [
            (30.0, 170.0, 80.0, 100.0, theme::SLATE),
            (100.0, 130.0, 60.0, 140.0, theme::INK_SOFT),
            (160.0, 190.0, 100.0, 80.0, theme::SLATE),
            (850.0, 160.0, 70.0, 110.0, theme::INK_SOFT),
            (920.0, 190.0, 80.0, 80.0, theme::SLATE),
        ] {
            ui::comic_rect(p, x, y, w, h, color, 2.0);
        }
        for i in 0..9 {
            ui::abs(
                p,
                40.0 + (i % 3) as f32 * 23.0,
                182.0 + (i / 3) as f32 * 22.0,
                9.0,
                9.0,
                if i % 2 == 0 { theme::NEON } else { theme::ROSE },
            );
        }
        for i in 0..6 {
            ui::abs(
                p,
                862.0 + (i % 3) as f32 * 18.0,
                176.0 + (i / 3) as f32 * 26.0,
                7.0,
                7.0,
                theme::NEON,
            );
        }

        // Rails and catenary.
        ui::abs(p, 0.0, 250.0, 1000.0, 6.0, theme::INK);
        ui::abs(p, 0.0, 240.0, 1000.0, 4.0, theme::TEAL);
        for i in 0..12 {
            ui::abs(p, 30.0 + i as f32 * 82.0, 220.0, 5.0, 32.0, theme::INK_SOFT);
            ui::abs(p, 20.0 + i as f32 * 82.0, 208.0, 48.0, 4.0, theme::NEON);
        }
        ui::abs(p, 0.0, 92.0, 1000.0, 4.0, theme::INK);
        for i in 0..5 {
            ui::abs(
                p,
                90.0 + i as f32 * 200.0,
                92.0,
                4.0,
                128.0,
                theme::INK_SOFT,
            );
        }

        ui::comic_rect(p, 0.0, 268.0, 1000.0, 80.0, theme::INK_SOFT, 24.0);
    });

    frame
}
