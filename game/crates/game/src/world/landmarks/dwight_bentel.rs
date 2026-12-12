//! Dwight Bentel Hall of San José State University, south of Tower Hall:
//! two storeys of grey-khaki stucco under hipped roofs of red tile, the
//! tall multi-paned windows of both floors set in bays between pilasters
//! with sunk panels between them and thin lines of red brick, and the
//! hall's name in raised letters on the end of a projecting wing.
//!
//! Sources: the outline and the height of its roofs, 10.25 m, are
//! OpenStreetMap's way 25774647 (© OpenStreetMap contributors, ODbL),
//! simplified to a meter and split into its wings. The bays, the brick
//! lines, the name and the colors are by eye from the photograph "Dwight
//! Bentel Hall (San José State University) - DSC03940.JPG" on Wikimedia
//! Commons, for shape and color only.

use super::kit::{dir, rect, Finish, Kit};
use super::{Landmark, Replace};

pub const DWIGHT_BENTEL: Landmark = Landmark {
    name: "Dwight Bentel Hall",
    // 8 m north of the middle of OpenStreetMap's outline, in the map tile
    // that holds the hall.
    at: (37.335020, -121.882616),
    replaces: &[Replace::Containing(37.334959, -121.882568)],
    bounds: [[-42.0, -1.5, -46.0], [50.0, 12.0, 46.0]],
    build,
};

/// Grey-khaki stucco, cooler than it is because the sun warms it.
const STUCCO: Finish = Finish::Stucco(0xA9A598);
const TILE: Finish = Finish::Tile(0xAC5A44);
const BRICK: Finish = Finish::Paint(0x8A4434, 0.9, 0.0);
const GLASS: Finish = Finish::Paint(0x262B2F, 0.2, 0.6);
const SASH: Finish = Finish::Paint(0xE8E6DE, 0.6, 0.0);
const LETTERS: Finish = Finish::Paint(0x6E6A60, 0.8, 0.0);

/// The campus grid toward 10th Street and toward San Salvador Street.
const ALONG: f64 = 58.6;
const SOUTH: f64 = ALONG + 90.0;
const NORTH: f64 = ALONG - 90.0;
const EAVE: f64 = 7.4;
const RIDGE: f64 = 10.25;

/// The point `u` m toward 10th Street and `v` m toward San Salvador Street
/// from OpenStreetMap's middle, 8 m south of the landmark's point.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * u + dir(SOUTH) * (v + 8.0);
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
    // The west range, its low west end, the link and the east wing.
    for (u, v, rise) in [
        ([-29.6, 4.6], [-18.4, 6.4], [EAVE, RIDGE]),
        ([-37.1, -29.6], [-12.8, 2.0], [6.6, 8.8]),
        ([4.6, 9.9], [-18.2, -7.5], [EAVE, 9.4]),
        ([9.9, 41.0], [-18.2, 13.5], [EAVE, RIDGE]),
    ] {
        let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
        let size = [u[1] - u[0], v[1] - v[0]];
        kit.body.hipped(middle, size, ALONG, rise, STUCCO, TILE);
        kit.solid(&block(u, v));
    }
    // Bays of windows on both floors of the long faces, between pilasters
    // with sunk panels, framed in brick lines.
    for (run, face, out) in [
        ([-28.0, 3.0], -18.4, -1.0),
        ([-28.0, 3.0], 6.4, 1.0),
        ([11.5, 39.5], -18.2, -1.0),
        ([11.5, 39.5], 13.5, 1.0),
    ] {
        let bays = ((run[1] - run[0]) / 3.6_f64).round() as usize;
        let step = (run[1] - run[0]) / bays as f64;
        for k in 0..bays {
            bay(kit, run[0] + step * (k as f64 + 0.5), face, out);
        }
        // The brick line along the top of the base.
        let line = block(run, skin(face, out, 0.06));
        kit.fine.extrude(&line, 0.8, 0.95, BRICK, BRICK);
    }
    // The name on the north end of the east wing.
    let [x, z] = at(25.5, -18.25);
    let o = dir(NORTH) * 0.02;
    kit.fine.letters(
        [x + o.x, 5.0, z + o.y],
        NORTH,
        "DWIGHT BENTEL HALL",
        0.32,
        LETTERS,
    );
}

/// The span from a face `face` m toward San Salvador Street out `depth` m
/// the way it looks, `out` (1 south, -1 north).
fn skin(face: f64, out: f64, depth: f64) -> [f64; 2] {
    let (a, b) = (face, face + out * depth);
    [a.min(b), a.max(b)]
}

/// One bay at `u` on the face `face` m toward San Salvador Street, looking
/// `out`: a tall multi-paned window on each floor, with a sash rail and a
/// mullion, and a sunk panel between them.
fn bay(kit: &mut Kit, u: f64, face: f64, out: f64) {
    let f = &mut kit.fine;
    let pane = [u - 0.75, u + 0.75];
    for (sill, head) in [(0.9, 3.2), (4.4, 6.6)] {
        f.extrude(
            &block(pane, skin(face, out, 0.06)),
            sill,
            head,
            GLASS,
            GLASS,
        );
        let rail = block(pane, skin(face, out, 0.09));
        f.extrude(&rail, sill + 1.0, sill + 1.07, SASH, SASH);
        let mullion = block([u - 0.05, u + 0.05], skin(face, out, 0.09));
        f.extrude(&mullion, sill, head, SASH, SASH);
    }
    let panel = block([u - 0.65, u + 0.65], skin(face, out, 0.06));
    f.extrude(&panel, 3.5, 4.1, LETTERS, LETTERS);
}
