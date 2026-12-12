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

use super::kit::{dir, rect, Finish, Kit};
use super::{Landmark, Replace};

pub const CLARK_HALL: Landmark = Landmark {
    name: "Robert D. Clark Hall",
    // The middle of OpenStreetMap's outline.
    at: (37.336154, -121.882539),
    replaces: &[Replace::Named("Robert D. Clark Hall")],
    bounds: [[-50.0, -1.5, -44.0], [50.0, 24.5, 45.0]],
    build,
};

/// Board-formed concrete, and the same in the shade of the window bays.
/// Painted cooler than it is, as the warm sun turns it beige.
const CONCRETE: Finish = Finish::Paint(0xCACAC6, 0.9, 0.0);
const LEDGE: Finish = Finish::Paint(0xC2C2BE, 0.9, 0.0);
/// Glass that gives back the sky, in light aluminium frames.
const GLASS: Finish = Finish::Paint(0x5E7384, 0.08, 0.8);
const FRAME: Finish = Finish::Paint(0xD6D8D8, 0.4, 0.6);
/// The soffit under the eaves.
const ORANGE: Finish = Finish::Paint(0xCC7444, 0.8, 0.0);
const TILE: Finish = Finish::Tile(0xC0704E);
const ROOF: Finish = Finish::Deck(0);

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

fn build(kit: &mut Kit) {
    bodies(kit);
    towers(kit);
    windows(kit);
    eaves(kit);
    arcade(kit);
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

/// The blank stair towers: two at each end, two on the north face and one
/// at the south-west corner, each rising past the roof beside it, with a
/// small window high on its outer face, `out` as [u, v].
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
        let outline = block(u, v);
        kit.body.extrude(&outline, 0.0, top, CONCRETE, ROOF);
        kit.solid(&outline);
        let (mu, mv) = ((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
        let [hu, hv] = [(u[1] - u[0]) / 2.0 + 0.03, (v[1] - v[0]) / 2.0 + 0.03];
        let face = at(mu + out[0] * hu, mv + out[1] * hv);
        let facing = ALONG + 90.0 * out[1] - if out[0] < 0.0 { 180.0 } else { 0.0 };
        let pane = rect(face, [0.9, 0.08], facing + 90.0);
        kit.fine.extrude(&pane, top - 4.2, top - 3.3, GLASS, GLASS);
        let cap = block([u[0] - 0.15, u[1] + 0.15], [v[0] - 0.15, v[1] + 0.15]);
        kit.fine.extrude(&cap, top - 0.35, top, CONCRETE, ROOF);
    }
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
            let glass = strip(run, across, long, out, 0.05);
            f.extrude(&glass, sill, head, GLASS, GLASS);
            // A light frame along the head and mullions every 2.4 m.
            let frame = strip(run, across, long, out, 0.09);
            f.extrude(&frame, head - 0.1, head, FRAME, FRAME);
            let bays = ((run[1] - run[0]) / 2.4).round().max(1.0) as usize;
            for j in 0..=bays {
                let s = run[0] + (run[1] - run[0]) * j as f64 / bays as f64;
                let mullion = strip([s - 0.05, s + 0.05], across, long, out, 0.09);
                f.extrude(&mullion, sill, head, FRAME, FRAME);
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
/// tile on slim posts.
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
}
