//! St. James Park's walks, lamps and benches, and the trees inside it,
//! from `park.py`; do not edit by hand. The plan © OpenStreetMap
//! contributors (ODbL); the trees from USGS 3DEP lidar
//! (CA_SantaClaraCounty_2020) and USDA NAIP imagery of 2022, both public
//! domain.

use super::super::plan::{Cover, Line, Point, Stroke, Thing};
use super::super::plants::{Kind::*, Plant};

/// Round both halves of the park, ways 25902962 and 1099433970.
pub const OUTLINE: &[[f32; 2]] = &[[-233.4, -455.1], [-233.0, -455.7], [-226.4, -459.8], [-68.2, -554.3], [-63.6, -557.0], [-62.2, -557.2], [-60.1, -556.7], [-59.0, -555.8], [24.1, -414.7], [24.5, -413.2], [24.4, -412.4], [23.7, -411.3], [-47.0, -366.0], [-145.0, -307.5], [-145.7, -307.3], [-146.6, -307.8], [-162.7, -334.9], [-225.6, -441.1], [-233.4, -454.4]];

pub const WALKS: &[Line] = &[
    Line { stroke: Stroke::Path, cover: Cover::Brick, width: 4.0, name: "", path: &[[-113.5, -412.8], [-114.1, -394.6], [-115.5, -378.1], [-117.7, -366.3], [-122.7, -353.2], [-133.8, -339.1], [-136.8, -331.7], [-144.0, -311.4]] }, // way 25910672
    Line { stroke: Stroke::Path, cover: Cover::Brick, width: 4.0, name: "", path: &[[-120.0, -438.4], [-126.7, -434.2], [-133.5, -424.2], [-133.7, -419.7], [-132.9, -415.3], [-128.8, -411.6], [-123.6, -409.8]] }, // way 25910743
    Line { stroke: Stroke::Path, cover: Cover::Concrete, width: 2.4, name: "", path: &[[-45.3, -440.7], [-52.9, -439.2], [-58.2, -436.3], [-62.3, -432.7], [-67.5, -426.0], [-67.2, -419.0], [-62.8, -412.3], [-59.0, -408.3], [-54.5, -405.2], [-43.7, -400.0], [-40.7, -399.7], [-30.2, -400.1], [-18.7, -404.8], [-14.0, -409.2], [-10.5, -416.4], [-11.3, -420.4], [-12.5, -424.7], [-16.5, -431.0], [-21.2, -434.8], [-26.1, -438.2], [-33.1, -440.9], [-45.3, -440.7]] }, // way 25910854
    Line { stroke: Stroke::Path, cover: Cover::Asphalt, width: 2.0, name: "", path: &[[-157.2, -334.5], [-136.7, -331.7], [-118.9, -327.6]] }, // way 547554070
    Line { stroke: Stroke::Path, cover: Cover::Brick, width: 4.0, name: "", path: &[[-187.1, -383.0], [-165.8, -395.2], [-141.1, -411.3], [-132.9, -415.3]] }, // way 547554073
    Line { stroke: Stroke::Path, cover: Cover::Asphalt, width: 2.0, name: "", path: &[[-82.2, -376.3], [-88.5, -372.7], [-97.7, -366.6], [-102.3, -356.1], [-106.8, -350.8], [-113.0, -346.6], [-120.1, -342.9], [-127.1, -338.0], [-127.5, -337.9], [-133.9, -339.1], [-140.7, -342.2], [-141.0, -342.5], [-140.7, -352.9], [-141.0, -358.9], [-142.5, -364.2], [-145.9, -371.5], [-151.0, -378.9], [-165.9, -395.0], [-169.1, -404.5], [-173.7, -419.8], [-180.1, -430.0], [-188.3, -436.5], [-196.2, -444.9], [-200.2, -453.1]] }, // way 547554079
    Line { stroke: Stroke::Path, cover: Cover::Concrete, width: 2.4, name: "", path: &[[-202.8, -470.5], [-212.2, -428.3]] }, // way 547554080
    Line { stroke: Stroke::Path, cover: Cover::Brick, width: 4.0, name: "", path: &[[-94.1, -395.0], [-99.5, -393.9], [-114.0, -394.5], [-119.0, -394.9], [-124.2, -396.4], [-129.0, -399.3], [-135.0, -404.5], [-140.8, -411.4], [-144.5, -421.2], [-145.6, -428.7], [-144.8, -435.6], [-142.7, -440.7], [-142.4, -440.9], [-126.9, -434.1]] }, // way 547554085
    Line { stroke: Stroke::Path, cover: Cover::Brick, width: 4.0, name: "", path: &[[-123.6, -409.8], [-113.7, -412.7], [-106.4, -416.0]] }, // way 547554086
    Line { stroke: Stroke::Path, cover: Cover::Brick, width: 4.0, name: "", path: &[[-130.8, -457.3], [-142.5, -441.0], [-150.3, -444.4], [-166.2, -450.3], [-177.4, -453.0], [-191.2, -455.1], [-200.0, -453.2], [-206.9, -452.3], [-229.7, -455.0]] }, // way 547554087
    Line { stroke: Stroke::Path, cover: Cover::Asphalt, width: 2.0, name: "", path: &[[-145.1, -481.7], [-152.8, -476.5], [-158.7, -473.8], [-166.4, -471.6], [-185.2, -460.2], [-191.1, -455.2]] }, // way 547554088
    Line { stroke: Stroke::Path, cover: Cover::Concrete, width: 2.4, name: "", path: &[[6.4, -436.7], [1.1, -414.1], [-2.3, -397.7]] }, // way 547556214
    Line { stroke: Stroke::Path, cover: Cover::Asphalt, width: 2.4, name: "", path: &[[-86.3, -539.4], [-50.0, -530.5]] }, // way 547556219
    Line { stroke: Stroke::Path, cover: Cover::Concrete, width: 2.4, name: "", path: &[[-15.0, -417.1], [1.0, -414.1], [21.2, -412.1]] }, // way 547556220
    Line { stroke: Stroke::Path, cover: Cover::Concrete, width: 2.4, name: "", path: &[[-33.3, -453.0], [-29.7, -442.3], [-26.3, -438.4]] }, // way 947627528
    Line { stroke: Stroke::Path, cover: Cover::Asphalt, width: 2.4, name: "", path: &[[-78.6, -410.0], [-73.4, -423.3], [-73.6, -427.3], [-71.0, -435.4], [-78.7, -448.8], [-81.5, -458.4], [-81.8, -458.8], [-87.0, -461.9], [-96.2, -464.0], [-108.9, -462.6]] }, // way 947627529
    Line { stroke: Stroke::Path, cover: Cover::Concrete, width: 2.4, name: "", path: &[[-73.5, -440.0], [-90.3, -429.8]] }, // way 947627530
    Line { stroke: Stroke::Path, cover: Cover::Asphalt, width: 2.4, name: "", path: &[[-92.7, -463.2], [-99.3, -446.7]] }, // way 947627531
    Line { stroke: Stroke::Path, cover: Cover::Asphalt, width: 2.4, name: "", path: &[[-68.9, -535.1], [-63.9, -553.1]] }, // way 947627532
    Line { stroke: Stroke::Path, cover: Cover::Concrete, width: 2.4, name: "", path: &[[-81.6, -458.7], [-76.7, -461.7]] }, // way 1449261841
    Line { stroke: Stroke::Path, cover: Cover::Concrete, width: 2.4, name: "", path: &[[-76.7, -461.7], [-70.7, -464.7], [-62.8, -462.9]] }, // way 1449261842
    Line { stroke: Stroke::Path, cover: Cover::Concrete, width: 2.4, name: "", path: &[[-31.7, -459.2], [-36.1, -459.5]] }, // way 1449261844
    Line { stroke: Stroke::Path, cover: Cover::Asphalt, width: 2.0, name: "", path: &[[-62.8, -462.9], [-61.5, -462.9], [-59.1, -460.0]] }, // way 1449261845
    Line { stroke: Stroke::Path, cover: Cover::Asphalt, width: 2.4, name: "", path: &[[-90.3, -429.8], [-86.5, -430.0], [-71.3, -426.8]] }, // way 1449262456
    Line { stroke: Stroke::Path, cover: Cover::Concrete, width: 2.4, name: "", path: &[[-71.3, -426.8], [-65.9, -425.8]] }, // way 1449262457
    Line { stroke: Stroke::Path, cover: Cover::Concrete, width: 2.4, name: "", path: &[[-65.9, -425.8], [-45.9, -423.0], [-31.6, -420.5], [-15.0, -417.1]] }, // way 1449262458
    Line { stroke: Stroke::Path, cover: Cover::Concrete, width: 2.4, name: "", path: &[[-40.9, -399.7], [-46.6, -398.9], [-51.7, -397.0], [-56.1, -394.5], [-59.8, -392.0], [-63.8, -388.2]] }, // way 1449263172
    Line { stroke: Stroke::Path, cover: Cover::Asphalt, width: 2.4, name: "", path: &[[-33.3, -453.0], [-30.4, -463.9], [-30.3, -467.4], [-31.2, -472.8], [-29.1, -476.7], [-20.4, -482.1]] }, // way 1449267904
    Line { stroke: Stroke::Path, cover: Cover::Concrete, width: 2.4, name: "", path: &[[-45.3, -440.7], [-33.3, -453.0]] }, // way 1449267905
];

pub const LAMPS: &[Point] = &[
    Point { thing: Thing::Lamp, name: "", at: [-176.3, -427.4] },
    Point { thing: Thing::Lamp, name: "", at: [-77.7, -430.0] },
    Point { thing: Thing::Lamp, name: "", at: [-68.8, -529.4] },
    Point { thing: Thing::Lamp, name: "", at: [-61.0, -408.3] },
    Point { thing: Thing::Lamp, name: "", at: [-42.6, -398.2] },
    Point { thing: Thing::Lamp, name: "", at: [-204.5, -453.4] },
    Point { thing: Thing::Lamp, name: "", at: [-155.3, -477.0] },
    Point { thing: Thing::Lamp, name: "", at: [-14.2, -420.0] },
    Point { thing: Thing::Lamp, name: "", at: [-85.4, -418.2] },
    Point { thing: Thing::Lamp, name: "", at: [-35.6, -442.7] },
    Point { thing: Thing::Lamp, name: "", at: [-131.9, -496.9] },
    Point { thing: Thing::Lamp, name: "", at: [-62.4, -427.3] },
    Point { thing: Thing::Lamp, name: "", at: [-76.4, -402.4] },
    Point { thing: Thing::Lamp, name: "", at: [-118.1, -473.2] },
    Point { thing: Thing::Lamp, name: "", at: [-22.1, -400.3] },
    Point { thing: Thing::Lamp, name: "", at: [-2.2, -418.0] },
    Point { thing: Thing::Lamp, name: "", at: [-79.5, -445.1] },
    Point { thing: Thing::Lamp, name: "", at: [-108.6, -457.3] },
    Point { thing: Thing::Lamp, name: "", at: [-62.0, -378.8] },
    Point { thing: Thing::Lamp, name: "", at: [-116.6, -400.9] },
    Point { thing: Thing::Lamp, name: "", at: [-113.1, -376.4] },
    Point { thing: Thing::Lamp, name: "", at: [-124.9, -354.9] },
    Point { thing: Thing::Lamp, name: "", at: [-146.5, -312.6] },
    Point { thing: Thing::Lamp, name: "", at: [-131.2, -432.4] },
    Point { thing: Thing::Lamp, name: "", at: [-126.5, -413.7] },
    Point { thing: Thing::Lamp, name: "", at: [-57.5, -438.8] },
    Point { thing: Thing::Lamp, name: "", at: [-25.4, -435.4] },
    Point { thing: Thing::Lamp, name: "", at: [-175.3, -386.6] },
    Point { thing: Thing::Lamp, name: "", at: [-157.7, -403.8] },
    Point { thing: Thing::Lamp, name: "", at: [-208.8, -434.9] },
    Point { thing: Thing::Lamp, name: "", at: [-130.7, -397.3] },
    Point { thing: Thing::Lamp, name: "", at: [-140.7, -418.9] },
    Point { thing: Thing::Lamp, name: "", at: [-140.0, -449.1] },
    Point { thing: Thing::Lamp, name: "", at: [-158.3, -444.5] },
    Point { thing: Thing::Lamp, name: "", at: [-180.0, -456.2] },
    Point { thing: Thing::Lamp, name: "", at: [-227.5, -457.5] },
    Point { thing: Thing::Lamp, name: "", at: [0.4, -401.2] },
    Point { thing: Thing::Lamp, name: "", at: [20.8, -414.0] },
    Point { thing: Thing::Lamp, name: "", at: [-66.0, -461.7] },
    Point { thing: Thing::Lamp, name: "", at: [-30.0, -422.1] },
];

/// Each bench's place and the bearing it faces.
pub const BENCHES: &[([f32; 2], f32)] = &[
    ([-166.4, -473.2], 164.4),
    ([-155.1, -473.8], 335.0),
    ([-123.4, -407.3], 356.2),
    ([-125.6, -437.8], 147.8),
    ([-141.2, -438.6], 328.6),
    ([-105.1, -413.8], 328.8),
    ([-142.8, -347.3], 91.8),
    ([-97.1, -358.7], 293.5),
    ([-145.3, -375.7], 235.2),
    ([-128.6, -426.9], 304.1),
    ([-116.6, -396.0], 92.1),
    ([-145.6, -367.3], 65.0),
    ([-171.9, -421.5], 237.7),
    ([-118.5, -407.1], 343.7),
    ([-112.8, -349.1], 146.2),
    ([-85.3, -368.9], 330.7),
    ([-191.7, -443.3], 226.6),
    ([-138.2, -366.8], 245.0),
    ([-95.7, -374.1], 146.4),
    ([-183.1, -430.4], 38.7),
    ([-113.1, -392.0], 2.4),
    ([-141.7, -443.4], 203.5),
    ([-103.5, -412.3], 321.1),
    ([-130.4, -433.2], 124.1),
    ([-197.3, -442.9], 46.6),
    ([-126.3, -430.3], 304.1),
    ([-178.9, -462.0], 328.7),
    ([-57.9, -451.2], 352.5),
    ([-44.7, -397.4], 352.5),
    ([-56.6, -397.0], 150.8),
    ([-61.3, -531.0], 13.7),
    ([-65.5, -420.5], 267.8),
    ([-40.7, -398.0], 352.5),
    ([-63.9, -422.8], 8.0),
    ([-16.3, -423.2], 57.4),
    ([-15.3, -426.0], 57.4),
    ([-37.7, -442.8], 179.1),
    ([-32.5, -442.5], 199.7),
];

/// Kind, trunk [x, z], height and crown width in meters.
pub const TREES: &[Plant] = &[
    Plant(Broadleaf, [-204.9, -429.4], 23.8, 10.6),
    Plant(Broadleaf, [-198.6, -461.1], 8.9, 10.7),
    Plant(Broadleaf, [-197.8, -437.6], 26.3, 21.7),
    Plant(Broadleaf, [-196.8, -423.9], 15.7, 8.8),
    Plant(Broadleaf, [-194.6, -418.4], 15.6, 12.9),
    Plant(Broadleaf, [-188.5, -467.6], 17.7, 14.6),
    Plant(Broadleaf, [-188.0, -428.6], 14.3, 20.0),
    Plant(Broadleaf, [-170.5, -368.1], 19.7, 23.0),
    Plant(Broadleaf, [-170.4, -479.0], 15.7, 8.0),
    Plant(Broadleaf, [-167.6, -454.7], 9.9, 6.5),
    Plant(Broadleaf, [-167.2, -426.6], 15.1, 13.0),
    Plant(Broadleaf, [-158.8, -423.3], 11.8, 16.6),
    Plant(Broadleaf, [-158.8, -393.0], 26.3, 8.3),
    Plant(Broadleaf, [-157.0, -488.0], 9.7, 12.2),
    Plant(Broadleaf, [-156.3, -412.2], 17.4, 18.4),
    Plant(Broadleaf, [-152.7, -483.8], 13.4, 9.9),
    Plant(Broadleaf, [-152.3, -340.1], 18.8, 19.1),
    Plant(Broadleaf, [-151.8, -367.0], 14.3, 16.9),
    Plant(Broadleaf, [-151.1, -398.2], 27.6, 13.2),
    Plant(Broadleaf, [-150.2, -435.3], 12.6, 12.9),
    Plant(Broadleaf, [-149.2, -422.4], 15.8, 14.9),
    Plant(Broadleaf, [-146.9, -487.4], 12.6, 14.0),
    Plant(Broadleaf, [-134.3, -360.3], 10.9, 12.2),
    Plant(Broadleaf, [-132.1, -443.4], 10.8, 13.3),
    Plant(Broadleaf, [-125.9, -502.6], 11.0, 13.9),
    Plant(Broadleaf, [-123.2, -509.5], 12.2, 11.8),
    Plant(Broadleaf, [-119.6, -504.7], 12.8, 8.1),
    Plant(Broadleaf, [-117.7, -429.9], 14.8, 14.5),
    Plant(Broadleaf, [-116.8, -483.8], 19.6, 22.2),
    Plant(Broadleaf, [-116.6, -421.4], 15.4, 16.3),
    Plant(Broadleaf, [-112.4, -493.6], 13.6, 9.9),
    Plant(Broadleaf, [-109.8, -360.5], 13.1, 9.2),
    Plant(Conifer, [-109.2, -503.9], 25.8, 11.4),
    Plant(Broadleaf, [-108.9, -370.3], 11.4, 9.0),
    Plant(Broadleaf, [-108.5, -420.5], 12.3, 16.7),
    Plant(Broadleaf, [-107.1, -466.3], 13.5, 7.3),
    Plant(Broadleaf, [-106.7, -382.8], 11.5, 20.0),
    Plant(Broadleaf, [-106.3, -401.8], 12.5, 19.9),
    Plant(Broadleaf, [-105.8, -365.6], 12.5, 9.5),
    Plant(Broadleaf, [-101.7, -480.9], 13.0, 19.2),
    Plant(Broadleaf, [-100.0, -517.9], 11.2, 23.4),
    Plant(Broadleaf, [-99.6, -344.2], 16.4, 16.9),
    Plant(Broadleaf, [-98.4, -357.4], 12.0, 21.5),
    Plant(Broadleaf, [-98.3, -458.9], 8.6, 10.2),
    Plant(Broadleaf, [-95.6, -467.0], 29.3, 11.7),
    Plant(Broadleaf, [-94.7, -391.7], 15.9, 18.6),
    Plant(Broadleaf, [-92.7, -381.3], 9.7, 18.7),
    Plant(Broadleaf, [-92.2, -539.9], 29.8, 8.4),
    Plant(Broadleaf, [-90.7, -438.7], 15.9, 16.8),
    Plant(Broadleaf, [-86.9, -536.3], 25.7, 9.4),
    Plant(Broadleaf, [-86.0, -369.6], 15.0, 11.1),
    Plant(Broadleaf, [-80.2, -373.4], 13.2, 13.2),
    Plant(Broadleaf, [-79.9, -363.9], 12.8, 17.8),
    Plant(Broadleaf, [-77.9, -457.0], 11.2, 26.9),
    Plant(Broadleaf, [-76.0, -485.2], 8.9, 7.1),
    Plant(Broadleaf, [-74.4, -412.3], 12.2, 17.5),
    Plant(Broadleaf, [-70.4, -478.1], 7.8, 6.9),
    Plant(Broadleaf, [-69.9, -543.2], 12.8, 10.4),
    Plant(Broadleaf, [-66.7, -442.3], 34.0, 20.8),
    Plant(Broadleaf, [-65.1, -494.5], 12.5, 11.2),
    Plant(Broadleaf, [-64.7, -382.6], 13.5, 13.4),
    Plant(Broadleaf, [-62.9, -397.6], 13.9, 22.0),
    Plant(Broadleaf, [-60.8, -418.9], 14.7, 15.7),
    Plant(Broadleaf, [-60.2, -541.1], 12.6, 10.0),
    Plant(Broadleaf, [-59.2, -478.5], 9.2, 7.7),
    Plant(Broadleaf, [-55.4, -522.3], 12.6, 14.2),
    Plant(Broadleaf, [-52.8, -384.2], 25.9, 9.1),
    Plant(Broadleaf, [-52.6, -400.8], 20.7, 8.2),
    Plant(Broadleaf, [-51.4, -445.7], 9.1, 10.6),
    Plant(Broadleaf, [-48.0, -512.8], 19.5, 13.4),
    Plant(Broadleaf, [-46.4, -426.2], 13.0, 9.2),
    Plant(Broadleaf, [-44.6, -435.8], 11.7, 12.2),
    Plant(Broadleaf, [-44.3, -526.2], 18.3, 16.0),
    Plant(Broadleaf, [-43.9, -446.6], 8.2, 9.9),
    Plant(Broadleaf, [-40.2, -426.8], 12.4, 10.3),
    Plant(Broadleaf, [-38.6, -511.7], 16.3, 14.1),
    Plant(Broadleaf, [-38.4, -500.5], 23.5, 12.1),
    Plant(Broadleaf, [-37.3, -391.4], 16.5, 27.8),
    Plant(Broadleaf, [-36.3, -445.2], 11.5, 13.3),
    Plant(Broadleaf, [-29.4, -428.6], 19.8, 12.0),
    Plant(Conifer, [-29.2, -489.4], 23.1, 12.7),
    Plant(Broadleaf, [-27.8, -447.7], 16.0, 7.3),
    Plant(Broadleaf, [-21.7, -389.7], 16.3, 14.0),
    Plant(Broadleaf, [-21.5, -440.2], 12.1, 10.8),
    Plant(Broadleaf, [-21.3, -452.8], 13.9, 15.6),
    Plant(Broadleaf, [-21.1, -463.3], 14.0, 18.6),
    Plant(Broadleaf, [-20.0, -408.0], 13.7, 28.9),
    Plant(Broadleaf, [-16.5, -437.1], 7.7, 9.0),
    Plant(Broadleaf, [-11.5, -455.6], 12.4, 11.5),
    Plant(Broadleaf, [20.3, -416.9], 12.0, 11.2),
];
