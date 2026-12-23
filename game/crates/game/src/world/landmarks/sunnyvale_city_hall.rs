//! Sunnyvale City Hall (2023) between Mathilda and Olive Avenues: two bars
//! of dark bronze and blue glass set side by side a step apart, three floors
//! over a pale street floor, under two great sawtooth roofs of solar panels
//! held out past them on tall steel columns.
//!
//! Sources: the outline is OpenStreetMap's way 913603335 (© OpenStreetMap
//! contributors, ODbL). It is newer than the lidar, so its heights are by
//! eye from its four floors; they, the canopies and the finishes are from
//! photographs on Wikimedia Commons and a university's record of the front,
//! for shape and color only. It takes the place of the old low halls south
//! of it, which are gone.

use super::kit::{dir, rect, Finish, Kit, Room};
use super::office_walls::{glass, paint, Frame, Wall};
use super::{Landmark, Replace};

pub const CITY_HALL: Landmark = Landmark {
    name: "Sunnyvale City Hall",
    at: (37.371_491, -122.037_367),
    replaces: &[
        Replace::Containing(37.371_06, -122.037_75),
        Replace::Containing(37.370_89, -122.037_02),
        Replace::Containing(37.370_61, -122.037_24),
        Replace::Containing(37.371_21, -122.037_11),
    ],
    bounds: [[-68.0, -3.0, -38.0], [68.0, 23.0, 38.0]],
    build: city_hall,
};

/// `u` runs east along the bars and `v` south across them.
const SITE: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 104.2,
};
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: SITE.bearing,
};

const BRONZE: Finish = Finish::Paint(0x2E2624, 0.5, 0.0);
const FIN: Finish = Finish::Paint(0x5E3C32, 0.6, 0.0);
const PRECAST: Finish = paint(0xD5D1C8);
const STEEL: Finish = paint(0x3A3432);
const SOLAR: Finish = Finish::Paint(0x1B2436, 0.35, 0.0);
const LETTERS: Finish = paint(0xF0EEE8);
const ROOF: Finish = Finish::Deck(1);
const OFFICES: Finish = glass(Room::Office, 0x3E5F7E, 4.4, 5.0);
const LOBBY: Finish = glass(Room::Lobby, 0x4A6272, 5.0, 5.0);

/// The street floor's height, the floors over it and the roof.
const STREET: f64 = 5.0;
const FLOOR: f64 = 4.4;
const TOP: f64 = STREET + 3.0 * FLOOR;
/// Where the solar roofs' lower edge hangs.
const CANOPY: f64 = 20.4;

/// One bar: where its offices run, its street floor's terrace beside them
/// and its solar roof.
struct Bar {
    u: [f64; 2],
    v: [f64; 2],
    terrace: [[f64; 2]; 2],
    canopy: [[f64; 2]; 2],
    /// The line its tall columns stand on.
    columns: f64,
}

const BARS: [Bar; 2] = [
    Bar {
        u: [-51.5, -2.0],
        v: [-5.9, 16.5],
        terrace: [[-51.5, -5.0], [16.5, 31.0]],
        canopy: [[-55.0, 1.0], [-12.0, 21.5]],
        columns: -10.6,
    },
    Bar {
        u: [0.0, 56.6],
        v: [-16.5, 5.8],
        terrace: [[2.0, 52.0], [-30.0, -16.5]],
        canopy: [[-3.0, 61.0], [-21.5, 12.0]],
        columns: 10.6,
    },
];

fn city_hall(kit: &mut Kit) {
    for (k, bar) in BARS.iter().enumerate() {
        offices(kit, bar);
        solar(kit, bar, k == 0);
    }
    // The glass lobby where the bars pass each other.
    let link = SITE.block([-6.0, 3.0], [-5.0, 5.0]);
    kit.solid(&link);
    kit.body.extrude(&link, 0.0, TOP + 1.2, LOBBY, ROOF);
    // A door in the corner the bars make on each side, under a steel hood
    // with the name on it.
    for (u, side, facing) in [
        (-7.5, -1.0, SITE.bearing - 90.0),
        (7.5, 1.0, SITE.bearing + 90.0),
    ] {
        let hood = rect(SITE.at(u, side * 6.4), [12.4, 4.4], SITE.bearing);
        kit.body.extrude(&hood, 4.1, 4.35, STEEL, STEEL);
        let [x, z] = SITE.at(u, side * 8.65);
        let name = "Sunnyvale City Hall";
        kit.signature
            .weighted_letters([x, 4.4, z], facing, name, 0.8, 0.15, LETTERS);
        let [x, z] = SITE.at(u, side * 4.38);
        kit.fine
            .doors([x, 0.0, z], facing, [3.0, 2.7], [STEEL, LOBBY]);
    }
}

/// Three floors of blue glass between bronze bands and panels of many
/// widths, over a street floor of glass and pale walls, and the terrace on
/// the low wing beside it.
fn offices(kit: &mut Kit, bar: &Bar) {
    let plan = SITE.block(bar.u, bar.v);
    let base = SITE.block(
        [bar.u[0] + 1.6, bar.u[1] - 1.6],
        [bar.v[0] + 1.6, bar.v[1] - 1.6],
    );
    let terrace = SITE.block(bar.terrace[0], bar.terrace[1]);
    kit.solid(&plan);
    kit.solid(&terrace);
    let b = &mut kit.body;
    b.extrude(&base, 0.0, STREET, LOBBY, ROOF);
    b.extrude(&plan, STREET - 0.1, TOP + 0.1, OFFICES, ROOF);
    for k in 0..=3 {
        let y = STREET + FLOOR * f64::from(k);
        let deep = if k == 3 { 1.1 } else { 0.55 };
        let wide = |[a, c]: [f64; 2]| [a - 0.12, c + 0.12];
        let ring = SITE.block(wide(bar.u), wide(bar.v));
        b.extrude(&ring, y - 0.25, y - 0.25 + deep, BRONZE, ROOF);
    }
    b.extrude(&terrace, 0.0, STREET - 0.6, LOBBY, ROOF);
    let [u, v] = bar.terrace.map(|[a, c]| [a - 0.5, c + 0.5]);
    let roof = SITE.block(u, v);
    b.extrude(&roof, STREET - 0.9, STREET + 0.7, PRECAST, PRECAST);
    // The stairs' solid bronze shafts at the outer ends.
    let end = if bar.u[0] < -10.0 { bar.u[0] } else { bar.u[1] };
    let shaft = SITE.block([end - 1.0, end + 1.0], [bar.v[0] + 3.0, bar.v[0] + 10.5]);
    b.extrude(&shaft, 0.0, TOP + 1.9, BRONZE, BRONZE);
    kit.solid(&shaft);

    let corners = [
        [bar.u[0], bar.v[0]],
        [bar.u[1], bar.v[0]],
        [bar.u[1], bar.v[1]],
        [bar.u[0], bar.v[1]],
    ];
    for (side, wall) in AXES.walls(&corners).into_iter().enumerate() {
        panels(kit, wall, side as u32);
        // Pale piers on the street, under every fourth panel or so.
        let piers = (wall.length() / 8.5).round();
        for k in 0..=piers as u32 {
            let along = (wall.length() * f64::from(k) / piers).clamp(0.8, wall.length() - 0.8);
            let pier = rect(wall.at(along, -0.75), [1.2, 1.5], wall.facing());
            kit.body.extrude(&pier, 0.0, STREET, PRECAST, PRECAST);
        }
    }
}

/// Bronze panels up a front, their widths and places shifting from floor to
/// floor, and fins standing out of its long sides.
fn panels(kit: &mut Kit, wall: Wall, side: u32) {
    const BAY: f64 = 2.05;
    let bays = (wall.length() / BAY).round();
    let bay = wall.length() / bays;
    for floor in 0..3_u32 {
        let y = STREET + 0.3 + FLOOR * f64::from(floor);
        for k in 0..bays as u32 {
            // A fixed shuffle: no two floors line up.
            let turn = (k * 7 + floor * 5 + side * 3) % 11;
            let wide = [0.45, 0.75, 1.15][(turn % 3) as usize];
            let along = bay * (f64::from(k) + 0.5) + 0.28 * (f64::from(turn) / 5.0 - 1.0);
            wall.pane(&mut kit.signature, along, y, [wide, FLOOR - 0.5], BRONZE);
        }
        if side % 2 == 0 && floor > 0 {
            for k in (0..bays as u32).step_by(2) {
                let foot = rect(
                    wall.at(bay * f64::from(k) + 0.2, 0.28),
                    [0.6, 0.12],
                    wall.facing(),
                );
                kit.fine.extrude(&foot, y - 0.1, y + FLOOR - 0.6, FIN, FIN);
            }
        }
    }
}

/// A roof of solar panels in a sawtooth, over a grid of steel and tall
/// columns down one side; the west one carries a louvered screen as well.
fn solar(kit: &mut Kit, bar: &Bar, screen: bool) {
    let [u, v] = bar.canopy;
    let b = &mut kit.body;
    let teeth = ((u[1] - u[0]) / 2.7).round();
    let tooth = (u[1] - u[0]) / teeth;
    for k in 0..teeth as u32 {
        let from = u[0] + tooth * f64::from(k);
        let strip = SITE.block([from, from + tooth], v);
        b.slab(
            &strip,
            [CANOPY + 0.3, CANOPY + 1.0],
            SITE.bearing,
            0.16,
            SOLAR,
        );
    }
    for v in [
        v[0] + 0.3,
        bar.v[0] + 1.0,
        (v[0] + v[1]) / 2.0,
        bar.v[1] - 1.0,
        v[1] - 0.3,
    ] {
        let beam = SITE.block(u, [v - 0.2, v + 0.2]);
        b.extrude(&beam, CANOPY - 0.45, CANOPY + 0.2, STEEL, STEEL);
    }
    let columns = 5;
    let mut feet = Vec::new();
    for k in 0..columns {
        let t = (f64::from(k) + 0.5) / f64::from(columns);
        let foot = SITE.at(u[0] + (u[1] - u[0]) * t, bar.columns);
        b.extrude(
            &rect(foot, [0.5, 0.5], SITE.bearing),
            0.0,
            CANOPY - 0.3,
            STEEL,
            STEEL,
        );
        feet.push(foot);
        // Short posts hold it over the roof.
        for v in [bar.v[0] + 1.0, bar.v[1] - 1.0] {
            let post = SITE.at(u[0] + (u[1] - u[0]) * (0.12 + 0.78 * t), v);
            b.extrude(
                &rect(post, [0.35, 0.35], SITE.bearing),
                TOP,
                CANOPY - 0.3,
                STEEL,
                STEEL,
            );
        }
    }
    if screen {
        const LOUVERS: Finish = Finish::Slats(0x4A3F3A, 0.6, 0.0);
        let screen = SITE.block(
            [bar.u[0] + 1.0, bar.u[1] - 12.0],
            [v[1] - 0.45, v[1] - 0.15],
        );
        b.extrude(&screen, 12.6, CANOPY, LOUVERS, STEEL);
        for k in 0..5 {
            let p = dir(SITE.bearing) * (9.0 * f64::from(k));
            let [x, z] = SITE.at(bar.u[0] + 1.6, v[1] - 0.3);
            let foot = [x + p.x, z + p.y];
            b.extrude(
                &rect(foot, [0.3, 0.45], SITE.bearing),
                STREET,
                CANOPY,
                STEEL,
                STEEL,
            );
        }
    }
    kit.posts(&feet, 0.4);
}
