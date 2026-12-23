//! Mission Santa Clara de Asís (rebuilt 1928 after the church of 1825), at
//! the end of Palm Drive on the university's campus: a long nave of cream
//! stucco under a low roof of clay tile, its gable front carved in white
//! round the door, a niche and a small window between two pairs of ochre
//! pilasters, and at its south corner a square bell tower under an
//! eight-sided roof of brown shingles, a green copper lantern and a cross.
//! A tiled walk runs south from it to the next hall and a garden wall with
//! a gabled gate north. On the lawn before it stands a tall wooden cross.
//!
//! Sources: the outline is OpenStreetMap's way 157782093 and the cross its
//! node 7498435178 (© OpenStreetMap contributors, ODbL); the walk and the
//! gate are Santa Clara County's building outlines. The heights are
//! measured on a photograph taken square to the front, on Wikimedia Commons
//! ("Mission Santa Clara.jpg"), scaled by the outline's 26 m front; the
//! photographs there gave shape and color only.

use super::kit::{arch, circle, dir, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};

pub const MISSION: Landmark = Landmark {
    name: "Mission Santa Clara de Asís",
    // On the ridge, 6 m behind the front.
    at: (37.349333, -121.941353),
    replaces: &[
        Replace::Named("Mission Santa Clara de Asís"),
        // The walk to the hall south of it.
        Replace::Containing(37.349215, -121.941305),
    ],
    bounds: [[-57.0, -2.0, -33.5], [34.0, 24.5, 37.5]],
    build,
};

const WALL: Finish = Finish::Stucco(0xEEDFC6);
/// The carved work of the front, the cornices and the arches.
const CARVED: Finish = Finish::Paint(0xFFFBF2, 0.85, 0.0);
/// The pilasters and their entablatures.
const OCHRE: Finish = Finish::Paint(0xC99C62, 0.85, 0.0);
/// The shade in the niches.
const SHADE: Finish = Finish::Paint(0xB9A586, 0.95, 0.0);
/// The shade under the walk's roof.
const BAY: Finish = Finish::Paint(0x75644F, 0.95, 0.0);
const TILE: Finish = Finish::Tile(0xB2643F);
/// The dark boards under the tiles along the gable.
const BOARD: Finish = Finish::Paint(0x4A362B, 0.85, 0.0);
/// The tower's roof of brown and copper shingles.
const SHINGLE: Finish = Finish::Paint(0xA3603D, 0.8, 0.0);
/// Weathered copper: the tower's cornice, the lantern and the crosses.
const COPPER: Finish = Finish::Paint(0x47584F, 0.7, 0.2);
const DARK: Finish = Finish::Paint(0x2A2622, 0.95, 0.0);
const BRONZE: Finish = Finish::Paint(0x453A2E, 0.6, 0.3);
const OAK: Finish = Finish::Paint(0xA67E4B, 0.8, 0.0);
const TIMBER: Finish = Finish::Paint(0x7A5335, 0.85, 0.0);
const STEP: Finish = Finish::Paint(0xD9CDBB, 0.9, 0.0);
const PLINTH: Finish = Finish::Paint(0xA7A59D, 0.95, 0.0);
const GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x3A3E3C,
    floor: 14.0,
    ground: 14.0,
};

/// The bearing the front faces, down Palm Drive.
const FRONT: f64 = 65.7;
/// The front's face, m ahead of the point.
const FACE: f64 = 5.9;
/// Half the nave, its eaves and its ridge.
const HALF: f64 = 7.9;
const EAVE: f64 = 10.3;
const RIDGE: f64 = 14.0;
/// The doors' sills, up the steps.
const SILL: f64 = 0.77;
/// The tower's middle, ahead and south, and its side.
const TOWER: [f64; 2] = [3.1, 10.7];
const SIDE: f64 = 5.6;

/// The point `u` m toward the front and `v` m south across it.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(FRONT) * u + dir(FRONT + 90.0) * v;
    [p.x, p.y]
}

fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    rect(middle, [u1 - u0, v1 - v0], FRONT)
}

/// Where a flat shape lies on the front, its middle `out` m before it: its
/// corners are then m right of the ridge, as seen from the lawn, and up.
fn face(out: f64) -> [f64; 3] {
    let [x, z] = at(FACE + out, 0.0);
    [x, 0.0, z]
}

/// A flat oblong from `r0` to `r1` m right and `h0` to `h1` m up.
fn oblong([r0, r1]: [f64; 2], [h0, h1]: [f64; 2]) -> Vec<[f64; 2]> {
    vec![[r0, h0], [r1, h0], [r1, h1], [r0, h1]]
}

fn moved(shape: Vec<[f64; 2]>, r: f64) -> Vec<[f64; 2]> {
    shape.into_iter().map(|[u, v]| [u + r, v]).collect()
}

fn build(kit: &mut Kit) {
    church(kit);
    tower(kit);
    carving(kit);
    doors(kit);
    garden(kit);
    lawn_cross(kit);
}

/// The nave, the lower aisles beside it, the sanctuary behind, the tiles
/// along the gable and the high windows down the sides.
fn church(kit: &mut Kit) {
    let b = &mut kit.body;
    let nave = block([-47.3, FACE], [-HALF, HALF]);
    b.extrude(&nave, 0.0, EAVE, WALL, WALL);
    let middle = (FACE - 47.3) / 2.0;
    let size = [FACE + 47.3, 2.0 * HALF + 1.0];
    b.roof(
        at(middle, 0.0),
        size,
        FRONT,
        [EAVE, RIDGE],
        false,
        [TILE, WALL],
    );
    kit.solid(&nave);
    let mut lean = |u: [f64; 2], v: [f64; 2], north: bool| {
        let uphill = if north { FRONT + 90.0 } else { FRONT - 90.0 };
        let aisle = block(u, v);
        kit.body.sloped(&aisle, 0.0, [4.2, 6.5], uphill, WALL, WALL);
        let over = if north {
            [v[0] - 0.4, v[1]]
        } else {
            [v[0], v[1] + 0.4]
        };
        let tiles = block([u[0], u[1] + 0.25], over);
        kit.body.slab(&tiles, [4.25, 6.75], uphill, 0.25, TILE);
        kit.solid(&aisle);
    };
    lean([1.1, FACE], [-12.5, -HALF], true);
    lean([-40.4, 1.1], [-10.9, -HALF], true);
    lean([-41.8, 0.3], [HALF, 12.2], false);
    let choir = block([-58.6, -47.3], [-5.0, 6.8]);
    kit.body.extrude(&choir, 0.0, 8.0, WALL, WALL);
    kit.body.roof(
        at(-53.2, 0.9),
        [12.0, 12.8],
        FRONT + 90.0,
        [8.0, 10.6],
        true,
        [TILE, BOARD],
    );
    kit.solid(&choir);

    let [x, z] = at(FACE + 0.12, 0.0);
    let half = HALF + 0.5;
    kit.body
        .barge([x, EAVE + 0.02, z], FRONT, [half, RIDGE - EAVE], 0.3, TILE);
    let [x, z] = at(FACE + 0.08, 0.0);
    kit.body
        .barge([x, EAVE - 0.3, z], FRONT, [half, RIDGE - EAVE], 0.26, BOARD);
    let f = &mut kit.fine;
    for side in [-1.0, 1.0] {
        for k in 0..8 {
            let [x, z] = at(-3.5 - 5.4 * f64::from(k), side * (HALF + 0.02));
            let pane = oblong([-0.45, 0.45], [7.8, 9.4]);
            f.pane(&pane, [x, 0.0, z], FRONT + 90.0 * side, GLASS);
        }
    }
    cross(&mut kit.signature, at(FACE, 0.0), RIDGE, 1.5);
}

/// The bell tower: two tall arched openings up each side, a deep dark
/// cornice, the eight-sided roof, the lantern and the cross.
fn tower(kit: &mut Kit) {
    let c = at(TOWER[0], TOWER[1]);
    let square = |side: f64| rect(c, [side, side], FRONT);
    let b = &mut kit.body;
    b.extrude(&square(SIDE), 0.0, 11.85, WALL, WALL);
    b.extrude(&square(SIDE + 0.24), 11.65, 11.95, CARVED, CARVED);
    b.extrude(&square(SIDE - 0.1), 11.9, 15.3, WALL, WALL);
    b.extrude(&square(SIDE + 0.35), 15.15, 15.45, COPPER, COPPER);
    b.extrude(&square(SIDE + 0.8), 15.4, 15.75, COPPER, COPPER);
    let roof = [[2.75, 15.7], [1.95, 17.3], [1.3, 18.6], [0.75, 19.5]];
    b.turned(c, &roof, 8, FRONT, SHINGLE);
    let lantern = [[0.88, 19.4], [0.88, 19.7], [0.6, 19.8]];
    b.turned(c, &lantern, 8, FRONT, COPPER);
    b.turned(c, &[[0.28, 19.75], [0.28, 21.2]], 6, FRONT, DARK);
    let cap = [
        [0.78, 21.1],
        [0.78, 21.3],
        [0.62, 21.7],
        [0.3, 22.05],
        [0.0, 22.4],
    ];
    b.turned(c, &cap, 8, FRONT, COPPER);
    kit.solid(&square(SIDE));
    let f = &mut kit.fine;
    f.columns(&circle(c, 0.6, 8), 0.16, 19.75, 21.15, COPPER);
    for turn in 0..4 {
        let facing = FRONT + 90.0 * f64::from(turn);
        let out = dir(facing) * (SIDE / 2.0 - 0.05);
        let wall = [c[0] + out.x, 0.0, c[1] + out.y];
        for r in [-1.1, 1.1] {
            let hole = moved(arch(0.95, [12.6, 14.4], 0.475), r);
            f.upright(&hole, wall, facing, 0.06, DARK);
            let sill = oblong([r - 0.62, r + 0.62], [12.42, 12.6]);
            f.upright(&sill, wall, facing, 0.2, CARVED);
        }
        // The front's slit, and the open side's.
        if turn < 2 {
            let out = dir(facing) * (SIDE / 2.0 + 0.02);
            let slit = oblong([-0.28, 0.28], [8.0, 9.7]);
            f.pane(&slit, [c[0] + out.x, 0.0, c[1] + out.y], facing, GLASS);
        }
    }
    cross(&mut kit.signature, c, 22.2, 1.9);
}

/// The carved front: the arch over the door under a shelf with an urn at
/// each end, the saint's niche, the window in its frame, the rays under the
/// gable's peak, and at each side a pair of pilasters with a niche between
/// them, a crown on top and a plinth below.
fn carving(kit: &mut Kit) {
    let f = &mut kit.fine;
    let mut lay = |shape: &[[f64; 2]], deep: f64, finish: Finish| {
        f.upright(shape, face(deep / 2.0), FRONT, deep, finish);
    };
    lay(&arch(3.4, [SILL, 3.75], 1.7), 0.14, CARVED);
    lay(&arch(2.95, [SILL, 3.75], 1.475), 0.18, WALL);
    lay(&oblong([-1.75, 1.75], [3.55, 3.75]), 0.24, CARVED);
    lay(&oblong([-2.55, 2.55], [5.95, 6.45]), 0.4, CARVED);
    lay(&oblong([-1.1, 1.1], [6.4, 9.15]), 0.16, CARVED);
    lay(&oblong([-0.62, 0.62], [6.5, 8.7]), 0.2, SHADE);
    let window = [
        [-1.0, 9.5],
        [0.0, 9.15],
        [1.0, 9.5],
        [0.85, 11.6],
        [-0.85, 11.6],
    ];
    lay(&window, 0.16, CARVED);
    lay(&arch(0.62, [9.9, 10.9], 0.31), 0.2, DARK);
    let rays = [
        [-1.45, 11.55],
        [-0.7, 11.75],
        [0.7, 11.75],
        [1.45, 11.55],
        [1.5, 12.5],
        [0.0, 13.35],
        [-1.5, 12.5],
    ];
    lay(&rays, 0.1, CARVED);
    lay(&[[-0.3, 12.35], [0.3, 12.35], [0.0, 12.9]], 0.16, SHADE);
    for side in [-1.0, 1.0] {
        let r = 4.6 * side;
        let r2 = 2.08 * side;
        let bracket = [
            [r2 - 0.42, 6.0],
            [r2 - 0.42, 5.0],
            [r2, 4.2],
            [r2 + 0.42, 5.0],
            [r2 + 0.42, 6.0],
        ];
        lay(&bracket, 0.36, CARVED);
        lay(&oblong([r2 - 0.7, r2 + 0.7], [6.1, 6.6]), 0.55, CARVED);
        lay(&oblong([r - 1.38, r + 1.38], [0.0, 1.8]), 0.12, WALL);
        lay(&oblong([r - 1.42, r + 1.42], [1.7, 1.86]), 0.2, CARVED);
        for p in [-1.0, 1.0] {
            let c = r + p;
            lay(&oblong([c - 0.31, c + 0.31], [1.86, 7.25]), 0.2, OCHRE);
            lay(&oblong([c - 0.4, c + 0.4], [7.2, 7.8]), 0.28, CARVED);
        }
        lay(&oblong([r - 1.4, r + 1.4], [7.8, 8.5]), 0.24, OCHRE);
        lay(&oblong([r - 1.55, r + 1.55], [8.45, 8.8]), 0.36, CARVED);
        let crown = [
            [r - 1.3, 8.8],
            [r + 1.3, 8.8],
            [r + 0.55, 10.2],
            [r, 11.0],
            [r - 0.55, 10.2],
        ];
        lay(&crown, 0.12, CARVED);
        lay(&moved(circle([0.0, 9.55], 0.42, 8), r), 0.18, WALL);
        lay(&moved(arch(0.85, [3.6, 5.2], 0.42), r), 0.05, SHADE);
        lay(&[[r - 0.45, 3.6], [r + 0.45, 3.6], [r, 2.75]], 0.3, CARVED);
    }
    let saint = |s: &mut Shapes, r: f64, foot: f64, tall: f64| {
        let shape = [[0.34, foot], [0.3, foot + 0.7 * tall], [0.12, foot + tall]];
        s.turned(at(FACE + 0.3, -r), &shape, 6, FRONT, BRONZE);
    };
    saint(f, 0.0, 6.5, 1.85);
    for side in [-1.0, 1.0] {
        saint(f, 4.6 * side, 3.6, 1.5);
        let urn = [[0.2, 6.6], [0.46, 7.1], [0.5, 7.5], [0.0, 8.1]];
        f.turned(at(FACE + 0.32, -2.08 * side), &urn, 8, FRONT, CARVED);
    }
}

/// The three doors of brown oak up their steps: the nave's, the tower's and
/// the north aisle's under its own arch.
fn doors(kit: &mut Kit) {
    let f = &mut kit.fine;
    for (r, width, steps) in [(0.0, 2.65, 7.4), (-10.7, 1.7, 3.6), (10.1, 1.6, 3.6)] {
        if r > 1.0 {
            let hood = moved(arch(2.1, [SILL, 3.75], 1.05), r);
            f.upright(&hood, face(0.05), FRONT, 0.1, CARVED);
            let blind = moved(arch(1.7, [3.7, 3.72], 0.85), r);
            f.upright(&blind, face(0.07), FRONT, 0.14, WALL);
        } else if r < -1.0 {
            let jambs = oblong([r - 1.02, r + 1.02], [SILL, 3.72]);
            f.upright(&jambs, face(0.05), FRONT, 0.1, CARVED);
        }
        let leaf = oblong([r - width / 2.0, r + width / 2.0], [SILL, 3.55]);
        f.upright(&leaf, face(0.11), FRONT, 0.22, OAK);
        let split = [[r, SILL], [r, 3.5]];
        f.strokes(face(0.23), FRONT, &[split], 0.05, BOARD);
        kit.body
            .flight(at(FACE, -r), FRONT, steps, [SILL, 0.38], 4, STEP);
    }
}

/// The tiled walk south to the next hall, and the garden wall north with
/// the gabled gate in it.
fn garden(kit: &mut Kit) {
    let walk = block([-7.1, -3.1], [12.2, 37.0]);
    kit.body.extrude(&walk, 0.0, 2.8, WALL, WALL);
    kit.body.roof(
        at(-5.1, 24.6),
        [24.8, 5.4],
        FRONT + 90.0,
        [2.75, 4.0],
        false,
        [TILE, WALL],
    );
    kit.solid(&walk);
    // Its open bays, between posts, dark within.
    for k in 0..7 {
        let [x, z] = at(-3.07, 14.9 + 3.3 * f64::from(k));
        let bay = oblong([-1.3, 1.3], [0.0, 2.35]);
        kit.fine.pane(&bay, [x, 0.0, z], FRONT, BAY);
    }
    for v in [[-20.0, -12.5], [-34.0, -26.1]] {
        let wall = block([3.7, 4.3], v);
        kit.body.extrude(&wall, 0.0, 1.95, WALL, WALL);
        kit.body.roof(
            at(4.0, (v[0] + v[1]) / 2.0),
            [v[1] - v[0], 1.0],
            FRONT + 90.0,
            [1.95, 2.3],
            false,
            [TILE, WALL],
        );
        kit.solid(&wall);
    }
    let gate = block([2.6, 5.6], [-26.1, -20.0]);
    kit.body.extrude(&gate, 0.0, 2.5, WALL, WALL);
    let peak = at(4.1, -23.05);
    kit.body
        .roof(peak, [3.4, 7.3], FRONT, [2.5, 4.0], false, [TILE, WALL]);
    kit.solid(&gate);
    let [x, z] = at(5.83, -23.05);
    kit.fine.barge([x, 2.42, z], FRONT, [3.65, 1.5], 0.2, BOARD);
    let [x, z] = at(5.62, -23.05);
    let hole = arch(1.5, [0.0, 1.9], 0.4);
    kit.fine.upright(&hole, [x, 0.0, z], FRONT, 0.06, DARK);
    cross(&mut kit.fine, peak, 3.9, 0.9);
}

/// The wooden cross on the lawn, on its plinth, its arms and head pointed.
fn lawn_cross(kit: &mut Kit) {
    let c = at(35.2, 0.7);
    let plinth = rect(c, [1.3, 1.3], FRONT);
    kit.body.extrude(&plinth, 0.0, 0.8, PLINTH, PLINTH);
    kit.solid(&plinth);
    let s = &mut kit.signature;
    let post = [[0.27, 0.75], [0.27, 6.7], [0.34, 6.8], [0.0, 7.0]];
    s.turned(c, &post, 4, FRONT, TIMBER);
    let [x, z] = c;
    let arms = [
        [-1.45, 5.75],
        [-1.2, 5.52],
        [1.2, 5.52],
        [1.45, 5.75],
        [1.2, 5.98],
        [-1.2, 5.98],
    ];
    s.upright(&arms, [x, 0.0, z], FRONT, 0.34, TIMBER);
}

/// A thin copper cross `height` m tall on `base`, across the front.
fn cross(s: &mut Shapes, [x, z]: [f64; 2], base: f64, height: f64) {
    s.bar([x, base, z], [x, base + height, z], 0.11, COPPER);
    let half = dir(FRONT + 90.0) * 0.3 * height;
    let y = base + 0.68 * height;
    s.bar(
        [x - half.x, y, z - half.y],
        [x + half.x, y, z + half.y],
        0.11,
        COPPER,
    );
}
