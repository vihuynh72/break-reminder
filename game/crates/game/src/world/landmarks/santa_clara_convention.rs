//! The Santa Clara Convention Center (1986) on Tasman Drive: a long white
//! hall and a wing bent round a forecourt, and between them a lobby under
//! five blue glass pyramids in a row, teal at their edges, over a zigzag
//! band of pale concrete with terracotta hoods. Behind it stand the hotel,
//! three white wings of fourteen floors set back one behind another, their
//! corners cut into balconies, under a crown of dark blue glass, and the
//! garage. The map has the three as one block 44 m tall.
//!
//! Sources: the outlines are OpenStreetMap's ways 27446284 (the center),
//! 1354415802 to 1354415806 (the pyramids, 17 m tall), 41946667 and
//! 616049089 (the hotel and its glass canopy) and 58708653 (the garage)
//! (© OpenStreetMap contributors, ODbL), simplified to a meter. The top of
//! the hotel is Santa Clara County's 43.9 m; how its wings lie, its floors
//! and the front's bands are measured on photographs on Wikimedia Commons
//! ("Santa Clara Convention Center - panoramio.jpg",
//! "Santaclaraconventioncenter.jpg", and the hotel's from Great America
//! Parkway, in "High-rises in Santa Clara, California").

use super::kit::{band, bearing, dir, rect, Finish, Kit, Room};
use super::trim::curtain;
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

/// Behind the lobby, where the outlines are measured from.
const AT: (f64, f64) = (37.4045, -121.9755);

pub const CENTER: Landmark = Landmark {
    name: "Santa Clara Convention Center",
    at: AT,
    replaces: &[Replace::Containing(37.4045, -121.9755)],
    bounds: [[-121.0, -2.5, -52.0], [190.5, 18.0, 83.0]],
    build: center,
};
pub const HOTEL: Landmark = Landmark {
    name: "Santa Clara Convention Center, the hotel",
    at: AT,
    replaces: &[Replace::Containing(37.4045, -121.9755)],
    bounds: [[-130.0, -2.5, -124.0], [-45.0, 45.0, -3.0]],
    build: hotel,
};
pub const GARAGE: Landmark = Landmark {
    name: "Santa Clara Convention Center, the garage",
    at: AT,
    replaces: &[Replace::Containing(37.4045, -121.9755)],
    bounds: [[-39.0, -2.5, -231.0], [110.5, 15.0, -62.0]],
    build: garage,
};

const WHITE: Finish = Finish::Panels {
    rgb: 0xECEAE3,
    size: [6.0, 3.0],
    joint: 0.05,
    tone: 0.12,
};
/// Board-marked concrete, in courses a meter tall.
const CONCRETE: Finish = Finish::Panels {
    rgb: 0xCFCCC2,
    size: [7.0, 1.0],
    joint: 0.05,
    tone: 0.2,
};
const PIER: Finish = Finish::Paint(0xBDB9AE, 0.9, 0.0);
const TERRACOTTA: Finish = Finish::Tile(0xA95F4B);
const TEAL: Finish = Finish::Paint(0x5DB5A8, 0.6, 0.0);
const ROOF: Finish = Finish::Deck(0);
/// The pyramids' panes and the white bars across them.
const PYRAMID: Finish = Finish::Paint(0x2A5472, 0.12, 0.55);
const BARS: Finish = Finish::Paint(0xA9CDCB, 0.6, 0.0);
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2C4A50,
    floor: 5.0,
    ground: 5.0,
};
const ROOMS: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x2F5569,
    floor: FLOOR as f32,
    ground: FLOOR as f32,
};
const CROWN: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x1F4560,
    floor: 3.0,
    ground: 3.0,
};
const CREAM: Finish = Finish::Paint(0xEBE5D8, 0.85, 0.0);

/// The underside and the top of the band over the doors.
const HEAD: f64 = 4.4;
const BAND: f64 = 7.4;

/// The wing west of the forecourt.
const WING: [[f64; 2]; 8] = [
    [-24.0, 25.3],
    [-33.5, 34.7],
    [-31.2, 37.0],
    [-75.2, 80.1],
    [-118.0, 36.6],
    [-80.0, -2.1],
    [-66.2, -12.5],
    [-45.0, -33.3],
];
/// The lobby, its front in three points.
const MIDDLE: [[f64; 2]; 14] = [
    [-24.0, 25.3],
    [-14.5, 34.9],
    [-5.8, 26.3],
    [3.1, 35.3],
    [12.4, 26.2],
    [20.0, 33.9],
    [28.7, 25.3],
    [31.7, 28.3],
    [37.6, 22.5],
    [42.3, -41.1],
    [37.3, -46.9],
    [-22.8, -47.6],
    [-28.3, -42.3],
    [-45.0, -33.3],
];
/// The exhibition hall.
const HALL: [[f64; 2]; 13] = [
    [37.6, 22.5],
    [82.7, 68.5],
    [80.1, 71.1],
    [107.5, 76.7],
    [109.0, 71.0],
    [149.0, 71.0],
    [147.3, 68.7],
    [188.7, 28.0],
    [115.5, -45.6],
    [103.0, -50.3],
    [68.2, -50.9],
    [55.1, -37.5],
    [42.3, -41.1],
];

/// A strip of ground `from` to `to` m out from the line from `a` to `b`,
/// whose front is on the left of the way from one to the other.
fn strip(a: [f64; 2], b: [f64; 2], [from, to]: [f64; 2]) -> Vec<[f64; 2]> {
    let (p, q) = (DVec2::from(a), DVec2::from(b));
    let out = dir(bearing(a, b) - 90.0);
    [p + out * from, q + out * from, q + out * to, p + out * to]
        .map(|c| c.to_array())
        .to_vec()
}

fn center(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&HALL, 0.0, 13.2, WHITE, ROOF);
    b.extrude(&WING, 0.0, 12.6, WHITE, ROOF);
    // The lobby's glass stands back under the band; its roof is higher
    // behind the pyramids.
    let mut glass = vec![[-23.0, 22.5], [35.0, 22.5]];
    glass.extend(&MIDDLE[9..]);
    b.extrude(&glass, 0.0, HEAD + 0.1, LOBBY, ROOF);
    b.extrude(&MIDDLE, HEAD, BAND, CONCRETE, ROOF);
    let back = [
        [-34.0, 9.0],
        [38.6, 9.0],
        [42.3, -41.1],
        [37.3, -46.9],
        [-22.8, -47.6],
        [-28.3, -42.3],
        [-45.0, -33.3],
    ];
    b.extrude(&back, 0.0, 12.9, WHITE, ROOF);
    for outline in [&HALL[..], &WING[..], &glass[..], &back[..]] {
        kit.solid(outline);
    }
    lobby(kit);
    pyramids(kit);
    sides(kit);
}

/// What stands under and on the band across the lobby's front: columns
/// spreading to carry it, terracotta hoods on its three points and a teal
/// line along its top.
fn lobby(kit: &mut Kit) {
    let columns = [
        [-14.5, 30.6],
        [-5.8, 24.4],
        [3.1, 31.0],
        [12.4, 24.4],
        [20.0, 29.8],
        [29.6, 24.4],
    ];
    for c in columns {
        let b = &mut kit.body;
        b.turned(
            c,
            &[[0.75, 0.0], [0.75, 2.6], [2.0, HEAD + 0.05]],
            8,
            180.0,
            PIER,
        );
    }
    kit.posts(&columns, 0.75);
    for c in [[-14.5, 29.3], [3.1, 29.7], [20.0, 28.5]] {
        kit.body.turned(
            c,
            &[[7.4, HEAD - 0.1], [7.4, HEAD + 0.15], [5.6, 6.7]],
            8,
            180.0,
            TERRACOTTA,
        );
    }
    let rim: Vec<[f64; 2]> = MIDDLE[..9].to_vec();
    kit.body
        .extrude(&band(&rim, 0.3), BAND - 0.1, BAND + 0.12, TEAL, TEAL);
    // The doors' frames.
    let face = [[-23.0, 22.5], [35.0, 22.5]];
    curtain(
        &mut kit.fine,
        face,
        180.0,
        [0.0, HEAD, HEAD],
        [1.8, 2.7, 0.12],
        TEAL,
    );
    kit.fine.door_drawn([3.1, 0.0, 22.5], 180.0, 20.0);
}

/// The five pyramids, corner to the front and standing into one another,
/// with teal edges and a teal band near the top, and pale bars across the
/// panes that face the street.
fn pyramids(kit: &mut Kit) {
    const HALF: f64 = 9.2;
    const FOOT: f64 = 7.3;
    const TOP: f64 = 17.0;
    const RING: f64 = 13.7;
    for k in 0..5 {
        let c = [-10.0 + 8.4 * f64::from(k), 21.0];
        let up = |t: f64, side: DVec2| -> [f64; 3] {
            // `t` of the way from the foot to the peak along an edge.
            let r = HALF * (1.0 - t);
            [
                c[0] + side.x * r,
                FOOT + (TOP - FOOT) * t,
                c[1] + side.y * r,
            ]
        };
        let b = &mut kit.body;
        b.turned(c, &[[HALF, FOOT], [0.0, TOP]], 4, 45.0, PYRAMID);
        let r = |h: f64| HALF * (TOP - h) / (TOP - FOOT);
        let ring = [[r(RING) + 0.12, RING], [r(RING + 0.45) + 0.12, RING + 0.45]];
        b.turned(c, &ring, 4, 45.0, TEAL);
        let s = &mut kit.signature;
        let sides = [90.0, 180.0, 270.0, 0.0].map(dir);
        for (j, &side) in sides.iter().enumerate() {
            s.bar(up(0.0, side), up(1.0, side), 0.22, TEAL);
            if j < 3 {
                s.bar(up(0.0, side), up(0.0, sides[j + 1]), 0.3, TEAL);
            }
        }
        // On each pane toward the street, bars that run with one edge.
        let f = &mut kit.fine;
        for (from, to) in [(sides[1], sides[0]), (sides[1], sides[2])] {
            for n in 1..7 {
                let t = f64::from(n) / 7.0;
                let (p, q) = (up(0.0, from), up(0.0, to));
                let foot = [0, 1, 2].map(|i| p[i] + (q[i] - p[i]) * t);
                f.bar(foot, up(t, from), 0.09, BARS);
            }
        }
    }
    kit.signature
        .cylinder([3.1, 8.5], 0.1, 12.8, 13.4, TEAL, TEAL);
}

/// The fronts either side of the forecourt: glass at the ground, terracotta
/// slopes over each floor of the wing, and the hall's low glass front with
/// its pointed hoods under a teal beam.
fn sides(kit: &mut Kit) {
    for (a, b) in [(WING[2], WING[3]), (WING[3], WING[4])] {
        let uphill = bearing(a, b) + 90.0;
        let (s, long) = (&mut kit.body, DVec2::from(a).distance(DVec2::from(b)));
        s.extrude(&strip(a, b, [-0.3, 0.12]), 0.0, 4.1, LOBBY, PIER);
        s.slab(
            &strip(a, b, [0.0, 1.9]),
            [4.0, 6.4],
            uphill,
            0.3,
            TERRACOTTA,
        );
        s.extrude(&strip(a, b, [-0.3, 0.12]), 8.3, 9.6, LOBBY, PIER);
        s.slab(
            &strip(a, b, [0.0, 1.5]),
            [9.5, 12.0],
            uphill,
            0.3,
            TERRACOTTA,
        );
        for k in 0..=(long / 8.0) as usize {
            let p = DVec2::from(a).lerp(b.into(), (k as f64 * 8.0 + 1.5) / long);
            let q = p + dir(uphill + 180.0) * 1.3;
            let post = rect(q.to_array(), [0.7, 0.7], uphill);
            s.extrude(&post, 0.0, 4.3, PIER, PIER);
        }
    }
    let (a, b) = (HALL[1], HALL[0]);
    let s = &mut kit.body;
    s.extrude(&strip(a, b, [-0.4, 0.5]), 0.0, 4.6, LOBBY, PIER);
    s.extrude(&strip(a, b, [-0.4, 0.8]), 4.6, 7.6, CONCRETE, PIER);
    s.extrude(&strip(a, b, [-0.4, 1.0]), 7.6, 8.1, TEAL, TEAL);
    let facing = bearing(a, b) - 90.0;
    let long = DVec2::from(a).distance(DVec2::from(b));
    for k in 0..4 {
        let p = DVec2::from(a).lerp(b.into(), (8.0 + 16.0 * f64::from(k)) / long);
        let q = p + dir(facing) * 1.1;
        let hood = [[-6.0, 6.6], [6.0, 6.6], [0.0, 3.0]];
        s.upright(&hood, [q.x, 0.0, q.y], facing, 0.7, TERRACOTTA);
    }
    // The hall's street end: the same glass and concrete.
    let (a, b) = (HALL[5], HALL[4]);
    s.extrude(&strip(a, b, [-0.4, 0.4]), 0.0, 4.6, LOBBY, PIER);
    s.extrude(&strip(a, b, [-0.4, 0.6]), 4.6, 7.6, CONCRETE, PIER);
    s.extrude(&strip(a, b, [-0.4, 0.8]), 7.6, 8.1, TEAL, TEAL);
}

/// One floor of the hotel.
const FLOOR: f64 = 2.75;
/// The hotel's roofs, fourteen floors up, and the top of its glass crown.
const WINGS: f64 = 14.0 * FLOOR;
const TOP: f64 = 43.9;
/// The way the wings' long fronts face.
const FRONT: f64 = 315.0;

/// The point `s` m along the hotel's fronts to the south-west and `n` m
/// toward where they face.
fn on(s: f64, n: f64) -> [f64; 2] {
    (dir(FRONT) * n + dir(FRONT - 90.0) * s).to_array()
}

fn hotel(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&PODIUM, 0.0, 4.6, LOBBY, ROOF);
    b.extrude(&PODIUM, 4.6, 8.0, CREAM, ROOF);
    kit.solid(&PODIUM);
    for (s, n) in [(-28.0, 137.0), (-5.0, 126.5), (18.0, 116.0)] {
        wing(kit, s, n);
    }
    // Behind the wings the core, banded as they are, and on it the crown:
    // two glass blocks, their fronts sloping back at the top.
    for (s, n, wide, deep) in [(9.0, 104.0, 26.0, 16.0), (32.0, 94.0, 17.0, 14.0)] {
        let [x, z] = on(s, n);
        let core = |by: f64| rect([x, z], [deep - by, wide - by], FRONT);
        let foot = FLOOR * 11.0;
        kit.body.extrude(&core(0.5), 7.9, foot, ROOMS, CREAM);
        for floor in 2..11 {
            let y = FLOOR * f64::from(floor);
            kit.body
                .extrude(&core(0.0), y - 0.35, y + 1.05, CREAM, CREAM);
        }
        let profile = [
            [-deep / 2.0, foot],
            [deep / 2.0, foot],
            [deep / 2.0, TOP],
            [-deep / 2.0 + 2.2, TOP],
            [-deep / 2.0, TOP - 2.2],
        ];
        kit.body
            .upright(&profile, [x, 0.0, z], FRONT - 90.0, wide, CROWN);
    }
    // The glass canopy over the drive, on its columns.
    let canopy = [
        [-109.8, -48.8],
        [-113.7, -44.9],
        [-127.8, -59.0],
        [-127.7, -78.6],
        [-117.5, -88.9],
        [-117.5, -71.6],
        [-110.1, -65.1],
    ];
    kit.body.extrude(&canopy, 5.2, 5.7, TEAL, TEAL);
    let posts = [[-125.5, -60.5], [-125.5, -77.0], [-114.0, -48.5]];
    kit.body.columns(&posts, 0.6, 0.0, 5.3, PIER);
    kit.posts(&posts, 0.3);
}

/// One wing, its front's north-east end `s` m along and `n` m out: bands of
/// cream between ribbons of blue glass, the south-west corner cut into deep
/// balconies, and the top three floors stepping back from it.
fn wing(kit: &mut Kit, s: f64, n: f64) {
    const LONG: f64 = 23.0;
    const DEEP: f64 = 19.0;
    // The outline, `back` m short of the full length, its corner cut `cut`
    // m, `by` m inside the walls.
    let plan = |back: f64, cut: f64, by: f64| {
        let end = s + LONG - back;
        [
            on(s + by, n - by),
            on(end - cut, n - by),
            on(end - by, n - cut),
            on(end - by, n - DEEP + by),
            on(s + by, n - DEEP + by),
        ]
    };
    let b = &mut kit.body;
    // The step back at each floor from the top.
    let step = |floor: usize| 3.6 * (floor as f64 - 10.0).max(0.0);
    for floor in 2..14 {
        let foot = FLOOR * floor as f64;
        let back = step(floor);
        b.extrude(&plan(back, 8.4, 0.25), foot, foot + FLOOR, ROOMS, CREAM);
        // The band under the ribbon, out to the balcony's edge.
        let rail = step(floor.max(1) - 1).min(back);
        b.extrude(
            &plan(rail, 6.0, 0.0),
            foot - 0.35,
            foot + 1.05,
            CREAM,
            CREAM,
        );
    }
    b.extrude(
        &plan(step(13), 6.0, 0.0),
        WINGS - 0.3,
        WINGS + 1.0,
        CREAM,
        ROOF,
    );
    b.extrude(&plan(0.0, 6.0, 0.0), 7.9, 2.0 * FLOOR + 2.6, CREAM, CREAM);
}

/// The hotel's low floors.
const PODIUM: [[f64; 2]; 16] = [
    [-117.5, -90.8],
    [-117.8, -71.6],
    [-110.1, -65.1],
    [-109.7, -44.0],
    [-104.0, -43.4],
    [-89.1, -29.2],
    [-85.7, -17.8],
    [-82.9, -5.0],
    [-72.9, -4.8],
    [-66.2, -12.5],
    [-65.4, -39.9],
    [-46.5, -39.9],
    [-46.7, -98.9],
    [-54.8, -114.3],
    [-88.2, -120.2],
    [-95.2, -112.6],
];

fn garage(kit: &mut Kit) {
    const PLAN: [[f64; 2]; 14] = [
        [-37.0, -105.0],
        [-31.5, -119.7],
        [-31.5, -148.0],
        [-37.5, -148.0],
        [-37.3, -229.6],
        [6.6, -230.0],
        [7.1, -211.6],
        [28.9, -211.7],
        [29.0, -193.2],
        [50.2, -193.2],
        [50.4, -175.0],
        [109.4, -101.5],
        [109.0, -63.5],
        [4.8, -64.0],
    ];
    let walls = Finish::Windows {
        kind: Kind::Garage,
        look: 9,
        floor: 3.1,
        ground: 3.4,
    };
    kit.body.extrude(&PLAN, 0.0, 13.2, walls, ROOF);
    kit.solid(&PLAN);
}
