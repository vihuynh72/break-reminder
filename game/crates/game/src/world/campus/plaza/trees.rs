//! Every tree on the grounds within way 25774716, from `plants.py`; do not
//! edit by hand. Positions and sizes from USGS 3DEP lidar
//! (CA_SantaClaraCounty_2020) and USDA NAIP imagery of 2022, both public
//! domain; the precinct's outline, buildings and fields © OpenStreetMap
//! contributors (ODbL). To regenerate, from `campus/`, as the script's
//! header says.

use super::Kind::*;
use super::Plant;

/// Kind, trunk [x, z], height and crown width in meters.
pub const TREES: &[Plant] = &[
    Plant(FanPalm, [-36.1, 228.2], 13.6, 3.0),
    Plant(Broadleaf, [-26.5, 247.0], 16.2, 21.6),
    Plant(Conifer, [-24.4, 236.7], 22.8, 6.1),
    Plant(Broadleaf, [-16.8, 248.1], 18.4, 18.3),
    Plant(Broadleaf, [-16.0, 282.9], 14.5, 23.5),
    Plant(Broadleaf, [-11.9, 277.6], 10.3, 8.1),
    Plant(Broadleaf, [-9.3, 284.2], 15.6, 5.6),
    Plant(Conifer, [-4.8, 224.6], 23.7, 8.2),
    Plant(Broadleaf, [-4.7, 235.2], 18.6, 4.9),
    Plant(Broadleaf, [-4.0, 238.4], 19.4, 11.3),
    Plant(Broadleaf, [0.7, 230.0], 17.5, 13.7),
    Plant(Broadleaf, [3.6, 281.6], 12.4, 16.1),
    Plant(Broadleaf, [4.3, 241.1], 18.7, 12.8),
    Plant(DatePalm, [4.7, 274.4], 24.4, 10.9),
    Plant(FanPalm, [6.4, 234.7], 18.2, 3.6),
    Plant(Broadleaf, [7.1, 216.4], 13.1, 18.4),
    Plant(DatePalm, [10.4, 278.7], 12.4, 8.9),
    Plant(Broadleaf, [10.7, 233.4], 17.2, 11.9),
    Plant(FanPalm, [11.4, 222.7], 16.2, 3.0),
    Plant(Broadleaf, [12.9, 286.7], 10.7, 14.7),
    Plant(Broadleaf, [15.4, 229.6], 18.0, 7.6),
    Plant(Broadleaf, [20.4, 269.9], 15.0, 13.9),
    Plant(Broadleaf, [20.6, 277.9], 11.4, 15.0),
    Plant(FanPalm, [21.9, 339.2], 10.2, 3.0),
    Plant(Broadleaf, [23.0, 245.3], 15.9, 10.4),
    Plant(Broadleaf, [23.8, 251.2], 15.5, 7.5),
    Plant(FanPalm, [24.4, 277.7], 13.1, 3.0),
    Plant(FanPalm, [24.9, 269.2], 16.1, 3.0),
    Plant(Broadleaf, [26.1, 335.6], 10.6, 6.0),
    Plant(Broadleaf, [29.4, 256.8], 12.8, 24.6),
    Plant(DatePalm, [29.9, 280.2], 10.5, 8.6),
    Plant(Broadleaf, [30.5, 270.3], 13.9, 11.1),
    Plant(FanPalm, [30.9, 275.7], 14.9, 3.0),
    Plant(Broadleaf, [32.6, 360.3], 13.0, 11.0),
    Plant(Broadleaf, [33.6, 275.2], 14.9, 8.2),
    Plant(Broadleaf, [35.7, 343.1], 9.6, 9.3),
    Plant(Broadleaf, [39.8, 354.2], 9.9, 11.6),
    Plant(Broadleaf, [40.8, 331.0], 10.3, 12.3),
    Plant(Broadleaf, [43.3, 364.4], 13.3, 6.6),
    Plant(Broadleaf, [46.4, 343.5], 12.4, 10.2),
    Plant(Broadleaf, [46.8, 349.0], 13.1, 9.4),
    Plant(Broadleaf, [47.2, 374.1], 9.3, 9.8),
    Plant(Broadleaf, [49.1, 326.2], 12.9, 12.6),
    Plant(Broadleaf, [49.8, 352.6], 12.4, 10.8),
    Plant(Broadleaf, [50.5, 336.8], 11.7, 14.8),
    Plant(Broadleaf, [50.6, 388.9], 7.4, 16.1),
    Plant(Broadleaf, [54.8, 379.9], 12.2, 4.3),
    Plant(Broadleaf, [55.5, 362.3], 11.1, 11.6),
    Plant(Broadleaf, [56.0, 346.2], 14.4, 8.3),
    Plant(Broadleaf, [57.8, 316.4], 11.6, 16.6),
    Plant(Broadleaf, [58.1, 329.8], 12.4, 12.4),
    Plant(Broadleaf, [58.2, 379.5], 11.7, 10.6),
    Plant(Broadleaf, [62.2, 388.5], 11.2, 6.3),
    Plant(FanPalm, [63.9, 340.2], 11.7, 3.0),
    Plant(Broadleaf, [64.7, 338.0], 11.8, 7.8),
    Plant(Broadleaf, [65.0, 345.5], 13.1, 19.1),
    Plant(Broadleaf, [65.4, 358.1], 9.9, 13.5),
    Plant(Broadleaf, [65.7, 377.2], 12.8, 15.2),
    Plant(Broadleaf, [68.4, 401.1], 12.4, 16.1),
    Plant(Broadleaf, [70.1, 382.1], 13.7, 6.5),
    Plant(DatePalm, [71.6, 388.1], 19.2, 9.8),
    Plant(Broadleaf, [73.3, 366.9], 13.1, 11.1),
    Plant(Broadleaf, [75.8, 376.4], 12.3, 15.2),
    Plant(Broadleaf, [76.0, 407.3], 12.7, 15.8),
    Plant(Broadleaf, [76.3, 368.8], 12.6, 6.8),
    Plant(Conifer, [77.4, 346.2], 28.6, 10.9),
    Plant(Broadleaf, [78.2, 390.8], 11.6, 17.4),
    Plant(DatePalm, [81.2, 382.1], 27.0, 10.5),
    Plant(Broadleaf, [89.7, 359.2], 15.5, 8.9),
    Plant(Clump, [98.9, 420.2], 6.0, 7.6),
    Plant(DatePalm, [99.4, 387.7], 25.4, 9.8),
    Plant(Broadleaf, [104.4, 416.7], 11.6, 8.8),
    Plant(Broadleaf, [111.0, 408.6], 12.7, 13.1),
    Plant(Broadleaf, [114.4, 417.7], 14.1, 11.2),
    Plant(Conifer, [117.9, 409.0], 28.2, 8.4),
    Plant(Conifer, [121.2, 423.4], 28.2, 8.3),
    Plant(Broadleaf, [124.0, 414.7], 10.4, 12.8),
];

/// Shrubs and hedges as mounds: [x, z], radius and height in meters.
pub const SHRUBS: &[[f32; 4]] = &[
];

/// Rose bushes as mounds: [x, z], radius and height in meters.
pub const ROSES: &[[f32; 4]] = &[
];
