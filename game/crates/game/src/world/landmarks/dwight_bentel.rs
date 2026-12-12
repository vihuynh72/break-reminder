//! Dwight Bentel Hall of San José State University, south of Tower Hall:
//! two storeys of grey-khaki stucco under rings of red tile round flat
//! roofs, with overhanging eaves; the tall multi-paned windows of both
//! floors set in bays between pilasters with sunk panels between them and
//! thin lines of red brick. On its south front toward the Faculty Offices
//! a raised terrace behind a low brick-capped wall runs along the west
//! range, reached by steps with handrails, with doors onto it; east of it
//! the east wing's south face has a bay standing out at each end, the
//! west one framed in brick with the hall's name in raised letters between
//! its narrow windows.
//!
//! Sources: the outline and the height of its roofs, 10.25 m, are
//! OpenStreetMap's way 25774647 (© OpenStreetMap contributors, ODbL),
//! simplified to a meter and split into its wings, the east wing's two
//! bays as the way has them. The flat roofs inside the tile and which side
//! faces the path are by eye from USGS aerial imagery (public domain). The
//! bays, the brick lines, the terrace, the doors, the name and the colors
//! are by eye from the photograph "Dwight Bentel Hall (San José State
//! University) - DSC03940.JPG" on Wikimedia Commons, taken from the path
//! south of the hall, for shape and color only.

use super::kit::{dir, rect, Finish, Kit, Room};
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
/// The windows' glass, onto classrooms and the door lights'.
const GLASS: Finish = Finish::Glass {
    room: Room::Classroom,
    tint: 0x262B2F,
    floor: 3.6,
    ground: 4.0,
};
const SASH: Finish = Finish::Paint(0xE8E6DE, 0.6, 0.0);
/// The sashes' muntins on the glass, fading into it where too fine.
const MUNTIN: Finish = Finish::Ink {
    rgb: 0xE8E6DE,
    under: 0x4E5A64,
    rough: 0.6,
    metal: 0.0,
};
/// The groove round each sunk panel, the shade of its edge in the
/// photograph, fading into the stucco where it grows too thin to draw.
const GROOVE: Finish = Finish::Ink {
    rgb: 0x7A766C,
    under: 0xA9A598,
    rough: 0.9,
    metal: 0.0,
};
/// The raised letters: in the stucco's shade in the photograph, where
/// they read by their shadow; darker here, which has none.
const LETTERS: Finish = Finish::Paint(0x4E4A42, 0.8, 0.0);
const WOOD: Finish = Finish::Paint(0x5E4330, 0.7, 0.0);
const IRON: Finish = Finish::Paint(0x2A2A2A, 0.5, 0.4);
/// The terrace's concrete.
const PAVING: Finish = Finish::Paint(0xB3ADA2, 0.9, 0.0);
const ROOF: Finish = Finish::Deck(0);

/// The campus grid toward 10th Street and toward San Salvador Street.
const ALONG: f64 = 58.6;
const SOUTH: f64 = ALONG + 90.0;
const EAVE: f64 = 7.4;
const RIDGE: f64 = 10.25;
/// How far the eaves stand out, and the tile's pitch (its tangent).
const OVERHANG: f64 = 0.6;
const PITCH: f64 = 0.47;
/// The west range's south face, the terrace's top and front, and the
/// east wing's south face between its bays.
const RANGE_SOUTH: f64 = 6.4;
const TERRACE: f64 = 0.6;
const TERRACE_FRONT: f64 = 9.2;
const WING_SOUTH: f64 = 10.3;
/// The east wing's two bays on its south face, and how far they come out.
const BAYS: [[f64; 2]; 2] = [[10.0, 18.7], [32.3, 41.0]];
const BAY_SOUTH: f64 = 13.4;

/// The point `u` m toward 10th Street and `v` m toward San Salvador Street
/// from OpenStreetMap's middle, 8 m south of the landmark's point.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * u + dir(SOUTH) * (v + 8.0);
    [p.x, p.y]
}

fn on(u: f64, y: f64, v: f64) -> [f64; 3] {
    let [x, z] = at(u, v);
    [x, y, z]
}

fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        at((u0 + u1) / 2.0, (v0 + v1) / 2.0),
        [u1 - u0, v1 - v0],
        ALONG,
    )
}

fn build(kit: &mut Kit) {
    // The west range and the east wing under rings of tile round flat
    // roofs; the low west end, the link and the bays under hipped tile.
    for (u, v) in [
        ([-29.6, 4.6], [-18.4, RANGE_SOUTH]),
        ([9.9, 41.0], [-18.2, WING_SOUTH]),
    ] {
        walls(kit, u, v, EAVE);
        ring(kit, u, v);
    }
    for (u, v, [eave, ridge], bay) in [
        ([-37.1, -29.6], [-12.8, 2.0], [6.6, 8.8], false),
        ([4.6, 9.9], [-18.2, -7.5], [EAVE, 9.4], false),
        (BAYS[0], [WING_SOUTH, BAY_SOUTH], [EAVE, 9.1], true),
        (BAYS[1], [WING_SOUTH, BAY_SOUTH], [EAVE, 9.1], true),
    ] {
        walls(kit, u, v, eave);
        let (mu, mv) = ((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
        let (long, wide) = (u[1] - u[0], v[1] - v[0]);
        // A bay's roof runs back into the wing's: its middle is the wing's
        // face, so its ridge dies into the wing's tile.
        let (mv, wide) = if bay {
            (WING_SOUTH, 2.0 * wide)
        } else {
            (mv, wide)
        };
        let o = 2.0 * OVERHANG;
        let (size, bearing) = if long >= wide {
            ([long + o, wide + o], ALONG)
        } else {
            ([wide + o, long + o], SOUTH)
        };
        kit.body.roof(
            at(mu, mv),
            size,
            bearing,
            [eave, ridge],
            true,
            [TILE, STUCCO],
        );
    }
    // Bays of windows on both floors of the long faces, between pilasters
    // with sunk panels, framed in brick lines; on the south front the
    // fourth bay from the west has a door below.
    for (run, face, out) in [
        ([-28.0, 3.0], -18.4, -1.0),
        ([-28.0, 3.0], RANGE_SOUTH, 1.0),
        ([11.5, 39.5], -18.2, -1.0),
        ([19.6, 31.4], WING_SOUTH, 1.0),
    ] {
        let count = ((run[1] - run[0]) / 3.6_f64).round() as usize;
        let step = (run[1] - run[0]) / count as f64;
        for k in 0..count {
            let door = face == RANGE_SOUTH && k == 3;
            bay(kit, run[0] + step * (k as f64 + 0.5), face, out, door);
        }
        let line = block(run, skin(face, out, 0.06));
        kit.fine.extrude(&line, 0.8, 0.95, BRICK, BRICK);
    }
    terrace(kit);
    wing_bays(kit);
}

/// Walls of stucco over `u` by `v` up to `eave`, solid to the car.
fn walls(kit: &mut Kit, u: [f64; 2], v: [f64; 2], eave: f64) {
    let outline = block(u, v);
    kit.body.extrude(&outline, 0.0, eave, STUCCO, ROOF);
    kit.solid(&outline);
}

/// A ring of tile round a flat roof over the walls `u` by `v`: a narrow
/// hipped roof along each side, rising from the overhanging eaves at the
/// tile's pitch to the roof's height, their inner slopes under the flat
/// deck. The short sides sit a little lower, so the long sides' hip ends
/// lie on them rather than in the same plane.
fn ring(kit: &mut Kit, [u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) {
    let o = OVERHANG;
    let (a0, a1, b0, b1) = (u0 - o, u1 + o, v0 - o, v1 + o);
    let d = ((RIDGE - EAVE) / PITCH).min((a1 - a0).min(b1 - b0) / 4.0);
    let top = EAVE + d * PITCH;
    let b = &mut kit.body;
    for v in [b0 + d, b1 - d] {
        let middle = at((a0 + a1) / 2.0, v);
        b.roof(
            middle,
            [a1 - a0, 2.0 * d],
            ALONG,
            [EAVE, top],
            true,
            [TILE, STUCCO],
        );
    }
    for u in [a0 + d, a1 - d] {
        let middle = at(u, (b0 + b1) / 2.0);
        let rise = [EAVE - 0.03, top - 0.03];
        b.roof(
            middle,
            [b1 - b0, 2.0 * d],
            SOUTH,
            rise,
            true,
            [TILE, STUCCO],
        );
    }
    let deck = block([a0 + d, a1 - d], [b0 + d, b1 - d]);
    b.extrude(&deck, top - 0.4, top, STUCCO, ROOF);
}

/// The span from a face `face` m toward San Salvador Street out `depth` m
/// the way it looks, `out` (1 south, -1 north).
fn skin(face: f64, out: f64, depth: f64) -> [f64; 2] {
    let (a, b) = (face - out * 0.03, face + out * depth);
    [a.min(b), a.max(b)]
}

/// One bay at `u` on the face `face` m toward San Salvador Street, looking
/// `out`: a tall window on each floor, three panes across and six up, with
/// a heavier rail half way, and a sunk panel between them; with `door`, a
/// wooden door from the terrace in place of the lower window.
fn bay(kit: &mut Kit, u: f64, face: f64, out: f64, door: bool) {
    let f = &mut kit.fine;
    let facing = if out > 0.0 { SOUTH } else { ALONG - 90.0 };
    let pane = [u - 0.75, u + 0.75];
    for (sill, head) in [(0.9, 3.2), (4.4, 6.6)] {
        if door && sill < 1.0 {
            let frame = block([u - 0.8, u + 0.8], skin(face, out, 0.08));
            f.extrude(&frame, TERRACE, 3.2, SASH, SASH);
            let leaves = block([u - 0.68, u + 0.68], skin(face, out, 0.12));
            f.extrude(&leaves, TERRACE, 2.75, WOOD, WOOD);
            f.door_drawn(on(u, TERRACE, face + out * 0.12), facing, 1.36);
            let light = block([u - 0.68, u + 0.68], skin(face, out, 0.12));
            f.extrude(&light, 2.85, 3.1, GLASS, GLASS);
            continue;
        }
        f.extrude(
            &block(pane, skin(face, out, 0.06)),
            sill,
            head,
            GLASS,
            GLASS,
        );
        // The muntins on the glass, about its middle.
        let row = (head - sill) / 6.0;
        let mut lines: Vec<[[f64; 2]; 2]> = [-0.25, 0.25].map(|x| [[x, sill], [x, head]]).to_vec();
        lines.extend([1, 2, 4, 5].map(|k| {
            let y = sill + row * f64::from(k);
            [[-0.75, y], [0.75, y]]
        }));
        let plane = on(u, 0.0, face + out * 0.08);
        f.strokes(plane, facing, &lines, 0.03, MUNTIN);
        let rail = [[-0.75, sill + 3.0 * row], [0.75, sill + 3.0 * row]];
        f.strokes(plane, facing, &[rail], 0.07, MUNTIN);
    }
    // The sunk panel between them: the wall's own tan inside a thin groove.
    let [x0, x1, y0, y1] = [-0.65, 0.65, 3.5, 4.1];
    let groove = [
        [[x0, y0], [x1, y0]],
        [[x1, y0], [x1, y1]],
        [[x1, y1], [x0, y1]],
        [[x0, y1], [x0, y0]],
    ];
    f.strokes(on(u, 0.0, face + out * 0.02), facing, &groove, 0.05, GROOVE);
}

/// The raised terrace along the west range's south front: paved, behind a
/// low stucco wall capped in brick, with steps down to the path and a
/// handrail each side, a low wall east of the steps, and a wooden door at
/// its east end.
fn terrace(kit: &mut Kit) {
    const STEPS: [f64; 2] = [-7.5, -0.5];
    const EAST: f64 = 3.9;
    let deck = block([-29.6, EAST], [RANGE_SOUTH, TERRACE_FRONT]);
    kit.fine.extrude(&deck, 0.0, TERRACE, PAVING, PAVING);
    let front = [TERRACE_FRONT, TERRACE_FRONT + 0.3];
    kit.solid(&block([-29.6, EAST], [RANGE_SOUTH, front[1]]));
    let f = &mut kit.fine;
    for (u, top) in [([-29.6, STEPS[0]], 1.1), ([STEPS[1], EAST], 1.0)] {
        f.extrude(&block(u, front), 0.0, top - 0.1, STUCCO, STUCCO);
        let cap = block(
            [u[0] - 0.03, u[1] + 0.03],
            [front[0] - 0.03, front[1] + 0.03],
        );
        f.extrude(&cap, top - 0.1, top, BRICK, BRICK);
    }
    for k in 0..3 {
        let v = TERRACE_FRONT + 0.35 * k as f64;
        let top = TERRACE - 0.15 * (k + 1) as f64;
        f.extrude(&block(STEPS, [v, v + 0.35]), 0.0, top, PAVING, PAVING);
    }
    let foot = TERRACE_FRONT + 1.05;
    for u in [STEPS[0] + 0.1, STEPS[1] - 0.1] {
        f.bar(
            on(u, TERRACE + 0.9, TERRACE_FRONT - 0.2),
            on(u, 0.9, foot),
            0.05,
            IRON,
        );
        for (y, v) in [(TERRACE, TERRACE_FRONT - 0.2), (0.0, foot)] {
            f.bar(on(u, y, v), on(u, y + 0.92, v), 0.05, IRON);
        }
    }
    // The door at the terrace's east end, on the pier past the last bay.
    let door = block([3.35, 4.45], skin(RANGE_SOUTH, 1.0, 0.1));
    f.extrude(&door, TERRACE, 2.9, WOOD, WOOD);
    f.door_drawn(on(3.9, TERRACE, RANGE_SOUTH + 0.1), SOUTH, 1.1);
    let middle = (STEPS[0] + STEPS[1]) / 2.0;
    f.steps_foot(at(middle, foot), SOUTH, STEPS[1] - STEPS[0]);
    let light = block([3.7, 4.1], skin(RANGE_SOUTH, 1.0, 0.13));
    f.extrude(&light, 1.9, 2.5, GLASS, GLASS);
}

/// The east wing's two bays on the south face: brick lines framing each,
/// a narrow tall window on each floor in its middle, and between them on
/// the west bay the hall's name in raised letters, its strokes thickened
/// to read from the path.
fn wing_bays(kit: &mut Kit) {
    let f = &mut kit.fine;
    let (face, proud) = (skin(BAY_SOUTH, 1.0, 0.06), skin(BAY_SOUTH, 1.0, 0.09));
    for (i, [u0, u1]) in BAYS.into_iter().enumerate() {
        for u in [[u0 + 0.3, u0 + 0.45], [u1 - 0.45, u1 - 0.3]] {
            f.extrude(&block(u, face), 0.8, 6.9, BRICK, BRICK);
        }
        f.extrude(&block([u0 + 0.3, u1 - 0.3], face), 0.8, 0.95, BRICK, BRICK);
        f.extrude(&block([u0 + 0.3, u1 - 0.3], face), 6.75, 6.9, BRICK, BRICK);
        // The name and windows stand a little east of the west bay's
        // middle, as photographed.
        let middle = if i == 0 { 15.0 } else { (u0 + u1) / 2.0 };
        let pane = [middle - 0.4, middle + 0.4];
        for (sill, head) in [(1.0, 3.0), (4.5, 6.4)] {
            f.extrude(&block(pane, face), sill, head, GLASS, GLASS);
            let rail = (sill + head) / 2.0;
            f.extrude(&block(pane, proud), rail - 0.035, rail + 0.035, SASH, SASH);
        }
        if i == 0 {
            for (du, dy) in [(-0.012, 0.0), (0.012, 0.0), (0.0, -0.012), (0.0, 0.012)] {
                let [x, _, z] = on(middle + du, 0.0, BAY_SOUTH + 0.04);
                f.letters([x, 3.6 + dy, z], SOUTH, "DWIGHT BENTEL HALL", 0.26, LETTERS);
            }
        }
    }
}
