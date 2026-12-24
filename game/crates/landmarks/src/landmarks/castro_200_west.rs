//! The west side of the 200 block of Castro Street in Mountain View, from
//! Villa Street to West Dana Street: the lodge hall at the corner, a row of
//! small shops, and among them the theater of 1926 behind its pink marquee.
//!
//! Sources: OpenStreetMap's ways 205718451, 205718450, 205718449,
//! 205718457, 205718453, 205718454, 205718452, 205718459, 205718458,
//! 205809027, 205809023 and 176608626 (© OpenStreetMap contributors, ODbL),
//! given here as spans along and across the street. `castro_street` says
//! where the rest is from.

use super::castro_street::{flank, paint, shop, sign, Front, Side, CREAM, DARK, UNDER, UPSTAIRS};
use super::kit::{rect, Finish, Kit, Shapes};
use super::office_walls::Wall;
use super::{Landmark, Replace};

pub const WEST_SIDE: Landmark = Landmark {
    name: "Castro Street, the theater's side",
    at: (37.393328, -122.079452),
    replaces: &[Replace::Named("Midtown Building")],
    bounds: [[-95.0, -4.0, -75.0], [32.0, 14.0, 90.0]],
    build: west_side,
};

const WEST: Side = Side {
    at: [-20.0, 13.0],
    rise: 0.0075,
};

const PINK: Finish = paint(0xD48C8A);
const FLAGSTONE: Finish = Finish::Stucco(0xC9B592);

const WEST_FRONTS: [Front; 11] = [
    Front {
        top: &[[-79.6, 9.5], [-70.8, 9.5]],
        back: [12.0, 30.6],
        roof: 9.0,
        wall: Finish::Stucco(0xCDB588),
        trim: paint(0x61758A),
        awning: Some(0x5A3B2C),
        windows: &[(5.4, 3, [1.6, 2.1])],
        name: "BAKERY",
    },
    Front {
        top: &[[-70.8, 3.9], [-66.7, 3.9]],
        back: [11.5, 31.4],
        roof: 3.5,
        wall: Finish::Stucco(0xE3DAC6),
        trim: paint(0x2F5B45),
        awning: None,
        windows: &[],
        name: "BOBA",
    },
    Front {
        top: &[[-66.7, 4.6], [-55.6, 4.6]],
        back: [11.5, 40.0],
        roof: 4.1,
        wall: Finish::Stucco(0xCFC7BA),
        trim: paint(0x4A4643),
        awning: Some(0x7C2A32),
        windows: &[],
        name: "PASTRY SHOP",
    },
    Front {
        top: &[[-55.6, 5.4], [-49.5, 5.4]],
        back: [11.5, 46.8],
        roof: 5.0,
        wall: Finish::Brick(0x9A5B47),
        trim: CREAM,
        awning: None,
        windows: &[],
        name: "SUSHI",
    },
    Front {
        top: &[[-33.7, 8.2], [-24.0, 8.2]],
        back: [11.5, 51.9],
        roof: 7.8,
        wall: Finish::Stucco(0xB9A48A),
        trim: paint(0x53382B),
        awning: Some(0x24402F),
        windows: &[(5.0, 3, [1.7, 1.9])],
        name: "GRILL",
    },
    Front {
        top: &[[-24.0, 4.6], [-10.9, 4.6]],
        back: [11.4, 48.9],
        roof: 4.2,
        wall: Finish::Stucco(0xD8C9A8),
        trim: paint(0x6B2F2A),
        awning: Some(0x33475C),
        windows: &[],
        name: "RAMEN",
    },
    Front {
        top: &[
            [-10.9, 6.0],
            [-5.5, 6.4],
            [0.2, 7.8],
            [6.0, 6.4],
            [17.2, 6.0],
        ],
        back: [11.4, 55.8],
        roof: 5.7,
        wall: Finish::Stucco(0xDAD2C2),
        trim: paint(0x55705F),
        awning: Some(0x3F6B57),
        windows: &[],
        name: "MIDTOWN",
    },
    Front {
        top: &[[17.2, 7.2], [34.9, 7.2]],
        back: [11.4, 63.5],
        roof: 6.6,
        wall: Finish::Brick(0x8E4F3D),
        trim: paint(0xD9CDB5),
        awning: Some(0x2A2A2C),
        windows: &[],
        name: "HARDWARE",
    },
    Front {
        top: &[
            [34.9, 5.4],
            [37.0, 5.6],
            [39.4, 6.2],
            [41.8, 5.6],
            [44.0, 5.3],
        ],
        back: [11.4, 38.8],
        roof: 5.0,
        wall: Finish::Stucco(0xE9E0CC),
        trim: paint(0x8A5140),
        awning: Some(0x8C3A38),
        windows: &[],
        name: "TAQUERIA",
    },
    Front {
        top: &[[44.0, 5.1], [50.7, 5.1]],
        back: [11.5, 32.9],
        roof: 4.6,
        wall: Finish::Stucco(0x8E9A8C),
        trim: CREAM,
        awning: None,
        windows: &[],
        name: "CHAAT",
    },
    Front {
        top: &[
            [50.7, 7.4],
            [52.6, 8.0],
            [54.5, 8.6],
            [56.4, 8.0],
            [59.3, 7.4],
        ],
        back: [11.4, 31.1],
        roof: 7.0,
        wall: Finish::Stucco(0xD9C7A2),
        trim: paint(0x3E5C73),
        awning: Some(0x34536B),
        windows: &[(4.7, 3, [1.4, 1.8])],
        name: "CREAMERY",
    },
];

fn west_side(kit: &mut Kit) {
    for front in &WEST_FRONTS {
        front.draw(kit, WEST);
    }
    flank(kit, WEST, &WEST_FRONTS[0], true, 7.0);
    flank(kit, WEST, &WEST_FRONTS[10], false, 7.0);
    theater(kit);
    let plain = Finish::Stucco(0xD4CBB8);
    WEST.behind(kit, [-79.5, -66.7], [31.4, 52.0], 4.5, plain);
    WEST.behind(kit, [35.0, 59.3], [38.8, 50.0], 3.8, plain);
    WEST.behind(kit, [48.0, 59.2], [33.8, 38.9], 3.8, plain);
    WEST.behind(kit, [38.0, 59.5], [50.0, 63.3], 4.2, plain);
    for (from, to, name) in [(-79.5, -66.7, "SALON"), (48.0, 59.2, "BARBER")] {
        let north = from < 0.0;
        let back = if north { [33.0, 51.0] } else { [39.5, 62.0] };
        let wall = WEST.end(if north { from } else { to + 0.2 }, back, north);
        let y = WEST.ground(from);
        shop(kit, wall, y, CREAM, Some(0x4B5A4C));
        sign(kit, wall, y, name, CREAM);
    }
}

/// The theater: a cream front with a low round gable, a pink marquee with
/// a round head hung out over the pavement between two pink bands, stone
/// round the doors and glazed frames for the posters either side.
fn theater(kit: &mut Kit) {
    const FRONT: f64 = 11.5;
    const MIDDLE: f64 = -41.6;
    let front = Front {
        top: &[
            [-49.5, 8.5],
            [-48.3, 9.3],
            [-46.5, 9.8],
            [-44.0, 10.0],
            [-39.2, 10.0],
            [-36.7, 9.8],
            [-34.9, 9.3],
            [-33.7, 8.5],
        ],
        back: [FRONT, 44.4],
        roof: 8.4,
        wall: Finish::Stucco(0xEFE7D3),
        trim: paint(0xB9B08F),
        awning: None,
        windows: &[],
        name: "",
    };
    front.shell(kit, WEST);
    let y = WEST.ground(MIDDLE);
    let wall = WEST.front(front.span(), FRONT);
    let middle = wall.length() / 2.0;
    let facing = wall.facing();
    // The marquee narrows toward the street.
    let hung = |half: [f64; 2], out: [f64; 2]| -> Vec<[f64; 2]> {
        [
            (-half[0], out[0]),
            (half[0], out[0]),
            (half[1], out[1]),
            (-half[1], out[1]),
        ]
        .map(|(along, out)| wall.at(middle + along, out))
        .to_vec()
    };
    let b = &mut kit.body;
    b.extrude(&hung([5.1, 3.4], [0.0, 2.7]), y + 3.9, y + 5.7, PINK, PINK);
    b.extrude(
        &hung([5.2, 3.5], [0.0, 2.8]),
        y + 3.72,
        y + 3.92,
        CREAM,
        CREAM,
    );
    let head: Vec<[f64; 2]> = [-1.7, -1.35, -0.8, 0.0, 0.8, 1.35, 1.7]
        .into_iter()
        .map(|u: f64| [u, 0.75 * (1.0 - (u / 1.7).powi(2)).max(0.0).sqrt()])
        .collect();
    let [x, z] = wall.at(middle, 2.5);
    b.upright(&head, [x, y + 5.65, z], facing, 0.4, PINK);
    let edge = [[[-3.4, 3.95], [3.4, 3.95]], [[-3.4, 5.65], [3.4, 5.65]]];
    let [x, z] = wall.at(middle, 2.74);
    kit.fine.strokes([x, y, z], facing, &edge, 0.12, DARK);

    let f = &mut kit.fine;
    let block = |along: f64, out: f64, size: [f64; 2]| rect(wall.at(along, out), size, facing);
    let base = block(middle, 0.1, [0.2, wall.length() - 0.2]);
    f.extrude(&base, UNDER, y + 2.9, FLAGSTONE, FLAGSTONE);
    for by in [-5.8, 5.8] {
        let band = block(middle + by, 0.3, [0.6, 4.0]);
        f.extrude(&band, y + 3.0, y + 3.7, PINK, PINK);
        for poster in [-1.25, 0.0, 1.25] {
            let along = middle + by + poster;
            poster_frame(f, wall, along, y + 0.9, [1.0, 1.7]);
        }
    }
    for by in [-1.3, 1.3] {
        let [x, z] = wall.at(middle + by, 0.28);
        f.doors([x, y, z], facing, [1.9, 2.3], [paint(0x5B2A28), UPSTAIRS]);
    }
}

/// A poster's glazed frame on the stone.
fn poster_frame(f: &mut Shapes, wall: Wall, along: f64, y: f64, [w, h]: [f64; 2]) {
    let [x, z] = wall.at(along, 0.23);
    let sheet = |by: f64| {
        let (r, t) = (w / 2.0 + by, h + by);
        [[-r, -by], [r, -by], [r, t], [-r, t]]
    };
    f.pane(&sheet(0.1), [x, y, z], wall.facing(), DARK);
    let [x, z] = wall.at(along, 0.26);
    f.pane(&sheet(0.0), [x, y, z], wall.facing(), UPSTAIRS);
}
