//! Tower Hall (George Sellon and Edward Hemmings, 1910) and the Morris
//! Dailey Auditorium inside it, at the middle of San José State University:
//! a stucco tower with buttressed corners under a steep red tile roof with
//! gables, at the west corner of two-storey wings with red tile roofs
//! round the auditorium. The tower's wings face two lawns, one toward
//! San Fernando Street and one toward 4th Street; the main door is under a
//! gabled porch with five arched windows on the south-west front.
//!
//! Sources: the outline is the county's, as the pack has it, which puts
//! the top of the tower at 26.4 m. The heights of the tower (25.4 m),
//! wings (11.0 m), auditorium (12.7 m) and stage (13.2 m) are those of
//! OpenStreetMap's building parts (ways 25774628 and 973338171 to
//! 973338175; © OpenStreetMap contributors, ODbL). Wikipedia's "Tower Hall
//! (San Jose State University)" gives the date and style. The rest is by
//! eye from photographs on Wikimedia Commons, for shape and color only.

use super::kit::{arch, dir, rect, Finish, Kit, Room, Shapes};
use super::trim::bands;
use super::{Landmark, Replace};

pub const TOWER_HALL: Landmark = Landmark {
    name: "Tower Hall",
    // The Morris Dailey Auditorium, OpenStreetMap node 368171539.
    at: (37.3352979, -121.8831438),
    replaces: &[Replace::Named("Tower Hall")],
    bounds: [[-42.0, -1.5, -19.0], [20.0, 27.0, 30.0]],
    build,
};

/// The light grey stucco of every wall, rough and mottled. A little greener
/// and bluer than the wall looks, because the sun here warms it: in sun it
/// draws the light neutral grey, as light, that the photographs show.
const STUCCO: Finish = Finish::Stucco(0xB7C0BD);
/// The auditorium's walls, rising above the wings.
const HALL: Finish = Finish::Stucco(0xAEB6B4);
/// The tile ends along the eaves, the joints between them, and the
/// rolls of tile up the gables' edges.
const EAVE_TILE: Finish = Finish::Panels {
    rgb: 0xA8604E,
    size: [0.25, 0.3],
    joint: 0.05,
    tone: 0.5,
};
const RAKE: Finish = Finish::Paint(0xA25A46, 0.8, 0.0);
/// The sashes' muntins, and the joints of the brick and tile rings round
/// the arched windows.
const MUNTIN: Finish = Finish::Ink {
    rgb: 0xE4DED0,
    under: 0x3A4044,
    rough: 0.6,
    metal: 0.0,
};
const VOUSSOIR: Finish = Finish::Ink {
    rgb: 0xC8A070,
    under: 0x7A3E32,
    rough: 0.8,
    metal: 0.0,
};
/// Red clay tile.
const TILE: Finish = Finish::Tile(0xA8604E);
/// The dark red brick and tile of the trim, balconies and base.
const BRICK: Finish = Finish::Paint(0x7A3E32, 0.85, 0.0);
/// The windows' glass, onto offices.
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x3A4044,
    floor: 3.7,
    ground: 3.7,
};
const ROOF: Finish = Finish::Deck(0);
/// The lighter tile ring round the door, the shadow deep in its arch, the
/// golden wood of its leaves and their panels' shadow lines, its
/// fanlight's glass onto the foyer, and the handrails' iron.
const TILE_RING: Finish = Finish::Paint(0xB0603E, 0.8, 0.0);
const SHADE: Finish = Finish::Paint(0x3A2E28, 0.9, 0.0);
const GOLD: Finish = Finish::Paint(0xB8893F, 0.45, 0.35);
const GOLD_SHADE: Finish = Finish::Ink {
    rgb: 0x6A4A22,
    under: 0xB8893F,
    rough: 0.6,
    metal: 0.1,
};
const FANLIGHT: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x3A4044,
    floor: 3.7,
    ground: 3.7,
};
const IRON: Finish = Finish::Paint(0x2A2A2A, 0.5, 0.4);

/// The bearing of the campus grid, the length of the lawn front.
const GRID: f64 = 148.6;
/// The bearing the lawn front faces, south-west.
const FRONT: f64 = GRID + 90.0;
/// The north-west faces and the back.
const NORTH: f64 = GRID + 180.0;
const BACK: f64 = GRID - 90.0;

/// The tower's middle as [a, b] (see [`p`]) and its side; its faces are
/// half a side from the middle.
const TOWER: [f64; 2] = [-17.4, 28.9];
const SIDE: f64 = 8.6;
/// Where its walls end and its gables start.
const EAVE: f64 = 20.2;

/// A point `a` m along the grid (south-south-east) and `b` m toward the
/// front (west-south-west) from the auditorium.
fn p(a: f64, b: f64) -> [f64; 2] {
    let v = dir(GRID) * a + dir(FRONT) * b;
    [v.x, v.y]
}

/// The rectangle over `a` and `b`, each [from, to].
fn block([a0, a1]: [f64; 2], [b0, b1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        p((a0 + a1) / 2.0, (b0 + b1) / 2.0),
        [a1 - a0, b1 - b0],
        GRID,
    )
}

/// A wing over `a` and `b` with walls to the eaves and a hipped tile roof
/// to the ridge, `rise` = [eaves, ridge].
fn wing(s: &mut Shapes, [a0, a1]: [f64; 2], [b0, b1]: [f64; 2], rise: [f64; 2]) {
    let (middle, size) = (p((a0 + a1) / 2.0, (b0 + b1) / 2.0), [a1 - a0, b1 - b0]);
    s.hipped(middle, size, GRID, rise, STUCCO, TILE);
    eaves(s, &block([a0, a1], [b0, b1]), rise[0]);
}

/// The course of tile ends standing out under the eaves round `outline`,
/// its top at `eave`.
fn eaves(s: &mut Shapes, outline: &[[f64; 2]], eave: f64) {
    bands(s, outline, [eave - 0.3, eave], 0.5, -0.25, EAVE_TILE);
}

/// The rolls of tile up both edges of a gable whose eaves are `eave` m up
/// at `left` and `right` and whose ridge is `ridge` m up at `top`, [a, b]
/// each, on a face looking `facing`.
fn rakes(s: &mut Shapes, [left, right, top]: [[f64; 2]; 3], [eave, ridge]: [f64; 2], facing: f64) {
    let out = dir(facing) * 0.12;
    let at = |[a, b]: [f64; 2], y: f64| {
        let q = p(a, b);
        [q[0] + out.x, y, q[1] + out.y]
    };
    for side in [left, right] {
        s.bar(at(side, eave - 0.1), at(top, ridge + 0.1), 0.3, RAKE);
    }
}

/// A box `size` = [width, depth] m standing out from the wall at `on`,
/// facing `facing`, from `from` to `to` m up.
fn slab(
    s: &mut Shapes,
    on: [f64; 2],
    facing: f64,
    [width, out]: [f64; 2],
    [from, to]: [f64; 2],
    finish: Finish,
) {
    // A tenth of a meter of it is in the wall, so it meets it with no seam.
    let c = dir(facing) * (out - 0.1) / 2.0;
    let outline = rect(
        [on[0] + c.x, on[1] + c.y],
        [width, out + 0.1],
        facing + 90.0,
    );
    s.extrude(&outline, from, to, finish, finish);
}

/// A window `width` m wide from `from` to `to` m up in the wall at `on`
/// facing `facing`, with a round head over that if `arched`, in a brick
/// frame if `framed`.
fn window(
    s: &mut Shapes,
    on: [f64; 2],
    facing: f64,
    width: f64,
    [from, to]: [f64; 2],
    arched: bool,
    framed: bool,
) {
    let w = width;
    let place = |d: f64| {
        let c = dir(facing) * d;
        [on[0] + c.x, 0.0, on[1] + c.y]
    };
    if !arched {
        slab(s, on, facing, [w, 0.08], [from, to], GLASS);
        if framed {
            let lip = 0.18 * w.max(1.0);
            slab(
                s,
                on,
                facing,
                [w + 2.0 * lip, 0.04],
                [from - lip, to + lip],
                BRICK,
            );
        }
        return;
    }
    // As deep as a slab's: a tenth of a meter in the wall, 0.08 m out.
    s.upright(
        &arch(w, [from, to], w / 2.0),
        place(-0.01),
        facing,
        0.18,
        GLASS,
    );
    let half = w / 2.0;
    let mut lines = Vec::new();
    if w >= 0.7 {
        // Small panes: three across, a bar every 0.45 m up, and bars
        // radiating in the arched head.
        for x in [-w / 6.0, w / 6.0] {
            lines.push([[x, from], [x, to]]);
        }
        let rows = ((to - from) / 0.45).round().max(1.0);
        for k in 1..rows as usize {
            let y = from + (to - from) * k as f64 / rows;
            lines.push([[-half, y], [half, y]]);
        }
        lines.push([[-half, to], [half, to]]);
        for degrees in [45.0f64, 90.0, 135.0] {
            let (sin, cos) = degrees.to_radians().sin_cos();
            lines.push([[0.0, to], [cos * half, to + sin * half]]);
        }
    }
    s.strokes(place(0.1), facing, &lines, 0.035, MUNTIN);
    if framed {
        // A ring of brick round a ring of lighter tile, their joints
        // radiating round the head.
        let lip = 0.18 * w.max(1.0);
        let outer = w + 2.0 * lip;
        s.upright(
            &arch(outer, [from - lip, to], outer / 2.0),
            place(-0.01),
            facing,
            0.12,
            BRICK,
        );
        let inner = w + lip;
        s.upright(
            &arch(inner, [from - lip / 2.0, to], inner / 2.0),
            place(-0.01),
            facing,
            0.15,
            TILE_RING,
        );
        let joints: Vec<[[f64; 2]; 2]> = (1..12)
            .map(|k| {
                let (sin, cos) = (std::f64::consts::PI * k as f64 / 12.0).sin_cos();
                let r = |r: f64| [cos * r, to + sin * r];
                [r(half + 0.02), r(outer / 2.0 - 0.02)]
            })
            .collect();
        s.strokes(place(0.08), facing, &joints, 0.04, VOUSSOIR);
    }
}

/// An arched window on each floor of a wing at each of `points` [a, b],
/// in a wall facing `facing`.
fn bays(s: &mut Shapes, facing: f64, points: &[[f64; 2]]) {
    for &[a, b] in points {
        window(s, p(a, b), facing, 0.9, [1.2, 3.4], true, false);
        window(s, p(a, b), facing, 0.9, [4.9, 6.5], true, false);
    }
}

fn build(kit: &mut Kit) {
    tower(kit);
    wings(kit);
    auditorium(kit);
    entrance(kit);
}

/// The auditorium's door in the porch: a pair of golden wooden leaves
/// under a fanlight, deep in rings of brick and tile that step in to it,
/// up three brick steps between handrails.
fn entrance(kit: &mut Kit) {
    const SILL: f64 = 0.45;
    const SPRING: f64 = 2.6;
    const FACE: f64 = 30.4;
    let at = |out: f64, y: f64| {
        let [x, z] = p(0.0, FACE + out);
        [x, y, z]
    };
    let f = &mut kit.fine;
    // The rings, the widest furthest back, each standing a little proud
    // of the one behind, down to the shadow of the reveal.
    // Their tops stop under the porch's windows.
    for (k, (width, rise, finish)) in [
        (4.6, 1.9, BRICK),
        (4.0, 1.8, TILE_RING),
        (3.4, 1.7, BRICK),
        (2.8, 1.4, SHADE),
    ]
    .into_iter()
    .enumerate()
    {
        let ring = arch(width, [SILL, SPRING], rise);
        f.upright(&ring, at(0.04 + 0.06 * k as f64, 0.0), FRONT, 0.06, finish);
    }
    // The outer rings' joints, radiating round the head as the photographs'
    // patterned brick and tile do: from the inner brick ring's edge, a
    // circle of 1.7 m about the springing, out to just inside the outer
    // ring's, whose circle of 2.34 m stands 0.44 m lower.
    let joints: Vec<[[f64; 2]; 2]> = (2..17)
        .map(|k| {
            let (sin, cos) = (std::f64::consts::PI * f64::from(k) / 18.0).sin_cos();
            let centre = SPRING - 0.44;
            // How far out this way from the outer ring's middle the inner
            // ring's edge lies.
            let along = 0.44 * sin;
            let inner = along + (along * along - 0.44 * 0.44 + 1.72 * 1.72).sqrt();
            let point = |r: f64| [cos * r, centre + sin * r];
            [point(inner), point(2.28)]
        })
        .collect();
    f.strokes(at(0.12, 0.0), FRONT, &joints, 0.05, VOUSSOIR);
    // The leaves, their meeting stile and panels, and the fanlight.
    let leaves = [[-1.1, SILL], [1.1, SILL], [1.1, SPRING], [-1.1, SPRING]];
    f.upright(&leaves, at(0.28, 0.0), FRONT, 0.06, GOLD);
    f.door_drawn(at(0.28, SILL), FRONT, 2.2);
    f.steps_foot(p(0.0, FACE + 1.05), FRONT, 5.2);
    let fan = arch(2.2, [SPRING, SPRING], 1.1);
    f.upright(&fan, at(0.28, 0.0), FRONT, 0.06, FANLIGHT);
    let lines = [
        [[0.0, SILL], [0.0, SPRING]],
        [[-1.1, SPRING], [1.1, SPRING]],
        [[-0.85, 0.75], [-0.25, 0.75]],
        [[0.25, 0.75], [0.85, 0.75]],
        [[-0.85, 1.5], [-0.25, 1.5]],
        [[0.25, 1.5], [0.85, 1.5]],
        [[-0.85, 0.75], [-0.85, 2.35]],
        [[-0.25, 0.75], [-0.25, 2.35]],
        [[0.25, 0.75], [0.25, 2.35]],
        [[0.85, 0.75], [0.85, 2.35]],
        [[-0.85, 2.35], [-0.25, 2.35]],
        [[0.25, 2.35], [0.85, 2.35]],
    ];
    f.strokes(at(0.33, 0.0), FRONT, &lines, 0.04, GOLD_SHADE);
    // Three brick steps up to the sill, and a rail each side.
    for k in 1..=3 {
        let deep = 0.35 * f64::from(4 - k);
        let step = block([-2.6, 2.6], [FACE, FACE + deep]);
        kit.body
            .extrude(&step, 0.0, 0.15 * f64::from(k), BRICK, BRICK);
    }
    kit.solid(&block([-2.6, 2.6], [FACE, FACE + 1.05]));
    let f = &mut kit.fine;
    for a in [-1.7, 1.7] {
        let rail = |b: f64, y: f64| {
            let [x, z] = p(a, b);
            [x, y, z]
        };
        f.bar(rail(FACE + 1.45, 0.95), rail(FACE + 0.3, 1.4), 0.05, IRON);
        for (b, y) in [(FACE + 1.45, 0.0), (FACE + 0.3, 0.45)] {
            f.bar(rail(b, y), rail(b, y + 0.95), 0.05, IRON);
        }
    }
}

/// The tower: walls to 20 m with a buttress at each corner rising past
/// them to a point, a gable to the north-west and south-east with three
/// arched windows over a balcony, an oriel under a tiled hood on the
/// other two faces, and three tall windows at the foot of the front.
fn tower(kit: &mut Kit) {
    let [ta, tb] = TOWER;
    let h = SIDE / 2.0;
    let b = &mut kit.body;
    b.gabled(p(ta, tb), [SIDE, SIDE], GRID, [EAVE, 26.0], STUCCO, TILE);
    for (a, facing) in [(ta - h, NORTH), (ta + h, GRID)] {
        let edge = [[a, tb - h], [a, tb + h], [a, tb]];
        rakes(&mut kit.fine, edge, [EAVE, 26.0], facing);
    }
    let b = &mut kit.body;
    for (da, db) in [(-h, -h), (-h, h), (h, -h), (h, h)] {
        let corner = p(ta + da, tb + db);
        b.extrude(&rect(corner, [2.4, 2.4], GRID), 0.0, 9.0, STUCCO, STUCCO);
        b.hipped(corner, [1.8, 1.8], GRID, [21.2, 22.8], STUCCO, STUCCO);
    }
    let plinth = block([ta - h - 0.2, ta + h + 0.2], [tb - h - 0.2, tb + h + 0.2]);
    b.extrude(&plinth, 0.0, 0.9, BRICK, BRICK);
    // The plinth round the tower and the buttresses' feet stand on the
    // ground.
    kit.solid(&plinth);
    for (da, db) in [(-h, -h), (-h, h), (h, -h), (h, h)] {
        kit.solid(&rect(p(ta + da, tb + db), [2.4, 2.4], GRID));
    }

    let f = &mut kit.fine;
    // The gables, north-west and south-east.
    for (a, facing) in [(ta - h, NORTH), (ta + h, GRID)] {
        for k in [-1.1, 0.0, 1.1] {
            window(f, p(a, tb + k), facing, 0.75, [19.0, 20.9], true, true);
        }
        slab(f, p(a, tb), facing, [3.8, 0.7], [17.8, 18.7], BRICK);
    }
    // The oriels, front and back.
    for (b, facing) in [(tb + h, FRONT), (tb - h, BACK)] {
        let face = |out: f64| {
            let d = dir(facing) * out;
            let q = p(ta, b);
            [q[0] + d.x, q[1] + d.y]
        };
        slab(f, face(0.0), facing, [2.8, 1.0], [15.4, 18.6], STUCCO);
        slab(f, face(0.0), facing, [3.4, 1.5], [18.6, 18.95], TILE);
        slab(f, face(0.0), facing, [3.0, 1.2], [15.0, 15.4], BRICK);
        for k in [-0.6, 0.6] {
            let side = dir(facing + 90.0) * k;
            let q = face(1.0);
            window(
                f,
                [q[0] + side.x, q[1] + side.y],
                facing,
                0.55,
                [15.9, 17.6],
                true,
                false,
            );
        }
    }
    // Tall windows at the foot of the lawn faces, in a panel of brick.
    slab(f, p(ta, tb + h), FRONT, [3.9, 0.04], [1.2, 8.3], BRICK);
    slab(f, p(ta - h, tb), NORTH, [3.9, 0.04], [1.2, 8.3], BRICK);
    for k in [-1.15, 0.0, 1.15] {
        window(f, p(ta + k, tb + h), FRONT, 0.75, [1.6, 7.4], true, false);
        window(f, p(ta - h, tb + k), NORTH, 0.75, [1.6, 7.4], true, false);
    }
}

/// The wings round the auditorium: the front on the lawn with its gabled
/// porch and a cupola behind it, the north-west wing and the south-east
/// wing with a second cupola, all two storeys under red tile.
fn wings(kit: &mut Kit) {
    // The front, from in the tower, where its hipped end is hidden, to the
    // south corner; behind the tower, and the north-west wing; the
    // south-east wing and the block at the south corner.
    for (a, b, rise) in [
        ([-18.5, 14.8], [19.4, 30.0], [8.0, 10.6]),
        ([-21.4, -13.6], [10.7, 25.0], [8.0, 10.4]),
        ([-15.4, -9.2], [-9.3, 20.0], [8.0, 9.8]),
        ([10.0, 15.2], [-9.0, 19.8], [8.0, 9.6]),
        ([10.4, 19.3], [11.1, 24.1], [8.0, 10.4]),
    ] {
        wing(&mut kit.body, a, b, rise);
        kit.solid(&block(a, b));
    }
    // The porch, its ridge running back from the front to the auditorium,
    // where its back gable is hidden.
    let (porch, size) = (p(0.0, 24.9), [11.0, 12.9]);
    let b = &mut kit.body;
    b.gabled(porch, size, FRONT, [8.4, 11.4], STUCCO, TILE);
    let edge = [[-6.45, 30.4], [6.45, 30.4], [0.0, 30.4]];
    rakes(&mut kit.fine, edge, [8.4, 11.4], FRONT);
    let b = &mut kit.body;
    // Cupolas, one behind the porch and one at the south corner, rising
    // out of the wings' roofs.
    for (c, side, rise) in [
        (p(9.2, 22.0), 3.4, [12.6, 14.4]),
        (p(16.0, 14.5), 3.0, [12.2, 13.8]),
    ] {
        b.extrude(&rect(c, [side, side], GRID), 8.0, rise[0], STUCCO, ROOF);
        let eaves = [side + 0.4, side + 0.4];
        b.roof(c, eaves, GRID, rise, true, [TILE, STUCCO]);
    }

    let f = &mut kit.fine;
    // A base of patterned tile along the front.
    let bases = [
        block([-13.6, 14.9], [29.0, 30.1]),
        block([-6.55, 6.55], [29.0, 30.5]),
    ];
    for base in &bases {
        f.extrude(base, 0.0, 0.8, BRICK, BRICK);
    }
    // The porch: five arched windows over its door.
    for k in [-4.4, -2.2, 0.0, 2.2, 4.4] {
        window(f, p(k, 30.4), FRONT, 1.15, [4.6, 6.4], true, true);
    }
    // Between the tower and the porch: a balcony and small windows.
    slab(f, p(-9.8, 30.0), FRONT, [3.2, 0.6], [4.0, 4.9], BRICK);
    for k in [-0.9, 0.0, 0.9] {
        window(f, p(-9.8 + k, 30.0), FRONT, 0.6, [5.1, 6.4], true, false);
    }
    window(f, p(-11.6, 30.0), FRONT, 0.8, [1.2, 3.0], false, false);
    window(f, p(-8.0, 30.0), FRONT, 1.2, [0.3, 2.6], true, true);
    bays(f, FRONT, &[[9.0, 30.0], [11.6, 30.0], [17.0, 24.1]]);
    // The cupolas' vents.
    window(f, p(9.2, 23.7), FRONT, 0.9, [10.6, 11.6], true, true);
    window(f, p(16.0, 16.0), FRONT, 0.8, [10.4, 11.3], true, true);
    // The north-west faces, toward San Fernando Street.
    let north = [-6.5, -2.5, 1.5, 5.5].map(|b| [-15.4, b]);
    bays(f, NORTH, &north);
    bays(f, NORTH, &[[-21.4, 13.5], [-21.4, 18.5]]);
    // The south-east faces.
    let south = [-5.5, -1.0, 3.5, 8.0].map(|b| [15.2, b]);
    bays(f, GRID, &south);
    bays(f, GRID, &[[19.3, 14.0], [19.3, 17.5], [19.3, 21.0]]);
    kit.solid(&rect(porch, size, FRONT));
    for base in &bases {
        kit.solid(base);
    }
}

/// The Morris Dailey Auditorium: a flat-roofed hall above the wings, with
/// the stage house and a low block behind.
fn auditorium(kit: &mut Kit) {
    for (a, b, top, walls) in [
        ([-9.6, 10.4], [-9.4, 19.8], 12.7, HALL),
        ([-8.0, 8.2], [-15.8, -9.0], 13.2, HALL),
        ([8.0, 10.3], [-15.8, -8.8], 4.6, STUCCO),
    ] {
        kit.body.extrude(&block(a, b), 0.0, top, walls, ROOF);
        kit.solid(&block(a, b));
    }
}
