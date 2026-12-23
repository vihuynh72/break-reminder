//! Mountain View City Hall at 500 Castro Street (1991): three floors of deep
//! square openings in salmon stucco under a wide gray gable, and on the
//! plaza at Mercy Street an octagonal tower under a lantern of four gables.
//!
//! Sources: the outline is OpenStreetMap's (way 148259753, © OpenStreetMap
//! contributors, ODbL). The heights, the roofs' slopes and the tower's tiers
//! are measured, to a quarter of a meter, in the public survey from the air
//! of 2020 (USGS 3DEP, Santa Clara County). The openings and colors are by
//! eye from photographs on Wikimedia Commons (category "Mountain View City Hall"), for shape and
//! color only.

use super::kit::{arch, dir, rect, Finish, Kit};
use super::mountain_view_parts::{
    octagon, open_foot, row, skirt, tier, up, weathervane, AXES, BRONZE, EAST, EAST_SIDE, LOUVRE,
    MIDDLE, NORTH, NORTH_EAST, OFFICES, PINK, SHAKES, SOUTH, TEAL, WEST,
};
use super::office_walls::{Wall, Walls};
use super::{Landmark, Replace};

pub const CITY_HALL: Landmark = Landmark {
    name: "Mountain View City Hall",
    // The middle of its tower, where the parts are measured from.
    at: (37.389710, -122.082033),
    replaces: &[Replace::Named("Mountain View Civic Center")],
    bounds: [[-75.0, -2.5, -22.0], [28.0, 39.0, 72.0]],
    build: city_hall,
};

/// The shallow panels round the arched windows.
const PANEL: Finish = Finish::Stucco(0xD29B88);

/// City Hall's bay on Castro Street.
const BAY: [f64; 2] = [24.0, 20.3];

/// An octagon's sides by the way they look from its middle.
const NORTH_SIDE: usize = 5;

/// City Hall: the tower on the plaza, and behind it along Castro Street
/// three floors of deep square openings under a wide gable with a skirt of
/// roof at its ends.
fn city_hall(kit: &mut Kit) {
    const E: f64 = 28.4;
    const W: f64 = -9.0;
    const N: f64 = -3.9;
    const S: f64 = 57.9;
    /// How far the end walls of the gable stand back.
    const BACK: f64 = 3.9;
    const EAVE: f64 = 13.4;
    const RIDGE: f64 = 20.6;
    let ridge = (E + W) / 2.0;
    let hall = AXES.block([W, E], [N, S]);
    let floors = Walls {
        from: 0.0,
        floors: 3,
        floor: 4.1,
        band: 1.0,
        cap: 1.0,
        bay: 4.2,
        pier: 0.9,
        recess: 0.8,
    };
    let b = &mut kit.body;
    floors.build(b, &hall, [PINK, OFFICES]);
    b.extrude(
        &AXES.block([W, E + 0.35], [N - 0.35, S + 0.35]),
        13.2,
        EAVE,
        BRONZE,
        SHAKES,
    );
    b.roof(
        AXES.at(ridge, (N + S) / 2.0),
        [S - N - 2.0 * BACK, E - W],
        SOUTH,
        [EAVE - 0.05, RIDGE],
        false,
        [SHAKES, PINK],
    );
    // The skirts at its ends, hipped into its slopes.
    let head = EAVE + BACK * (RIDGE - EAVE) / (E - ridge);
    for (edge, wall, toward) in [(N, N + BACK, SOUTH), (S, S - BACK, NORTH)] {
        let mut lean = |plan: &[[f64; 2]], bearing: f64| {
            b.sloped(
                &AXES.plan(plan),
                EAVE - 0.1,
                [EAVE, head],
                bearing,
                SHAKES,
                SHAKES,
            );
        };
        lean(
            &[[W + BACK, wall], [E - BACK, wall], [E, edge], [W, edge]],
            toward,
        );
        lean(&[[E, edge], [E, wall], [E - BACK, wall]], WEST);
        lean(&[[W, edge], [W, wall], [W + BACK, wall]], EAST);
        for (from, rise) in [(E, RIDGE - EAVE), (W, RIDGE - EAVE)] {
            b.bar(
                up([from, wall], EAVE + 0.1),
                up([ridge, wall], EAVE + rise + 0.1),
                0.35,
                BRONZE,
            );
        }
    }
    b.extrude(
        &AXES.block([ridge - 3.0, ridge + 3.0], [12.0, 47.0]),
        19.0,
        21.4,
        SHAKES,
        SHAKES,
    );
    // The louvre in the north gable, under its slope.
    let louvre = [[-9.6, 0.0], [-21.4, 0.0], [-9.6, 4.3]];
    kit.fine.upright(
        &louvre,
        up([0.0, N + BACK - 0.02], 15.2),
        NORTH,
        0.16,
        LOUVRE,
    );

    // The bay on Castro Street under its own eight-sided roof.
    castro_bay(kit);
    // The low wings on the library's side.
    let b = &mut kit.body;
    let apse = [
        [W, 15.0],
        [W, 27.6],
        [-14.5, 27.6],
        [-18.4, 24.0],
        [-18.2, 19.0],
        [-13.0, 15.0],
    ];
    b.extrude(&AXES.plan(&apse), 0.0, 13.3, PINK, SHAKES);
    b.extrude(
        &AXES.block([-13.8, 2.0], [19.0, 24.5]),
        13.0,
        18.1,
        PINK,
        SHAKES,
    );
    let wing = AXES.block([-46.5, W], [41.7, S]);
    b.extrude(&wing, 0.0, 4.9, PINK, SHAKES);
    b.extrude(
        &AXES.block([-43.0, -22.0], [44.0, 54.5]),
        4.0,
        8.2,
        PINK,
        SHAKES,
    );
    let ramp = AXES.block([-22.0, W], [44.0, 54.5]);
    b.sloped(&ramp, 4.0, [8.2, 13.3], EAST, PINK, SHAKES);
    let turret = |by: f64| AXES.block([-39.7 - by, -39.7 + by], [50.5 - by, 50.5 + by]);
    b.extrude(&turret(2.6), 4.0, 9.5, PINK, SHAKES);
    b.turned(
        AXES.at(-39.7, 50.5),
        &[[4.1, 9.4], [0.2, 11.2]],
        4,
        EAST,
        SHAKES,
    );
    for wall in AXES
        .walls(&[[-46.5, 41.7], [-14.5, 41.7]])
        .into_iter()
        .take(1)
    {
        row(kit, wall, 7, 1.2, [2.4, 2.4]);
    }
    for wall in AXES
        .walls(&[apse[2], apse[3], apse[4], apse[5]])
        .into_iter()
        .take(3)
    {
        for y in [1.4, 5.4, 9.4] {
            row(kit, wall, 2, y, [1.4, 2.2]);
        }
    }
    for outline in [&hall, &AXES.plan(&apse), &wing] {
        kit.solid(outline);
    }

    tower(kit);
}

/// The tower: its open foot with a stair climbing behind the glass, arched
/// windows, its name, a ring of small windows and the lantern.
fn tower(kit: &mut Kit) {
    const OUT: f64 = 9.2;
    open_foot(kit, OUT, [8.6, 9.3, 12.2], 21.1);
    let walls = AXES.walls(&octagon(MIDDLE, OUT));
    let middle = walls[0].length() / 2.0;
    for (k, &wall) in walls.iter().enumerate() {
        let panel = [4.9, 5.4];
        let [x, z] = wall.at(middle, 0.03);
        let sheet = [
            [-2.45, 0.0],
            [2.45, 0.0],
            [2.45, panel[1]],
            [-2.45, panel[1]],
        ];
        kit.fine.pane(&sheet, [x, 13.5, z], wall.facing(), PANEL);
        let offsets: &[f64] = if k % 2 == 0 { &[0.0] } else { &[-1.15, 1.15] };
        for &off in offsets {
            arched(kit, wall, middle + off, 14.3, [1.35, 2.9]);
        }
    }
    // The stair's wall runs down to the west round the plaza sides.
    for (k, [high, low]) in [(NORTH_EAST, [4.6, 2.7]), (NORTH_SIDE, [2.7, 0.8])] {
        let wall = walls[k];
        let [x, z] = wall.at(middle, -0.5);
        let run = [[-2.5, 0.0], [2.5, 0.0], [2.5, low], [-2.5, high]];
        kit.body
            .upright(&run, [x, 0.0, z], wall.facing(), 0.3, PINK);
        let [x, z] = wall.at(middle, -0.3);
        let rail = [0.35, 0.7, 1.05].map(|by| [[-2.4, high + by], [2.4, low + by]]);
        kit.fine
            .strokes([x, 0.0, z], wall.facing(), &rail, 0.09, TEAL);
    }
    let wall = walls[NORTH_EAST];
    let [x, z] = wall.at(middle, 0.06);
    kit.signature.weighted_letters(
        [x, 12.45, z],
        wall.facing(),
        "CITY HALL",
        0.85,
        0.16,
        BRONZE,
    );

    let b = &mut kit.body;
    skirt(b, MIDDLE, [9.65, 6.4], [21.0, 22.6]);
    b.extrude(&AXES.plan(&octagon(MIDDLE, 6.6)), 22.0, 24.5, PINK, PINK);
    skirt(b, MIDDLE, [7.0, 3.6], [24.4, 26.2]);
    // The lantern: a gable to each side through an eight-sided middle.
    b.extrude(&AXES.plan(&octagon(MIDDLE, 3.1)), 25.5, 30.8, PINK, SHAKES);
    tier(b, MIDDLE, &[[3.5, 30.7], [3.5, 30.95], [0.2, 33.6]], SHAKES);
    for bearing in [EAST, SOUTH] {
        b.extrude(
            &rect([0.0, 0.0], [8.0, 2.9], bearing),
            25.3,
            30.5,
            PINK,
            PINK,
        );
        b.roof(
            [0.0, 0.0],
            [8.4, 3.5],
            bearing,
            [30.4, 32.2],
            false,
            [SHAKES, PINK],
        );
    }
    for facing in [NORTH, EAST, SOUTH, WEST] {
        let d = dir(facing) * 4.02;
        let f = &mut kit.fine;
        let sheet = [[-0.85, 0.0], [0.85, 0.0], [0.85, 2.7], [-0.85, 2.7]];
        f.pane(&sheet, [d.x, 27.1, d.y], facing, OFFICES);
        let d = dir(facing) * 4.22;
        let vent = [[-0.8, 0.0], [0.8, 0.0], [0.0, 0.85]];
        f.pane(&vent, [d.x, 30.75, d.y], facing, LOUVRE);
        f.barge([d.x, 30.45, d.y], facing, [1.75, 1.8], 0.22, BRONZE);
    }
    for wall in AXES.walls(&octagon(MIDDLE, 6.6)) {
        row(kit, wall, 4, 23.1, [0.85, 0.95]);
    }
    weathervane(&mut kit.signature, 33.5);
}

/// An arched window from `y` m up, `width` m wide, its arch springing
/// `spring` m over its sill.
fn arched(kit: &mut Kit, wall: Wall, along: f64, y: f64, [width, spring]: [f64; 2]) {
    let facing = wall.facing();
    for (by, out, finish) in [(0.14, 0.06, BRONZE), (0.0, 0.09, OFFICES)] {
        let head = width / 2.0 + by;
        let outline = arch(2.0 * head, [-by, spring], head);
        let [x, z] = wall.at(along, out);
        kit.fine.pane(&outline, [x, y, z], facing, finish);
    }
    let [x, z] = wall.at(along, 0.11);
    let transom = [[[-width / 2.0, spring - 0.2], [width / 2.0, spring - 0.2]]];
    kit.fine.strokes([x, y, z], facing, &transom, 0.25, PINK);
}

/// City Hall's bay on Castro Street: half an octagon standing out of the
/// wall, taller than its eave.
fn castro_bay(kit: &mut Kit) {
    let b = &mut kit.body;
    let plan = octagon(BAY, 5.0);
    b.extrude(&AXES.plan(&plan), 0.0, 20.0, PINK, SHAKES);
    skirt(b, BAY, [5.4, 0.2], [19.9, 23.8]);
    kit.solid(&AXES.plan(&plan));
    let walls = AXES.walls(&plan);
    for k in [NORTH_EAST, EAST_SIDE, 0] {
        let wall = walls[k];
        for y in [1.2, 5.3, 9.4] {
            row(kit, wall, 2, y, [1.35, 2.7]);
        }
        arched(kit, wall, wall.length() / 2.0, 14.6, [1.6, 2.6]);
    }
}
