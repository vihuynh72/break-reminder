//! Children's Discovery Museum of San José, on Woz Way by Guadalupe River
//! Park (Ricardo Legorreta, 1990): purple stucco masses round four wings
//! that turn about one corner like a pinwheel, each under a metal roof
//! falling at 45 degrees from a sheer ridge wall. The two north wings end
//! in tall gable walls that run on as buttresses down to the ground, one
//! with the entrance cut through it, and look onto a garden court through
//! glass between purple piers. A cream arcade carrying the museum's name
//! runs along Woz Way to the light rail, and a giant yellow duck sits on
//! the corner of the roof toward Highway 87.
//!
//! Sources: the outlines are OpenStreetMap's (way 25967349 and the arcade's
//! three pieces beside it; © OpenStreetMap contributors, ODbL), squared to
//! the building's own grid. The county's building heights give the ridges
//! 17.1 m. The plan of the wings, roofs and towers is from USGS aerial
//! photographs. Heights below the ridge are scaled from it, and colors are
//! by eye, from the architect's photographs of 1990 and from "2011-11 San
//! Jose 055" and "057 Children's Discovery Museum.jpg" and "Children's
//! Discovery Museum of San Jose.jpg" on Wikimedia Commons; the duck is from
//! photographs on Waymarking (WMJAK6). For shape and color only.

use super::kit::{band, bearing, dir, rect, Dome, Finish, Kit, Room};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const CHILDRENS_MUSEUM: Landmark = Landmark {
    name: "Children's Discovery Museum",
    // The corner the wings turn about, where their ridges meet.
    at: (37.3266894, -121.8917775),
    replaces: &[
        Replace::Named("Children’s Discovery Museum"),
        // The arcade's three pieces, from the museum to the light rail.
        Replace::Containing(37.326717, -121.8923854),
        Replace::Containing(37.3270735, -121.8926493),
        Replace::Containing(37.3272825, -121.8928047),
    ],
    bounds: [[-113.0, -2.5, -77.0], [46.0, 18.0, 45.0]],
    build,
};

/// Legorreta's purple stucco, as it is in daylight now: paler than in 1990.
const PURPLE: Finish = Finish::Stucco(0x7E7AC6);
/// The joints that cut it into sheets, a storey tall and about as wide.
const JOINT: Finish = Finish::Ink {
    rgb: 0x5A568F,
    under: 0x7E7AC6,
    rough: 0.95,
    metal: 0.0,
};
const SHEET: f64 = 5.2;
const CREAM: Finish = Finish::Paint(0xDDD4B2, 0.9, 0.0);
/// The arcade's ceiling.
const YELLOW: Finish = Finish::Paint(0xE0AE2A, 0.85, 0.0);
/// The standing-seam roofs of the two north wings, and the sea-green glass
/// between white bars of the two toward the freeway.
const METAL: Finish = Finish::Paint(0x6A7E80, 0.5, 0.4);
const SKYLIGHT: Finish = Finish::Paint(0x74A296, 0.3, 0.1);
const ROOF: Finish = Finish::Deck(0);
const CONCRETE: Finish = Finish::Paint(0xA9A59B, 0.9, 0.0);
const GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x20262B,
    floor: 6.4,
    ground: 6.4,
};
/// The shade behind the bars over the entrance gate, the bars and the gate.
const SHADE: Finish = Finish::Paint(0x2A2433, 0.95, 0.0);
const BARS: Finish = Finish::Paint(0x5B4B78, 0.6, 0.2);
const MAGENTA: Finish = Finish::Paint(0x8E2F7C, 0.6, 0.1);
/// The long benches on the garden court.
const RED: Finish = Finish::Paint(0xC2422F, 0.7, 0.0);
/// The name's cut letters on the arcade.
const LETTERS: Finish = Finish::Ink {
    rgb: 0x6E63A8,
    under: 0xDDD4B2,
    rough: 0.7,
    metal: 0.0,
};
const KITE: Finish = Finish::Paint(0xA9BF7C, 0.6, 0.0);
const BANNER: Finish = Finish::Paint(0x5FBFBC, 0.6, 0.0);
const DUCK: Finish = Finish::Paint(0xF2D21F, 0.45, 0.0);
const BILL: Finish = Finish::Paint(0xE0691F, 0.45, 0.0);
const MOUTH: Finish = Finish::Paint(0x8E2A1C, 0.6, 0.0);
const WAVES: Finish = Finish::Paint(0x3F9CCB, 0.4, 0.0);
const WHITE: Finish = Finish::Paint(0xF4F4F0, 0.5, 0.0);
const PUPIL: Finish = Finish::Paint(0x14181C, 0.4, 0.0);

/// The bearings of the building's grid: `e` runs toward the park, `s` away
/// from the entrance.
const EAST: f64 = 59.4;
const SOUTH: f64 = 149.4;
const NORTH: f64 = SOUTH + 180.0;
/// Toward Woz Way and the freeway.
const WEST: f64 = EAST + 180.0;

/// The ridges, the eaves a 45 degree roof as wide as a wing falls to, and
/// the flat roofs and towers.
const RIDGE: f64 = 17.1;
const WING: f64 = 7.2;
const EAVE: f64 = RIDGE - WING;
const FLAT: f64 = 10.4;
const TOWER: f64 = 15.0;
/// The top of the glass onto the court, and how far it is set back.
const GLAZED: f64 = 6.4;
const RECESS: f64 = 0.5;
/// How far the two north wings run from the corner they turn about, and
/// how thick the gable walls that end them are.
const ENTRANCE_WING: f64 = 47.3;
const PARK_WING: f64 = 27.6;
const GABLE: f64 = 0.5;

/// The flat-roofed masses: along `e`, along `s`, height.
const MASSES: &[([f64; 2], [f64; 2], f64)] = &[
    ([-8.3, 0.0], [-ENTRANCE_WING, -WING], FLAT),
    ([-18.3, -8.3], [-27.5, -WING], FLAT),
    ([WING, PARK_WING], [0.0, 11.3], FLAT),
    ([WING, 19.5], [11.3, 20.2], FLAT),
    ([-17.2, 0.0], [0.0, 17.5], EAVE),
    ([-14.6, 1.6], [17.5, 38.3], FLAT),
    ([-41.1, -17.2], [-0.9, 17.6], FLAT),
];
/// The small square towers standing on their corners.
const TOWERS: [[f64; 2]; 3] = [[16.8, 17.5], [-15.6, -24.8], [-11.9, 26.7]];

/// The arcade: its width, its square columns, the foot of its beams, its
/// ceiling and its top.
const WALK: f64 = 7.2;
const COLUMN: f64 = 1.2;
const BEAM: f64 = 5.0;
const CEILING: f64 = 6.6;
const TOP: f64 = 8.6;

fn build(kit: &mut Kit) {
    masses(kit);
    wings(kit);
    gables(kit);
    court(kit);
    stair(kit);
    arcades(kit);
    duck(kit);
}

/// The point `e` m toward the park and `s` m away from the entrance.
fn at(e: f64, s: f64) -> [f64; 2] {
    (dir(EAST) * e + dir(SOUTH) * s).to_array()
}

fn block([e0, e1]: [f64; 2], [s0, s1]: [f64; 2]) -> [[f64; 2]; 4] {
    [at(e0, s0), at(e1, s0), at(e1, s1), at(e0, s1)]
}

/// A point on the grid `y` m up.
fn up(e: f64, s: f64, y: f64) -> [f64; 3] {
    let [x, z] = at(e, s);
    [x, y, z]
}

fn masses(kit: &mut Kit) {
    for &(e, s, top) in MASSES {
        let plan = block(e, s);
        kit.body.extrude(&plan, 0.0, top, PURPLE, ROOF);
        for (k, facing) in [NORTH, EAST, SOUTH, WEST].into_iter().enumerate() {
            joints(kit, [plan[k], plan[(k + 1) % 4]], facing, top);
        }
        kit.solid(&plan);
    }
    // The room turned off the grid beside the entrance.
    let turned = [
        at(-8.3, -37.5),
        at(-16.3, -45.0),
        at(-25.8, -35.5),
        at(-18.3, -27.5),
        at(-8.3, -27.5),
    ];
    kit.body.extrude(&turned, 0.0, FLAT, PURPLE, ROOF);
    kit.solid(&turned);
    for [e, s] in TOWERS {
        let tower = block([e - 2.7, e + 2.7], [s - 2.7, s + 2.7]);
        kit.body.extrude(&tower, FLAT, TOWER, PURPLE, ROOF);
    }
    // Garden walls either side of the turned room.
    for path in [
        [at(-11.7, -57.0), at(-18.6, -45.3)],
        [at(-27.0, -36.1), at(-40.3, -21.7)],
    ] {
        let wall = band(&path, 0.35);
        kit.body.extrude(&wall, 0.0, 1.2, PURPLE, PURPLE);
        kit.solid(&wall);
    }
}

/// The joints of a wall `top` m tall between two corners: one along it a
/// storey up, and uprights at even steps.
fn joints(kit: &mut Kit, [a, b]: [[f64; 2]; 2], facing: f64, top: f64) {
    let (a, b) = (DVec2::from(a), DVec2::from(b));
    let half = a.distance(b) / 2.0;
    let sheets = (2.0 * half / 6.0).round().max(1.0);
    let mut lines = vec![[[-half, SHEET], [half, SHEET]]];
    for k in 1..sheets as usize {
        let u = 2.0 * half * k as f64 / sheets - half;
        lines.push([[u, 0.0], [u, top]]);
    }
    let foot = (a + b) / 2.0 + dir(facing) * 0.02;
    kit.fine
        .strokes([foot.x, 0.0, foot.y], facing, &lines, 0.06, JOINT);
}

/// The four roofed wings. The two north ones meet in a valley over the
/// court's corner and stand on glass there.
fn wings(kit: &mut Kit) {
    let north = |eave: f64| {
        let entrance = [
            at(0.0, -ENTRANCE_WING),
            at(eave, -ENTRANCE_WING),
            at(eave, -eave),
            at(0.0, 0.0),
        ];
        let park = [
            at(0.0, 0.0),
            at(eave, -eave),
            at(PARK_WING, -eave),
            at(PARK_WING, 0.0),
        ];
        [entrance, park]
    };
    let b = &mut kit.body;
    let slope = [EAVE, RIDGE];
    for outline in north(WING - RECESS) {
        b.extrude(&outline, 0.0, GLAZED, GLASS, PURPLE);
    }
    for (outline, ridge) in north(WING).iter().zip([WEST, SOUTH]) {
        b.sloped(outline, GLAZED, slope, ridge, PURPLE, METAL);
    }
    let south = block([0.0, WING], [0.0, 19.6]);
    b.sloped(&south, 0.0, slope, EAST, PURPLE, SKYLIGHT);
    let west = block([-19.2, 0.0], [-WING, 0.0]);
    b.sloped(&west, 0.0, slope, NORTH, PURPLE, SKYLIGHT);
    for outline in north(WING).iter().chain([&south, &west]) {
        kit.solid(outline);
    }
    // The roofs' seams and bars, from the ridge down to the eave or the
    // valley.
    let mut seams = |length: f64, step: f64, bar, ends: &dyn Fn(f64) -> [[f64; 2]; 2]| {
        let count = (length / step) as usize;
        for k in 1..count {
            let [ridge, eave] = ends(length * k as f64 / count as f64);
            let fall = DVec2::from(ridge).distance(DVec2::from(eave));
            let top = up(ridge[0], ridge[1], RIDGE);
            let foot = up(eave[0], eave[1], RIDGE - fall);
            kit.fine.bar(top, foot, 0.12, bar);
        }
    };
    seams(ENTRANCE_WING, 1.5, METAL, &|d| {
        [[0.0, -d], [d.min(WING), -d]]
    });
    seams(PARK_WING, 1.5, METAL, &|d| [[d, 0.0], [d, -d.min(WING)]]);
    seams(19.6, 1.9, WHITE, &|d| [[WING, d], [0.0, d]]);
    seams(19.2, 1.9, WHITE, &|d| [[-d, -WING], [-d, 0.0]]);
    // The rims the glass slopes hang from.
    for [a, z] in [
        [[WING - 0.2, 0.0], [WING - 0.2, 19.6]],
        [[-19.2, 0.2 - WING], [0.0, 0.2 - WING]],
    ] {
        let y = RIDGE - 0.2;
        kit.fine
            .bar(up(a[0], a[1], y), up(z[0], z[1], y), 0.5, PURPLE);
    }
}

/// The two gable walls: from the flat roof at one end up to the ridge, then
/// down at 45 degrees past the eave to the ground, with a way through.
fn gables(kit: &mut Kit) {
    // Which side the buttress falls to as seen from in front, the flat
    // part's width, and the opening's near and far side and height.
    let gable = |tail: f64, flat: f64, [near, far, head]: [f64; 3]| {
        [
            [-flat, -1.0],
            [-flat, FLAT],
            [0.0, FLAT],
            [0.0, RIDGE],
            [RIDGE + 1.0, -1.0],
            [far, -1.0],
            [far, head],
            [near, head],
            [near, -1.0],
        ]
        .map(|[u, v]| [u * tail, v])
    };
    let b = &mut kit.body;
    let front = -ENTRANCE_WING - GABLE / 2.0;
    // The flat part of the entrance's wall is laid round a window set in
    // as deep as the wall is thick.
    let entrance = gable(-1.0, 1.9, [2.9, 5.8, 5.1]);
    b.upright(&entrance, up(0.0, front, 0.0), NORTH, GABLE, PURPLE);
    for (e, from, to) in [
        ([-8.3, -3.7], 0.0, FLAT),
        ([-3.7, -1.9], 0.0, 5.7),
        ([-3.7, -1.9], 7.5, FLAT),
    ] {
        let piece = block(e, [front - GABLE / 2.0, front + GABLE / 2.0]);
        b.extrude(&piece, from, to, PURPLE, PURPLE);
    }
    let shade = block([2.9, 5.8], [front + 0.1, front + 0.25]);
    b.extrude(&shade, 2.6, 5.1, SHADE, SHADE);
    let side = PARK_WING + GABLE / 2.0;
    let park = gable(1.0, 11.3, [1.5, 4.8, 3.6]);
    b.upright(&park, up(side, 0.0, 0.0), EAST, GABLE, PURPLE);
    let square = |half: f64| [[-half, -half], [half, -half], [half, half], [-half, half]];
    let face = front - GABLE / 2.0 - 0.02;
    let f = &mut kit.fine;
    let set_in = -ENTRANCE_WING - 0.02;
    f.pane(&square(0.9), up(-2.8, set_in, 6.6), NORTH, GLASS);
    // Doors out to the garden on the walls toward the arcade.
    let door = [[-0.55, 0.0], [0.55, 0.0], [0.55, 2.4], [-0.55, 2.4]];
    f.pane(&door, up(-8.33, -44.3, 0.0), WEST, SHADE);
    f.pane(&door, up(-18.33, -22.0, 0.0), WEST, SHADE);
    // Four small windows by the tower on the park side.
    for (s, y) in [(16.1, 5.1), (17.3, 5.1), (16.1, 6.3), (17.3, 6.3)] {
        f.pane(&square(0.5), up(19.52, s, y), EAST, GLASS);
    }
    for k in 0..9 {
        let e = 3.07 + 0.32 * f64::from(k);
        f.bar(up(e, front, 2.5), up(e, front, 5.1), 0.09, BARS);
    }
    // The joints of the gables: one a storey up, one level with the flat
    // roof, and uprights where the slope crosses them.
    for (foot, facing, tail, flat) in [
        (up(0.0, face, 0.0), NORTH, -1.0, 8.3),
        (up(side + GABLE / 2.0 + 0.02, 0.0, 0.0), EAST, 1.0, 11.3),
    ] {
        let (eave, low) = (RIDGE - FLAT, RIDGE - SHEET);
        let lines = [
            [[-flat, SHEET], [low, SHEET]],
            [[0.0, FLAT], [eave, FLAT]],
            [[0.0, SHEET], [0.0, FLAT]],
            [[eave, 0.0], [eave, FLAT]],
            [[low, 0.0], [low, SHEET]],
        ]
        .map(|line| line.map(|[u, v]| [u * tail, v]));
        f.strokes(foot, facing, &lines, 0.06, JOINT);
    }
    let gate = up(4.35, front, 0.0);
    f.doors(gate, NORTH, [2.6, 2.4], [MAGENTA, GLASS]);
    let door = up(side, -3.15, 0.0);
    f.doors(door, EAST, [3.0, 3.4], [PURPLE, GLASS]);
    kit.solid(&block(
        [WING, RIDGE],
        [-ENTRANCE_WING - GABLE, -ENTRANCE_WING],
    ));
    kit.solid(&block([PARK_WING, PARK_WING + GABLE], [-RIDGE, 11.3]));
}

/// The garden court: piers before the glass on its two sides, and a row of
/// long red benches on the open one.
fn court(kit: &mut Kit) {
    let bays = |length: f64| (length / 2.9).round() as usize;
    let long = ENTRANCE_WING - WING;
    let short = PARK_WING - WING;
    let mut piers = Vec::new();
    for k in 0..=bays(long) {
        let s = -WING - long * k as f64 / bays(long) as f64;
        piers.push(at(WING - RECESS / 2.0, s.max(0.2 - ENTRANCE_WING)));
    }
    for k in 1..=bays(short) {
        let e = WING + short * k as f64 / bays(short) as f64;
        piers.push(at(e.min(PARK_WING - 0.2), -WING + RECESS / 2.0));
    }
    for p in piers {
        let pier = rect(p, [0.4, RECESS], SOUTH);
        kit.body.extrude(&pier, 0.0, GLAZED, PURPLE, PURPLE);
    }
    for s in [-39.1, -33.5, -27.9, -22.3] {
        let bench = rect(at(23.5, s), [5.3, 0.9], 20.0);
        // The ground falls 0.7 m to them.
        kit.fine.extrude(&bench, 0.0, 0.35, RED, RED);
        kit.solid(&bench);
    }
}

/// The outside stair from the park up to the upper floor, between two
/// walls that fall with it, to ground a meter lower than the entrance's.
fn stair(kit: &mut Kit) {
    const RUN: f64 = 15.4;
    let foot = PARK_WING + GABLE;
    let b = &mut kit.body;
    let flight = block([foot, foot + RUN], [9.3, 11.5]);
    b.sloped(&flight, 0.0, [-0.9, 5.3], WEST, CONCRETE, CONCRETE);
    let wall = [[0.0, -2.0], [0.0, 8.5], [RUN, -0.5], [RUN, -2.0]];
    for s in [9.1, 11.7] {
        b.upright(&wall, up(foot, s, 0.0), SOUTH, 0.35, PURPLE);
    }
    let door = [[-0.9, 0.0], [0.9, 0.0], [0.9, 2.3], [-0.9, 2.3]];
    kit.fine
        .pane(&door, up(foot + 0.02, 10.4, 5.3), EAST, GLASS);
    kit.solid(&block([foot, foot + RUN], [8.9, 11.9]));
}

/// The arcade along Woz Way in three pieces, the last turning the corner to
/// the light rail, and the museum's name on the longest.
fn arcades(kit: &mut Kit) {
    const LINE: f64 = -44.65;
    arcade(kit, [LINE, -55.2], [LINE, 1.7], 11);
    arcade(kit, [LINE, -92.4], [LINE, -60.2], 6);
    arcade(kit, [LINE, -108.9], [LINE, -97.1], 2);
    arcade(kit, [-64.1, -105.3], [LINE - WALK / 2.0, -105.3], 3);
    // The longest is walled where it meets the museum.
    let (outer, inner) = (LINE - WALK / 2.0, LINE + WALK / 2.0);
    let end = block([outer, inner], [1.7, 6.5]);
    kit.body.extrude(&end, 0.0, TOP, CREAM, ROOF);
    kit.solid(&end);
    // Each letter alone, set as widely as on the wall.
    for (k, c) in "CHILDREN'S DISCOVERY MUSEUM".chars().enumerate() {
        let s = -52.0 + 1.35 * k as f64;
        let foot = up(outer - 0.03, s, 6.4);
        let letter = c.to_string();
        kit.signature
            .weighted_letters(foot, WEST, &letter, 1.1, 0.22, LETTERS);
    }
    // The lamps that light it, on arms from the top of the wall.
    for k in 0..18 {
        let s = -52.0 + 2.05 * f64::from(k);
        let head = up(outer - 1.1, s, TOP + 0.45);
        kit.fine
            .bar(up(outer + 0.1, s, TOP - 0.1), head, 0.07, SHADE);
        let tip = up(outer - 1.4, s, TOP + 0.35);
        kit.fine.bar(head, tip, 0.18, SHADE);
    }
    sign(kit, [outer - 1.2, -53.6]);
}

/// The sign on a lavender pole at the arcade's north end: a green kite with
/// a yellow spiral over a turquoise banner with a swallowtail.
fn sign(kit: &mut Kit, [e, s]: [f64; 2]) {
    const LOOKS: f64 = WEST + 45.0;
    let f = &mut kit.fine;
    let pole = rect(at(e, s), [0.22, 0.22], LOOKS);
    f.extrude(&pole, 0.0, 5.6, PURPLE, PURPLE);
    let kite = [[0.1, -0.85], [0.8, 0.2], [-0.1, 0.85], [-0.8, -0.2]];
    f.upright(&kite, up(e, s, 6.3), LOOKS, 0.3, KITE);
    let banner = [
        [-0.65, 3.3],
        [-0.1, 3.6],
        [0.45, 3.3],
        [0.65, 4.9],
        [-0.45, 4.9],
    ];
    f.upright(&banner, up(e, s, 0.0), LOOKS, 0.34, BANNER);
    let turn = |k: usize| {
        let (sin, cos) = (0.7 * k as f64).sin_cos();
        let reach = 1.0 - 0.055 * k as f64;
        [reach * cos, 6.3 + reach * sin]
    };
    let spiral: Vec<_> = (0..15).map(|k| [turn(k), turn(k + 1)]).collect();
    for side in [0.0, 180.0] {
        let p = DVec2::from(at(e, s)) + dir(LOOKS + side) * 0.18;
        f.strokes([p.x, 0.0, p.y], LOOKS + side, &spiral, 0.1, YELLOW);
    }
    kit.posts(&[at(e, s)], 0.15);
}

/// An arcade between two points of the grid on its middle line: square
/// columns down both sides, deep beams, and a yellow ceiling up between
/// them.
fn arcade(kit: &mut Kit, from: [f64; 2], to: [f64; 2], bays: usize) {
    let (a, z) = (at(from[0], from[1]), at(to[0], to[1]));
    let along = bearing(a, z);
    let (start, end) = (DVec2::from(a), DVec2::from(z));
    let (middle, length) = ((start + end) / 2.0, start.distance(end));
    let across = dir(along + 90.0) * (WALK - COLUMN) / 2.0;
    let step = (length - COLUMN) / bays as f64;
    let mut posts = Vec::new();
    let b = &mut kit.body;
    for side in [-across, across] {
        let beam = rect((middle + side).to_array(), [length, COLUMN], along);
        b.extrude(&beam, BEAM, CEILING, CREAM, CREAM);
        for k in 0..=bays {
            let p = start + dir(along) * (COLUMN / 2.0 + step * k as f64) + side;
            let column = rect(p.to_array(), [COLUMN, COLUMN], along);
            b.extrude(&column, 0.0, BEAM, CREAM, CREAM);
            posts.push(p.to_array());
        }
    }
    let inside = WALK - 2.0 * COLUMN;
    for p in [start, end] {
        let toward = (middle - p).normalize_or_zero() * COLUMN / 2.0;
        let tie = rect((p + toward).to_array(), [COLUMN, inside], along);
        b.extrude(&tie, BEAM, CEILING, CREAM, CREAM);
    }
    let slab = rect(middle.to_array(), [length, WALK], along);
    b.extrude(&slab, CEILING, TOP, CREAM, ROOF);
    let ceiling = rect(middle.to_array(), [length - 2.0 * COLUMN, inside], along);
    b.extrude(&ceiling, CEILING - 0.1, CEILING, YELLOW, YELLOW);
    kit.posts(&posts, COLUMN / 2.0);
}

/// The inflatable duck, 4.6 m tall on its cushion of waves, looking out
/// over Woz Way toward the freeway.
fn duck(kit: &mut Kit) {
    /// Its body, neck and head: height above the roof and radius.
    const SHAPE: [[f64; 2]; 11] = [
        [1.0, 1.4],
        [1.6, 1.6],
        [1.95, 1.52],
        [2.4, 1.18],
        [2.75, 0.8],
        [3.05, 0.65],
        [3.35, 0.83],
        [3.75, 0.9],
        [4.15, 0.76],
        [4.45, 0.42],
        [4.6, 0.08],
    ];
    let center = at(-39.6, 14.0);
    // The point `out` m from its middle toward `turn` degrees right of
    // where it looks.
    let around = |turn: f64, out: f64| {
        let p = DVec2::from(center) + dir(WEST + turn) * out;
        p.to_array()
    };
    let s = &mut kit.signature;
    for pair in SHAPE.windows(2) {
        let [[low, wide], [high, narrow]] = [pair[0], pair[1]];
        let span = [FLAT + low, FLAT + high];
        s.frustum(center, [wide, narrow], span, 13, [DUCK, DUCK]);
    }
    for k in 0..5 {
        let ball = around(72.0 * f64::from(k), 1.05);
        s.frustum(ball, [0.5, 0.85], [FLAT, FLAT + 0.6], 6, [WAVES, WAVES]);
        let crown = Dome {
            center: ball,
            radius: 0.85,
            base: FLAT + 0.6,
            rise: 0.7,
        };
        s.dome(&crown, WAVES);
    }
    // The open bill: half an ellipse above and below a darker mouth.
    for (long, wide, [low, high], finish) in [
        (0.8, 0.72, [3.62, 3.8], BILL),
        (0.55, 0.56, [3.34, 3.62], MOUTH),
        (0.72, 0.62, [3.18, 3.34], BILL),
    ] {
        let (out, right) = (dir(WEST), dir(WEST + 90.0));
        let outline: Vec<[f64; 2]> = (0..=6)
            .map(|k| {
                let t = (30.0 * f64::from(k) - 90.0).to_radians();
                let p = out * (0.55 + long * t.cos()) + right * wide * t.sin();
                (DVec2::from(center) + p).to_array()
            })
            .collect();
        s.extrude(&outline, FLAT + low, FLAT + high, finish, finish);
    }
    for turn in [-32.0, 32.0] {
        for (out, size, finish) in [(0.78, 0.18, WHITE), (0.83, 0.09, PUPIL)] {
            let [x, z] = around(turn, out);
            let eye = [x, FLAT + 4.1, z];
            kit.fine.disc(eye, WEST + turn, size, 0.08, finish);
        }
    }
}
