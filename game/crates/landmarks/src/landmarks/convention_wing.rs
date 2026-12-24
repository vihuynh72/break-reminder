//! The wing the San Jose McEnery Convention Center gained in 2013, on West
//! San Carlos Street beside the tiled wall.
//!
//! Sources: way 962729216 (© OpenStreetMap contributors, ODbL). Heights
//! are measured from the USGS lidar survey of Santa Clara County of 2020,
//! public domain; the fronts and the colors are by eye from photographs on
//! Wikimedia Commons (category "San Jose Convention Center") and the
//! architects' pages, for shape and color only.

use super::convention_center::{glazed, BLOCK, CONCRETE, FLAT, FRAME, SITE, STREET, WHITE};
use super::kit::{Finish, Kit, Room};
use super::trim::curtain;
use super::Landmark;

pub const CONVENTION_WING: Landmark = Landmark {
    name: "San Jose McEnery Convention Center, west wing",
    at: (37.329804, -121.889601),
    replaces: BLOCK,
    bounds: [[-60.0, -1.5, -46.0], [62.0, 19.5, 64.0]],
    build: wing,
};

/// The plain white walls, in wide panels.
const PANELS: Finish = Finish::Panels {
    rgb: 0xDFE0DE,
    size: [3.0, 1.7],
    joint: 0.04,
    tone: 0.05,
};
/// The dark under the wing's roof, and its redwood.
const DARK: Finish = Finish::Paint(0x2B2E31, 0.7, 0.2);
const REDWOOD: Finish = Finish::Slats(0x7A3B26, 0.7, 0.0);
const LAMP: Finish = Finish::Paint(0xFFF3D6, 0.5, 0.0);
const RAIL: Finish = Finish::Paint(0x9DB0B5, 0.2, 0.1);
/// The wing's screen, showing nothing.
const SCREEN: Finish = Finish::Paint(0x14304C, 0.4, 0.0);

/// The wing of 2013: a white roof that lies low beside the tiled wall and
/// rises toward the street corner, hanging far out over a redwood ceiling,
/// a glass hall set back behind a terrace, and a white band that crosses
/// over the sidewalk; the ballroom's plain white box stands on top.
///
/// The street front west of the corner is not in the photographs: it
/// carries on the corner's.
fn wing(kit: &mut Kit) {
    /// The street side, the plaza side, and the edge next to the halls.
    const NORTH: f64 = -27.0;
    const EAST: f64 = 38.0;
    const SOUTH: f64 = 48.0;
    /// How deep the roof's edge is.
    const DEEP: f64 = 2.2;
    let ground = SITE.block([-32.0, 29.0], [-19.0, SOUTH]);
    let low = SITE.block([-46.8, -32.0], [-14.3, 41.0]);
    kit.solid(&ground);
    kit.solid(&low);
    let b = &mut kit.body;
    b.extrude(&ground, 0.0, 3.2, HALL, DARK);
    b.extrude(&low, 0.0, 10.2, PANELS, FLAT);
    b.extrude(
        &SITE.block([-37.0, 37.6], [-24.0, 30.0]),
        3.2,
        4.8,
        WHITE,
        FLAT,
    );
    // The hall's glass, up to the roof that falls toward the tiled wall.
    b.extrude(
        &SITE.block([-32.0, 31.0], [-14.0, -4.0]),
        4.8,
        12.1,
        HALL,
        DARK,
    );
    b.sloped(
        &SITE.block([10.0, 31.0], [-4.0, 22.0]),
        4.8,
        [9.4, 12.1],
        STREET,
        HALL,
        DARK,
    );
    b.extrude(
        &SITE.block([10.0, 31.0], [22.0, SOUTH]),
        4.8,
        9.6,
        HALL,
        DARK,
    );
    b.extrude(
        &SITE.block([-32.0, 14.5], [-15.0, 39.5]),
        11.0,
        18.4,
        PANELS,
        FLAT,
    );
    b.extrude(
        &SITE.block([-32.0, 10.0], [-4.0, SOUTH]),
        4.8,
        11.1,
        PANELS,
        FLAT,
    );
    b.extrude(
        &SITE.block([14.5, 21.5], [-2.0, 40.0]),
        9.0,
        16.0,
        PANELS,
        FLAT,
    );
    // The roof: over the street, down along the plaza, and level beside the
    // tiled wall.
    for (outline, heights, deep) in [
        (SITE.block([-37.6, EAST], [NORTH, -4.0]), [14.4, 15.2], DEEP),
        (SITE.block([14.5, EAST], [-4.0, 22.0]), [11.7, 14.4], DEEP),
        (SITE.block([14.5, EAST], [22.0, SOUTH]), [11.2, 11.7], 1.7),
    ] {
        b.slab(&outline, heights, STREET, deep, WHITE);
    }
    // Dark under the corner, and the redwood ceiling along the plaza.
    let corner = SITE.block([-37.2, EAST - 0.4], [NORTH + 0.4, -4.0]);
    b.slab(&corner, [12.15, 12.95], STREET, 0.15, DARK);
    let ceiling = SITE.block([20.0, 35.5], [-16.0, 21.8]);
    b.slab(&ceiling, [9.45, 12.2], STREET, 1.1, REDWOOD);
    // The pier under the corner.
    let pier = SITE.block([32.6, 34.0], [-22.4, -20.6]);
    b.extrude(&pier, 0.0, 12.2, DARK, DARK);
    kit.solid(&pier);

    let f = &mut kit.fine;
    for k in 0..9 {
        let v = -14.0 + 4.2 * f64::from(k);
        let y = 9.45 - 1.1 + 2.75 * (21.8 - v) / 37.8;
        f.bar(SITE.up(21.0, y, v), SITE.up(35.2, y, v), 0.14, LAMP);
    }
    // The glass along the plaza and the street, and its frame.
    let east = [SITE.at(31.0, SOUTH), SITE.at(31.0, -4.0)];
    curtain(f, east, SITE.0, [4.8, 9.4, 9.4], [2.6, 2.3, 0.1], FRAME);
    let street = [SITE.at(31.0, -14.0), SITE.at(-32.0, -14.0)];
    curtain(f, street, STREET, [4.8, 12.0, 12.0], [3.0, 2.4, 0.1], FRAME);
    // The ground floor's, with doors on the plaza.
    let east = [SITE.at(29.0, SOUTH), SITE.at(29.0, -19.0)];
    curtain(f, east, SITE.0, [0.1, 3.1, 3.1], [2.4, 2.4, 0.09], FRAME);
    let street = [SITE.at(29.0, -19.0), SITE.at(-32.0, -19.0)];
    curtain(f, street, STREET, [0.1, 3.1, 3.1], [2.4, 2.4, 0.09], FRAME);
    for v in [-9.0, -5.0, 14.0, 18.0] {
        f.doors(SITE.up(29.1, 0.0, v), SITE.0, [2.0, 2.4], [WHITE, HALL]);
    }
    // And the west end's, on the street and the side.
    let west = [SITE.at(-45.4, -14.3), SITE.at(-33.4, -14.3)];
    glazed(f, west, [0.4, 3.1]);
    for [v0, v1] in [[-12.0, 4.0], [10.0, 26.0]] {
        glazed(f, [SITE.at(-46.8, v1), SITE.at(-46.8, v0)], [0.4, 3.1]);
    }
    // The terrace's glass rail, and the screen round the band's corner.
    for (outline, from, to, finish) in [
        (SITE.block([37.4, 37.5], [-15.8, 30.0]), 4.8, 5.9, RAIL),
        (SITE.block([-37.0, 27.0], [-23.9, -23.8]), 4.8, 5.9, RAIL),
        (SITE.block([37.6, 37.9], [-24.3, -15.8]), 2.9, 5.3, SCREEN),
        (SITE.block([27.0, 37.9], [-24.3, -24.0]), 2.9, 5.3, SCREEN),
    ] {
        f.extrude(&outline, from, to, finish, finish);
    }
    let columns: Vec<_> = (0..5)
        .map(|k| SITE.at(34.0, -10.0 + 9.0 * f64::from(k)))
        .collect();
    f.columns(&columns, 0.6, 0.0, 3.2, CONCRETE);
    kit.posts(&columns, 0.3);
}

/// The wing's glass, onto its lobby.
const HALL: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x22302F,
    floor: 5.6,
    ground: 4.8,
};
