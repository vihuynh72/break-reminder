//! Trucks: a cab extruded across from its side profile, and a plain white
//! box or trailer in panels, with no lettering. Same frame as the cars'.

use super::*;

/// The panels of a box, two whites a shade apart so its length reads.
const PANELS: [Skin; 2] = [
    Skin(Surface::Trim, [0.83, 0.83, 0.81]),
    Skin(Surface::Trim, [0.79, 0.79, 0.78]),
];
const RAIL: Skin = Skin(Surface::Trim, [0.5, 0.51, 0.52]);
const AMBER: Skin = Skin(Surface::Trim, [0.75, 0.38, 0.05]);
/// How wide a panel is, m.
const PANEL: f32 = 1.22;

struct Truck {
    kind: Kind,
    /// The hood's and the cab's side outlines, up from the bottom of the
    /// nose and over to the back: how far back from the front of the box and
    /// how high, m, with each run's skin to the next point.
    hood: &'static [(f32, f32, Skin)],
    cab: &'static [(f32, f32, Skin)],
    /// Half the hood's and the cab's width, m.
    half: [f32; 2],
    /// The door's window: front, back, bottom and top.
    window: [f32; 4],
    /// The box: where it starts, its floor and its top.
    cargo: [f32; 3],
    wheel: f32,
    /// The steering axle, then the others, back from the front.
    axles: &'static [f32],
    /// The middle of the lamps, up from the ground.
    head: f32,
}

const BOX_TRUCK: Truck = Truck {
    kind: Kind::BoxTruck,
    hood: &[
        (0.12, 0.45, BLACK),
        (0.1, 0.72, BODY),
        (0.16, 1.18, BODY),
        (1.25, 1.42, BODY),
        (1.4, 1.42, BODY),
        (1.4, 0.45, BLACK),
    ],
    cab: &[
        (1.2, 0.45, BODY),
        (1.2, 1.42, GLASS),
        (1.95, 2.3, BODY),
        (2.3, 2.36, BODY),
        (2.85, 2.36, BODY),
        (2.85, 0.45, BLACK),
    ],
    half: [0.96, 1.02],
    window: [1.75, 2.65, 1.45, 2.15],
    cargo: [2.95, 0.95, 3.45],
    wheel: 0.43,
    axles: &[0.98, 5.55],
    head: 0.92,
};

const SEMI: Truck = Truck {
    kind: Kind::Semi,
    hood: &[
        (0.15, 0.4, BLACK),
        (0.1, 0.85, BODY),
        (0.18, 1.75, BODY),
        (1.75, 2.02, BODY),
        (1.9, 2.02, BODY),
        (1.9, 0.4, BLACK),
    ],
    cab: &[
        (1.7, 0.55, BODY),
        (1.7, 2.0, GLASS),
        (2.15, 2.85, BODY),
        (3.35, 3.75, BODY),
        (3.6, 3.75, BODY),
        (3.6, 0.55, BLACK),
    ],
    half: [0.86, 1.18],
    window: [2.25, 3.05, 1.85, 2.6],
    cargo: [4.35, 1.18, 4.05],
    wheel: 0.51,
    axles: &[1.05, 5.3, 6.6, 14.0, 15.25],
    head: 1.12,
};

fn truck(style: Style) -> &'static Truck {
    match style {
        Style::Semi => &SEMI,
        _ => &BOX_TRUCK,
    }
}

pub fn kind(style: Style) -> Kind {
    truck(style).kind
}

/// The top of its box, m.
pub fn top(style: Style) -> f32 {
    truck(style).cargo[2]
}

/// What the shader draws on it by its place (see [`super::plan`]): one row
/// of seats before a wall, and a door either side.
pub fn plan(style: Style) -> [Vec4; 4] {
    let t = truck(style);
    let front = t.kind.size().0 / 2.0;
    let [door, back, sill, head] = t.window.map(|s| s - front);
    [
        Vec4::new(
            t.cab[0].0 - front,
            t.cab[4].0 - front,
            sill + front,
            head + front,
        ),
        Vec4::new(t.half[1], back - 0.15, NO_ROW, 1.0),
        Vec4::new(door - 0.35, back + 0.05, NO_ROW, NO_ROW),
        Vec4::ZERO,
    ]
}

/// Its wheels, the steering pair first, and how far the first driven axle is
/// behind it.
pub fn wheels(style: Style) -> (Vec<Wheel>, f32) {
    let t = truck(style);
    let (length, width) = t.kind.size();
    let on = |&z: &f32| {
        [-1.0, 1.0].map(|side| Wheel {
            at: Vec3::new(side * track(width), t.wheel, z - length / 2.0),
            radius: t.wheel,
            side,
        })
    };
    (
        t.axles.iter().flat_map(on).collect(),
        t.axles[1] - t.axles[0],
    )
}

/// An outline extruded across, `half` meters either way. The outline is
/// convex, and its sides are painted.
fn extrude(body: &mut Body, outline: &[(f32, f32, Skin)], half: f32, front: f32) {
    let at = |x: f32, k: usize| {
        let (z, y, _) = outline[k % outline.len()];
        Vec3::new(x, y, z - front)
    };
    let n = outline.len();
    let middle = (0..n).map(|k| at(0.0, k)).sum::<Vec3>() / n as f32;
    for (k, &(_, _, skin)) in outline.iter().enumerate() {
        let pts = [at(-half, k), at(half, k), at(half, k + 1), at(-half, k + 1)];
        let out = (at(0.0, k) + at(0.0, k + 1)) / 2.0 - middle;
        body.face(skin, &pts, out);
    }
    for side in [-1.0, 1.0] {
        let pts: Vec<Vec3> = (0..n).map(|k| at(side * half, k)).collect();
        body.face(BODY, &pts, Vec3::X * side);
    }
}

/// Builds a truck; not `near`, without its small parts.
pub fn build(style: Style, near: bool) -> Body {
    let t = truck(style);
    let (length, width) = t.kind.size();
    let (front, side) = (length / 2.0, width / 2.0);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z - front);
    let mut body = Body::new(style);
    let b = &mut body;
    extrude(b, t.hood, t.half[0], front);
    extrude(b, t.cab, t.half[1], front);
    let (r, cab_back) = (t.wheel, t.cab[t.cab.len() - 1].0);

    // The box or the trailer, its sides in panels.
    let [from, floor, top] = t.cargo;
    let end = length - 0.02;
    let count = ((end - from) / PANEL).round() as usize;
    let z = |k: usize| from + (end - from) * k as f32 / count as f32;
    for k in 0..count {
        for x in [-side, side] {
            let quad = [
                v(x, floor, z(k)),
                v(x, floor, z(k + 1)),
                v(x, top, z(k + 1)),
                v(x, top, z(k)),
            ];
            b.face(PANELS[k % 2], &quad, Vec3::X * x);
        }
    }
    let across = |z: f32| {
        [
            v(-side, floor, z),
            v(side, floor, z),
            v(side, top, z),
            v(-side, top, z),
        ]
    };
    b.face(PANELS[0], &across(from), Vec3::NEG_Z);
    b.face(PANELS[1], &across(end), Vec3::Z);
    for (y, skin, out) in [(top, PANELS[0], Vec3::Y), (floor, BLACK, Vec3::NEG_Y)] {
        let quad = [
            v(-side, y, from),
            v(side, y, from),
            v(side, y, end),
            v(-side, y, end),
        ];
        b.face(skin, &quad, out);
    }

    // The frame, and what hangs from it.
    let mut slab = |skin: Skin, x: f32, y: [f32; 2], z: [f32; 2]| {
        cuboid(b, skin, v(-x, y[0], z[0]), v(x, y[1], z[1]));
    };
    let last = t.axles[t.axles.len() - 1];
    let tractor = if t.axles.len() > 2 {
        t.axles[2] + 0.6
    } else {
        end - 0.3
    };
    slab(BLACK, 0.45, [r, floor.min(1.05)], [t.axles[0], tractor]);
    slab(CHROME, t.half[0] + 0.14, [0.4, 0.68], [0.0, 0.16]);
    // The beam the rear lamps are set in, and the bar under it.
    slab(
        RAIL,
        side - 0.01,
        [floor - 0.24, floor],
        [end - 0.1, end - 0.005],
    );
    slab(BLACK, side - 0.1, [0.5, 0.62], [end - 0.16, end - 0.02]);
    if t.axles.len() > 2 {
        slab(BLACK, 0.5, [r, floor], [t.axles[3] - 0.6, last + 0.6]);
    }
    for x in [-1.0, 1.0] {
        let mut part = |skin: Skin, x0: f32, x1: f32, y: [f32; 2], z: [f32; 2]| {
            let (a, c) = (x * x0, x * x1);
            cuboid(b, skin, v(a.min(c), y[0], z[0]), v(a.max(c), y[1], z[1]));
        };
        // Fenders over the steering wheels, with the lamps in their noses.
        let (axle, wide) = (t.axles[0], side - 0.02);
        let (nose, inner) = (t.hood[1].0 + 0.05, t.half[0] - 0.05);
        let arch = 2.0 * r + 0.06;
        part(
            BODY,
            inner,
            wide,
            [arch, arch + 0.14],
            [nose, axle + r + 0.12],
        );
        part(BODY, inner, wide, [0.55, arch], [nose, axle - r - 0.06]);
        let lamp = [t.head - 0.1, t.head + 0.1];
        part(
            HEAD,
            wide - 0.34,
            wide - 0.1,
            lamp,
            [nose - 0.02, nose + 0.05],
        );
        let turn = if x < 0.0 { SIGNAL } else { RIGHT };
        part(
            turn,
            wide - 0.09,
            wide + 0.01,
            lamp,
            [nose - 0.02, nose + 0.12],
        );
        // Lamps in the rear sill.
        part(
            TAIL,
            side - 0.42,
            side - 0.16,
            [floor - 0.2, floor - 0.06],
            [end - 0.06, end + 0.01],
        );
        part(
            turn,
            side - 0.15,
            side - 0.03,
            [floor - 0.2, floor - 0.06],
            [end - 0.06, end + 0.01],
        );
        let [w0, w1, y0, y1] = t.window;
        let glass = [
            v(x * (t.half[1] + 0.004), y0, w0 - 0.3),
            v(x * (t.half[1] + 0.004), y0, w1),
            v(x * (t.half[1] + 0.004), y1, w1),
            v(x * (t.half[1] + 0.004), y1, w0),
        ];
        b.face(GLASS, &glass, Vec3::X * x);
        if !near {
            continue;
        }
        let mut part = |skin: Skin, x0: f32, x1: f32, y: [f32; 2], z: [f32; 2]| {
            let (a, c) = (x * x0, x * x1);
            cuboid(b, skin, v(a.min(c), y[0], z[0]), v(a.max(c), y[1], z[1]));
        };
        // Mirrors, a step with the tank behind it, and the box's lower rail.
        part(
            BLACK,
            t.half[1] + 0.12,
            t.half[1] + 0.3,
            [y0, y1 - 0.05],
            [w0 - 0.35, w0 - 0.27],
        );
        part(
            BLACK,
            t.half[1],
            t.half[1] + 0.14,
            [y0 + 0.2, y0 + 0.24],
            [w0 - 0.33, w0 - 0.29],
        );
        part(
            CHROME,
            t.half[1] - 0.45,
            t.half[1] - 0.02,
            [0.5, 0.95],
            [cab_back - 1.05, cab_back + 0.1],
        );
        part(
            RAIL,
            side - 0.02,
            side + 0.012,
            [floor - 0.04, floor + 0.1],
            [from, end],
        );
        part(
            RAIL,
            side - 0.02,
            side + 0.012,
            [top - 0.08, top + 0.01],
            [from, end],
        );
        if t.axles.len() > 2 {
            // The exhaust stack and the trailer's legs.
            part(
                CHROME,
                0.95,
                1.08,
                [1.0, 3.7],
                [cab_back + 0.12, cab_back + 0.25],
            );
            part(
                BLACK,
                0.75,
                0.87,
                [0.35, floor],
                [t.axles[2] + 1.3, t.axles[2] + 1.42],
            );
        }
        // A post of the bar at the back.
        part(
            BLACK,
            side - 0.62,
            side - 0.52,
            [0.6, floor - 0.2],
            [end - 0.13, end - 0.05],
        );
        part(
            BLACK,
            0.55,
            side - 0.03,
            [0.25, floor - 0.2],
            [last + r + 0.12, last + r + 0.14],
        );
    }
    if near {
        // The grille, the plate, and the seam and bars of the rear doors.
        let grille = [t.head + 0.35 - 0.6, t.hood[2].1 - 0.15];
        let mut slab = |skin: Skin, x: [f32; 2], y: [f32; 2], z: [f32; 2]| {
            cuboid(b, skin, v(x[0], y[0], z[0]), v(x[1], y[1], z[1]));
        };
        let nose = t.hood[1].0;
        slab(
            CHROME,
            [-0.55, 0.55],
            [grille[0] - 0.05, grille[1] + 0.05],
            [nose - 0.01, nose + 0.1],
        );
        slab(GRILLE, [-0.5, 0.5], grille, [nose - 0.03, nose + 0.1]);
        slab(
            PLATE,
            [-0.15, 0.15],
            [0.63, 0.78],
            [end - 0.02, end + 0.005],
        );
        // The visor over the windshield, and the lamps on the roof's edge.
        let ((foot, low, _), (brow, high, _)) = (t.cab[1], t.cab[2]);
        let (z, y) = (foot.lerp(brow, 0.92), low.lerp(high, 0.92));
        slab(
            BLACK,
            [-t.half[1], t.half[1]],
            [y, y + 0.03],
            [z - 0.22, z + 0.02],
        );
        for x in [-0.85, -0.22, 0.0, 0.22, 0.85] {
            slab(
                AMBER,
                [x - 0.05, x + 0.05],
                [high, high + 0.05],
                [brow + 0.02, brow + 0.12],
            );
        }
        if t.axles.len() > 2 {
            // Two doors, each with its bars.
            slab(
                DARK,
                [-0.01, 0.01],
                [floor, top - 0.08],
                [end - 0.02, end + 0.012],
            );
            for x in [-0.75, -0.3, 0.3, 0.75] {
                let y = [floor, top - 0.1];
                slab(RAIL, [x - 0.02, x + 0.02], y, [end - 0.02, end + 0.018]);
            }
        } else {
            // A door that rolls up, in a frame.
            for x in [-1.0, 1.0f32] {
                let (a, b) = (x * (side - 0.13), x * side);
                slab(
                    RAIL,
                    [a.min(b), a.max(b)],
                    [floor, top],
                    [end - 0.02, end + 0.02],
                );
            }
            slab(
                RAIL,
                [-side, side],
                [top - 0.22, top],
                [end - 0.02, end + 0.02],
            );
            for k in 1..6 {
                let y = floor + (top - 0.22 - floor) * k as f32 / 6.0;
                slab(
                    RAIL,
                    [0.13 - side, side - 0.13],
                    [y - 0.022, y + 0.022],
                    [end - 0.02, end + 0.012],
                );
            }
        }
        // Marker lamps over the doors, and striped tape along the sill.
        for x in [-0.92 * side, -0.25, 0.0, 0.25, 0.92 * side] {
            slab(
                RED,
                [x - 0.06, x + 0.06],
                [top - 0.09, top - 0.05],
                [end, end + 0.035],
            );
        }
        for k in 0..8 {
            let x = side * (k as f32 / 4.0 - 1.0);
            let skin = if k % 2 == 0 { RED } else { CLEAR };
            slab(
                skin,
                [x, x + side / 4.0],
                [floor, floor + 0.05],
                [end, end + 0.025],
            );
        }
    }
    body
}
