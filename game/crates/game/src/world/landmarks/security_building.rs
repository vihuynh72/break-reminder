//! The Security Building at 1st and San Fernando Streets (Theodore Lenzen,
//! 1892), red brick with paired arches under a white cornice, and beside it
//! the sandstone Letitia Building (Jacob Lenzen, 1890). The map outlines
//! the two as one.
//!
//! Sources: the outlines are OpenStreetMap's (ways 355058990 and 355058991;
//! © OpenStreetMap contributors, ODbL), simplified to half a meter. The
//! years and storeys are as the National Register form for the San Jose
//! Downtown Commercial District gives them. The heights and the colors are
//! by eye from photographs on Wikimedia Commons, for shape and color only.

use super::first_street::{glass, plan, spot, Front, DOWN, ROOF, WEST};
use super::kit::{arch, Finish, Kit, Room};
use super::{Landmark, Replace};

pub const SECURITY_BUILDING: Landmark = Landmark {
    name: "Security Building",
    at: (37.334892, -121.889231),
    replaces: &[Replace::Containing(37.334892, -121.889231)],
    bounds: [[-37.5, -1.5, -48.0], [42.5, 19.0, 48.0]],
    build: security_and_letitia,
};

/// The Security Building's brick and sandstone, and the brick cut deep
/// under its cornice.
const BRICK: Finish = Finish::Brick(0x84473C);
const SANDSTONE: Finish = Finish::Paint(0xBBA17C, 0.9, 0.0);
const SHADOW: Finish = Finish::Paint(0x45251F, 0.95, 0.0);
/// Its cornice, and the gaps between the cornice's brackets.
const WHITE: Finish = Finish::Paint(0xE9E6DC, 0.8, 0.0);
const BRACKETS: Finish = Finish::Ink {
    rgb: 0xA9A79E,
    under: 0xE9E6DC,
    rough: 0.8,
    metal: 0.0,
};
/// The rusticated white piers of its ground floor on San Fernando Street.
const RUSTIC: Finish = Finish::Panels {
    rgb: 0xE4E1D6,
    size: [8.0, 0.6],
    joint: 0.05,
    tone: 0.35,
};
/// The green of its shop fronts.
const GREEN: Finish = Finish::Paint(0x1B3A34, 0.6, 0.0);
const AWNING: Finish = Finish::Paint(0xB2531E, 0.85, 0.0);
/// The Letitia Building's buff stone over grey granite, and its letters.
const BUFF: Finish = Finish::Paint(0xB9A67E, 0.9, 0.0);
const SASH: Finish = Finish::Paint(0x8FA08C, 0.7, 0.0);
const GRANITE: Finish = Finish::Paint(0xA9A79F, 0.85, 0.0);
const CARVED: Finish = Finish::Ink {
    rgb: 0x6A5B3E,
    under: 0xB9A67E,
    rough: 0.9,
    metal: 0.0,
};
/// Plain brick on the walls no street sees.
const REAR: Finish = Finish::Brick(0x8E6050);
const OFFICES: Finish = glass(Room::Office, 4.4, SHOPS as f32);
const STORES: Finish = glass(Room::Shop, 4.4, SHOPS as f32);
/// The top of both buildings' ground floors.
const SHOPS: f64 = 5.7;

/// The two buildings, which the map outlines as one.
fn security_and_letitia(kit: &mut Kit) {
    for (corners, top, ground, walls) in [
        (&SECURITY[..], 16.4, RUSTIC, BRICK),
        (&LETITIA[..], 17.4, GRANITE, REAR),
    ] {
        let outline = plan(DOWN, corners);
        kit.solid(&outline);
        kit.body.extrude(&outline, 0.0, SHOPS, ground, ROOF);
        kit.body.extrude(&outline, SHOPS, top, walls, ROOF);
    }

    let first = Front {
        foot: spot(DOWN, [0.0, 18.4]),
        facing: WEST,
    };
    brick_front(kit, &first, [-17.2, 42.5], 12);
    first.shops(&mut kit.fine, [-17.0, 42.3], 5.0, 4.9, [GREEN, STORES]);
    let fernando = Front {
        foot: spot(DOWN, [42.5, 0.0]),
        facing: DOWN,
    };
    brick_front(kit, &fernando, [-18.4, 22.2], 8);
    let f = &mut kit.fine;
    fernando.shops(f, [-18.2, -9.8], 5.0, 4.2, [GREEN, STORES]);
    fernando.block(f, [-9.8, 22.2], [0.0, 1.1], 0.08, GREEN);
    for k in 0..7 {
        let u = -7.2 + 4.6 * f64::from(k);
        fernando.window(f, u, 1.4, [2.4, 3.7], 0.0, [GREEN, OFFICES]);
    }
    // The corner shop's awnings, and the stone column up the corner.
    first.awning(f, [32.6, 42.3], 3.9, 1.5, AWNING);
    fernando.awning(f, [-18.2, -9.9], 3.9, 1.5, AWNING);
    f.cylinder(
        spot(DOWN, [42.5, 18.4]),
        0.4,
        6.6,
        15.4,
        SANDSTONE,
        SANDSTONE,
    );

    let letitia = Front {
        foot: spot(DOWN, [-28.5, 17.6]),
        facing: WEST,
    };
    stone_front(kit, &letitia);
}

/// The Security Building's brick front from `u0` to `u1` in `bays`: a pair
/// of tall windows under a stone lintel in each, a pair of arches over it,
/// an arcade in the brick and the white cornice.
fn brick_front(kit: &mut Kit, front: &Front, [u0, u1]: [f64; 2], bays: usize) {
    // Run past the ends to meet round the corner.
    front.block(
        &mut kit.body,
        [u0 - 0.7, u1 + 0.7],
        [16.4, 17.4],
        0.7,
        WHITE,
    );
    let f = &mut kit.fine;
    front.block(f, [u0, u1], [15.8, 16.4], 0.35, WHITE);
    front.beat(f, [u0, u1], [15.85, 16.35], 0.35, [0.75, 0.3], BRACKETS);
    let niches = ((u1 - u0) / 0.85).round();
    for k in 0..niches as usize {
        let u = u0 + (u1 - u0) / niches * (k as f64 + 0.5);
        let niche = arch(0.5, [14.7, 15.35], 0.25);
        f.pane(&niche, front.on(u, 0.0, 0.03), front.facing, SHADOW);
    }
    front.block(f, [u0, u1], [SHOPS - 0.2, SHOPS + 0.1], 0.2, SANDSTONE);
    front.block(f, [u0, u1], [6.4, 6.7], 0.15, SANDSTONE);

    let step = (u1 - u0) / bays as f64;
    for k in 0..bays {
        let middle = u0 + step * (k as f64 + 0.5);
        for u in [middle - 0.75, middle + 0.75] {
            front.window(f, u, 6.85, [1.2, 2.6], 0.0, [SANDSTONE, OFFICES]);
            // A heavy stone hood over each arch.
            let hood = arch(1.7, [12.95, 13.25], 0.85);
            f.pane(&hood, front.on(u, 0.0, 0.03), front.facing, SANDSTONE);
            let over = front.ahead(0.03);
            over.window(f, u, 11.1, [1.1, 2.7], 0.55, [SANDSTONE, OFFICES]);
        }
        // The course between the hoods.
        for side in [-1.0, 1.0] {
            let (a, b) = (middle + side * 1.55, middle + side * step / 2.0);
            front.block(f, [a.min(b), a.max(b)], [12.95, 13.2], 0.06, SANDSTONE);
        }
        front.block(f, [middle - 1.6, middle + 1.6], [9.6, 10.1], 0.08, WHITE);
    }
}

/// The Letitia Building's front: seven bays of paired windows between stone
/// piers over a granite ground floor with an arched door in the middle, and
/// a row of round-headed windows over the building's name.
fn stone_front(kit: &mut Kit, front: &Front) {
    const HALF: f64 = 11.3;
    let step = 2.0 * HALF / 7.0;
    let across = [-HALF, HALF];
    front.block(&mut kit.body, across, [SHOPS, 17.4], 0.1, BUFF);
    front.block(&mut kit.body, across, [17.0, 17.8], 0.6, BUFF);
    let f = &mut kit.fine;
    front.block(f, across, [SHOPS, 6.4], 0.3, GRANITE);
    front.block(f, across, [13.1, 13.3], 0.3, BUFF);
    front.block(f, across, [14.1, 14.35], 0.4, BUFF);
    // The windows stand on the stone's face, 10 cm out from the brick.
    let face = front.ahead(0.1);
    for k in 0..7 {
        let middle = step * (f64::from(k) - 3.0);
        for u in [middle - 0.7, middle + 0.7] {
            face.window(f, u, 7.0, [1.1, 3.1], 0.0, [SASH, OFFICES]);
            face.window(f, u, 10.7, [1.1, 2.3], 0.0, [SASH, OFFICES]);
            face.window(f, u, 14.5, [1.0, 2.1], 0.5, [SASH, OFFICES]);
        }
        if k == 3 {
            continue;
        }
        let shop = [middle - 1.25, middle + 1.25];
        let sheet = [
            [shop[0], 0.5],
            [shop[1], 0.5],
            [shop[1], 4.9],
            [shop[0], 4.9],
        ];
        f.pane(&sheet, front.on(0.0, 0.0, 0.03), front.facing, STORES);
        front.block(f, shop, [2.9, 3.05], 0.1, GREEN);
    }
    for k in 0..=7 {
        let u = (step * (f64::from(k) - 3.5)).clamp(-HALF + 0.35, HALF - 0.35);
        face.block(f, [u - 0.35, u + 0.35], [6.4, 13.1], 0.2, BUFF);
    }
    let ring = arch(3.0, [0.0, 3.6], 1.5);
    f.pane(&ring, front.on(0.0, 0.0, 0.04), front.facing, WHITE);
    let door = arch(2.1, [0.0, 3.5], 1.05);
    f.pane(&door, front.on(0.0, 0.0, 0.07), front.facing, OFFICES);
    f.doors(
        front.on(0.0, 0.0, 0.14),
        front.facing,
        [1.7, 2.6],
        [GREEN, OFFICES],
    );
    f.weighted_letters(
        face.on(0.0, 13.45, 0.04),
        face.facing,
        "LETITIA BUILDING",
        0.5,
        0.15,
        CARVED,
    );
}

// Outlines from OpenStreetMap, as corners along 1st Street and out to it
// from the landmark's point.

/// Way 355058990.
const SECURITY: [[f64; 2]; 8] = [
    [-17.2, 18.4],
    [42.5, 18.4],
    [42.5, -22.2],
    [25.1, -22.2],
    [25.1, -12.6],
    [5.9, -12.6],
    [5.9, -22.1],
    [-17.2, -22.1],
];
/// Way 355058991.
const LETITIA: [[f64; 2]; 4] = [[-39.8, 17.6], [-17.2, 17.6], [-17.2, -23.8], [-39.8, -23.8]];
