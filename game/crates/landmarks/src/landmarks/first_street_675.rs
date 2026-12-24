//! 675 North First Street, San José (1966): a white tower of thirteen floors
//! in bands of dark windows between ribbed panels, with a tall blank slab
//! up the middle of each end, broken only by a narrow strip of windows. It
//! stands through a low glass pavilion under a flat white roof with deep
//! eaves.
//!
//! Sources: the outline is OpenStreetMap's (way 355249979; © OpenStreetMap
//! contributors, ODbL), simplified. The heights (parapet 52.3 m, end slabs
//! 53.7 m, pavilion 5.3 m) are measured from the 2020 USGS 3DEP lidar
//! survey of the county. Windows and colors are by eye from a photograph of
//! one end at night on Wikimedia Commons, for shape and color only; the
//! long sides carry on what shows of them there.

use super::kit::{inset, Finish, Kit, Room};
use super::office_walls::{glass, paint, Frame, Walls, ROOF};
use super::{Landmark, Replace};

pub const FIRST_STREET_675: Landmark = Landmark {
    name: "675 North First Street",
    at: (37.34842, -121.90024),
    replaces: &[Replace::Containing(37.34842, -121.90024)],
    bounds: [[-35.0, -1.5, -35.0], [35.0, 56.0, 35.0]],
    build,
};

const WHITE: Finish = paint(0xD4D1CA);
const PANEL: Finish = paint(0xB9B5AC);
const DARK: Finish = glass(Room::Office, 0x1C2026, FLOOR as f32, FOOT as f32);
/// The strips up the ends light the stairs.
const STAIR: Finish = glass(Room::Service, 0x23282E, FLOOR as f32, FOOT as f32);
const PAVILION: Finish = glass(Room::Lobby, 0x262C30, 4.4, 4.4);
const FRAME: Finish = Finish::Paint(0x8E9296, 0.4, 0.5);

/// u runs across the tower's ends, toward 1st Street, v along the street,
/// south-south-east.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 59.4,
};
const TOWER: [[f64; 2]; 2] = [[-20.4, 21.0], [-9.0, 10.9]];
/// The end slabs across, and how far out they stand.
const SLAB: [f64; 2] = [-5.2, 6.9];
const OUT: f64 = 2.0;

/// The pavilion's roof, where the tower's floors start.
const FOOT: f64 = 5.3;
const FLOOR: f64 = 3.6;
const FLOORS: u32 = 13;
const TOP: f64 = 52.3;

fn build(kit: &mut Kit) {
    let [[west, east], [north, south]] = TOWER;
    let tower = AXES.block(TOWER[0], TOWER[1]);
    let b = &mut kit.body;
    b.extrude(&inset(&tower, 0.3), FOOT - 0.2, TOP - 0.3, DARK, ROOF);
    // Panels under the windows, and one over the last.
    for floor in 0..=FLOORS {
        let y = FOOT + FLOOR * f64::from(floor);
        let to = if floor < FLOORS { y + 1.45 } else { TOP };
        b.extrude(&inset(&tower, 0.1), y - 0.1, to, PANEL, ROOF);
    }
    for u in [west + 0.3, east - 0.3] {
        for v in [north + 0.3, south - 0.3] {
            let post = AXES.block([u - 0.3, u + 0.3], [v - 0.3, v + 0.3]);
            b.extrude(&post, FOOT, TOP, WHITE, WHITE);
        }
    }
    let rail = inset(&tower, -0.05);
    b.extrude(&rail, TOP - 0.35, TOP + 0.1, WHITE, ROOF);
    // A thin rib between every two windows, from top to bottom.
    let ribs = Walls {
        from: FOOT,
        floors: FLOORS,
        floor: FLOOR,
        band: 0.0,
        cap: 0.0,
        bay: 1.26,
        pier: 0.14,
        recess: 0.3,
    };
    for rib in ribs.piers(&tower) {
        kit.fine.extrude(&rib, FOOT, TOP - 0.3, WHITE, WHITE);
    }

    for (u, out) in [(west, -1.0), (east, 1.0)] {
        let face = u + OUT * out;
        let slab = AXES.block([face.min(u - 6.0 * out), face.max(u - 6.0 * out)], SLAB);
        kit.body.extrude(&slab, 0.0, 53.7, WHITE, ROOF);
        kit.solid(&slab);
        let [a, z] = [[face, SLAB[0]], [face, SLAB[1]]];
        let end = if out > 0.0 {
            AXES.wall(a, z)
        } else {
            AXES.wall(z, a)
        };
        for floor in 0..FLOORS {
            let y = FOOT + FLOOR * f64::from(floor) + 0.55;
            end.pane(&mut kit.signature, 6.2, y, [1.35, 2.85], STAIR);
        }
        let [x, z] = end.at(6.2, 0.06);
        kit.fine.service_door([x, 0.0, z], end.facing(), 1.3);
    }
    kit.body.extrude(
        &AXES.block([-5.0, 10.0], [-3.0, 7.5]),
        TOP - 1.0,
        53.5,
        WHITE,
        ROOF,
    );
    pavilion(kit);
}

fn pavilion(kit: &mut Kit) {
    let [[west, east], [north, south]] = [[-21.6, 21.1], [-20.8, 22.3]];
    let roof = AXES.block([west, east], [north, south]);
    kit.body.extrude(&roof, 4.3, FOOT, WHITE, ROOF);
    let rooms = inset(&roof, 2.6);
    kit.body.extrude(&rooms, 0.0, 4.4, PAVILION, ROOF);
    kit.solid(&rooms);
    let mut piers = Vec::new();
    for u in [west + 0.6, east - 0.6] {
        for v in [north + 0.6, -11.5, 13.0, south - 0.6] {
            piers.push(AXES.at(u, v));
            let pier = AXES.block([u - 0.35, u + 0.35], [v - 0.6, v + 0.6]);
            kit.body.extrude(&pier, 0.0, 4.4, WHITE, WHITE);
        }
    }
    kit.posts(&piers, 0.6);

    let corners = [
        [west + 2.6, north + 2.6],
        [east - 2.6, north + 2.6],
        [east - 2.6, south - 2.6],
        [west + 2.6, south - 2.6],
    ];
    for (side, wall) in AXES.walls(&corners).into_iter().enumerate() {
        let count = (wall.length() / 2.4).round() as usize;
        wall.uprights(&mut kit.fine, count, [0.0, 4.3], 0.09, FRAME);
        // Blank walls either side of the end slabs.
        if side % 2 == 1 {
            let middle = wall.length() / 2.0;
            for along in [middle - 9.3, middle + 9.3] {
                wall.pane(&mut kit.signature, along, 0.0, [5.0, 4.3], WHITE);
            }
            let [x, z] = wall.at(3.6, 0.09);
            kit.fine
                .doors([x, 0.0, z], wall.facing(), [2.6, 2.6], [FRAME, PAVILION]);
        }
    }
}
