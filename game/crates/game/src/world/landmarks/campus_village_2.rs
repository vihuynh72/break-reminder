//! Campus Village 2 (2016), San José State University's ten-floor
//! residence hall on Paseo de San Carlos west of Building B: two bars
//! across the block joined by a stepped spine, in light grey panels with its
//! windows in bands of darker grey running up every face, over a glass
//! ground floor; the bars' ends in terracotta panels standing a little
//! higher, and a plant room on the roof.
//!
//! Sources: the outline is OpenStreetMap's (way 594034896; ©
//! OpenStreetMap contributors, ODbL), simplified to half a meter; the
//! height the county's (39 m to the plant room) and the ten floors the
//! university's housing pages. The colors are by eye from photographs of
//! the recreation centre's pool deck on the university's newsroom, for
//! shape and color only.

use super::kit::{bearing, dir, rect, Finish, Kit, Render, Room};
use super::storefront::{Door, Storefront};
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
/// The glass ground floor between pale piers, onto the lobby.
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2B3238,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
const TRIM: Finish = Finish::Paint(0xDADBD8, 0.7, 0.0);
/// The ground floor's mullions, base and door frames.
const BASE: Finish = Finish::Paint(0x3E4246, 0.5, 0.3);
const PLANT: Finish = Finish::Paint(0xB9BCBE, 0.7, 0.1);
const ROOF: Finish = Finish::Deck(3);

const GROUND: f64 = 4.5;
const FLOOR: f64 = 3.0;
const TOP: f64 = GROUND + 9.0 * FLOOR;
/// The bearing along Paseo de San Carlos eastward, and across it
/// southward.
const ACROSS: f64 = 59.5;
const ALONG: f64 = ACROSS + 90.0;

fn build(kit: &mut Kit) {
    let outline = plan(&OUTLINE);
    kit.solid(&outline);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, GROUND, LOBBY, ROOF);
    b.extrude(
        &super::kit::inset(&outline, -0.3),
        GROUND,
        GROUND + 0.5,
        TRIM,
        TRIM,
    );
    b.extrude(&outline, GROUND + 0.5, TOP, PANELS, ROOF);
    b.extrude(&outline, TOP, TOP + 1.2, TRIM, ROOF);
    for end in [&NORTH_END[..], &SOUTH_END[..]] {
        b.extrude(&plan(end), GROUND + 0.5, TOP + 2.4, RED, ROOF);
    }
    b.extrude(&plan(&PLANT_ROOM), TOP + 1.2, 39.0, PLANT, ROOF);
    windows(kit, &outline);
    ground_floor(kit, &outline);
}

/// Up every face of the panels, but where the ends stand in front of them,
/// bands of darker grey about [`COLUMN`] m apart with a window on each
/// floor in each.
fn windows(kit: &mut Kit, outline: &[[f64; 2]]) {
    let ring: Vec<DVec2> = outline.iter().map(|&p| DVec2::from(p)).collect();
    let ends: Vec<Vec<DVec2>> = [&NORTH_END[..], &SOUTH_END[..]]
        .iter()
        .map(|end| plan(end).into_iter().map(DVec2::from).collect())
        .collect();
    let height = TOP - GROUND - 0.5;
    let band = rect([0.0, GROUND + 0.5 + height / 2.0], [1.7, height], 90.0);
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
        for i in 0..count as usize {
            let p = a + along * (length * (i as f64 + 0.5) / count);
            if inside(&ends, p + out * 0.1) {
                continue;
            }
            let on = |d: f64| {
                let q = p + out * d;
                [q.x, 0.0, q.y]
            };
            kit.signature.pane(&band, on(0.02), facing, BAND);
            for floor in 0..9 {
                let sill = GROUND + 0.5 + FLOOR * f64::from(floor) + 0.9;
                let glass = rect([0.0, sill + 0.8], [1.1, 1.6], 90.0);
                kit.signature.pane(&glass, on(0.04), facing, WINDOW);
            }
        }
    }
}

/// The doors: the lobby's toward the paseo under a canopy and a residents'
/// door toward the 9th Street walk, where the university's access map
/// marks them, as [u, v] on the wall, the way out and the width.
const DOORS: [([f64; 2], f64, f64); 2] = [
    ([4.0, -35.7], ACROSS - 90.0, 3.2),
    ([15.2, 0.0], ACROSS, 1.9),
];

/// The glass ground floor's frame on every face, pale piers about 6 m
/// apart standing out of the glass, and the doors, the lobby's under a
/// canopy.
fn ground_floor(kit: &mut Kit, outline: &[[f64; 2]]) {
    let doors: Vec<Door> = DOORS
        .iter()
        .map(|&([u, v], facing, width)| (DVec2::from(at(u, v)), facing, width))
        .collect();
    let front = Storefront {
        piers: TRIM,
        spacing: 6.0,
        frame: BASE,
        glass: LOBBY,
        top: GROUND,
    };
    front.draw(&mut kit.fine, outline, &doors);
    let (d, facing, width) = doors[0];
    let canopy = rect(
        (d + dir(facing) * 1.6).to_array(),
        [3.2, width + 3.0],
        facing,
    );
    kit.fine.extrude(&canopy, 3.35, 3.6, TRIM, TRIM);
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
