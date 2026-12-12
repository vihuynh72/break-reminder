//! MacQuarrie Hall at San José State University, on the lawn south of
//! Paseo de San Carlos: five floors whose long faces are glass between
//! rust piers under green sunshades, over a glazed ground floor on red
//! columns, closed at the paseo end by cream panelled stair towers, the
//! name lettered over a red lattice screen at the entrance.
//!
//! Sources: the outline and height are OpenStreetMap's (way 25774678 and
//! its part 962992420, 20.1 m; © OpenStreetMap contributors, ODbL),
//! simplified to a third of a meter. The rest is by eye from photographs
//! on Wikimedia Commons ("MacQuarrie Hall (San José State University) -
//! DSC03943", "MacQuarrie Hall, San José State University (2006)",
//! "Campus Building (5367672208)"), for shape and color only.

use super::kit::{bearing, rect, stations, Finish, Kit};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const MACQUARRIE_HALL: Landmark = Landmark {
    name: "MacQuarrie Hall",
    // The middle of the building.
    at: (37.333507, -121.881810),
    // With four small outlines on its lawn that the map has from before the
    // lawn was laid out.
    replaces: &[
        Replace::Named("MacQuarrie Hall"),
        Replace::Containing(37.333514, -121.882359),
        Replace::Containing(37.333558, -121.882212),
        Replace::Containing(37.333584, -121.882154),
        Replace::Containing(37.333435, -121.882083),
    ],
    bounds: [[-29.0, -1.5, -34.0], [29.0, 23.0, 32.0]],
    build,
};

/// The cream precast panels of the end towers, the floor edges and the
/// parapet.
const CREAM: Finish = Finish::Paint(0xDCD2C0, 0.8, 0.0);
/// Blue-grey glass.
const GLASS: Finish = Finish::Paint(0x4A5966, 0.1, 0.6);
/// The rust-red piers between the bays and the red columns under them.
const RUST: Finish = Finish::Paint(0xA65A3E, 0.7, 0.0);
const RED: Finish = Finish::Paint(0xB8392C, 0.5, 0.1);
/// The green louvred sunshades over each floor's windows.
const SHADES: Finish = Finish::Slats(0x87A396, 0.5, 0.4);
/// Mullions and the lettering's metal.
const METAL: Finish = Finish::Paint(0x5E6266, 0.4, 0.6);
const LETTERS: Finish = Finish::Paint(0x4A4540, 0.4, 0.5);
/// The red-brown concrete lattice screen at the entrance.
const LATTICE: Finish = Finish::Slats(0x7E3A2C, 0.8, 0.0);
const ROOF: Finish = Finish::Deck(0);

/// The ground floor's top, the floors above it and the roof.
const GROUND: f64 = 4.4;
const FLOOR: f64 = 3.7;
const EAVES: f64 = 19.2;
const TOP: f64 = 20.1;

fn build(kit: &mut Kit) {
    kit.body.extrude(&OUTLINE, 0.0, TOP, CREAM, ROOF);
    // The stair tower at the paseo end rises past the roof.
    kit.body.extrude(&STAIR_TOWER, 0.0, 22.4, CREAM, ROOF);
    kit.solid(&OUTLINE);
    // The long faces: the south-west one on the lawn toward 4th Street,
    // whose ground floor stands on red columns, and the north-east one.
    long_face(kit, [[-0.4, 28.7], [-26.5, -15.1]], [3.0, 6.5], true);
    long_face(kit, [[0.0, -30.8], [26.0, 13.0]], [6.5, 3.0], false);
    paseo_end(kit);
}

/// A long face from `a` to `b`, the building on its left: glass between
/// floor edges from `ends` m in from each end, mullions, piers, and a
/// sunshade over each floor's windows; the ground floor's glass, on red
/// columns if `columns`.
fn long_face(kit: &mut Kit, [a, b]: [[f64; 2]; 2], ends: [f64; 2], columns: bool) {
    let (pa, pb) = (DVec2::from(a), DVec2::from(b));
    let along = (pb - pa).normalize();
    let out = outward(along);
    let (start, end) = (pa + along * ends[0], pb - along * ends[1]);
    let facing = bearing([0.0, 0.0], out.to_array());
    let strip = |from: f64, to: f64| -> Vec<[f64; 2]> {
        [
            start + out * from,
            end + out * from,
            end + out * to,
            start + out * to,
        ]
        .map(|p| p.to_array())
        .to_vec()
    };
    let b = &mut kit.body;
    // The ground floor's glass, then a band of glass on each floor above,
    // just proud of the cream, which shows between them as floor edges.
    b.extrude(&strip(-0.1, 0.12), 0.2, GROUND - 0.5, GLASS, GLASS);
    for k in 0..4 {
        let sill = GROUND + FLOOR * f64::from(k) + 0.55;
        b.extrude(&strip(-0.1, 0.12), sill, sill + FLOOR - 0.55, GLASS, GLASS);
    }

    let f = &mut kit.fine;
    let line = [start.to_array(), end.to_array()];
    // Mullions every 1.4 m, piers every bay, sunshades at each head.
    for p in stations(&line, 1.4) {
        let q = DVec2::from(p) + out * 0.16;
        f.extrude(
            &rect(q.to_array(), [0.08, 0.1], facing),
            0.2,
            EAVES,
            METAL,
            METAL,
        );
    }
    let piers: Vec<[f64; 2]> = stations(&line, 5.6)
        .into_iter()
        .map(|p| (DVec2::from(p) + out * 0.4).to_array())
        .collect();
    for &q in &piers {
        f.extrude(&rect(q, [0.8, 0.6], facing), GROUND, EAVES, RUST, RUST);
    }
    for k in 1..=4 {
        let head = GROUND + FLOOR * f64::from(k) - 0.2;
        f.extrude(&strip(0.1, 1.0), head - 0.45, head, SHADES, SHADES);
    }
    if columns {
        f.columns(&piers, 0.55, 0.0, GROUND, RED);
        kit.posts(&piers, 0.3);
    }
}

/// The end toward the paseo: the stair towers' blank cream panels, a dark
/// slot of stair landings between them, the name, and the red lattice
/// screen over the entrance beneath it.
fn paseo_end(kit: &mut Kit) {
    // The face of the tower that stands farthest out, from the west.
    let proud = |[a, b]: [[f64; 2]; 2], [from, to]: [f64; 2]| -> (Vec<[f64; 2]>, f64) {
        let (a, b) = (DVec2::from(a), DVec2::from(b));
        let out = outward((b - a).normalize());
        let outline = [a + out * from, b + out * from, b + out * to, a + out * to];
        (
            outline.map(|p| p.to_array()).to_vec(),
            bearing([0.0, 0.0], out.to_array()),
        )
    };
    let tower = [[-20.9, -21.8], [-12.1, -27.0]];
    let (screen, facing) = proud(tower, [-0.05, 0.25]);
    kit.fine.extrude(&screen, 0.0, 4.6, LATTICE, LATTICE);
    let [a, b] = tower.map(DVec2::from);
    let middle = (a + b) / 2.0 + outward((b - a).normalize()) * 0.05;
    kit.fine.letters(
        [middle.x, 6.0, middle.y],
        facing,
        "MAC QUARRIE HALL",
        0.5,
        LETTERS,
    );
    // The slot of stair landings in the recess east of it.
    let (slot, _) = proud([[-11.3, -25.6], [-9.3, -26.8]], [-0.05, 0.1]);
    kit.body.extrude(&slot, 4.0, 18.6, GLASS, GLASS);
}

/// The way out of a face running `along`, with the building on the other
/// side: faces here run with the building to their right seen from above,
/// so out is the perpendicular turned away from it.
fn outward(along: DVec2) -> DVec2 {
    -along.perp()
}

/// The stair tower at the paseo end: the outline's two towers there, 6 m
/// deep.
const STAIR_TOWER: [[f64; 2]; 7] = [
    [-26.3, -17.2],
    [-20.1, -20.4],
    [-20.9, -21.8],
    [-12.1, -27.0],
    [-11.3, -25.6],
    [-8.2, -20.4],
    [-23.2, -12.0],
];
/// Way 25774678, the building, from its south corner.
const OUTLINE: [[f64; 2]; 26] = [
    [25.8, 14.9],
    [18.2, 19.5],
    [18.0, 19.0],
    [15.7, 20.3],
    [16.0, 20.8],
    [7.4, 25.9],
    [6.8, 24.9],
    [4.4, 26.3],
    [5.0, 27.3],
    [1.4, 29.5],
    [0.6, 28.1],
    [-0.4, 28.7],
    [-26.5, -15.1],
    [-25.5, -15.7],
    [-26.3, -17.2],
    [-20.1, -20.4],
    [-20.9, -21.8],
    [-12.1, -27.0],
    [-11.3, -25.6],
    [-9.3, -26.8],
    [-9.5, -27.2],
    [-1.9, -31.7],
    [-1.0, -30.2],
    [-0.0, -30.8],
    [26.0, 13.0],
    [25.0, 13.6],
];
