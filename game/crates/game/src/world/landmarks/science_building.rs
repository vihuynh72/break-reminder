//! The Interdisciplinary Science Building at San José State University
//! (Flad Architects, 2023), at the west end of Paseo de San Carlos: eight
//! floors wrapped in blue glass behind close-set aluminium fins, its north
//! corner turned to the paseo in a wide curve whose top rises above the
//! roof, over a glazed ground floor.
//!
//! Sources: the outline is OpenStreetMap's (way 1078071070; © OpenStreetMap
//! contributors, ODbL), which gives the eight floors; the height is the
//! map's, 46 m to the top of the plant. The university's ISB pages and the
//! architect's give the glass skin; the rest is by eye from photographs of
//! the finished building and of its facade going up, for shape and color
//! only.

use super::kit::{bearing, inset, rect, stations, Finish, Kit};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const SCIENCE_BUILDING: Landmark = Landmark {
    name: "Interdisciplinary Science Building",
    // The middle of the building.
    at: (37.33304, -121.88284),
    replaces: &[Replace::Named("Interdisciplinary Science Building")],
    bounds: [[-31.0, -1.5, -32.0], [33.0, 46.5, 38.0]],
    build,
};

/// The curtain wall's blue glass, and the clearer glass of the ground
/// floor.
const GLASS: Finish = Finish::Paint(0x3C6A8A, 0.06, 0.7);
const LOBBY: Finish = Finish::Paint(0x4A5E68, 0.08, 0.5);
/// Aluminium: the fins, the floor edges and the screen round the plant.
const ALUMINIUM: Finish = Finish::Paint(0xC4CACE, 0.35, 0.7);
const SCREEN: Finish = Finish::Slats(0xBFC5C8, 0.4, 0.6);
/// The doors' darker glass and the plinth's concrete.
const DOORS: Finish = Finish::Paint(0x26323A, 0.1, 0.5);
const CONCRETE: Finish = Finish::Paint(0xB8B6B0, 0.85, 0.0);
const ROOF: Finish = Finish::Deck(1);

/// The ground floor's top, the floors above it and the roof.
const GROUND: f64 = 5.5;
const FLOOR: f64 = 4.85;
const TOP: f64 = GROUND + 7.0 * FLOOR + 1.0;

fn build(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&OUTLINE, 0.0, GROUND, LOBBY, ROOF);
    b.extrude(&OUTLINE, GROUND, TOP, GLASS, ROOF);
    // The curve's glass rises past the roof toward the north corner.
    b.sloped(&CROWN, TOP, [TOP + 0.5, TOP + 3.5], 329.0, GLASS, ROOF);
    // The plant on the roof behind its screen.
    b.extrude(&PLANT, TOP, 46.0, SCREEN, ROOF);
    kit.solid(&OUTLINE);

    // A floor edge at each floor, just proud of the glass.
    let edges = inset(&OUTLINE, -0.08);
    for k in 0..8 {
        let y = GROUND + FLOOR * f64::from(k);
        kit.body.extrude(&edges, y - 0.25, y, ALUMINIUM, ALUMINIUM);
    }
    // A concrete plinth under the glass.
    kit.body
        .extrude(&inset(&OUTLINE, -0.15), 0.0, 0.3, CONCRETE, CONCRETE);
    // The doors, under canopies: toward the paseo by the curve, toward
    // the lawn on the north-west and toward 4th Street.
    let doors: Vec<(usize, DVec2)> = ENTRANCES
        .iter()
        .map(|&(k, t)| {
            let (a, b, _) = faces()[k];
            (k, a.lerp(b, t))
        })
        .collect();
    // The fins, every 1.5 m round the building from the plinth to the
    // roof, but where the doors are.
    let f = &mut kit.fine;
    for (k, (a, b, out)) in faces().into_iter().enumerate() {
        let facing = bearing([0.0, 0.0], out.to_array());
        for p in stations(&[a.to_array(), b.to_array()], 1.5)
            .into_iter()
            .skip(1)
        {
            let p = DVec2::from(p);
            let from = if doors.iter().any(|&(d, at)| d == k && at.distance(p) < 2.2) {
                3.9
            } else {
                0.3
            };
            let q = (p + out * 0.2).to_array();
            f.extrude(
                &rect(q, [0.4, 0.12], facing),
                from,
                TOP,
                ALUMINIUM,
                ALUMINIUM,
            );
        }
    }
    for (k, at) in doors {
        let (_, _, out) = faces()[k];
        let facing = bearing([0.0, 0.0], out.to_array());
        let f = &mut kit.fine;
        let frame = (at + out * 0.1).to_array();
        f.extrude(
            &rect(frame, [0.12, 3.4], facing),
            0.0,
            3.0,
            ALUMINIUM,
            ALUMINIUM,
        );
        let leaves = (at + out * 0.18).to_array();
        f.extrude(&rect(leaves, [0.06, 3.0], facing), 0.05, 2.75, DOORS, DOORS);
        let middle = (at + out * 0.23).to_array();
        f.extrude(
            &rect(middle, [0.06, 0.1], facing),
            0.05,
            2.75,
            ALUMINIUM,
            ALUMINIUM,
        );
        let canopy = (at + out * 1.1).to_array();
        f.extrude(
            &rect(canopy, [2.2, 4.6], facing),
            3.6,
            3.85,
            ALUMINIUM,
            ALUMINIUM,
        );
    }
}

/// The entrances: a face of the outline and how far along it.
const ENTRANCES: [(usize, f64); 3] = [(8, 0.6), (14, 0.5), (19, 0.5)];

/// Each face of the outline, from its first corner to its second, with
/// the way out of it.
fn faces() -> Vec<(DVec2, DVec2, DVec2)> {
    let n = OUTLINE.len();
    // The outline runs anticlockwise on the map, so out is the
    // perpendicular.
    (0..n)
        .map(|k| {
            let (a, b) = (DVec2::from(OUTLINE[k]), DVec2::from(OUTLINE[(k + 1) % n]));
            (a, b, (b - a).normalize().perp())
        })
        .collect()
}

/// Way 1078071070, the building, from its south corner on 4th Street's
/// side round by the east.
const OUTLINE: [[f64; 2]; 20] = [
    [0.9, 36.2],
    [16.3, 27.0],
    [14.8, 24.5],
    [17.3, 23.0],
    [19.2, 26.3],
    [31.0, 19.2],
    [29.0, 16.0],
    [25.6, 18.1],
    [11.2, -6.0],
    [0.5, -27.7],
    [-1.0, -29.6],
    [-3.2, -30.6],
    [-5.6, -30.5],
    [-7.9, -29.4],
    [-18.7, -20.3],
    [-27.6, -16.3],
    [-29.5, -14.6],
    [-29.6, -12.5],
    [-29.0, -10.9],
    [-21.7, -1.9],
];
/// The north end of the roof, over the curve.
const CROWN: [[f64; 2]; 8] = [
    [6.0, -16.5],
    [0.5, -27.7],
    [-1.0, -29.6],
    [-3.2, -30.6],
    [-5.6, -30.5],
    [-7.9, -29.4],
    [-18.7, -20.3],
    [-10.0, -12.0],
];
/// The plant and its screen, set back on the roof.
const PLANT: [[f64; 2]; 4] = [[-6.0, 2.0], [6.0, -5.0], [14.0, 9.0], [2.0, 16.0]];
