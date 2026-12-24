//! The Mountain View Center for the Performing Arts at 500 Castro Street
//! (1991), across the plaza from City Hall and built with it: an octagon
//! under a shake dome, the wide gable of the hall behind it, and a sloping
//! arcade round the plaza to a square gate pavilion at the corner of Mercy
//! Street.
//!
//! Sources: the outline is OpenStreetMap's (way 148259760, © OpenStreetMap
//! contributors, ODbL). The heights, the roofs' slopes and the tower's tiers
//! are measured, to a quarter of a meter, in the public survey from the air
//! of 2020 (USGS 3DEP, Santa Clara County). The openings and colors are by
//! eye from photographs on Wikimedia Commons (category "Mountain View Center for the Performing Arts"), for shape and
//! color only.

use super::kit::{dir, inset, rect, Finish, Kit};
use super::mountain_view_parts::{
    octagon, open_foot, row, skirt, tier, up, weathervane, window, AXES, BRONZE, EAST, EAST_SIDE,
    GLASS, GRANITE, LOUVRE, MIDDLE, NORTH, NORTH_EAST, PINK, SHAKES, SOUTH, WEST,
};
use super::{Landmark, Replace};

pub const PERFORMING_ARTS: Landmark = Landmark {
    name: "Mountain View Center for the Performing Arts",
    // The middle of its dome.
    at: (37.389942, -122.082128),
    replaces: &[Replace::Named("Center For the Performing Arts")],
    bounds: [[-85.0, -3.5, -56.0], [46.0, 32.0, 24.0]],
    build: performing_arts,
};

/// The dome's courses of shakes.
const COURSES: Finish = Finish::Panels {
    rgb: 0x767C7A,
    size: [40.0, 0.42],
    joint: 0.09,
    tone: 0.45,
};
const BANNER: Finish = Finish::Paint(0x12665F, 0.8, 0.0);
const WHITE: Finish = Finish::Paint(0xF2F2EC, 0.8, 0.0);
const WATER: Finish = Finish::Paint(0x3D5C66, 0.2, 0.2);

/// The theater: the domed octagon on the plaza, the wide gable of the hall
/// with the stage house over it, the wing on the park, and the sloping
/// arcade round to the gate pavilion.
fn performing_arts(kit: &mut Kit) {
    const E: f64 = -2.2;
    const W: f64 = -39.7;
    const N: f64 = -34.7;
    const S: f64 = -5.7;
    const RIDGE: f64 = -14.8;
    let b = &mut kit.body;
    // The hall and the stage house: each two slopes that meet at one ridge.
    for ([w, e], [n, s], [north, top, south]) in [
        ([W, E], [N, S], [11.2, 18.5, 15.1]),
        ([W, -28.9], [N + 9.0, S], [16.6, 20.7, 17.3]),
    ] {
        let half = |v: [f64; 2]| AXES.block([w, e], v);
        b.sloped(&half([n, RIDGE]), 0.0, [north, top], SOUTH, PINK, SHAKES);
        b.sloped(&half([RIDGE, s]), 0.0, [south, top], NORTH, PINK, SHAKES);
        for (v, y) in [(n, north), (s, south)] {
            let out = e + 0.05;
            b.bar(
                up([out, v], y + 0.05),
                up([out, RIDGE], top + 0.05),
                0.4,
                SHAKES,
            );
        }
    }
    let end = AXES.block([-48.7, W], [N, S]);
    b.sloped(&end, 0.0, [10.6, 14.0], EAST, PINK, SHAKES);
    b.extrude(&AXES.plan(&WEST_WING), 0.0, 7.2, PINK, SHAKES);
    b.extrude(
        &AXES.block([-34.3, -27.5], [S, 6.5]),
        0.0,
        8.4,
        PINK,
        SHAKES,
    );
    // The wing on the park: a hip roof round three sides of an octagon.
    b.extrude(&AXES.plan(&PARK_WING), 0.0, 10.0, PINK, SHAKES);
    let [a, d, e, f, g, h] = PARK_WING;
    let [head, tail] = [[-17.9, S], [-17.9, 18.0]];
    for (plan, bearing) in [
        (vec![d, e, tail, head], WEST),
        (vec![e, f, tail], EAST + 221.0),
        (vec![f, g, tail], NORTH),
        (vec![g, h, tail], EAST - 47.0),
        (vec![h, a, head, tail], EAST),
    ] {
        b.sloped(
            &AXES.plan(&plan),
            9.9,
            [10.1, 13.5],
            bearing,
            SHAKES,
            SHAKES,
        );
    }
    for outline in [
        AXES.block([W, E], [N, S]),
        end,
        AXES.plan(&WEST_WING),
        AXES.plan(&PARK_WING),
    ] {
        kit.solid(&outline);
    }
    // The louvres and small windows high in the hall's gable, stepping down
    // with its slope.
    let gable = AXES.wall([E, N], [E, S]);
    for (v, y, louvres) in [(-12.5, 13.6, 2), (-17.4, 12.6, 1), (-22.0, 11.6, 0)] {
        for dv in [-0.75, 0.75] {
            let along = v + dv - N;
            window(kit, gable, along, y - 1.7, [1.1, 1.1]);
            if louvres == 2 {
                gable.pane(&mut kit.fine, along, y - 0.2, [1.2, 1.1], LOUVRE);
            }
        }
        if louvres > 0 {
            let y = if louvres == 2 { y + 1.3 } else { y - 0.2 };
            gable.pane(&mut kit.fine, v - N, y, [2.8, 1.1], LOUVRE);
        }
    }

    dome(kit);
    arcade(kit);
    pavilion(kit);
    let pool = AXES.at(16.3, -16.2);
    kit.body.cylinder(pool, 3.9, 0.0, 0.5, GRANITE, WATER);
    kit.body.ring(pool, [3.5, 4.1], 0.0, 0.62, GRANITE);
    kit.posts(&[pool], 4.1);
}

/// The octagon under the dome, with the theater's name.
fn dome(kit: &mut Kit) {
    const OUT: f64 = 8.9;
    open_foot(kit, OUT, [6.2, 7.9, 10.9], 12.0);
    let b = &mut kit.body;
    skirt(b, MIDDLE, [9.35, 6.2], [11.9, 13.2]);
    b.extrude(&AXES.plan(&octagon(MIDDLE, 6.3)), 12.6, 15.3, PINK, PINK);
    skirt(b, MIDDLE, [6.75, 4.2], [15.2, 16.6]);
    b.extrude(&AXES.plan(&octagon(MIDDLE, 4.35)), 16.0, 21.1, PINK, PINK);
    tier(b, MIDDLE, &[[4.75, 21.0], [4.75, 21.35]], BRONZE);
    let curve = [
        [4.6, 21.3],
        [4.5, 22.3],
        [4.05, 23.6],
        [3.2, 24.8],
        [2.0, 25.8],
        [0.75, 26.4],
        [0.6, 27.2],
        [0.0, 27.6],
    ];
    tier(b, MIDDLE, &curve, COURSES);
    for wall in AXES.walls(&octagon(MIDDLE, 6.3)) {
        row(kit, wall, 3, 13.75, [1.15, 1.0]);
    }
    for wall in AXES.walls(&octagon(MIDDLE, 4.35)) {
        window(kit, wall, wall.length() / 2.0, 17.5, [1.35, 2.9]);
    }
    let walls = AXES.walls(&octagon(MIDDLE, OUT));
    for (k, text) in [
        (EAST_SIDE, "CENTER FOR THE"),
        (NORTH_EAST, "PERFORMING ARTS"),
    ] {
        let wall = walls[k];
        let [x, z] = wall.at(wall.length() / 2.0, 0.06);
        kit.signature
            .weighted_letters([x, 6.75, z], wall.facing(), text, 0.56, 0.17, BRONZE);
    }
    weathervane(&mut kit.signature, 27.3);
}

/// The arcade: a roof falling from the hall's gable round the plaza to the
/// corner, on square columns, with the lobby's glass behind them.
fn arcade(kit: &mut Kit) {
    /// Where the roof's steep and shallow parts meet.
    const BEND: f64 = 8.3;
    const TALL: f64 = 5.2;
    const LOW: f64 = 3.5;
    let b = &mut kit.body;
    let [c0, c1, c2, c3, c4, c5, c6] = CURVE;
    let bend = [BEND, -24.2];
    let steep = [[-2.2, -34.4], [BEND, -34.4], bend, c2, c1, c0, [-2.2, -8.7]];
    let shallow = [[BEND, -34.4], [26.0, -34.4], c6, c5, c4, c3, bend];
    for (plan, from, heights) in [(&steep, TALL, [6.1, 10.0]), (&shallow, LOW, [5.0, 6.1])] {
        let plan = AXES.plan(plan);
        b.sloped(&plan, from, heights, WEST, PINK, SHAKES);
        let over = inset(&plan, -0.3);
        let rise = heights.map(|y| y + 0.2);
        b.slab(&over, rise, WEST, 0.25, SHAKES);
    }
    let glass = [
        [-2.2, -33.0],
        [BEND, -33.0],
        [BEND, -25.0],
        [3.0, -20.0],
        [2.7, -8.7],
    ];
    b.extrude(&AXES.plan(&glass), 0.0, TALL + 0.1, GLASS, PINK);
    let cafe = [[BEND, -33.0], [17.0, -33.0], [17.0, -31.4], [BEND, -26.8]];
    b.extrude(&AXES.plan(&cafe), 0.0, LOW + 0.1, GLASS, PINK);
    kit.solid(&AXES.plan(&glass));
    kit.solid(&AXES.plan(&cafe));

    let mut feet = Vec::new();
    for run in [&CURVE[..], &[[BEND, -34.0], [26.0, -34.0]]] {
        for k in 0..=(if run.len() > 2 { 8 } else { 4 }) {
            let n = if run.len() > 2 { 8.0 } else { 4.0 };
            feet.push(along(run, f64::from(k) / n));
        }
    }
    let b = &mut kit.body;
    for &p in &feet {
        let head = if p[0] < BEND - 0.1 { TALL } else { LOW };
        let square = |side: f64| rect(AXES.at(p[0], p[1]), [side, side], EAST);
        b.extrude(&square(0.95), 0.0, head + 0.1, PINK, PINK);
        b.extrude(&square(1.15), 0.0, 1.0, GRANITE, GRANITE);
    }
    kit.posts(&AXES.plan(&feet), 0.6);
}

/// The point `t` of the way along an open path in the axes.
fn along(path: &[[f64; 2]], t: f64) -> [f64; 2] {
    let length = |w: &[[f64; 2]]| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
    let mut left = path.windows(2).map(length).sum::<f64>() * t;
    for w in path.windows(2) {
        let d = length(w);
        if left <= d {
            let k = left / d;
            return [0, 1].map(|i| w[0][i] + (w[1][i] - w[0][i]) * k);
        }
        left -= d;
    }
    path[path.len() - 1]
}

/// The pavilion at the corner: four legs on granite under a shake pyramid,
/// turned to the crossing, with the theater's banner toward it, over broad
/// steps down to the pavement.
fn pavilion(kit: &mut Kit) {
    const AT: [f64; 2] = [28.1, -28.2];
    /// The way it looks: across the crossing.
    const OUT: f64 = EAST - 45.0;
    let middle = AXES.at(AT[0], AT[1]);
    let off = |ahead: f64, right: f64| {
        let d = dir(OUT) * ahead + dir(OUT + 90.0) * right;
        [middle[0] + d.x, middle[1] + d.y]
    };
    let b = &mut kit.body;
    for k in 0..5 {
        let by = f64::from(k);
        let step = rect(off(0.0, 0.0), [8.4 + 0.9 * by, 8.4 + 0.9 * by], OUT);
        b.extrude(&step, -2.0, 0.05 - 0.22 * by, GRANITE, GRANITE);
    }
    let mut feet = Vec::new();
    for (ahead, right) in [(1.8, 1.8), (1.8, -1.8), (-1.8, 1.8), (-1.8, -1.8)] {
        let foot = off(ahead, right);
        b.extrude(&rect(foot, [1.25, 1.25], OUT), 0.0, 5.3, PINK, PINK);
        b.extrude(&rect(foot, [1.45, 1.45], OUT), 0.0, 1.2, GRANITE, GRANITE);
        feet.push(foot);
    }
    kit.posts(&feet, 0.75);
    let b = &mut kit.body;
    b.extrude(&rect(middle, [4.85, 4.85], OUT), 5.2, 7.7, PINK, PINK);
    b.extrude(&rect(middle, [5.5, 5.5], OUT), 7.6, 7.9, BRONZE, SHAKES);
    b.turned(middle, &[[3.85, 7.85], [0.15, 10.1]], 4, OUT, SHAKES);
    let tip = |y: f64| [middle[0], y, middle[1]];
    kit.signature.bar(tip(10.0), tip(13.2), 0.14, BRONZE);

    let [x, z] = off(2.5, 0.0);
    let s = &mut kit.signature;
    s.extrude(&rect([x, z], [0.14, 3.1], OUT), 3.6, 6.6, BANNER, BANNER);
    let [x, z] = off(2.59, 0.0);
    for (k, line) in ["MOUNTAIN VIEW", "CENTER FOR THE", "PERFORMING", "ARTS"]
        .into_iter()
        .enumerate()
    {
        let y = 5.85 - 0.52 * k as f64;
        s.weighted_letters([x, y, z], OUT, line, 0.32, 0.15, WHITE);
    }
    let [x, z] = off(0.0, 2.5);
    s.extrude(
        &rect([x, z], [0.14, 1.6], OUT + 90.0),
        3.0,
        6.6,
        BANNER,
        BANNER,
    );
}

/// The columns' line along the plaza, from the octagon to the pavilion.
const CURVE: [[f64; 2]; 7] = [
    [4.7, -8.7],
    [4.5, -14.3],
    [4.9, -20.4],
    [10.2, -26.3],
    [16.6, -29.6],
    [23.8, -30.2],
    [26.0, -30.3],
];
const PARK_WING: [[f64; 2]; 6] = [
    [-27.5, -5.7],
    [-8.2, -5.7],
    [-8.2, 20.2],
    [-14.4, 27.3],
    [-20.7, 27.3],
    [-27.5, 20.0],
];
const WEST_WING: [[f64; 2]; 7] = [
    [-81.5, -15.2],
    [-71.8, -25.3],
    [-62.3, -16.0],
    [-48.2, -16.4],
    [-48.7, -5.7],
    [-56.3, -6.1],
    [-70.5, -6.0],
];
