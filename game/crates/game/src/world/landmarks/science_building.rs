//! The Interdisciplinary Science Building at San José State University
//! (2023), at the west end of Paseo de San Carlos: eight floors wrapped in
//! blue glass behind close-set aluminium fins, its north corner turned to
//! the paseo in a wide curve whose top rises above the roof, over a glazed
//! ground floor; toward MacQuarrie Hall, over an arcade on columns, white
//! panels fill every other bay between the fins from the second floor to
//! the seventh, every other one of those full on each floor and the rest
//! full on some floors and a narrow strip on others, all glass at the top
//! floor and near the curve.
//!
//! Sources: the outline is OpenStreetMap's (way 1078071070; © OpenStreetMap
//! contributors, ODbL), which gives the eight floors; the height is the
//! map's, 46 m to the top of the plant. The university's ISB pages and the
//! architect's give the glass skin; the rest is by eye from photographs of
//! the finished building (the builder's aerial views, 2025) and of its
//! facade going up, for shape and color only; the panels' pattern is read
//! from a photograph of the east face going up and repeated where that
//! photograph does not reach. The ground floor's glass is
//! clear, onto a lit lobby and café; it is painted dark here until the
//! facade shader can show glass from outside.

use super::kit::{bearing, inset, rect, stations, Finish, Kit, Room};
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

/// The curtain wall's blue glass onto the labs, and the clearer glass of
/// the ground floor onto its lobby.
const GLASS: Finish = Finish::Glass {
    room: Room::Lab,
    tint: 0x3C6A8A,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x4A5E68,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// Aluminium: the fins, the floor edges and the screen round the plant.
const ALUMINIUM: Finish = Finish::Paint(0xC4CACE, 0.35, 0.7);
const SCREEN: Finish = Finish::Slats(0xBFC5C8, 0.4, 0.6);
/// The plinth's concrete.
/// The white panels between the fins toward MacQuarrie Hall.
const PANEL: Finish = Finish::Paint(0xE4E6E4, 0.5, 0.1);
const CONCRETE: Finish = Finish::Paint(0xB8B6B0, 0.85, 0.0);
const ROOF: Finish = Finish::Deck(1);

/// The ground floor's top, the floors above it and the roof.
const GROUND: f64 = 5.5;
const FLOOR: f64 = 4.85;
const TOP: f64 = GROUND + 7.0 * FLOOR + 1.0;

fn build(kit: &mut Kit) {
    let ground = ground_floor();
    let b = &mut kit.body;
    b.extrude(&ground, 0.0, GROUND, LOBBY, ROOF);
    b.extrude(&OUTLINE, GROUND, TOP, GLASS, ROOF);
    // The curve's glass rises past the roof toward the north corner.
    b.sloped(&CROWN, TOP, [TOP + 0.5, TOP + 3.5], 329.0, GLASS, ROOF);
    // The plant on the roof behind its screen.
    b.extrude(&PLANT, TOP, 46.0, SCREEN, ROOF);
    kit.solid(&ground);

    // A floor edge at each floor, just proud of the glass; the lowest is
    // the ceiling over the arcade too.
    let edges = inset(&OUTLINE, -0.08);
    for k in 0..8 {
        let y = GROUND + FLOOR * f64::from(k);
        kit.body.extrude(&edges, y - 0.25, y, ALUMINIUM, ALUMINIUM);
    }
    // A concrete plinth under the glass.
    kit.body
        .extrude(&inset(&ground, -0.15), 0.0, 0.3, CONCRETE, CONCRETE);
    arcade(kit);
    // The doors, under canopies but in the arcade: toward the paseo by the
    // curve, toward the lawn on the north-west and toward 4th Street.
    let doors: Vec<(usize, DVec2)> = ENTRANCES
        .iter()
        .map(|&(k, t)| {
            let (a, b, _) = faces()[k];
            (k, a.lerp(b, t))
        })
        .collect();
    // The fins, every 1.5 m round the building from the plinth to the
    // roof, but where the doors are and over the arcade.
    let f = &mut kit.fine;
    for (k, (a, b, out)) in faces().into_iter().enumerate() {
        let facing = bearing([0.0, 0.0], out.to_array());
        for p in stations(&[a.to_array(), b.to_array()], 1.5)
            .into_iter()
            .skip(1)
        {
            let p = DVec2::from(p);
            let from = if ARCADE.contains(&k) {
                GROUND - 0.25
            } else if doors.iter().any(|&(d, at)| d == k && at.distance(p) < 2.2) {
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
        let under = ARCADE.contains(&k);
        let at = if under { at - out * RECESS } else { at };
        let f = &mut kit.fine;
        let [x, z] = (at + out * 0.16).to_array();
        f.doors([x, 0.0, z], facing, [3.0, 2.7], [ALUMINIUM, LOBBY]);
        if !under {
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
}

/// The face toward MacQuarrie Hall: its ground floor stands back behind a
/// row of columns, and white panels of different lengths stand between
/// its fins from the second floor to the seventh.
fn arcade(kit: &mut Kit) {
    let faces = faces();
    let mut columns = Vec::new();
    let mut n = 0;
    for &k in &ARCADE {
        let (a, b, out) = faces[k];
        let facing = bearing([0.0, 0.0], out.to_array());
        let points: Vec<DVec2> = stations(&[a.to_array(), b.to_array()], 1.5)
            .into_iter()
            .map(DVec2::from)
            .collect();
        let bays = points.len() - 1;
        for (j, w) in points.windows(2).enumerate() {
            let bay = n;
            n += 1;
            // White in every other bay, and none in the last bays before
            // the curve.
            if bay % 2 == 1 || (k == ARCADE[ARCADE.len() - 1] && j + PLAIN_BAYS >= bays) {
                continue;
            }
            let white = bay / 2;
            let along = (w[1] - w[0]).normalize();
            for floor in 0..6 {
                let full = white % 2 == 0 || NARROW[(white / 2) % NARROW.len()][floor] == 0;
                let (middle, width) = if full {
                    ((w[0] + w[1]) / 2.0, 1.3)
                } else {
                    (w[0] + along * 0.5, 0.5)
                };
                let q = (middle + out * 0.08).to_array();
                let y = GROUND + FLOOR * floor as f64;
                kit.fine.extrude(
                    &rect(q, [0.06, width], facing),
                    y + 0.06,
                    y + FLOOR - 0.06,
                    PANEL,
                    PANEL,
                );
            }
        }
        // A column every 7 m or so, 0.6 m in from the face.
        let ends = [a + (b - a).normalize(), b - (b - a).normalize()];
        let skip = usize::from(!columns.is_empty());
        columns.extend(
            stations(&ends.map(|p| p.to_array()), 7.0)
                .into_iter()
                .skip(skip)
                .map(|p| (DVec2::from(p) - out * 0.6).to_array()),
        );
    }
    kit.fine.columns(&columns, 0.6, 0.0, GROUND, CONCRETE);
    kit.posts(&columns, 0.3);
}

/// The outline with the arcade's faces set back `RECESS` m, all but a
/// meter at their ends.
fn ground_floor() -> Vec<[f64; 2]> {
    let faces = faces();
    let [first, last] = [ARCADE[0], ARCADE[ARCADE.len() - 1]];
    let (a, b, out) = faces[first];
    let (c, d, end) = faces[last];
    let start = a + (b - a).normalize();
    let stop = d - (d - c).normalize();
    let mut back = vec![start, start - out * RECESS];
    for w in ARCADE.windows(2) {
        // Where two set-back faces meet, mitred.
        let (_, corner, o1) = faces[w[0]];
        let o2 = faces[w[1]].2;
        back.push(corner - (o1 + o2) / (1.0 + o1.dot(o2)) * RECESS);
    }
    back.extend([stop - end * RECESS, stop]);
    OUTLINE[..=first]
        .iter()
        .copied()
        .chain(back.into_iter().map(|p| p.to_array()))
        .chain(OUTLINE[last + 1..].iter().copied())
        .collect()
}

/// The entrances: a face of the outline and how far along it.
const ENTRANCES: [(usize, f64); 3] = [(8, 0.6), (14, 0.5), (19, 0.5)];
/// The faces whose ground floor stands back, and how far.
const ARCADE: [usize; 2] = [7, 8];
const RECESS: f64 = 3.0;
/// The bays at the end of the panelled faces, by the curve, that are all
/// glass.
const PLAIN_BAYS: usize = 4;
/// In the white bays between the full ones, in turn, the floors from the
/// second up where the panel is a narrow strip (1) rather than full (0).
const NARROW: [[u8; 6]; 6] = [
    [1, 1, 0, 0, 1, 0],
    [1, 1, 0, 1, 1, 1],
    [1, 1, 1, 1, 0, 1],
    [1, 1, 1, 0, 0, 1],
    [1, 1, 0, 0, 1, 1],
    [1, 1, 0, 0, 0, 1],
];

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
