//! The Computer History Museum at 1401 North Shoreline Boulevard in
//! Mountain View, beside the freeway: a long white front that curves away
//! from the boulevard over a dark ground floor on round columns, a ribbon of
//! dark windows round it, and across the curve a tall white grid of fins
//! standing before a wall of pale glass. A roof light runs through the
//! building from end to end, and a red sign with its name stands on the lawn.
//!
//! Sources: the outline is OpenStreetMap's (way 31012132, © OpenStreetMap
//! contributors, ODbL); the curve of the front, the wings, the roofs' slopes
//! and every height are measured, to a quarter of a meter, in the public
//! survey from the air of 2020 (USGS 3DEP, Santa Clara County). The grid,
//! the windows and the colors are by eye from photographs on Wikimedia
//! Commons (category "Computer History Museum"), for shape and color only.
//! The sides away from the boulevard take the front's ribbon plainly.

use super::kit::{band, bearing, dir, inset, rect, stations, Finish, Kit, Room};
use super::trim::bands;
use super::{Landmark, Replace};

pub const COMPUTER_MUSEUM: Landmark = Landmark {
    name: "Computer History Museum",
    // In the hall behind the curved front.
    at: (37.414185, -122.077362),
    replaces: &[Replace::Named("Computer History Museum")],
    bounds: [[-36.0, -2.5, -82.0], [46.0, 16.5, 56.0]],
    build,
};

/// White metal panels in wide joints.
const WHITE: Finish = Finish::Panels {
    rgb: 0xE6E7E4,
    size: [3.0, 1.6],
    joint: 0.05,
    tone: 0.3,
};
const FRAME: Finish = Finish::Paint(0xEDEEEB, 0.5, 0.1);
const ROOF: Finish = Finish::Paint(0xD8D9D6, 0.9, 0.0);
const BRICK: Finish = Finish::Brick(0x713528);
const RED: Finish = Finish::Paint(0xC2302B, 0.6, 0.0);
const DRUM: Finish = Finish::Paint(0x4A4A9C, 0.6, 0.0);
/// The dark ribbon and the ground floor under the overhang.
const DARK: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x1B2126,
    floor: 5.0,
    ground: 3.0,
};
/// The pale glass behind the grid and round the court.
const PALE: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0xAFC3C6,
    floor: 5.0,
    ground: 4.0,
};

/// The ribbon of windows, the underside of the white floors over the
/// ground floor, and the height the glass behind the grid goes to.
const RIBBON: [f64; 2] = [5.4, 7.7];
const UNDER: f64 = 2.8;
const GLAZED: f64 = 11.2;

/// The white floors toward the boulevard, clockwise from their north-west
/// corner: the straight west wall, and from (-24.3, 18) the curve.
const FRONT: [[f64; 2]; 13] = [
    [-24.4, -32.3],
    [-15.0, -36.5],
    [-2.5, -42.5],
    [2.7, -43.3],
    [13.0, 49.0],
    [13.4, 52.0],
    [7.4, 50.0],
    [-0.5, 45.9],
    [-6.6, 40.7],
    [-13.7, 32.9],
    [-17.9, 26.3],
    [-21.4, 18.0],
    [-24.1, 6.0],
];
/// The grid's line, a meter and more out from the curve.
const GRID: [[f64; 2]; 7] = [
    [-22.7, 16.6],
    [-19.4, 26.7],
    [-14.9, 33.9],
    [-7.6, 42.0],
    [-1.2, 47.3],
    [6.8, 51.5],
    [13.2, 53.6],
];

fn build(kit: &mut Kit) {
    let b = &mut kit.body;
    // The front: set back on the ground, its roof rising to the south.
    let ground = inset(&FRONT, 2.0);
    b.extrude(&ground, 0.0, UNDER + 0.1, DARK, ROOF);
    b.sloped(&FRONT, UNDER, [9.1, 12.4], 180.0, WHITE, ROOF);
    bands(b, &FRONT, RIBBON, 0.12, 0.4, DARK);
    let foot = stations(&[&FRONT[4..], &FRONT[..1]].concat(), 7.0);
    let middle = [-4.0, 5.0];
    let feet: Vec<[f64; 2]> = foot.iter().map(|&p| toward(p, middle, 0.9)).collect();
    b.columns(&feet, 0.6, 0.0, UNDER + 0.05, FRAME);

    let mut solid = vec![ground];
    // The two wings behind, their roofs bowed down to the east.
    for (plan, turn) in [
        (
            vec![[6.5, -65.5], [23.0, -65.5], [23.0, -25.4], [9.8, -19.2]],
            23.0,
        ),
        (
            vec![[15.0, -1.0], [30.0, -1.0], [30.0, 38.0], [17.4, 38.0]],
            30.0,
        ),
    ] {
        let [n, s] = [plan[1][1], plan[2][1]];
        b.extrude(&plan, 0.0, 12.0, WHITE, ROOF);
        bands(b, &plan, RIBBON, 0.12, 0.6, DARK);
        // The second corner of the north wing's east part is cut back.
        let cut = if turn < 25.0 { s - 4.0 } else { s };
        let bowed = [[turn, n], [turn + 13.0, n], [turn + 13.0, cut], [turn, s]];
        b.sloped(&bowed, 0.0, [9.3, 12.0], 270.0, WHITE, ROOF);
        bands(b, &bowed, RIBBON, 0.12, 0.6, DARK);
        solid.extend([plan, bowed.to_vec()]);
    }
    // The roof light, from the entrance at the north to the point.
    let spine = [[-0.3, -70.0], [3.2, -70.0], [16.0, 48.5], [12.7, 49.0]];
    b.extrude(&spine, 0.0, 13.2, WHITE, PALE);
    // The white box set askew through the front, with one square window.
    let askew = [[-23.5, -37.5], [-14.8, -41.3], [-2.5, -13.7], [-11.0, -9.8]];
    b.extrude(&askew, 0.0, 12.7, WHITE, ROOF);
    solid.extend([spine.to_vec(), askew.to_vec()]);
    let out = bearing(askew[1], askew[0]) + 90.0;
    let d = dir(out) * 0.06;
    let window = [[-2.3, 0.0], [2.3, 0.0], [2.3, 4.2], [-2.3, 4.2]];
    let at = [-19.15 + d.x, 5.6, -39.4 + d.y];
    kit.fine.pane(&window, at, out, DARK);
    for outline in &solid {
        kit.solid(outline);
    }
    kit.posts(&feet, 0.35);

    entrance(kit);
    // The court's round lobby and the drum over it.
    let court = [
        [5.5, -19.0],
        [14.5, -19.0],
        [16.2, -15.0],
        [15.2, -10.0],
        [11.0, -7.0],
        [6.5, -7.0],
    ];
    let b = &mut kit.body;
    b.extrude(&court, 0.0, 9.6, PALE, ROOF);
    b.cylinder([9.2, -12.1], 2.6, 9.0, 15.4, DRUM, DRUM);
    kit.solid(&court);

    grid(kit);
    sign(kit);
}

/// The point `by` m from `p` toward `middle`.
fn toward(p: [f64; 2], middle: [f64; 2], by: f64) -> [f64; 2] {
    let d = dir(bearing(p, middle)) * by;
    [p[0] + d.x, p[1] + d.y]
}

/// The way in at the north: a low glass hall under a canopy that spreads
/// from brick piers, and the brick yard wall beside the white front.
fn entrance(kit: &mut Kit) {
    let b = &mut kit.body;
    let hall = [[-13.0, -62.0], [0.0, -66.0], [2.7, -43.3], [-2.5, -42.5]];
    b.extrude(&hall, 0.0, 5.3, PALE, ROOF);
    let canopy = [
        [-25.5, -77.0],
        [-19.0, -80.0],
        [-10.0, -61.0],
        [-15.5, -58.0],
    ];
    b.slab(&canopy, [5.6, 7.2], 330.0, 0.3, FRAME);
    let yard = [[-31.5, -17.2], [-24.3, -20.5], [-24.3, -4.0]];
    b.extrude(&yard, 0.0, 4.6, BRICK, ROOF);
    let run = bearing([-15.5, -58.0], [-25.5, -77.0]);
    let piers: Vec<[f64; 2]> = stations(&[[-16.5, -60.5], [-24.5, -75.7]], 5.7);
    for &p in &piers {
        b.extrude(&rect(p, [1.8, 0.6], run), 0.0, 4.2, BRICK, BRICK);
        b.extrude(&rect(p, [0.3, 0.3], run), 4.0, 6.0, FRAME, FRAME);
    }
    kit.solid(&hall);
    kit.solid(&yard);
    kit.posts(&piers, 0.8);
}

/// The grid across the curve: deep fins on seven rails, open to the sky
/// over its last row, before a skin of pale glass.
fn grid(kit: &mut Kit) {
    const RAILS: usize = 7;
    const FOOT: f64 = 3.6;
    const STEP: f64 = 1.6;
    let skin: Vec<[f64; 2]> = GRID.iter().map(|&p| toward(p, [15.0, 5.0], 0.8)).collect();
    kit.body
        .extrude(&band(&skin, 0.2), FOOT - 0.4, GLAZED, PALE, FRAME);
    let s = &mut kit.signature;
    for k in 0..RAILS {
        let y = FOOT + STEP * k as f64;
        s.extrude(&band(&GRID, 0.5), y - 0.1, y + 0.1, FRAME, FRAME);
    }
    let top = FOOT + STEP * (RAILS - 1) as f64;
    let mut at = Vec::new();
    for w in GRID.windows(2) {
        let run = bearing(w[0], w[1]);
        let count = (w[0][0] - w[1][0]).hypot(w[0][1] - w[1][1]) / 2.4;
        let mut line = stations(w, 2.4);
        line.truncate(count.round() as usize);
        at.extend(line.into_iter().map(|p| (p, run)));
    }
    at.push((GRID[6], bearing(GRID[5], GRID[6])));
    for (p, run) in at {
        s.extrude(
            &rect(p, [0.2, 0.56], run),
            FOOT - 0.7,
            top + 0.1,
            FRAME,
            FRAME,
        );
    }
}

/// The long red sign on the lawn, toward the boulevard.
fn sign(kit: &mut Kit) {
    const FACING: f64 = 266.0;
    let middle = [-31.6, 36.5];
    let panel = rect(middle, [0.5, 14.0], FACING);
    let s = &mut kit.signature;
    s.extrude(&panel, 0.0, 2.35, RED, RED);
    let d = dir(FACING) * 0.27;
    let foot = [middle[0] + d.x, 1.05, middle[1] + d.y];
    s.weighted_letters(foot, FACING, "COMPUTER HISTORY MUSEUM", 0.78, 0.17, FRAME);
    kit.solid(&panel);
}
