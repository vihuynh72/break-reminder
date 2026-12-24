//! The halls round the Rosicrucian Egyptian Museum in the Rose Garden, each
//! in the manner of an old Egyptian or Moorish building: the planetarium of
//! 1936 on Park Avenue, two green domes and a stepped wall over a maroon and
//! white arch; the Francis Bacon Auditorium on Naglee Avenue, stepped white
//! blocks round three tall blue windows and a pointed door; beside it the
//! administration building, a pair of pylons with a gate between them under
//! a turquoise winged disc; and behind that the hall with maroon columns
//! and a stepped tower, and the long blank temple. Sources as in
//! `rosicrucian_museum.rs`.

use super::kit::{arch, circle, dir, inset, lancet, Dome, Finish, Kit, Room, Shapes};
use super::rosicrucian_museum::{cavetto, ALONG, BLUE, FLAT, FRONT, GOLD, PARK, PLAIN};
use super::{Landmark, Replace};

pub const PLANETARIUM: Landmark = Landmark {
    name: "Rosicrucian Planetarium",
    at: (37.333779, -121.923303),
    replaces: &[
        Replace::Named("Rosicrucian Planetarium"),
        Replace::Named("Francis Bacon Auditorium"),
    ],
    bounds: [[-26.0, -2.0, -66.0], [28.0, 16.0, 30.0]],
    build: planetarium,
};

pub const HALLS: Landmark = Landmark {
    name: "Rosicrucian Park",
    at: (37.334454, -121.922808),
    replaces: &[
        Replace::Containing(37.334490, -121.922851),
        Replace::Containing(37.333812, -121.922661),
        Replace::Named("Grand Temple Rosicrucian Order"),
    ],
    bounds: [[-28.0, -2.0, -28.0], [88.0, 15.0, 112.0]],
    build: halls,
};

/// The way the fronts on Naglee Avenue look.
const NAGLEE: f64 = ALONG + 180.0;

const STUCCO: Finish = Finish::Stucco(0xE9E1D6);
const GREEN: Finish = Finish::Paint(0x4C8560, 0.6, 0.1);
const MAROON: Finish = Finish::Paint(0x742A33, 0.8, 0.0);
const BRICK: Finish = Finish::Paint(0x8E4A3E, 0.9, 0.0);
const TURQUOISE: Finish = Finish::Paint(0x5FB3B5, 0.7, 0.0);
const DARK: Finish = Finish::Paint(0x37302C, 0.8, 0.1);
const TILES: Finish = Finish::Paint(0x9BA88A, 0.5, 0.0);
const ROOMS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2B2F36,
    floor: 5.0,
    ground: 5.0,
};

fn up([u, v]: [f64; 2], y: f64) -> [f64; 3] {
    let [x, z] = PARK.at(u, v);
    [x, y, z]
}

/// A rectangle standing `[from, to]` m up and `[left, right]` m about a
/// wall's middle.
fn sheet([left, right]: [f64; 2], [from, to]: [f64; 2]) -> [[f64; 2]; 4] {
    [[left, from], [right, from], [right, to], [left, to]]
}

/// A green bulb on a peak, `size` m tall.
fn bulb(s: &mut Shapes, at: [f64; 2], y: f64, size: f64) {
    let profile = [
        [0.16, 0.0],
        [0.29, 0.14],
        [0.29, 0.26],
        [0.12, 0.44],
        [0.15, 0.55],
        [0.05, 0.72],
        [0.0, 1.0],
    ]
    .map(|[r, h]| [r * size, y + h * size]);
    s.turned(PARK.at(at[0], at[1]), &profile, 8, FRONT, GREEN);
}

fn planetarium(kit: &mut Kit) {
    const DOOR: f64 = -1.0;
    let hall = PARK.plan(&[
        [-9.0, -3.5],
        [-4.5, -8.0],
        [2.0, -8.0],
        [6.5, -3.0],
        [8.5, 3.0],
        [8.5, 12.4],
        [-9.0, 12.4],
    ]);
    let wing = PARK.block([8.5, 15.5], [8.0, 13.2]);
    let porch = PARK.block([DOOR - 4.0, DOOR + 4.0], [12.4, 17.2]);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, 6.5, STUCCO, FLAT);
    b.extrude(&inset(&hall, -0.12), 5.7, 6.0, MAROON, FLAT);
    b.extrude(&wing, 0.0, 4.0, STUCCO, FLAT);
    b.extrude(&porch, 0.0, 3.9, STUCCO, FLAT);
    b.extrude(&inset(&porch, -0.15), 3.55, 3.95, MAROON, FLAT);
    for outline in [&hall, &wing, &porch] {
        kit.solid(outline);
    }
    // The great dome and its bulb.
    let b = &mut kit.body;
    let middle = PARK.at(0.0, -0.6);
    b.turned(middle, &[[7.5, 6.4], [7.5, 6.8]], 24, FRONT, STUCCO);
    b.dome(
        &Dome {
            center: middle,
            radius: 7.3,
            base: 6.7,
            rise: 4.6,
        },
        GREEN,
    );
    bulb(&mut kit.signature, [0.0, -0.6], 11.1, 2.9);
    // The stepped wall across the front, and the turret on its peak.
    for [half, inner, y] in [
        [7.4, 6.0, 6.5],
        [6.0, 4.7, 7.0],
        [4.7, 3.4, 7.5],
        [3.4, 1.9, 8.0],
        [1.9, 0.0, 8.5],
    ] {
        let b = &mut kit.body;
        let step = PARK.block([DOOR - half, DOOR + half], [12.3, 12.9]);
        b.extrude(&step, 4.0, y, STUCCO, FLAT);
        for side in [-1.0, 1.0] {
            let ends = [DOOR + side * inner, DOOR + side * (half + 0.08)];
            let u = [ends[0].min(ends[1]), ends[0].max(ends[1])];
            b.extrude(
                &PARK.block(u, [12.2, 13.0]),
                y - 0.2,
                y + 0.03,
                MAROON,
                MAROON,
            );
        }
    }
    let turret = PARK.block([DOOR - 0.8, DOOR + 0.8], [11.9, 13.5]);
    let b = &mut kit.body;
    b.extrude(&turret, 8.4, 9.9, STUCCO, FLAT);
    b.extrude(&inset(&turret, -0.2), 9.8, 10.05, STUCCO, FLAT);
    kit.fine.pane(
        &arch(0.7, [8.75, 9.2], 0.35),
        up([DOOR, 13.53], 0.0),
        FRONT,
        MAROON,
    );
    bulb(&mut kit.signature, [DOOR, 12.7], 10.0, 2.2);
    // Small domes at the wall's ends, and the one over the way in on its
    // ring of blind arches.
    for side in [-1.0, 1.0] {
        let c = [DOOR + side * 6.4, 14.2];
        let b = &mut kit.body;
        b.turned(
            PARK.at(c[0], c[1]),
            &[[1.35, 0.0], [1.35, 4.6]],
            8,
            FRONT,
            STUCCO,
        );
        let small = Dome {
            center: PARK.at(c[0], c[1]),
            radius: 1.3,
            base: 4.6,
            rise: 1.1,
        };
        b.dome(&small, GREEN);
        bulb(&mut kit.signature, c, 5.6, 1.4);
    }
    let c = PARK.at(DOOR, 14.0);
    let b = &mut kit.body;
    b.turned(c, &[[3.65, 3.9], [3.65, 4.9]], 16, FRONT, STUCCO);
    b.turned(c, &[[3.85, 4.85], [3.85, 5.0]], 16, FRONT, STUCCO);
    b.dome(
        &Dome {
            center: c,
            radius: 3.5,
            base: 4.95,
            rise: 2.3,
        },
        GREEN,
    );
    let f = &mut kit.fine;
    for k in -4..=4 {
        let way = FRONT + 22.5 * f64::from(k);
        let out = dir(way) * 3.62;
        let p = [c[0] + out.x, 0.0, c[1] + out.y];
        f.pane(&arch(1.0, [4.05, 4.3], 0.45), p, way, MAROON);
        let out = dir(way) * 3.64;
        let p = [c[0] + out.x, 0.0, c[1] + out.y];
        f.pane(&arch(0.76, [4.05, 4.3], 0.35), p, way, STUCCO);
    }
    for (k, (w, finish)) in [
        (4.4, MAROON),
        (3.8, STUCCO),
        (3.3, MAROON),
        (2.8, STUCCO),
        (2.0, BRICK),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 1.45;
        let at = up([DOOR, 17.23 + 0.02 * k as f64], 0.0);
        f.pane(&arch(w, [0.0, y], w / 2.0 * 0.95), at, FRONT, finish);
    }
    let split = [[[0.0, 0.0], [0.0, 2.3]]];
    f.strokes(up([DOOR, 17.34], 0.0), FRONT, &split, 0.06, DARK);
    f.door_drawn(up([DOOR, 17.2], 0.0), FRONT, 2.0);
    for u in [-7.0, 6.0] {
        f.pane(
            &arch(1.1, [2.0, 3.2], 0.55),
            up([u, 12.43], 0.0),
            FRONT,
            MAROON,
        );
        f.pane(
            &arch(0.8, [2.1, 3.2], 0.4),
            up([u, 12.45], 0.0),
            FRONT,
            ROOMS,
        );
    }
    auditorium(kit);
}

/// The Francis Bacon Auditorium: a long low hall behind a tall white front
/// of stepped blocks on Naglee Avenue.
fn auditorium(kit: &mut Kit) {
    const TOP: f64 = 7.9;
    const FACE: f64 = -48.0;
    const MIDDLE: f64 = -30.9;
    let hall = PARK.block([-45.5, -15.5], [-38.4, -20.8]);
    let front = PARK.block([FACE, -45.0], [-38.5, -23.3]);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, 6.1, STUCCO, FLAT);
    b.extrude(&front, 0.0, TOP, STUCCO, FLAT);
    b.extrude(&inset(&front, -0.2), TOP - 0.35, TOP + 0.05, PLAIN, FLAT);
    for side in [-1.0, 1.0] {
        let block = |near: f64, far: f64, out: f64| {
            let v = [MIDDLE + side * near, MIDDLE + side * far];
            PARK.block([FACE - out, FACE], [v[0].min(v[1]), v[0].max(v[1])])
        };
        for (outline, top) in [(block(2.5, 7.6, 0.7), 5.7), (block(3.8, 6.4, 0.45), 6.8)] {
            b.extrude(&outline, 0.0, top, STUCCO, FLAT);
            b.extrude(&inset(&outline, -0.18), top - 0.25, top + 0.05, PLAIN, FLAT);
        }
    }
    kit.solid(&hall);
    kit.solid(&PARK.block([FACE - 0.7, -45.0], [-38.5, -23.3]));
    let f = &mut kit.fine;
    // From in front, v runs to the left on this side.
    let on = |v: f64, out: f64| up([FACE - out, MIDDLE + v], 0.0);
    for v in [-1.05, 0.0, 1.05] {
        f.pane(&sheet([-0.42, 0.42], [4.6, 7.1]), on(v, 0.03), NAGLEE, BLUE);
        let mut lattice = Vec::new();
        for k in 0..3 {
            let y = 4.68 + 0.8 * f64::from(k);
            lattice.push([[-0.34, y], [0.34, y + 0.74]]);
            lattice.push([[-0.34, y + 0.74], [0.34, y]]);
        }
        f.strokes(on(v, 0.05), NAGLEE, &lattice, 0.09, DARK);
    }
    for v in [-0.52, 0.52] {
        f.bar(
            up([FACE - 0.1, MIDDLE + v], 4.3),
            up([FACE - 0.1, MIDDLE + v], 7.5),
            0.24,
            TILES,
        );
    }
    f.pane(&lancet(2.9, [0.0, 1.9], 2.2), on(0.0, 0.03), NAGLEE, BLUE);
    f.pane(&lancet(2.3, [0.0, 1.9], 1.8), on(0.0, 0.05), NAGLEE, ROOMS);
    let split = [[[0.0, 0.0], [0.0, 3.4]], [[-1.15, 2.2], [1.15, 2.2]]];
    f.strokes(on(0.0, 0.07), NAGLEE, &split, 0.09, DARK);
    f.door_drawn(on(0.0, 0.0), NAGLEE, 2.3);
    for side in [-1.0, 1.0] {
        for v in [4.1, 6.3] {
            f.pane(
                &lancet(1.1, [0.8, 2.8], 0.8),
                on(side * v, 0.72),
                NAGLEE,
                PLAIN,
            );
            f.pane(
                &sheet([-0.36, 0.36], [1.1, 2.6]),
                on(side * v, 0.74),
                NAGLEE,
                BLUE,
            );
        }
        f.pane(
            &sheet([-0.34, 0.34], [3.9, 4.9]),
            on(side * 5.1, 0.74),
            NAGLEE,
            BLUE,
        );
    }
}

/// A turquoise winged disc `w` m from tip to tip, its foot's middle at `p`.
fn winged_disc(s: &mut Shapes, p: [f64; 3], facing: f64, w: f64) {
    let out = |by: f64| {
        let d = dir(facing) * by;
        [p[0] + d.x, p[1], p[2] + d.y]
    };
    let h = w / 2.0;
    let wings = [
        [-0.55 * h, 0.0],
        [0.55 * h, 0.0],
        [h, 0.2 * h],
        [0.92 * h, 0.27 * h],
        [-0.92 * h, 0.27 * h],
        [-h, 0.2 * h],
    ];
    s.pane(&wings, out(0.02), facing, TURQUOISE);
    s.pane(
        &circle([0.0, 0.14 * h], 0.17 * h, 10),
        out(0.04),
        facing,
        MAROON,
    );
    s.pane(
        &circle([0.0, 0.14 * h], 0.12 * h, 10),
        out(0.06),
        facing,
        GOLD,
    );
}

fn halls(kit: &mut Kit) {
    administration(kit);
    columned_hall(kit);
    // The temple: long, high and blank under its cornice.
    let temple = PARK.block([68.1, 121.9], [7.9, 25.2]);
    kit.body.extrude(&temple, 0.0, 9.8, STUCCO, FLAT);
    cavetto(&mut kit.body, &temple, 9.8);
    kit.solid(&temple);
}

/// The administration building: two pylons that lean in as they rise, and
/// the gate between them.
fn administration(kit: &mut Kit) {
    const TOP: f64 = 11.9;
    let hall = PARK.block([-7.1, 6.9], [-24.4, 23.8]);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, 8.1, STUCCO, FLAT);
    cavetto(b, &hall, 8.1);
    for v in [-7.95, 7.55] {
        let lean = [
            [-6.25, -1.0],
            [6.25, -1.0],
            [5.55, TOP - 0.6],
            [-5.55, TOP - 0.6],
        ];
        b.upright(&lean, up([-7.6, v], 0.0), NAGLEE, 5.2, STUCCO);
        cavetto(b, &PARK.block([-10.2, -5.0], [v - 5.5, v + 5.5]), TOP);
    }
    let gate = PARK.block([-10.9, -7.0], [-2.95, 2.55]);
    b.extrude(&gate, 0.0, 8.3, STUCCO, FLAT);
    b.extrude(&inset(&gate, -0.12), 6.95, 7.12, PLAIN, FLAT);
    b.extrude(&inset(&gate, -0.25), 8.1, 8.35, PLAIN, FLAT);
    b.extrude(&inset(&gate, -0.5), 8.3, 8.6, PLAIN, FLAT);
    kit.solid(&hall);
    kit.solid(&PARK.block([-10.9, -7.0], [-14.2, 13.8]));
    let f = &mut kit.fine;
    let on = |out: f64| up([-10.9 - out, -0.2], 0.0);
    f.pane(&sheet([-1.05, 1.05], [0.0, 5.4]), on(0.03), NAGLEE, DARK);
    f.door_drawn(on(0.0), NAGLEE, 2.1);
    winged_disc(f, up([-10.9, -0.2], 7.3), NAGLEE, 4.7);
    // Carved panels round the door, and the row of signs up the pylons.
    let mut carved = vec![
        [[-2.4, 5.55], [2.4, 5.55]],
        [[-1.2, 5.55], [-1.2, 6.8]],
        [[0.0, 5.55], [0.0, 6.8]],
        [[1.2, 5.55], [1.2, 6.8]],
    ];
    for side in [-1.0, 1.0] {
        for y in [1.6, 3.6] {
            carved.push([[side * 1.2, y], [side * 2.4, y]]);
        }
    }
    f.strokes(on(0.03), NAGLEE, &carved, 0.08, GROOVE);
    for v in [-7.95, 7.55] {
        let mut signs = vec![[[-5.4, TOP - 1.95], [5.4, TOP - 1.95]]];
        signs.extend((0..24).map(|k| {
            let u = -5.2 + 0.452 * f64::from(k);
            [[u, TOP - 1.8], [u, TOP - 1.35]]
        }));
        f.strokes(up([-10.22, v], 0.0), NAGLEE, &signs, 0.08, GROOVE);
    }
}

const GROOVE: Finish = Finish::Ink {
    rgb: 0xB5AE9F,
    under: 0xE9E1D6,
    rough: 0.9,
    metal: 0.0,
};

/// The hall with the maroon-banded columns, facing the park's court: a
/// stepped tower with a gold ankh over a deep door, and wide windows.
fn columned_hall(kit: &mut Kit) {
    const FACE: f64 = 43.7;
    const DOOR: f64 = 43.2;
    let front = PARK.block([FACE, 60.6], [28.5, 57.8]);
    let back = PARK.block([60.6, 94.0], [33.0, 45.5]);
    let steps = PARK.block([FACE - 3.4, FACE], [30.0, 56.4]);
    let b = &mut kit.body;
    b.extrude(&front, 0.0, 8.8, STUCCO, FLAT);
    for (low, high, out) in [(8.8, 8.55, 0.25), (8.0, 7.75, 0.35)] {
        b.extrude(&inset(&front, -out), high, low + 0.05, PLAIN, FLAT);
    }
    b.extrude(&back, 0.0, 6.0, STUCCO, FLAT);
    b.extrude(&steps, 0.0, 1.1, BRICK, BRICK);
    for (half, top, out) in [(3.0, 9.6, 1.3), (3.2, 10.9, 0.6), (1.9, 12.9, 1.0)] {
        let block = PARK.block([FACE - out, FACE + 3.0], [DOOR - half, DOOR + half]);
        b.extrude(&block, 0.0, top, STUCCO, FLAT);
        b.extrude(&inset(&block, -0.25), top - 0.3, top + 0.05, PLAIN, FLAT);
    }
    kit.solid(&front);
    kit.solid(&back);
    kit.solid(&steps);
    let on = |v: f64, out: f64| up([FACE - out, DOOR + v], 0.0);
    let f = &mut kit.fine;
    for k in 0..4 {
        f.extrude(
            &PARK.block(
                [FACE - 4.6 + 0.3 * f64::from(k), FACE - 3.4],
                [DOOR - 5.0, DOOR + 5.0],
            ),
            0.0,
            0.22 * f64::from(k + 1),
            BRICK,
            BRICK,
        );
    }
    f.pane(&arch(3.0, [1.1, 5.2], 0.7), on(0.0, 1.33), NAGLEE, DARK);
    f.door_drawn(up([FACE - 1.3, DOOR], 1.1), NAGLEE, 2.6);
    winged_disc(f, up([FACE - 1.3, DOOR], 7.1), NAGLEE, 4.4);
    let ankh = [
        [[0.0, 10.0], [0.0, 11.25]],
        [[-0.45, 11.2], [0.45, 11.2]],
        [[0.0, 11.25], [-0.27, 11.65]],
        [[-0.27, 11.65], [0.0, 12.1]],
        [[0.0, 12.1], [0.27, 11.65]],
        [[0.27, 11.65], [0.0, 11.25]],
    ];
    f.strokes(on(0.0, 1.03), NAGLEE, &ankh, 0.16, GOLD);
    for side in [-1.0, 1.0] {
        for v in [3.9, 7.4, 10.9, 14.0] {
            if side < 0.0 && v > 13.9 {
                continue;
            }
            let c = PARK.at(FACE - 0.55, DOOR + side * v);
            for (r, y, finish) in [
                (0.62, [1.1, 1.5], MAROON),
                (0.48, [1.5, 5.4], PLAIN),
                (0.55, [5.4, 5.7], MAROON),
                (0.6, [5.7, 6.4], PLAIN),
                (0.66, [6.4, 6.7], MAROON),
            ] {
                f.turned(c, &[[r, y[0]], [r, y[1]]], 8, NAGLEE, finish);
            }
        }
        for v in [5.65, 9.15, 12.45] {
            f.pane(
                &sheet([-1.05, 1.05], [2.2, 5.6]),
                on(side * v, 0.03),
                NAGLEE,
                MAROON,
            );
            for (u, y) in [([-0.93, -0.06], [2.32, 4.4]), ([0.06, 0.93], [2.32, 4.4])] {
                f.pane(&sheet(u, y), on(side * v, 0.05), NAGLEE, ROOMS);
                f.pane(&sheet(u, [4.52, 5.48]), on(side * v, 0.05), NAGLEE, ROOMS);
            }
            f.pane(
                &sheet([-1.1, 1.1], [6.95, 7.6]),
                on(side * v, 0.03),
                NAGLEE,
                MAROON,
            );
        }
    }
}
