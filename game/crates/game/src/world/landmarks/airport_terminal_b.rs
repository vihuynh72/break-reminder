//! San José's Terminal B (2010): a hall under three overlapping shells of
//! white perforated metal, each coming down to a foot at the curb and
//! sweeping up off a wall of green glass; a long concourse whose road front
//! is a wave of brushed metal over a dark base; and, past its end, the
//! international building.
//!
//! Its outline is the county's, in the map pack, and OpenStreetMap's ways
//! 95002414 and 95002423 with their parts (© OpenStreetMap contributors,
//! ODbL). The hall's top is the airport layout plan's of 2020, the
//! international building's OpenStreetMap's. Shapes and colors are by eye
//! from photographs.

use super::airport::{at, block, paint, part_way, sheet, AXIS, CONCRETE, DARK, WHITE};
use super::kit::{rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use crate::world::facade::{tag, Pattern, Surface};
use bevy::prelude::Color;

pub const TERMINAL_B: Landmark = Landmark {
    name: "San José Airport",
    // At the inner corner between the concourse and the hall.
    at: (37.365406, -121.924837),
    // The map has the hall, the north concourse and the international
    // building as one outline. The narrow south concourse, of the same
    // name, stays the map's.
    replaces: &[Replace::Containing(37.365406, -121.924837)],
    bounds: [[-375.0, -3.0, -420.0], [150.0, 23.0, 165.0]],
    build: terminal_b,
};

const ROOF: Finish = Finish::Paint(0xDCDEDD, 0.85, 0.0);
/// The hall's green glass.
const HALL_GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x4F6E6A,
    floor: 5.6,
    ground: 5.2,
};
/// The concourse's masonry base.
const BASE: Finish = Finish::Panels {
    rgb: 0x55585B,
    size: [3.0, 1.6],
    joint: 0.04,
    tone: 0.4,
};
/// The blue-grey ribbed cladding on the concourse's end.
const RIBBED: Finish = Finish::Slats(0x8C98A3, 0.5, 0.3);
/// The international building's pale panels.
const PALE: Finish = Finish::Panels {
    rgb: 0xD3D4D1,
    size: [3.0, 1.5],
    joint: 0.04,
    tone: 0.3,
};
/// The hall's back wall.
const BEIGE: Finish = Finish::Paint(0xD9D2C4, 0.85, 0.0);
const DARK_GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2C3338,
    floor: 5.0,
    ground: 4.6,
};

/// A solid with the same `section`, [across, up] m, from `u[0]` to `u[1]`.
fn along(shapes: &mut Shapes, section: &[[f64; 2]], u: [f64; 2], finish: Finish) {
    let [x, z] = at((u[0] + u[1]) / 2.0, 0.0);
    shapes.upright(section, [x, 0.0, z], AXIS, u[1] - u[0], finish);
}

/// The shells' perforated metal, in courses about 1.3 m tall.
fn perforated() -> Color {
    let surface = Surface::Panels {
        rgb: 0xE2E4E5,
        size: [3.0, 1.3],
        joint: 0.05,
        tone: 0.3,
    };
    tag(0, 0, surface)
}

/// A shell's section, [toward the road, up] m, from its foot at the curb
/// over the hall to the concourse behind it.
const SHELL: [[f64; 2]; 11] = [
    [25.0, 0.7],
    [27.4, 3.6],
    [28.6, 7.2],
    [28.4, 10.8],
    [26.6, 14.4],
    [23.0, 17.8],
    [17.5, 20.4],
    [11.0, 21.9],
    [4.0, 22.1],
    [-3.5, 21.0],
    [-10.0, 18.6],
];
/// How much of the section a shell's lower edge has climbed at its far end:
/// 16 m up, over the glass.
const SWEPT: f64 = 0.32;
/// The glass under a shell, its road wall canted out.
const HALL: [[f64; 2]; 8] = [
    [-9.0, -2.0],
    [21.9, -2.0],
    [23.5, 15.8],
    [17.0, 19.3],
    [10.7, 20.8],
    [4.0, 21.0],
    [-3.3, 19.9],
    [-9.0, 17.9],
];
/// The shells, north-west to south-east: from and to, the glass under each,
/// and how tall beside the middle one, which stands over the ends of the
/// other two with glass in the arches between.
const SHELLS: [([f64; 2], [f64; 2], f64); 3] = [
    ([5.0, 68.0], [17.5, 68.5], 0.92),
    ([56.0, 125.0], [68.5, 120.5], 1.0),
    ([113.0, 176.0], [120.5, 171.0], 0.92),
];
/// How far a shell's edge leans in from its foot to its top.
const LEAN: f64 = 11.0;

/// The concourse's section behind its road front, its roof falling in a
/// curve to the planes' side.
const CONCOURSE: [[f64; 2]; 9] = [
    [-0.4, 5.0],
    [-0.4, 19.6],
    [-1.4, 21.6],
    [-3.2, 21.6],
    [-8.0, 17.6],
    [-14.0, 14.2],
    [-21.0, 11.6],
    [-31.2, 9.9],
    [-31.2, 5.0],
];
/// The wave of the concourse's road front.
const WAVE: [[f64; 2]; 9] = [
    [2.6, 4.8],
    [1.6, 6.6],
    [1.0, 8.6],
    [1.2, 10.8],
    [2.0, 13.0],
    [2.4, 15.0],
    [1.9, 17.0],
    [0.7, 18.9],
    [-1.2, 20.8],
];

/// How high the glass reaches `v` m toward the road.
fn under(v: f64) -> f64 {
    let edge = HALL[2..].windows(2).find(|w| v >= w[1][0]);
    let [a, b] = edge.map_or([HALL[6], HALL[7]], |w| [w[0], w[1]]);
    a[1] + (b[1] - a[1]) * (v - a[0]) / (b[0] - a[0])
}

fn terminal_b(kit: &mut Kit) {
    hall(kit);
    concourse(kit);
    international(kit);
}

fn hall(kit: &mut Kit) {
    let white = paint(0xF0F1F0, 0.5, 0.0, Pattern::Flat);
    for ([from, to], glass, tall) in SHELLS {
        let body = &mut kit.body;
        let raised = |section: &[[f64; 2]]| -> Vec<[f64; 2]> {
            section.iter().map(|&[v, y]| [v, y * tall]).collect()
        };
        let section = raised(&SHELL);
        let place = |[u, v, y]: [f64; 3]| {
            let [x, z] = at(u, v);
            [x, y, z]
        };
        // The lower edge stays on the foot a little way, then climbs
        // and levels off; the near edge leans away from the foot.
        let corner = |s: f64, r: f64| {
            let climb = 1.0 - (1.0 - ((s - 0.04) / 0.96).max(0.0)).powf(2.2);
            let low = SWEPT * climb;
            let share = low + (1.0 - low) * r;
            let near = from + LEAN * (share / 0.45).min(1.0);
            [near + (to - near) * s, share]
        };
        let faces = [perforated(), white];
        sheet(body, &section, [12, 10], 0.35, corner, place, faces);
        // The steel arch along the near edge, standing on a block.
        let steps = 10;
        let arch: Vec<[f64; 3]> = (0..=steps)
            .map(|k| {
                let r = f64::from(k) / f64::from(steps);
                let [u, share] = corner(0.0, r);
                let [v, y] = part_way(&section, share);
                place([u + 0.4, v - 0.75, y - 0.45])
            })
            .collect();
        for w in arch.windows(2) {
            body.bar(w[0], w[1], 0.7, WHITE);
        }
        let foot = block([from - 1.5, from + 3.5], [23.6, 26.4]);
        body.extrude(&foot, 0.0, 0.9, CONCRETE, CONCRETE);
        kit.solid(&foot);
        along(&mut kit.body, &raised(&HALL), glass, HALL_GLASS);
        // White sunshades across the glass, on the road and at the ends.
        for k in 0..6 {
            let y = 2.7 + 2.6 * f64::from(k);
            let v = 21.9 + 1.7 * (y + 2.0) / 18.0;
            let shade = block(glass, [v - 0.1, v + 0.35]);
            kit.fine.extrude(&shade, y, y + 0.16, WHITE, WHITE);
            for u in [glass[0] - 0.2, glass[1] + 0.2] {
                let bar = block([u - 0.1, u + 0.1], [-8.5, v]);
                kit.fine.extrude(&bar, y, y + 0.16, WHITE, WHITE);
            }
        }
        // The posts between the panes, along the road and across the ends.
        let count = ((glass[1] - glass[0]) / 3.4).round();
        let post = |shapes: &mut Shapes, foot: [f64; 2], head: [f64; 2], top: f64| {
            let ([ax, az], [bx, bz]) = (at(foot[0], foot[1]), at(head[0], head[1]));
            shapes.bar([ax, 0.0, az], [bx, top, bz], 0.14, WHITE);
        };
        for k in 0..=count as usize {
            let u = glass[0] + (glass[1] - glass[0]) * k as f64 / count;
            let (foot, head) = ([u, 22.1], [u, 23.5]);
            post(&mut kit.fine, foot, head, 15.8 * tall);
        }
        for u in [glass[0], glass[1]] {
            for k in 0..8 {
                let v = -5.5 + 3.4 * f64::from(k);
                post(&mut kit.fine, [u, v], [u, v], tall * under(v));
            }
        }
        // The canopy over the curb, on posts, between this foot and the
        // next or the hall's end.
        let far = if to > 170.0 { 173.0 } else { to - 16.0 };
        let canopy = block([from + 14.0, far], [22.6, 31.0]);
        kit.body.extrude(&canopy, 4.4, 5.4, WHITE, WHITE);
        let count = ((far - from - 16.0) / 5.0).round();
        for k in 0..=count as usize {
            let u = from + 15.0 + (far - from - 16.0) * k as f64 / count;
            let [x, z] = at(u, 30.2);
            kit.fine.bar([x, 0.0, z], [x, 4.6, z], 0.24, WHITE);
        }
    }
    // The solid part behind, toward the planes.
    let back = [
        [-8.0, 5.0],
        [-8.0, 17.0],
        [-12.0, 14.9],
        [-18.0, 12.4],
        [-24.0, 10.8],
        [-31.2, 9.9],
        [-31.2, 5.0],
    ];
    along(&mut kit.body, &back, [5.0, 167.0], BEIGE);
    let base = block([5.0, 167.0], [-31.2, -8.0]);
    kit.body.extrude(&base, 0.0, 5.0, BASE, BASE);
    kit.solid(&block([5.0, 171.0], [-31.2, 22.0]));
    // The airport's name on a low wall at the hall's near corner.
    let [x, z] = at(-3.0, 30.0);
    let (facing, ink) = (AXIS - 120.0, Finish::Paint(0x4A3F2A, 0.6, 0.0));
    let panel = Finish::Paint(0xCDBE94, 0.8, 0.0);
    let size = [9.5, 2.2, 0.6];
    let name = "SAN JOSE INTERNATIONAL AIRPORT";
    kit.fine
        .sign([x, 0.0, z], facing, size, name, 0.36, [panel, ink]);
    kit.solid(&rect([x, z], [9.5, 0.6], facing + 90.0));
}

fn concourse(kit: &mut Kit) {
    let (near, far) = (15.0, -356.0);
    let base = block([far, near], [-31.2, 0.2]);
    kit.body.extrude(&base, 0.0, 5.0, BASE, BASE);
    kit.solid(&base);
    along(&mut kit.body, &CONCOURSE, [far, near], ROOF);
    along(&mut kit.body, &CONCOURSE, [far - 0.6, far], RIBBED);
    // The glass toward the planes, and the gates' bridges.
    let airside = block([far + 3.0, 160.0], [-31.7, -31.2]);
    kit.body.extrude(&airside, 5.4, 9.2, DARK_GLASS, ROOF);
    for u in [
        164.8, 119.0, 73.4, 27.6, -18.0, -63.8, -118.7, -164.5, -210.3, -256.0, -310.7, -338.0,
    ] {
        let bridge = block([u - 1.6, u + 1.6], [-43.4, -31.2]);
        kit.body.extrude(&bridge, 3.4, 6.4, ROOF, ROOF);
    }
    // The thin dark blade along the top of the road front, past its end.
    let blade = block([far - 5.0, 8.0], [-3.4, 0.8]);
    kit.body.extrude(&blade, 21.65, 22.1, DARK, ROOF);

    let place = |out: f64| {
        move |[u, v, y]: [f64; 3]| {
            let [x, z] = at(u, v + out);
            [x, y, z]
        }
    };
    let brushed = paint(0xA6ABB0, 0.35, 0.6, Pattern::Flat);
    // The wave in two lengths, the end one standing out from the other.
    for ([from, to], out) in [([far, -286.0], 0.9), ([-290.0, near - 6.0], 0.0)] {
        let corner = |s: f64, r: f64| [from + (to - from) * s, r];
        let faces = [brushed, brushed];
        sheet(
            &mut kit.body,
            &WAVE,
            [1, 16],
            0.3,
            corner,
            place(out),
            faces,
        );
    }
    // The dark wall between it and the hall.
    let wall = block([near - 6.0, near + 0.5], [-0.4, 0.4]);
    kit.body.extrude(&wall, 0.0, 19.4, BASE, DARK);
}

/// The international building between the terminals: a pale box behind a
/// lower one of glass, and a link to the concourse.
fn international(kit: &mut Kit) {
    let tall = block([-513.0, -427.0], [-30.5, -4.0]);
    let glass = block([-498.0, -427.0], [-4.0, 3.5]);
    let low = block([-497.5, -470.5], [-38.0, -30.5]);
    let link = block([-427.0, -356.6], [-31.0, -16.5]);
    let body = &mut kit.body;
    body.extrude(&tall, 0.0, 14.8, PALE, ROOF);
    body.extrude(&glass, 0.0, 9.1, HALL_GLASS, ROOF);
    body.extrude(&low, 0.0, 5.0, PALE, ROOF);
    body.extrude(&link, 0.0, 9.0, PALE, ROOF);
    for outline in [&tall, &glass, &low, &link] {
        kit.solid(outline);
    }
}
