//! South Hall, the blue and white exhibition tent behind the convention
//! center, between Market Street and Almaden Boulevard.
//!
//! Sources: ways 24168642 and 963865933 to 963865962 (© OpenStreetMap
//! contributors, ODbL). The section is measured from the USGS lidar survey
//! of Santa Clara County of 2020, public domain; the ends and the colors
//! are by eye from photographs on Wikimedia Commons, for shape and color
//! only.

use super::convention_center::{Axes, LOBBY};
use super::kit::{circle, Finish, Kit};
use super::{Landmark, Replace};

pub const SOUTH_HALL: Landmark = Landmark {
    name: "South Hall",
    // The middle of the tent.
    at: (37.328507, -121.887285),
    replaces: &[Replace::Named("South Hall")],
    bounds: [[-88.0, -1.5, -84.0], [84.0, 17.0, 86.0]],
    build: south_hall,
};

/// South Hall, a tent on steel ribs a block long: white above and blue
/// below with blue bands over the top, rounded and all blue at the south
/// end, and at the Market Street end a hood over a lower arched porch.
fn south_hall(kit: &mut Kit) {
    const TENT: Axes = Axes(45.8);
    /// The middle of the tent across.
    const MIDDLE: f64 = 0.7;
    const CLOTH: Finish = Finish::Paint(0xE8EAEA, 0.7, 0.0);
    const BLUE: Finish = Finish::Paint(0x2B71BC, 0.6, 0.0);
    const DRUM: Finish = Finish::Paint(0xB9BDC0, 0.4, 0.6);
    /// Where the round end meets the straight, where the end wall stands
    /// under the hood, the hood's edge and the porch's front.
    const ROUND: f64 = -80.9;
    const END: f64 = 84.0;
    const HOOD: f64 = 88.9;
    const PORCH: f64 = 92.8;
    /// Half the section of the tent and of the porch, `[out, up]` from the
    /// foot to the ridge; past the knee the cloth runs straight.
    const SIDE: [[f64; 2]; 6] = [
        [19.5, -1.4],
        [19.4, 3.2],
        [18.8, 5.6],
        [17.5, 7.3],
        [15.5, 8.5],
        [0.0, 14.8],
    ];
    const LOW: [[f64; 2]; 6] = [
        [14.2, -1.4],
        [14.1, 2.6],
        [13.3, 5.0],
        [12.4, 6.0],
        [11.2, 6.9],
        [0.0, 12.4],
    ];
    // Both halves of a section drawn in by `by`, from one foot to the other.
    let section = |half: &[[f64; 2]; 6], by: f64| -> Vec<[f64; 2]> {
        let at = |side: f64, [out, up]: [f64; 2]| {
            let foot = up < 0.0;
            let out = if out > 0.0 { out - by } else { out };
            [MIDDLE + side * out, if foot { up } else { up - by }]
        };
        let left = half.iter().map(|&p| at(-1.0, p));
        let right = half.iter().rev().skip(1).map(|&p| at(1.0, p));
        left.chain(right).collect()
    };
    // The rim of cloth standing past an end wall.
    let hood = |half: &[[f64; 2]; 6]| -> Vec<[f64; 2]> {
        let inner = section(half, 0.6).into_iter().rev();
        section(half, 0.0).into_iter().chain(inner).collect()
    };

    let b = &mut kit.body;
    TENT.vault(b, &section(&SIDE, 0.0), [ROUND, END], BLUE);
    TENT.vault(b, &hood(&SIDE), [END, HOOD], BLUE);
    TENT.vault(b, &section(&LOW, 0.0), [END, PORCH], BLUE);
    TENT.vault(b, &hood(&LOW), [PORCH, 94.3], BLUE);
    TENT.vault(b, &section(&SIDE, 0.6), [END, END + 0.15], CLOTH);
    TENT.vault(b, &section(&LOW, 0.6), [PORCH, PORCH + 0.15], CLOTH);
    // The white cloth between the blue bands, on both slopes.
    for u in WHITES {
        for side in [-1.0, 1.0] {
            let slope = TENT.block(u, [MIDDLE, MIDDLE + side * 15.5]);
            let ridge = TENT.0 - 90.0 * side;
            b.slab(&slope, [8.56, 14.86], ridge, 0.3, CLOTH);
        }
    }
    let round = TENT.at(ROUND, MIDDLE);
    for k in 0..4 {
        let ([lower, from], [upper, to]) = (SIDE[k], SIDE[k + 1]);
        let from = if k == 0 { 0.0 } else { from };
        b.frustum(round, [lower, upper], [from, to], 24, [BLUE, BLUE]);
    }
    b.cone(round, 15.5, 8.5, 6.3, 24, BLUE);

    // White bands down the blue to the ground, and the ridge's drums.
    let f = &mut kit.fine;
    for u in [-57.2, -27.2, 2.8, 32.8, 62.7] {
        for side in [-1.0, 1.0] {
            for k in 0..4 {
                let [p, q] = [SIDE[k], SIDE[k + 1]]
                    .map(|[out, y]| TENT.up(u, y.max(0.0), MIDDLE + side * out));
                f.bar(p, q, 0.5, CLOTH);
            }
        }
    }
    for u in (0..11).map(|k| -72.0 + 15.0 * f64::from(k)) {
        f.cylinder(TENT.at(u, MIDDLE), 0.6, 14.4, 16.3, DRUM, DRUM);
    }
    // The porch: doors in a blue band, and the hall's name over them.
    let front = PORCH + 0.15;
    f.extrude(
        &TENT.block([front, front + 0.1], [-9.2, 9.6]),
        0.0,
        4.4,
        BLUE,
        BLUE,
    );
    for v in [-7.4, -3.7, 0.2, 4.1, 8.0] {
        let sill = TENT.up(front + 0.16, 0.0, v);
        f.doors(sill, TENT.0, [2.6, 2.5], [CLOTH, LOBBY]);
    }
    let name = TENT.up(front + 0.03, 5.8, MIDDLE);
    f.letters(name, TENT.0, "SOUTH HALL", 1.5, BLUE);

    kit.solid(&TENT.block([ROUND, HOOD], [MIDDLE - 19.5, MIDDLE + 19.5]));
    kit.solid(&circle(round, 19.5, 20));
    kit.solid(&TENT.block([HOOD, PORCH], [MIDDLE - 14.2, MIDDLE + 14.2]));
}

/// South Hall's white cloth along the tent; the gaps are its blue bands
/// (ways 963865933 to 963865955).
const WHITES: [[f64; 2]; 12] = [
    [-80.9, -70.9],
    [-68.4, -58.4],
    [-55.9, -40.9],
    [-38.4, -28.4],
    [-25.9, -11.0],
    [-8.5, 1.5],
    [4.0, 19.0],
    [21.5, 31.5],
    [34.0, 48.9],
    [51.4, 61.4],
    [63.9, 78.9],
    [81.4, 88.9],
];
