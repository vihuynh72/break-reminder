//! The two hotels on the convention center's block: a tan slab on the plaza
//! by Market Street and a grey one over Almaden Boulevard.
//!
//! Sources: ways 435412666, 499550572, 962729205 to 962729214 and
//! 1069827223 (© OpenStreetMap contributors, ODbL). Heights are measured
//! from the USGS lidar survey of Santa Clara County of 2020, public domain;
//! the windows and the colors are by eye from photographs on Wikimedia
//! Commons, for shape and color only.

use super::convention_center::{feet, glazed, Axes, BLOCK, FLAT, LOBBY};
use super::kit::{bow, circle, Finish, Kit, Room};
use super::trim::bands;
use super::Landmark;

pub const EAST_HOTEL: Landmark = Landmark {
    name: "San Jose McEnery Convention Center, east hotel",
    // The middle of the tower.
    at: (37.330324, -121.888247),
    replaces: BLOCK,
    bounds: [[-51.0, -1.5, -44.0], [34.0, 82.5, 50.0]],
    build: east_hotel,
};

pub const WEST_HOTEL: Landmark = Landmark {
    name: "San Jose McEnery Convention Center, west hotel",
    // In the yard east of it: the tower itself lies over the edge of the
    // map tile the building belongs to.
    at: (37.32955, -121.889977),
    replaces: BLOCK,
    bounds: [[-87.0, -1.5, -13.0], [-8.0, 66.0, 73.0]],
    build: west_hotel,
};

/// The east hotel, a slab of tan precast on the plaza, highest on that
/// side: tall windows in pairs of floors, a blank panel with one column of
/// small ones, glass at both ends between tan piers, a flat canopy over
/// the north corner, and a curved glass podium.
fn east_hotel(kit: &mut Kit) {
    const HOTEL: Axes = Axes(137.0);
    const TAN: Finish = Finish::Paint(0xCFAE82, 0.9, 0.0);
    const CORE: Finish = Finish::Paint(0x9A948A, 0.9, 0.0);
    const CANOPY: Finish = Finish::Paint(0xD8D5CC, 0.6, 0.1);
    const GLASS: Finish = Finish::Glass {
        room: Room::Residence,
        tint: 0x55778A,
        floor: 2.93,
        ground: 12.4,
    };
    const LOUVRE: Finish = Finish::Paint(0x7F8A8F, 0.6, 0.3);
    const PODIUM: Finish = Finish::Glass {
        room: Room::Dining,
        tint: 0x3E5C6C,
        floor: 4.9,
        ground: 4.9,
    };
    /// The windows' rows: a floor over a floor with louvres between.
    const ROW: f64 = 5.86;
    const BASE: f64 = 12.4;

    let mut glass = vec![[-40.7, 5.0]];
    glass.extend(bow([-42.8, 25.0], [14.0, 34.9], 7.0, 14));
    glass.push([14.0, 5.0]);
    let mut upper = vec![[-37.4, 5.0]];
    upper.extend(bow([-37.0, 24.5], [13.9, 22.6], 6.6, 12));
    upper.push([13.6, 5.0]);
    for (outline, top, walls) in [
        (HOTEL.plan(&glass), 9.8, PODIUM),
        (HOTEL.plan(&BACK), 8.7, TAN),
        (HOTEL.plan(&MARKET_BLOCK), 4.2, TAN),
        (HOTEL.block([-39.9, 23.9], [-15.0, 5.2]), BASE, TAN),
    ] {
        kit.body.extrude(&outline, 0.0, top, walls, FLAT);
        kit.solid(&outline);
    }
    let b = &mut kit.body;
    b.extrude(&HOTEL.plan(&upper), 9.8, BASE, TAN, FLAT);
    for ([u, v], top, walls) in [
        ([[-39.7, -5.4], [-2.9, 5.2]], 81.2, TAN),
        ([[-5.4, 13.4], [-3.5, 3.6]], 79.8, TAN),
        ([[-5.4, 23.9], [-3.5, 4.2]], 73.4, TAN),
        ([[-38.7, 22.1], [-6.6, -2.9]], 74.2, CORE),
        ([[-39.9, 22.9], [-15.0, -6.6]], 72.5, TAN),
    ] {
        b.extrude(&HOTEL.block(u, v), BASE, top, walls, FLAT);
    }
    // Glass between the piers at both ends and round the north corner, down
    // to the street, with pale bands between the floors and a dark fin up
    // the middle.
    for (u, v, top) in [
        ([-40.3, -39.0], [-1.9, 4.2], 74.0),
        ([-40.5, -39.0], [-15.3, -7.6], 71.4),
        ([-40.5, -31.5], [-15.3, -14.5], 71.4),
        ([22.5, 23.3], [-14.0, -7.6], 71.4),
        ([23.5, 24.3], [-2.5, 3.2], 71.4),
    ] {
        b.extrude(&HOTEL.block(u, v), BASE, top, GLASS, FLAT);
        b.extrude(&HOTEL.block(u, v), 0.0, BASE, PODIUM, FLAT);
        let out = |[a, b]: [f64; 2], by: f64| [a - by, b + by];
        for y in [4.3].into_iter().chain(feet(BASE, ROW, 10)) {
            let band = HOTEL.block(out(u, 0.25), out(v, 0.25));
            b.extrude(&band, y, y + 0.8, CANOPY, CANOPY);
        }
        if v[1] - v[0] > 2.0 {
            let middle = (v[0] + v[1]) / 2.0;
            let fin = HOTEL.block(out(u, 0.45), [middle - 0.12, middle + 0.12]);
            b.extrude(&fin, 0.0, top, LOUVRE, LOUVRE);
        }
    }
    b.extrude(&HOTEL.plan(&FLAT_CANOPY), 72.9, 74.1, CANOPY, CANOPY);
    b.extrude(
        &HOTEL.block([-5.4, 24.6], [3.6, 5.4]),
        73.4,
        74.2,
        CANOPY,
        CANOPY,
    );

    let s = &mut kit.signature;
    let plaza: Vec<f64> = (0..4).map(|k| -37.3 + 4.1 * f64::from(k)).collect();
    let set_back: Vec<f64> = (0..6).map(|k| -2.6 + 4.7 * f64::from(k)).collect();
    let market: Vec<f64> = (0..11).map(|k| -27.0 + 4.7 * f64::from(k)).collect();
    for (wall, us, count) in [
        ([5.2, 1.0], &plaza, 11),
        ([4.2, 1.0], &set_back, 10),
        ([-15.0, -1.0], &market, 10),
    ] {
        let rows = feet(BASE + 0.9, ROW, count);
        let louvres = feet(BASE + 2.8, ROW, count);
        HOTEL.panes(s, wall, us, &rows, [2.5, 4.7], GLASS);
        // The louvres lie on the glass.
        let [v, side] = wall;
        HOTEL.panes(s, [v + 0.03 * side, side], us, &louvres, [2.5, 0.9], LOUVRE);
    }
    let landings = feet(BASE + 0.9, ROW / 2.0, 20);
    HOTEL.panes(s, [5.2, 1.0], &[-7.6], &landings, [1.3, 1.2], GLASS);

    // The podium's white bands, and the street floor on Market Street.
    let f = &mut kit.fine;
    for band in [[4.3, 4.9], [9.1, 9.9]] {
        bands(f, &HOTEL.plan(&glass), band, 0.4, -0.1, CANOPY);
    }
    glazed(
        f,
        [HOTEL.at(23.5, -13.75), HOTEL.at(32.0, -12.0)],
        [0.4, 3.4],
    );
    HOTEL.panes(f, [-15.0, -1.0], &market, &[0.5], [3.4, 3.4], PODIUM);
    HOTEL.panes(f, [-15.0, -1.0], &market, &[6.2], [1.6, 2.2], PODIUM);
}

/// The west hotel, a plain grey slab eighteen storeys tall over Almaden
/// Boulevard with windows in threes, a blank panel, a strip of glass and a
/// rounded glass bay at the street end.
fn west_hotel(kit: &mut Kit) {
    const HOTEL: Axes = Axes(149.0);
    const GREY: Finish = Finish::Paint(0x979CA1, 0.9, 0.0);
    const GLASS: Finish = Finish::Glass {
        room: Room::Residence,
        tint: 0x4A6470,
        floor: 2.95,
        ground: 10.1,
    };
    const BASE: f64 = 10.1;
    /// The tower's two long walls.
    const WALLS: [[f64; 2]; 2] = [[52.3, -1.0], [72.3, 1.0]];

    for (u, v, top) in [
        ([-23.8, 32.3], [52.3, 72.3], 64.0),
        ([-30.8, -23.8], [52.3, 72.3], 60.3),
        ([-23.7, 7.2], [36.5, 52.3], BASE),
        ([-23.7, 34.4], [33.4, 52.3], 6.9),
        ([-20.0, 30.0], [72.3, 79.0], 6.5),
    ] {
        let outline = HOTEL.block(u, v);
        kit.body.extrude(&outline, 0.0, top, GREY, FLAT);
        kit.solid(&outline);
    }
    let b = &mut kit.body;
    b.extrude(
        &HOTEL.block([-1.7, 9.2], [52.5, 61.5]),
        60.0,
        64.9,
        GREY,
        FLAT,
    );
    let bay = HOTEL.at(-27.2, 72.6);
    b.cylinder(bay, 3.6, 0.0, 60.3, GLASS, FLAT);
    kit.solid(&circle(bay, 3.6, 12));

    let s = &mut kit.signature;
    let rows = feet(BASE + 0.9, 2.95, 17);
    // Its ends, by the same axes a quarter turn round: a plain column each.
    let across = Axes(HOTEL.0 - 90.0);
    for end in [[-30.8, -1.0], [32.3, 1.0]] {
        across.panes(s, end, &[-62.0], &rows, [6.0, 1.5], GLASS);
    }
    for [v, side] in WALLS {
        HOTEL.panes(s, [v, side], &[-17.3, -9.3, -1.4], &rows, [6.0, 1.5], GLASS);
        HOTEL.panes(s, [v, side], &[15.7, 20.7, 27.0], &rows, [3.0, 1.5], GLASS);
        HOTEL.panes(s, [v, side], &[11.8], &[BASE + 0.9], [1.8, 49.0], GLASS);
    }

    let f = &mut kit.fine;
    for y in feet(BASE, 2.95, 17) {
        f.ring(bay, [3.55, 3.75], y, y + 0.9, GREY);
    }
    // The street floor's glass.
    across.panes(f, [-23.7, -1.0], &[-44.4], &[0.4], [12.0, 3.4], LOBBY);
    across.panes(f, [-30.8, -1.0], &[-60.0], &[0.4], [12.0, 3.4], LOBBY);
    let low: Vec<_> = (0..6).map(|k| -13.0 + 7.2 * f64::from(k)).collect();
    HOTEL.panes(f, [79.0, 1.0], &low, &[0.4], [5.6, 3.2], LOBBY);
}

// The east hotel's, along its tower from its middle and toward the plaza.

/// Way 962729207, the two-storey block between the podium and the center.
const BACK: [[f64; 2]; 8] = [
    [13.0, 4.0],
    [29.9, 4.0],
    [23.5, 32.8],
    [22.1, 32.8],
    [22.1, 39.2],
    [-0.7, 39.6],
    [-9.4, 37.7],
    [13.0, 34.9],
];

/// Way 1069827223, the low block on Market Street.
const MARKET_BLOCK: [[f64; 2]; 4] = [[29.9, 3.9], [22.0, 4.2], [22.0, -14.0], [33.2, -11.7]];

/// Way 962729205, the flat canopy round the north corner of the roof.
const FLAT_CANOPY: [[f64; 2]; 6] = [
    [-39.9, -5.1],
    [-42.5, -5.1],
    [-42.5, -15.8],
    [-30.7, -15.8],
    [-30.7, -12.6],
    [-39.9, -12.6],
];
