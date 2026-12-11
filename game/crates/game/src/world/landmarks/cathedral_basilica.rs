//! The Cathedral Basilica of St. Joseph (Bryan J. Clinch, 1877; portico
//! 1884, dome 1885), at Market and San Fernando Streets: a Greek cross of
//! white rusticated walls under low gabled roofs, with a ribbed dome on a
//! drum over the crossing and small domed turrets in the corners of the
//! cross. Its front to Market Street is a portico of four giant Corinthian
//! columns under a pediment, between two bell towers whose round belfries
//! carry ribbed domes.
//!
//! Sources: the outline is OpenStreetMap's way 39018560 (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter. The National Register
//! nomination (1977) gives the Greek cross, the four giant Corinthian
//! columns, the major dome over the crossing, the four minor domes over the
//! shrines and the bell towers on the west front, and says the domes'
//! copper was "aluminized" to silver. Heights are by eye from photographs
//! on Wikimedia Commons, scaled by the portico's width in the outline: the
//! cornice at 17 m, the pediment at 22 m and the towers' domes at 37 m.

use super::kit::{arc, arch_curve, bearing, circle, dir, inset, rect, Dome, Finish, Kit, Shapes};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

pub const CATHEDRAL: Landmark = Landmark {
    name: "Cathedral Basilica of Saint Joseph",
    // The middle of the crossing, under the dome.
    at: (37.334110, -121.890407),
    replaces: &[Replace::Named("Cathedral Basilica of Saint Joseph")],
    bounds: [[-36.0, -1.5, -28.0], [26.0, 43.0, 31.0]],
    build,
};

/// The rusticated walls, which the shader's white lap siding stands for.
const WALL: Finish = Finish::Wall(Kind::House, 2);
/// White paint on cornices, columns, gables and turrets.
const WHITE: Finish = Finish::Paint(0xF2F0E8, 0.7, 0.0);
/// The dark course of dentils under each cornice.
const DENTILS: Finish = Finish::Paint(0x46484C, 0.8, 0.0);
/// The domes' silvered metal, between white ribs.
const METAL: Finish = Finish::Paint(0x40434A, 0.55, 0.2);
/// The arms' low metal roofs.
const ROOF: Finish = Finish::Paint(0x8C8F92, 0.6, 0.3);
/// Stained glass, dark from outside.
const GLASS: Finish = Finish::Paint(0x1E2024, 1.0, 0.0);
/// The front doors' dark wood.
const DOORS: Finish = Finish::Paint(0x4E3424, 0.7, 0.0);
/// The shade inside the open belfries.
const SHADE: Finish = Finish::Paint(0x9C9E9E, 0.9, 0.0);
/// The cross on the pediment.
const BRONZE: Finish = Finish::Paint(0x5C4A38, 0.5, 0.6);
/// Gilt letters on the portico's frieze.
const GOLD: Finish = Finish::Paint(0xC9A247, 0.35, 0.7);

/// The bearing the front faces, across Market Street.
const FRONT: f64 = 238.9;
/// The top of the main cornice, which runs round walls, towers and portico.
const CORNICE: f64 = 17.3;
/// The ridges of the arms and the top of the pediment.
const RIDGE: f64 = 21.7;
/// Half the width of each arm of the cross.
const ARM: f64 = 9.8;
/// The roofs' eaves, a little into the cornice, and their half width.
const EAVE: f64 = CORNICE - 0.05;
const ROOF_HALF: f64 = ARM - 0.1;

/// The point `u` m toward the front and `v` m toward the north tower from
/// the middle of the crossing.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(FRONT) * u + dir(FRONT + 90.0) * v;
    [p.x, p.y]
}

/// A rectangle squared to the cross: its middle and [along, across] the
/// nave.
fn block(u: f64, v: f64, size: [f64; 2]) -> Vec<[f64; 2]> {
    rect(at(u, v), size, FRONT)
}

fn build(kit: &mut Kit) {
    arms(kit);
    dome(kit);
    portico(kit);
    openings(kit);
    for side in [-1.0, 1.0] {
        tower(kit, side);
        for end in [-1.0, 1.0] {
            turret(kit, at(9.35 * end, 9.35 * side));
        }
    }
    // The walls, the portico's floor and its top step; the columns stand
    // on the floor and the lowest step is a curb.
    kit.solid(&walls());
    kit.solid(&block(28.825, 0.0, [4.95, 2.0 * ARM]));
    kit.solid(&block(31.5, 0.0, [1.0, 18.4]));
}

/// The walls to the main cornice, the drum under the dome, and the arms'
/// roofs with a pediment at each end.
fn arms(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&walls(), 0.0, 16.9, WALL, WHITE);
    b.extrude(&inset(&OUTLINE, -0.2), 16.45, 16.8, DENTILS, DENTILS);
    b.extrude(&inset(&OUTLINE, -0.5), 16.75, CORNICE, WHITE, WHITE);
    b.cylinder([0.0, 0.0], 9.0, 0.0, 25.0, WALL, WHITE);

    // The nave runs from the choir to the portico's pediment, the
    // transepts from end to end; each roof stops 0.1 m inside its walls.
    let (rise, across, finish) = ([EAVE, RIDGE], 2.0 * ROOF_HALF, [ROOF, WHITE]);
    b.roof(at(5.075, 0.0), [52.25, across], FRONT, rise, false, finish);
    b.roof(
        [0.0, 0.0],
        [43.2, across],
        FRONT + 90.0,
        rise,
        false,
        finish,
    );
    for (u, v, facing) in [
        (31.2, 0.0, FRONT),
        (-21.05, 0.0, FRONT + 180.0),
        (0.0, 21.6, FRONT + 90.0),
        (0.0, -21.6, FRONT - 90.0),
    ] {
        pediment(b, [u, v], facing);
    }
}

/// The dark course under a pediment's raking cornice, and the tympanum
/// inside it, in front of a gable facing `facing` whose foot has its middle
/// at `u`, `v` of the cross.
fn pediment(shapes: &mut Shapes, [u, v]: [f64; 2], facing: f64) {
    let slope = ((RIDGE - EAVE) / ROOF_HALF).atan();
    let base = CORNICE + 0.01;
    for (k, (by, finish)) in [(0.35, DENTILS), (0.6, WHITE)].into_iter().enumerate() {
        let rise = RIDGE - by / slope.cos() - base;
        let half = rise / slope.tan();
        let c = DVec2::from(at(u, v)) + dir(facing) * (0.025 + 0.05 * k as f64);
        let triangle = [[-half, 0.0], [half, 0.0], [0.0, rise]];
        shapes.upright(&triangle, [c.x, base, c.y], facing, 0.05, finish);
    }
}

/// The dome over the crossing: a drum under a cornice, twelve white ribs
/// over the silvered metal, and a lantern with a cross.
fn dome(kit: &mut Kit) {
    const DOME: Dome = Dome {
        center: [0.0, 0.0],
        radius: 8.8,
        base: 25.65,
        rise: 8.6,
    };
    let b = &mut kit.body;
    b.cylinder([0.0, 0.0], 9.15, 24.55, 25.05, DENTILS, DENTILS);
    b.cylinder([0.0, 0.0], 9.4, 25.0, 25.7, WHITE, WHITE);
    b.dome(&DOME, METAL);
    b.cylinder([0.0, 0.0], 1.5, 34.0, 36.2, WHITE, WHITE);
    b.dome(
        &Dome {
            center: [0.0, 0.0],
            radius: 1.65,
            base: 36.15,
            rise: 0.9,
        },
        METAL,
    );
    b.cylinder([0.0, 0.0], 0.3, 36.9, 37.5, WHITE, WHITE);
    kit.fine.ribs(&DOME, 12, [0.45, 0.25], WHITE);
    cross(&mut kit.signature, [0.0, 0.0], 37.45, 2.0, WHITE);
}

/// The portico: a floor up three steps, four giant columns across the
/// front and one more at each side, the entablature with its lettered
/// frieze, and a cross on the pediment.
fn portico(kit: &mut Kit) {
    let b = &mut kit.body;
    let floor = block(28.825, 0.0, [4.95, 2.0 * ARM]);
    b.extrude(&floor, 0.0, 1.2, WHITE, WHITE);
    b.extrude(&block(31.5, 0.0, [1.0, 18.4]), 0.0, 0.8, WHITE, WHITE);
    b.extrude(&block(32.15, 0.0, [1.1, 18.0]), 0.0, 0.4, WHITE, WHITE);
    for [u, v] in COLUMNS {
        let c = at(u, v);
        b.extrude(&circle(c, 0.72, 10), 1.2, 13.1, WHITE, WHITE);
        b.extrude(&circle(c, 0.95, 8), 13.0, 14.0, WHITE, WHITE);
        b.extrude(&block(u, v, [1.8, 1.8]), 13.95, 14.4, WHITE, WHITE);
        kit.fine
            .extrude(&block(u, v, [1.75, 1.75]), 1.15, 1.5, WHITE, WHITE);
    }
    b.extrude(&floor, 14.35, 16.9, WHITE, WHITE);
    let [x, z] = at(31.33, 0.0);
    kit.fine.sign(
        [x, 15.35, z],
        FRONT,
        [17.6, 1.05, 0.06],
        "DEO OPTIMO MAXIMO IN HONOREM S. JOSEPHI",
        0.6,
        [WHITE, GOLD],
    );
    // The cross on its pedestal, seen from afar with the others.
    let apex = at(30.9, 0.0);
    let s = &mut kit.signature;
    s.extrude(&rect(apex, [0.9, 0.9], FRONT), 21.2, 22.4, WHITE, WHITE);
    cross(s, apex, 22.35, 2.3, BRONZE);
}

/// A bell tower, `side` 1 north and -1 south: rusticated up to the main
/// cornice with the walls, then a square stage under a second cornice, a
/// round belfry of eight columns, and a ribbed dome with a lantern and a
/// cross.
fn tower(kit: &mut Kit, side: f64) {
    let (u, v) = (23.35, 12.825 * side);
    let c = at(u, v);
    let dome = Dome {
        center: c,
        radius: 2.7,
        base: 33.15,
        rise: 3.8,
    };
    let b = &mut kit.body;
    b.extrude(&block(u, v, [6.0, 6.05]), 17.2, 21.7, WALL, WHITE);
    b.extrude(&block(u, v, [6.3, 6.35]), 21.35, 21.75, DENTILS, DENTILS);
    b.extrude(&block(u, v, [6.9, 6.95]), 21.7, 22.35, WHITE, WHITE);
    b.extrude(&block(u, v, [5.2, 5.2]), 22.3, 24.9, WHITE, WHITE);
    b.cylinder(c, 1.9, 24.8, 31.4, SHADE, SHADE);
    b.cylinder(c, 2.7, 31.3, 32.55, WHITE, WHITE);
    b.cylinder(c, 3.0, 32.5, 33.2, WHITE, WHITE);
    b.dome(&dome, METAL);
    b.cylinder(c, 0.55, 36.7, 38.0, WHITE, WHITE);
    b.cone(c, 0.5, 37.95, 0.75, 6, WHITE);
    let f = &mut kit.fine;
    let ring = arc(c, 2.35, [FRONT + 22.5, FRONT + 337.5], 7);
    for p in ring {
        f.extrude(&circle(p, 0.25, 6), 24.9, 31.3, WHITE, WHITE);
    }
    f.ribs(&dome, 8, [0.3, 0.15], WHITE);
    cross(&mut kit.signature, c, 38.6, 2.8, WHITE);
}

/// A small turret with a ribbed dome and a finial over a shrine in a
/// corner of the cross.
fn turret(kit: &mut Kit, c: [f64; 2]) {
    let dome = Dome {
        center: c,
        radius: 2.3,
        base: 22.85,
        rise: 2.6,
    };
    let b = &mut kit.body;
    b.cylinder(c, 2.3, 17.2, 22.4, WALL, WHITE);
    b.cylinder(c, 2.6, 22.35, 22.9, WHITE, WHITE);
    b.dome(&dome, METAL);
    let f = &mut kit.fine;
    f.ribs(&dome, 4, [0.25, 0.12], WHITE);
    f.cone(c, 0.3, 25.3, 1.6, 6, WHITE);
    // A window on each of the drum's two faces toward the outside of the
    // cross; its eight faces look 22.5 degrees off the compass points.
    let out = c[0].atan2(-c[1]).to_degrees();
    for turn in [-22.5, 22.5] {
        let facing = 22.5 + 45.0 * ((out + turn - 22.5) / 45.0).round();
        let middle = DVec2::from(c) + dir(facing) * 2.3 * 22.5f64.to_radians().cos();
        opening(f, middle.to_array(), facing, 0.9, [18.6, 21.8], GLASS);
    }
}

/// The tall arched windows and doors, dark against the white walls.
fn openings(kit: &mut Kit) {
    let f = &mut kit.fine;
    let walls = walls();
    let along = |edge: usize, ts: &[f64]| -> Vec<([f64; 2], f64)> {
        let (a, b) = (walls[edge], walls[(edge + 1) % walls.len()]);
        // The outline runs with its outside on the left of each edge.
        let facing = bearing(a, b) - 90.0;
        let (a, b) = (DVec2::from(a), DVec2::from(b));
        ts.iter()
            .map(|&t| (a.lerp(b, t).to_array(), facing))
            .collect()
    };
    // Fractions of the way along an edge: two on a transept's side, three
    // 5.2 m apart on its end, and on the front behind the portico three
    // doors 6.4 m apart with a round window over each side door.
    let sides = [0.27, 0.73];
    let ends = [0.232, 0.5, 0.768];
    let doors = [0.1735, 0.5, 0.8265];
    for (c, facing) in along(17, &doors) {
        opening(f, c, facing, 2.7, [1.2, 8.8], DOORS);
    }
    for ([x, z], facing) in along(17, &[doors[0], doors[2]]) {
        let c = DVec2::new(x, z) + dir(facing) * 0.04;
        let round = circle([0.0, 13.2], 1.3, 10);
        f.upright(&round, [c.x, 0.0, c.y], facing, 0.08, GLASS);
    }
    // Two windows up each face of the towers to the street and the side.
    for edge in [15, 16, 18, 19] {
        for (c, facing) in along(edge, &[0.5]) {
            for span in [[4.8, 8.6], [11.0, 14.0]] {
                opening(f, c, facing, 1.9, span, GLASS);
            }
        }
    }
    // The nave beside the towers, and the choir.
    for edge in [5, 7, 13, 21] {
        for (c, facing) in along(edge, &[0.5]) {
            opening(f, c, facing, 1.8, [6.0, 13.4], GLASS);
        }
    }
    for (edge, ts) in [
        (1, &sides[..]),
        (3, &sides[..]),
        (9, &sides[..]),
        (11, &sides[..]),
        (2, &ends[..]),
        (10, &ends[..]),
    ] {
        for (c, facing) in along(edge, ts) {
            opening(f, c, facing, 2.0, [5.5, 13.8], GLASS);
        }
    }
    // One up each face of the towers' stage above the cornice.
    for side in [-1.0, 1.0] {
        for (c, facing) in [
            (at(26.35, 12.825 * side), FRONT),
            (at(23.35, 15.85 * side), FRONT + 90.0 * side),
        ] {
            opening(f, c, facing, 1.0, [18.4, 20.9], GLASS);
        }
    }
}

/// A dark opening `width` m wide from `sill` to the top of its round arch,
/// its middle at `c` on a wall facing `facing`. The arch takes a piece for
/// about every 0.7 m round it, which keeps the openings in the budget.
fn opening(
    shapes: &mut Shapes,
    c: [f64; 2],
    facing: f64,
    width: f64,
    [sill, top]: [f64; 2],
    finish: Finish,
) {
    let half = width / 2.0;
    let steps = (width * 2.2).round().max(3.0) as usize;
    let mut outline = vec![[half, sill]];
    outline.extend(
        arch_curve(width, [top - half, half], steps)
            .into_iter()
            .rev(),
    );
    outline.push([-half, sill]);
    let c = DVec2::from(c) + dir(facing) * 0.04;
    shapes.upright(&outline, [c.x, 0.0, c.y], facing, 0.08, finish);
}

/// A cross `height` m tall standing at `c` on `base`, its arms across the
/// front.
fn cross(shapes: &mut Shapes, c: [f64; 2], base: f64, height: f64, finish: Finish) {
    let arms = base + 0.62 * height;
    shapes.extrude(
        &rect(c, [0.22, 0.22], FRONT),
        base,
        base + height,
        finish,
        finish,
    );
    shapes.extrude(
        &rect(c, [0.18, 0.5 * height], FRONT),
        arms,
        arms + 0.2,
        finish,
        finish,
    );
}

/// Way 39018560 in meters from the middle of the crossing: round from the
/// north side of the nave, the north transept, the choir, the south
/// transept, the south tower, the portico and the north tower.
const OUTLINE: [[f64; 2]; 24] = [
    [-15.5, -2.0],
    [-14.7, -5.4],
    [-19.5, -13.7],
    [-2.8, -23.6],
    [2.1, -15.5],
    [5.2, -14.6],
    [13.0, -19.4],
    [23.2, -2.6],
    [15.4, 2.1],
    [14.6, 5.5],
    [19.4, 13.5],
    [2.7, 23.6],
    [-2.1, 15.6],
    [-5.3, 14.7],
    [-10.0, 17.6],
    [-6.9, 22.7],
    [-14.3, 27.2],
    [-17.4, 22.1],
    [-21.6, 24.6],
    [-31.8, 7.9],
    [-27.6, 5.3],
    [-30.8, 0.1],
    [-23.4, -4.4],
    [-20.2, 0.8],
];

/// The outline without the portico's front corners, which are columns:
/// its edge 17 is the front behind them.
fn walls() -> Vec<[f64; 2]> {
    [&OUTLINE[..18], &OUTLINE[20..]].concat()
}

/// The portico's columns: four across the front, one behind each end.
const COLUMNS: [[f64; 2]; 6] = [
    [30.55, -8.88],
    [30.55, -2.96],
    [30.55, 2.96],
    [30.55, 8.88],
    [27.6, -8.88],
    [27.6, 8.88],
];
