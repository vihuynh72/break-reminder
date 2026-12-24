//! Robert D. Clark Hall of San José State University, on the north side of
//! the lawn east of Tower Hall: five floors of board-formed concrete, its
//! long faces banded with ribbon windows over concrete ledges between tall
//! blank stair towers that rise past the roof, an orange soffit under the
//! eaves of the long south face and the ends, four-floor wings at each end
//! with their own ribbon bays between towers, and a low arcade under red
//! tile along the south face.
//!
//! Sources: the outline and the heights of its parts are OpenStreetMap's
//! way 411542659 and its parts, ways 973338167 to 973338170: 20.86 m for
//! the middle, 18.09 m and 16.46 m for the east and west ends (©
//! OpenStreetMap contributors, ODbL), simplified to half a meter. The
//! orange eaves on three sides are by eye from USGS aerial imagery (public
//! domain). The towers' height over the roof, the ribbon windows and the
//! colors are by eye from the photograph "Robert D. Clark Hall (San José
//! State University) - DSC03919.JPG" on Wikimedia Commons, for shape and
//! color only.

use super::kit::{bearing, dir, rect, Finish, Kit, Room};
use super::{Landmark, Replace};

pub const CLARK_HALL: Landmark = Landmark {
    name: "Robert D. Clark Hall",
    // The middle of OpenStreetMap's outline.
    at: (37.336154, -121.882539),
    replaces: &[Replace::Named("Robert D. Clark Hall")],
    bounds: [[-50.0, -1.5, -44.0], [50.0, 24.5, 45.0]],
    build,
};

/// Board-formed concrete, a pour a floor tall with its joint scored deep
/// at every floor, and the same in the shade of the window bays. Painted
/// cooler than it is, as the warm sun turns it beige.
const CONCRETE: Finish = Finish::Panels {
    rgb: 0xCAD5D2,
    size: [6.0, FLOOR as f32],
    joint: 0.04,
    tone: 0.35,
};
const LEDGE: Finish = Finish::Paint(0xC2C2BE, 0.9, 0.0);
/// Glass that gives back the sky, in light aluminium frames, onto the
/// student services' offices, and on the towers onto their stairs.
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x5E7384,
    floor: FLOOR as f32,
    ground: FLOOR as f32,
};
const STAIR_GLASS: Finish = Finish::Glass {
    room: Room::Stair,
    tint: 0x5E7384,
    floor: FLOOR as f32,
    ground: FLOOR as f32,
};
const FRAME: Finish = Finish::Paint(0xD6D8D8, 0.4, 0.6);
/// The soffit under the eaves.
const ORANGE: Finish = Finish::Paint(0xCC7444, 0.8, 0.0);
const TILE: Finish = Finish::Tile(0xC0704E);
const ROOF: Finish = Finish::Deck(0);
/// The white steel of the exit stair and balcony, the dark bronze of the
/// entrance doors' frames and lettering, the entrance doors' glass onto
/// the lobby, and the towers' painted steel doors.
const WHITE: Finish = Finish::Paint(0xE6E8E6, 0.5, 0.2);
const BRONZE: Finish = Finish::Paint(0x3A3632, 0.5, 0.4);
const DOORS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x5A6670,
    floor: FLOOR as f32,
    ground: FLOOR as f32,
};
const DOOR: Finish = Finish::Paint(0x5A5E60, 0.5, 0.4);
/// The dark of a slot sunk in the concrete.
const SHADE: Finish = Finish::Paint(0x3A3A38, 0.9, 0.0);

/// The campus grid toward 10th Street, and toward San Salvador Street.
const ALONG: f64 = 58.6;
const SOUTH: f64 = ALONG + 90.0;
const NORTH: f64 = ALONG - 90.0;
/// The roofs of the middle, the east end and the west end, and the
/// height of a floor.
const MIDDLE: f64 = 20.86;
const EAST: f64 = 18.09;
const WEST: f64 = 16.46;
const FLOOR: f64 = 3.9;
/// The middle's long faces, north and south.
const BACK: f64 = -22.3;
const FRONT: f64 = 19.6;

/// The point `u` m toward 10th Street and `v` m toward San Salvador Street
/// from OpenStreetMap's middle.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * u + dir(SOUTH) * v;
    [p.x, p.y]
}

fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        at((u0 + u1) / 2.0, (v0 + v1) / 2.0),
        [u1 - u0, v1 - v0],
        ALONG,
    )
}

fn on(u: f64, y: f64, v: f64) -> [f64; 3] {
    let [x, z] = at(u, v);
    [x, y, z]
}

fn build(kit: &mut Kit) {
    bodies(kit);
    towers(kit);
    windows(kit);
    eaves(kit);
    arcade(kit);
    exit_stair(kit);
}

/// The middle and the two ends, each a box of concrete with a flat roof;
/// the middle leaves its south-west corner to a tower.
fn bodies(kit: &mut Kit) {
    let middle: Vec<[f64; 2]> = [
        [-35.4, BACK],
        [36.5, BACK],
        [36.5, FRONT],
        [-27.4, FRONT],
        [-27.4, 11.8],
        [-35.4, 11.8],
    ]
    .iter()
    .map(|&[u, v]| at(u, v))
    .collect();
    kit.body.extrude(&middle, 0.0, MIDDLE, CONCRETE, ROOF);
    kit.solid(&middle);
    for (u, v, top) in [
        ([-41.0, -35.4], [-10.1, 4.2], WEST),
        ([36.5, 42.9], [-9.4, 5.0], EAST),
    ] {
        let outline = block(u, v);
        kit.body.extrude(&outline, 0.0, top, CONCRETE, ROOF);
        kit.solid(&outline);
    }
}

/// How far the stair towers' corners are cut back, m.
const CUT: f64 = 0.9;

/// The blank stair towers: two at each end, two on the north face and one
/// at the south-west corner, each rising past the roof beside it, its
/// corners cut, with a small window high on its outer face, `out` as [u,
/// v], slits in its outer cut corners, a dark slot under its coping, and a
/// pair of steel doors at its foot under a lamp.
fn towers(kit: &mut Kit) {
    for (u, v, top, out) in [
        ([-42.6, -35.4], [-18.4, -10.1], WEST + 2.0, [-1.0, 0.0]),
        ([-42.7, -35.4], [4.2, 11.8], WEST + 2.0, [-1.0, 0.0]),
        ([-35.4, -27.4], [11.8, FRONT], MIDDLE + 2.6, [0.0, 1.0]),
        ([-34.9, -26.4], [-25.1, BACK], MIDDLE + 1.6, [0.0, -1.0]),
        ([28.6, 37.5], [-24.5, BACK], MIDDLE + 1.6, [0.0, -1.0]),
        ([36.5, 44.6], [-17.5, -9.4], EAST + 2.0, [1.0, 0.0]),
        ([36.5, 44.3], [5.0, 13.1], EAST + 2.0, [1.0, 0.0]),
    ] {
        let tower_out = out;
        let outline = chamfered(u, v, CUT);
        kit.body.extrude(&outline, 0.0, top, CONCRETE, ROOF);
        kit.solid(&outline);
        let (mu, mv) = ((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
        let [hu, hv] = [(u[1] - u[0]) / 2.0 + 0.03, (v[1] - v[0]) / 2.0 + 0.03];
        let face = at(mu + out[0] * hu, mv + out[1] * hv);
        let facing = ALONG + 90.0 * out[1] - if out[0] < 0.0 { 180.0 } else { 0.0 };
        let pane = rect(face, [0.9, 0.08], facing + 90.0);
        kit.fine
            .extrude(&pane, top - 4.2, top - 3.3, STAIR_GLASS, STAIR_GLASS);
        let cap = chamfered([u[0] - 0.15, u[1] + 0.15], [v[0] - 0.15, v[1] + 0.15], 1.0);
        kit.fine.extrude(&cap, top - 0.35, top, CONCRETE, ROOF);
        let slot = rect(face, [1.8, 0.1], facing + 90.0);
        kit.fine
            .extrude(&slot, top - 1.25, top - 0.75, SHADE, SHADE);
        let [x, z] = face;
        let out = dir(facing) * 0.06;
        kit.fine.doors(
            [x + out.x, 0.0, z + out.y],
            facing,
            [1.8, 2.2],
            [BRONZE, DOOR],
        );
        let lamp = dir(facing + 90.0) * 1.3 + dir(facing) * 0.1;
        let lamp = rect([x + lamp.x, z + lamp.y], [0.2, 0.3], facing);
        kit.fine.extrude(&lamp, 3.0, 3.25, BRONZE, BRONZE);
        slits(kit, (u, v), top, tower_out);
    }
}

/// A slit window on each floor over the ground in the two cut corners of
/// a tower over `u` and `v` on its outer side, `out` as [u, v].
fn slits(kit: &mut Kit, ([u0, u1], [v0, v1]): ([f64; 2], [f64; 2]), top: f64, out: [f64; 2]) {
    let floors = (top / FLOOR).floor() as usize;
    for (su, sv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        if su * out[0] + sv * out[1] <= 0.0 {
            continue;
        }
        let (cu, cv) = (
            if su > 0.0 { u1 } else { u0 },
            if sv > 0.0 { v1 } else { v0 },
        );
        let [x, z] = at(cu - su * CUT / 2.0, cv - sv * CUT / 2.0);
        let diagonal = (dir(ALONG) * su + dir(SOUTH) * sv).normalize();
        let facing = bearing([0.0, 0.0], diagonal.to_array());
        let at = [x + diagonal.x * 0.02, 0.0, z + diagonal.y * 0.02];
        for k in 1..floors {
            let slit = rect([0.0, FLOOR * k as f64 + 1.8], [0.24, 0.9], 90.0);
            kit.fine.pane(&slit, at, facing, STAIR_GLASS);
        }
    }
}

/// The rectangle over `u` and `v`, each [from, to], with its corners cut
/// `cut` m back.
fn chamfered([u0, u1]: [f64; 2], [v0, v1]: [f64; 2], cut: f64) -> Vec<[f64; 2]> {
    [
        [u0 + cut, v0],
        [u1 - cut, v0],
        [u1, v0 + cut],
        [u1, v1 - cut],
        [u1 - cut, v1],
        [u0 + cut, v1],
        [u0, v1 - cut],
        [u0, v0 + cut],
    ]
    .map(|[u, v]| at(u, v))
    .to_vec()
}

/// A strip `depth` m out from a face: along `run` in u at `v` (a long
/// face), or along `run` in v at `u` (an end), `out` the way it looks.
fn strip(run: [f64; 2], across: f64, long: bool, out: f64, depth: f64) -> Vec<[f64; 2]> {
    let span = [
        across.min(across + out * depth),
        across.max(across + out * depth),
    ];
    if long {
        block(run, span)
    } else {
        block(span, run)
    }
}

/// The point at the start of `run` just proud of the glass on the face at
/// `across` (see [`strip`]), and the way the face looks.
fn glass_plane(start: f64, across: f64, long: bool, out: f64) -> ([f64; 3], f64) {
    let front = across + out * 0.09;
    let [x, z] = if long {
        at(start, front)
    } else {
        at(front, start)
    };
    let facing = match (long, out > 0.0) {
        (true, true) => SOUTH,
        (true, false) => NORTH,
        (false, true) => ALONG,
        (false, false) => ALONG + 180.0,
    };
    ([x, 0.0, z], facing)
}

/// Ribbon windows over a concrete ledge on every floor of the long faces
/// and of the ends' bays between their towers; the ground floor is glass.
fn windows(kit: &mut Kit) {
    let f = &mut kit.fine;
    for (run, across, long, out, top) in [
        ([-27.4, 36.5], FRONT, true, 1.0, MIDDLE),
        ([-26.4, 28.6], BACK, true, -1.0, MIDDLE),
        ([-10.1, 4.2], -41.0, false, -1.0, WEST),
        ([-9.4, 5.0], 42.9, false, 1.0, EAST),
    ] {
        let floors = ((top - 1.0) / FLOOR).floor() as usize;
        for k in 0..floors {
            let y = FLOOR * k as f64;
            let (sill, head) = if k == 0 {
                (0.2, 3.3)
            } else {
                (y + 0.9, y + 3.0)
            };
            let glass = strip(run, across, long, out, 0.07);
            f.extrude(&glass, sill, head, GLASS, GLASS);
            // A light frame along the head and mullions every 2.4 m.
            let frame = strip(run, across, long, out, 0.09);
            f.extrude(&frame, head - 0.1, head, FRAME, FRAME);
            let bays = ((run[1] - run[0]) / 2.4).round().max(1.0) as usize;
            let stations = (0..=bays).map(|j| run[0] + (run[1] - run[0]) * j as f64 / bays as f64);
            if k == 0 {
                for s in stations {
                    let mullion = strip([s - 0.05, s + 0.05], across, long, out, 0.09);
                    f.extrude(&mullion, sill, head, FRAME, FRAME);
                }
            } else {
                // Above the walks, flat on the glass.
                let (face, facing) = glass_plane(run[0], across, long, out);
                let lines: Vec<[[f64; 2]; 2]> = stations
                    .map(|s| {
                        let u = (s - run[0]) * if long == (out > 0.0) { 1.0 } else { -1.0 };
                        [[u, sill], [u, head]]
                    })
                    .collect();
                f.strokes(face, facing, &lines, 0.1, FRAME);
            }
            if k > 0 {
                // The concrete planter ledge each floor's glass rises from.
                let ledge = strip(run, across, long, out, 0.7);
                f.extrude(&ledge, y + 0.1, y + 0.9, LEDGE, LEDGE);
            }
        }
    }
}

/// The orange soffits under the eaves of the south face and the ends: a
/// band leaning out from the top of the wall.
fn eaves(kit: &mut Kit) {
    for (outline, top, bearing) in [
        (block([-35.4, 36.5], [FRONT, FRONT + 1.6]), MIDDLE, NORTH),
        (block([-42.6, -41.0], [-10.1, 4.2]), WEST, ALONG),
        (block([42.9, 44.5], [-9.4, 5.0]), EAST, ALONG + 180.0),
    ] {
        kit.body
            .slab(&outline, [top - 1.1, top + 0.1], bearing, 0.3, ORANGE);
    }
}

/// The arcade along the south face west of the middle: a lean-to of red
/// tile on slim posts over a concrete fascia carrying the name, sheltering
/// the entrance's two pairs of doors.
fn arcade(kit: &mut Kit) {
    const U: [f64; 2] = [-27.4, -3.2];
    const OUT: f64 = 22.4;
    kit.body.roof(
        at((U[0] + U[1]) / 2.0, FRONT),
        [U[1] - U[0], 2.0 * (OUT + 0.3 - FRONT)],
        ALONG,
        [3.1, 4.3],
        true,
        [TILE, CONCRETE],
    );
    let posts: Vec<[f64; 2]> = (0..9)
        .map(|k| at(U[0] + 0.3 + (U[1] - U[0] - 0.6) * k as f64 / 8.0, OUT - 0.2))
        .collect();
    kit.fine.columns(&posts, 0.22, 0.0, 3.1, CONCRETE);
    kit.posts(&posts, 0.15);
    let f = &mut kit.fine;
    for (u, v) in [
        (U, [OUT + 0.05, OUT + 0.3]),
        ([U[0], U[0] + 0.25], [FRONT, OUT + 0.3]),
        ([U[1] - 0.25, U[1]], [FRONT, OUT + 0.3]),
    ] {
        f.extrude(&block(u, v), 2.6, 3.1, CONCRETE, CONCRETE);
    }
    // The name on the fascia, its strokes doubled to read from the lawn.
    // Its words are too small to read in the photograph; the campus calls
    // the building Clark Hall.
    let middle = (U[0] + U[1]) / 2.0;
    for shift in [-0.012, 0.012] {
        f.letters(
            on(middle + shift, 2.71, OUT + 0.32),
            SOUTH,
            "CLARK HALL",
            0.28,
            BRONZE,
        );
    }
    for u in [middle - 3.4, middle + 3.4] {
        f.doors(on(u, 0.0, FRONT + 0.15), SOUTH, [2.1, 2.4], [BRONZE, DOORS]);
    }
}

/// The white steel exit stair at the south-west tower: a landing on posts
/// at its door, railed, and a flight down east under the arcade's end;
/// and the small white balcony on a post on the west end's tower.
fn exit_stair(kit: &mut Kit) {
    const LANDING: f64 = 2.6;
    const SPAN: [f64; 2] = [-34.8, -30.0];
    const WIDE: [f64; 2] = [FRONT, FRONT + 1.4];
    const STEPS: usize = 13;
    const RUN: f64 = 0.28;
    let f = &mut kit.fine;
    f.extrude(&block(SPAN, WIDE), LANDING - 0.15, LANDING, WHITE, WHITE);
    let legs: Vec<[f64; 2]> = [SPAN[0] + 0.1, -32.4, SPAN[1] - 0.1]
        .iter()
        .map(|&u| at(u, WIDE[1] - 0.1))
        .collect();
    for &p in &legs {
        f.extrude(
            &rect(p, [0.1, 0.1], ALONG),
            0.0,
            LANDING - 0.15,
            WHITE,
            WHITE,
        );
    }
    kit.posts(&legs, 0.1);
    let f = &mut kit.fine;
    // The landing's rail on its open front and west end.
    let edge = WIDE[1] - 0.03;
    for y in [LANDING + 0.5, LANDING + 1.05] {
        f.bar(on(SPAN[0], y, edge), on(SPAN[1], y, edge), 0.05, WHITE);
        let west = SPAN[0] + 0.03;
        f.bar(on(west, y, FRONT), on(west, y, edge), 0.05, WHITE);
    }
    for u in [SPAN[0] + 0.03, -33.2, -31.6] {
        f.bar(
            on(u, LANDING, edge),
            on(u, LANDING + 1.05, edge),
            0.05,
            WHITE,
        );
    }
    // The flight, falling east from the landing's end.
    let rise = LANDING / STEPS as f64;
    for k in 0..STEPS {
        let u = SPAN[1] + RUN * k as f64;
        let top = LANDING - rise * (k + 1) as f64;
        f.extrude(
            &block([u, u + RUN], [WIDE[0] + 0.1, WIDE[1] - 0.1]),
            top - 0.05,
            top,
            WHITE,
            WHITE,
        );
    }
    let foot = SPAN[1] + RUN * STEPS as f64;
    for v in [WIDE[0] + 0.08, WIDE[1] - 0.08] {
        f.bar(
            on(SPAN[1], LANDING - 0.1, v),
            on(foot, -0.1, v),
            0.12,
            WHITE,
        );
    }
    f.bar(
        on(SPAN[1], LANDING + 1.0, edge),
        on(foot, 0.95, edge),
        0.05,
        WHITE,
    );
    f.bar(on(foot, 0.0, edge), on(foot, 0.95, edge), 0.05, WHITE);
    // The tower's door at the landing.
    f.extrude(
        &block([-33.0, -31.9], [FRONT - 0.02, FRONT + 0.06]),
        LANDING,
        LANDING + 2.2,
        DOOR,
        DOOR,
    );
    f.door_drawn(on(-32.45, LANDING, FRONT + 0.06), SOUTH, 1.1);
    let middle = (WIDE[0] + WIDE[1]) / 2.0;
    f.steps_foot(at(foot, middle), ALONG, WIDE[1] - WIDE[0] - 0.2);
    // The balcony on the west end's tower, at its east end.
    const BALCONY: [f64; 2] = [-37.4, -35.6];
    const DEEP: [f64; 2] = [11.8, 12.9];
    f.extrude(&block(BALCONY, DEEP), 4.45, 4.6, WHITE, WHITE);
    for y in [5.1, 5.65] {
        let out = DEEP[1] - 0.03;
        f.bar(on(BALCONY[0], y, out), on(BALCONY[1], y, out), 0.05, WHITE);
        let west = BALCONY[0] + 0.03;
        f.bar(on(west, y, DEEP[0]), on(west, y, out), 0.05, WHITE);
    }
    let corner = at(BALCONY[0] + 0.08, DEEP[1] - 0.08);
    f.extrude(&rect(corner, [0.1, 0.1], ALONG), 0.0, 5.65, WHITE, WHITE);
    kit.posts(&[corner], 0.1);
    let f = &mut kit.fine;
    f.extrude(
        &block([-36.9, -36.0], [DEEP[0] - 0.02, DEEP[0] + 0.06]),
        4.6,
        6.75,
        DOOR,
        DOOR,
    );
}
