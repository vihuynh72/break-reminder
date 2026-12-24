//! The big rides of the theme park beside the Bayshore Freeway in Santa
//! Clara, as they stand over the trees: a needle of an observation tower,
//! 61 m tall, blue, with a round cabin that climbs it; a dark red drop
//! tower of 71 m; the white lattice arch of a giant swing, 53 m; a tan
//! wooden coaster 34 m tall with a covered crest and a brown one of 27 m;
//! and three of steel, red, orange and dark.
//!
//! Sources: the coasters' center lines and the outlines of the towers and
//! stations are OpenStreetMap's (© OpenStreetMap contributors, ODbL); the
//! red one's line, every height and every slope are read off the USGS 3DEP
//! point cloud of Santa Clara County (2020, public domain). Colors, the
//! covered stretches and how the frames are built are by eye from
//! photographs on Wikimedia Commons, for shape and color only. The timber
//! is far sparser than it is, and names, signs and small rides are left
//! out.

use super::kit::{Finish, Kit, Shapes};
use super::{Landmark, Replace};
use crate::world::facade::{tag, Pattern, Surface};
use bevy::math::{DVec3, Vec2};
use bevy::prelude::Color;

pub const TOWERS: Landmark = Landmark {
    name: "Theme Park",
    at: PARK,
    replaces: &[],
    bounds: [[-249.0, -1.5, -97.0], [-185.0, 63.0, 91.0]],
    build: towers,
};

pub const TAN_COASTER: Landmark = Landmark {
    name: "Theme Park, tan coaster",
    at: PARK,
    replaces: &[Replace::Containing(37.396654, -121.975096)],
    bounds: [[-272.0, -1.5, -112.0], [-163.0, 40.0, 85.0]],
    build: tan_coaster,
};

pub const RED_COASTER: Landmark = Landmark {
    name: "Theme Park, red coaster",
    at: PARK,
    replaces: &[],
    bounds: [[-36.0, -1.5, -272.0], [146.0, 38.0, -138.0]],
    build: red_coaster,
};

pub const ORANGE_COASTER: Landmark = Landmark {
    name: "Theme Park, orange coaster",
    at: PARK,
    replaces: &[],
    bounds: [[-134.0, -1.5, 110.0], [-74.0, 36.0, 196.0]],
    build: orange_coaster,
};

pub const BROWN_COASTER: Landmark = Landmark {
    name: "Theme Park, brown coaster",
    at: SOUTH,
    replaces: &[],
    bounds: [[-88.0, -1.5, -15.0], [130.0, 32.0, 123.0]],
    build: brown_coaster,
};

pub const DARK_COASTER: Landmark = Landmark {
    name: "Theme Park, dark coaster",
    at: SOUTH,
    replaces: &[],
    bounds: [[-220.0, -1.5, -138.0], [-58.0, 33.0, 93.0]],
    build: dark_coaster,
};

pub const DROP_TOWER: Landmark = Landmark {
    name: "Theme Park, drop tower",
    at: SOUTH,
    replaces: &[],
    bounds: [[66.0, -1.5, 22.0], [81.0, 72.0, 40.0]],
    build: drop_tower,
};

/// The points the rides are measured from: the park's middle, and 300 m
/// south of it, a tile of the map apart.
const PARK: (f64, f64) = (37.3965, -121.9725);
const SOUTH: (f64, f64) = (37.3938, -121.9725);

const WHITE: Finish = Finish::Paint(0xE3E5E4, 0.6, 0.0);
const TAN: Finish = Finish::Paint(0xAC9260, 0.8, 0.0);
const GRAY: Finish = Finish::Paint(0x8E9190, 0.8, 0.0);
const DARK: Finish = Finish::Paint(0x26282C, 0.6, 0.0);
const RED: Finish = Finish::Paint(0x701D28, 0.5, 0.0);

// The coasters' tracks: x, height and z of each corner in a row, m.

/// From the foot of the lift, up to the covered crest.
const TAN_TRACK: &[f64] = &[
    -222.0, 12.5, -27.8, -243.6, 32.6, -67.8, -245.5, 33.6, -71.3, -247.9, 33.7, -75.7, -250.9,
    31.7, -80.9, -253.2, 28.2, -85.3, -254.9, 23.9, -90.0, -255.2, 19.0, -95.0, -254.6, 16.2,
    -97.9, -252.7, 13.7, -101.3, -249.7, 11.9, -103.8, -246.0, 10.5, -105.4, -242.1, 9.8, -106.1,
    -237.2, 9.2, -105.9, -232.3, 9.3, -104.7, -228.7, 9.6, -103.0, -222.6, 9.4, -98.0, -219.8, 8.8,
    -93.9, -218.1, 7.8, -90.3, -217.1, 6.5, -86.4, -216.9, 5.1, -81.4, -218.7, 3.5, -71.6, -220.4,
    3.2, -65.9, -223.9, 4.0, -52.4, -224.6, 4.5, -45.4, -224.0, 5.0, -39.5, -221.6, 5.5, -32.9,
    -214.9, 5.9, -20.6, -205.8, 3.4, -4.0, -202.5, 3.6, 2.2, -198.8, 5.2, 9.3, -194.1, 9.2, 18.1,
    -189.9, 14.2, 26.1, -188.9, 16.8, 30.9, -189.9, 18.4, 34.7, -192.0, 19.2, 38.0, -195.2, 19.4,
    40.3, -199.0, 19.4, 41.4, -201.9, 19.2, 41.2, -206.5, 18.5, 39.4, -217.2, 13.8, 34.0, -224.0,
    11.4, 32.3, -231.9, 11.6, 32.7, -239.3, 12.2, 35.6, -245.8, 12.3, 40.1, -255.6, 10.7, 47.0,
    -259.9, 9.3, 51.2, -262.6, 8.6, 55.4, -264.5, 8.8, 61.1, -264.8, 9.9, 66.0, -263.7, 11.8, 70.8,
    -260.2, 14.3, 75.5, -256.7, 16.0, 77.3, -253.7, 17.0, 77.6, -249.9, 17.5, 76.8, -246.6, 17.6,
    74.7, -243.7, 16.8, 69.6, -240.8, 13.4, 55.9, -237.1, 12.2, 50.1, -233.9, 11.7, 47.8, -230.2,
    11.1, 46.2, -216.8, 7.1, 42.5, -212.3, 5.0, 40.3, -209.4, 3.9, 37.6, -206.2, 4.0, 32.6, -202.5,
    7.2, 21.2, -198.1, 7.9, 6.8, -194.8, 7.4, -2.6, -191.6, 7.5, -7.6, -187.7, 8.8, -10.6, -175.6,
    12.6, -15.2, -173.3, 13.1, -17.0, -171.5, 13.4, -19.5, -170.6, 13.3, -22.2, -170.6, 12.6,
    -26.2, -172.2, 11.5, -29.7, -175.1, 10.2, -32.4, -180.6, 8.0, -34.3, -185.5, 6.7, -33.8,
    -190.9, 6.9, -31.3, -194.9, 7.3, -26.9, -196.6, 7.5, -23.3, -197.6, 7.8, -18.5, -197.7, 7.9,
    -5.5, -198.4, 7.7, -0.6, -203.8, 4.3, 16.6, -205.4, 3.8, 19.0, -208.4, 3.2, 21.6, -212.7, 3.0,
    24.1, -216.6, 3.1, 25.1, -228.5, 6.3, 24.8, -235.1, 8.7, 22.7, -245.0, 11.1, 16.0, -247.9,
    11.4, 15.4, -250.8, 11.4, 15.7, -255.0, 11.3, 18.1, -257.5, 11.2, 22.3, -257.8, 11.1, 27.2,
    -256.0, 11.0, 31.8, -252.3, 10.9, 34.9, -246.5, 10.4, 35.5, -242.7, 9.7, 34.2, -233.4, 7.5,
    28.6, -227.5, 6.8, 27.8, -220.8, 8.4, 29.6, -208.3, 16.7, 35.9, -202.9, 18.4, 38.5, -200.0,
    18.8, 39.1, -197.1, 19.0, 38.7, -194.5, 19.0, 37.4, -192.4, 18.5, 35.2, -191.2, 17.7, 32.6,
    -191.0, 15.7, 28.7, -192.5, 13.4, 25.1, -195.5, 10.9, 22.6, -201.0, 8.9, 20.3, -221.5, 8.5,
    12.4, -224.0, 8.4, 10.7, -225.7, 8.4, 8.4, -227.3, 8.3, 1.6, -230.7, 7.7, -28.2, -229.5, 7.5,
    -31.7, -223.6, 7.2, -35.4, -219.9, 7.1, -36.2, -218.1, 7.0, -35.6, -216.0, 6.9, -33.6, -202.1,
    5.3, -8.2, -201.2, 4.7, -2.4, -203.9, 4.0, 7.2, -205.6, 3.8, 10.7, -208.0, 3.6, 12.2, -209.9,
    3.6, 12.5, -213.4, 3.5, 11.1, -214.8, 3.5, 8.6, -214.6, 3.4, 5.8, -209.9, 3.6, -0.5, -209.6,
    3.8, -4.2, -212.7, 4.5, -10.5, -221.4, 11.6, -26.7, -222.0, 12.5, -27.8,
];
/// From the foot of the lift.
const BROWN_TRACK: &[f64] = &[
    68.3, 4.3, 89.5, 49.5, 10.1, 84.8, 14.5, 24.7, 76.1, 3.8, 26.7, 73.5, -4.9, 24.9, 71.3, -9.7,
    22.6, 70.1, -18.3, 16.9, 67.3, -25.6, 11.1, 64.0, -28.9, 8.8, 61.9, -34.4, 6.1, 57.5, -38.1,
    5.3, 54.1, -44.5, 6.7, 47.8, -51.0, 11.3, 41.5, -59.5, 20.4, 33.2, -63.8, 23.3, 29.0, -66.7,
    24.2, 26.2, -75.7, 24.3, 16.8, -78.7, 24.2, 11.7, -79.8, 24.0, 4.9, -77.9, 23.7, -1.7, -74.0,
    23.5, -6.2, -68.7, 23.3, -8.7, -61.8, 23.1, -8.6, -56.4, 22.9, -6.1, -48.4, 22.4, 2.8, -42.6,
    20.4, 9.6, -29.7, 8.7, 24.9, -27.1, 7.3, 28.0, -23.2, 6.4, 32.5, -20.6, 6.4, 35.6, -13.5, 8.2,
    44.0, 0.4, 12.8, 59.7, 8.2, 13.8, 65.9, 17.1, 13.1, 70.5, 26.5, 11.6, 73.8, 37.1, 9.1, 76.5,
    50.8, 7.2, 79.8, 61.4, 8.5, 82.5, 68.3, 10.4, 83.9, 74.2, 12.6, 83.7, 79.5, 14.3, 81.2, 83.4,
    15.8, 76.7, 85.6, 16.9, 70.2, 85.1, 16.6, 65.3, 82.4, 15.8, 60.0, 78.0, 14.4, 56.2, 72.3, 12.9,
    54.3, 65.4, 10.7, 54.9, 49.2, 5.4, 59.7, 40.5, 4.2, 62.3, 34.8, 4.5, 64.0, 19.3, 6.5, 68.0,
    10.4, 7.8, 68.8, 3.4, 8.2, 68.7, -4.6, 8.4, 67.8, -12.4, 8.4, 66.0, -21.7, 7.7, 62.5, -28.0,
    6.8, 59.4, -34.4, 5.5, 54.6, -39.3, 5.3, 49.7, -45.7, 6.2, 43.3, -54.2, 9.9, 34.8, -62.6, 11.8,
    26.3, -73.9, 12.0, 14.9, -76.5, 11.9, 10.8, -77.6, 11.9, 6.9, -77.4, 11.7, 3.0, -76.0, 11.6,
    -0.7, -71.9, 11.3, -4.9, -67.3, 11.0, -6.6, -61.4, 10.7, -6.1, -57.2, 10.5, -3.6, -48.6, 9.8,
    6.2, -34.6, 3.9, 23.1, -19.9, 6.7, 40.8, -10.4, 4.6, 52.4, -5.1, 4.1, 58.4, 0.7, 3.7, 63.9,
    7.2, 3.7, 68.5, 13.3, 4.1, 71.9, 22.6, 4.8, 75.7, 32.3, 6.5, 78.1, 44.9, 7.4, 81.1, 79.9, 7.0,
    89.6, 116.7, 5.5, 98.8, 120.2, 5.3, 100.7, 122.6, 5.2, 103.8, 123.4, 5.0, 107.6, 122.6, 4.9,
    111.5, 120.3, 4.7, 114.6, 117.8, 4.6, 116.1, 113.9, 4.5, 116.5, 111.1, 4.4, 115.8, 83.2, 3.9,
    94.7, 77.8, 3.8, 92.1, 69.8, 3.8, 89.8, 68.3, 4.3, 89.5,
];
/// From the foot of the lift, back and forth over itself.
const ORANGE_TRACK: &[f64] = &[
    -93.4, 3.9, 179.6, -96.4, 3.0, 170.4, -98.6, 3.4, 163.7, -100.8, 9.1, 157.1, -103.4, 17.9,
    149.5, -106.1, 25.9, 142.0, -108.8, 31.1, 134.4, -109.4, 31.1, 132.5, -111.1, 29.9, 127.8,
    -112.4, 28.3, 124.1, -113.6, 27.5, 122.5, -115.4, 27.4, 121.8, -116.3, 27.6, 121.8, -119.0,
    28.6, 123.0, -120.1, 29.2, 124.6, -120.4, 29.5, 127.5, -119.4, 29.3, 130.3, -118.6, 28.0,
    132.1, -117.4, 23.5, 134.8, -115.2, 12.4, 139.3, -113.9, 7.2, 142.0, -113.1, 4.6, 143.8,
    -111.8, 3.1, 146.6, -110.2, 2.8, 150.2, -107.0, 4.3, 157.5, -104.5, 9.2, 163.0, -101.7, 17.6,
    169.4, -100.9, 19.1, 171.3, -98.1, 20.7, 177.7, -95.0, 20.4, 182.0, -97.5, 19.9, 179.7, -98.8,
    18.7, 178.2, -101.6, 13.9, 175.3, -105.7, 5.2, 171.0, -107.0, 3.6, 169.5, -108.9, 3.2, 167.1,
    -109.9, 3.5, 165.4, -110.2, 4.1, 164.5, -110.8, 7.0, 161.5, -110.7, 9.9, 158.6, -110.1, 11.9,
    155.6, -108.4, 14.0, 150.9, -105.3, 13.0, 145.9, -103.3, 11.5, 143.6, -101.7, 8.8, 141.1,
    -101.3, 7.0, 139.1, -101.4, 5.7, 137.2, -101.9, 5.0, 135.3, -104.2, 3.7, 132.0, -107.3, 3.0,
    129.6, -111.1, 3.0, 128.3, -120.0, 3.0, 127.0, -122.8, 3.9, 125.9, -125.1, 6.1, 124.1, -126.4,
    8.4, 121.5, -126.4, 9.9, 119.6, -124.8, 11.4, 117.2, -122.0, 12.9, 116.3, -119.3, 14.1, 117.2,
    -117.4, 14.2, 119.5, -117.0, 14.1, 121.4, -117.3, 14.1, 123.3, -118.1, 14.0, 125.1, -122.9,
    13.8, 131.5, -123.2, 13.7, 134.4, -122.1, 13.6, 137.1, -119.8, 13.5, 138.9, -114.5, 13.0,
    141.6, -101.1, 3.3, 148.4, -98.4, 2.1, 149.7, -94.2, 2.3, 152.4, -91.7, 2.5, 155.5, -90.9, 3.3,
    157.3, -90.4, 5.4, 160.2, -90.8, 6.8, 162.1, -92.2, 8.7, 164.7, -94.9, 9.6, 169.0, -96.0, 9.2,
    170.7, -97.6, 7.6, 173.2, -99.0, 6.5, 174.5, -100.8, 5.5, 175.4, -103.8, 3.9, 175.7, -107.5,
    2.1, 174.5, -111.5, 2.4, 171.6, -114.4, 3.2, 167.6, -115.0, 4.4, 164.6, -114.9, 5.8, 161.7,
    -112.5, 8.7, 155.1, -109.2, 6.4, 146.7, -108.4, 5.1, 143.9, -108.2, 3.8, 140.9, -109.0, 2.3,
    137.0, -111.3, 2.9, 132.6, -114.5, 3.6, 130.2, -116.4, 3.9, 129.7, -118.3, 4.3, 129.7, -121.9,
    4.8, 131.3, -124.1, 4.2, 134.6, -124.4, 3.7, 137.5, -122.9, 2.9, 141.2, -120.8, 2.6, 143.2,
    -108.0, 3.9, 151.1, -97.9, 2.6, 157.5, -87.8, 2.5, 164.0, -86.4, 2.5, 166.6, -81.3, 2.8, 181.7,
    -80.9, 2.9, 183.7, -81.1, 3.0, 185.6, -82.2, 3.1, 187.2, -83.8, 3.2, 188.2, -85.7, 3.3, 188.6,
    -88.6, 3.5, 188.1, -90.8, 3.6, 186.1, -92.9, 3.9, 180.9, -93.4, 3.9, 179.6,
];
/// From the foot of the first lift, through two loops, up the second lift
/// and through a double corkscrew.
const DARK_TRACK: &[f64] = &[
    -155.0, 6.5, -90.4, -168.4, 16.0, -103.0, -178.5, 26.1, -112.6, -182.2, 27.8, -116.1, -184.4,
    27.9, -118.1, -190.9, 25.4, -124.3, -196.7, 25.2, -129.8, -199.1, 25.2, -131.5, -201.9, 25.2,
    -132.4, -205.9, 25.1, -132.2, -208.6, 25.1, -131.1, -210.6, 25.1, -129.0, -212.1, 25.0, -125.4,
    -212.3, 24.8, -121.5, -209.9, 24.3, -115.0, -206.8, 23.5, -109.9, -203.6, 21.2, -104.8, -201.4,
    19.0, -101.4, -196.6, 10.2, -93.8, -193.9, 6.7, -89.6, -191.2, 4.7, -85.4, -186.9, 3.6, -78.6,
    -181.7, 3.6, -71.4, -180.4, 3.9, -68.7, -179.4, 4.9, -66.4, -178.6, 6.4, -64.6, -178.2, 8.4,
    -63.5, -178.2, 10.7, -63.1, -179.1, 15.7, -64.4, -180.6, 20.0, -66.9, -182.2, 22.5, -69.5,
    -183.0, 22.8, -70.7, -183.8, 22.5, -72.0, -185.4, 20.0, -74.6, -186.9, 15.7, -77.1, -187.8,
    10.7, -78.3, -187.8, 8.4, -78.0, -187.4, 6.4, -76.9, -186.6, 4.9, -75.1, -185.6, 3.9, -72.7,
    -184.3, 3.6, -70.0, -163.2, 3.8, -38.9, -161.0, 4.8, -34.6, -160.3, 6.1, -33.0, -159.9, 7.6,
    -32.0, -159.9, 9.5, -31.7, -160.2, 11.5, -32.0, -160.8, 13.5, -32.8, -162.2, 16.9, -34.9,
    -163.8, 18.9, -37.2, -164.5, 19.2, -38.2, -166.0, 18.2, -40.4, -167.5, 15.4, -42.7, -168.8,
    11.5, -44.4, -169.1, 9.5, -44.7, -169.1, 7.7, -44.4, -168.7, 6.1, -43.5, -168.0, 4.8, -41.9,
    -165.8, 3.8, -37.5, -158.1, 3.8, -31.0, -130.7, 4.3, 15.5, -125.1, 6.4, 25.0, -115.0, 13.1,
    42.2, -109.4, 15.4, 51.7, -106.9, 15.9, 56.1, -98.8, 15.6, 69.9, -91.3, 15.2, 80.5, -87.0,
    14.9, 84.5, -84.3, 14.8, 85.9, -81.4, 14.6, 86.6, -77.5, 14.5, 86.8, -73.6, 14.3, 86.1, -68.5,
    14.0, 83.1, -66.5, 13.8, 80.9, -65.2, 13.7, 78.2, -64.6, 13.5, 75.4, -64.8, 13.1, 71.4, -66.3,
    12.5, 67.8, -68.9, 11.3, 64.8, -73.8, 8.9, 61.4, -82.6, 5.3, 56.7, -85.2, 5.9, 55.2, -89.6,
    9.7, 52.9, -91.4, 10.2, 51.9, -93.1, 9.2, 50.9, -96.3, 5.2, 48.5, -97.0, 4.5, 47.8, -98.1, 4.0,
    46.2, -99.4, 4.8, 43.5, -99.8, 6.3, 40.6, -99.4, 7.5, 38.7, -98.1, 9.0, 36.1, -97.0, 9.2, 34.4,
    -95.3, 8.3, 31.9, -94.2, 6.9, 29.2, -94.0, 5.9, 27.3, -94.4, 4.8, 25.4, -95.4, 3.7, 23.7,
    -98.2, 2.9, 20.9, -100.4, 3.3, 18.9, -102.3, 4.1, 16.7, -103.0, 5.0, 14.9, -103.1, 6.0, 13.0,
    -101.5, 7.6, 9.4, -99.4, 8.3, 6.0, -97.5, 6.7, 2.5, -97.2, 5.1, -0.4, -99.0, 3.1, -3.7, -100.4,
    2.5, -5.1, -102.6, 2.5, -7.2, -105.3, 3.2, -10.1, -106.9, 3.7, -12.6, -108.0, 4.3, -15.4,
    -108.7, 5.3, -19.3, -108.5, 6.5, -24.2, -106.7, 7.7, -28.8, -104.2, 8.4, -31.8, -100.8, 8.4,
    -33.8, -96.9, 8.3, -34.6, -92.0, 8.2, -33.9, -87.9, 8.1, -31.3, -85.7, 7.9, -28.1, -84.8, 7.7,
    -24.2, -85.5, 7.4, -20.4, -87.6, 7.1, -17.0, -91.3, 6.8, -13.7, -106.1, 6.0, -3.5, -110.5, 5.8,
    -1.3, -113.4, 5.7, -0.7, -115.4, 5.7, -0.9, -117.3, 5.6, -1.4, -119.7, 5.5, -2.9, -122.1, 5.4,
    -6.1, -124.2, 5.2, -11.7, -135.9, 4.0, -53.1, -142.9, 4.0, -77.0, -144.2, 4.3, -79.6, -146.1,
    4.6, -82.0, -153.6, 5.8, -89.1, -155.0, 6.5, -90.4,
];
/// From the foot of the lift, round the loop and back over the plaza.
const RED_TRACK: &[f64] = &[
    62.0, 8.5, -194.0, 57.0, 15.7, -208.0, 54.3, 19.4, -216.9, 47.8, 33.3, -245.0, 47.0, 33.1,
    -248.0, 45.5, 31.3, -253.0, 41.7, 28.2, -259.7, 39.2, 26.0, -262.1, 37.0, 24.0, -263.5, 32.0,
    18.0, -265.0, 26.0, 11.8, -264.5, 23.0, 8.9, -263.5, 20.0, 6.5, -262.0, 14.0, 4.0, -257.5, 3.6,
    3.6, -250.1, 1.1, 3.9, -248.9, -1.1, 4.9, -247.8, -2.8, 6.4, -247.1, -3.8, 8.3, -246.6, -4.1,
    10.6, -246.6, -3.8, 13.0, -246.9, -3.0, 15.4, -247.4, -0.6, 19.6, -248.9, 1.8, 22.1, -250.5,
    3.0, 22.4, -251.2, 5.4, 21.1, -252.7, 7.9, 17.7, -254.3, 9.0, 15.4, -255.0, 10.1, 10.6, -255.8,
    9.8, 8.3, -255.8, 8.8, 6.4, -255.3, 7.1, 4.9, -254.6, 4.9, 3.9, -253.5, 2.4, 3.6, -252.3, -9.0,
    3.6, -244.5, -15.0, 3.8, -241.3, -19.1, 4.9, -240.6, -24.2, 6.7, -241.1, -26.8, 7.7, -242.7,
    -28.7, 8.6, -245.5, -29.1, 9.4, -247.4, -29.0, 10.4, -249.3, -27.8, 12.2, -252.9, -25.8, 13.4,
    -255.4, -22.1, 15.2, -257.6, -19.0, 16.3, -257.9, -16.9, 16.9, -257.2, -15.0, 17.3, -256.0,
    -13.0, 17.4, -253.2, -10.8, 16.6, -248.3, -9.9, 15.2, -244.2, -9.5, 12.2, -236.0, -9.1, 7.3,
    -227.8, -9.0, 6.1, -225.0, -9.1, 4.7, -218.9, -8.9, 4.7, -213.8, -8.5, 5.7, -209.9, -7.7, 6.8,
    -207.2, -4.5, 10.0, -201.7, -1.1, 11.8, -196.8, 0.9, 12.1, -193.3, 3.4, 11.8, -188.9, 9.6, 9.6,
    -181.6, 15.6, 6.8, -174.4, 19.5, 6.3, -171.0, 25.0, 7.0, -168.0, 28.0, 8.0, -167.5, 31.1, 9.2,
    -167.6, 35.1, 10.8, -168.2, 38.0, 11.9, -169.2, 45.2, 13.6, -172.7, 48.4, 13.9, -175.2, 56.6,
    13.9, -183.4, 61.5, 13.3, -187.1, 65.9, 12.9, -189.2, 71.8, 12.5, -190.1, 79.0, 11.9, -190.0,
    85.0, 10.8, -190.3, 91.0, 9.2, -190.5, 100.0, 5.7, -190.0, 105.4, 5.4, -190.2, 110.0, 6.0,
    -190.0, 112.4, 7.7, -188.9, 113.5, 9.1, -187.8, 114.5, 10.0, -186.2, 116.6, 11.5, -180.9,
    118.0, 11.3, -178.1, 119.4, 10.1, -175.7, 120.7, 8.9, -174.3, 123.1, 6.5, -172.9, 124.9, 5.5,
    -172.2, 128.0, 4.7, -171.7, 130.0, 4.8, -171.4, 133.1, 5.7, -171.1, 134.5, 6.2, -169.9, 136.7,
    7.3, -165.1, 138.1, 8.4, -159.0, 138.7, 9.2, -152.8, 138.0, 9.6, -149.0, 136.0, 9.8, -146.6,
    133.0, 9.8, -145.3, 129.3, 9.7, -145.6, 123.1, 9.4, -147.3, 114.3, 8.7, -151.3, 96.7, 6.6,
    -160.3, 82.2, 6.0, -168.1, 75.3, 5.9, -172.8, 70.3, 6.1, -177.8, 65.0, 7.0, -187.0, 62.0, 8.5,
    -194.0,
];

pub(super) fn paint(rgb: u32) -> Color {
    let (rough, metal, pattern) = (0.8, 0.0, Pattern::Flat);
    tag(
        0,
        0,
        Surface::Paint {
            rgb,
            rough,
            metal,
            pattern,
        },
    )
}

/// The corners of a path written in a row.
fn path(flat: &[f64]) -> Vec<DVec3> {
    flat.chunks(3).map(DVec3::from_slice).collect()
}

/// The points every `step` m along `path`, which begins with the first.
fn walk(path: &[DVec3], step: f64) -> Vec<DVec3> {
    let (mut out, mut next) = (vec![path[0]], step);
    for w in path.windows(2) {
        let long = w[0].distance(w[1]);
        while next <= long {
            out.push(w[0].lerp(w[1], next / long));
            next += step;
        }
        next -= long;
    }
    out
}

/// Which way is across the track, to its left, and which is up from it at
/// each point of `path`; both turn over with the track in a loop.
fn frames(path: &[DVec3]) -> Vec<[DVec3; 2]> {
    let first = DVec3::Y.cross((path[1] - path[0]).normalize());
    let mut across = if first.length() < 0.3 {
        DVec3::X
    } else {
        first
    };
    (0..path.len())
        .map(|k| {
            let (a, b) = (k.saturating_sub(1), (k + 1).min(path.len() - 1));
            let along = (path[b] - path[a]).normalize();
            let flat = DVec3::Y.cross(along);
            across = match across.dot(flat) {
                _ if flat.length() < 0.3 => (across - along * across.dot(along)).normalize(),
                d if d < 0.0 => -flat.normalize(),
                _ => flat.normalize(),
            };
            [across, along.cross(across)]
        })
        .collect()
}

/// A flat face through `corners`, counter-clockwise from outside.
fn face(s: &mut Shapes, corners: &[DVec3], color: Color) {
    let last = corners[corners.len() - 1];
    let normal = (corners[2] - corners[0]).cross(last - corners[1]);
    let normal = normal.normalize().as_vec3();
    let ids: Vec<u32> = (corners.iter())
        .map(|&p| {
            let p = s.origin() + p;
            s.geometry.vertex(p, normal, Vec2::ZERO, color)
        })
        .collect();
    for k in 1..ids.len() - 1 {
        s.geometry.triangle(ids[0], ids[k], ids[k + 1]);
    }
}

/// A tube through `rings`, each wound counter-clockwise seen from the end
/// of the tube.
pub(super) fn tube(s: &mut Shapes, rings: &[Vec<DVec3>], color: Color) {
    for w in rings.windows(2) {
        for k in 0..w[0].len() {
            let j = (k + 1) % w[0].len();
            face(s, &[w[0][k], w[0][j], w[1][j], w[1][k]], color);
        }
    }
    let first: Vec<DVec3> = rings[0].iter().rev().copied().collect();
    face(s, &first, color);
    face(s, &rings[rings.len() - 1], color);
}

/// A box `width` m wide along `path`, from `low` to `high` m over it.
pub(super) fn run(s: &mut Shapes, path: &[DVec3], width: f64, [low, high]: [f64; 2], color: Color) {
    let rings: Vec<Vec<DVec3>> = (path.iter().zip(frames(path)))
        .map(|(&p, [across, up])| {
            let (side, low, high) = (across * width / 2.0, up * low, up * high);
            vec![
                p - side + low,
                p + side + low,
                p + side + high,
                p - side + high,
            ]
        })
        .collect();
    tube(s, &rings, color);
}

/// A straight member of three sides, `size` m across.
pub(super) fn stick(s: &mut Shapes, a: DVec3, b: DVec3, size: f64, color: Color) {
    let along = (b - a).normalize();
    let side = along.any_orthonormal_vector();
    let up = along.cross(side);
    let ring = |c: DVec3| {
        (0..3)
            .map(|k| {
                let (sin, cos) = (f64::from(k) * 120.0).to_radians().sin_cos();
                c + (side * cos + up * sin) * size * 0.58
            })
            .collect()
    };
    tube(s, &[ring(a), ring(b)], color);
}

/// Timber under `path`: a pair of legs every `bent` m, leaning out toward
/// their feet, with rails between them every `rise` m up and a brace
/// across every panel. Low stretches have half the legs.
fn timber(kit: &mut Kit, path: &[DVec3], [bent, rise]: [f64; 2], color: Color) {
    let points = walk(path, bent);
    let frames = frames(&points);
    // The point `y` m up the leg on the left (1) or the right (-1).
    let leg = |k: usize, side: f64, y: f64| {
        let (p, out) = (points[k], frames[k][0] * side);
        let lean = 0.8 + 0.11 * (p.y - y);
        DVec3::new(p.x, y, p.z) + out * lean
    };
    for (k, p) in points.iter().enumerate() {
        for side in [1.0, -1.0] {
            if p.y > 7.0 || k % 2 == 0 {
                let (foot, top) = (leg(k, side, 0.0), leg(k, side, p.y - 0.5));
                stick(&mut kit.body, foot - DVec3::Y, top, 0.42, color);
                kit.posts(&[[foot.x, foot.z]], 0.3);
            }
            let Some(next) = points.get(k + 1) else {
                continue;
            };
            let low = p.y.min(next.y) - 1.5;
            let levels = (1..).map(|n| f64::from(n) * rise);
            for (n, y) in levels.take_while(|&y| y < low).enumerate() {
                let (a, b) = (leg(k, side, y), leg(k + 1, side, y));
                stick(&mut kit.body, a, b, 0.3, color);
                if (n + k) % 2 == usize::from(side > 0.0) {
                    let a = leg(k, side, y - rise);
                    stick(&mut kit.signature, a, b, 0.26, color);
                }
            }
        }
    }
}

/// White columns under `path` every `step` m where it runs over 4 m up and
/// the right way round, and a pair of them, leaning in, over 18 m.
fn columns(kit: &mut Kit, path: &[DVec3], step: f64, size: f64, color: Color) {
    let points = walk(path, step);
    for (p, [across, up]) in points.iter().zip(frames(&points)) {
        if p.y < 4.0 || up.y < 0.6 {
            continue;
        }
        let spread = if p.y > 18.0 { 0.16 * p.y } else { 0.0 };
        let sides: &[f64] = if spread > 0.0 { &[1.0, -1.0] } else { &[0.0] };
        for side in sides {
            let foot = DVec3::new(p.x, -1.0, p.z) + across * *side * spread;
            stick(&mut kit.body, foot, *p - up * 0.5, size, color);
            kit.posts(&[[foot.x, foot.z]], size / 2.0);
        }
    }
}

fn tan_coaster(kit: &mut Kit) {
    let track = path(TAN_TRACK);
    let (wood, tan, white) = (paint(0xA89878), paint(0xAC9260), paint(0xE3E5E4));
    run(&mut kit.body, &track, 1.9, [-0.8, 0.2], paint(0x9C8A6A));
    timber(kit, &track, [8.0, 6.4], wood);
    // The covered stretches: the crest and the first drop, the dip behind
    // the second hill, and the way back to the station.
    let points = walk(&track, 3.0);
    for (from, to) in [(16, 33), (96, 104), (257, 268), (275, 290)] {
        let part: Vec<DVec3> = points[from..to].to_vec();
        run(&mut kit.body, &part, 3.6, [-1.2, 2.4], tan);
        run(&mut kit.body, &part, 4.0, [2.4, 2.7], white);
    }
    let (center, size) = ([-209.5, -22.5], [21.0, 10.0]);
    kit.body
        .gabled(center, size, 150.6, [7.6, 10.9], TAN, WHITE);
    kit.solid(&super::kit::rect(center, size, 150.6));
}

fn brown_coaster(kit: &mut Kit) {
    let track = path(BROWN_TRACK);
    run(&mut kit.body, &track, 1.9, [-0.8, 0.2], paint(0x5F4E40));
    timber(kit, &track, [7.4, 5.4], paint(0x6E5B4B));
    let (center, size) = ([101.2, 91.9], [22.3, 15.0]);
    kit.body.gabled(center, size, 103.5, [7.0, 10.6], TAN, GRAY);
    kit.solid(&super::kit::rect(center, size, 103.5));
}

fn red_coaster(kit: &mut Kit) {
    let track = path(RED_TRACK);
    run(&mut kit.body, &track, 1.1, [-0.5, 0.6], paint(0xC01F2C));
    columns(kit, &track, 11.0, 0.7, paint(0xD9DCDB));
    let shed = [
        [68.1, -200.9],
        [73.3, -193.4],
        [70.2, -191.2],
        [64.9, -198.7],
    ];
    kit.body.extrude(&shed, 0.0, 2.6, GRAY, GRAY);
    kit.solid(&shed);
}

fn orange_coaster(kit: &mut Kit) {
    let track = path(ORANGE_TRACK);
    run(&mut kit.body, &track, 0.8, [-0.7, 0.2], paint(0xDE5A22));
    columns(kit, &track, 9.0, 0.5, paint(0xC9CDCC));
    let station = [
        [-99.0, 169.4],
        [-90.2, 166.5],
        [-86.6, 177.6],
        [-95.4, 180.3],
    ];
    kit.body.extrude(&station, 0.0, 4.6, TAN, GRAY);
    kit.solid(&station);
}

fn dark_coaster(kit: &mut Kit) {
    let track = path(DARK_TRACK);
    run(&mut kit.body, &track, 1.3, [-0.7, 0.2], paint(0x4A2A24));
    columns(kit, &track, 10.0, 0.5, paint(0x2F2E2F));
    let (center, size) = ([-140.7, -57.3], [15.3, 5.1]);
    kit.body.gabled(center, size, 163.0, [4.6, 6.8], DARK, GRAY);
    kit.solid(&super::kit::rect(center, size, 163.0));
}

fn drop_tower(kit: &mut Kit) {
    let (at, s) = ([73.4, 27.7], &mut kit.body);
    s.turned(at, &[[1.6, 0.0], [1.6, 9.0]], 6, 0.0, WHITE);
    s.turned(at, &[[1.5, 9.0], [1.5, 65.5]], 6, 0.0, RED);
    s.turned(at, &[[1.5, 65.5], [2.4, 66.5], [2.4, 70.8]], 12, 0.0, RED);
    s.ring(at, [1.7, 4.0], 2.6, 4.6, DARK);
    let booth = [[70.1, 35.3], [77.1, 34.7], [77.3, 37.4], [70.3, 38.0]];
    s.extrude(&booth, 0.0, 4.6, TAN, GRAY);
    kit.solid(&booth);
    kit.posts(&[at], 1.8);
}

fn towers(kit: &mut Kit) {
    // The needle: bands of blue, paler as they climb, to a tan drum on a
    // white saucer, and the cabin near the top of its climb.
    let (at, s) = ([-239.7, -87.9], &mut kit.body);
    let bands = [
        (0.0, 0x2C5C93),
        (13.0, 0x3C74AC),
        (26.0, 0x5C93C4),
        (39.0, 0x86B1D3),
        (56.0, 0xC9D8E0),
    ];
    for w in bands.windows(2) {
        let blue = Finish::Paint(w[0].1, 0.45, 0.0);
        s.turned(at, &[[1.5, w[0].0], [1.5, w[1].0]], 10, 0.0, blue);
    }
    let blue = Finish::Paint(0x2C5C93, 0.45, 0.0);
    s.turned(at, &[[1.6, 55.4], [2.5, 56.8], [2.5, 57.2]], 14, 0.0, WHITE);
    let drum = Finish::Paint(0xA68A7A, 0.8, 0.0);
    s.turned(at, &[[2.5, 57.2], [2.5, 61.2]], 14, 0.0, drum);
    let cabin = [[1.8, 50.4], [4.9, 51.6], [4.9, 52.2]];
    s.turned(at, &cabin, 18, 0.0, blue);
    s.turned(at, &[[4.7, 52.2], [4.7, 54.4]], 18, 0.0, DARK);
    s.turned(at, &[[5.0, 54.4], [5.0, 54.8], [1.6, 55.4]], 18, 0.0, WHITE);
    s.cylinder([-240.8, -88.2], 6.2, 0.0, 4.0, blue, WHITE);
    kit.solid(&super::kit::circle([-240.8, -88.2], 6.2, 12));

    // The swing: an arch of four lines of white tube braced across, and
    // the two masts the riders are let go from.
    let white = paint(0xE3E6E7);
    let half = [
        [19.2, -1.0],
        [18.4, 15.0],
        [17.5, 26.0],
        [15.0, 38.0],
        [12.0, 45.5],
        [9.0, 50.0],
        [5.0, 52.8],
        [0.0, 53.4],
    ];
    let left = half.iter().map(|&[z, y]| DVec3::new(-188.0, y, 69.0 - z));
    let right = half.iter().rev().skip(1);
    let right = right.map(|&[z, y]| DVec3::new(-188.0, y, 69.0 + z));
    lattice(kit, &left.chain(right).collect::<Vec<_>>(), 5.0, white);
    for (foot, top) in [
        ([-234.4, 71.4], [-232.3, 75.0]),
        ([-234.2, 66.6], [-232.3, 63.0]),
    ] {
        let [a, b] = [(foot, -1.0), (top, 36.2)].map(|([x, z], y)| DVec3::new(x, y, z));
        lattice(kit, &[a, b], 5.0, white);
    }
    kit.posts(
        &[
            [-188.0, 50.0],
            [-188.0, 88.0],
            [-234.4, 71.4],
            [-234.2, 66.6],
        ],
        1.0,
    );
}

/// A square mast 1.3 m wide along `path`, tubes at its corners and a brace
/// across each face every `step` m.
fn lattice(kit: &mut Kit, path: &[DVec3], step: f64, color: Color) {
    let points = walk(path, step);
    let corners: Vec<[DVec3; 4]> = (points.iter().zip(frames(&points)))
        .map(|(&p, [across, up])| {
            [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
                .map(|[a, u]| p + (across * a + up * u) * 0.65)
        })
        .collect();
    for (n, w) in corners.windows(2).enumerate() {
        for k in 0..4 {
            stick(&mut kit.body, w[0][k], w[1][k], 0.3, color);
            let j = (k + 1) % 4;
            let (a, b) = if n % 2 == 0 { (k, j) } else { (j, k) };
            stick(&mut kit.body, w[0][a], w[1][b], 0.18, color);
        }
    }
}
