//! The Spartan Complex of San José State University, the gyms on the north
//! side of Paseo de San Carlos: a long front of one-storey cream stucco
//! wings under red tile, with red-framed white sash windows in threes over
//! stucco sills, before the flat-roofed gym halls and their high steel
//! windows; in its middle a gabled porch with twin round arches on one
//! column, a round lattice vent and SPARTAN COMPLEX in raised letters over
//! two pairs of wooden doors, up three brick steps between cheek walls. At
//! its east end two tiled halls stand round a small court.
//!
//! Sources: the outline is OpenStreetMap's relation 7974256 with its
//! court, way 973338190, and its height 9.47 m (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter. Which parts are flat and
//! which are tiled, and the halls' ridges, are by eye from USGS aerial
//! imagery (public domain). The porch, the wings and their colors are by eye
//! from the photograph "Spartan Complex (San José State University) -
//! DSC03936.JPG" on Wikimedia Commons, measured against its doors, for shape
//! and color only; it shows the wings beside the porch, and their windows'
//! threes are carried along the rest of the front. The gyms' high windows
//! are inferred, as no photograph shows them.

use super::kit::{arch, arch_curve, dir, rect, Finish, Kit, Room};
use super::{Landmark, Replace};

pub const SPARTAN_COMPLEX: Landmark = Landmark {
    name: "Spartan Complex",
    // The middle of OpenStreetMap's outline, just north of the porch.
    at: (37.334222, -121.882405),
    replaces: &[Replace::Named("Spartan Complex")],
    bounds: [[-83.0, -1.5, -74.0], [97.0, 11.0, 68.0]],
    build,
};

/// Cream stucco, a little cooler than it is because the sun warms it.
const STUCCO: Finish = Finish::Stucco(0xE6DCCB);
/// Red clay tile.
const TILE: Finish = Finish::Tile(0xB55E48);
/// The red of the window frames and of the vent's lattice, and the white
/// of the sashes inside the frames.
const RED: Finish = Finish::Paint(0xA8402E, 0.7, 0.0);
const SASH: Finish = Finish::Paint(0xECE8DE, 0.6, 0.0);
/// The wings' windows' glass, onto offices.
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x23292E,
    floor: 3.4,
    ground: 3.4,
};
/// The gyms' high windows' glass, onto the courts.
const GYM_GLASS: Finish = Finish::Glass {
    room: Room::Gym,
    tint: 0x23292E,
    floor: 4.5,
    ground: 9.0,
};
/// The fanlights' glass over the porch doors, onto the lobby.
const FANLIGHT: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x23292E,
    floor: 3.4,
    ground: 4.1,
};
/// The vent's dark opening.
const OPENING: Finish = Finish::Paint(0x23292E, 0.8, 0.0);
/// The porch's wooden doors.
const WOOD: Finish = Finish::Paint(0x7A5233, 0.7, 0.0);
/// The brick of the steps, the terrace and the cheek walls' caps: meant as
/// a weathered #A8503A, painted duller because the sun saturates it.
const BRICK: Finish = Finish::Paint(0xA65A46, 0.9, 0.0);
/// The small grey name plate on the porch's pier.
const PLATE: Finish = Finish::Paint(0x8E9294, 0.5, 0.3);
/// The raised letters, in the stucco's shade.
const LETTERS: Finish = Finish::Paint(0x9E9282, 0.8, 0.0);
const IRON: Finish = Finish::Paint(0x222222, 0.5, 0.4);
const ROOF: Finish = Finish::Deck(0);

/// The bearing of the paseo toward 10th Street, and the bearing the front
/// faces, toward the paseo.
const ALONG: f64 = 58.6;
const FRONT: f64 = ALONG + 90.0;
/// The back of the wings, where a flat-roofed front range runs behind
/// them, and the gym halls' front wall behind that, set back far enough to
/// stay hidden over the wings' tile seen from the paseo, and their roof.
const HALLS: f64 = 19.5;
const GYM_FRONT: f64 = 6.0;
const HEIGHT: f64 = 9.47;
/// The wings' eaves, and the front range's roof, where their tile ends.
const EAVE: f64 = 3.4;
const RIDGE: f64 = 4.6;
/// The porch: its middle down the paseo, its width, its front and back,
/// its eaves and ridge, and the terrace's top.
const PORCH: f64 = 3.1;
const WIDE: f64 = 7.8;
const PORCH_FRONT: f64 = 26.6;
const DOORS: f64 = 21.3;
const PORCH_EAVE: f64 = 4.1;
const PORCH_RIDGE: f64 = 6.5;
const TERRACE: f64 = 0.6;
/// The span of the terrace and steps along the paseo, OpenStreetMap's
/// porch.
const STEPS: [f64; 2] = [-3.2, 9.4];

/// The point `u` m along the paseo toward 10th Street and `v` m toward it
/// from OpenStreetMap's middle.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * u + dir(FRONT) * v;
    [p.x, p.y]
}

fn on(u: f64, y: f64, v: f64) -> [f64; 3] {
    let [x, z] = at(u, v);
    [x, y, z]
}

/// The block between spans along the paseo and toward it.
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        at((u0 + u1) / 2.0, (v0 + v1) / 2.0),
        [u1 - u0, v1 - v0],
        ALONG,
    )
}

/// An outline through corners given along and toward the paseo.
fn plan(corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
    corners.iter().map(|&[u, v]| at(u, v)).collect()
}

fn build(kit: &mut Kit) {
    halls(kit);
    wings(kit);
    porch(kit);
    east(kit);
}

/// The gym halls, flat-roofed, with a row of high windows over the front
/// range; the front range; and the low annex at the west end.
fn halls(kit: &mut Kit) {
    let halls = plan(&GYMS);
    kit.body.extrude(&halls, 0.0, HEIGHT, STUCCO, ROOF);
    kit.solid(&halls);
    let range = block([-75.7, 41.4], [GYM_FRONT, HALLS]);
    kit.body.extrude(&range, 0.0, RIDGE, STUCCO, ROOF);
    kit.solid(&range);
    // Steel sash windows high in the gyms' front wall, each crossed by
    // light muntins; inferred from the halls' kind, as no photograph shows
    // them.
    let f = &mut kit.fine;
    for k in 0..19 {
        let u = -72.7 + 6.0 * k as f64;
        let pane = block([u - 1.2, u + 1.2], [GYM_FRONT - 0.03, GYM_FRONT + 0.06]);
        f.extrude(&pane, 6.6, 8.4, GYM_GLASS, GYM_GLASS);
        let across = [GYM_FRONT - 0.03, GYM_FRONT + 0.09];
        for s in [u - 0.4, u + 0.4] {
            f.extrude(&block([s - 0.04, s + 0.04], across), 6.6, 8.4, SASH, SASH);
        }
        f.extrude(&block([u - 1.2, u + 1.2], across), 7.46, 7.54, SASH, SASH);
    }
    let annex = block([-78.6, -75.7], [-0.2, 11.8]);
    kit.body.extrude(&annex, 0.0, 4.0, STUCCO, ROOF);
    kit.solid(&annex);
}

/// The one-storey wings along the paseo under tile that leans on the
/// front range, with red-framed windows; beside the porch to the east, a block
/// with a flat roof and a cornice.
fn wings(kit: &mut Kit) {
    for (u, front, groups) in [
        ([-75.7, -52.1], 24.8, 3),
        ([-52.1, PORCH - WIDE / 2.0], 23.6, 7),
        ([14.5, 34.1], 24.2, 3),
    ] {
        let wing = block(u, [HALLS, front]);
        kit.body.extrude(&wing, 0.0, EAVE, STUCCO, ROOF);
        kit.solid(&wing);
        // A hipped roof whose ridge runs along the halls' wall: its back
        // half is hidden in them and its front leans out over the wing.
        let reach = front + 0.6 - HALLS;
        kit.body.roof(
            at((u[0] + u[1]) / 2.0, HALLS),
            [u[1] - u[0] + 0.6, 2.0 * reach],
            ALONG,
            [EAVE, RIDGE],
            true,
            [TILE, STUCCO],
        );
        let span = (u[1] - u[0]) / groups as f64;
        for k in 0..groups {
            three(kit, u[0] + span * (k as f64 + 0.5), front);
        }
    }
    for (u, v, top) in [
        ([PORCH + WIDE / 2.0, 14.5], PORCH_FRONT - 0.2, 3.6),
        ([34.1, 41.4], 23.2, 3.6),
    ] {
        let outline = block(u, [HALLS, v]);
        kit.body.extrude(&outline, 0.0, top, STUCCO, ROOF);
        kit.solid(&outline);
        let cornice = block([u[0], u[1] + 0.15], [HALLS, v + 0.2]);
        kit.fine
            .extrude(&cornice, top - 0.3, top + 0.05, STUCCO, STUCCO);
    }
    // The block beside the porch has two larger windows.
    for u in [9.0, 12.6] {
        window(kit, u, PORCH_FRONT - 0.2, [1.25, 1.15, 2.75]);
    }
}

/// Three windows side by side over one stucco sill, their middle at `u` on
/// the front wall `front` m toward the paseo.
fn three(kit: &mut Kit, u: f64, front: f64) {
    for s in [u - 1.15, u, u + 1.15] {
        window(kit, s, front, [0.9, 1.1, 2.55]);
    }
    kit.fine.extrude(
        &block([u - 1.75, u + 1.75], [front - 0.03, front + 0.14]),
        0.9,
        1.02,
        STUCCO,
        STUCCO,
    );
}

/// A double-hung window `width` m wide from `sill` to `head` m up in the
/// front wall `front` m toward the paseo: a red frame round white sashes,
/// dark glass, and the sashes' meeting rail. Each part stands a little
/// further out than the one round it, so all of them show.
fn window(kit: &mut Kit, u: f64, front: f64, [width, sill, head]: [f64; 3]) {
    let f = &mut kit.fine;
    let h = width / 2.0;
    let skin = |d: f64| [front - 0.03, front + d];
    f.extrude(
        &block([u - h, u + h], skin(0.06)),
        sill - 0.08,
        head + 0.08,
        RED,
        RED,
    );
    f.extrude(
        &block([u - h + 0.07, u + h - 0.07], skin(0.08)),
        sill,
        head,
        SASH,
        SASH,
    );
    f.extrude(
        &block([u - h + 0.13, u + h - 0.13], skin(0.1)),
        sill + 0.06,
        head - 0.06,
        GLASS,
        GLASS,
    );
    let rail = (sill + head) / 2.0;
    f.extrude(
        &block([u - h + 0.07, u + h - 0.07], skin(0.12)),
        rail - 0.04,
        rail + 0.04,
        SASH,
        SASH,
    );
}

/// The porch: a gabled front with twin round arches on one column under a
/// lattice vent and the name, two pairs of doors under arched fanlights
/// inside it, lanterns on the piers, and the terrace and steps of brick
/// between cheek walls.
fn porch(kit: &mut Kit) {
    let (left, right) = (PORCH - WIDE / 2.0, PORCH + WIDE / 2.0);
    let back = HALLS - 0.5;
    // The side walls and the back wall with the doors stand on the ground;
    // the gabled roof sits on them, its front gable flush with the arches.
    for u in [[left, left + 0.5], [right - 0.5, right]] {
        let side = block(u, [back, PORCH_FRONT - 0.5]);
        kit.body.extrude(&side, 0.0, PORCH_EAVE, STUCCO, STUCCO);
    }
    let depth = PORCH_FRONT - back;
    kit.body.roof(
        at(PORCH, back + depth / 2.0),
        [depth, WIDE + 0.6],
        FRONT,
        [PORCH_EAVE, PORCH_RIDGE],
        false,
        [TILE, STUCCO],
    );
    // The front wall to the eaves with the two arches cut from it.
    let (opening, column) = (2.35, 0.4);
    let (spring, rise) = (2.75, opening / 2.0);
    let o1 = PORCH - column / 2.0 - opening;
    let o2 = PORCH + column / 2.0;
    let mut front = vec![[left, 0.0], [o1, 0.0], [o1, spring]];
    let curve = |from: f64| {
        arch_curve(opening, [spring, rise], 10)
            .into_iter()
            .map(move |[u, y]| [from + opening / 2.0 + u, y])
    };
    front.extend(curve(o1));
    front.extend(curve(o2));
    front.extend([
        [o2 + opening, 0.0],
        [right, 0.0],
        [right, PORCH_EAVE],
        [left, PORCH_EAVE],
    ]);
    let local: Vec<[f64; 2]> = front.iter().map(|&[u, y]| [u - PORCH, y]).collect();
    kit.body.upright(
        &local,
        on(PORCH, 0.0, PORCH_FRONT - 0.25),
        FRONT,
        0.5,
        STUCCO,
    );
    kit.solid(&block(STEPS, [back, 29.9]));

    let f = &mut kit.fine;
    // The column and its capital, standing on the terrace.
    let c = at(PORCH, PORCH_FRONT - 0.25);
    f.cylinder(c, column / 2.0, TERRACE, spring - 0.25, STUCCO, STUCCO);
    f.extrude(
        &rect(c, [0.55, 0.55], ALONG),
        spring - 0.25,
        spring,
        STUCCO,
        STUCCO,
    );
    // Moulded rings round the arches.
    for o in [o1, o2] {
        let mut ring = arch_curve(opening + 0.4, [spring, rise + 0.2], 10);
        ring.extend(arch_curve(opening, [spring, rise], 10).into_iter().rev());
        f.upright(
            &ring,
            on(o + opening / 2.0, 0.0, PORCH_FRONT + 0.04),
            FRONT,
            0.08,
            STUCCO,
        );
    }
    // The name and the vent in the gable.
    f.letters(
        on(PORCH, 4.25, PORCH_FRONT + 0.03),
        FRONT,
        "SPARTAN COMPLEX",
        0.34,
        LETTERS,
    );
    f.disc(
        on(PORCH, 5.25, PORCH_FRONT + 0.03),
        FRONT,
        0.62,
        0.1,
        STUCCO,
    );
    // The vent's opening, dark, crossed by a red diamond lattice: bars
    // both ways at 45 degrees, each cut to the circle.
    let radius = 0.45;
    f.disc(
        on(PORCH, 5.25, PORCH_FRONT + 0.06),
        FRONT,
        radius,
        0.06,
        OPENING,
    );
    for turn in [45_f64, -45.0] {
        let (cos, sin) = (turn.to_radians().cos(), turn.to_radians().sin());
        for d in [-0.3, -0.15, 0.0, 0.15, 0.3] {
            let half = (radius * radius - d * d).sqrt() - 0.02;
            let bar = [
                [-half, d - 0.03],
                [half, d - 0.03],
                [half, d + 0.03],
                [-half, d + 0.03],
            ];
            let turned: Vec<[f64; 2]> = bar
                .iter()
                .map(|&[x, y]| [x * cos - y * sin, x * sin + y * cos])
                .collect();
            let at = on(PORCH, 5.25, PORCH_FRONT + 0.1);
            f.upright(&turned, at, FRONT, 0.03, RED);
        }
    }
    // The doors behind the arches: two leaves each, under a grilled
    // fanlight.
    f.extrude(
        &block([left + 0.5, right - 0.5], [back, DOORS]),
        0.0,
        PORCH_EAVE,
        STUCCO,
        STUCCO,
    );
    for o in [o1, o2] {
        let m = o + opening / 2.0;
        f.extrude(
            &block([m - 0.85, m + 0.85], [DOORS, DOORS + 0.06]),
            TERRACE,
            TERRACE + 2.4,
            WOOD,
            WOOD,
        );
        f.door_drawn(on(m, TERRACE, DOORS + 0.03), FRONT, 1.7);
        f.upright(
            &arch(1.7, [TERRACE + 2.45, TERRACE + 2.45], 0.85),
            on(m, 0.0, DOORS + 0.03),
            FRONT,
            0.06,
            FANLIGHT,
        );
        f.extrude(
            &block([m - 0.03, m + 0.03], [DOORS, DOORS + 0.09]),
            TERRACE,
            TERRACE + 2.4,
            IRON,
            IRON,
        );
    }
    // The small name plate on the west pier, under its lantern.
    f.extrude(
        &block(
            [left + 0.3, left + 0.95],
            [PORCH_FRONT - 0.03, PORCH_FRONT + 0.06],
        ),
        1.85,
        2.05,
        PLATE,
        PLATE,
    );
    // Lanterns on the piers.
    for u in [left + 0.6, right - 0.6] {
        f.extrude(
            &block([u - 0.04, u + 0.04], [PORCH_FRONT, PORCH_FRONT + 0.35]),
            3.15,
            3.22,
            IRON,
            IRON,
        );
        f.extrude(
            &block(
                [u - 0.13, u + 0.13],
                [PORCH_FRONT + 0.2, PORCH_FRONT + 0.46],
            ),
            2.75,
            3.2,
            IRON,
            IRON,
        );
    }
    // The terrace runs into the porch; three steps fall from it to the
    // paseo between cheek walls capped in brick.
    f.extrude(
        &block([left + 0.5, right - 0.5], [DOORS, PORCH_FRONT]),
        0.0,
        TERRACE,
        BRICK,
        BRICK,
    );
    let [s0, s1] = STEPS;
    f.extrude(
        &block(STEPS, [PORCH_FRONT, 28.4]),
        0.0,
        TERRACE,
        BRICK,
        BRICK,
    );
    for (k, v) in [28.4, 28.9, 29.4].into_iter().enumerate() {
        let top = TERRACE * (3 - k) as f64 / 4.0;
        f.extrude(
            &block([s0 + 1.2, s1 - 1.2], [v, v + 0.5]),
            0.0,
            top,
            BRICK,
            BRICK,
        );
    }
    f.steps_foot(at((s0 + s1) / 2.0, 29.9), FRONT, s1 - s0 - 2.4);
    for u in [[s0, s0 + 1.2], [s1 - 1.2, s1]] {
        f.extrude(&block(u, [PORCH_FRONT, 29.9]), 0.0, 1.0, STUCCO, STUCCO);
        f.extrude(&block(u, [PORCH_FRONT, 29.95]), 1.0, 1.12, BRICK, BRICK);
    }
}

/// The east end: a tiled range along the north side, two tiled halls with
/// their ridges running toward the paseo round a small court, and a flat
/// front range on the paseo.
fn east(kit: &mut Kit) {
    for (u, v, top) in [
        ([66.0, 71.0], [-16.0, 12.0], 6.0),
        ([41.4, 71.0], [12.0, 25.0], 4.5),
        ([71.0, 90.3], [20.0, 25.0], 4.5),
        ([90.3, 93.3], [-24.0, -5.2], 4.5),
    ] {
        let outline = block(u, v);
        kit.body.extrude(&outline, 0.0, top, STUCCO, ROOF);
        kit.solid(&outline);
    }
    for (u, v, rise, hipped) in [
        ([41.5, 93.3], [-27.7, -16.0], [4.5, 6.8], true),
        ([44.0, 66.0], [-16.0, 12.0], [7.0, 9.5], false),
        ([71.0, 90.3], [-8.1, 20.0], [6.5, 9.0], false),
    ] {
        let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
        let size = [v[1] - v[0], u[1] - u[0]];
        if hipped {
            kit.body
                .hipped(middle, [size[1], size[0]], ALONG, rise, STUCCO, TILE);
        } else {
            kit.body.gabled(middle, size, FRONT, rise, STUCCO, TILE);
        }
        kit.solid(&block(u, v));
    }
    let f = &mut kit.fine;
    f.extrude(
        &block([41.4, 90.45], [24.9, 25.2]),
        4.2,
        4.6,
        STUCCO,
        STUCCO,
    );
    for k in 0..5 {
        three(kit, 46.3 + 9.78 * k as f64, 25.0);
    }
}

// The outline from OpenStreetMap, as corners along and toward the paseo
// from its middle.

/// Relation 7974256 west of the east end, behind the wings.
const GYMS: [[f64; 2]; 12] = [
    [-75.7, -4.9],
    [-48.8, -4.9],
    [-48.8, -25.9],
    [0.5, -25.9],
    [0.5, -20.5],
    [27.8, -20.5],
    [27.8, -25.2],
    [37.2, -25.2],
    [37.2, -14.1],
    [41.4, -14.1],
    [41.4, GYM_FRONT],
    [-75.7, GYM_FRONT],
];
