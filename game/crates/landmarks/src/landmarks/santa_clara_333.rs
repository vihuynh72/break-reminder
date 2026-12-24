//! 333 West Santa Clara Street (1983), beside Highway 87: two slabs of
//! white precast with deep windows in threes, a blank taller one between
//! them, on a garage whose decks are edged with planters.
//!
//! Sources: the outlines and heights are OpenStreetMap's (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter: way 39018268 and its
//! parts 1061223363 to 1061223370. The date is the leasing agents'. The
//! windows, the planters and the colors are by eye from photographs on
//! Wikimedia Commons and in a leasing brochure, for shape and color only.
//! Its sign is left off.

use super::kit::{band, inset, stations, Finish, Kit, Room, Shapes};
use super::office_walls::{glass, paint, Frame, Walls, ROOF, SHADE};
use super::{Landmark, Replace};

pub const SANTA_CLARA_333: Landmark = Landmark {
    name: "333 West Santa Clara Street",
    // The middle of the tower.
    at: (37.3339, -121.8962),
    replaces: &[Replace::Containing(37.33392, -121.89616)],
    bounds: [[-40.0, -1.5, -136.0], [53.0, 51.0, 40.0]],
    build: santa_clara_333,
};

/// White precast, and the same in panels a floor tall.
const WHITE: Finish = paint(0xE0DEDA);
const PANELS: Finish = Finish::Panels {
    rgb: 0xE0DEDA,
    size: [6.0, 3.4],
    joint: 0.07,
    tone: 0.35,
};
const GREEN: Finish = paint(0x5F7A3C);
/// Along West Santa Clara Street from the north slab's west end.
const SC: Frame = Frame {
    origin: [-24.85, -5.71],
    bearing: 59.2,
};

/// The offices' foot, on the terrace over the parking.
const TERRACE: f64 = 14.8;
const OFFICES: Walls = Walls {
    from: TERRACE,
    floors: 8,
    floor: 3.4,
    band: 1.25,
    cap: 2.5,
    bay: 1.85,
    pier: 0.3,
    recess: 0.55,
};
/// The taller part between the two slabs, windowed where it runs on past
/// one of them and stops short of the other.
const MIDDLE: [[f64; 2]; 8] = [
    [-5.3, 11.0],
    [54.9, 11.0],
    [54.9, 16.5],
    [55.7, 16.5],
    [55.7, 22.9],
    [-4.5, 22.9],
    [-4.5, 17.4],
    [-5.3, 17.4],
];
/// The garage, from under the offices to the freeway's ramp, which its west
/// side curves with.
const GARAGE: [[f64; 2]; 8] = [
    [4.0, 11.0],
    [61.8, 11.0],
    [61.9, -109.5],
    [56.0, -115.9],
    [23.4, -56.0],
    [-14.2, 27.6],
    [-14.2, 33.9],
    [4.0, 33.9],
];

/// The two slabs of offices, the taller part between them, the terraces
/// under them and the garage behind.
fn santa_clara_333(kit: &mut Kit) {
    // The terraces' west side slants with the ramp too.
    let terrace =
        |u: f64, v: f64| SC.plan(&[[-5.3, 11.0], [u, 11.0], [u, v], [-11.0, v], [-11.0, 22.9]]);
    let street = terrace(61.8, 39.8);
    let decks = SC.plan(&GARAGE);
    kit.solid(&street);
    kit.solid(&decks);
    let b = &mut kit.body;
    offices(b, &SC.block([-11.0, 49.7], [22.9, 34.0]), OFFICES);
    offices(b, &SC.block([0.0, 61.9], [0.0, 11.0]), OFFICES);
    // Their windows run on round the inside corners, up to the taller roof.
    let ends = Walls {
        cap: 8.1,
        ..OFFICES
    };
    offices(b, &SC.block([52.0, 55.7], [11.0, 16.5]), ends);
    offices(b, &SC.block([-5.3, -1.6], [17.4, 22.9]), ends);
    b.extrude(&SC.plan(&MIDDLE), 11.0, 50.1, PANELS, ROOF);

    // The street floor behind its columns, then two open decks, the upper
    // set back, each behind a deep white edge.
    let upper = terrace(57.6, 36.0);
    let lobby = glass(Room::Lobby, 0x26292B, 5.6, 5.6);
    b.extrude(&inset(&street, 3.0), 0.0, 5.7, lobby, ROOF);
    b.extrude(&inset(&street, 0.6), 7.6, 8.9, SHADE, ROOF);
    b.extrude(&inset(&upper, 0.6), 11.2, 13.3, SHADE, ROOF);
    for (deck, from, to) in [
        (&street, 5.6, 7.7),
        (&street, 8.8, 11.25),
        (&upper, 13.2, TERRACE),
    ] {
        b.extrude(deck, from, to, WHITE, ROOF);
    }
    let front = [SC.at(-10.0, 38.8), SC.at(60.8, 38.8), SC.at(60.8, 12.0)];
    b.columns(&stations(&front, 7.8), 1.1, 0.0, 8.9, WHITE);

    // The garage: posts and two deep white edges over the open ground floor.
    let openings = Walls {
        from: 3.1,
        floors: 2,
        floor: 3.7,
        band: 2.2,
        cap: 1.2,
        bay: 9.0,
        pier: 1.0,
        recess: 0.6,
    };
    openings.build(b, &decks, [WHITE, SHADE]);
    b.extrude(&inset(&decks, 1.2), 0.0, 3.2, SHADE, ROOF);
    for post in openings.piers(&decks) {
        b.extrude(&post, 0.0, 3.2, WHITE, WHITE);
    }

    // The planters' green edges, and the glass canopy over the sidewalk.
    let f = &mut kit.fine;
    for (u0, u1, v, y) in [(-10.7, 57.3, 35.7, TERRACE), (-10.7, 61.5, 39.5, 11.25)] {
        let edge = [SC.at(u0, v), SC.at(u1, v), SC.at(u1, 12.0)];
        f.extrude(&band(&edge, 0.5), y - 0.3, y + 0.35, GREEN, GREEN);
    }
    let blue = Finish::Paint(0x7FA3B8, 0.15, 0.4);
    let front = SC.block([-9.0, 61.8], [39.8, 42.2]);
    f.slab(&front, [4.9, 5.5], SC.bearing - 90.0, 0.12, blue);
    let side = SC.block([61.8, 64.2], [13.0, 42.2]);
    f.slab(&side, [4.9, 5.5], SC.bearing + 180.0, 0.12, blue);
}

/// Windows in threes over `plan` between round-nosed columns.
fn offices(b: &mut Shapes, plan: &[[f64; 2]], walls: Walls) {
    let windows = glass(Room::Office, 0x2B2D2F, 3.4, TERRACE as f32);
    // The wall below the first floor, down to the parking.
    b.extrude(plan, 11.6, TERRACE, WHITE, ROOF);
    walls.build(b, plan, [WHITE, windows]);
    let columns = Walls {
        bay: 5.55,
        pier: 0.85,
        ..walls
    };
    for column in columns.piers(&inset(plan, -0.05)) {
        b.extrude(&column, TERRACE, columns.head(), WHITE, WHITE);
    }
}
