//! The big garage of Santana Row on Winchester Boulevard, six open decks
//! behind a front in pieces: a glass stair at the corner in a red portal
//! with the street's name down a blade, an orange screen, a tall louvre in
//! a white frame, a yellow-green screen, and PARK down a second blade; and
//! behind it the long building in four colors on the Row itself. The
//! map has the two as one. Sources as in `santana_row_parts.rs` (ways
//! 142697821 and 142697822).

use super::kit::{rect, Finish, Kit, Room};
use super::santana_row_parts::{
    awnings, bays, blade, cornice, marks, rails, sheet, shops, windows, Look, Plot, DARK, FLAT,
    HOMES, WHITE,
};
use super::trim::bands;
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const GARAGE: Landmark = Landmark {
    name: "Santana Row, the garage",
    at: (37.322209, -121.949836),
    replaces: &[Replace::Named("Winchester Garage")],
    bounds: [[-12.0, -3.0, -42.0], [168.0, 27.0, 96.0]],
    build,
};

const PLOT: Plot = Plot([-180.0, -190.0]);
const DECKS: Finish = Finish::Windows {
    kind: Kind::Garage,
    look: 10,
    floor: 3.15,
    ground: 3.4,
};
const CONCRETE: Finish = Finish::Paint(0x9FA4A6, 0.9, 0.0);
const RED: Finish = Finish::Paint(0xB93A42, 0.8, 0.0);
const ORANGE: Finish = Finish::Paint(0xE38F35, 0.8, 0.0);
const LIME: Finish = Finish::Paint(0xB3B85C, 0.8, 0.0);
const LOUVRE: Finish = Finish::Slats(0x59616A, 0.6, 0.3);
const SLOT: Finish = Finish::Paint(0x4A3524, 0.9, 0.0);
const BLACK: Finish = Finish::Paint(0x1E1F21, 0.5, 0.2);
const LETTER: Finish = Finish::Ink {
    rgb: 0xF3F1EA,
    under: 0x1E1F21,
    rough: 0.5,
    metal: 0.0,
};
const STAIR: Finish = Finish::Glass {
    room: Room::Stair,
    tint: 0x2A2D31,
    floor: 3.15,
    ground: 3.4,
};
const SPLIT: Finish = Finish::Paint(0x5B5F63, 0.5, 0.4);

fn build(kit: &mut Kit) {
    decks(kit);
    front(kit);
    row(kit);
}

/// The open decks, their parapet, stairs and rooftop canopy.
fn decks(kit: &mut Kit) {
    let outline = PLOT.span([-186.0, -70.4], [-227.4, -153.8]);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, 19.2, DECKS, FLAT);
    bands(b, &outline, [19.0, 20.4], 0.4, -0.2, CONCRETE);
    b.extrude(
        &PLOT.span([-143.0, -98.0], [-190.4, -171.5]),
        22.2,
        22.5,
        CONCRETE,
        FLAT,
    );
    for x in [-140.0, -120.5, -101.0] {
        for z in [-188.0, -174.0] {
            b.extrude(
                &rect(PLOT.at([x, z]), [0.4, 0.4], 0.0),
                19.0,
                22.2,
                CONCRETE,
                CONCRETE,
            );
        }
    }
    for (x, z, top) in [
        ([-76.4, -70.0], [-227.8, -222.0], 25.0),
        ([-76.6, -69.9], [-181.0, -171.8], 22.6),
    ] {
        b.extrude(&PLOT.span(x, z), 0.0, top, CONCRETE, FLAT);
    }
    kit.solid(&outline);
}

/// The front on Winchester Boulevard, north to south.
fn front(kit: &mut Kit) {
    const FACE: f64 = -186.0;
    let wall = PLOT.wall([FACE, -153.8], [FACE, -227.4]);
    // How far along the wall a point `z` south of the street's is.
    let along = |z: f64| -153.8 - z;
    let b = &mut kit.body;
    let stair = PLOT.span([-187.0, -180.5], [-228.2, -221.0]);
    b.extrude(&stair, 0.0, 22.2, STAIR, FLAT);
    b.extrude(
        &PLOT.span([-187.2, -180.3], [-228.4, -220.9]),
        22.2,
        22.5,
        WHITE,
        FLAT,
    );
    // The red portal round the blade, open to the decks behind it.
    let red = |x: [f64; 2], z: [f64; 2]| PLOT.span(x, z);
    for (z, y) in [
        ([-221.0, -219.9], [0.0, 22.2]),
        ([-216.6, -215.5], [0.0, 22.2]),
        ([-219.9, -216.6], [19.2, 22.2]),
        ([-219.9, -216.6], [0.0, 4.4]),
    ] {
        b.extrude(&red([-187.3, -184.0], z), y[0], y[1], RED, FLAT);
    }
    for k in 0..4 {
        let y = 7.0 + 3.15 * f64::from(k);
        b.extrude(
            &red([-186.6, -185.6], [-219.9, -216.6]),
            y,
            y + 0.9,
            RED,
            RED,
        );
    }
    b.extrude(
        &PLOT.span([-186.8, -185.8], [-215.5, -199.2]),
        3.4,
        16.4,
        ORANGE,
        ORANGE,
    );
    b.extrude(
        &PLOT.span([-186.8, -185.8], [-182.6, -160.4]),
        3.4,
        18.4,
        LIME,
        LIME,
    );
    // The louvre in its white frame.
    b.extrude(
        &PLOT.span([-186.7, -185.8], [-197.6, -183.6]),
        3.0,
        21.7,
        LOUVRE,
        LOUVRE,
    );
    for (z, y) in [
        ([-198.2, -197.6], [0.0, 22.3]),
        ([-183.6, -183.0], [0.0, 22.3]),
        ([-197.6, -183.6], [21.7, 22.3]),
    ] {
        b.extrude(&PLOT.span([-187.6, -185.6], z), y[0], y[1], WHITE, WHITE);
    }
    kit.solid(&stair);

    let f = &mut kit.fine;
    for (wall, long) in [
        (PLOT.wall([-187.0, -228.2], [-180.5, -228.2]), 6.5),
        (PLOT.wall([-187.0, -221.0], [-187.0, -228.2]), 7.2),
    ] {
        let mut grid: Vec<_> = (0..=7)
            .map(|k| 0.1 + 3.13 * f64::from(k))
            .map(|y| [[0.0, y], [long, y]])
            .collect();
        grid.extend(
            (0..=4)
                .map(|k| long * f64::from(k) / 4.0)
                .map(|a| [[a, 0.0], [a, 22.0]]),
        );
        marks(f, wall, 0.03, &grid, 0.14, SPLIT);
    }
    // Slots down the orange screen, fins down the other.
    let slots = [-212.5, -209.3, -206.1, -202.9].map(|z| [[along(z), 5.2], [along(z), 14.2]]);
    marks(f, wall, 0.83, &slots, 0.55, SLOT);
    let fins: Vec<_> = (0..12)
        .map(|k| along(-181.6 + 1.84 * f64::from(k)))
        .map(|a| [[a, 3.5], [a, 18.3]])
        .collect();
    marks(f, wall, 0.83, &fins, 0.16, WHITE);
    let gaps = [-176.0, -166.8].map(|z| [[along(z), 4.5], [along(z), 17.0]]);
    marks(f, wall, 0.84, &gaps, 0.45, SLOT);
    // A white shop front at the south end of the ground floor.
    shops(f, wall, [along(-160.4), along(-182.0)], 3.2, 5, WHITE);
    blade(
        f,
        wall,
        along(-218.2),
        [4.6, 18.6],
        "SANTANA ROW",
        1.0,
        [BLACK, LETTER],
    );
    blade(
        f,
        wall,
        along(-158.4),
        [8.4, 17.2],
        "PARK",
        1.55,
        [BLACK, LETTER],
    );
    let [x, z] = PLOT.at([FACE, -158.4]);
    for (out, top) in [(0.4, 20.4), (0.95, 19.8), (1.5, 19.0), (2.05, 18.2)] {
        f.extrude(
            &rect([x - out, z], [0.3, 0.3], 90.0),
            6.0,
            top,
            BLACK,
            BLACK,
        );
    }
    for y in [8.62, 10.67, 12.72, 14.77, 16.82] {
        f.extrude(
            &rect([x - 1.3, z], [2.9, 0.5], 90.0),
            y,
            y + 0.16,
            WHITE,
            WHITE,
        );
    }
}

/// The building along the Row, its fronts in the street's colors: from the
/// north sand, coral, white and slate blue, the last with pylons that rise
/// past the roof.
fn row(kit: &mut Kit) {
    const GROUND: f64 = 1.3;
    const EAST: f64 = -17.4;
    const WEST: f64 = -48.4;
    let colors = [
        ([-228.0, -197.0], 0xD9C08A, 18.9),
        ([-197.0, -166.0], 0xC98A78, 18.4),
        ([-166.0, -141.0], 0xDDD8CC, 19.6),
        ([-141.0, -98.2], 0x8D9AAF, 18.9),
    ];
    for (z, rgb, top) in colors {
        let top = GROUND + top;
        let paint = Finish::Stucco(rgb);
        let outline = PLOT.span([WEST, EAST], z);
        let b = &mut kit.body;
        b.extrude(&outline, 0.0, top, paint, FLAT);
        cornice(b, &outline, [top - 0.4, top + 0.05], 0.35, WHITE);
        cornice(b, &outline, [GROUND + 5.3, GROUND + 5.7], 0.2, WHITE);
        let long = z[1] - z[0];
        let count = (long / 5.2).round() as usize;
        let look = Look {
            surround: WHITE,
            glass: HOMES,
            bars: DARK,
        };
        let ys = [6.9, 10.4, 13.9].map(|y| GROUND + y);
        let street = PLOT.wall([EAST, z[0]], [EAST, z[1]]);
        let back = PLOT.wall([WEST, z[1]], [WEST, z[0]]);
        let f = &mut kit.fine;
        let middles = bays([0.0, long], count);
        windows(f, street, &middles, &ys, [2.3, 2.2], look);
        windows(f, back, &middles, &ys, [1.9, 2.0], look);
        let odd: Vec<f64> = middles.iter().copied().skip(1).step_by(2).collect();
        rails(f, street, &odd, &ys[1..2], 2.7);
        shops(f, street, [0.6, long - 0.6], GROUND + 4.6, count, WHITE);
        awnings(f, street, &odd, GROUND + 3.3, [3.6, 0.9], DARK);
    }
    let slate = Finish::Stucco(0x8D9AAF);
    for z in [-140.6, -126.6, -112.6, -98.6] {
        for x in [EAST + 0.1, WEST - 0.1] {
            let pylon = rect(PLOT.at([x, z]), [1.3, 1.3], 0.0);
            kit.body.extrude(&pylon, 0.0, GROUND + 20.6, slate, RED);
        }
    }
    let ends = [
        PLOT.wall([WEST, -228.0], [EAST, -228.0]),
        PLOT.wall([EAST, -98.2], [WEST, -98.2]),
    ];
    for end in ends {
        let f = &mut kit.fine;
        let look = Look {
            surround: WHITE,
            glass: HOMES,
            bars: DARK,
        };
        let ys = [6.9, 10.4, 13.9].map(|y| GROUND + y);
        windows(f, end, &bays([0.0, 31.0], 6), &ys, [2.3, 2.2], look);
        shops(f, end, [0.6, 30.4], GROUND + 4.6, 5, WHITE);
    }
    kit.solid(&PLOT.span([WEST, EAST], [-228.0, -98.2]));
    // The low service strip and bridge between the two.
    let low = PLOT.span([-57.2, WEST], [-226.7, -146.0]);
    kit.body.extrude(&low, 0.0, GROUND + 6.6, CONCRETE, FLAT);
    kit.solid(&low);
    let bridge = PLOT.span([-70.4, WEST], [-164.5, -159.6]);
    kit.body.extrude(&bridge, 10.0, 13.2, CONCRETE, FLAT);
    let podium = PLOT.span([-100.0, -70.4], [-153.8, -102.0]);
    kit.body.extrude(&podium, 0.0, 4.4, CONCRETE, FLAT);
    kit.solid(&podium);
    let side = PLOT.wall([-70.4, -153.8], [-70.4, -102.0]);
    sheet(&mut kit.fine, side, 26.0, 1.0, [40.0, 2.2], 0.03, SLOT);
}
