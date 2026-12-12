//! The Music Building of San José State University, on Paseo de César
//! Chávez south of the Student Union, with its concert hall behind: cream
//! stucco, and on the paseo a two-storey porch of four square piers under
//! a deep flat roof, three pairs of glass doors in its bays under
//! red-orange panels, the middle one lettered "MUSIC", and over each a
//! red-orange panel of Greek-key fretwork; brick steps and a ramp lead up
//! to it.
//!
//! Sources: the outlines are OpenStreetMap's (ways 25774728 and 25790802;
//! © OpenStreetMap contributors, ODbL), simplified to half a meter and
//! squared to the campus grid; the wings' 7.5 m is theirs and the concert
//! hall's 13.5 m the county's. The rest is by eye from a photograph on
//! Wikimedia Commons ("Music Building (San José State University) -
//! DSC03931.JPG"), for shape and colour only.

use super::kit::{dir, rect, Finish, Kit, Room, Shapes};
use super::trim::bold;
use super::{Landmark, Replace};

pub const MUSIC: Landmark = Landmark {
    name: "Music Building",
    // The middle of the map's outline.
    at: (37.335556, -121.880915),
    replaces: &[Replace::Named("Music Building")],
    bounds: [[-40.0, -1.5, -62.0], [70.0, 15.0, 42.0]],
    build,
};

/// Cream stucco, painted cooler than it is because the sun warms it.
const CREAM: Finish = Finish::Stucco(0xE4DAC0);
/// The red-orange panels and fretwork.
const RED: Finish = Finish::Paint(0xBE5237, 0.8, 0.0);
const LETTERS: Finish = Finish::Paint(0xF4EFE4, 0.6, 0.0);
/// The porch doors' glass, and the transoms', onto the lobby.
const GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2C3438,
    floor: 3.4,
    ground: 4.4,
};
const FRAME: Finish = Finish::Paint(0xD8D8D4, 0.5, 0.3);
const BRICK: Finish = Finish::Paint(0x9E5440, 0.9, 0.0);
const CONCRETE: Finish = Finish::Paint(0xC8C4BA, 0.85, 0.0);
const IRON: Finish = Finish::Paint(0x24272A, 0.5, 0.6);
const ROOF: Finish = Finish::Deck(4);

/// The bearing of the campus grid, along San Fernando Street.
const GRID: f64 = 59.1;
/// The wings' and the porch's tops, and the concert hall's.
const WING_TOP: f64 = 7.5;
const PORCH_TOP: f64 = 10.4;
const HALL_TOP: f64 = 13.5;
/// The porch: its front (u), the wall behind it, its piers (v) and the
/// floor the steps climb to.
const FRONT: f64 = -22.1;
const BACK: f64 = -20.0;
const PIERS: [f64; 4] = [-7.8, -2.6, 2.6, 7.8];
const FLOOR: f64 = 0.45;

/// A point `u` m along the grid (east-north-east) and `v` m across it
/// (south-south-east) from the landmark's point.
fn g([u, v]: [f64; 2]) -> [f64; 2] {
    (dir(GRID) * u + dir(GRID + 90.0) * v).to_array()
}

/// The rectangle over `u` and `v`, each [from, to].
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        g([(u0 + u1) / 2.0, (v0 + v1) / 2.0]),
        [u1 - u0, v1 - v0],
        GRID,
    )
}

fn build(kit: &mut Kit) {
    for (u, v, top) in [
        // The front block on the paseo, either side of the porch.
        ([FRONT, -5.5], [-20.0, -9.0], WING_TOP),
        ([FRONT, -5.5], [9.0, 18.5], WING_TOP),
        // The block behind the porch, the link and the long north-south
        // range.
        ([BACK, -5.5], [-9.0, 9.0], PORCH_TOP),
        ([-5.5, 8.8], [-15.0, 13.4], WING_TOP),
        ([8.8, 28.0], [-33.5, 32.1], WING_TOP),
        // The concert hall.
        ([28.0, 61.3], [-34.0, 28.5], HALL_TOP),
    ] {
        let outline = block(u, v);
        kit.body.extrude(&outline, 0.0, top, CREAM, ROOF);
        kit.solid(&outline);
    }
    porch(kit);
}

/// The porch on the paseo: piers, the roof over them, doors, panels and
/// lettering in the bays, and brick steps.
fn porch(kit: &mut Kit) {
    let b = &mut kit.body;
    let pier = |v: f64| block([FRONT, FRONT + 1.0], [v - 0.5, v + 0.5]);
    for v in PIERS {
        b.extrude(&pier(v), 0.0, PORCH_TOP - 0.8, CREAM, CREAM);
    }
    b.extrude(
        &block([FRONT - 0.6, BACK], [-9.0, 9.0]),
        PORCH_TOP - 0.8,
        PORCH_TOP,
        CREAM,
        ROOF,
    );
    for v in PIERS {
        kit.solid(&pier(v));
    }
    // The brick floor of the porch, a step up from the paseo.
    let floor = block([FRONT - 1.6, BACK], [-8.3, 8.3]);
    kit.body.extrude(&floor, 0.0, FLOOR, BRICK, BRICK);
    steps(kit);

    // In each bay: glass doors under a transom, a red panel, and the
    // fretwork panel over it.
    let facing = GRID + 180.0;
    for k in 0..3 {
        let mid = (PIERS[k] + PIERS[k + 1]) / 2.0;
        let face = |y: [f64; 2], out: f64, finish: Finish, kit: &mut Kit| {
            kit.fine.extrude(
                &block([BACK - out, BACK], [mid - 2.0, mid + 2.0]),
                y[0],
                y[1],
                finish,
                finish,
            );
        };
        face([3.15, 4.3], 0.06, GLASS, kit);
        face([4.3, 4.45], 0.12, FRAME, kit);
        face([4.45, 5.7], 0.08, RED, kit);
        face([6.2, 8.9], 0.08, RED, kit);
        // The doors, their frame's head the transom's bar.
        let [x, z] = g([BACK - 0.06, mid]);
        kit.fine
            .doors([x, FLOOR, z], facing, [4.0, 2.6], [FRAME, GLASS]);
    }
    let [x, z] = g([BACK - 0.1, 0.0]);
    bold(&mut kit.fine, [x, 4.8, z], facing, "MUSIC", 0.5, LETTERS);
    for k in 0..3 {
        fretwork(&mut kit.fine, (PIERS[k] + PIERS[k + 1]) / 2.0);
    }
}

/// Three brick steps either side of a brick ramp between concrete cheek
/// walls, with black rails on the walls and at the steps' outer ends.
fn steps(kit: &mut Kit) {
    let edge = FRONT - 1.6;
    let rise = FLOOR / 3.0;
    for side in [-1.0_f64, 1.0] {
        let v = [side * 1.9, side * 8.3];
        let v = [v[0].min(v[1]), v[0].max(v[1])];
        for k in 0..3 {
            let tread = block([edge - 0.4 * (3 - k) as f64, edge], v);
            kit.body
                .extrude(&tread, rise * k as f64, rise * (k + 1) as f64, BRICK, BRICK);
        }
        // The cheek wall beside the ramp and its rail.
        let wall = block([edge - 6.0, edge], [side * 1.5 - 0.2, side * 1.5 + 0.2]);
        kit.body
            .sloped(&wall, 0.0, [0.55, FLOOR + 0.5], GRID, CONCRETE, CONCRETE);
        kit.solid(&wall);
        let rail = |u: f64, y: f64| {
            let [x, z] = g([u, side * 1.5]);
            [x, y, z]
        };
        let f = &mut kit.fine;
        // On the wall, whose top climbs from 0.55 m to a step over the
        // porch floor.
        let top = |u: f64| 0.55 + (FLOOR - 0.05) * (u - edge + 6.0) / 6.0;
        f.bar(
            rail(edge - 6.0, top(edge - 6.0) + 0.4),
            rail(edge, top(edge) + 0.4),
            0.06,
            IRON,
        );
        for u in [edge - 5.8, edge - 3.0, edge - 0.2] {
            f.bar(rail(u, top(u)), rail(u, top(u) + 0.4), 0.06, IRON);
        }
        // The rail at the steps' outer end.
        let end = |u: f64, y: f64| {
            let [x, z] = g([u, side * 8.1]);
            [x, y, z]
        };
        f.bar(
            end(edge - 1.4, 0.95),
            end(edge + 0.6, FLOOR + 0.95),
            0.06,
            IRON,
        );
        f.bar(end(edge - 1.4, 0.0), end(edge - 1.4, 0.95), 0.06, IRON);
        f.bar(
            end(edge + 0.6, FLOOR),
            end(edge + 0.6, FLOOR + 0.95),
            0.06,
            IRON,
        );
    }
    // The ramp, rising to the porch floor.
    let ramp = block([edge - 6.0, edge], [-1.3, 1.3]);
    kit.body
        .sloped(&ramp, 0.0, [0.02, FLOOR], GRID, BRICK, BRICK);
    // Where the steps and the ramp start from the paseo.
    for (u, v, width) in [
        (edge - 1.2, -5.1, 6.4),
        (edge - 1.2, 5.1, 6.4),
        (edge - 6.0, 0.0, 2.6),
    ] {
        kit.fine.steps_foot(g([u, v]), GRID + 180.0, width);
    }
}

/// The fretwork panel over a bay whose middle is `mid`: cream Greek keys
/// on the red, three across and three high.
fn fretwork(s: &mut Shapes, mid: f64) {
    let facing = GRID + 180.0;
    let [w, h] = [4.0 / 3.0, 2.7 / 3.0];
    let bar = |s: &mut Shapes, [u0, y0]: [f64; 2], [u1, y1]: [f64; 2]| {
        let [x, z] = g([BACK - 0.12, mid]);
        let outline = [[u0, y0], [u1, y0], [u1, y1], [u0, y1]];
        s.upright(&outline, [x, 0.0, z], facing, 0.06, LETTERS);
    };
    for i in 0..3 {
        for j in 0..3 {
            // The cell's corner, across the bay from its left as seen
            // from the paseo, and up from the panel's foot.
            let u = -2.0 + w * i as f64 + 0.1;
            let y = 6.2 + h * j as f64 + 0.1;
            let t = 0.09;
            bar(s, [u, y + h - 0.2 - t], [u + w - 0.2, y + h - 0.2]);
            bar(s, [u, y], [u + t, y + h - 0.2]);
            bar(s, [u, y], [u + w * 0.6, y + t]);
            bar(s, [u + w * 0.6 - t, y], [u + w * 0.6, y + h * 0.5]);
            bar(
                s,
                [u + w * 0.3, y + h * 0.5 - t],
                [u + w * 0.6, y + h * 0.5],
            );
        }
    }
}
