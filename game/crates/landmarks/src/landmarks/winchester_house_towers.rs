//! The towers of the Winchester Mystery House's front: the corner bay with
//! the belvedere and the lantern tower beside it, the fat round tower south
//! of them, and the slim one at the north end with its gallery. Where the
//! sizes come from is said in `winchester_house.rs`.

use super::kit::{bearing, circle, dir, rect, Kit};
use super::winchester_parts::{
    arched, finial, gable, hip, sash, span, timbers, BOARDS, EAST, FLAT, NORTH, OLIVE, SCALES,
    SHADE, SHINGLES, SOUTH, TAN, WHITE,
};

/// The south-east corner: a bay on the second floor with pairs of arched
/// windows, the belvedere on its shingled corbel, the storey over them with
/// a dormer toward the street, and the square lantern tower beside it.
pub(super) fn corner(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&span([27.4, 33.0], [12.0, 16.5]), 3.5, 9.0, TAN, FLAT);
    b.extrude(&span([32.6, 36.6], [12.7, 16.7]), 3.3, 6.5, TAN, FLAT);
    b.extrude(
        &span([32.5, 36.72], [12.6, 16.82]),
        3.3,
        4.3,
        SCALES,
        SCALES,
    );
    hip(b, [32.2, 37.0], [12.3, 17.05], [6.6, 7.8]);
    hip(b, [27.0, 33.0], [11.4, 16.9], [8.95, 10.95]);
    b.extrude(&span([30.0, 33.0], [11.9, 14.6]), 6.5, 8.8, SCALES, FLAT);
    gable(b, [29.5, 33.4], [11.5, 15.0], EAST, [8.7, 10.4]);
    // A pent roof between the storeys.
    b.slab(
        &span([27.3, 32.7], [16.4, 17.2]),
        [6.35, 6.75],
        NORTH,
        0.12,
        SHINGLES,
    );

    // The belvedere: corbel, drum, and an open ring of posts.
    let center = [31.4, 16.7];
    let corbel = [[0.0, 2.2], [0.3, 2.6], [1.0, 3.7], [1.05, 4.4]];
    b.turned(center, &corbel, 12, SOUTH, SCALES);
    b.turned(center, &[[1.0, 4.4], [1.0, 6.5]], 12, SOUTH, TAN);
    b.turned(center, &[[1.3, 6.5], [1.05, 6.95]], 12, SOUTH, SHINGLES);
    b.turned(center, &[[1.05, 6.95], [1.05, 7.7]], 12, SOUTH, SCALES);
    b.turned(center, &[[0.6, 7.7], [0.6, 9.0]], 8, SOUTH, SHADE);
    b.turned(center, &[[1.2, 8.95], [1.3, 9.2]], 12, SOUTH, WHITE);
    b.turned(center, &[[1.35, 9.15], [0.0, 11.1]], 12, SOUTH, SHINGLES);
    finial(&mut kit.signature, [31.4, 11.1, 16.7], 1.5);
    finial(&mut kit.signature, [30.0, 10.95, 14.15], 1.6);
    finial(&mut kit.signature, [33.3, 10.4, 13.25], 1.4);
    finial(&mut kit.signature, [34.6, 7.75, 14.7], 1.2);

    // The lantern tower: a hipped roof, a glazed box on it, and another.
    let b = &mut kit.body;
    b.extrude(&span([24.0, 27.6], [15.6, 19.2]), 0.0, 8.9, SCALES, FLAT);
    let square = |half: f64| half * std::f64::consts::SQRT_2;
    let lantern = [25.8, 17.4];
    b.turned(
        lantern,
        &[[square(2.15), 8.8], [square(1.0), 9.75]],
        4,
        EAST,
        SHINGLES,
    );
    b.turned(
        lantern,
        &[[square(0.85), 9.6], [square(0.85), 10.5]],
        4,
        EAST,
        OLIVE,
    );
    b.turned(
        lantern,
        &[[square(1.15), 10.4], [0.0, 11.7]],
        4,
        EAST,
        SHINGLES,
    );
    finial(&mut kit.signature, [25.8, 11.7, 17.4], 1.5);

    let f = &mut kit.fine;
    for k in 0..8 {
        let p = dir(22.5 + 45.0 * f64::from(k)) * 0.92;
        let post = [center[0] + p.x, center[1] + p.y];
        f.extrude(&rect(post, [0.13, 0.13], 0.0), 7.7, 9.0, OLIVE, OLIVE);
    }
    for b in [150.0, 180.0, 210.0] {
        let p = dir(b) * 0.95;
        let at = [center[0] + p.x, 5.1, center[1] + p.y];
        arched(f, at, b, [0.24, 0.9], 0.08, OLIVE);
    }
    // The bay's arched windows in their timbers, toward the street and south.
    for (at, facing) in [([36.6, 14.7], EAST), ([34.7, 16.7], SOUTH)] {
        timbers(f, at, facing, &[-1.9, -1.1, 1.1, 1.9], &[4.4, 4.75, 6.4]);
        for u in [-0.48, 0.48] {
            let along = dir(facing - 90.0) * u;
            arched(
                f,
                [at[0] + along.x, 4.95, at[1] + along.y],
                facing,
                [0.7, 1.15],
                0.1,
                WHITE,
            );
        }
    }
    // The street side of the storey over it: an arched window in the dormer.
    arched(f, [33.0, 7.1, 13.25], EAST, [1.1, 1.75], 0.14, OLIVE);
    timbers(
        f,
        [33.0, 13.25],
        EAST,
        &[-1.25, -0.75, 0.75, 1.25],
        &[7.0, 8.4],
    );
    // The south front: a barred window, shutters and a balcony window.
    let wall = |x: f64, y: f64| [x, y, 16.5];
    sash(f, wall(28.9, 1.35), SOUTH, [1.9, 0.9], [3, 1]);
    sash(f, wall(28.8, 4.6), SOUTH, [1.1, 1.6], [2, 2]);
    sash(f, wall(28.8, 7.4), SOUTH, [1.5, 1.2], [1, 2]);
    timbers(
        f,
        [28.9, 16.5],
        SOUTH,
        &[-1.4, -0.85, 0.85, 1.4],
        &[3.9, 4.3, 5.6, 6.3],
    );
    timbers(f, [28.9, 16.5], SOUTH, &[-1.4, -1.0, 1.0, 1.4], &[7.1, 8.8]);
    // The door that opens on nothing.
    let door = [[-0.45, 0.0], [0.45, 0.0], [0.45, 2.1], [-0.45, 2.1]];
    f.pane(&door, [33.25, 3.55, 16.86], SOUTH, SHADE);
    f.bar([33.7, 4.6, 16.9], [33.8, 4.6, 17.5], 0.08, WHITE);
    for y in [1.2, 4.6, 7.1] {
        for (x, z, facing) in [(27.6, 17.4, EAST), (25.8, 19.2, SOUTH)] {
            sash(f, [x, y, z], facing, [1.5, 1.5], [2, 2]);
        }
    }
    for facing in [EAST, SOUTH] {
        let p = dir(facing) * 0.85;
        sash(
            f,
            [25.8 + p.x, 9.9, 17.4 + p.y],
            facing,
            [1.1, 0.35],
            [2, 1],
        );
    }
}

/// The fat round tower at the south end of the front.
pub(super) fn south_tower(kit: &mut Kit) {
    const CENTER: [f64; 2] = [26.6, 23.6];
    let b = &mut kit.body;
    b.turned(CENTER, &[[4.25, 0.0], [4.25, 4.0]], 16, EAST, OLIVE);
    b.turned(CENTER, &[[4.95, 3.85], [4.3, 4.75]], 16, EAST, SCALES);
    b.turned(CENTER, &[[4.3, 4.75], [4.3, 7.0]], 16, EAST, TAN);
    b.turned(CENTER, &[[4.6, 6.95], [4.95, 7.3]], 16, EAST, WHITE);
    b.turned(CENTER, &[[5.0, 7.25], [0.0, 12.35]], 24, EAST, SHINGLES);
    let ring: Vec<[f64; 2]> = circle(CENTER, 4.25, 12);
    kit.solid(&ring);
    finial(&mut kit.signature, [CENTER[0], 12.35, CENTER[1]], 2.0);
    let f = &mut kit.fine;
    for k in -1..=5 {
        let b = EAST + 22.5 * f64::from(k);
        // The middle of a side stands inside the corners' circle.
        let p = dir(b) * 4.25 * 0.981;
        let at = |y: f64, by: f64| {
            let q = dir(b) * by;
            [CENTER[0] + p.x + q.x, y, CENTER[1] + p.y + q.y]
        };
        if k % 2 == 0 {
            sash(f, at(0.8, 0.0), b, [1.05, 2.3], [2, 1]);
        }
        // A band of lattice in white and tan over dark glass.
        sash(f, at(5.0, 0.06), b, [1.5, 1.55], [4, 4]);
    }
}

/// The slim round tower at the north end, on the posts of its porch, and
/// the gallery that joins it to the front.
pub(super) fn north_tower(kit: &mut Kit) {
    const CENTER: [f64; 2] = [26.1, -9.35];
    let b = &mut kit.body;
    b.turned(CENTER, &[[3.2, 0.0], [3.2, 0.7]], 16, EAST, BOARDS);
    b.turned(CENTER, &[[2.2, 0.7], [2.2, 3.3]], 12, EAST, BOARDS);
    b.turned(CENTER, &[[3.3, 3.2], [2.8, 4.2]], 16, EAST, SCALES);
    b.turned(CENTER, &[[2.8, 4.2], [2.8, 7.7]], 16, EAST, TAN);
    b.turned(CENTER, &[[2.95, 7.6], [3.2, 7.95]], 16, EAST, WHITE);
    b.turned(CENTER, &[[3.25, 7.9], [0.0, 12.3]], 20, EAST, SHINGLES);
    kit.solid(&circle(CENTER, 3.2, 12));
    finial(&mut kit.signature, [CENTER[0], 12.3, CENTER[1]], 1.9);
    let f = &mut kit.fine;
    let ring = |r: f64, b: f64| {
        let p = dir(b) * r;
        [CENTER[0] + p.x, CENTER[1] + p.y]
    };
    for k in 0..9 {
        let p = ring(3.0, -60.0 + 22.5 * f64::from(k) + 11.25);
        f.extrude(&rect(p, [0.16, 0.16], 0.0), 0.7, 3.3, OLIVE, OLIVE);
    }
    for k in 0..8 {
        let b = -45.0 + 22.5 * f64::from(k);
        let [x, z] = ring(2.8 * 0.981, b);
        if k % 2 == 0 {
            sash(f, [x, 4.5, z], b, [0.75, 1.7], [1, 2]);
            sash(f, [x, 6.55, z], b, [0.75, 0.6], [1, 1]);
        } else {
            timbers(f, [x, z], b, &[-0.5, 0.0, 0.5], &[4.4, 5.0, 5.6, 6.3, 6.9]);
        }
    }
    // The gallery: an open porch upstairs and down, in the shade.
    let b = &mut kit.body;
    let floor = span([27.0, 33.4], [-6.4, -0.6]);
    b.extrude(&floor, 0.0, 0.7, BOARDS, SHADE);
    b.extrude(&span([27.0, 33.6], [-6.6, -1.9]), 3.3, 3.75, SCALES, SHADE);
    b.extrude(&span([27.0, 33.7], [-6.7, -1.9]), 6.5, 6.95, SCALES, FLAT);
    b.extrude(&span([26.9, 29.8], [-6.0, -0.6]), 0.7, 6.6, BOARDS, FLAT);
    kit.solid(&floor);
    let f = &mut kit.fine;
    for z in [-6.3, -4.2] {
        for [low, high] in [[0.7, 3.3], [3.7, 6.6]] {
            f.extrude(
                &span([33.1, 33.3], [z - 0.1, z + 0.1]),
                low,
                high,
                OLIVE,
                OLIVE,
            );
        }
    }
    for (a, b) in [([33.2, -6.3], [33.2, -2.0]), ([29.0, -6.4], [33.2, -6.4])] {
        for y in [4.35, 7.45] {
            f.bar([a[0], y, a[1]], [b[0], y, b[1]], 0.1, OLIVE);
        }
        let run = bearing(a, b);
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        let count = (long / 0.3) as i32;
        let slats: Vec<_> = (1..count)
            .map(|k| f64::from(k) * long / f64::from(count))
            .flat_map(|u| [[[u, 3.75], [u, 4.3]], [[u, 6.9], [u, 7.4]]])
            .collect();
        f.strokes([a[0], 0.0, a[1]], run + 90.0, &slats, 0.08, OLIVE);
    }
}
