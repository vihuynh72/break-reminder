//! The corner of De Anza and Stevens Creek Boulevards in Cupertino: the
//! cream hotel of nine floors with a tiled pavilion on its corner, the steel
//! ring before it, and behind them two stepped office towers joined by glass
//! bridges. The apartments beside them are in `city_center_homes`.
//!
//! All are measured from one point in the middle of the block.
//!
//! Sources: OpenStreetMap way 39199989 (© OpenStreetMap contributors, ODbL)
//! and the USGS 3DEP lidar of 2020 (public domain) for the outlines and
//! every height. Windows, colors and the ring are by eye from photographs
//! on Wikimedia Commons, for shape and color only; the hotel's name is left
//! off. The sides no photograph shows repeat their neighbours.

use super::kit::{inset, rect, Finish, Kit, Room, Shapes};
use super::office_walls::{glass, paint, Frame};
use super::{Landmark, Replace};

pub const HOTEL: Landmark = Landmark {
    name: "Cupertino City Center",
    at: (37.322_05, -122.030_35),
    replaces: &[Replace::Containing(37.321_5, -122.031_3)],
    bounds: [[-142.0, -3.0, -48.0], [-72.0, 36.0, 102.0]],
    build: hotel,
};

pub const TOWERS: Landmark = Landmark {
    name: "Cupertino City Center, towers",
    replaces: &[Replace::Containing(37.321_4, -122.030_95)],
    bounds: [[-66.0, -3.0, 14.0], [22.0, 43.0, 101.0]],
    build: towers,
    ..HOTEL
};

/// `u` runs east and `v` south.
const GRID: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 90.0,
};

const CREAM: Finish = Finish::Stucco(0xDDC9A2);
const TRIM: Finish = paint(0xE9DDC3);
const SHADE: Finish = paint(0x3A302A);
const TIMBER: Finish = paint(0x5E4436);
const AWNING: Finish = Finish::Paint(0x7A3A33, 0.9, 0.0);
const TILE: Finish = Finish::Tile(0x84523F);
const FLAT: Finish = Finish::Deck(1);
const ROOMS: Finish = glass(Room::Residence, 0x3B4A55, 2.75, 7.4);
const DINING: Finish = glass(Room::Dining, 0x20262A, 4.4, 5.4);
const STEEL: Finish = Finish::Paint(0xBFC4C8, 0.3, 0.5);

/// The hotel's tower, and the taller pavilion on its north end.
const U: [f64; 2] = [-94.0, -74.0];
const V: [f64; 2] = [22.0, 99.5];
const PAVILION: f64 = 40.0;
/// The first of the eight rows of rooms, and how far apart they are.
const ROW: f64 = 8.2;
const FLOOR: f64 = 2.75;

fn hotel(kit: &mut Kit) {
    let podium = [
        [-137.0, -10.0],
        [-106.0, -10.0],
        [-106.0, -4.0],
        [-92.0, -4.0],
        [-92.0, 10.0],
        [-80.0, 10.0],
        [-80.0, 22.0],
        [-94.0, 22.0],
        [-94.0, 27.5],
        [-137.0, 27.5],
    ];
    let hall = GRID.block([-126.0, -100.0], [-1.0, 21.0]);
    let back = GRID.block([-113.5, -94.0], [27.5, 99.5]);
    let tower = GRID.block(U, V);
    kit.solid(&podium);
    kit.solid(&back);
    kit.solid(&tower);
    let b = &mut kit.body;
    b.extrude(&podium, 0.0, 6.0, CREAM, FLAT);
    b.extrude(&inset(&podium, -0.25), 5.7, 6.3, TRIM, FLAT);
    b.extrude(&hall, 5.9, 8.0, CREAM, FLAT);
    b.extrude(&back, 0.0, 6.0, CREAM, FLAT);
    b.extrude(&tower, 0.0, 28.6, CREAM, FLAT);
    b.extrude(&inset(&tower, -0.35), 28.3, 29.3, TRIM, FLAT);
    b.extrude(&inset(&tower, -0.15), 25.9, 26.35, TRIM, TRIM);
    // The pavilion: an open loggia under a hipped roof of tile.
    let top = GRID.block(U, [V[0], PAVILION]);
    b.extrude(&inset(&top, 1.0), 29.2, 31.6, SHADE, SHADE);
    for u in [-93.4, -90.1, -86.8, -83.5, -80.2, -76.9, -74.6] {
        for v in [V[0] + 0.6, PAVILION - 0.6] {
            b.extrude(&rect([u, v], [0.8, 0.8], 0.0), 29.2, 31.7, CREAM, CREAM);
        }
    }
    for v in [25.4, 28.8, 32.2, 35.6] {
        for u in [U[0] + 0.6, U[1] - 0.6] {
            b.extrude(&rect([u, v], [0.8, 0.8], 0.0), 29.2, 31.7, CREAM, CREAM);
        }
    }
    b.extrude(&inset(&top, -0.2), 31.6, 32.1, TRIM, TRIM);
    let middle = [(U[0] + U[1]) / 2.0, (V[0] + PAVILION) / 2.0];
    b.roof(middle, [22.0, 20.0], 90.0, [32.0, 34.4], true, [TILE, TRIM]);
    rooms(kit);
    loggia(kit);
    wing(kit);
    ring(kit);
}

/// The tower's rows of windows. Round the pavilion every other pair has an
/// awning over it and a rail before it, as the whole top floor has awnings.
fn rooms(kit: &mut Kit) {
    let corners = [[U[0], V[0]], [U[1], V[0]], [U[1], V[1]], [U[0], V[1]]];
    for wall in GRID.walls(&corners) {
        let columns = (wall.length() / 3.4).round();
        for k in 0..columns as u32 {
            let along = wall.length() * (f64::from(k) + 0.5) / columns;
            let short = wall.length() < 30.0;
            for row in 0..8 {
                let y = ROW + FLOOR * f64::from(row);
                // The podium hides the lowest rows of the west side.
                wall.pane(&mut kit.signature, along, y, [1.25, 1.55], ROOMS);
                let [x, z] = wall.at(along, 0.09);
                let dressed = (short && k % 4 < 2) || row == 7;
                if dressed {
                    let line = [[[-0.75, 0.0], [0.75, 0.0]]];
                    let f = &mut kit.fine;
                    f.strokes([x, y + 1.6, z], wall.facing(), &line, 0.45, AWNING);
                    f.strokes([x, y + 0.2, z], wall.facing(), &line, 0.4, SHADE);
                }
            }
        }
    }
}

/// The restaurant's front on the plaza: glass in the shade of a tiled pent
/// roof on timber posts, along the north and the west of the podium.
fn loggia(kit: &mut Kit) {
    let north = GRID.wall([-137.0, -10.0], [-106.0, -10.0]);
    let west = GRID.wall([-137.0, 27.5], [-137.0, -10.0]);
    for wall in [north, west] {
        let half = wall.length() / 2.0;
        wall.pane(&mut kit.fine, half, 1.2, [wall.length() - 1.6, 2.6], DINING);
        let ends = [wall.at(-0.3, 0.0), wall.at(wall.length(), 0.0)];
        let edge = [wall.at(wall.length(), 3.2), wall.at(-0.3, 3.2)];
        let eave = [ends[0], ends[1], edge[0], edge[1]];
        kit.body
            .slab(&eave, [4.1, 5.3], wall.facing() + 180.0, 0.2, TILE);
        let posts = (wall.length() / 3.9).round();
        for k in 0..=posts as u32 {
            let p = wall.at(wall.length() * f64::from(k) / posts, 2.8);
            kit.fine
                .extrude(&rect(p, [0.35, 0.35], 0.0), 0.0, 4.2, TIMBER, TIMBER);
            kit.posts(&[p], 0.25);
        }
    }
}

/// Shop windows under awnings along the boulevard's side of the low wing.
fn wing(kit: &mut Kit) {
    let wall = GRID.wall([-113.5, 99.5], [-113.5, 27.5]);
    for k in 0..9 {
        let along = 4.0 + 8.0 * f64::from(k);
        wall.pane(&mut kit.fine, along, 2.2, [4.4, 2.3], DINING);
        let awning = rect(wall.at(along, 0.6), [1.2, 4.8], wall.facing());
        kit.fine
            .slab(&awning, [4.5, 5.2], wall.facing() + 180.0, 0.1, AWNING);
    }
}

/// The polished steel ring that stands on one point of itself on the plaza,
/// bent a little so that it catches the light on one side at a time.
fn ring(kit: &mut Kit) {
    const FOOT: [f64; 2] = [-114.0, -38.0];
    const RADIUS: f64 = 4.1;
    const PIECES: usize = 20;
    let at = |k: usize| {
        let a = std::f64::consts::TAU * k as f64 / PIECES as f64;
        let across = RADIUS * a.sin();
        // Bent along its upright axis, like a hoop pressed at the sides.
        let out = 0.9 * (2.0 * a).cos();
        [
            FOOT[0] + 0.75 * across + 0.66 * out,
            1.0 + RADIUS - RADIUS * a.cos(),
            FOOT[1] - 0.66 * across + 0.75 * out,
        ]
    };
    for k in 0..PIECES {
        kit.signature.bar(at(k), at(k + 1), 0.55, STEEL);
    }
    kit.posts(&[FOOT], 0.6);
}

/// The two office towers: bands of pale precast and dark ribbons of glass,
/// stepped down toward the boulevards' corner, with two glass bridges across
/// the gap there and the plant's round screens on their roofs.
fn towers(kit: &mut Kit) {
    const PALE: Finish = paint(0xCFC8BC);
    const GRAY: Finish = paint(0xA9A39A);
    const RIBBON: Finish = glass(Room::Office, 0x1E2A33, 4.3, 5.0);
    const BRIDGE: Finish = glass(Room::Lobby, 0x3E7F92, 4.3, 4.3);
    // Each tier of a tower: how high it goes and its plan.
    let east: [(u32, &[[f64; 2]]); 3] = [
        (
            5,
            &[
                [-46.0, 16.5],
                [18.5, 16.5],
                [18.5, 80.0],
                [8.0, 80.0],
                [-5.5, 66.0],
                [-5.5, 53.0],
                [-18.0, 40.5],
                [-32.0, 40.5],
            ],
        ),
        (
            7,
            &[
                [-34.0, 16.5],
                [18.5, 16.5],
                [18.5, 72.0],
                [4.0, 72.0],
                [-5.5, 62.0],
                [-5.5, 53.0],
                [-18.0, 40.5],
                [-26.0, 40.5],
            ],
        ),
        (
            8,
            &[
                [-26.0, 16.5],
                [18.5, 16.5],
                [18.5, 64.0],
                [-3.0, 64.0],
                [-5.5, 53.0],
                [-18.0, 40.5],
            ],
        ),
    ];
    let west: [(u32, &[[f64; 2]]); 3] = [
        (
            5,
            &[
                [-63.5, 34.0],
                [-54.0, 34.0],
                [-39.0, 48.0],
                [-39.0, 61.0],
                [-26.0, 74.5],
                [-13.0, 74.5],
                [1.0, 88.0],
                [1.0, 99.0],
                [-63.5, 99.0],
            ],
        ),
        (
            7,
            &[
                [-63.5, 44.0],
                [-50.0, 44.0],
                [-39.0, 54.0],
                [-39.0, 61.0],
                [-26.0, 74.5],
                [-15.0, 74.5],
                [-9.0, 82.0],
                [-9.0, 99.0],
                [-63.5, 99.0],
            ],
        ),
        (
            8,
            &[
                [-63.5, 51.0],
                [-46.0, 51.0],
                [-39.0, 61.0],
                [-26.0, 74.5],
                [-17.0, 82.0],
                [-17.0, 99.0],
                [-63.5, 99.0],
            ],
        ),
    ];
    kit.solid(east[0].1);
    kit.solid(west[0].1);
    let b = &mut kit.body;
    for (tiers, wall) in [(&east, PALE), (&west, GRAY)] {
        let mut from = 0;
        for &(to, plan) in tiers {
            tier(b, plan, [from, to], [wall, RIBBON]);
            from = to;
        }
    }
    for (center, radius, top) in [
        ([-1.0, 38.0], 11.0, 39.2),
        ([-39.0, 79.0], 11.5, 39.2),
        ([12.0, 24.0], 6.0, 41.0),
        ([-56.0, 92.0], 6.5, 41.0),
    ] {
        b.cylinder(center, radius, 35.0, top, PALE, FLAT);
    }
    for y in [9.6, 22.5] {
        let bridge = [[-41.5, 32.0], [-37.5, 35.5], [-47.0, 46.5], [-51.0, 43.0]];
        b.extrude(&bridge, y, y + 3.6, BRIDGE, FLAT);
        b.extrude(&bridge, y - 0.4, y + 0.05, PALE, PALE);
    }
}

/// Floors `from` to `to` of a tower: a pale band at the foot of each and
/// one over the last, glass between.
fn tier(b: &mut Shapes, plan: &[[f64; 2]], [from, to]: [u32; 2], [wall, glass]: [Finish; 2]) {
    let level = |k: u32| {
        if k == 0 {
            0.0
        } else {
            0.7 + 4.3 * f64::from(k)
        }
    };
    let core = inset(plan, 0.35);
    b.extrude(&core, level(from), level(to) + 0.2, glass, FLAT);
    for k in from..=to {
        let y = level(k);
        let deep = if k == 0 {
            1.4
        } else if k == to {
            1.2
        } else {
            1.9
        };
        b.extrude(plan, y, y + deep, wall, FLAT);
    }
}
