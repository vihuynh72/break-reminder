//! The offices one passes on the Bayshore Freeway through Santa Clara, at
//! Great America Parkway. North of the freeway stand four towers on Freedom
//! Circle: the Mission Towers, blue glass and grey granite in stripes, each
//! split by a tall drum of glass that rises over its roof, and the Santa
//! Clara Towers, two white slabs striped with ribbons of glass. South of it
//! runs a row of six-floor boxes of blue glass under white brows, all of
//! one pattern, the offices of Santa Clara Square.
//!
//! Sources: the outlines are OpenStreetMap's ways 31312164, 31312212,
//! 417918754 to 417918756 and 687721975 to 687721979 (© OpenStreetMap
//! contributors, ODbL) and, for the white towers, Santa Clara County's; the
//! tops are the county's 56.8, 52.3 and 32.8 m. The floors, drums, brows
//! and colors are by eye from photographs on Wikimedia Commons (category
//! "Office buildings in Santa Clara, California"). No photograph shows the
//! backs, which repeat the fronts.

use super::kit::{circle, dir, inset, rect, Finish, Kit, Room, Shapes};
use super::trim::curtain;
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const MISSION_TOWERS: Landmark = Landmark {
    name: "Mission Towers",
    // Between the two.
    at: (37.387620, -121.973920),
    replaces: &[
        Replace::Containing(37.388064, -121.973955),
        Replace::Containing(37.387158, -121.973895),
    ],
    bounds: [[-32.0, -2.5, -89.0], [32.0, 58.0, 89.0]],
    build: mission_towers,
};
pub const SANTA_CLARA_TOWERS: Landmark = Landmark {
    name: "Santa Clara Towers",
    at: (37.385720, -121.973122),
    replaces: &[
        Replace::Containing(37.385720, -121.973122),
        Replace::Containing(37.385560, -121.972400),
    ],
    bounds: [[-37.0, -2.5, -38.0], [102.0, 54.0, 48.0]],
    build: santa_clara_towers,
};
pub const SQUARE: Landmark = Landmark {
    name: "Santa Clara Square",
    at: (37.383253, -121.971386),
    replaces: &[
        Replace::Containing(37.382922, -121.970345),
        Replace::Containing(37.383248, -121.971379),
        Replace::Containing(37.382596, -121.969340),
        Replace::Containing(37.382754, -121.972343),
        Replace::Containing(37.383583, -121.972662),
    ],
    bounds: [[-137.0, -2.5, -77.0], [205.0, 34.0, 114.0]],
    build: |kit| {
        boxes(
            kit,
            &[
                [92.0, 36.9, 76.4, 43.8],
                [0.6, 0.6, 36.7, 68.3],
                [180.9, 73.1, 44.2, 76.7],
                [-84.6, 55.5, 69.2, 37.0],
                [-112.8, -36.7, 44.0, 75.5],
            ],
        )
    },
};
pub const SQUARE_WEST: Landmark = Landmark {
    name: "Santa Clara Square, the west offices",
    at: (37.383602, -121.975632),
    replaces: &[
        Replace::Containing(37.382905, -121.976216),
        Replace::Containing(37.382908, -121.975048),
        Replace::Containing(37.383615, -121.975636),
    ],
    bounds: [[-73.0, -2.5, -23.0], [73.0, 34.0, 118.0]],
    build: |kit| {
        boxes(
            kit,
            &[
                [-51.6, 77.5, 38.0, 76.5],
                [51.6, 77.1, 38.8, 76.3],
                [-0.3, -1.5, 76.2, 38.6],
            ],
        )
    },
};

const GRANITE: Finish = Finish::Paint(0x857C77, 0.7, 0.0);
const LINE: Finish = Finish::Paint(0xDDE0DE, 0.6, 0.1);
/// Pale metal panels: the white towers' bands, the boxes' brows.
const METAL: Finish = Finish::Paint(0xDFE4E7, 0.55, 0.1);
const PIER: Finish = Finish::Paint(0xC9CCCB, 0.8, 0.0);
const ROOF: Finish = Finish::Deck(0);
/// The boxes' white mullions, over their glass.
const MULLION: Finish = Finish::Ink {
    rgb: 0xC6D3E0,
    under: 0x3E6DA8,
    rough: 0.5,
    metal: 0.2,
};

const fn glass(tint: u32, floor: f32, ground: f32) -> Finish {
    Finish::Glass {
        room: Room::Office,
        tint,
        floor,
        ground,
    }
}

/// Glass on an outline from the ground up `floors` floors `floor` m tall
/// over a ground floor `foot` m tall, and at each floor a band of `band`,
/// `solid` m tall and centered on it, standing out to the outline.
fn striped(
    s: &mut Shapes,
    outline: &[[f64; 2]],
    [foot, floor, solid]: [f64; 3],
    floors: usize,
    [glass, band]: [Finish; 2],
) {
    let top = foot + floor * floors as f64;
    s.extrude(&inset(outline, 0.2), 0.0, top, glass, ROOF);
    for k in 0..=floors {
        let y = foot + floor * k as f64;
        s.extrude(outline, y - solid / 2.0, y + solid / 2.0, band, ROOF);
    }
}

/// The Mission Towers: each two striped blocks end to end, their corners
/// cut, and in the gap between them a drum of glass with white lines round
/// it, 6 m taller than they are.
fn mission_towers(kit: &mut Kit) {
    const FLOOR: f64 = 4.05;
    const FOOT: f64 = 5.0;
    const FLOORS: usize = 11;
    const TOP: f64 = 56.8;
    let glass = glass(0x3F86B4, FLOOR as f32, FOOT as f32);
    for (c, along) in [([-3.2, -49.4], 6.9), ([2.2, 51.5], 167.1)] {
        let middle = DVec2::from(c);
        let at = |t: f64, w: f64| -> [f64; 2] {
            (middle + dir(along) * t + dir(along + 90.0) * w).to_array()
        };
        let drum = circle(c, 13.6, 20);
        for end in [-1.0, 1.0] {
            let b = &mut kit.body;
            // Round from the drum: the corners away from it are cut.
            let block = [
                at(6.6 * end, -18.4),
                at(30.4 * end, -18.4),
                at(32.8 * end, -16.0),
                at(32.8 * end, 16.0),
                at(30.4 * end, 18.4),
                at(6.6 * end, 18.4),
            ];
            striped(b, &block, [FOOT, FLOOR, 1.7], FLOORS, [glass, GRANITE]);
            // White lines along each band's edges.
            for k in 0..=FLOORS {
                let y = FOOT + FLOOR * k as f64;
                for edge in [-0.93, 0.81] {
                    b.extrude(&block, y + edge, y + edge + 0.12, LINE, ROOF);
                }
            }
            kit.solid(&block);
        }
        let b = &mut kit.body;
        b.extrude(&drum, 0.0, TOP - 0.3, glass, ROOF);
        let ring = circle(c, 13.7, 20);
        for k in 0..=FLOORS + 1 {
            let y = FOOT + FLOOR * k as f64;
            b.extrude(&ring, y - 0.1, y + 0.1, LINE, LINE);
        }
        b.extrude(&ring, TOP - 0.5, TOP, LINE, ROOF);
        kit.solid(&drum);
        // Columns carry the drum over the doors.
        for side in [-1.0, 1.0] {
            for t in [-4.5, 4.5] {
                let p = at(t, 15.5 * side);
                kit.body.extrude(&circle(p, 0.6, 8), 0.0, FOOT, LINE, LINE);
            }
        }
    }
}

/// The Santa Clara Towers: white slabs with eleven ribbons of glass under a
/// tall blank brow, on piers.
fn santa_clara_towers(kit: &mut Kit) {
    const FLOOR: f64 = 3.95;
    const FOOT: f64 = 5.0;
    let glass = glass(0x3E6F86, FLOOR as f32, FOOT as f32);
    for (c, size) in [([-1.3, -9.5], [56.8, 31.0]), ([66.1, 19.0], [56.6, 31.8])] {
        const ALONG: f64 = 64.5;
        let slab = rect(c, size, ALONG);
        let b = &mut kit.body;
        striped(b, &slab, [FOOT, FLOOR, 2.0], 11, [glass, METAL]);
        b.extrude(&slab, 47.2, 52.3, METAL, ROOF);
        kit.solid(&inset(&slab, 0.2));
        piers(kit, c, size, ALONG, FOOT - 0.9);
    }
}

/// Piers round the ground floor of a block, 7 m or so apart.
fn piers(kit: &mut Kit, c: [f64; 2], [length, width]: [f64; 2], along: f64, top: f64) {
    for (facing, half, wide) in [
        (along, length / 2.0, width),
        (along + 90.0, width / 2.0, length),
        (along + 180.0, length / 2.0, width),
        (along + 270.0, width / 2.0, length),
    ] {
        let count = (wide / 7.0).round();
        for k in 0..=count as usize {
            let r = (wide - 0.8) * (k as f64 / count - 0.5);
            let p = DVec2::from(c) + dir(facing) * (half - 0.25) + dir(facing - 90.0) * r;
            let pier = rect(p.to_array(), [0.8, 0.6], facing + 90.0);
            kit.fine.extrude(&pier, 0.0, top, PIER, PIER);
        }
    }
}

/// Boxes of blue glass, each [x, z] of its middle and its size east-west
/// and north-south: a white ground floor on piers, five floors of glass
/// ruled in white, and a white brow with a taller screen on most of it.
fn boxes(kit: &mut Kit, all: &[[f64; 4]]) {
    const FOOT: f64 = 5.2;
    const FLOOR: f64 = 4.25;
    const BROW: f64 = FOOT + 5.0 * FLOOR;
    let glass = glass(0x3E6DA8, FLOOR as f32, FOOT as f32);
    for &[x, z, wide, deep] in all {
        let c = [x, z];
        let plan = |by: f64| rect(c, [wide - by, deep - by], 90.0);
        let b = &mut kit.body;
        b.extrude(&plan(0.4), 0.0, BROW, glass, ROOF);
        b.extrude(&plan(0.0), FOOT - 1.3, FOOT + 0.1, METAL, METAL);
        for k in 1..5 {
            let y = FOOT + FLOOR * f64::from(k);
            b.extrude(&plan(0.2), y - 0.14, y + 0.14, METAL, METAL);
        }
        b.extrude(&plan(0.0), BROW, BROW + 2.2, METAL, ROOF);
        // The screen round the machines, over two thirds of the length.
        let screen = if wide > deep {
            rect([x + wide / 6.0, z], [wide * 2.0 / 3.0, deep - 0.1], 90.0)
        } else {
            rect([x, z - deep / 6.0], [wide - 0.1, deep * 2.0 / 3.0], 90.0)
        };
        b.extrude(&screen, BROW + 2.1, 32.8, METAL, ROOF);
        kit.solid(&plan(0.4));
        let (w, d) = (wide / 2.0 - 0.18, deep / 2.0 - 0.18);
        let corner = |i: f64, j: f64| [x + i * w, z + j * d];
        for (p, q, facing) in [
            (corner(-1.0, -1.0), corner(1.0, -1.0), 0.0),
            (corner(1.0, -1.0), corner(1.0, 1.0), 90.0),
            (corner(1.0, 1.0), corner(-1.0, 1.0), 180.0),
            (corner(-1.0, 1.0), corner(-1.0, -1.0), 270.0),
        ] {
            let face = [FOOT + 1.2, BROW, BROW];
            curtain(
                &mut kit.fine,
                [p, q],
                facing,
                face,
                [3.1, FLOOR, 0.1],
                MULLION,
            );
        }
        piers(kit, c, [wide, deep], 90.0, FOOT - 1.2);
    }
}
