//! The boat-shaped office beside Interstate 280 in Cupertino: six floors
//! of blue-grey glass bowed out on both sides to a blunt end at either
//! tip, ruled across in silver at every floor, with a smaller silver boat
//! set back on its roof.
//!
//! Sources: both outlines and every height are measured in the USGS 3DEP
//! point cloud of Santa Clara County (2020, public domain); the glass is
//! by eye from a photograph taken on the freeway, on Wikimedia Commons.

use super::kit::{Finish, Kit, Room};
use super::office_walls::{Frame, ROOF};
use super::{Landmark, Replace};

pub const LENS_OFFICE: Landmark = Landmark {
    name: "Stevens Creek Glass Office",
    at: (37.32423, -122.00348),
    replaces: &[Replace::Containing(37.32423, -122.00348)],
    bounds: [[-48.0, -1.5, -40.0], [47.0, 32.5, 40.0]],
    build,
};

/// The bearing it runs on, from bow to stern. Its point is its middle.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 129.0,
};
const FLOOR: f64 = 4.5;
const TOP: f64 = 27.3;

/// The outline, m along it and across: the side by the freeway from bow
/// to stern, then back along the other.
const HULL: [[f64; 2]; 39] = [
    [-54.0, -2.5],
    [-50.0, -5.6],
    [-44.0, -8.7],
    [-38.0, -10.8],
    [-32.0, -12.4],
    [-26.0, -13.7],
    [-20.0, -14.8],
    [-14.0, -15.4],
    [-8.0, -15.9],
    [-2.0, -16.2],
    [4.0, -16.3],
    [10.0, -16.2],
    [16.0, -16.0],
    [22.0, -15.6],
    [28.0, -14.9],
    [34.0, -13.7],
    [40.0, -12.4],
    [46.0, -10.4],
    [52.0, -7.6],
    [55.2, -4.5],
    [55.2, 3.0],
    [52.0, 5.2],
    [46.0, 8.0],
    [40.0, 10.2],
    [34.0, 11.8],
    [28.0, 13.1],
    [21.9, 14.3],
    [21.9, 18.3],
    [16.0, 19.0],
    [10.0, 19.8],
    [4.0, 20.1],
    [-2.0, 20.0],
    [-10.0, 19.4],
    [-20.0, 17.8],
    [-26.0, 16.0],
    [-32.0, 14.2],
    [-38.0, 12.3],
    [-46.0, 9.0],
    [-54.0, 4.3],
];
const UPPER: [[f64; 2]; 22] = [
    [-41.0, -1.0],
    [-38.0, -4.6],
    [-32.0, -8.7],
    [-26.0, -10.8],
    [-17.0, -12.8],
    [-8.0, -14.2],
    [1.0, -14.6],
    [10.0, -14.1],
    [19.0, -12.6],
    [28.0, -10.1],
    [34.0, -6.9],
    [37.0, -2.5],
    [37.0, 2.0],
    [34.0, 5.5],
    [28.0, 9.5],
    [19.0, 12.7],
    [10.0, 14.2],
    [-2.0, 15.1],
    [-14.0, 14.1],
    [-26.0, 12.0],
    [-35.0, 8.6],
    [-41.0, 2.8],
];

const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x5A7484,
    floor: FLOOR as f32,
    ground: FLOOR as f32,
};
const SILVER: Finish = Finish::Paint(0xB4BCC1, 0.5, 0.2);
const DECK: Finish = Finish::Paint(0xC9CCCB, 0.8, 0.0);

fn build(kit: &mut Kit) {
    let hull = AXES.plan(&HULL);
    kit.body.extrude(&hull, 0.0, TOP, GLASS, ROOF);
    kit.solid(&hull);
    let upper = AXES.plan(&UPPER);
    kit.body.extrude(&upper, TOP - 0.1, 31.3, SILVER, ROOF);
    let floors: Vec<f64> = (1..=5).map(|k| FLOOR * f64::from(k)).collect();
    for wall in AXES.walls(&HULL) {
        let s = &mut kit.signature;
        wall.lines(s, &floors, 0.45, SILVER);
        wall.lines(s, &[TOP - 0.55], 1.1, SILVER);
        let bays = (wall.length() / 1.6).round().max(1.0) as usize;
        wall.uprights(&mut kit.fine, bays, [0.1, TOP - 0.2], 0.1, SILVER);
    }
    for wall in AXES.walls(&UPPER) {
        // The shadow line under its eaves.
        wall.lines(&mut kit.signature, &[29.2], 0.35, GLASS);
    }
    // The porch over the door toward the freeway.
    let porch = AXES.block([-12.2, -2.7], [-19.3, -15.0]);
    kit.body.extrude(&porch, 3.6, 4.1, DECK, DECK);
    let posts = [-11.6, -3.3].map(|u| AXES.at(u, -18.8));
    kit.body.columns(&posts, 0.4, 0.0, 3.7, DECK);
    kit.posts(&posts, 0.3);
}
