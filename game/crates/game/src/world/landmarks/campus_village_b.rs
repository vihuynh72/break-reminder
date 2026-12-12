//! Campus Village Building B (2005), the tower of San José State
//! University's student housing on South 10th Street north of East San
//! Salvador: a U of fifteen floors in salmon render with cream bays and a
//! cream top, opening onto 10th Street; in the middle of its face to the
//! campus, a cream bay under a clock in a round pediment, and behind it a
//! red tiled hip roof with a cupola and a spire. Wings of nine floors under
//! red hip roofs run along 10th Street, their ends seven, over two floors
//! of brick, with deep slots between the bays.
//!
//! Sources: the outline and the heights of its parts are OpenStreetMap's
//! (way 25774742 and ways 1020998385 to 1020998399; © OpenStreetMap
//! contributors, ODbL), simplified to half a meter. The tower's U and the
//! floors (fifteen, the wings nine and their ends seven) are from the
//! university's published floor plans of Building B. The rest is by eye
//! from photographs on Wikimedia Commons (category "Campus Village Building
//! B"), for shape and color only.

use super::kit::{arch, dir, inset, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;
use pitstop_map::tile::inside;

pub const CAMPUS_VILLAGE_B: Landmark = Landmark {
    name: "Campus Village B",
    // In front of the tower's face to the campus, in the same map tile as
    // the building; the ground in the tower's court dips.
    at: (37.335032, -121.877619),
    replaces: &[Replace::Named("Campus Village B")],
    bounds: [[-46.0, -1.5, -92.0], [90.0, 66.0, 82.0]],
    build,
};

/// Salmon render with a window to each bay, floors 3 m apart over a 4.5 m
/// ground floor. The real render is a pinker salmon, near 0xD39C8A, which
/// the facade palette has not got yet.
const SALMON: Finish = Finish::Windows {
    kind: Kind::Apartment,
    look: 82,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// Cream render: the top floors, the middle bay and the base of the tower.
const CREAM: Finish = Finish::Windows {
    kind: Kind::Apartment,
    look: 0,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The wings' two floors of brick; their windows and doors are drawn.
const BRICK: Finish = Finish::Wall(Kind::Office, 24);
/// The brick floors' windows about this far apart, and the length of wall
/// that has a door in its middle.
const BAY: f64 = 4.5;
const ENTRY: f64 = 20.0;
/// The glass in the slots either side of the middle bay.
const GLASS: Finish = Finish::Windows {
    kind: Kind::Tower,
    look: 5,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The brick floors' windows' glass, onto the residents' rooms, and the
/// doors' glass, onto the lobby.
const PANE: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x3E4A52,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x4A5660,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The brick floors' dark green window and door frames, and the shadow
/// their reveals cast on the glass.
const FRAME: Finish = Finish::Paint(0x2E4A40, 0.5, 0.2);
const REVEAL: Finish = Finish::Paint(0x24211F, 0.9, 0.0);
/// Cornices, bands and the pediment.
const TRIM: Finish = Finish::Paint(0xE8DCC6, 0.8, 0.0);
const TILES: Finish = Finish::Tile(0x9A4230);
/// The dark brown eaves of the blocks under their hip roofs.
const EAVE: Finish = Finish::Paint(0x4D3B31, 0.7, 0.0);
const ROOF: Finish = Finish::Deck(2);
const FACE: Finish = Finish::Paint(0xF3F0E6, 0.5, 0.0);
const DARK: Finish = Finish::Paint(0x2A2C2E, 0.5, 0.3);
const SPIRE: Finish = Finish::Paint(0xDCD8CE, 0.5, 0.4);

/// The ground floor and the floors above it, in meters.
const GROUND: f64 = 4.5;
const FLOOR: f64 = 3.0;
/// The tops of the brick, the end bays' walls, the wings' walls and the
/// tower's walls.
const BASE: f64 = GROUND + FLOOR;
const ENDS: f64 = GROUND + 6.0 * FLOOR;
const WINGS: f64 = GROUND + 8.0 * FLOOR;
const TOWER: f64 = GROUND + 14.0 * FLOOR;
/// The cornice's depth, and the top of the tower's parapet (OpenStreetMap
/// gives the arms 47.8 m).
const CORNICE: f64 = 0.8;
const PARAPET: f64 = TOWER + 1.3;
/// The bearing from the campus toward 10th Street, and along 10th Street
/// southward.
const ACROSS: f64 = 59.5;
const ALONG: f64 = ACROSS + 90.0;
/// The middle of the tower's U, in meters across and along from the point.
const MIDDLE: [f64; 2] = [15.0, 5.0];

fn build(kit: &mut Kit) {
    tower(kit);
    for (wing, end) in [(&WING_NORTH, &END_NORTH), (&WING_SOUTH, &END_SOUTH)] {
        block(kit, wing, WINGS, 4.1);
        block(kit, end, ENDS, 1.7);
    }
    let court = plan(&COURT);
    kit.body.extrude(&court, 0.0, GROUND, CREAM, ROOF);
    kit.body.extrude(&court, GROUND, GROUND + 0.5, TRIM, ROOF);
    kit.solid(&court);
    crown(kit);
}

/// The point `u` m across toward 10th Street and `v` m along it southward
/// from the middle of the tower's U.
fn at(u: f64, v: f64) -> [f64; 2] {
    (dir(ACROSS) * (u + MIDDLE[0]) + dir(ALONG) * (v + MIDDLE[1])).to_array()
}

fn plan(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&[u, v]| at(u, v)).collect()
}

/// An outline pushed `by` m out from every side, for cornices and bands.
fn proud(points: &[[f64; 2]], by: f64) -> Vec<[f64; 2]> {
    super::kit::inset(&plan(points), -by)
}

/// The tower: cream to the second floor, salmon to the thirteenth, cream
/// above under a cornice; the stair and lift cores standing higher at the
/// ends of the U, and the cream middle bay with glass slots either side.
fn tower(kit: &mut Kit) {
    let outline = plan(&TOWER_U);
    kit.solid(&outline);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, BASE, CREAM, ROOF);
    b.extrude(&proud(&TOWER_U, 0.15), BASE, BASE + 0.4, TRIM, TRIM);
    b.extrude(&outline, BASE + 0.4, TOWER - 2.0 * FLOOR, SALMON, ROOF);
    b.extrude(&outline, TOWER - 2.0 * FLOOR, TOWER, CREAM, ROOF);
    b.extrude(&proud(&TOWER_U, 0.4), TOWER, TOWER + CORNICE, TRIM, TRIM);
    b.extrude(&outline, TOWER + CORNICE, PARAPET, TRIM, ROOF);
    for side in [1.0, -1.0] {
        // The lift and stair cores at the ends of the arms.
        let core = plan(&[
            [10.6, side * 12.9],
            [20.3, side * 12.9],
            [20.3, side * 20.4],
            [10.6, side * 20.4],
        ]);
        b.extrude(&core, PARAPET, 55.0, CREAM, ROOF);
        // The glass slot between the middle bay and a corner bay, a little
        // proud of its recess.
        let slot = plan(&[
            [-15.3, side * 10.05],
            [-15.05, side * 10.05],
            [-15.05, side * 13.85],
            [-15.3, side * 13.85],
        ]);
        b.extrude(&slot, BASE + 0.4, TOWER, GLASS, ROOF);
    }
    // The middle bay: cream, standing out of the salmon face, with the
    // arched entrance and the name over it.
    let bay = plan(&[[-20.2, -2.9], [-19.0, -2.9], [-19.0, 4.0], [-20.2, 4.0]]);
    b.extrude(&bay, 0.0, TOWER, CREAM, ROOF);
    let facing = ACROSS + 180.0;
    let [x, z] = at(-20.25, 0.55);
    b.upright(&arch(3.6, [0.0, 3.2], 1.8), [x, 0.0, z], facing, 0.1, DARK);
    kit.solid(&bay);
    let [x, z] = at(-20.21, 0.55);
    for (line, y) in [
        ("SAN JOSE STATE UNIVERSITY", 6.0),
        ("RESIDENT ACTIVITY CENTER", 5.45),
    ] {
        kit.fine.letters([x, y, z], facing, line, 0.36, DARK);
    }
}

/// A wing or an end bay along 10th Street: brick for two floors under a
/// band, salmon, a cream top floor, a cornice and a red tile hip roof
/// `rise` m tall.
fn block(kit: &mut Kit, points: &[[f64; 2]], walls: f64, rise: f64) {
    // The roof covers the block's box, its slots too.
    let (lo, hi) = points
        .iter()
        .fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), &[u, v]| {
            ([lo[0].min(u), lo[1].min(v)], [hi[0].max(u), hi[1].max(v)])
        });
    let middle = at((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0);
    let size = [hi[1] - lo[1], hi[0] - lo[0]];
    village(kit, &plan(points), walls, &[(middle, size, ALONG)], rise);
}

/// A block of Campus Village, whose buildings A, B and C are dressed
/// alike: on `outline`, two floors of brick under a band, salmon render, a
/// cream top floor under a dark eave whose top is `walls` m up, and over
/// each of `roofs` (its middle, its [length along its bearing, width] and
/// its bearing) a red tile hip roof `rise` m tall.
pub(super) fn village(
    kit: &mut Kit,
    outline: &[[f64; 2]],
    walls: f64,
    roofs: &[([f64; 2], [f64; 2], f64)],
    rise: f64,
) {
    kit.solid(outline);
    let b = &mut kit.body;
    b.extrude(outline, 0.0, BASE, BRICK, ROOF);
    b.extrude(&inset(outline, -0.15), BASE, BASE + 0.4, TRIM, TRIM);
    b.extrude(outline, BASE + 0.4, walls - FLOOR, SALMON, ROOF);
    b.extrude(outline, walls - FLOOR, walls, CREAM, ROOF);
    b.extrude(&inset(outline, -0.5), walls, walls + CORNICE, EAVE, EAVE);
    let eave = walls + CORNICE;
    for &(middle, size, bearing) in roofs {
        b.roof(
            middle,
            size,
            bearing,
            [eave, eave + rise],
            true,
            [TILES, EAVE],
        );
    }
    brick_floors(kit, outline);
}

/// The windows of the two brick floors, about [`BAY`] m apart along every
/// wall of `outline` long enough for one; in the middle of each wall over
/// [`ENTRY`] m long a pair of glass doors in a dark green frame instead, in
/// a cream surround under a canopy.
fn brick_floors(kit: &mut Kit, outline: &[[f64; 2]]) {
    let ring: Vec<DVec2> = outline.iter().map(|&p| DVec2::from(p)).collect();
    let n = ring.len();
    for k in 0..n {
        let (a, b) = (ring[k], ring[(k + 1) % n]);
        let length = a.distance(b);
        let count = ((length - 3.0) / BAY).floor();
        if count < 1.0 {
            continue;
        }
        let along = (b - a) / length;
        // Of the two sides, the one away from the block's inside.
        let mut out = along.perp();
        if inside(std::slice::from_ref(&ring), (a + b) / 2.0 + out * 0.5) {
            out = -out;
        }
        let facing = super::kit::bearing([0.0, 0.0], out.to_array());
        let door = (length > ENTRY).then_some((count / 2.0).floor() as i32);
        for j in 0..=count as i32 {
            let s = 1.5 + (length - 3.0) * f64::from(j) / count;
            let at = |ahead: f64| (a + along * s + out * ahead).to_array();
            if Some(j) == door {
                let f = &mut kit.fine;
                f.extrude(&rect(at(0.1), [0.3, 3.6], facing), 0.0, 3.7, TRIM, TRIM);
                let [x, z] = at(0.32);
                f.doors([x, 0.0, z], facing, [2.0, 2.8], [FRAME, LOBBY]);
                f.extrude(&rect(at(1.0), [1.8, 3.9], facing), 3.8, 4.05, TRIM, TRIM);
                continue;
            }
            window(&mut kit.fine, at(0.0), facing, [0.8, 3.4], true);
            window(
                &mut kit.fine,
                at(0.0),
                facing,
                [GROUND + 0.8, GROUND + 2.4],
                false,
            );
        }
    }
}

/// A window 1.5 m wide from `sill` to `head` m up, in the wall at `on`
/// facing `facing`, all flat on the brick: its glass, a dark green frame
/// parted down the middle, a cream sill, and with `reveal` the shadow the
/// reveal casts along its head and one side. Flat strokes rather than
/// solids, as the village has some 200 of them a building.
fn window(s: &mut Shapes, [x, z]: [f64; 2], facing: f64, [sill, head]: [f64; 2], reveal: bool) {
    let (half, out) = (0.75, dir(facing));
    let place = |d: f64| [x + out.x * d, 0.0, z + out.y * d];
    // The glass as one stroke as wide as the window, up its middle.
    let glass = [[[0.0, sill + half], [0.0, head - half]]];
    s.strokes(place(0.01), facing, &glass, 2.0 * half, PANE);
    if reveal {
        let shadow = [
            [[-half, head - 0.08], [half, head - 0.08]],
            [[-half + 0.08, sill], [-half + 0.08, head]],
        ];
        s.strokes(place(0.015), facing, &shadow, 0.14, REVEAL);
    }
    let frame = [
        [[-half, sill], [half, sill]],
        [[half, sill], [half, head]],
        [[half, head], [-half, head]],
        [[-half, head], [-half, sill]],
        [[0.0, sill], [0.0, head]],
    ];
    s.strokes(place(0.02), facing, &frame, 0.07, FRAME);
    s.strokes(
        place(0.025),
        facing,
        &[[[-half - 0.1, sill - 0.05], [half + 0.1, sill - 0.05]]],
        0.1,
        TRIM,
    );
}

/// The crown of the middle bay: a round pediment with the clock facing the
/// campus, the red hip roof behind it, its cupola and spire.
fn crown(kit: &mut Kit) {
    let facing = ACROSS + 180.0;
    let [x, z] = at(-19.7, 0.55);
    kit.body.upright(
        &arch(7.0, [0.0, 2.6], 3.5),
        [x, TOWER, z],
        facing,
        1.0,
        TRIM,
    );
    let center = TOWER + 2.9;
    let out = |by: f64| {
        let [x, z] = at(-20.2 - by, 0.55);
        [x, center, z]
    };
    let s = &mut kit.signature;
    s.disc(out(0.05), facing, 1.75, 0.1, DARK);
    s.disc(out(0.12), facing, 1.55, 0.06, FACE);
    // Ten past ten.
    let hand = |length: f64, clock: f64| {
        let d = DVec2::new(clock.to_radians().sin(), clock.to_radians().cos()) * length;
        let across = dir(facing - 90.0) * d.x;
        let [x, y, z] = out(0.2);
        [x + across.x, y + d.y, z + across.y]
    };
    s.bar(out(0.2), hand(0.8, -60.0), 0.14, DARK);
    s.bar(out(0.2), hand(1.25, 60.0), 0.1, DARK);

    // Way 1020998393: over the middle bay, 58 m to the cupola's top.
    let middle = at(-9.75, 0.45);
    kit.body.roof(
        middle,
        [21.5, 12.9],
        ALONG,
        [PARAPET, 54.0],
        true,
        [TILES, TRIM],
    );
    let cupola = rect(middle, [2.4, 2.4], ACROSS);
    kit.body.extrude(&cupola, 52.5, 56.0, TRIM, TRIM);
    kit.body.cone(middle, 1.75, 56.0, 2.0, 8, TILES);
    kit.signature.cone(middle, 0.22, 58.0, 7.0, 6, SPIRE);
}

// Outlines in meters across toward 10th Street and along it southward from
// the middle of the tower's U (see [`at`]).

/// Floors 4 to 15 of the floor plans, which OpenStreetMap's parts follow:
/// two arms reaching toward 10th Street, a chamfered bay at each corner to
/// the campus, and the middle bay between glass slots.
const TOWER_U: [[f64; 2]; 32] = [
    [20.3, -20.4],
    [20.3, -13.0],
    [-0.9, -13.0],
    [-0.9, 13.2],
    [20.3, 13.2],
    [20.3, 20.5],
    [14.2, 20.5],
    [14.2, 22.9],
    [11.8, 28.4],
    [7.9, 28.4],
    [7.9, 31.8],
    [-2.5, 31.8],
    [-2.5, 30.0],
    [-10.8, 30.0],
    [-17.7, 23.0],
    [-17.7, 14.0],
    [-15.2, 14.0],
    [-15.2, 10.0],
    [-19.3, 10.0],
    [-19.3, -9.9],
    [-15.2, -9.9],
    [-15.2, -13.8],
    [-17.7, -13.8],
    [-17.7, -22.8],
    [-10.8, -29.9],
    [-2.5, -29.9],
    [-2.5, -31.8],
    [7.9, -31.8],
    [7.9, -28.4],
    [11.8, -28.4],
    [14.2, -22.8],
    [14.2, -20.4],
];
/// Ways 1020998398 and 1020998390, the north wing, with the slots between
/// its bays on 10th Street; its west end hides in the tower's arm.
const WING_NORTH: [[f64; 2]; 20] = [
    [13.2, -72.2],
    [31.5, -72.2],
    [31.5, -56.9],
    [29.0, -56.9],
    [29.0, -55.6],
    [31.5, -55.6],
    [31.5, -45.2],
    [29.0, -45.2],
    [29.0, -43.9],
    [31.5, -43.9],
    [31.5, -33.5],
    [29.0, -33.5],
    [29.0, -32.3],
    [31.5, -32.3],
    [31.5, -21.6],
    [32.5, -21.6],
    [32.5, -13.0],
    [21.0, -13.0],
    [21.0, -24.0],
    [13.2, -24.0],
];
/// Ways 1020998391 and 1020998386, the south wing.
const WING_SOUTH: [[f64; 2]; 20] = [
    [13.2, 72.5],
    [31.5, 72.5],
    [31.5, 57.2],
    [29.0, 57.2],
    [29.0, 55.9],
    [31.5, 55.9],
    [31.5, 45.4],
    [29.0, 45.4],
    [29.0, 44.1],
    [31.5, 44.1],
    [31.5, 33.8],
    [29.0, 33.8],
    [29.0, 32.5],
    [31.5, 32.5],
    [31.5, 22.0],
    [32.5, 22.0],
    [32.5, 13.2],
    [21.0, 13.2],
    [21.0, 24.0],
    [13.2, 24.0],
];
/// Way 1020998394, the north end of seven floors.
const END_NORTH: [[f64; 2]; 4] = [[16.9, -80.2], [30.8, -80.2], [30.8, -72.2], [16.9, -72.2]];
/// The south end of seven floors, from the building's outline.
const END_SOUTH: [[f64; 2]; 4] = [[12.8, 72.5], [30.8, 72.5], [30.8, 83.4], [12.8, 83.4]];
/// Way 1020998396, the one floor that fills the back of the court opening
/// onto 10th Street; its sides hide in the arms.
const COURT: [[f64; 2]; 12] = [
    [-0.6, -14.0],
    [13.5, -14.0],
    [13.5, -11.1],
    [8.6, -11.1],
    [8.6, -3.6],
    [12.4, -3.6],
    [12.4, 4.6],
    [8.6, 4.6],
    [8.6, 10.1],
    [13.5, 10.1],
    [13.5, 14.2],
    [-0.6, 14.2],
];
