//! The apartments on the corner of De Anza and Stevens Creek Boulevards in
//! Cupertino: peach walls over shops, bays with their own tiled roofs, white
//! balconies between them and a pale top floor set back.
//!
//! Sources: the outline is the map's, and the roofs' heights are from the
//! USGS 3DEP lidar of 2020 (public domain). The bays, balconies and colors
//! are by eye from photographs on Wikimedia Commons, for shape and color
//! only; the courtyard's side, which none shows, is plain.

use super::city_center::HOTEL;
use super::kit::{circle, dir, inset, rect, Finish, Kit, Room, Shapes};
use super::office_walls::{glass, paint, Frame, Wall};
use super::{Landmark, Replace};

pub const HOMES: Landmark = Landmark {
    name: "Cupertino City Center, apartments",
    replaces: &[Replace::Containing(37.322_4, -122.031_2)],
    bounds: [[-94.0, -4.0, -72.0], [-11.0, 21.0, 0.0]],
    build: homes,
    ..HOTEL
};

/// `u` runs east and `v` south.
const GRID: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 90.0,
};

const PEACH: Finish = Finish::Stucco(0xDCBC9C);
const PALE: Finish = Finish::Stucco(0xE6D8BE);
const WHITE: Finish = paint(0xF0ECE2);
const TILE: Finish = Finish::Tile(0x84523F);
const FLAT: Finish = Finish::Deck(1);
const CLOTH: Finish = Finish::Paint(0xE9E3D3, 0.9, 0.0);
const RED: Finish = Finish::Paint(0xA63A33, 0.9, 0.0);
const ROOMS: Finish = glass(Room::Residence, 0x33404A, 3.05, 4.0);
const SHOP: Finish = glass(Room::Shop, 0x20262A, 4.0, 4.6);

/// The ground here lies a little under the block's middle; three floors of
/// homes stand over the shops, and a fourth behind their parapet.
const GROUND: f64 = -0.7;
const HOMES_FROM: f64 = 3.4;
const FLOOR: f64 = 3.05;
const PARAPET: f64 = 12.9;
const EAVE: f64 = 15.7;

fn homes(kit: &mut Kit) {
    let block = [
        [-87.4, -66.4],
        [-14.5, -66.4],
        [-14.5, -37.0],
        [-62.4, -37.0],
        [-62.4, -6.0],
        [-75.5, -6.0],
        [-80.4, -11.0],
        [-80.4, -15.0],
        [-87.4, -15.0],
    ];
    kit.solid(&block);
    let b = &mut kit.body;
    b.extrude(&block, 0.0, PARAPET, PEACH, FLAT);
    b.extrude(
        &inset(&block, -0.15),
        PARAPET - 0.1,
        PARAPET + 0.25,
        WHITE,
        FLAT,
    );
    b.extrude(&inset(&block, -0.12), 2.75, 3.1, WHITE, WHITE);
    // The set-back floor, each wing's under a hipped roof.
    for (center, size, along) in [
        ([-74.9, -40.0], [45.0, 19.0], 0.0),
        ([-42.0, -51.5], [49.0, 21.0], 90.0),
    ] {
        b.extrude(&rect(center, size, along), PARAPET, EAVE, PALE, PALE);
        let eaves = [size[0] + 1.4, size[1] + 1.4];
        b.roof(
            center,
            eaves,
            along,
            [EAVE - 0.05, 18.0],
            true,
            [TILE, WHITE],
        );
    }
    // Eight-sided towers on the boulevards' corner and at the plaza's end.
    for (center, radius) in [([-83.9, -62.9], 4.9), ([-71.6, -9.8], 5.2)] {
        let b = &mut kit.body;
        b.extrude(&circle(center, radius, 8), 0.0, 16.4, PEACH, PEACH);
        b.extrude(&circle(center, radius + 0.35, 8), 16.2, 16.6, WHITE, WHITE);
        b.cone(center, radius + 0.7, 16.6, 1.9, 8, TILE);
        kit.solid(&circle(center, radius, 8));
        for k in 0..8 {
            let out = 45.0 * f64::from(k) + 22.5;
            let p = dir(out) * (radius * 22.5_f64.to_radians().cos());
            let half = radius * 22.5_f64.to_radians().sin();
            let face = Face([center[0] + p.x, center[1] + p.y], out);
            let shop = [[-1.4, 0.4], [1.4, 0.4], [1.4, 2.9], [-1.4, 2.9]];
            let foot = [
                face.0[0] + 0.04 * p.x / radius,
                GROUND,
                face.0[1] + 0.04 * p.y / radius,
            ];
            kit.fine.pane(&shop, foot, out, SHOP);
            for row in 0..4 {
                face.window(
                    kit,
                    HOMES_FROM + 1.0 + FLOOR * f64::from(row),
                    half.min(1.5),
                );
            }
        }
    }
    // Each front: where its bays stand along it.
    let west = GRID.wall([-87.4, -15.0], [-87.4, -58.0]);
    let north = GRID.wall([-79.0, -66.4], [-14.5, -66.4]);
    front(kit, west, &[4.0, 18.5, 33.0]);
    front(kit, north, &[10.0, 27.0, 44.0, 60.5]);
    for (a, c) in [
        ([-14.5, -66.4], [-14.5, -37.0]),
        ([-14.5, -37.0], [-62.4, -37.0]),
        ([-62.4, -37.0], [-62.4, -6.0]),
    ] {
        let wall = GRID.wall(a, c);
        let count = (wall.length() / 4.2).round();
        for k in 0..count as u32 {
            let along = wall.length() * (f64::from(k) + 0.5) / count;
            for row in 0..3 {
                let face = Face(wall.at(along, 0.0), wall.facing());
                face.window(kit, HOMES_FROM + 1.0 + FLOOR * f64::from(row), 1.5);
            }
        }
    }
}

/// A spot on a wall: its foot, and the bearing it faces.
struct Face([f64; 2], f64);

impl Face {
    /// A white sash window `width` m wide over the sill `y` m up.
    fn window(&self, kit: &mut Kit, y: f64, width: f64) {
        let pane = |s: &mut Shapes, out: f64, half: f64, y: [f64; 2], finish| {
            let p = dir(self.1) * out;
            let at = [self.0[0] + p.x, 0.0, self.0[1] + p.y];
            let sheet = [[-half, y[0]], [half, y[0]], [half, y[1]], [-half, y[1]]];
            s.pane(&sheet, at, self.1, finish);
        };
        let half = width / 2.0;
        pane(
            &mut kit.signature,
            0.03,
            half + 0.14,
            [y - 0.16, y + 1.74],
            WHITE,
        );
        pane(&mut kit.signature, 0.05, half, [y, y + 1.6], ROOMS);
        let p = dir(self.1) * 0.07;
        let at = [self.0[0] + p.x, y, self.0[1] + p.y];
        let bars = [[[0.0, 0.0], [0.0, 1.6]], [[-half, 0.8], [half, 0.8]]];
        kit.fine.strokes(at, self.1, &bars, 0.07, WHITE);
    }
}

/// A front of shops and homes: bays 6 m wide about the `bays` along it,
/// each under its own roof, and balconies between them.
fn front(kit: &mut Kit, wall: Wall, bays: &[f64]) {
    const WIDE: f64 = 6.2;
    const PROUD: f64 = 1.1;
    let out = wall.facing();
    for &along in bays {
        let b = &mut kit.body;
        let shell = rect(wall.at(along, PROUD - 2.5), [5.0, WIDE], out);
        b.extrude(&shell, 2.9, 15.3, PEACH, PEACH);
        let cap = rect(wall.at(along, PROUD - 2.5), [5.4, WIDE + 0.4], out);
        b.extrude(&cap, 15.1, 15.45, WHITE, WHITE);
        b.roof(
            wall.at(along, PROUD - 2.5),
            [WIDE + 1.3, 6.2],
            out + 90.0,
            [15.4, 17.0],
            true,
            [TILE, WHITE],
        );
        for row in 0..4 {
            for side in [-1.45, 1.45] {
                let face = Face(wall.at(along + side, PROUD), out);
                face.window(kit, HOMES_FROM + 1.0 + FLOOR * f64::from(row), 1.5);
            }
        }
    }
    // Between the bays, and past the last: loggias with white rails.
    let mut edges = vec![0.0];
    edges.extend(bays.iter().flat_map(|a| [a - WIDE / 2.0, a + WIDE / 2.0]));
    edges.push(wall.length());
    for gap in edges.chunks(2) {
        let [from, to] = [gap[0], gap[1]];
        let count = ((to - from) / 4.4).round();
        for k in 0..count as u32 {
            let along = from + (to - from) * (f64::from(k) + 0.5) / count;
            for row in 0..3 {
                let y = HOMES_FROM + FLOOR * f64::from(row) + 0.1;
                let s = &mut kit.signature;
                wall.pane(s, along, y, [2.9, 2.35], ROOMS);
                let rail = rect(wall.at(along, 0.55), [1.1, 3.3], out);
                kit.fine.extrude(&rail, y - 0.1, y + 0.05, WHITE, WHITE);
                let [x, z] = wall.at(along, 1.1);
                let mut lines = vec![[[-1.6, 0.95], [1.6, 0.95]], [[-1.6, 0.1], [1.6, 0.1]]];
                lines.extend(
                    (0..=8)
                        .map(|j| 0.4 * f64::from(j) - 1.6)
                        .map(|u| [[u, 0.1], [u, 0.95]]),
                );
                kit.fine.strokes([x, y, z], out, &lines, 0.09, WHITE);
            }
        }
    }
    let shops = (wall.length() / 6.0).round();
    for k in 0..shops as u32 {
        let along = wall.length() * (f64::from(k) + 0.5) / shops;
        wall.pane(&mut kit.fine, along, GROUND + 0.4, [4.6, 2.5], SHOP);
        let awning = rect(wall.at(along, 0.7), [1.4, 4.8], out);
        let cloth = if k % 4 == 1 { RED } else { CLOTH };
        kit.fine.slab(&awning, [1.9, 2.7], out + 180.0, 0.1, cloth);
    }
}
