//! San José Diridon Station, the Southern Pacific depot of 1935 (John H.
//! Christie) on Cahill Street: a three-storey waiting room of tapestry brick
//! under a low hipped roof of clay tile, its front opened by three tall round
//! arches under a pale frieze and cornice, with an entrance canopy carrying
//! the station's name; two-storey wings either side; the long one-storey
//! baggage wing south along the tracks; and the platform roofs behind.
//!
//! Sources: the outlines and storeys of the depot and its parts, the
//! entrance canopy and the platform roofs are OpenStreetMap's (ways
//! 42478846, 1010025969 to 1010025979, 496779544, 347809356, 347809359,
//! 347809369, 347809371, 347809372, 347809379 and 347809380; © OpenStreetMap
//! contributors, ODbL), squared to the line of the tracks and kept inside
//! the map's outline of the depot, which stops the car. Wikipedia's "San
//! Jose Diridon station" gives the 1935 date, the 40 by 80 ft waiting room 33
//! ft high between two-storey wings, the 390 ft length and the brick. The
//! heights of the cornices, arches and roofs and the colors are by eye from
//! photographs on Wikimedia Commons (category "San Jose Diridon station"),
//! for shape and color only.

use super::kit::{band, dir, rect, stations, Finish, Kit, Shapes};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const DIRIDON_STATION: Landmark = Landmark {
    name: "San Jose Diridon Station",
    // The middle of the waiting room.
    at: (37.329936, -121.902504),
    replaces: &[
        Replace::Named("San Jose Diridon Station"),
        // The platform roofs, which the map draws as solid blocks: along
        // track 1, then the two island platforms and the four beyond.
        Replace::Containing(37.329709, -121.902744),
        Replace::Containing(37.329934, -121.902966),
        Replace::Containing(37.329873, -121.903063),
        Replace::Containing(37.329426, -121.903421),
        Replace::Containing(37.329435, -121.903243),
        Replace::Containing(37.329980, -121.903463),
        Replace::Containing(37.329988, -121.903286),
    ],
    bounds: [[-92.0, -1.5, -54.0], [18.0, 14.0, 106.0]],
    build,
};

/// The bearing the depot's length runs, south down the tracks.
const AXIS: f64 = 176.4;

/// Tapestry brick with the wings' windows: two floors 3.45 m apart, sills
/// 0.6 m up. A ground floor under the ground keeps the shader from drawing
/// shopfronts.
const BRICK: Finish = Finish::Windows {
    kind: Kind::Mixed,
    look: 6,
    floor: 3.45,
    ground: -0.25,
};
/// The same brick without windows.
const BRICK_PLAIN: Finish = Finish::Wall(Kind::Mixed, 6);
/// The zigzag of brick in the frieze.
const BRICK_INK: Finish = Finish::Paint(0x8E5841, 0.9, 0.0);
const TILE: Finish = Finish::Roof(32);
const DECK: Finish = Finish::Deck(0);
/// The pale terracotta of the frieze, cornices and arch surrounds.
const TERRACOTTA: Finish = Finish::Paint(0xE6C6AC, 0.8, 0.0);
/// The light base course.
const BASE: Finish = Finish::Paint(0xDDD8CA, 0.85, 0.0);
/// The arched windows' amber panes between dark bars.
const PANES: Finish = Finish::Slats(0xC8A45C, 0.25, 0.2);
/// The dark green transom across the side arches.
const TRANSOM: Finish = Finish::Paint(0x2E4A4C, 0.5, 0.3);
/// The entrance doors in the middle arch.
const DOORS: Finish = Finish::Paint(0x2B2925, 0.4, 0.3);
/// The glazed tile panels in the frieze.
const PANEL: Finish = Finish::Paint(0x86A0AA, 0.4, 0.0);
const INK: Finish = Finish::Paint(0x3A3028, 0.7, 0.0);
/// Platform roof sheeting, and the red steel it stands on.
const SHEET: Finish = Finish::Paint(0xB9BBB5, 0.55, 0.4);
const STEEL: Finish = Finish::Paint(0x8A3D30, 0.6, 0.3);

/// The waiting room's walls: the arches' tops, the frieze's foot, the
/// cornice's foot and the eaves, in meters up.
const ARCH_TOP: f64 = 7.7;
const FRIEZE: f64 = 8.9;
const CORNICE: f64 = 10.2;
const EAVE: f64 = 10.7;
/// Its outline, in meters down the tracks and out toward Cahill Street.
const HALL_U: [f64; 2] = [-13.0, 13.1];
const HALL_V: [f64; 2] = [-6.4, 6.4];

fn build(kit: &mut Kit) {
    waiting_room(kit);
    // The wings either side, reaching a little into the waiting room.
    for u in [[-23.9, -12.7], [12.8, 24.1]] {
        hall(kit, u, [-6.0, 5.9], [7.3, 9.2], BRICK);
    }
    // One flat-roofed storey behind, on the platform side.
    let (u, v) = ([-18.2, 23.7], [-17.4, -6.0]);
    kit.body.extrude(&block(u, v), 0.0, 4.6, BRICK, DECK);
    let cornice = grown(u, v, 0.25);
    kit.body
        .extrude(&cornice, 4.15, 4.58, TERRACOTTA, TERRACOTTA);
    kit.fine.extrude(&grown(u, v, 0.06), 0.0, 0.5, BASE, BASE);
    // The baggage wing south along the tracks under one long roof, the
    // baggage room standing taller and a little proud in it, and a low
    // lean-to on its street side.
    hall(kit, [23.7, 95.7], [-17.85, -5.1], [5.0, 6.9], BRICK);
    hall(kit, [40.1, 55.4], [-18.0, -4.85], [5.6, 7.9], BRICK);
    kit.body.extrude(
        &block([59.2, 80.7], [-5.2, -3.0]),
        0.0,
        3.4,
        BRICK_PLAIN,
        DECK,
    );
    platforms(kit);
}

/// The waiting room: brick to a pale frieze with a zigzag of brick in it,
/// a cornice and a low hipped roof of tile, three round arches on the
/// street, and the entrance canopy under the middle one.
fn waiting_room(kit: &mut Kit) {
    let [u0, u1] = HALL_U;
    let [v0, v1] = HALL_V;
    let middle = (u0 + u1) / 2.0;
    kit.body.hipped(
        at(middle, 0.0),
        [u1 - u0, v1 - v0],
        AXIS,
        [EAVE, 13.2],
        BRICK_PLAIN,
        TILE,
    );
    kit.body.extrude(
        &grown(HALL_U, HALL_V, 0.05),
        FRIEZE,
        CORNICE,
        TERRACOTTA,
        TERRACOTTA,
    );
    kit.body.extrude(
        &grown(HALL_U, HALL_V, 0.45),
        CORNICE,
        EAVE - 0.02,
        TERRACOTTA,
        TERRACOTTA,
    );
    kit.fine
        .extrude(&grown(HALL_U, HALL_V, 0.06), 0.0, 0.5, BASE, BASE);

    // The zigzag along the foot of the frieze, on every face.
    let face = v1 + 0.05;
    let ends = [u0 - 0.05, u1 + 0.05];
    zigzag(&mut kit.fine, at(middle, face), AXIS - 90.0, u1 - u0);
    zigzag(&mut kit.fine, at(middle, -face), AXIS + 90.0, u1 - u0);
    zigzag(&mut kit.fine, at(ends[0], 0.0), AXIS + 180.0, v1 - v0);
    zigzag(&mut kit.fine, at(ends[1], 0.0), AXIS, v1 - v0);
    // The glazed panels either side of the middle of the frieze.
    for u in [middle - 4.1, middle + 4.1] {
        kit.fine.extrude(
            &block([u - 0.4, u + 0.4], [face, face + 0.1]),
            9.0,
            9.9,
            PANEL,
            PANEL,
        );
    }

    // The arches: amber panes between dark mullions in a pale surround, the
    // side ones crossed by a dark transom, the middle one over the doors.
    for (u, width, sill, panes) in [
        (middle - 8.0, 2.5, 0.6, 4),
        (middle, 3.3, 0.0, 5),
        (middle + 8.0, 2.5, 0.6, 4),
    ] {
        arch(
            &mut kit.fine,
            [u, v1],
            width + 0.44,
            [sill - 0.1, ARCH_TOP + 0.22],
            0.06,
            TERRACOTTA,
        );
        arch(&mut kit.body, [u, v1], width, [sill, ARCH_TOP], 0.1, PANES);
        let r = width / 2.0;
        for k in 1..panes {
            let x = width * (f64::from(k) / f64::from(panes) - 0.5);
            let head = ARCH_TOP - r + (r * r - x * x).sqrt();
            let mullion = block([u + x - 0.04, u + x + 0.04], [v1, v1 + 0.12]);
            kit.fine.extrude(&mullion, sill, head, TRANSOM, TRANSOM);
        }
        if sill > 0.0 {
            let half = width / 2.0;
            kit.fine.extrude(
                &block([u - half, u + half], [v1, v1 + 0.13]),
                3.3,
                3.8,
                TRANSOM,
                TRANSOM,
            );
        }
    }
    kit.body.extrude(
        &block([middle - 1.65, middle + 1.65], [v1, v1 + 0.14]),
        0.0,
        3.0,
        DOORS,
        DOORS,
    );

    // The canopy over the doors, its name on its front and posts on top.
    let (canopy_u, canopy_v) = ([-4.1, 4.5], [v1, 10.2]);
    kit.body
        .extrude(&block(canopy_u, canopy_v), 3.0, 3.5, TERRACOTTA, TERRACOTTA);
    let [x, z] = at((canopy_u[0] + canopy_u[1]) / 2.0, canopy_v[1] + 0.06);
    kit.fine.sign(
        [x, 2.95, z],
        AXIS - 90.0,
        [8.7, 0.6, 0.1],
        "SAN JOSE  DIRIDON  STATION",
        0.34,
        [TERRACOTTA, INK],
    );
    for u in [canopy_u[0] + 0.2, 0.2, canopy_u[1] - 0.2] {
        let post = at(u, canopy_v[1] - 0.2);
        kit.fine.extrude(
            &rect(post, [0.22, 0.22], AXIS),
            3.5,
            4.0,
            TERRACOTTA,
            TERRACOTTA,
        );
    }
}

/// A brick block from `u[0]` to `u[1]` and `v[0]` to `v[1]` under a hipped
/// tile roof with eaves and ridge at `roof` m, a pale cornice under the
/// eaves and a pale base course.
fn hall(kit: &mut Kit, u: [f64; 2], v: [f64; 2], roof: [f64; 2], walls: Finish) {
    let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    let size = [u[1] - u[0], v[1] - v[0]];
    kit.body.hipped(middle, size, AXIS, roof, walls, TILE);
    kit.body.extrude(
        &grown(u, v, 0.3),
        roof[0] - 0.55,
        roof[0] - 0.02,
        TERRACOTTA,
        TERRACOTTA,
    );
    kit.fine.extrude(&grown(u, v, 0.06), 0.0, 0.5, BASE, BASE);
}

/// The platform roofs from track 1 outward, each from the middle of one end
/// to the middle of the other: [u, v] there and there, its width and the
/// height of its top.
const ROOFS: [([f64; 4], f64, f64); 9] = [
    ([-49.6, -23.1, -0.6, -24.1], 4.6, 4.4),
    ([11.8, -23.1, 72.9, -23.3], 4.6, 4.4),
    ([85.3, -23.2, 98.2, -23.3], 4.6, 4.4),
    ([-50.75, -39.4, 99.1, -39.15], 6.3, 4.6),
    ([-50.75, -52.35, 99.2, -52.8], 6.7, 4.6),
    ([-39.3, -68.9, 19.6, -69.0], 5.5, 4.6),
    ([22.2, -69.65, 81.0, -69.8], 5.7, 4.6),
    ([23.0, -83.65, 72.5, -83.8], 5.5, 4.6),
    ([-39.1, -83.45, 19.9, -83.7], 5.6, 4.6),
];

/// Sheet roofs on a beam and a row of red steel posts down their middles.
fn platforms(kit: &mut Kit) {
    for ([ua, va, ub, vb], width, top) in ROOFS {
        let line = [at(ua, va), at(ub, vb)];
        kit.body
            .extrude(&band(&line, width), top - 0.25, top, SHEET, SHEET);
        kit.fine
            .extrude(&band(&line, 0.3), top - 0.6, top - 0.25, STEEL, STEEL);
        for post in stations(&line, 12.0) {
            kit.fine
                .extrude(&rect(post, [0.3, 0.3], AXIS), 0.0, top - 0.6, STEEL, STEEL);
        }
    }
}

/// A round-headed opening `width` m wide on the face `v` = `at[1]` (the
/// street side when positive, the tracks' when negative), centred `at[0]`
/// m along it, from `sill` to `top` m up and standing `out` m proud: upright
/// slices, each as tall as the arch over its middle.
fn arch(
    shapes: &mut Shapes,
    [u, face]: [f64; 2],
    width: f64,
    [sill, top]: [f64; 2],
    out: f64,
    finish: Finish,
) {
    // shortcut: a stair of slices stands in for the curve, as the kit has no
    // shape in an upright plane; a curved panel belongs in the kit.
    const SLICES: usize = 16;
    let r = width / 2.0;
    let w = width / SLICES as f64;
    for k in 0..SLICES {
        let x = -r + (k as f64 + 0.5) * w;
        let head = top - r + (r * r - x * x).sqrt();
        let front = face + out * face.signum();
        shapes.extrude(
            &block([u + x - w / 2.0, u + x + w / 2.0], [face, front]),
            sill,
            head,
            finish,
            finish,
        );
    }
}

/// A row of brick chevrons `length` m long across the foot of the frieze,
/// on the face through `middle` that looks toward `facing`.
fn zigzag(shapes: &mut Shapes, [x, z]: [f64; 2], facing: f64, length: f64) {
    // Each V is 0.89 letter heights wide with its neighbours' gaps.
    let count = (length / 0.49).round();
    let letter = length / (count * 0.89);
    let chevrons = "V".repeat(count as usize);
    // A sign of no height draws its letters alone, centred on its foot.
    shapes.sign(
        [x, FRIEZE + 0.3, z],
        facing,
        [length, 0.0, 0.0],
        &chevrons,
        letter,
        [BRICK_INK, BRICK_INK],
    );
}

/// A point `u` m down the tracks from the middle of the waiting room and
/// `v` m out toward Cahill Street.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(AXIS) * u + dir(AXIS - 90.0) * v;
    [p.x, p.y]
}

/// The outline from `u[0]` to `u[1]` down the tracks and `v[0]` to `v[1]`
/// out toward the street, in either order.
fn block(u: [f64; 2], v: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    rect(middle, [(u[1] - u[0]).abs(), (v[1] - v[0]).abs()], AXIS)
}

/// The outline of a block grown `by` m on every side.
fn grown(u: [f64; 2], v: [f64; 2], by: f64) -> Vec<[f64; 2]> {
    block([u[0] - by, u[1] + by], [v[0] - by, v[1] + by])
}
