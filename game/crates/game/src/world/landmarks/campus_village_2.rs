//! Campus Village 2 (2016), San José State University's ten-floor
//! residence hall on Paseo de San Carlos west of Building B: two bars
//! across the block joined by a stepped spine, in light grey panels with its
//! windows in bands of darker grey running up every face, over a base of
//! red-brown brick two floors tall between broad cream pilasters, with the
//! windows of both floors in it and a cream band over it; the lobby's glass
//! on the paseo; the bars' ends in terracotta panels standing a little
//! higher; on the south bar's west end, toward the pool deck, a stair
//! glazed full height in blue-framed glass over a glazed entrance; and a
//! plant room on the roof.
//!
//! Sources: the outline is OpenStreetMap's (way 594034896; ©
//! OpenStreetMap contributors, ODbL), simplified to half a meter; the
//! height the county's (39 m to the plant room) and the ten floors the
//! university's housing pages. The colors, the brick base and the glazed
//! stair are by eye from a photograph of the recreation centre's pool deck
//! on the university's newsroom (2019), for shape and color only. Only the
//! west face shows in it; the base's brick runs round the other faces as
//! it does there.

use super::kit::{bearing, dir, inset, rect, Finish, Kit, Render, Room};
use super::trim::curtain;
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;
use pitstop_map::tile::inside;

pub const CAMPUS_VILLAGE_2: Landmark = Landmark {
    name: "Campus Village 2",
    // Inside the spine, in the same map tile as the outline.
    at: (37.335013, -121.878629),
    replaces: &[Replace::Named("Campus Village 2")],
    bounds: [[-36.0, -1.5, -42.0], [38.0, 40.0, 45.0]],
    build,
};

/// Light grey panels, cooler than they look because the sun here warms
/// them; their windows are drawn.
const PANELS: Finish = Finish::Stucco(0x99A3B3);
/// The darker grey bands the windows stand in, and the rooms behind them.
const BAND: Finish = Finish::Paint(0x7A828C, 0.8, 0.1);
const WINDOW: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x2B3238,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// How far apart the bands of windows stand, at most.
const COLUMN: f64 = 3.6;
/// The terracotta panels at the bars' ends.
const RED: Finish = Finish::Rendered {
    kind: Kind::Apartment,
    look: 82,
    floor: FLOOR as f32,
    ground: GROUND as f32,
    render: Render::Terracotta,
};
/// The lobby's glass on the paseo and the glass of the base's windows and
/// the stair's entrance.
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2B3238,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The cream pilasters, band, sills and copings.
const TRIM: Finish = Finish::Paint(0xDADBD8, 0.7, 0.0);
/// The base's red-brown brick, greyer than it looks because the sun here
/// warms it toward orange: as Uchida Hall's, which measures the same
/// against the cream beside it as the photograph does.
const BRICK: Finish = Finish::Brick(0x5E3834);
/// Window frames, mullions, the lobby's kerb and door frames.
const BASE: Finish = Finish::Paint(0x3E4246, 0.5, 0.3);
/// The stair's glass and its blue frame.
const STAIR: Finish = Finish::Glass {
    room: Room::Stair,
    tint: 0x3E6A78,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
const STAIR_FRAME: Finish = Finish::Paint(0x46708E, 0.45, 0.4);
const PLANT: Finish = Finish::Paint(0xB9BCBE, 0.7, 0.1);
const ROOF: Finish = Finish::Deck(3);

const GROUND: f64 = 4.5;
const FLOOR: f64 = 3.0;
const TOP: f64 = GROUND + 9.0 * FLOOR;
/// The brick base runs up past the first floor, under a cream band.
const BRICK_TOP: f64 = GROUND + 0.5 + FLOOR;
const BAND_TOP: f64 = BRICK_TOP + 0.6;
/// The bearing along Paseo de San Carlos eastward, and across it
/// southward.
const ACROSS: f64 = 59.5;
const ALONG: f64 = ACROSS + 90.0;

fn build(kit: &mut Kit) {
    let outline = plan(&OUTLINE);
    kit.solid(&outline);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, BRICK_TOP, BRICK, ROOF);
    b.extrude(&inset(&outline, -0.15), BRICK_TOP, BAND_TOP, TRIM, TRIM);
    b.extrude(&outline, BAND_TOP, TOP, PANELS, ROOF);
    b.extrude(&outline, TOP, TOP + 1.2, TRIM, ROOF);
    for end in [&NORTH_END[..], &SOUTH_END[..]] {
        b.extrude(&plan(end), BRICK_TOP, TOP + 2.4, RED, ROOF);
    }
    b.extrude(&plan(&PLANT_ROOM), TOP + 1.2, 39.0, PLANT, ROOF);
    faces(kit, &outline);
    lobby(kit);
    stair(kit);
    let [x, z] = at(RESIDENTS[0] + 0.05, RESIDENTS[1]);
    kit.fine
        .doors([x, 0.0, z], ACROSS, [1.9, 2.7], [BASE, LOBBY]);
}

/// The residents' door toward the 9th Street walk, where the university's
/// access map marks it, as [u, v] on the wall; the lobby's is on the
/// paseo (see [`lobby`]).
const RESIDENTS: [f64; 2] = [15.2, 0.0];
/// The lobby's glass on the paseo, from `u` to `u` along it.
const LOBBY_SPAN: [f64; 2] = [-6.0, 12.7];
/// The stair's face: the south bar's west end, from `v` to `v`.
const STAIR_SPAN: [f64; 2] = [31.0, 39.6];

/// Every face 2.5 m long or more, in columns about [`COLUMN`] m apart: up
/// the panels, but where the ends stand in front of them, a band of darker
/// grey with a window on each floor; in the brick base, but at the stair,
/// a window on each of its two floors under a grey head, a stone sill under
/// the ground floor's (where the lobby and the residents' door are not),
/// and cream pilasters at the corners and between every other pair of
/// columns.
fn faces(kit: &mut Kit, outline: &[[f64; 2]]) {
    let ring: Vec<DVec2> = outline.iter().map(|&p| DVec2::from(p)).collect();
    let ends: Vec<Vec<DVec2>> = [&NORTH_END[..], &SOUTH_END[..]]
        .iter()
        .map(|end| plan(end).into_iter().map(DVec2::from).collect())
        .collect();
    let height = TOP - BAND_TOP;
    let band = rect([0.0, BAND_TOP + height / 2.0], [1.7, height], 90.0);
    let n = ring.len();
    for k in 0..n {
        let (a, b) = (ring[k], ring[(k + 1) % n]);
        let length = a.distance(b);
        if length < 2.5 {
            continue;
        }
        let count = (length / COLUMN).ceil();
        let along = (b - a) / length;
        let mut out = along.perp();
        if inside(std::slice::from_ref(&ring), (a + b) / 2.0 + out * 0.5) {
            out = -out;
        }
        let facing = bearing([0.0, 0.0], out.to_array());
        let stair = |p: DVec2| {
            let [u, v] = local(p);
            u < -14.0 && (STAIR_SPAN[0]..STAIR_SPAN[1]).contains(&v)
        };
        // The ground floor's windows give way to the lobby and the
        // residents' door.
        let door = |p: DVec2| {
            let [u, v] = local(p);
            let lobby = (v + 35.7).abs() < 0.3 && (LOBBY_SPAN[0]..LOBBY_SPAN[1]).contains(&u);
            let residents = (u - RESIDENTS[0]).abs() < 0.3 && (v - RESIDENTS[1]).abs() < 1.8;
            lobby || residents
        };
        let clear = |p: DVec2| !door(p) && !stair(p);
        let width = length / count;
        for i in (0..=count as usize).step_by(2) {
            let p = a + along * (width * i as f64);
            if clear(p - along * 0.8) && clear(p + along * 0.8) {
                let q = (p + out * 0.1).to_array();
                kit.fine
                    .extrude(&rect(q, [0.3, 1.4], facing), 0.0, BRICK_TOP, TRIM, TRIM);
            }
        }
        for i in 0..count as usize {
            let p = a + along * (width * (i as f64 + 0.5));
            let on = |d: f64| {
                let q = p + out * d;
                [q.x, 0.0, q.y]
            };
            if !inside(&ends, p + out * 0.1) && !stair(p) {
                kit.signature.pane(&band, on(0.02), facing, BAND);
                for floor in 1..9 {
                    let sill = GROUND + 0.5 + FLOOR * f64::from(floor) + 0.9;
                    let glass = rect([0.0, sill + 0.8], [1.1, 1.6], 90.0);
                    kit.signature.pane(&glass, on(0.04), facing, WINDOW);
                }
            }
            if stair(p) {
                continue;
            }
            let f = &mut kit.fine;
            let head = rect([0.0, BRICK_TOP - 0.18], [width, 0.36], 90.0);
            f.pane(&head, on(0.02), facing, BAND);
            let ground = !door(p);
            for (sill, tall, glass) in [(0.75, 2.6, LOBBY), (GROUND + 1.4, 1.6, WINDOW)] {
                if sill < GROUND && !ground {
                    continue;
                }
                let frame = rect([0.0, sill + tall / 2.0], [1.3, tall + 0.2], 90.0);
                f.pane(&frame, on(0.02), facing, BASE);
                let pane = rect([0.0, sill + tall / 2.0], [1.08, tall - 0.02], 90.0);
                f.pane(&pane, on(0.04), facing, glass);
            }
            if ground {
                let sill = rect((p + out * 0.08).to_array(), [0.16, 1.5], facing);
                f.extrude(&sill, 0.55, 0.65, TRIM, TRIM);
            }
        }
    }
}

/// The lobby's glass wall on the paseo between the bar's terracotta end
/// and its corner: a dark kerb, mullions and a transom, its doors under a
/// canopy, and the brick's head and pilaster at each end of it.
fn lobby(kit: &mut Kit) {
    const FACE: f64 = -35.7;
    let [u0, u1] = LOBBY_SPAN;
    let north = ACROSS - 90.0;
    let middle = at((u0 + u1) / 2.0, FACE - 0.05);
    let length = u1 - u0;
    let b = &mut kit.body;
    b.extrude(
        &rect(middle, [0.1, length], north),
        0.0,
        GROUND,
        LOBBY,
        LOBBY,
    );
    let f = &mut kit.fine;
    f.extrude(&rect(middle, [0.16, length], north), 0.0, 0.35, BASE, BASE);
    // From its right end as seen from the paseo.
    curtain(
        f,
        [at(u1, FACE - 0.1), at(u0, FACE - 0.1)],
        north,
        [0.35, GROUND, GROUND],
        [1.55, 2.6, 0.1],
        BASE,
    );
    let door = at(4.0, FACE - 0.12);
    f.doors([door[0], 0.0, door[1]], north, [3.2, 2.7], [BASE, LOBBY]);
    let canopy = rect(at(4.0, FACE - 1.6), [3.2, 6.2], north);
    f.extrude(&canopy, 3.35, 3.6, TRIM, TRIM);
    for u in [u0, u1] {
        let pilaster = rect(at(u, FACE - 0.1), [0.3, 1.4], north);
        f.extrude(&pilaster, 0.0, BRICK_TOP, TRIM, TRIM);
    }
}

/// The stair on the south bar's west end: glass full height from the
/// band over the base to the coping, framed in blue at every floor and
/// about every 1.4 m across under a cream cap; under it a glazed entrance
/// two floors tall between cream piers, its doors in the middle.
fn stair(kit: &mut Kit) {
    const FACE: f64 = -14.55;
    let [v0, v1] = STAIR_SPAN;
    let west = ACROSS + 180.0;
    let middle = at(FACE - 0.2, (v0 + v1) / 2.0);
    let wide = v1 - v0 + 0.4;
    let b = &mut kit.body;
    b.extrude(
        &rect(middle, [0.5, wide], west),
        BRICK_TOP,
        TOP + 1.5,
        STAIR,
        STAIR,
    );
    b.extrude(
        &rect(middle, [0.7, wide + 0.4], west),
        TOP + 1.5,
        TOP + 1.9,
        TRIM,
        ROOF,
    );
    let f = &mut kit.fine;
    curtain(
        f,
        [at(FACE - 0.45, v0 - 0.2), at(FACE - 0.45, v1 + 0.2)],
        west,
        [BRICK_TOP, TOP + 1.5, TOP + 1.5],
        [1.4, 1.5, 0.12],
        STAIR_FRAME,
    );
    // A deeper blue band across it at each floor.
    let [x, z] = at(FACE - 0.48, (v0 + v1) / 2.0);
    for floor in 1..10 {
        let y = GROUND + 0.5 + FLOOR * f64::from(floor);
        let band = rect([0.0, y], [wide, 0.4], 90.0);
        f.pane(&band, [x, 0.0, z], west, STAIR_FRAME);
    }
    // The entrance under it.
    let glass = rect([0.0, BRICK_TOP / 2.0], [v1 - v0 - 2.4, BRICK_TOP], 90.0);
    let [x, z] = at(FACE - 0.05, (v0 + v1) / 2.0);
    f.pane(&glass, [x, 0.0, z], west, LOBBY);
    curtain(
        f,
        [at(FACE - 0.08, v0 + 1.2), at(FACE - 0.08, v1 - 1.2)],
        west,
        [0.0, BRICK_TOP, BRICK_TOP],
        [1.55, GROUND, 0.1],
        BASE,
    );
    for v in [v0 + 0.6, v1 - 0.6] {
        let pier = rect(at(FACE - 0.15, v), [0.5, 1.2], west);
        f.extrude(&pier, 0.0, BRICK_TOP, TRIM, TRIM);
    }
    let [x, z] = at(FACE - 0.12, (v0 + v1) / 2.0);
    f.doors([x, 0.0, z], west, [2.4, 2.7], [BASE, LOBBY]);
}

/// A point in the kit's meters as [u, v] (see [`at`]).
fn local(p: DVec2) -> [f64; 2] {
    [p.dot(dir(ACROSS)), p.dot(dir(ALONG))]
}

/// The point `u` m along Paseo de San Carlos eastward and `v` m across it
/// southward from the landmark's point.
fn at(u: f64, v: f64) -> [f64; 2] {
    (dir(ACROSS) * u + dir(ALONG) * v).to_array()
}

fn plan(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&[u, v]| at(u, v)).collect()
}

// Outlines in meters along Paseo de San Carlos eastward and across it
// southward from the landmark's point (see [`at`]).

/// Way 594034896: the north bar on the paseo, the spine stepping across
/// the block, and the south bar.
const OUTLINE: [[f64; 2]; 26] = [
    [15.2, 11.6],
    [15.2, -27.5],
    [12.7, -27.5],
    [12.7, -35.7],
    [-14.1, -35.7],
    [-14.1, -28.9],
    [-15.8, -28.9],
    [-15.8, -21.1],
    [0.4, -21.1],
    [0.4, -7.5],
    [-4.6, -7.5],
    [-4.6, -8.3],
    [-13.8, -8.2],
    [-13.6, 31.0],
    [-14.6, 31.0],
    [-14.5, 39.6],
    [15.4, 39.5],
    [15.4, 33.5],
    [17.0, 33.5],
    [17.0, 24.5],
    [0.4, 24.5],
    [0.4, 10.8],
    [3.9, 10.8],
    [3.9, 12.5],
    [8.8, 12.5],
    [8.8, 11.6],
];
/// The west end of the north bar, on the paseo, a little proud.
const NORTH_END: [[f64; 2]; 6] = [
    [-14.4, -36.0],
    [-6.0, -36.0],
    [-6.0, -20.8],
    [-16.1, -20.8],
    [-16.1, -28.6],
    [-14.4, -28.6],
];
/// The east end of the south bar.
const SOUTH_END: [[f64; 2]; 4] = [[8.0, 24.2], [17.3, 24.2], [17.3, 39.8], [8.0, 39.8]];
/// The plant room on the roof of the spine.
const PLANT_ROOM: [[f64; 2]; 4] = [[-3.0, -5.0], [10.0, -5.0], [10.0, 8.0], [-3.0, 8.0]];
