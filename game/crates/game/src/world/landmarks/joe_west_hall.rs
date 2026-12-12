//! Joe West Hall (1968), San José State University's twelve-floor residence
//! hall on East San Salvador Street at the foot of 9th Street: a pale
//! concrete slab end-on to the street, its long sides studded with columns
//! of box windows, its end on San Salvador a stack of salmon balconies
//! down to a lowest one with a white rail before a row of white-framed
//! windows, over a salmon wall with basement windows; a thin roof slab cantilevered over the top, blank stair shafts at its
//! corners standing above it, and a dark glass ground floor set back under
//! the floors above, raised over a semi-basement whose small windows look
//! out at the foot of the walls. Its entrance is on the 9th Street side,
//! up a yellow stair with white rails to blue doors under the slab, behind
//! a white post-and-rail balustrade along the walk.
//!
//! Sources: the outline and the heights of its parts are OpenStreetMap's
//! (way 25774755, relation 13671325 and ways 1020998404 to 1020998411; ©
//! OpenStreetMap contributors, ODbL), simplified to half a meter. The look
//! is by eye from a photograph on Wikimedia Commons ("Joe West Hall, SJSU,
//! SE corner 2024-02-28.jpg"), for shape and color only; the university's
//! building access map (2017) marks the door on the 9th Street side.

use super::kit::{dir, inset, rect, Finish, Kit, Room};
use super::{Landmark, Replace};

pub const JOE_WEST_HALL: Landmark = Landmark {
    name: "Joe West Hall",
    // Inside the slab, in the same map tile as the outline.
    at: (37.334257, -121.878081),
    // The map joins the hall to the Dining Commons under that name; the
    // Dining Commons landmark replaces it too.
    replaces: &[Replace::Named("Dining Commons")],
    bounds: [[-36.0, -1.5, -38.0], [34.0, 39.0, 36.0]],
    build,
};

/// The pale render of the slab, the boxes and the stair shafts.
const PALE: Finish = Finish::Stucco(0xE8D9CB);
/// The balconies' salmon render on the end to San Salvador.
const SALMON: Finish = Finish::Stucco(0xD3A493);
/// The box windows' glass, onto the residents' rooms.
const GLASS: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x2B3238,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The ground floor's dark glass, onto the lobby.
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2B3238,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
const ROOF: Finish = Finish::Deck(4);
/// The semi-basement's small windows, onto plant and storerooms.
const BASEMENT: Finish = Finish::Glass {
    room: Room::Service,
    tint: 0x2B3238,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The entrance stair's yellow paint, the white rails along it and the
/// walk, and the blue door frames.
const YELLOW: Finish = Finish::Paint(0xE0BE48, 0.6, 0.0);
/// The stair's pickets, drawn as strokes over the yellow cheek and the
/// glass behind.
const PICKETS: Finish = Finish::Ink {
    rgb: 0xEEEBE2,
    under: 0x8A7A48,
    rough: 0.6,
    metal: 0.1,
};
const RAIL: Finish = Finish::Paint(0xEEEBE2, 0.6, 0.1);
const BLUE: Finish = Finish::Paint(0x2E5CA6, 0.5, 0.2);

const GROUND: f64 = 4.0;
/// The raised ground floor's level over the semi-basement.
const ENTRY: f64 = 1.5;
const FLOOR: f64 = 2.75;
/// The roof, the stair shafts and the lift room on the roof.
const TOP: f64 = GROUND + 11.0 * FLOOR;
const SHAFTS: f64 = 36.2;
const LIFT: f64 = 38.4;
/// The bearing toward the village (east-north-east), and along 9th Street
/// southward.
const ACROSS: f64 = 59.5;
const ALONG: f64 = ACROSS + 90.0;

fn build(kit: &mut Kit) {
    let slab = plan(&SLAB);
    let ground = inset(&slab, 1.0);
    kit.solid(&slab);
    let b = &mut kit.body;
    b.extrude(&ground, 0.0, GROUND, LOBBY, ROOF);
    // The semi-basement's wall comes out to the slab's edge.
    b.extrude(&slab, 0.0, ENTRY, PALE, PALE);
    b.extrude(&slab, GROUND, TOP, PALE, ROOF);
    b.extrude(&inset(&slab, -1.0), TOP, TOP + 0.6, PALE, ROOF);
    for shaft in [&NW_SHAFT, &NE_SHAFT, &SW_SHAFT, &SE_SHAFT] {
        b.extrude(&plan(shaft), TOP + 0.6, SHAFTS, PALE, ROOF);
    }
    b.extrude(&plan(&LIFT_ROOM), TOP + 0.6, LIFT, PALE, ROOF);
    let west = plan(&WEST_WING);
    b.extrude(&west, 0.0, GROUND + 1.0, PALE, ROOF);
    kit.solid(&west);
    boxes(kit);
    balconies(kit);
    basement_windows(kit);
    entrance(kit);
}

/// Small windows of the semi-basement in the foot of the long sides, under
/// the columns of boxes.
fn basement_windows(kit: &mut Kit) {
    // The sides' outer lines: they lean a little off the street grid.
    for (face, out) in [(12.5, ACROSS), (-9.1, ACROSS + 180.0)] {
        let side = if out == ACROSS { 1.0 } else { -1.0 };
        for v in [-12.0, -6.5, -1.0, 4.5, 8.5] {
            // The stair stands in front of the east side's middle ones.
            if side > 0.0 && (-2.5..6.0).contains(&v) {
                continue;
            }
            let pane = rect(at(face + side * 0.06, v), [0.1, 1.5], out);
            kit.fine.extrude(&pane, 0.35, 1.1, BASEMENT, BASEMENT);
        }
    }
}

/// The entrance on the 9th Street side: a yellow stair climbing south
/// along the wall to a landing at the raised ground floor, white rails up
/// its outer side, blue-framed doors in the glass under the slab, and a
/// white post-and-rail balustrade along the walk north of the stair.
fn entrance(kit: &mut Kit) {
    const FACE: f64 = 12.4;
    const OUTER: f64 = FACE + 2.2;
    // Nine steps from the walk, then the landing, 0.15 m a riser.
    let (foot, top) = (-1.5, 1.2);
    let f = &mut kit.fine;
    for k in 0..9 {
        let v = foot + 0.3 * f64::from(k);
        let step = plan(&[[FACE, v], [OUTER, v], [OUTER, v + 0.3], [FACE, v + 0.3]]);
        f.extrude(&step, 0.0, 0.15 * f64::from(k + 1), YELLOW, YELLOW);
    }
    let landing = plan(&[[FACE, top], [OUTER, top], [OUTER, 5.5], [FACE, 5.5]]);
    kit.body.extrude(&landing, 0.0, ENTRY, PALE, PALE);
    kit.solid(&plan(&[
        [FACE, foot],
        [OUTER + 0.2, foot],
        [OUTER + 0.2, 5.5],
        [FACE, 5.5],
    ]));
    // The yellow cheek wall up the outer side and along the landing.
    let cheek = plan(&[
        [OUTER, foot],
        [OUTER + 0.2, foot],
        [OUTER + 0.2, top],
        [OUTER, top],
    ]);
    kit.body
        .slab(&cheek, [0.45, ENTRY + 0.15], ALONG, 0.6, YELLOW);
    let side = plan(&[
        [OUTER, top],
        [OUTER + 0.2, top],
        [OUTER + 0.2, 5.5],
        [OUTER, 5.5],
    ]);
    kit.body.extrude(&side, 0.0, ENTRY + 0.15, YELLOW, YELLOW);
    // White rails on the cheek: posts, and a rail sloping with the stair.
    let f = &mut kit.fine;
    let rail = |v: f64| {
        let y = if v < top {
            0.45 + (v - foot) / (top - foot) * (ENTRY - 0.3)
        } else {
            ENTRY + 0.15
        };
        let [x, z] = at(OUTER + 0.1, v);
        [x, y + 1.0, z]
    };
    for v in [foot + 0.3, 0.0, top, 3.3, 5.4] {
        let [x, y, z] = rail(v);
        f.bar([x, y - 1.0, z], [x, y, z], 0.06, RAIL);
    }
    f.bar(rail(foot + 0.3), rail(top), 0.06, RAIL);
    f.bar(rail(top), rail(5.4), 0.06, RAIL);
    // White pickets between the rail and the cheek, and a mid rail, drawn
    // flat on the cheek's outer face; u runs north as seen from the walk.
    let height = |v: f64| rail(v)[1] - 1.0;
    let mut pickets: Vec<[[f64; 2]; 2]> = (0..=48)
        .map(|k| foot + 0.3 + (5.4 - foot - 0.3) * f64::from(k) / 48.0)
        .map(|v| [[-v, height(v)], [-v, height(v) + 1.0]])
        .collect();
    for (a, b) in [(foot + 0.3, top), (top, 5.4)] {
        pickets.push([[-a, height(a) + 0.5], [-b, height(b) + 0.5]]);
    }
    let [x, z] = at(OUTER + 0.21, 0.0);
    f.strokes([x, 0.0, z], ACROSS, &pickets, 0.03, PICKETS);
    // A handrail along the wall side of the stair.
    let wall = |v: f64| {
        let [x, z] = at(FACE + 0.15, v);
        let y = if v < top {
            0.15 * ((v - foot) / 0.3).ceil().max(1.0)
        } else {
            ENTRY
        };
        [x, y + 0.9, z]
    };
    f.bar(wall(foot + 0.3), wall(top), 0.05, RAIL);
    // The doors at the top, in the glass under the slab.
    let [x, z] = at(FACE - 0.9, 3.4);
    f.doors([x, ENTRY, z], ACROSS, [2.4, 2.3], [BLUE, LOBBY]);
    f.steps_foot(at((FACE + OUTER) / 2.0, foot), ALONG + 180.0, OUTER - FACE);
    // The balustrade along the walk north of the stair.
    let (from, to) = (-19.0, foot - 0.4);
    let posts = ((to - from) / 1.6).ceil() as usize;
    let along = |v: f64, y: f64| {
        let [x, z] = at(FACE + 1.6, v);
        [x, y, z]
    };
    for k in 0..=posts {
        let v = from + (to - from) * k as f64 / posts as f64;
        f.bar(along(v, 0.0), along(v, 1.05), 0.08, RAIL);
    }
    for y in [0.55, 1.0] {
        f.bar(along(from, y), along(to, y), 0.06, RAIL);
    }
}

/// The point `u` m toward the village and `v` m along 9th Street southward
/// from the landmark's point.
fn at(u: f64, v: f64) -> [f64; 2] {
    (dir(ACROSS) * u + dir(ALONG) * v).to_array()
}

fn plan(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&[u, v]| at(u, v)).collect()
}

/// Columns of box windows on both long sides, from the second floor to the
/// top, each a pale box with its glass to the south.
fn boxes(kit: &mut Kit) {
    for (face, out) in [(12.4, ACROSS), (-9.0, ACROSS + 180.0)] {
        let side = if out == ACROSS { 1.0 } else { -1.0 };
        for v in [-12.0, -6.5, -1.0, 4.5, 8.5] {
            for floor in 1..12 {
                let sill = GROUND + FLOOR * f64::from(floor - 1) + 0.3;
                let middle = at(face + side * 0.45, v);
                let shell = rect(middle, [0.9, 2.0], out);
                kit.body.extrude(&shell, sill, sill + 2.1, PALE, PALE);
                let pane = rect(at(face + side * 0.46, v + 0.45), [0.9, 1.0], out);
                kit.fine
                    .extrude(&pane, sill + 0.35, sill + 1.75, GLASS, GLASS);
            }
        }
    }
}

/// The stack of salmon balconies on the end to San Salvador, under white
/// slabs a floor apart.
fn balconies(kit: &mut Kit) {
    let back = plan(&[[-6.6, 21.0], [3.3, 21.0], [3.3, 21.3], [-6.6, 21.3]]);
    kit.body.extrude(&back, 0.0, TOP, SALMON, SALMON);
    for floor in 0..12 {
        let y = GROUND + FLOOR * f64::from(floor);
        let slab = plan(&[[-6.6, 21.0], [3.3, 21.0], [3.3, 23.6], [-6.6, 23.6]]);
        kit.fine.extrude(&slab, y - 0.25, y, PALE, PALE);
    }
    lowest_balcony(kit);
}

/// The foot of the balconies' stack on San Salvador: the lowest balcony
/// with a white rail along its edge and a row of windows in white frames
/// behind it, and under it the salmon wall with two basement windows, the
/// glass and frames flat on the back wall.
fn lowest_balcony(kit: &mut Kit) {
    let f = &mut kit.fine;
    let rail = |u: f64, y: f64| {
        let [x, z] = at(u, 23.5);
        [x, y, z]
    };
    for k in 0..=9 {
        let u = -6.5 + 9.7 * f64::from(k) / 9.0;
        f.bar(rail(u, GROUND), rail(u, GROUND + 1.05), 0.06, RAIL);
    }
    for y in [GROUND + 0.5, GROUND + 1.05] {
        f.bar(rail(-6.5, y), rail(3.2, y), 0.06, RAIL);
    }
    let over = [GROUND + 0.4, GROUND + 2.3];
    let windows = [
        (-5.25, 2.0, over, GLASS),
        (-2.75, 2.0, over, GLASS),
        (-0.25, 2.0, over, GLASS),
        (2.25, 2.0, over, GLASS),
        (-4.0, 1.2, [0.35, 1.05], BASEMENT),
        (1.0, 1.2, [0.35, 1.05], BASEMENT),
    ];
    // The back wall's face is 21.3 m along; the strokes' u is the hall's.
    let plane = |v: f64| {
        let [x, z] = at(0.0, v);
        [x, 0.0, z]
    };
    for (u, width, [sill, head], pane) in windows {
        let (half, tall) = (width / 2.0, head - sill);
        // The glass as one stroke as wide as the window's shorter side.
        let line = if tall >= width {
            [[u, sill + half], [u, head - half]]
        } else {
            let h = tall / 2.0;
            [[u - half + h, sill + h], [u + half - h, sill + h]]
        };
        f.strokes(plane(21.32), ALONG, &[line], width.min(tall), pane);
        let frame = [
            [[u - half, sill], [u + half, sill]],
            [[u + half, sill], [u + half, head]],
            [[u + half, head], [u - half, head]],
            [[u - half, head], [u - half, sill]],
            [[u, sill], [u, head]],
        ];
        f.strokes(plane(21.34), ALONG, &frame, 0.08, RAIL);
    }
}

// Outlines in meters toward the village and along 9th Street southward from
// the landmark's point (see [`at`]).

/// Relation 13671325: the slab, its stair bays at the corners and the
/// recess for the balconies on San Salvador.
const SLAB: [[f64; 2]; 40] = [
    [13.3, -23.5],
    [9.1, -23.4],
    [9.2, -19.1],
    [12.3, -19.1],
    [12.5, 14.7],
    [9.3, 14.7],
    [9.3, 19.1],
    [13.5, 19.0],
    [13.6, 23.4],
    [11.8, 23.4],
    [11.9, 28.0],
    [7.7, 28.0],
    [7.6, 23.7],
    [3.3, 23.8],
    [3.3, 21.1],
    [-6.6, 21.1],
    [-6.6, 23.8],
    [-11.0, 23.9],
    [-11.0, 19.3],
    [-12.4, 19.3],
    [-12.4, 15.0],
    [-7.9, 14.9],
    [-8.0, 10.0],
    [-9.0, 10.0],
    [-9.1, -13.9],
    [-8.1, -13.9],
    [-8.1, -19.0],
    [-12.6, -19.0],
    [-12.7, -23.4],
    [-11.0, -23.4],
    [-11.0, -27.9],
    [-6.9, -27.9],
    [-6.9, -25.2],
    [3.0, -25.3],
    [3.0, -28.0],
    [7.4, -28.0],
    [7.3, -32.3],
    [11.5, -32.3],
    [11.6, -27.7],
    [13.3, -27.7],
];
/// Ways 1020998409, 1020998405, 1020998404 and 1020998407: the stair
/// shafts.
const NW_SHAFT: [[f64; 2]; 4] = [[-12.0, -19.0], [-8.1, -19.0], [-8.1, -13.9], [-12.0, -13.9]];
const NE_SHAFT: [[f64; 2]; 4] = [[9.1, -23.4], [13.3, -23.5], [13.3, -19.1], [9.2, -19.1]];
const SW_SHAFT: [[f64; 2]; 4] = [[-11.8, 10.0], [-8.0, 10.0], [-7.9, 14.9], [-11.8, 15.0]];
const SE_SHAFT: [[f64; 2]; 4] = [[9.3, 14.7], [12.5, 14.7], [13.5, 19.0], [9.3, 19.1]];
/// Way 1020998406, the lift room.
const LIFT_ROOM: [[f64; 2]; 4] = [[-6.5, -6.0], [8.6, -6.1], [8.6, 1.6], [-6.5, 1.7]];
/// Way 1020998411, the low wing toward the Dining Commons.
const WEST_WING: [[f64; 2]; 4] = [[-22.1, -5.5], [-9.6, -5.5], [-9.5, 1.4], [-22.0, 1.4]];
