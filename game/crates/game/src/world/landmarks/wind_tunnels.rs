//! The great wind tunnels at Moffett Field, beside the Bayshore Freeway:
//! the loop of the 40 by 80 foot tunnel (1944), halls up to 53 m tall under
//! long brown gables, and the leg added in 1982 that runs out to the
//! northwest and flares into an air intake 124 m wide and 50 m tall. The
//! walls hang in a cage of white steel, and a water tower stands in the
//! middle of the loop.
//!
//! Sources: the outlines are OpenStreetMap's (ways 41841254, 461717887,
//! 891050716 and 1215777409, © OpenStreetMap contributors, ODbL). Every
//! height and roof line is measured in the USGS 3DEP point cloud of Santa
//! Clara County (2020, public domain). The steel cage, the intake's vanes
//! and the colors are by eye from NASA's photographs from the air (public
//! domain).

use super::kit::{rect, Finish, Kit};
use super::theme_park::{paint, stick, tube};
use super::{Landmark, Replace};
use bevy::math::{DVec2, DVec3};

pub const WIND_TUNNELS: Landmark = Landmark {
    name: "Ames Wind Tunnels",
    at: (37.4160, -122.0635),
    replaces: &[Replace::Containing(37.4151, -122.063194)],
    bounds: [[-162.0, -1.5, -173.0], [135.0, 54.5, 233.0]],
    build,
};

const WALL: Finish = Finish::Panels {
    rgb: 0xB4B9BB,
    size: [7.6, 9.0],
    joint: 0.25,
    tone: 0.2,
};
/// The walls of the hall the models are tried in, which has no cage.
const SMOOTH: Finish = Finish::Panels {
    rgb: 0xD3CDBC,
    size: [9.0, 4.0],
    joint: 0.06,
    tone: 0.12,
};
const ROOF: Finish = Finish::Paint(0x776C5D, 0.9, 0.0);
const BLUE: u32 = 0x8E98A3;
const STEEL: u32 = 0xD3D8DA;
const RIM: Finish = Finish::Paint(0xD8DCDC, 0.6, 0.0);
const VANES: Finish = Finish::Slats(0x9AA3A8, 0.7, 0.1);
const GLASS: Finish = Finish::Paint(0x3B4348, 0.5, 0.0);

/// The halls of the loop: the middle of each, its length and width, the
/// way its ridge runs, and its eaves and ridge.
const HALLS: [([f64; 2], [f64; 2], f64, [f64; 2]); 10] = [
    // The west side, a step higher at each stretch toward the south.
    ([27.5, -1.0], [78.0, 37.0], 0.0, [35.2, 40.4]),
    ([28.0, 59.0], [42.0, 48.0], 0.0, [36.6, 43.0]),
    ([27.5, 92.0], [24.0, 50.0], 0.0, [38.6, 45.1]),
    ([27.5, 122.0], [36.0, 52.0], 0.0, [42.8, 49.4]),
    ([27.5, 184.0], [88.0, 56.0], 0.0, [46.4, 53.2]),
    // The north side, two gables side by side.
    ([62.0, -22.0], [36.0, 32.0], 0.0, [35.2, 40.0]),
    ([96.5, -22.0], [36.0, 37.0], 0.0, [35.2, 41.0]),
    // The narrow duct down the east side.
    ([95.5, 34.0], [76.0, 32.0], 0.0, [27.0, 29.4]),
    // The south end of the east side, and what joins it to the west.
    ([96.5, 192.5], [71.0, 55.0], 0.0, [44.4, 53.0]),
    ([62.0, 200.0], [56.0, 14.0], 0.0, [44.0, 45.0]),
];

/// The leg to the northwest: how far along it, its southwest and northeast
/// sides, its eaves and its ridge.
const LEG: [[f64; 5]; 8] = [
    [-8.0, -15.6, 32.5, 37.3, 39.2],
    [96.0, -15.6, 32.5, 37.3, 39.2],
    [110.0, -16.5, 33.2, 38.3, 38.9],
    [122.0, -20.5, 37.5, 39.9, 40.3],
    [132.0, -29.0, 44.5, 42.4, 42.7],
    [141.0, -41.0, 57.0, 45.2, 45.4],
    [149.0, -52.3, 68.6, 45.4, 45.6],
    [155.0, -52.3, 68.6, 45.4, 45.6],
];
/// The intake: how far along it stands, its sides and its top.
const INTAKE: [f64; 2] = [154.0, 164.0];
const MOUTH: [f64; 2] = [-53.7, 70.7];
const TOP: f64 = 50.4;
/// The bearing the leg runs on.
const NORTHWEST: f64 = 315.0;

/// The point `s` m along the leg and `c` m across it toward the northeast.
fn on(s: f64, c: f64) -> [f64; 2] {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    [(c - s) * half, -(c + s) * half]
}

fn build(kit: &mut Kit) {
    for (middle, size, bearing, roof) in HALLS {
        kit.body.gabled(middle, size, bearing, roof, WALL, ROOF);
    }
    test_hall(kit);
    leg(kit);
    intake(kit);
    water_tower(kit);
    cage(kit);
    for (middle, size) in [
        ([27.5, 94.0], [268.0, 56.0]),
        ([96.0, 94.0], [268.0, 55.0]),
        ([80.0, -22.0], [36.0, 70.0]),
        ([80.0, 200.0], [56.0, 88.0]),
    ] {
        kit.solid(&rect(middle, size, 0.0));
    }
    let sides = LEG.iter().map(|&[s, low, ..]| on(s, low));
    let back = LEG.iter().rev().map(|&[s, _, high, ..]| on(s, high));
    kit.solid(&sides.chain(back).collect::<Vec<_>>());
}

/// The hall across the east side where the models stand in the wind, with
/// a band of windows under each gable, and the duct that widens south of it.
fn test_hall(kit: &mut Kit) {
    let (middle, size) = ([102.5, 92.5], [41.0, 55.0]);
    let roof = [40.2, 48.4];
    kit.body.gabled(middle, size, 0.0, roof, SMOOTH, ROOF);
    for (z, facing) in [(72.0, 0.0), (113.0, 180.0)] {
        let band = [[-17.0, 35.2], [17.0, 35.2], [17.0, 38.0], [-17.0, 38.0]];
        kit.body.upright(&band, [102.5, 0.0, z], facing, 0.3, GLASS);
    }
    let ring = |z: f64, [west, east]: [f64; 2], eave: f64, ridge: f64| -> Vec<DVec3> {
        let middle = (west + east) / 2.0;
        let rim = [
            [east, -1.0],
            [east, eave],
            [middle, ridge],
            [west, eave],
            [west, -1.0],
        ];
        rim.map(|[x, y]| DVec3::new(x, y, z)).to_vec()
    };
    let rings = [
        ring(112.0, [82.0, 110.0], 25.2, 26.8),
        ring(134.0, [80.0, 111.0], 26.2, 28.4),
        ring(158.0, [69.5, 122.5], 34.0, 37.0),
    ];
    tube(&mut kit.body, &rings, paint(0xB4B9BB));
}

fn leg(kit: &mut Kit) {
    let ring = |[s, low, high, eave, ridge]: [f64; 5]| -> Vec<DVec3> {
        let rim = [
            [low, -1.0],
            [low, eave],
            [(low + high) / 2.0, ridge],
            [high, eave],
            [high, -1.0],
        ];
        rim.map(|[c, y]| {
            let [x, z] = on(s, c);
            DVec3::new(x, y, z)
        })
        .to_vec()
    };
    let rings = LEG.map(ring);
    tube(&mut kit.body, &rings, paint(0xB4B9BB));
    // Its roof, blue but for the pale stretch over the models.
    for (k, color) in [(0, BLUE), (1, 0xB4A9A6), (2, BLUE)] {
        let from = 14.0 + 28.0 * f64::from(k);
        let over = |s: f64| -> Vec<DVec3> {
            [[-16.2, 37.2], [8.45, 39.7], [33.1, 37.2]]
                .map(|[c, y]| {
                    let [x, z] = on(s, c);
                    DVec3::new(x, y, z)
                })
                .to_vec()
        };
        let rings = [over(from), over(from + 28.0)];
        tube(&mut kit.body, &rings, paint(color));
    }
}

/// The mouth of the intake: a deep white rim round a wall of vanes.
fn intake(kit: &mut Kit) {
    let [near, far] = INTAKE;
    let [low, high] = MOUTH;
    let box_of = |s: [f64; 2], c: [f64; 2]| {
        let middle = on((s[0] + s[1]) / 2.0, (c[0] + c[1]) / 2.0);
        rect(middle, [s[1] - s[0], c[1] - c[0]], NORTHWEST)
    };
    let body = &mut kit.body;
    for side in [[low, low + 5.0], [high - 5.0, high]] {
        body.extrude(&box_of([near, far], side), 0.0, TOP, RIM, RIM);
    }
    let inner = [low + 5.0, high - 5.0];
    body.extrude(&box_of([near, far], inner), 45.4, TOP, RIM, RIM);
    body.extrude(&box_of([near, far], inner), 0.0, 2.5, RIM, RIM);
    let vanes = box_of([near + 1.0, near + 5.0], inner);
    body.extrude(&vanes, 2.4, 45.5, VANES, RIM);
    // The posts between its bays.
    for k in 1..8 {
        let c = inner[0] + (inner[1] - inner[0]) * f64::from(k) / 8.0;
        let post = box_of([near + 4.0, far - 1.0], [c - 0.5, c + 0.5]);
        kit.body.extrude(&post, 2.4, 45.5, RIM, RIM);
    }
    kit.solid(&box_of(INTAKE, MOUTH));
}

fn water_tower(kit: &mut Kit) {
    let middle @ [x, z] = [64.8, 16.0];
    let tank = [
        [1.0, 34.5],
        [5.0, 35.6],
        [7.2, 38.0],
        [7.2, 44.8],
        [0.0, 48.0],
    ];
    kit.body.turned(middle, &tank, 14, 0.0, RIM);
    kit.body.cylinder(middle, 0.9, 0.0, 35.0, RIM, RIM);
    for k in 0..6 {
        let out = super::kit::dir(60.0 * f64::from(k) + 30.0);
        let foot = [x + out.x * 9.5, 0.0, z + out.y * 9.5];
        let head = [x + out.x * 6.6, 38.5, z + out.y * 6.6];
        kit.body.bar(foot, head, 0.6, RIM);
    }
}

/// The steel the walls hang in, a step out from them: posts every 7.6 m,
/// rails across them, and crossed braces that show from near by.
fn cage(kit: &mut Kit) {
    let leg_side = |k: usize, side: usize| {
        let [s, eave] = [LEG[k][0].max(4.0), LEG[k][3]];
        let out = if side == 1 { -1.6 } else { 1.6 };
        (on(s, LEG[k][side] + out), eave)
    };
    let mut walls = vec![
        ([7.4, 27.0], [7.4, 38.0], 34.8),
        ([2.4, 38.0], [2.4, 80.0], 36.0),
        ([0.9, 80.0], [0.9, 104.0], 38.2),
        ([-0.1, 104.0], [-0.1, 140.0], 42.4),
        ([-2.1, 141.0], [-2.1, 229.6], 46.0),
        ([-2.1, 229.6], [125.6, 229.6], 44.0),
        ([125.6, 158.0], [125.6, 229.6], 44.0),
        ([9.0, -41.6], [116.6, -41.6], 34.8),
        ([116.6, -41.6], [116.6, -4.0], 34.8),
        ([113.1, -4.0], [113.1, 71.0], 26.6),
    ];
    for k in 0..6 {
        for side in [1, 2] {
            let ((a, low), (b, _)) = (leg_side(k, side), leg_side(k + 1, side));
            walls.push((a, b, low - 0.4));
        }
    }
    for (a, b, top) in walls {
        let (a, b) = (DVec2::from(a), DVec2::from(b));
        let bays = (a.distance(b) / 7.6).round().max(1.0) as usize;
        let at = |k: usize, y: f64| {
            let p = a.lerp(b, k as f64 / bays as f64);
            DVec3::new(p.x, y, p.y)
        };
        let levels = (top / 11.0).round();
        let level = |j: f64| top * j / levels;
        for k in 0..=bays {
            stick(&mut kit.body, at(k, -0.5), at(k, top), 0.7, paint(STEEL));
        }
        for j in 1..=levels as usize {
            let (low, high) = (level(j as f64 - 1.0), level(j as f64));
            let ends = (at(0, high), at(bays, high));
            stick(&mut kit.signature, ends.0, ends.1, 0.45, paint(STEEL));
            for k in 0..bays {
                let (from, to) = if (j + k) % 2 == 0 {
                    (low, high)
                } else {
                    (high, low)
                };
                let brace = (at(k, from), at(k + 1, to));
                stick(&mut kit.fine, brace.0, brace.1, 0.3, paint(STEEL));
            }
        }
    }
}
