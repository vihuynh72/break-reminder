//! The fuel tanks beside Interstate 880 north of Brokaw Road: twenty white
//! drums, 10 to 15 m tall, close together behind the offices.
//!
//! Sources: each tank's place and width are the outlines the map has of
//! it (Santa Clara County); the height of its wall and of the crown of its
//! roof are measured in the USGS 3DEP point cloud of Santa Clara County
//! (2020, public domain). The color and the stairs are by eye.

use super::kit::{circle, dir, Finish, Kit};
use super::theme_park::{paint, stick};
use super::{Landmark, Replace};
use bevy::math::DVec3;

pub const TANK_FARM: Landmark = Landmark {
    name: "Fuel Tank Farm",
    at: (37.3905, -121.9118),
    replaces: &[
        Replace::Containing(37.391395, -121.912118),
        Replace::Containing(37.391252, -121.912382),
        Replace::Containing(37.391177, -121.911969),
        Replace::Containing(37.391077, -121.912589),
        Replace::Containing(37.391067, -121.912266),
        Replace::Containing(37.390946, -121.911825),
        Replace::Containing(37.390877, -121.912480),
        Replace::Containing(37.390840, -121.912768),
        Replace::Containing(37.390820, -121.912145),
        Replace::Containing(37.390632, -121.912380),
        Replace::Containing(37.390631, -121.912691),
        Replace::Containing(37.390549, -121.911979),
        Replace::Containing(37.390441, -121.912214),
        Replace::Containing(37.390250, -121.912150),
        Replace::Containing(37.390133, -121.912075),
        Replace::Containing(37.390131, -121.911382),
        Replace::Containing(37.390124, -121.912298),
        Replace::Containing(37.389959, -121.911760),
        Replace::Containing(37.389908, -121.912173),
        Replace::Containing(37.389800, -121.911175),
    ],
    bounds: [[-100.0, -1.5, -114.0], [72.0, 17.0, 94.0]],
    build,
};

const WHITE: Finish = Finish::Paint(0xE4E5E0, 0.6, 0.0);

/// The middle of each tank, its radius, and the heights of its wall and of
/// the crown of its roof.
const TANKS: [[f64; 5]; 20] = [
    [-28.1, -99.5, 10.3, 10.6, 15.3],
    [-51.5, -83.7, 7.1, 11.2, 12.5],
    [-15.0, -75.3, 9.1, 10.8, 15.2],
    [-69.7, -64.2, 6.4, 10.8, 14.9],
    [-41.2, -63.1, 6.6, 9.8, 12.6],
    [-2.2, -49.6, 9.3, 11.0, 15.2],
    [-60.1, -41.9, 7.2, 10.8, 15.0],
    [-85.6, -37.8, 10.5, 9.8, 14.7],
    [-30.5, -35.6, 9.4, 10.8, 15.1],
    [-51.2, -14.7, 12.7, 11.0, 15.2],
    [-78.7, -14.6, 8.1, 10.4, 14.8],
    [-15.8, -5.4, 9.2, 10.5, 15.1],
    [-36.6, 6.6, 7.6, 10.8, 15.0],
    [-30.9, 27.8, 4.9, 7.1, 10.9],
    [-24.3, 40.8, 4.2, 8.1, 10.0],
    [37.0, 41.0, 12.2, 10.0, 13.0],
    [-44.1, 41.8, 9.9, 10.6, 15.0],
    [3.5, 60.2, 13.8, 10.8, 15.3],
    [-33.0, 65.9, 11.0, 10.2, 15.1],
    [55.3, 77.9, 12.8, 10.0, 15.4],
];

fn build(kit: &mut Kit) {
    for (k, [x, z, radius, wall, crown]) in TANKS.into_iter().enumerate() {
        let shape = [
            [radius, 0.0],
            [radius, wall],
            [radius * 0.55, wall + (crown - wall) * 0.72],
            [0.0, crown],
        ];
        kit.body.turned([x, z], &shape, 20, 0.0, WHITE);
        kit.solid(&circle([x, z], radius, 12));
        // The stair that winds up its side, from a side of its own.
        let steps = 6;
        let at = |j: usize| {
            let share = j as f64 / steps as f64;
            let turn = 137.0 * k as f64 + share * 900.0 / radius;
            let p = dir(turn) * (radius + 0.4);
            DVec3::new(x + p.x, wall * share, z + p.y)
        };
        for j in 0..steps {
            stick(&mut kit.fine, at(j), at(j + 1), 0.5, paint(0x9EA3A3));
        }
    }
}
