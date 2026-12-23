//! City Heights, 175 West Saint James Street, San José: a cream apartment
//! tower of fourteen floors on a tan foot, its long sides cut by two dark
//! stacks of balconies and its corners by one more behind a grey column.
//! The top two floors of each end are ribbed grey metal with tall windows,
//! a glass room between them, and over each end flares a white trellis like
//! an open box. Its low garage lies behind it to the north.
//!
//! Sources: the outline is OpenStreetMap's (way 39018318; © OpenStreetMap
//! contributors, ODbL), simplified. The heights (ends 47.2 m, middle
//! 44.6 m, trellises 51.5 m, garage 8.8 m) are measured from the 2020 USGS 3DEP lidar
//! survey of the county. Windows, balconies and colors are by eye from a
//! photograph of the west side on Wikimedia Commons, for shape and color
//! only; the east side repeats it and the narrow ends are drawn plainly.

use super::kit::{dir, inset, Finish, Kit, Room};
use super::office_walls::{glass, paint, Frame, ROOF, SHADE};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const CITY_HEIGHTS: Landmark = Landmark {
    name: "City Heights",
    at: (37.33808, -121.89565),
    // The second is its garage, two floors that the map raises as high as
    // the tower.
    replaces: &[
        Replace::Named("City Heights"),
        Replace::Containing(37.33839, -121.89584),
    ],
    bounds: [[-36.0, -1.5, -62.0], [28.0, 53.0, 28.0]],
    build,
};

const CREAM: Finish = Finish::Stucco(0xC2B6A2);
const TAN: Finish = Finish::Stucco(0x99836A);
const TRIM: Finish = paint(0xDDD8CB);
const GREY: Finish = paint(0x979C9E);
/// Ribbed sheet, drawn as narrow panels.
const METAL: Finish = Finish::Panels {
    rgb: 0x7C8389,
    size: [0.5, 8.0],
    joint: 0.12,
    tone: 0.35,
};
const TINT: u32 = 0x2A343C;
const WINDOW: Finish = glass(Room::Residence, TINT, FLOOR as f32, FOOT as f32);
const SKY_ROOM: Finish = glass(Room::Lobby, 0x5E7E82, FLOOR as f32, CREAM_TOP as f32);
const SHOP: Finish = glass(Room::Lobby, 0x2C3A3C, FOOT as f32, FOOT as f32);
const FRAME: Finish = Finish::Ink {
    rgb: 0xC9CDCD,
    under: TINT,
    rough: 0.6,
    metal: 0.0,
};
const STEEL: Finish = Finish::Paint(0xB4BABD, 0.5, 0.2);
const LOUVERS: Finish = Finish::Slats(0x8A9094, 0.5, 0.2);

/// u runs away from the freeway along Saint James Street, v toward it,
/// south-south-east.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 59.4,
};
const WEST: f64 = -12.3;
const EAST: f64 = 12.6;
/// The building is alike north and south of its middle: the ends, and the
/// balconies' slots in the long sides, from and to.
const END: f64 = 23.7;
const SLOT: [f64; 2] = [5.0, 7.9];
const DEEP: f64 = 1.5;
/// The corners cut away behind the columns.
const CORNER: f64 = 2.4;

/// The tall ground floor, the ledge over the tan foot, and the cream's top.
const FOOT: f64 = 5.4;
const FLOOR: f64 = 2.95;
const LEDGE: f64 = FOOT + FLOOR;
const CREAM_TOP: f64 = LEDGE + 11.0 * FLOOR;
const TOP: f64 = 47.2;

fn build(kit: &mut Kit) {
    kit.solid(&AXES.block([WEST, EAST], [-END, END]));
    // The core, the walls between the slots, and the narrow ends.
    let (w, e, c) = (WEST, EAST, CORNER);
    let masses = [
        ([w + DEEP, e - DEEP], [-END + c, END - c]),
        ([w, e], [-END + c, -SLOT[1]]),
        ([w, e], [-SLOT[0], SLOT[0]]),
        ([w, e], [SLOT[1], END - c]),
        ([w + c, e - c], [-END, END]),
    ];
    let b = &mut kit.body;
    for (u, v) in masses {
        let plan = AXES.block(u, v);
        b.extrude(&plan, 0.0, LEDGE, TAN, ROOF);
        b.extrude(&plan, LEDGE, CREAM_TOP, CREAM, ROOF);
        let trim = inset(&plan, -0.15);
        for y in [
            FOOT - 0.15,
            LEDGE - 0.15,
            CREAM_TOP - FLOOR,
            CREAM_TOP - 0.1,
        ] {
            b.extrude(&trim, y, y + 0.3, TRIM, ROOF);
        }
    }

    for (u, out, facing) in [
        (WEST, -1.0, AXES.bearing + 180.0),
        (EAST, 1.0, AXES.bearing),
    ] {
        long_side(kit, u, out, facing);
    }
    for (v, facing) in [(-END, AXES.bearing - 90.0), (END, AXES.bearing + 90.0)] {
        for floor in 0..12 {
            let y = FOOT + FLOOR * f64::from(floor) + 0.95;
            for u in [-6.6, -2.2, 2.5, 6.9] {
                pane(kit, [u, v], facing, y, [1.5, 1.3]);
            }
        }
        for u in [-6.6, 6.9] {
            window(kit, [u, v], facing, 0.4, [2.2, 4.3]);
            window(kit, [u, v], facing, CREAM_TOP + 0.5, [1.7, 5.0]);
        }
    }
    corners(kit);
    garage(kit);

    // Between the ends, a glass room under a thin roof.
    let b = &mut kit.body;
    let room = AXES.block([WEST + 1.2, EAST - 1.2], [-8.2, 8.2]);
    b.extrude(&room, CREAM_TOP, 44.1, SKY_ROOM, ROOF);
    let roof = AXES.block([WEST + 0.2, EAST - 0.2], [-8.2, 8.2]);
    b.extrude(&roof, 44.1, 44.6, GREY, ROOF);
    let (w, e) = (WEST + 1.2, EAST - 1.2);
    for (a, b) in [([w, 8.2], [w, -8.2]), ([e, -8.2], [e, 8.2])] {
        AXES.wall(a, b)
            .uprights(&mut kit.fine, 12, [CREAM_TOP, 44.1], 0.1, STEEL);
    }
    for side in [-1.0, 1.0] {
        end(kit, side);
    }
}

/// A window's glass, its foot `y` m up a wall.
fn pane(kit: &mut Kit, [u, v]: [f64; 2], facing: f64, y: f64, [wide, high]: [f64; 2]) {
    let p = DVec2::from(AXES.at(u, v)) + dir(facing) * 0.05;
    let half = wide / 2.0;
    let outline = [[-half, 0.0], [half, 0.0], [half, high], [-half, high]];
    kit.signature.pane(&outline, [p.x, y, p.y], facing, WINDOW);
}

/// A window of three lights, with its bars.
fn window(kit: &mut Kit, at: [f64; 2], facing: f64, y: f64, size: [f64; 2]) {
    pane(kit, at, facing, y, size);
    let p = DVec2::from(AXES.at(at[0], at[1])) + dir(facing) * 0.07;
    let [half, high] = [size[0] / 2.0, size[1]];
    let bars = [
        [[-half / 3.0, 0.0], [-half / 3.0, high]],
        [[half / 3.0, 0.0], [half / 3.0, high]],
        [[-half, high * 0.68], [half, high * 0.68]],
    ];
    kit.fine.strokes([p.x, y, p.y], facing, &bars, 0.07, FRAME);
}

/// A long side: windows, the two stacks of balconies, and the foot.
fn long_side(kit: &mut Kit, u: f64, out: f64, facing: f64) {
    for side in [-1.0, 1.0] {
        for (v, wide) in [(1.75, 1.7), (10.3, 1.7), (14.6, 1.7), (18.8, 1.5)] {
            let v = v * side;
            for floor in 0..12 {
                let y = FOOT + FLOOR * f64::from(floor) + 0.95;
                window(kit, [u, v], facing, y, [wide, 1.35]);
            }
            // The doors stand between the middle ones.
            if v.abs() > 2.0 {
                window(kit, [u, v], facing, 0.4, [2.1, 1.9]);
            }
            window(kit, [u, v], facing, 2.9, [2.1, 1.9]);
        }

        let middle = side * (SLOT[0] + SLOT[1]) / 2.0;
        let wide = SLOT[1] - SLOT[0];
        let back = AXES.at(u - out * (DEEP - 0.05), middle);
        let half = wide / 2.0;
        let glass = [
            [-half, 0.3],
            [half, 0.3],
            [half, CREAM_TOP],
            [-half, CREAM_TOP],
        ];
        kit.signature
            .pane(&glass, [back[0], 0.0, back[1]], facing, WINDOW);
        let edge = AXES.at(u, middle);
        let mut rails = Vec::new();
        for floor in 0..12 {
            let y = FOOT + FLOOR * f64::from(floor);
            let (a, b) = (u - out * DEEP, u + out * 0.1);
            let slab = AXES.block([a.min(b), a.max(b)], [middle - half, middle + half]);
            kit.fine.extrude(&slab, y - 0.12, y + 0.12, GREY, GREY);
            for up in [0.55, 1.1] {
                rails.push([[-half, y + up], [half, y + up]]);
            }
        }
        kit.fine
            .strokes([edge[0], 0.0, edge[1]], facing, &rails, 0.06, STEEL);
    }
    // A thin steel canopy over the pavement, and the way in.
    let (a, b) = (u, u + out * 1.3);
    let canopy = AXES.block([a.min(b), a.max(b)], [-END + 3.0, END - 3.0]);
    kit.fine.extrude(&canopy, 2.86, 2.98, GREY, GREY);
    let [x, z] = AXES.at(u + out * 0.08, 0.0);
    kit.fine
        .doors([x, 0.0, z], facing, [2.2, 2.5], [STEEL, SHOP]);
}

/// A grey column at each corner with balconies between it and the walls.
fn corners(kit: &mut Kit) {
    for (u, su) in [(WEST, 1.0), (EAST, -1.0)] {
        for (v, sv) in [(-END, 1.0), (END, -1.0)] {
            let span = |from: f64, sign: f64, size: f64| {
                let to = from + sign * size;
                [from.min(to), from.max(to)]
            };
            let column = AXES.block(span(u, su, 1.0), span(v, sv, 1.0));
            kit.body.extrude(&column, 0.0, CREAM_TOP, GREY, GREY);
            kit.solid(&column);
            let floor = AXES.block(span(u, su, CORNER), span(v, sv, CORNER));
            for k in 0..=12 {
                let y = FOOT + FLOOR * f64::from(k);
                kit.fine.extrude(&floor, y - 0.12, y + 0.12, GREY, GREY);
            }
        }
    }
}

/// The garage behind: two decks of long dark openings.
fn garage(kit: &mut Kit) {
    let blocks = [
        ([-12.4, 30.0], [-41.5, -END + 0.1]),
        ([-5.7, 30.0], [-52.9, -41.4]),
    ];
    for (u, v) in blocks {
        let plan = AXES.block(u, v);
        kit.solid(&plan);
        kit.body.extrude(&plan, 0.0, 3.2, TAN, ROOF);
        kit.body.extrude(&plan, 3.2, 8.4, CREAM, ROOF);
        kit.body.extrude(&inset(&plan, -0.15), 8.4, 8.8, TRIM, ROOF);
        let corners = [[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]];
        for wall in AXES.walls(&corners) {
            let bays = (wall.length() / 5.6).round();
            let bay = wall.length() / bays;
            for k in 0..bays as usize {
                let along = bay * (k as f64 + 0.5);
                for y in [1.0, 4.6] {
                    wall.pane(&mut kit.signature, along, y, [bay - 1.2, 1.5], SHADE);
                }
            }
        }
    }
}

/// The metal floors over one end, and the trellis over them.
fn end(kit: &mut Kit, side: f64) {
    let cut = 2.4;
    let mut plan = vec![
        [WEST, 8.0],
        [EAST, 8.0],
        [EAST, END - cut],
        [EAST - cut, END],
        [WEST + cut, END],
        [WEST, END - cut],
    ];
    for p in &mut plan {
        p[1] *= side;
    }
    let plan = AXES.plan(&plan);
    kit.body.extrude(&plan, CREAM_TOP, TOP - 0.3, METAL, ROOF);
    kit.body
        .extrude(&inset(&plan, -0.2), TOP - 0.4, TOP, TRIM, ROOF);
    for (u, facing) in [(WEST, AXES.bearing + 180.0), (EAST, AXES.bearing)] {
        for v in [10.3, 14.6, 18.8] {
            window(kit, [u, v * side], facing, CREAM_TOP + 0.5, [1.7, 5.0]);
        }
    }

    // A louvered box, and round it the trellis, leaning out and up.
    let middle = 15.8 * side;
    let ring = |[a, b]: [f64; 2]| [[-a, -b], [a, -b], [a, b], [-a, b]];
    let [inner, outer] = [ring([6.4, 3.8]), ring([11.4, 7.0])];
    let place = |p: [f64; 2], y: f64| {
        let [x, z] = AXES.at(0.15 + p[0], middle + p[1]);
        [x, y, z]
    };
    let walls: Vec<_> = inner
        .iter()
        .map(|&p| place(p, 0.0))
        .map(|p| [p[0], p[2]])
        .collect();
    kit.body.extrude(&walls, TOP - 0.1, 48.9, LOUVERS, ROOF);
    let lerp = |a: [f64; 2], b: [f64; 2], t: f64| [0, 1].map(|k| a[k] + (b[k] - a[k]) * t);
    let height = |t: f64| 48.9 + 2.5 * t;
    for k in 0..4 {
        let j = (k + 1) % 4;
        kit.signature
            .bar(place(outer[k], 51.4), place(outer[j], 51.4), 0.24, STEEL);
        for t in [0.0, 0.33, 0.67] {
            let [a, b] = [(inner[k], outer[k]), (inner[j], outer[j])].map(|(p, q)| lerp(p, q, t));
            kit.signature
                .bar(place(a, height(t)), place(b, height(t)), 0.2, STEEL);
        }
        for t in [0.33, 0.67, 1.0] {
            let [a, b] = [inner, outer].map(|r| lerp(r[k], r[j], t));
            kit.fine.bar(place(a, 48.9), place(b, 51.4), 0.16, STEEL);
        }
        for t in [0.17, 0.5] {
            let [a, b] = [(inner[k], outer[k]), (inner[j], outer[j])].map(|(p, q)| lerp(p, q, t));
            kit.fine
                .bar(place(a, height(t)), place(b, height(t)), 0.14, STEEL);
        }
    }
}
