//! The Central Classroom Building of San José State University, on the
//! west side of Paseo de César Chávez: a long two-storey range of white
//! stucco under a hipped roof of red tile, with rows of tall white-framed
//! double-hung windows; on its west side a gabled pavilion with three tall
//! arched windows of white louvred sashes framed in tile, with tile insets
//! where they spring, over panels of blue tile and a roundel in its gable,
//! a north wing, and a square tower under a hipped tile cap with twin
//! arched openings and a small balcony at the top, a glass door deep in a
//! round-arched recess at its foot and a slim turret rising beside it.
//!
//! Sources: the outline and the height of the roof, 12.01 m, are
//! OpenStreetMap's way 25774674 (© OpenStreetMap contributors, ODbL),
//! simplified to half a meter. The tower, the pavilion, the windows and the
//! colors are by eye from the photographs "Central Classroom Building (San
//! José State University) - DSC03921.JPG" and "- DSC03925.JPG" on
//! Wikimedia Commons, measured against the two floors, for shape and color
//! only.

use super::kit::{arch, dir, rect, Finish, Kit, Room};
use super::trim::bands;
use super::{Landmark, Replace};

pub const CENTRAL_CLASSROOM: Landmark = Landmark {
    name: "Central Classroom Building",
    // The middle of OpenStreetMap's outline.
    at: (37.335523, -121.881924),
    replaces: &[Replace::Named("Central Classroom Building")],
    bounds: [[-37.5, -1.5, -50.0], [40.0, 20.0, 50.0]],
    build,
};

/// White stucco, a little cool because the sun warms it.
const STUCCO: Finish = Finish::Stucco(0xEDEDE8);
const TILE: Finish = Finish::Tile(0xA85C42);
/// The tile framing the pavilion's arched windows, and the blue tile under
/// them.
const TRIM: Finish = Finish::Paint(0xA65A3E, 0.8, 0.0);
const BLUE: Finish = Finish::Paint(0x3E5E86, 0.6, 0.0);
/// Glass that gives back the sky onto classrooms, and the door's onto the
/// hall; the white of the sashes and frames, the pavilion's white louvred
/// sashes and the shadow in the door's recess.
const GLASS: Finish = Finish::Glass {
    room: Room::Classroom,
    tint: 0x46525C,
    floor: 4.1,
    ground: 4.1,
};
const DOOR_GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x46525C,
    floor: 4.1,
    ground: 4.1,
};
const SASH: Finish = Finish::Paint(0xF2F1EC, 0.6, 0.0);
/// The sashes' white muntins, fading into the glass where too thin to see.
const MUNTIN: Finish = Finish::Ink {
    rgb: 0xF2F1EC,
    under: 0x5A646C,
    rough: 0.6,
    metal: 0.0,
};
const LOUVRES: Finish = Finish::Slats(0xEEEDE8, 0.6, 0.0);
const SHADE: Finish = Finish::Paint(0x6E6A62, 0.9, 0.0);
const IRON: Finish = Finish::Paint(0x24272A, 0.5, 0.4);
const ROOF: Finish = Finish::Deck(0);

/// The campus grid toward 10th Street (east, across the paseo) and toward
/// San Salvador Street (along the range).
const ALONG: f64 = 58.6;
const SOUTH: f64 = ALONG + 90.0;
const WEST: f64 = ALONG + 180.0;
/// The range's west and east faces, its ends, eaves and ridge.
const BACK: f64 = -1.4;
const FACE: f64 = 17.3;
const ENDS: [f64; 2] = [-44.6, 44.6];
const EAVE: f64 = 8.6;
const RIDGE: f64 = 12.0;
/// How far the eaves stand out past the walls, deep as the photograph
/// shows them.
const OVERHANG: f64 = 0.9;
/// The tile ends along the eaves, and the joints between them.
const EAVE_TILE: Finish = Finish::Panels {
    rgb: 0xA85C42,
    size: [0.25, 0.25],
    joint: 0.05,
    tone: 0.5,
};
/// The tower's span across and along the range, its eaves and its cap.
const TOWER_U: [f64; 2] = [-7.4, -0.4];
const TOWER_V: [f64; 2] = [17.4, 24.4];
const TOWER_EAVE: f64 = 14.8;

/// The point `u` m toward the paseo and `v` m toward San Salvador Street
/// from OpenStreetMap's middle.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * u + dir(SOUTH) * v;
    [p.x, p.y]
}

fn on(u: f64, y: f64, v: f64) -> [f64; 3] {
    let [x, z] = at(u, v);
    [x, y, z]
}

fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        at((u0 + u1) / 2.0, (v0 + v1) / 2.0),
        [u1 - u0, v1 - v0],
        ALONG,
    )
}

fn middle([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> [f64; 2] {
    at((u0 + u1) / 2.0, (v0 + v1) / 2.0)
}

fn build(kit: &mut Kit) {
    range(kit);
    pavilion(kit);
    tower(kit);
}

/// Walls over `u` and `v` to `eave` under a hipped tile roof to `ridge`
/// whose eaves overhang them by [`OVERHANG`] at the same pitch, with the
/// ridge along `bearing`.
fn hipped(kit: &mut Kit, u: [f64; 2], v: [f64; 2], bearing: f64, [eave, ridge]: [f64; 2]) {
    let outline = block(u, v);
    kit.body.extrude(&outline, 0.0, eave, STUCCO, ROOF);
    kit.solid(&outline);
    let (along, across) = if bearing == SOUTH {
        (v[1] - v[0], u[1] - u[0])
    } else {
        (u[1] - u[0], v[1] - v[0])
    };
    let drop = OVERHANG * (ridge - eave) / (across / 2.0);
    let size = [along + 2.0 * OVERHANG, across + 2.0 * OVERHANG];
    kit.body.roof(
        middle(u, v),
        size,
        bearing,
        [eave - drop, ridge],
        true,
        [TILE, STUCCO],
    );
    // The course of tile ends along the eaves' edge, all a driver sees of
    // the roof from the walks below it.
    let edge = rect(middle(u, v), size.map(|d| d - 0.24), bearing);
    let foot = eave - drop;
    bands(
        &mut kit.fine,
        &edge,
        [foot - 0.25, foot],
        0.24,
        -0.12,
        EAVE_TILE,
    );
}

/// The range and its north wing under hipped tile, the lean-to along the
/// south half of its west face, and their windows.
fn range(kit: &mut Kit) {
    hipped(kit, [BACK, FACE], ENDS, SOUTH, [EAVE, RIDGE]);
    hipped(kit, [-14.6, BACK], [ENDS[0], -35.7], ALONG, [8.0, 10.4]);
    // The lean-to's back half is hidden in the range under its roof.
    let lean = ([-6.0, BACK], [TOWER_V[1], 44.4]);
    kit.body
        .extrude(&block(lean.0, lean.1), 0.0, 7.9, STUCCO, ROOF);
    kit.body.roof(
        at(BACK, (lean.1[0] + lean.1[1]) / 2.0),
        [lean.1[1] - lean.1[0], 2.0 * (BACK + 6.5)],
        SOUTH,
        [7.9, EAVE],
        true,
        [TILE, STUCCO],
    );
    kit.solid(&block(lean.0, lean.1));

    // Windows on both floors: the paseo face, the west faces either side
    // of the pavilion and tower, the ends.
    for v in (0..20).map(|k| -41.8 + 4.4 * k as f64) {
        window(kit, [FACE, v], ALONG);
    }
    for v in [-27.0, -22.6, -18.2, -13.8, -9.4, -5.0, -0.6, 3.8] {
        window(kit, [BACK, v], WEST);
    }
    for v in [27.6, 31.8, 36.0, 40.2] {
        window(kit, [-6.0, v], WEST);
    }
    for v in [-42.6, -38.0] {
        window(kit, [-14.6, v], WEST);
    }
    for u in [-11.0, -6.0, 2.0, 6.0, 10.0, 14.0] {
        window(kit, [u, ENDS[0]], ALONG - 90.0);
    }
    for u in [-3.0, 2.0, 6.5, 11.0, 15.0] {
        window(kit, [u, ENDS[1]], SOUTH);
    }
}

/// A tall double-hung window on each floor in the wall at `[u, v]` facing
/// `facing`: a white frame round glass, its two sashes six panes each,
/// three across and two up, split by white muntins and a heavier meeting
/// rail drawn on the glass.
fn window(kit: &mut Kit, [u, v]: [f64; 2], facing: f64) {
    let f = &mut kit.fine;
    let out = dir(facing);
    let c = at(u, v);
    for sill in [0.9, 5.0] {
        for (depth, [w, from, to], finish) in [
            (0.06, [1.3, sill, sill + 2.25], SASH),
            (0.08, [1.12, sill + 0.09, sill + 2.16], GLASS),
        ] {
            // From just inside the wall out to `depth`.
            let mid = (depth - 0.03) / 2.0;
            let p = [c[0] + out.x * mid, c[1] + out.y * mid];
            f.extrude(
                &rect(p, [w, depth + 0.03], facing + 90.0),
                from,
                to,
                finish,
                finish,
            );
        }
        let (low, rail, high) = (sill + 0.09, sill + 1.12, sill + 2.16);
        let muntins = [
            [[-0.187, low], [-0.187, high]],
            [[0.187, low], [0.187, high]],
            [[-0.56, (low + rail) / 2.0], [0.56, (low + rail) / 2.0]],
            [[-0.56, (rail + high) / 2.0], [0.56, (rail + high) / 2.0]],
        ];
        let p = [c[0] + out.x * 0.1, 0.0, c[1] + out.y * 0.1];
        f.strokes(p, facing, &muntins, 0.03, MUNTIN);
        f.strokes(p, facing, &[[[-0.56, rail], [0.56, rail]]], 0.07, MUNTIN);
    }
}

/// The gabled pavilion on the west side: three tall arched windows framed
/// in tile over blue tile panels, and a roundel in the gable.
fn pavilion(kit: &mut Kit) {
    let (u, v) = ([-14.5, BACK], [6.3, 17.2]);
    // Its ridge runs on into the range's roof, dying into it where that
    // reaches the same height.
    let length = 19.7;
    kit.body.gabled(
        at(u[0] + length / 2.0, (v[0] + v[1]) / 2.0),
        [length, v[1] - v[0]],
        ALONG,
        [8.0, 11.0],
        STUCCO,
        TILE,
    );
    kit.solid(&block(u, v));
    let f = &mut kit.fine;
    let mid = (v[0] + v[1]) / 2.0;
    for k in [-1.0, 0.0, 1.0] {
        let p = on(u[0] - 0.03, 0.0, mid + 1.95 * k);
        let [x, _, z] = p;
        f.upright(&arch(1.6, [1.0, 5.6], 0.8), [x, 0.0, z], WEST, 0.06, TRIM);
        let [x, _, z] = on(u[0] - 0.07, 0.0, mid + 1.95 * k);
        f.upright(
            &arch(1.2, [1.6, 5.6], 0.6),
            [x, 0.0, z],
            WEST,
            0.06,
            LOUVRES,
        );
        f.upright(&arch(1.2, [1.05, 1.55], 0.0), [x, 0.0, z], WEST, 0.06, BLUE);
    }
    // Tile insets beside the arches where they spring.
    for k in [-1.5, -0.5, 0.5, 1.5] {
        let [x, _, z] = on(u[0] - 0.05, 0.0, mid + 1.95 * k);
        let square = [[-0.16, 5.45], [0.16, 5.45], [0.16, 5.77], [-0.16, 5.77]];
        f.upright(&square, [x, 0.0, z], WEST, 0.06, TRIM);
    }
    let [x, _, z] = on(u[0] - 0.03, 9.4, mid);
    f.disc([x, 9.4, z], WEST, 0.45, 0.06, TRIM);
    let [x, _, z] = on(u[0] - 0.08, 9.4, mid);
    f.disc([x, 9.4, z], WEST, 0.32, 0.06, STUCCO);
}

/// The tower: walls to its eaves under a hipped tile cap, twin arched
/// openings at the top of its west and north faces, a balcony on the west
/// one, an arched door at its foot, and the slim turret on its north-east
/// corner with a small arched opening and its own cap.
fn tower(kit: &mut Kit) {
    let (u, v) = (TOWER_U, TOWER_V);
    let b = &mut kit.body;
    b.extrude(&block(u, v), 0.0, TOWER_EAVE, STUCCO, ROOF);
    b.roof(
        middle(u, v),
        [7.8, 7.8],
        ALONG,
        [TOWER_EAVE, 16.6],
        true,
        [TILE, STUCCO],
    );
    let turret = ([u[1], u[1] + 1.6], [v[0] - 1.6, v[0]]);
    b.extrude(&block(turret.0, turret.1), 8.0, 18.4, STUCCO, ROOF);
    b.roof(
        middle(turret.0, turret.1),
        [2.0, 2.0],
        ALONG,
        [18.4, 19.1],
        true,
        [TILE, STUCCO],
    );
    kit.solid(&block(u, v));

    let f = &mut kit.fine;
    let mv = (v[0] + v[1]) / 2.0;
    let mu = (u[0] + u[1]) / 2.0;
    for (p, facing) in [
        (on(u[0] - 0.03, 0.0, mv), WEST),
        (on(mu, 0.0, v[0] - 0.03), ALONG - 90.0),
    ] {
        let side = dir(facing - 90.0) * 0.55;
        for s in [-1.0, 1.0] {
            let at_ = [p[0] + side.x * s, 0.0, p[2] + side.y * s];
            f.upright(&arch(0.8, [11.9, 13.3], 0.4), at_, facing, 0.08, GLASS);
        }
    }
    // The balcony and its railing.
    f.extrude(
        &block([u[0] - 0.8, u[0]], [mv - 1.2, mv + 1.2]),
        11.75,
        11.9,
        STUCCO,
        STUCCO,
    );
    f.extrude(
        &block([u[0] - 0.8, u[0] - 0.75], [mv - 1.2, mv + 1.2]),
        11.9,
        12.85,
        IRON,
        IRON,
    );
    // The door deep in a round-arched recess, shown by its shadow: a pair
    // of glass leaves in white frames under a fanlight. Then a window over
    // it and a lattice vent.
    let door = |d: f64| {
        let [x, _, z] = on(u[0] - d, 0.0, mv);
        [x, 0.0, z]
    };
    f.upright(&arch(2.6, [0.0, 2.3], 1.3), door(0.03), WEST, 0.06, SHADE);
    f.upright(&arch(1.8, [0.0, 2.25], 0.9), door(0.07), WEST, 0.06, SASH);
    f.door_drawn(door(0.07), WEST, 1.8);
    f.upright(
        &arch(1.6, [0.05, 2.25], 0.8),
        door(0.11),
        WEST,
        0.06,
        DOOR_GLASS,
    );
    for bar in [
        [[-0.8, 2.2], [0.8, 2.2], [0.8, 2.29], [-0.8, 2.29]],
        [[-0.03, 0.05], [0.03, 0.05], [0.03, 2.2], [-0.03, 2.2]],
    ] {
        f.upright(&bar, door(0.15), WEST, 0.06, SASH);
    }
    f.extrude(
        &block([u[0] - 0.08, u[0]], [mv - 0.5, mv + 0.5]),
        6.2,
        7.9,
        GLASS,
        GLASS,
    );
    f.extrude(
        &block([u[0] - 0.08, u[0]], [mv - 0.3, mv + 0.3]),
        9.6,
        10.3,
        TRIM,
        TRIM,
    );
    let [x, _, z] = on(u[1] + 0.8, 0.0, v[0] - 1.63);
    f.upright(
        &arch(0.5, [16.6, 17.4], 0.25),
        [x, 0.0, z],
        ALONG - 90.0,
        0.06,
        GLASS,
    );
}
