//! The 300 block of Castro Street in Mountain View, from West Dana Street
//! to California Street: on the east side the white corner shop with green
//! awnings, the cream booksellers' under a row of windows between pilasters
//! and a terracotta front with a tiled eave; on the west side the market
//! under its burgundy awning, the yellow gabled delicatessen and the tall
//! pale block at California Street.
//!
//! Sources: OpenStreetMap's ways 161006947, 162341264, 162342031,
//! 162342024, 162342029, 205718456, 209823745 and 205718455 on the east
//! side and 205718447, 205718446, 162341245, 162342023, 162342025,
//! 162342030, 162342027 and 162342022 on the west (© OpenStreetMap
//! contributors, ODbL), given here as spans along and across the street.
//! `castro_street` says where the rest is from.

use super::castro_street::{flank, paint, Front, Side, CREAM, SOUTH};
use super::kit::{rect, Finish, Kit};
use super::{Landmark, Replace};

pub const EAST_SIDE: Landmark = Landmark {
    name: "Castro Street, the booksellers' side",
    at: (37.392172, -122.079827),
    replaces: &[
        Replace::Containing(37.392168, -122.079690),
        Replace::Containing(37.391684, -122.079990),
        Replace::Containing(37.391430, -122.080211),
    ],
    bounds: [[-62.0, -4.0, -40.0], [70.0, 12.0, 115.0]],
    build: east_side,
};

pub const WEST_SIDE: Landmark = Landmark {
    name: "Castro Street, the market's side",
    at: (37.392279, -122.080101),
    replaces: &[
        Replace::Containing(37.392367, -122.080198),
        Replace::Containing(37.391738, -122.080587),
        // A kiosk's outline on the corner's pavement.
        Replace::Containing(37.391550, -122.080496),
    ],
    bounds: [[-92.0, -4.0, -55.0], [30.0, 18.0, 100.0]],
    build: west_side,
};

const EAST: Side = Side {
    at: [110.0, -14.0],
    rise: 0.0105,
};
const WEST: Side = Side {
    at: [110.0, 13.0],
    rise: 0.0105,
};

const SHINGLES: Finish = Finish::Paint(0x7C5442, 0.95, 0.0);
const CLAY: Finish = Finish::Tile(0xA85B3E);

const EAST_FRONTS: [Front; 8] = [
    Front {
        top: &[[77.2, 7.0], [92.8, 7.0]],
        back: [13.1, 38.5],
        roof: 6.6,
        wall: Finish::Stucco(0xE9E7E0),
        trim: paint(0x4B4F4F),
        awning: Some(0x2F6B4F),
        windows: &[],
        name: "COFFEE",
    },
    Front {
        top: &[[92.8, 8.6], [118.7, 8.6]],
        back: [13.0, 38.4],
        roof: 8.3,
        wall: Finish::Stucco(0xEBDDB6),
        trim: paint(0xF1ECDD),
        awning: None,
        windows: &[(5.1, 10, [1.6, 1.7])],
        name: "BOOKSELLERS",
    },
    Front {
        top: &[[118.7, 5.5], [128.7, 5.5]],
        back: [13.0, 51.9],
        roof: 5.0,
        wall: Finish::Stucco(0xB8693F),
        trim: paint(0x7E4327),
        awning: None,
        windows: &[],
        name: "WINE BAR",
    },
    Front {
        top: &[[128.7, 4.4], [135.4, 4.4]],
        back: [12.6, 51.9],
        roof: 3.6,
        wall: Finish::Stucco(0xE9E2D3),
        trim: paint(0x35506B),
        awning: Some(0x35506B),
        windows: &[],
        name: "BAKLAVA",
    },
    Front {
        top: &[[138.7, 5.6], [153.6, 5.6]],
        back: [12.6, 42.5],
        roof: 5.0,
        wall: Finish::Brick(0x9A6650),
        trim: paint(0x3A2C28),
        awning: None,
        windows: &[],
        name: "HEARTHS",
    },
    Front {
        top: &[[153.6, 7.2], [172.9, 7.2]],
        back: [12.5, 65.7],
        roof: 6.8,
        wall: Finish::Stucco(0xD0C6B4),
        trim: paint(0x7B4640),
        awning: Some(0x7C2A32),
        windows: &[(4.9, 6, [1.7, 1.3])],
        name: "IMPORTS",
    },
    Front {
        top: &[[172.9, 5.6], [192.1, 5.6]],
        back: [12.4, 37.8],
        roof: 5.2,
        wall: Finish::Stucco(0xBFC7C4),
        trim: paint(0x4C5A66),
        awning: None,
        windows: &[],
        name: "OPTICIAN",
    },
    Front {
        top: &[[193.9, 4.8], [206.0, 4.8]],
        back: [15.6, 35.7],
        roof: 3.7,
        wall: Finish::Stucco(0x6B5140),
        trim: paint(0x3F5A48),
        awning: None,
        windows: &[],
        name: "BEER GARDEN",
    },
];

const WEST_FRONTS: [Front; 8] = [
    Front {
        top: &[
            [77.3, 5.9],
            [80.8, 5.8],
            [80.9, 7.4],
            [88.7, 7.4],
            [88.8, 5.7],
            [95.3, 5.8],
        ],
        back: [11.2, 36.2],
        roof: 5.4,
        wall: Finish::Stucco(0xE2D7BD),
        trim: paint(0x7B4640),
        awning: Some(0x7B4640),
        windows: &[],
        name: "PANCAKES",
    },
    Front {
        top: &[[95.3, 6.4], [122.5, 6.4]],
        back: [11.3, 49.9],
        roof: 6.0,
        wall: Finish::Stucco(0xCDB68A),
        trim: paint(0x6B2F2A),
        awning: None,
        windows: &[],
        name: "STIR FRY",
    },
    Front {
        top: &[[122.5, 6.2], [142.6, 6.2]],
        back: [11.3, 52.2],
        roof: 5.5,
        wall: Finish::Stucco(0xA9AEAE),
        trim: paint(0xE8E8E2),
        awning: Some(0x7C2038),
        windows: &[],
        name: "DOWNTOWN MARKET",
    },
    Front {
        top: &[[146.1, 4.1], [153.0, 6.6], [160.0, 4.1]],
        back: [11.1, 38.2],
        roof: 4.0,
        wall: Finish::Stucco(0xE6D48F),
        trim: paint(0x6B3A2A),
        awning: Some(0x5B2A20),
        windows: &[],
        name: "DELI",
    },
    Front {
        top: &[[160.0, 4.1], [164.2, 5.1], [168.6, 4.0]],
        back: [11.1, 47.9],
        roof: 3.8,
        wall: Finish::Stucco(0xEDE4C0),
        trim: paint(0x7E8B78),
        awning: Some(0x7E8B78),
        windows: &[],
        name: "SOBA",
    },
    Front {
        top: &[[168.6, 4.2], [176.1, 4.2]],
        back: [11.2, 30.9],
        roof: 3.4,
        wall: Finish::Stucco(0xC79A72),
        trim: CREAM,
        awning: None,
        windows: &[],
        name: "JUICE",
    },
    Front {
        top: &[[176.1, 4.5], [191.0, 4.5]],
        back: [10.8, 36.8],
        roof: 3.9,
        wall: Finish::Stucco(0xDCD6CA),
        trim: paint(0x4C4B4A),
        awning: Some(0x2A2A2C),
        windows: &[],
        name: "GIFTS",
    },
    Front {
        top: &[[191.2, 14.6], [209.6, 14.6]],
        back: [11.2, 54.0],
        roof: 14.1,
        wall: Finish::Stucco(0xDDD7CA),
        trim: paint(0x59625F),
        awning: None,
        windows: &[(5.6, 5, [2.4, 2.2]), (9.9, 5, [2.4, 2.2])],
        name: "BANK CAFE",
    },
];

fn east_side(kit: &mut Kit) {
    for front in &EAST_FRONTS {
        front.draw(kit, EAST);
    }
    let [corner, books, wine, .., garden] = &EAST_FRONTS;
    flank(kit, EAST, corner, true, 12.0);
    flank(kit, EAST, garden, false, 8.0);
    // The booksellers' pilasters, standing out over both floors.
    let wall = EAST.front(books.span(), books.back[0]);
    let y = EAST.ground(105.7);
    for k in 0..=5 {
        let along = 0.4 + (wall.length() - 0.8) * f64::from(k) / 5.0;
        let post = rect(wall.at(along, 0.2), [0.4, 0.8], wall.facing());
        kit.fine
            .extrude(&post, y - 1.5, y + 8.9, books.trim, books.trim);
    }
    // The wine bar's tiled eave.
    let [s0, s1] = wine.span();
    let y = EAST.ground((s0 + s1) / 2.0);
    let eave = EAST.block([s0, s1], [wine.back[0] - 0.9, wine.back[0] + 1.2]);
    let into = EAST.facing() + 180.0;
    kit.body.slab(&eave, [y + 4.6, y + 5.9], into, 0.2, CLAY);
}

fn west_side(kit: &mut Kit) {
    for front in &WEST_FRONTS {
        front.draw(kit, WEST);
    }
    let [corner, .., tall] = &WEST_FRONTS;
    flank(kit, WEST, corner, true, 9.0);
    flank(kit, WEST, tall, false, 20.0);
    // The two gabled shops' roofs run back from the street, over the eaves.
    for front in &WEST_FRONTS[3..5] {
        let [s0, s1] = front.span();
        let [near, far] = front.back;
        let [eave, ridge] = [front.top[0][1], front.top[1][1]];
        let middle = (s0 + s1) / 2.0;
        let y = WEST.ground(middle);
        kit.body.roof(
            WEST.at(middle, (near + far) / 2.0 - 0.3),
            [far - near + 0.6, s1 - s0 + 0.3],
            SOUTH + 90.0,
            [y + eave - 0.1, y + ridge + 0.15],
            false,
            [SHINGLES, front.wall],
        );
        // Wide boards up its gable.
        let foot = WEST.up(middle, eave - 0.15, near - 0.65);
        let half = (s1 - s0) / 2.0;
        kit.fine.barge(
            foot,
            WEST.facing(),
            [half, ridge - eave + 0.2],
            0.42,
            front.trim,
        );
    }
    // The gift shop's taller back.
    WEST.behind(kit, [177.0, 190.5], [15.0, 36.0], 5.8, CREAM);
}
