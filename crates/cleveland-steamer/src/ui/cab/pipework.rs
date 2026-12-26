//! Pipe runs, hoses, stays, and the long regulator lever over the backhead.

use bevy::prelude::*;

use super::super::style::*;
use super::rods::{spawn_hose, spawn_hpipe, spawn_rod, spawn_vpipe};
use super::units::spawn_rivet;

pub(super) fn spawn_pipework(parent: &mut ChildSpawnerCommands) {
    let body = IRON_BODY;
    let dark = IRON_DARK;
    let hilite = IRON_LIGHT.with_alpha(0.6);
    let dull = IRON_LIGHT.with_alpha(0.4);

    // Long horizontal pipes across the backhead.
    spawn_hpipe(parent, 22.5, 82.5, 43.2, 5.0, body, hilite);
    spawn_hpipe(parent, 23.5, 80.0, 47.0, 4.4, body, hilite);
    spawn_hpipe(parent, 22.0, 73.0, 54.9, 4.4, body, hilite);
    spawn_hpipe(parent, 29.5, 70.0, 56.9, 3.8, body, hilite);
    spawn_rod(parent, (62.0, 37.4), (88.6, 35.1), 4.0, body, hilite);
    spawn_rod(parent, (70.2, 51.0), (84.2, 51.4), 3.8, body, hilite);

    // Vertical risers feeding the wheels and injector.
    spawn_vpipe(parent, 37.8, 30.0, 43.4, 4.4, body, hilite);
    spawn_vpipe(parent, 24.4, 33.5, 47.0, 4.4, body, hilite);
    spawn_vpipe(parent, 28.4, 44.2, 54.9, 3.8, body, hilite);
    spawn_vpipe(parent, 79.2, 28.0, 47.2, 4.4, body, hilite);
    spawn_vpipe(parent, 83.8, 20.5, 56.0, 4.0, body, hilite);
    spawn_vpipe(parent, 88.2, 17.5, 68.0, 4.0, body, hilite);
    spawn_vpipe(parent, 90.7, 32.0, 79.0, 3.4, body, dull);
    spawn_vpipe(parent, 69.2, 50.5, 55.0, 3.8, body, hilite);
    spawn_vpipe(parent, 47.5, 24.8, 43.0, 4.4, body, hilite);
    spawn_vpipe(parent, 75.6, 44.5, 53.5, 3.8, body, hilite);
    spawn_vpipe(parent, 86.5, 14.2, 35.4, 4.0, body, hilite);

    // Tee fittings where the risers meet the main runs.
    for &(x, y) in &[
        (37.8, 43.2),
        (24.4, 47.0),
        (28.4, 54.9),
        (79.2, 47.0),
        (83.8, 56.0),
        (69.2, 55.0),
        (47.5, 43.2),
        (26.5, 43.0),
        (86.5, 35.4),
    ] {
        spawn_rivet(parent, x, y, 7.0, IRON_MID);
    }

    // Ribbed hoses curving down the left flank.
    spawn_hose(
        parent,
        &[
            (25.0, 33.8),
            (22.8, 42.8),
            (20.9, 52.0),
            (18.9, 62.5),
            (17.2, 73.0),
            (16.6, 81.0),
            (17.6, 87.5),
            (20.0, 91.4),
        ],
    );
    spawn_hose(
        parent,
        &[(26.6, 34.2), (24.6, 44.0), (23.0, 54.0), (21.6, 65.5)],
    );

    // Green-painted stays rising into the roof behind the gauges.
    spawn_rod(
        parent,
        (38.5, 1.5),
        (42.2, 16.5),
        9.0,
        CAB_GREEN_LIGHT,
        CAB_GREEN_TRIM.with_alpha(0.75),
    );
    spawn_rod(
        parent,
        (69.5, 0.8),
        (65.2, 11.2),
        8.0,
        CAB_GREEN_LIGHT,
        CAB_GREEN_TRIM.with_alpha(0.75),
    );

    // Dark reversing rod slanting past the gauges.
    spawn_rod(parent, (70.0, 1.0), (57.8, 21.5), 6.0, dark, dull);

    // Long curved regulator lever reaching to the right edge, with its shiny
    // steel grip.
    spawn_rod(parent, (62.0, 20.8), (72.0, 19.0), 7.0, body, hilite);
    spawn_rod(parent, (72.0, 19.0), (85.0, 19.3), 7.0, body, hilite);
    spawn_rod(parent, (85.0, 19.3), (95.0, 20.1), 6.4, body, hilite);
    spawn_rod(
        parent,
        (94.6, 20.05),
        (99.2, 20.9),
        6.0,
        IRON_GLINT,
        Color::WHITE.with_alpha(0.65),
    );
    spawn_vpipe(parent, 78.2, 19.6, 25.5, 5.0, dark, dull);
}
