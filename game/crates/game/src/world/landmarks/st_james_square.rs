//! What the buildings round St. James Park share: the street grid they
//! stand square to, and openings laid on their walls. Then the park's old
//! post office (1933), on North 1st Street at St. John Street: buff terra
//! cotta under low tile roofs, two wings back from 1st Street and a taller
//! pavilion at each corner with an arched door between columns.
//!
//! Sources: the outline is OpenStreetMap's way 158248771 (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter. Santa Clara County's
//! building outlines give 16.4 m to the top; the heights under it are
//! measured on photographs on Wikimedia Commons ("Saint James Park Post
//! Office"), scaled by the outline, for shape and color only.

use super::kit::{arch, circle, dir, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};

pub const POST_OFFICE: Landmark = Landmark {
    name: "St. James Park Post Office",
    at: (37.337781, -121.892331),
    replaces: &[Replace::Named("Saint James Park Post Office")],
    bounds: [[-33.5, -1.5, -35.5], [34.0, 17.0, 35.0]],
    build: post_office,
};

/// The street grid's bearings: across the numbered streets and up them.
pub(super) const EAST: f64 = 59.3;
pub(super) const SOUTH: f64 = 149.3;
pub(super) const WEST: f64 = 239.3;
pub(super) const NORTH: f64 = 329.3;

/// The point `u` m east and `v` m north along the street grid.
pub(super) fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(EAST) * u + dir(NORTH) * v;
    [p.x, p.y]
}

/// The rectangle between two `u` and two `v`.
pub(super) fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    rect(middle, [u1 - u0, v1 - v0], EAST)
}

/// An outline in `[u, v]` of the street grid, on the ground.
pub(super) fn plan(outline: &[[f64; 2]]) -> Vec<[f64; 2]> {
    outline.iter().map(|&[u, v]| at(u, v)).collect()
}

/// The point `along` m to the right of `c`, seen from in front of a wall
/// facing `facing`.
pub(super) fn across(c: [f64; 2], facing: f64, along: f64) -> [f64; 2] {
    let p = dir(facing - 90.0) * along;
    [c[0] + p.x, c[1] + p.y]
}

/// A flat shape standing `proud` m out of a wall facing `facing` at `c`.
pub(super) fn relief(
    s: &mut Shapes,
    outline: &[[f64; 2]],
    c: [f64; 2],
    facing: f64,
    proud: f64,
    finish: Finish,
) {
    s.upright(outline, [c[0], 0.0, c[1]], facing, 2.0 * proud, finish);
}

/// A flat shape lying `out` m in front of a wall facing `facing` at `c`.
pub(super) fn lay(
    s: &mut Shapes,
    outline: &[[f64; 2]],
    c: [f64; 2],
    facing: f64,
    out: f64,
    finish: Finish,
) {
    let p = dir(facing) * out;
    s.pane(outline, [c[0] + p.x, 0.0, c[1] + p.y], facing, finish);
}

/// An upright rectangle `width` m across from `sill` to `head` m up.
pub(super) fn oblong(width: f64, [sill, head]: [f64; 2]) -> Vec<[f64; 2]> {
    rect([0.0, (sill + head) / 2.0], [width, head - sill], 90.0)
}

/// The point `c` of the plan `y` m up.
pub(super) fn up(c: [f64; 2], y: f64) -> [f64; 3] {
    [c[0], y, c[1]]
}

/// Buff terra cotta in blocks, its moldings, and the glazed colors on them.
const BLOCKS: Finish = Finish::Panels {
    rgb: 0xDAC4A4,
    size: [1.1, 0.55],
    joint: 0.03,
    tone: 0.16,
};
const MOLDING: Finish = Finish::Paint(0xCFB18E, 0.7, 0.0);
const GLAZE: Finish = Finish::Paint(0x86A093, 0.5, 0.0);
const SHIELD: Finish = Finish::Paint(0xC78A5C, 0.5, 0.0);
const TILE: Finish = Finish::Tile(0x8E4735);
/// The green gutter under the tiles, and the lanterns by the doors.
const COPPER: Finish = Finish::Paint(0x34554A, 0.6, 0.2);
const GRANITE: Finish = Finish::Paint(0xC9C7C1, 0.8, 0.0);
const BRONZE: Finish = Finish::Paint(0x3A2A20, 0.5, 0.3);
/// The workroom between the wings.
const CREAM: Finish = Finish::Stucco(0xE3D3A9);
const SASHES: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x4A565C,
    floor: 5.3,
    ground: 5.3,
};
const MULLION: Finish = Finish::Ink {
    rgb: 0xCFCBC0,
    under: 0x4A565C,
    rough: 0.7,
    metal: 0.0,
};
const INCISED: Finish = Finish::Ink {
    rgb: 0x8A6442,
    under: 0xDAC4A4,
    rough: 0.8,
    metal: 0.0,
};

/// Where the wings' roofs and the corner pavilions' begin.
const EAVE: f64 = 10.4;
const HIGH: f64 = 13.3;
/// The middle of each pavilion along 1st Street.
const PAVILIONS: [f64; 2] = [-18.6, 20.4];

fn post_office(kit: &mut Kit) {
    let b = &mut kit.body;
    let workroom = block([-23.3, 12.0], [-15.6, 17.4]);
    b.extrude(&workroom, 0.0, 7.0, CREAM, Finish::Deck(0));
    b.hipped(at(-17.6, 0.9), [33.0, 11.4], NORTH, [7.0, 9.0], CREAM, TILE);
    // The wings and the front between the pavilions, then the pavilions.
    let tall = [EAVE, 13.0];
    let (south, north) = ([SOUTH, EAST, WEST], [NORTH, EAST, WEST]);
    storeys(kit, [-19.7, 16.7], [-26.4, -15.4], tall, &south);
    storeys(kit, [-19.7, 16.7], [17.2, 28.1], tall, &north);
    storeys(kit, [10.9, 21.7], [-15.3, 17.2], tall, &[EAST]);
    let all = [EAST, SOUTH, WEST, NORTH];
    for v in PAVILIONS {
        let side = [v - 4.25, v + 4.25];
        storeys(kit, [11.3, 22.7], side, [HIGH, 16.2], &all);
        portal(kit, v);
    }
    porch(kit);
    // The boiler's chimney.
    let b = &mut kit.body;
    b.extrude(
        &block([-8.5, -6.0], [24.0, 26.0]),
        10.0,
        14.0,
        BLOCKS,
        COPPER,
    );

    // Seven bays to a wing, three across its end, five along the front.
    let row = |c: [f64; 2], facing: f64, count: i32, pitch: f64| {
        (0..count).map(move |k| {
            let along = pitch * (f64::from(k) - f64::from(count - 1) / 2.0);
            (across(c, facing, along), facing)
        })
    };
    let f = &mut kit.fine;
    let south = row(at(-1.2, -26.4), SOUTH, 7, 5.1);
    let north = row(at(-1.2, 28.1), NORTH, 7, 5.1);
    let ends = row(at(-19.7, -20.9), WEST, 3, 3.4).chain(row(at(-19.7, 22.7), WEST, 3, 3.4));
    for (k, (c, facing)) in south.chain(north).chain(ends).enumerate() {
        window(f, c, facing, 1.6, [7.25, 9.4]);
        // The porch stands before the last bay of the south wing.
        if k != 6 {
            window(f, c, facing, 1.9, [1.75, 4.5]);
            relief(f, &oblong(2.9, [5.05, 5.3]), c, facing, 0.35, MOLDING);
        }
    }
    let front = at(21.7, 0.95);
    for (c, facing) in row(front, EAST, 5, 5.0) {
        window(f, c, facing, 1.6, [7.25, 9.4]);
        window(f, c, facing, 1.9, [1.75, 4.5]);
        relief(f, &oblong(2.9, [5.0, 5.2]), c, facing, 0.35, MOLDING);
        let crest = [
            [1.0, 5.15],
            [0.4, 5.75],
            [0.0, 6.1],
            [-0.4, 5.75],
            [-1.0, 5.15],
        ];
        relief(f, &crest, c, facing, 0.15, MOLDING);
        lay(f, &circle([0.0, 5.62], 0.24, 8), c, facing, 0.17, SHIELD);
    }
    let [x, z] = at(21.73, 0.95);
    let text = "UNITED STATES POST OFFICE";
    f.weighted_letters([x, 6.42, z], EAST, text, 0.48, 0.14, INCISED);
    // The pavilions' outer sides: a window under a cartouche.
    for (v, facing) in [(-22.85, SOUTH), (24.65, NORTH)] {
        let c = at(19.7, v);
        window(f, c, facing, 1.7, [7.2, 9.2]);
        window(f, c, facing, 1.9, [1.75, 4.5]);
        relief(f, &circle([0.0, 11.6], 0.62, 10), c, facing, 0.15, MOLDING);
        lay(f, &circle([0.0, 11.6], 0.36, 10), c, facing, 0.17, SHIELD);
    }

    kit.solid(&workroom);
    kit.solid(&block([-19.7, 16.7], [-26.4, -15.4]));
    kit.solid(&block([-19.7, 16.7], [17.2, 28.1]));
    kit.solid(&block([10.9, 22.7], [-22.85, 24.65]));
    kit.solid(&block([10.3, 16.0], [-27.8, -26.2]));
}

/// Terra cotta walls with their base and string courses, under a hipped roof
/// and a cornice with brackets on the `sides` that show.
fn storeys(kit: &mut Kit, u: [f64; 2], v: [f64; 2], [eave, ridge]: [f64; 2], sides: &[f64]) {
    let out = |by: f64| block([u[0] - by, u[1] + by], [v[0] - by, v[1] + by]);
    let b = &mut kit.body;
    b.extrude(&out(0.0), 0.0, eave, BLOCKS, MOLDING);
    b.extrude(&out(0.12), 0.0, 1.0, MOLDING, MOLDING);
    let mut courses = vec![
        (6.2, 6.34, 0.1),
        (6.96, 7.1, 0.12),
        (eave - 0.95, eave - 0.8, 0.12),
    ];
    if eave > EAVE {
        courses = vec![(EAVE - 0.3, EAVE, 0.14), (eave - 0.95, eave - 0.8, 0.12)];
    }
    for (from, to, by) in courses {
        b.extrude(&out(by), from, to, MOLDING, MOLDING);
    }
    b.extrude(&out(0.62), eave - 0.3, eave - 0.02, MOLDING, MOLDING);
    b.extrude(&out(0.8), eave - 0.05, eave + 0.12, COPPER, COPPER);
    let [length, width] = [u[1] - u[0], v[1] - v[0]];
    let c = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    let (size, bearing) = if length > width {
        ([length + 1.5, width + 1.5], EAST)
    } else {
        ([width + 1.5, length + 1.5], NORTH)
    };
    b.roof(c, size, bearing, [eave + 0.1, ridge], true, [TILE, TILE]);
    for &facing in sides {
        let (half, width) = if facing == EAST || facing == WEST {
            (length / 2.0, width)
        } else {
            (width / 2.0, length)
        };
        let p = dir(facing) * half;
        let wall = [c[0] + p.x, c[1] + p.y];
        let count = (width / 1.3).round();
        for k in 0..count as i32 {
            let along = width * ((f64::from(k) + 0.5) / count - 0.5);
            let foot = across(wall, facing, along);
            let bracket = oblong(0.34, [eave - 0.72, eave - 0.28]);
            relief(&mut kit.fine, &bracket, foot, facing, 0.5, MOLDING);
        }
    }
}

/// A steel window with its glazing bars, in a molded frame.
fn window(f: &mut Shapes, c: [f64; 2], facing: f64, width: f64, [sill, head]: [f64; 2]) {
    let frame = oblong(width + 0.8, [sill - 0.12, head + 0.4]);
    relief(f, &frame, c, facing, 0.1, MOLDING);
    lay(f, &oblong(width, [sill, head]), c, facing, 0.12, SASHES);
    let (half, tall) = (width / 2.0, head - sill);
    let out = dir(facing) * 0.14;
    let foot = [c[0] + out.x, sill, c[1] + out.y];
    let bars = [
        [[0.0, 0.0], [0.0, tall]],
        [[-half, 0.2 * tall], [half, 0.2 * tall]],
        [[-half, 0.75 * tall], [half, 0.75 * tall]],
    ];
    f.strokes(foot, facing, &bars, 0.08, MULLION);
}

/// A pavilion's door to 1st Street: an arch between two columns, urns on
/// their entablature, and over it a window with a shield on top.
fn portal(kit: &mut Kit, v: f64) {
    const FLOOR: f64 = 1.1;
    let c = at(22.7, v);
    let b = &mut kit.body;
    let landing = block([22.6, 24.0], [v - 2.9, v + 2.9]);
    b.extrude(&landing, 0.0, FLOOR, GRANITE, GRANITE);
    b.flight(at(24.0, v), EAST, 4.0, [FLOOR, 0.36], 6, GRANITE);
    let f = &mut kit.fine;
    relief(f, &oblong(5.0, [FLOOR, 5.8]), c, EAST, 0.16, MOLDING);
    relief(f, &arch(3.1, [FLOOR, 3.7], 1.55), c, EAST, 0.24, BLOCKS);
    lay(f, &arch(2.3, [FLOOR, 3.7], 1.15), c, EAST, 0.26, BRONZE);
    f.door_drawn([c[0], FLOOR, c[1]], EAST, 2.3);
    relief(f, &oblong(5.0, [5.7, 6.7]), c, EAST, 0.4, MOLDING);
    relief(f, &oblong(5.4, [6.65, 6.9]), c, EAST, 0.6, MOLDING);
    lay(f, &circle([0.0, 6.2], 0.4, 10), c, EAST, 0.42, SHIELD);
    for along in [-2.05, 2.05] {
        let [x, z] = across(at(23.25, v), EAST, along);
        let post = |size: f64| rect([x, z], [size, size], EAST);
        f.extrude(&post(0.9), FLOOR - 0.05, 1.8, MOLDING, MOLDING);
        f.extrude(&circle([x, z], 0.33, 10), 1.75, 5.5, MOLDING, MOLDING);
        f.extrude(&post(0.85), 5.45, 6.7, MOLDING, MOLDING);
        f.extrude(&post(1.15), 6.65, 6.95, MOLDING, MOLDING);
        urn(f, [x, z], 6.9);
        let lantern = across(c, EAST, 1.6 * along);
        relief(f, &oblong(0.36, [3.0, 3.9]), lantern, EAST, 0.36, COPPER);
    }
    relief(f, &oblong(2.9, [6.9, 10.0]), c, EAST, 0.16, MOLDING);
    window(f, across(at(22.84, v), EAST, 0.0), EAST, 1.5, [7.2, 9.2]);
    relief(f, &oblong(3.2, [9.9, 10.2]), c, EAST, 0.42, MOLDING);
    relief(f, &arch(2.0, [10.1, 11.4], 0.5), c, EAST, 0.2, MOLDING);
    lay(f, &circle([0.0, 10.95], 0.5, 10), c, EAST, 0.22, SHIELD);
}

fn urn(f: &mut Shapes, c: [f64; 2], foot: f64) {
    let shape = [
        [0.2, foot],
        [0.32, foot + 0.5],
        [0.12, foot + 0.85],
        [0.0, foot + 1.15],
    ];
    f.turned(c, &shape, 6, EAST, MOLDING);
}

/// The porch on St. John Street, with a colored frieze round its top.
fn porch(kit: &mut Kit) {
    let (u, front) = (13.15, -27.8);
    let out = |by: f64| block([10.3 - by, 16.0 + by], [front - by, -26.2]);
    let b = &mut kit.body;
    b.extrude(&out(0.0), 0.0, 7.45, BLOCKS, MOLDING);
    b.extrude(&out(0.12), 0.0, 1.0, GRANITE, GRANITE);
    b.extrude(&out(0.08), 6.2, 7.0, GLAZE, MOLDING);
    b.extrude(&out(0.16), 6.1, 6.25, MOLDING, MOLDING);
    b.extrude(&out(0.2), 6.95, 7.15, MOLDING, MOLDING);
    b.flight(at(u, front - 0.1), SOUTH, 3.4, [0.7, 0.36], 4, GRANITE);
    let c = at(u, front);
    let f = &mut kit.fine;
    lay(f, &oblong(1.6, [6.4, 6.85]), c, SOUTH, 0.1, SHIELD);
    relief(f, &oblong(2.9, [0.7, 4.7]), c, SOUTH, 0.18, MOLDING);
    relief(f, &oblong(3.3, [4.4, 4.7]), c, SOUTH, 0.4, GLAZE);
    lay(f, &oblong(1.8, [0.7, 3.9]), c, SOUTH, 0.2, BRONZE);
    f.door_drawn([c[0], 0.7, c[1]], SOUTH, 1.8);
    lay(f, &oblong(1.0, [4.7, 5.9]), c, SOUTH, 0.05, SASHES);
    for along in [-1.35, 1.35] {
        urn(f, across(at(u, front - 0.2), SOUTH, along), 4.65);
        let lantern = across(c, SOUTH, 1.6 * along);
        relief(f, &oblong(0.36, [2.6, 3.5]), lantern, SOUTH, 0.36, COPPER);
    }
}
