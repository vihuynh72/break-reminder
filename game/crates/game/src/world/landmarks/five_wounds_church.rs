//! Five Wounds Portuguese National Church, on East Santa Clara Street
//! beside the Bayshore Freeway: a cream cross-shaped church with red
//! cornices, built in part of the timber of Portugal's pavilion at the 1915
//! world's fair in San Francisco. Two square towers with open arched
//! belfries stand at its front, each under a red dome that climbs in steps
//! to a gilt cross; between them a scrolled gable frames a tall arched
//! window over a porch of four columns. Red quatrefoils mark the towers.
//!
//! Sources: the outline is OpenStreetMap's way 355930836 (© OpenStreetMap
//! contributors, ODbL). Heights are measured from the USGS 3DEP lidar
//! survey of 2020 (public domain): the ridge at 17.5 m, the eaves at 14.9,
//! the aisles' roofs from 8.9 to 10, the belfries' cornice at 22.4, the
//! domes from 25.4 and the crosses' tops above 32 m. Wikipedia's article on
//! the church gives its history. The front's parts are by eye from
//! photographs on Wikimedia Commons, scaled by the front's width.

use super::kit::{arch, circle, dir, rect, Finish, Kit, Shapes};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const FIVE_WOUNDS_CHURCH: Landmark = Landmark {
    name: "Five Wounds Church",
    // The middle of the nave.
    at: (37.349562, -121.863829),
    replaces: &[Replace::Named(
        "Igreja Nacional Portuguesa das Cinco Chagas;Five Wounds Portuguese National Church",
    )],
    bounds: [[-23.0, -1.5, -29.0], [25.0, 35.0, 32.0]],
    build,
};

/// The cream walls and the lighter trim.
const WALL: Finish = Finish::Stucco(0xE6DECB);
const TRIM: Finish = Finish::Paint(0xEBE5D5, 0.8, 0.0);
/// The red of the cornices, the domes and the quatrefoils.
const RED: Finish = Finish::Paint(0xA8402E, 0.75, 0.0);
const ROOF: Finish = Finish::Paint(0x6E6A64, 0.9, 0.0);
/// Stained glass and louvres, dark from outside.
const GLASS: Finish = Finish::Paint(0x2B343E, 0.5, 0.0);
/// The bars of the front window, pale against its glass.
const LEAD: Finish = Finish::Ink {
    rgb: 0x9AA6AC,
    under: 0x2B343E,
    rough: 0.6,
    metal: 0.0,
};
const SHADE: Finish = Finish::Paint(0x3A322A, 0.9, 0.0);
const DOORS: Finish = Finish::Paint(0x2F2A29, 0.7, 0.2);
const STEPS: Finish = Finish::Paint(0x9C968C, 0.9, 0.0);
const GOLD: Finish = Finish::Paint(0xC9A247, 0.35, 0.7);

/// The bearing the front faces, across East Santa Clara Street.
const FRONT: f64 = 149.4;
/// The line of the front wall, and of the rear one.
const FACE: f64 = 23.2;
const REAR: f64 = -22.7;
/// Half the nave's width, and where the aisles' outer walls stand.
const NAVE: f64 = 5.65;
const AISLE: f64 = 9.5;
/// The transept: half its length across, and its two sides.
const ARM: f64 = 14.8;
const CROSSING: [f64; 2] = [-8.2, 3.0];
/// The church floor over the ground before it.
const FLOOR: f64 = 1.35;
/// The walls' top under the main cornice, and the cornice's top.
const EAVE: f64 = 14.5;
const CORNICE: f64 = 14.95;
/// The towers' middles, how far across and toward the front, and the
/// width of their shafts.
const TOWER: [f64; 2] = [7.0, 20.3];
const SHAFT: f64 = 6.0;

/// The point `u` m to the right, as one faces the front, and `v` m toward
/// it from the middle of the nave.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(FRONT - 90.0) * u + dir(FRONT) * v;
    [p.x, p.y]
}

fn block(u: [f64; 2], v: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    rect(middle, [(v[1] - v[0]).abs(), (u[1] - u[0]).abs()], FRONT)
}

fn build(kit: &mut Kit) {
    cross_arms(kit);
    aisles(kit);
    for side in [-1.0, 1.0] {
        tower(kit, side);
    }
    gable(kit);
    porch(kit);
    // The low sacristy behind the choir.
    let sacristy = block([-8.0, 8.0], [REAR - 2.6, REAR + 0.1]);
    kit.body
        .sloped(&sacristy, 0.0, [4.5, 5.7], FRONT, WALL, RED);
    kit.solid(&sacristy);
}

/// The nave and the transept across it, each `out` m larger than its walls.
/// The nave's front stays behind the towers' faces.
fn cross_plan(out: f64) -> [Vec<[f64; 2]>; 2] {
    let (n, a) = (NAVE + out, ARM + out);
    [
        block([-n, n], [REAR - out, FACE]),
        block([-a, a], [CROSSING[0] - out, CROSSING[1] + out]),
    ]
}

/// The nave and the transept to the main cornice under their two roofs,
/// with the clerestory's windows and the transept's.
fn cross_arms(kit: &mut Kit) {
    let b = &mut kit.body;
    for (out, from, to, walls, top) in [
        (0.0, 0.0, EAVE, WALL, TRIM),
        (0.12, 13.35, 13.55, RED, RED),
        (0.4, EAVE - 0.05, CORNICE, RED, RED),
    ] {
        for plan in cross_plan(out) {
            b.extrude(&plan, from, to, walls, top);
        }
    }
    let ridge = 17.5;
    let across = CROSSING[1] - CROSSING[0] + 0.6;
    for (middle, length, width, bearing) in [
        (
            at(0.0, (FACE + REAR - 0.3) / 2.0),
            FACE - REAR + 0.3,
            2.0 * NAVE + 0.6,
            FRONT,
        ),
        (
            at(0.0, (CROSSING[0] + CROSSING[1]) / 2.0),
            2.0 * ARM + 0.6,
            across,
            FRONT + 90.0,
        ),
    ] {
        let size = [length, width];
        b.roof(
            middle,
            size,
            bearing,
            [CORNICE - 0.05, ridge],
            false,
            [ROOF, TRIM],
        );
    }
    for plan in cross_plan(0.0) {
        kit.solid(&plan);
    }
    let f = &mut kit.fine;
    for side in [-1.0, 1.0] {
        let facing = FRONT - 90.0 * side;
        for v in [-20.6, -17.3, -14.0, -10.7, 5.0, 8.3, 11.6, 14.9] {
            window(f, [side * NAVE, v], facing, 0.95, [11.3, 12.8]);
        }
        let middle = (CROSSING[0] + CROSSING[1]) / 2.0;
        for (v, sill, top) in [(-3.4, 4.0, 9.0), (0.0, 4.0, 11.5), (3.4, 4.0, 9.0)] {
            window(f, [side * ARM, middle + v], facing, 1.7, [sill, top]);
        }
    }
}

/// The four lean-to aisles between the towers, the transept and the rear,
/// with their tall windows.
fn aisles(kit: &mut Kit) {
    for side in [-1.0, 1.0] {
        let (outward, inward) = (FRONT - 90.0 * side, FRONT + 90.0 * side);
        for (v, windows) in [
            ([REAR, CROSSING[0]], [-20.6, -17.3, -14.0, -10.7]),
            ([CROSSING[1], TOWER[1] - 2.9], [5.0, 8.3, 11.6, 14.9]),
        ] {
            let walls = block([side * (NAVE - 0.1), side * AISLE], v);
            kit.body
                .sloped(&walls, 0.0, [8.9, 10.0], inward, WALL, ROOF);
            kit.solid(&walls);
            let eave = block([side * (AISLE - 0.1), side * (AISLE + 0.3)], v);
            kit.body.extrude(&eave, 8.55, 8.95, RED, RED);
            for v in windows {
                window(&mut kit.fine, [side * AISLE, v], outward, 1.8, [2.7, 7.4]);
            }
        }
    }
}

/// A dark round-headed window `width` m wide from `sill` to `top` m up,
/// its middle at `u`, `v` of the church in a wall facing `facing`.
fn window(shapes: &mut Shapes, [u, v]: [f64; 2], facing: f64, width: f64, [sill, top]: [f64; 2]) {
    let c = DVec2::from(at(u, v)) + dir(facing) * 0.03;
    let outline = arch(width, [sill, top - width / 2.0], width / 2.0);
    shapes.pane(&outline, [c.x, 0.0, c.y], facing, GLASS);
}

/// A tower, `side` 1 on the right as one faces the front: a plain shaft
/// with quatrefoils, red cornices with the walls', an open belfry, a
/// square stage with urns, and the stepped red dome and its cross.
fn tower(kit: &mut Kit, side: f64) {
    let [u, v] = [TOWER[0] * side, TOWER[1]];
    let c = at(u, v);
    let square = |size: f64| rect(c, [size, size], FRONT);
    let shaft = square(SHAFT);
    kit.solid(&shaft);
    let b = &mut kit.body;
    b.extrude(&shaft, 0.0, EAVE, WALL, TRIM);
    for (size, from, to, finish) in [
        (SHAFT + 0.7, 13.2, 13.6, RED),
        (SHAFT + 1.1, EAVE - 0.02, 15.0, RED),
        (6.1, 20.85, 21.25, TRIM),
        (5.5, 21.2, 22.05, TRIM),
        (6.9, 22.0, 22.4, TRIM),
        (5.8, 22.35, 23.85, TRIM),
        (6.3, 23.8, 24.1, TRIM),
        (5.0, 24.05, 25.45, TRIM),
    ] {
        b.extrude(&square(size), from, to, finish, finish);
    }
    // The belfry: a wall with an arch in it on each side.
    let (wide, thick, tall) = (5.5, 0.8, 5.9);
    for (k, facing) in [FRONT, FRONT + 90.0, FRONT + 180.0, FRONT + 270.0]
        .into_iter()
        .enumerate()
    {
        // Two of the walls stand between the other two.
        let half = wide / 2.0 - if k % 2 == 0 { 0.0 } else { thick };
        let mut face = vec![[-half, 0.0]];
        face.extend(arch(2.4, [0.0, 3.6], 1.2).into_iter().rev());
        face.extend([[half, 0.0], [half, tall], [-half, tall]]);
        let p = DVec2::from(c) + dir(facing) * (wide - thick) / 2.0;
        kit.body
            .upright(&face, [p.x, 14.98, p.y], facing, thick, TRIM);
        let rail = rect(p.to_array(), [0.2, 2.5], facing);
        kit.fine.extrude(&rail, 14.95, 15.9, TRIM, TRIM);
        // The little arched gable at each foot of the dome.
        let g = DVec2::from(c) + dir(facing) * 2.3;
        let gable = arch(1.8, [25.4, 25.5], 0.9);
        kit.fine.upright(&gable, [g.x, 0.0, g.y], facing, 0.5, TRIM);
    }
    // Dark under the belfry's roof.
    kit.body.extrude(&square(4.2), 19.9, 20.9, SHADE, SHADE);
    dome(kit, c);
    for (a, b) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let urn = at(u + 2.65 * a, v + 2.65 * b);
        let f = &mut kit.fine;
        f.frustum(urn, [0.2, 0.48], [24.05, 25.3], 6, [TRIM, TRIM]);
        f.cone(urn, 0.5, 25.3, 0.45, 6, TRIM);
    }
    quatrefoils(kit, side);
}

/// The dome on a tower at `c`: a red bell flaring up into two more steps,
/// each over a white rim, to a gilt cross.
fn dome(kit: &mut Kit, c: [f64; 2]) {
    let b = &mut kit.body;
    let bell = [
        [2.4, 25.4],
        [2.55, 26.0],
        [2.3, 27.0],
        [1.55, 27.9],
        [1.0, 28.4],
        [0.8, 29.0],
    ];
    b.turned(c, &bell, 14, FRONT, RED);
    for (profile, finish) in [
        (vec![[0.8, 28.95], [1.15, 29.08], [1.15, 29.2]], TRIM),
        (vec![[0.95, 29.18], [0.5, 29.7], [0.42, 30.1]], RED),
        (vec![[0.42, 30.08], [0.7, 30.18], [0.7, 30.3]], TRIM),
        (vec![[0.55, 30.28], [0.25, 30.8], [0.2, 31.2]], RED),
    ] {
        b.turned(c, &profile, 8, FRONT, finish);
    }
    cross(&mut kit.signature, c, 31.1, 2.1);
}

/// A gilt cross `height` m tall standing at `c` on `base`, its arms
/// across the front.
fn cross(shapes: &mut Shapes, c: [f64; 2], base: f64, height: f64) {
    let arms = base + 0.66 * height;
    let post = rect(c, [0.18, 0.18], FRONT);
    shapes.extrude(&post, base, base + height, GOLD, GOLD);
    let beam = rect(c, [0.16, 0.55 * height], FRONT);
    shapes.extrude(&beam, arms, arms + 0.18, GOLD, GOLD);
}

/// Red quatrefoils with a dark pane, two up the front of a tower and two
/// up its outer side.
fn quatrefoils(kit: &mut Kit, side: f64) {
    // A lobed tip on each arm of a cross round a squarish ring.
    let quarter = [
        [1.8, 0.0],
        [1.6, 0.36],
        [1.35, 0.14],
        [1.1, 0.34],
        [0.95, 0.95],
        [0.34, 1.1],
        [0.14, 1.35],
        [0.36, 1.6],
    ];
    let mut leaf = Vec::new();
    for k in 0..4 {
        for &[a, b] in &quarter {
            leaf.push(match k {
                0 => [a, b],
                1 => [-b, a],
                2 => [-a, -b],
                _ => [b, -a],
            });
        }
    }
    let half = SHAFT / 2.0;
    for (u, v, facing) in [
        (TOWER[0], TOWER[1] + half, FRONT),
        (TOWER[0] + half, TOWER[1], FRONT - 90.0 * side),
    ] {
        let wall = DVec2::from(at(u * side, v));
        for y in [3.8, 11.1] {
            let on = |out: f64| {
                let p = wall + dir(facing) * out;
                [p.x, y, p.y]
            };
            let f = &mut kit.fine;
            f.upright(&leaf, on(0.04), facing, 0.12, RED);
            f.pane(&circle([0.0, 0.0], 0.75, 8), on(0.12), facing, TRIM);
            let pane = [[-0.42, -0.42], [0.42, -0.42], [0.42, 0.42], [-0.42, 0.42]];
            f.pane(&pane, on(0.14), facing, GLASS);
        }
    }
}

/// The scrolled gable between the towers with its red coping, the cross
/// on its peak and the tall arched window under it.
fn gable(kit: &mut Kit) {
    let on = |out: f64| {
        let [x, z] = at(0.0, FACE + out);
        [x, 0.0, z]
    };
    let half = [
        [5.2, 13.5],
        [4.5, 13.9],
        [4.0, 14.8],
        [4.35, 15.4],
        [4.0, 15.95],
        [0.0, 18.5],
    ];
    let mirrored = half.iter().rev().skip(1).map(|&[u, y]| [-u, y]);
    let line: Vec<[f64; 2]> = half.iter().copied().chain(mirrored).collect();
    // In front of the towers' cornices, which its scrolls overlap.
    kit.body.upright(&line, on(0.3), FRONT, 0.8, TRIM);
    // The coping, along the raking lines and down the scrolls.
    let coping: Vec<[[f64; 2]; 2]> = line
        .windows(2)
        .map(|w| [w[0], w[1]].map(|[u, y]| [u * 0.98, y - 0.16]))
        .collect();
    kit.fine.strokes(on(0.72), FRONT, &coping, 0.32, RED);
    for u in [-3.95, 3.95] {
        let [x, z] = at(u, FACE + 0.55);
        kit.fine.disc([x, 15.35, z], FRONT, 0.5, 0.5, RED);
    }
    // The cornice either side of the window, and its round red hood.
    for side in [-1.0, 1.0] {
        let run = block([side * 1.6, side * 5.2], [FACE, FACE + 0.6]);
        kit.body.extrude(&run, 13.2, 13.5, RED, RED);
    }
    let hood = arch(3.6, [12.9, 13.0], 1.8);
    kit.body.upright(&hood, on(0.45), FRONT, 0.8, RED);
    let surround = arch(3.1, [8.6, 13.0], 1.55);
    kit.body.upright(&surround, on(0.5), FRONT, 0.9, TRIM);
    let glass = arch(2.0, [9.1, 13.0], 1.0);
    kit.fine.pane(&glass, on(0.98), FRONT, GLASS);
    let mut bars = vec![[[-0.35, 9.1], [-0.35, 13.8]], [[0.35, 9.1], [0.35, 13.8]]];
    bars.extend([10.0, 10.9, 11.8, 12.7].map(|y| [[-1.0, y], [1.0, y]]));
    kit.fine.strokes(on(1.0), FRONT, &bars, 0.07, LEAD);
    let peak = at(0.0, FACE + 0.15);
    let foot = rect(peak, [0.8, 0.8], FRONT);
    kit.signature.extrude(&foot, 18.0, 19.4, TRIM, TRIM);
    cross(&mut kit.signature, peak, 19.35, 2.0);
}

/// The porch: five steps up to three doors between four columns set on the
/// front wall, under an entablature with a red cornice.
fn porch(kit: &mut Kit) {
    // The floor, then the steps down from it.
    let landing = block([-7.9, 7.9], [FACE, 26.3]);
    kit.body.extrude(&landing, 0.0, FLOOR, STEPS, STEPS);
    kit.solid(&landing);
    for k in 1..5 {
        let (v, y) = (26.3 + 0.48 * f64::from(k - 1), FLOOR - 0.27 * f64::from(k));
        let step = block([-6.9, 6.9], [v, v + 0.48]);
        kit.body.extrude(&step, 0.0, y, STEPS, STEPS);
        // Lower steps than this are a curb's height.
        if y > 0.5 {
            kit.solid(&step);
        }
    }
    let b = &mut kit.body;
    b.steps_foot(at(0.0, 26.3 + 4.0 * 0.48), FRONT, 8.0);
    for u in [-5.0, -1.9, 1.9, 5.0] {
        let column = circle(at(u, FACE + 0.75), 0.42, 8);
        b.extrude(&column, FLOOR - 0.05, 6.45, TRIM, TRIM);
    }
    let beam = block([-5.6, 5.6], [FACE, FACE + 1.3]);
    b.extrude(&beam, 6.4, 7.2, TRIM, TRIM);
    let cornice = block([-6.1, 6.1], [FACE, FACE + 1.7]);
    b.extrude(&cornice, 7.15, 7.45, RED, RED);
    let attic = block([-5.6, 5.6], [FACE, FACE + 0.75]);
    b.extrude(&attic, 7.4, 8.62, TRIM, TRIM);
    for (u, width, top) in [(-3.45, 1.6, 4.9), (0.0, 2.1, 5.3), (3.45, 1.6, 4.9)] {
        let frame = block(
            [u - width / 2.0 - 0.3, u + width / 2.0 + 0.3],
            [FACE, FACE + 0.12],
        );
        b.extrude(&frame, FLOOR - 0.02, top + 0.35, TRIM, TRIM);
        let leaves = block([u - width / 2.0, u + width / 2.0], [FACE, FACE + 0.2]);
        kit.fine.extrude(&leaves, FLOOR - 0.01, top, DOORS, DOORS);
    }
}
