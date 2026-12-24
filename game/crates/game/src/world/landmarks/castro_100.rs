//! The 100 block of Castro Street in Mountain View, from the station to
//! Villa Street: on the west side a long front in cream and brick red whose
//! pilasters end in balls, a clapboard one under a bracketed cornice, and at
//! the corner the building of 1913 with its curved gable; on the east side
//! the lodge hall with a pointed one, and small shops.
//!
//! Sources: OpenStreetMap's ways 205799847, 205799845, 205799842,
//! 205799848, 205799850 and 148028021 on the east side and 310754186,
//! 310754187, 205799843, 205799849, 205799851, 395857234, 176608625,
//! 205799853, 205799844, 205799852 and 176608629 on the west (©
//! OpenStreetMap contributors, ODbL), given here as spans along and across
//! the street. `castro_street` says where the rest is from.

use super::castro_street::{flank, paint, shop, sign, Front, Side, CREAM, DARK, UNDER};
use super::kit::{rect, Dome, Finish, Kit};
use super::{Landmark, Replace};

pub const EAST_SIDE: Landmark = Landmark {
    name: "Castro Street, the lodge hall's side",
    at: (37.394028, -122.078678),
    replaces: &[
        Replace::Containing(37.394347, -122.078342),
        Replace::Containing(37.393984, -122.078567),
    ],
    bounds: [[-50.0, -4.0, -80.0], [75.0, 14.0, 60.0]],
    build: east_side,
};

pub const WEST_SIDE: Landmark = Landmark {
    name: "Castro Street, by the station",
    at: (37.394498, -122.078728),
    replaces: &[
        Replace::Containing(37.394586, -122.078825),
        Replace::Containing(37.394062, -122.079149),
    ],
    bounds: [[-70.0, -4.0, -85.0], [45.0, 13.0, 90.0]],
    build: west_side,
};

const EAST: Side = Side {
    at: [-120.0, -14.0],
    rise: 0.0055,
};
const WEST: Side = Side {
    at: [-165.0, 13.0],
    rise: 0.004,
};

/// Clapboards, and the mauve of the long front's pilasters.
const BOARDS: Finish = Finish::Panels {
    rgb: 0xB9B392,
    size: [40.0, 0.24],
    joint: 0.03,
    tone: 0.35,
};
const MAUVE: Finish = Finish::Stucco(0xCDB0A6);

const EAST_FRONTS: [Front; 7] = [
    Front {
        top: &[[-183.0, 5.0], [-172.8, 5.0]],
        back: [12.9, 38.1],
        roof: 4.5,
        wall: Finish::Stucco(0xE6DCC4),
        trim: paint(0x35506B),
        awning: Some(0x35506B),
        windows: &[],
        name: "CREPERIE",
    },
    Front {
        top: &[[-172.8, 7.3], [-165.5, 7.3]],
        back: [12.9, 38.1],
        roof: 6.9,
        wall: Finish::Stucco(0xA3A79E),
        trim: CREAM,
        awning: None,
        windows: &[(4.9, 2, [1.6, 1.4])],
        name: "THAI",
    },
    Front {
        top: &[[-165.5, 8.8], [-146.0, 8.8]],
        back: [12.9, 38.2],
        roof: 8.3,
        wall: Finish::Stucco(0xC9B38F),
        trim: paint(0x7B4640),
        awning: Some(0x2A2A2C),
        windows: &[(5.1, 5, [1.8, 1.9])],
        name: "SEAFOOD",
    },
    Front {
        top: &[
            [-142.7, 8.8],
            [-138.4, 9.2],
            [-134.2, 11.4],
            [-130.4, 9.3],
            [-127.6, 9.3],
        ],
        back: [13.0, 37.4],
        roof: 8.6,
        wall: Finish::Brick(0x8C5644),
        trim: CREAM,
        awning: None,
        windows: &[(5.2, 4, [1.3, 2.2])],
        name: "LODGE HALL",
    },
    Front {
        top: &[[-127.6, 5.7], [-118.5, 5.7]],
        back: [12.8, 38.7],
        roof: 5.3,
        wall: Finish::Stucco(0xD9A66B),
        trim: paint(0x5B3A2C),
        awning: Some(0x3F6B57),
        windows: &[],
        name: "HUMMUS",
    },
    Front {
        top: &[[-118.5, 4.3], [-109.6, 4.3]],
        back: [12.8, 38.7],
        roof: 3.8,
        wall: Finish::Stucco(0xE9E2D3),
        trim: paint(0x8A5140),
        awning: None,
        windows: &[],
        name: "GELATO",
    },
    Front {
        top: &[[-109.6, 10.8], [-96.5, 10.8]],
        back: [12.7, 38.5],
        roof: 10.3,
        wall: Finish::Stucco(0xC8C0B0),
        trim: paint(0x5C7380),
        awning: Some(0x2A2A2C),
        windows: &[(5.7, 4, [1.9, 2.5])],
        name: "BURGERS",
    },
];

const WEST_FRONTS: [Front; 10] = [
    Front {
        top: &[[-236.0, 5.8], [-227.0, 5.8]],
        back: [11.4, 47.0],
        roof: 5.4,
        wall: Finish::Stucco(0x9B4A3C),
        trim: paint(0x3A2C28),
        awning: None,
        windows: &[],
        name: "HOT POT",
    },
    Front {
        top: &[[-227.0, 5.6], [-219.0, 5.6]],
        back: [11.4, 42.0],
        roof: 5.0,
        wall: Finish::Stucco(0xE5D9BE),
        trim: paint(0x3F5A48),
        awning: Some(0x3F5A48),
        windows: &[],
        name: "OSTERIA",
    },
    Front {
        top: &[[-219.0, 5.8], [-205.1, 5.8]],
        back: [11.4, 42.0],
        roof: 5.4,
        wall: Finish::Stucco(0xC5CBBF),
        trim: CREAM,
        awning: None,
        windows: &[],
        name: "FLOWERS",
    },
    Front {
        top: &[[-205.1, 7.0], [-189.8, 7.0]],
        back: [11.6, 43.4],
        roof: 6.5,
        wall: Finish::Stucco(0xD6C7A6),
        trim: paint(0x4C4B4A),
        awning: Some(0x7C2A32),
        windows: &[],
        name: "BRASSERIE",
    },
    Front {
        top: &[[-189.8, 8.1], [-180.1, 8.1]],
        back: [11.6, 46.7],
        roof: 7.4,
        wall: BOARDS,
        trim: paint(0x7A6560),
        awning: None,
        windows: &[],
        name: "MEZZE",
    },
    Front {
        top: &[[-180.1, 9.2], [-154.3, 9.2]],
        back: [10.8, 47.1],
        roof: 8.9,
        wall: Finish::Stucco(0xDCC9A4),
        trim: paint(0xA4604F),
        awning: Some(0x33373B),
        windows: &[(5.0, 6, [2.6, 1.9])],
        name: "ALEHOUSE",
    },
    Front {
        top: &[[-154.3, 5.0], [-145.9, 5.0]],
        back: [10.8, 47.0],
        roof: 4.1,
        wall: Finish::Stucco(0x8E9A8C),
        trim: CREAM,
        awning: None,
        windows: &[],
        name: "PIZZERIA",
    },
    Front {
        top: &[[-143.3, 5.0], [-128.1, 5.0]],
        back: [10.8, 46.7],
        roof: 4.4,
        wall: Finish::Stucco(0xE8D193),
        trim: paint(0x8A6A44),
        awning: Some(0x2F8C86),
        windows: &[],
        name: "KITCHEN",
    },
    Front {
        top: &[[-128.1, 4.4], [-113.6, 4.4]],
        back: [11.0, 46.6],
        roof: 3.6,
        wall: Finish::Stucco(0xCFC7BA),
        trim: paint(0x33475C),
        awning: None,
        windows: &[],
        name: "UDON",
    },
    Front {
        top: &[
            [-113.6, 10.6],
            [-112.6, 10.6],
            [-112.5, 9.9],
            [-110.6, 10.1],
            [-109.0, 10.6],
            [-107.4, 11.2],
            [-105.4, 11.4],
            [-103.4, 11.2],
            [-101.8, 10.6],
            [-100.2, 10.1],
            [-98.3, 9.9],
            [-98.2, 10.6],
            [-97.2, 10.6],
        ],
        back: [10.4, 38.0],
        roof: 9.6,
        wall: Finish::Stucco(0xB9AB78),
        trim: paint(0xEDE7D8),
        awning: Some(0x3A2C28),
        windows: &[(5.6, 4, [1.6, 2.3])],
        name: "CANTINA",
    },
];

fn east_side(kit: &mut Kit) {
    for front in &EAST_FRONTS {
        front.draw(kit, EAST);
    }
    let [first, .., last] = &EAST_FRONTS;
    flank(kit, EAST, first, true, 7.0);
    flank(kit, EAST, last, false, 7.0);
    // Three floors set back over the wide front's parapet.
    let offices = Finish::Stucco(0xBDAA8A);
    EAST.behind(kit, [-165.5, -146.0], [17.0, 38.0], 12.8, offices);
    // The shops round the corner on Villa Street.
    EAST.behind(kit, [-111.5, -96.3], [38.5, 56.4], 4.6, CREAM);
    let wall = EAST.end(-96.3, [39.0, 56.0], false);
    let y = EAST.ground(-96.3);
    shop(kit, wall, y, CREAM, Some(0x8A5140));
    sign(kit, wall, y, "TAILOR", CREAM);
}

fn west_side(kit: &mut Kit) {
    for front in &WEST_FRONTS {
        front.draw(kit, WEST);
    }
    let [first, .., last] = &WEST_FRONTS;
    flank(kit, WEST, first, true, 7.0);
    flank(kit, WEST, last, false, 6.0);

    // The clapboard front's cornice on its brackets.
    let boards = &WEST_FRONTS[4];
    let wall = WEST.front(boards.span(), boards.back[0]);
    let y = WEST.ground(-185.0);
    let f = &mut kit.fine;
    let block =
        |along: f64, out: f64, size: [f64; 2]| rect(wall.at(along, out), size, wall.facing());
    let middle = wall.length() / 2.0;
    f.extrude(
        &block(middle, 0.35, [0.7, wall.length()]),
        y + 7.55,
        y + 7.85,
        boards.trim,
        boards.trim,
    );
    for k in 0..8 {
        let along = 0.4 + (wall.length() - 0.8) * f64::from(k) / 7.0;
        f.extrude(
            &block(along, 0.3, [0.5, 0.22]),
            y + 6.75,
            y + 7.55,
            boards.trim,
            boards.trim,
        );
    }

    // The long front's pilasters, each under a ball.
    let long = &WEST_FRONTS[5];
    for south in [-179.6, -171.2, -163.0, -154.8] {
        let y = WEST.ground(south);
        let foot = WEST.at(south, long.back[0] - 0.15);
        let post = rect(foot, [0.9, 0.9], WEST.facing());
        kit.body.extrude(&post, UNDER, y + 10.6, MAUVE, MAUVE);
        let cap = rect(foot, [1.2, 1.2], WEST.facing());
        kit.body
            .extrude(&cap, y + 10.6, y + 10.85, long.trim, long.trim);
        let ball = Dome {
            center: foot,
            radius: 0.15,
            base: y + 10.85,
            rise: 0.7,
        };
        kit.fine.dome(&ball, DARK);
    }

    // The year on the curved gable, and white bands round its windows.
    let old = &WEST_FRONTS[9];
    let wall = WEST.front(old.span(), old.back[0]);
    let y = WEST.ground(-105.4);
    let middle = wall.length() / 2.0;
    let f = &mut kit.fine;
    wall.lines(f, &[y + 5.2, y + 8.3], 0.32, old.trim);
    let plaque = |by: f64| [-1.2 - by, -0.4 - by, 1.2 + by, 0.4 + by];
    for (by, out, finish) in [(0.14, 0.0, paint(0x5B2A28)), (0.0, 0.03, old.trim)] {
        let [l, b, r, t] = plaque(by);
        let [px, pz] = wall.at(middle, 0.1 + out);
        f.pane(
            &[[l, b], [r, b], [r, t], [l, t]],
            [px, y + 9.7, pz],
            wall.facing(),
            finish,
        );
    }
    let at = wall.at(middle, 0.16);
    f.letters([at[0], y + 9.45, at[1]], wall.facing(), "1913", 0.5, DARK);
}
