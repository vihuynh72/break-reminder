//! The New Century Block at Santa Clara and 2nd Streets, two storeys of
//! round-headed windows with a gilded dome on its round corner, and the
//! Odd Fellows Building (1883) at the block's other end: ochre stucco,
//! white arches and an eight-sided bay over the corner of 3rd Street.
//!
//! The map outlines the whole block as one building, so the plainer ones
//! between and behind them are drawn too.
//!
//! Sources: the outlines and heights are OpenStreetMap's (ways 39020108,
//! 355249965, 355249967, 355249969, 499576570, 499576574, 649318151,
//! 972052863, 972052865 and 972052870 to 972052880; © OpenStreetMap
//! contributors, ODbL), simplified to half a meter. The National Register
//! form for the San Jose Downtown Commercial District gives the Odd Fellows
//! Building's year and storeys. The shapes on the fronts, their heights and
//! the colors are by eye from photographs on Wikimedia Commons, for shape
//! and color only.

use super::first_street::{glass, plan, spot, Front, DOWN, ROOF, WEST};
use super::kit::{arch, dir, rect, Dome, Finish, Kit, Room, Shapes};
use super::second_street::{neighbours, rows};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

pub const NEW_CENTURY_BLOCK: Landmark = Landmark {
    name: "New Century Block",
    at: (37.336574, -121.888869),
    replaces: &[Replace::Containing(37.336574, -121.888869)],
    bounds: [[-44.0, -1.5, -52.5], [76.0, 23.0, 66.0]],
    build: new_century,
};

/// The dark glass of its shops and of the rooms upstairs.
const STORES: Finish = glass(Room::Shop, 4.2, 5.0);
const UPSTAIRS: Finish = glass(Room::Office, 4.2, 5.0);

/// The corner building's stucco, its trim and its gilded dome.
const SAGE: Finish = Finish::Stucco(0xB7AF92);
const TRIM: Finish = Finish::Paint(0xC4BCA0, 0.85, 0.0);
const GILT: Finish = Finish::Paint(0xC8952F, 0.35, 0.7);
const RIB: Finish = Finish::Paint(0x9A7328, 0.4, 0.6);
const AWNING: Finish = Finish::Paint(0x1F5A43, 0.85, 0.0);
/// The dark band over its shops and their frames.
const NIGHT: Finish = Finish::Paint(0x1C2023, 0.7, 0.0);
/// The Odd Fellows Building: ochre stucco between white arches and brown
/// piers, over green shop fronts.
const OCHRE: Finish = Finish::Stucco(0xDDA44C);
const CREAM: Finish = Finish::Paint(0xE4E1D6, 0.85, 0.0);
const PIER: Finish = Finish::Paint(0x6B4C3F, 0.85, 0.0);
const BOTTLE: Finish = Finish::Paint(0x2F4B3D, 0.8, 0.0);

/// The bearing of the fronts on Santa Clara Street.
const SANTA_CLARA: f64 = DOWN + 180.0;

fn new_century(kit: &mut Kit) {
    neighbours(
        kit,
        &[
            ([-25.0, 3.3], [-29.2, -18.4], 11.1, rows(Kind::Mixed, 48)),
            ([-4.4, 8.5], [4.7, 33.0], 5.7, rows(Kind::Shop, 20)),
            ([-4.4, 9.2], [-18.2, 4.7], 5.7, rows(Kind::Shop, 20)),
            ([8.5, 51.2], [17.0, 33.1], 11.1, rows(Kind::Mixed, 70)),
            ([51.2, 54.6], [10.0, 32.0], 7.5, rows(Kind::Shop, 20)),
            ([11.4, 22.0], [-9.7, 17.0], 5.2, rows(Kind::Shop, 20)),
            ([22.0, 47.5], [-10.0, 17.0], 14.6, rows(Kind::Mixed, 70)),
            ([37.5, 54.0], [-26.0, -10.0], 9.0, rows(Kind::Mixed, 60)),
            ([11.1, 25.7], [-35.8, -9.7], 12.9, rows(Kind::Office, 40)),
            ([11.1, 55.0], [-52.7, -35.8], 10.6, rows(Kind::Office, 40)),
            ([25.7, 48.8], [-35.8, -31.8], 6.5, rows(Kind::Office, 40)),
        ],
    );
    corner(kit);
    odd_fellows(kit);
}

/// The two-storey corner: round-headed windows in a row, broken by bays
/// under a pediment and an arched gable, a bracketed cornice, and at the
/// corner a round turret over the way in, with a gilded dome and a
/// flagpole.
fn corner(kit: &mut Kit) {
    let outline = plan(DOWN, &CORNER);
    kit.solid(&outline);
    kit.body.extrude(&outline, 0.0, 10.4, SAGE, ROOF);
    turret(kit);

    let clara = Front {
        foot: spot(DOWN, [-25.0, 0.0]),
        facing: SANTA_CLARA,
    };
    let second = Front {
        foot: spot(DOWN, [0.0, 33.1]),
        facing: WEST,
    };
    for (front, span) in [(&clara, [-18.4, 30.6]), (&second, [-22.5, -4.4])] {
        front.block(&mut kit.body, span, [10.2, 11.1], 0.5, TRIM);
        let f = &mut kit.fine;
        front.beat(f, span, [9.65, 10.2], 0.1, [0.9, 0.28], TRIM);
        front.block(f, span, [9.3, 9.45], 0.15, TRIM);
        front.block(f, span, [4.95, 5.45], 0.35, TRIM);
        front.block(f, span, [3.6, 4.95], 0.12, NIGHT);
        front.shops(f, span, 3.6, 5.2, [NIGHT, STORES]);
    }
    let f = &mut kit.fine;
    for [u0, u1] in [[-18.2, -2.2], [-1.8, 14.0], [14.4, 28.6]] {
        clara.awning(f, [u0, u1], 3.8, 1.7, AWNING);
    }
    for [u0, u1] in [[-21.0, -16.0], [-11.6, -5.0]] {
        second.awning(f, [u0, u1], 3.8, 1.5, AWNING);
    }
    let small = |f: &mut Shapes, front: &Front, u: f64| {
        front.window(f, u, 6.1, [1.0, 2.8], 0.5, [TRIM, UPSTAIRS]);
    };
    for u in [
        0.2, -2.0, -4.2, -6.4, -8.6, -10.8, -13.0, -15.2, 9.7, 11.6, 13.5, 15.4, 17.3, 19.2, 27.4,
    ] {
        small(f, &clara, u);
    }
    for u in [-19.0, -16.9, -8.0, -5.9] {
        small(f, &second, u);
    }
    // The bays that stand out: a pediment by the corner and an arched gable
    // further along, and another on 2nd Street.
    for (front, u, half, arched) in [
        (&clara, 22.8, 2.3, false),
        (&clara, 5.1, 3.0, true),
        (&second, -12.4, 2.8, true),
    ] {
        for side in [-1.0, 1.0] {
            let quoin = u + side * (half - 0.25);
            front.block(f, [quoin - 0.3, quoin + 0.3], [5.45, 10.2], 0.22, TRIM);
            if arched {
                front.block(f, [quoin - 0.4, quoin + 0.4], [11.1, 12.5], 0.5, TRIM);
            }
        }
        for du in [-1.15, 0.0, 1.15] {
            front.window(f, u + du, 6.1, [0.85, 2.9], 0.42, [TRIM, UPSTAIRS]);
        }
        let gable = if arched {
            arch(2.0 * half - 1.2, [11.0, 11.3], 1.2)
        } else {
            vec![[-half, 11.0], [half, 11.0], [0.0, 12.2]]
        };
        f.upright(&gable, front.on(u, 0.0, 0.1), front.facing, 0.5, TRIM);
    }
}

/// The round turret on the corner of 2nd Street, over a door between white
/// columns.
fn turret(kit: &mut Kit) {
    let middle = spot(DOWN, [-22.9, 31.0]);
    kit.body
        .frustum(middle, [2.3, 2.3], [5.0, 10.4], 16, [SAGE, SAGE]);
    let s = &mut kit.signature;
    s.frustum(middle, [2.35, 2.8], [10.2, 10.8], 16, [TRIM, TRIM]);
    s.frustum(middle, [2.25, 2.25], [10.8, 12.9], 16, [SAGE, SAGE]);
    s.frustum(middle, [2.3, 2.7], [12.9, 13.3], 16, [TRIM, TRIM]);
    let dome = Dome {
        center: middle,
        radius: 2.1,
        base: 13.3,
        rise: 2.3,
    };
    s.dome(&dome, GILT);
    for k in 0..8 {
        // Ribs up the dome, to the cap under the flagpole.
        let at = |up: f64| {
            let (y, out) = up.to_radians().sin_cos();
            let p = DVec2::from(middle) + dir(45.0 * f64::from(k)) * (2.12 * out);
            [p.x, 13.47 + 2.12 * y, p.y]
        };
        s.bar(at(0.0), at(35.0), 0.1, RIB);
        s.bar(at(35.0), at(70.0), 0.1, RIB);
    }
    s.frustum(middle, [0.8, 0.5], [15.4, 15.9], 8, [TRIM, TRIM]);
    s.frustum(middle, [0.55, 0.15], [15.9, 16.7], 8, [TRIM, TRIM]);
    s.cylinder(middle, 0.07, 16.6, 22.0, CREAM, CREAM);

    let across = WEST + 45.0;
    let door = Front {
        foot: spot(DOWN, [-23.95, 32.05]),
        facing: across,
    };
    let columns = [-1.2, 1.2].map(|u| {
        let [x, _, z] = door.on(u, 0.0, 0.55);
        [x, z]
    });
    kit.posts(&columns, 0.25);
    let f = &mut kit.fine;
    f.frustum(middle, [2.55, 2.55], [4.9, 5.45], 16, [TRIM, TRIM]);
    f.columns(&columns, 0.45, 0.0, 4.9, CREAM);
    door.block(f, [-1.4, 1.4], [0.0, 4.95], 0.05, NIGHT);
    f.doors(door.on(0.0, 0.0, 0.16), across, [1.9, 3.0], [NIGHT, STORES]);
    for turn in [-40.0, 0.0, 40.0] {
        let round = Front {
            foot: middle,
            facing: across + turn,
        };
        let face = round.ahead(2.3);
        face.window(f, 0.0, 6.1, [1.25, 3.0], 0.62, [TRIM, UPSTAIRS]);
    }
}

/// The Odd Fellows Building: three storeys of white arches on ochre
/// stucco, brown piers rising past the cornice round two pointed gables,
/// and an eight-sided bay on the corner of 3rd Street. No photograph shows
/// its side on 3rd Street, which repeats the plain part of the front.
fn odd_fellows(kit: &mut Kit) {
    let outline = plan(DOWN, &ODD_FELLOWS);
    kit.solid(&outline);
    kit.body.extrude(&outline, 0.0, 14.8, OCHRE, ROOF);
    let bay = spot(DOWN, [-24.6, -52.4]);
    kit.body.cylinder(bay, 2.3, 5.2, 14.8, CREAM, ROOF);
    kit.body.cylinder(bay, 2.8, 14.8, 15.6, CREAM, ROOF);

    let front = Front {
        foot: spot(DOWN, [-25.1, 0.0]),
        facing: SANTA_CLARA,
    };
    let third = Front {
        foot: spot(DOWN, [0.0, -52.9]),
        facing: WEST + 180.0,
    };
    const SPAN: [f64; 2] = [-50.5, -29.2];
    const SIDE: [f64; 2] = [-9.8, 22.6];
    for (on, span) in [(&front, SPAN), (&third, SIDE)] {
        on.block(&mut kit.body, span, [14.8, 15.57], 0.6, CREAM);
        let f = &mut kit.fine;
        for y in [[5.2, 5.9], [10.5, 10.9]] {
            on.block(f, span, y, 0.2, BOTTLE);
        }
        on.beat(f, span, [14.3, 14.8], 0.05, [0.9, 0.3], CREAM);
    }
    let f = &mut kit.fine;
    front.shops(f, SPAN, 4.2, 4.3, [NIGHT, STORES]);
    // A white board over the shops, and an awning by the last one.
    front.block(f, [-50.5, -33.4], [3.3, 4.7], 0.35, CREAM);
    front.awning(f, [-32.3, -30.1], 4.4, 1.4, AWNING);
    third.shops(f, [12.2, 22.6], 4.2, 4.3, [NIGHT, STORES]);
    let arched = |f: &mut Shapes, on: &Front, u: f64| {
        for sill in [6.6, 11.2] {
            // White arches on columns: a broad frame round each window.
            let frame = arch(1.9, [sill - 0.3, sill + 1.9], 0.95);
            f.pane(&frame, on.on(u, 0.0, 0.03), on.facing, CREAM);
            let over = on.ahead(0.03);
            over.window(f, u, sill, [1.0, 2.4], 0.5, [CREAM, UPSTAIRS]);
        }
    };
    for u in [-49.4, -47.2, -44.0, -42.6, -39.9, -37.2, -34.5, -31.2] {
        arched(f, &front, u);
    }
    for k in 0..9 {
        let u = 20.6 - 3.5 * f64::from(k);
        arched(f, &third, u);
        if k > 2 {
            third.window(f, u, 1.2, [1.2, 2.4], 0.0, [CREAM, STORES]);
        }
    }
    for u in [-45.5, -41.2, -32.8, -29.6] {
        front.block(f, [u - 0.3, u + 0.3], [0.0, 16.8], 0.75, PIER);
    }
    for u in [11.85, -9.4] {
        third.block(f, [u - 0.3, u + 0.3], [0.0, 16.4], 0.75, PIER);
    }
    for (u, half) in [(-43.35, 1.8), (-31.2, 1.3)] {
        front.block(f, [u - half, u + half], [15.5, 16.5], 0.65, CREAM);
        // The pointed arch over the windows.
        let left = front.on(u - half, 13.2, 0.15);
        let right = front.on(u + half, 13.2, 0.15);
        let peak = front.on(u, 15.0, 0.15);
        f.bar(left, peak, 0.25, CREAM);
        f.bar(right, peak, 0.25, CREAM);
    }
    // The corner bay: green bands round it, and windows in three of its
    // sides on each floor.
    f.cylinder(bay, 2.45, 5.2, 5.9, BOTTLE, BOTTLE);
    f.cylinder(bay, 2.45, 10.2, 10.8, BOTTLE, BOTTLE);
    for turn in [-45.0, 0.0, 45.0] {
        let side = Front {
            foot: bay,
            facing: SANTA_CLARA + 45.0 + turn,
        };
        for sill in [6.6, 11.2] {
            side.ahead(2.3)
                .window(f, 0.0, sill, [1.2, 2.7], 0.0, [CREAM, UPSTAIRS]);
        }
    }
    let shop = rect(bay, [2.2, 2.2], SANTA_CLARA);
    f.extrude(&shop, 0.0, 5.2, PIER, PIER);
}

// Outlines from OpenStreetMap, as corners along 2nd Street and out to it
// from the landmark's point.

/// Ways 499576570 and 972052865, cut back at the corner for the turret.
const CORNER: [[f64; 2]; 5] = [
    [-25.0, -18.4],
    [-4.4, -18.4],
    [-4.4, 33.1],
    [-22.9, 33.1],
    [-25.0, 31.0],
];
/// Way 39020108, cut back at the corner for its bay.
const ODD_FELLOWS: [[f64; 2]; 7] = [
    [-25.1, -29.2],
    [-25.1, -51.5],
    [-23.7, -52.9],
    [9.8, -52.9],
    [9.8, -30.7],
    [-8.1, -30.7],
    [-8.1, -29.2],
];
