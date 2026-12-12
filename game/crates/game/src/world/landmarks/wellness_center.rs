//! The Student Wellness Center of San José State University (Ratcliff,
//! 2015), on the north-west corner of Paseo de San Carlos and Paseo de
//! César Chávez: three floors of glass and grey metal panels over a glazed
//! ground floor with a thin crimson transom. Crimson-framed glass boxes
//! stand out on the first floor at its south-east corner and on the paseo,
//! under a glass rail and a deep crimson eave. Along Paseo de César Chávez
//! the face runs on as a flush glazed stretch between crimson bands, a grey
//! panel tower, a two-storey crimson portal round the entrance with STUDENT
//! WELLNESS CENTER in white on the canopy over its doors, and a beige block
//! with narrow windows. A banded stair tower stands at the south-west
//! corner.
//!
//! Sources: the outline is OpenStreetMap's way 411545037 (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter; three floors and its
//! height, 17.3 m to the tower's top, are the map's. Which face runs along
//! the paseo's palms, and where the portal stands, are by eye from USGS
//! aerial imagery (public domain). The boxes, the portal, the canopy and
//! its lettering, the doors and the colors are by eye from the architect's
//! photographs of the building and the university's photograph of its
//! entrance, measured against the doors, for shape and color only.
//!
//! Colors meant, for when the facade shader is retuned: panels a mid cool
//! grey (#B4B9BE) with darker blocks (#7F868D), crimson #8F1D2C, beige
//! #CDBFA6, clear aluminium frames.

use super::kit::{dir, rect, stations, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const WELLNESS_CENTER: Landmark = Landmark {
    name: "Student Wellness Center",
    // The middle of OpenStreetMap's outline.
    at: (37.334806, -121.881256),
    replaces: &[Replace::Named("Student Wellness Center")],
    bounds: [[-36.0, -1.5, -40.0], [36.0, 18.0, 40.0]],
    build,
};

/// The grey metal panels, and the darker blocks and bands among them.
const PANEL: Finish = Finish::Panels {
    rgb: 0xA4AAB0,
    size: [1.5, 0.8],
    joint: 0.015,
    tone: 0.3,
};
const BAND: Finish = Finish::Paint(0x7F868D, 0.5, 0.3);
const BEIGE: Finish = Finish::Paint(0xCDBFA6, 0.7, 0.1);
/// The upper floors' glass, onto offices.
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x4F6474,
    floor: 4.8,
    ground: 4.6,
};
/// The ground floor's glass and the entrance wall's, onto the lobby.
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x4F6474,
    floor: 4.8,
    ground: 4.6,
};
/// The doors' glass, darker than the walls' because the lobby behind it
/// is in shade.
const DOOR: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2F3A42,
    floor: 4.8,
    ground: 4.6,
};
/// The maroon brick-red walls and bands, greyer than they look because
/// the sun here warms them.
const MAROON: Finish = Finish::Paint(0x965C50, 0.75, 0.0);
/// Clear aluminium frames and mullions.
const METAL: Finish = Finish::Paint(0xB9BEC2, 0.35, 0.7);
const RAIL: Finish = Finish::Paint(0x9FB4BF, 0.05, 0.6);
/// Window frames drawn flat on the glass, fading into it far off.
const FRAME_INK: Finish = Finish::Ink {
    rgb: 0xB9BEC2,
    under: 0x4F6474,
    rough: 0.35,
    metal: 0.7,
};
/// The service doors' painted steel.
const STEEL: Finish = Finish::Paint(0x8C9398, 0.5, 0.4);
const LETTERS: Finish = Finish::Paint(0xF2F2EE, 0.6, 0.0);
const ROOF: Finish = Finish::Deck(0);
const LOUVRE: Finish = Finish::Slats(0x8C9398, 0.5, 0.4);

/// The campus grid toward 10th Street.
const ALONG: f64 = 58.6;
/// The floors: the ground floor's top, the first floor's, the roof and
/// the towers' tops.
const GROUND: f64 = 4.6;
const FIRST: f64 = 9.4;
const ROOF_TOP: f64 = 14.6;
const TOWER_TOP: f64 = 17.3;
const PANEL_TOP: f64 = 16.2;
/// How far the boxes stand out, and the eave over them.
const BOX: f64 = 1.4;
const EAVE: f64 = 2.2;

/// The point `u` m toward 10th Street and `v` m toward San Salvador Street
/// from OpenStreetMap's middle.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * u + dir(ALONG + 90.0) * v;
    [p.x, p.y]
}

/// A face of the outline from `a` to `b`, given as [u, v] in the
/// outline's order, which keeps the building on its left seen from above.
struct Face {
    a: DVec2,
    along: DVec2,
    out: DVec2,
    length: f64,
}

impl Face {
    fn new(a: [f64; 2], b: [f64; 2]) -> Self {
        let (a, b) = (DVec2::from(a), DVec2::from(b));
        let along = (b - a).normalize();
        Self {
            a,
            along,
            out: along.perp(),
            length: a.distance(b),
        }
    }

    /// The point `s` m along the face from its start and `d` m out of it.
    fn point(&self, s: f64, d: f64) -> [f64; 2] {
        let p = self.a + self.along * s + self.out * d;
        at(p.x, p.y)
    }

    /// The outline over `s` along the face and `d` out of it.
    fn strip(&self, [s0, s1]: [f64; 2], [d0, d1]: [f64; 2]) -> Vec<[f64; 2]> {
        vec![
            self.point(s0, d0),
            self.point(s1, d0),
            self.point(s1, d1),
            self.point(s0, d1),
        ]
    }

    /// The bearing the face looks.
    fn facing(&self) -> f64 {
        ALONG + self.out.y.atan2(self.out.x).to_degrees()
    }
}

fn build(kit: &mut Kit) {
    let outline: Vec<[f64; 2]> = PLAN.iter().map(|&[u, v]| at(u, v)).collect();
    kit.body.extrude(&outline, 0.0, ROOF_TOP, PANEL, ROOF);
    kit.solid(&outline);
    let [s1, s2, e1, e2, e4, e5] = FACES.map(|[a, b]| Face::new(a, b));

    // The banded stair tower at the south-west corner, and the panel tower
    // on Paseo de César Chávez, both just proud of the walls.
    let tower = s1.strip([-0.02, 7.2], [-7.2, 0.02]);
    kit.body.extrude(&tower, 0.0, TOWER_TOP, PANEL, ROOF);
    for y in [5.6, 10.2, 14.8] {
        let band = s1.strip([-0.05, 7.25], [-7.25, 0.05]);
        kit.fine.extrude(&band, y, y + 0.9, BAND, BAND);
    }
    door(kit, &s1, 3.0, 1.0, PANEL);
    let panels = e4.strip([0.0, e4.length], [-5.0, 0.02]);
    kit.body.extrude(&panels, 0.0, PANEL_TOP, PANEL, ROOF);
    for (s, y) in [
        ([0.0, 3.2], [2.4, 4.0]),
        ([3.2, 8.0], [5.6, 7.2]),
        ([0.0, 4.8], [8.8, 10.4]),
        ([4.8, 8.0], [12.0, 13.6]),
    ] {
        kit.fine
            .extrude(&e4.strip(s, [0.0, 0.06]), y[0], y[1], BAND, BAND);
    }

    // The boxes: one on the paseo east of the stair tower, one wrapping
    // the south-east corner. Doors open between the columns.
    for (face, span, wraps, entrance) in [
        (&s1, [7.2, s1.length], [false, false], 10.2),
        (&s2, [0.0, s2.length], [false, true], 3.7),
        (&e1, [0.0, e1.length], [true, false], 4.0),
    ] {
        glass_box(kit, face, span, wraps);
        storefront(kit, face, span);
        glass_doors(kit, face, entrance);
    }
    flush(kit, &e2);
    portal(kit, &e5);
    back(kit);
}

/// The faces away from the paseos, toward the Central Classroom Building
/// and Dwight Bentel Hall: a band of office windows on each upper floor,
/// office windows and a pair of glass doors on the ground floor to the
/// north, and a steel service door and a louvre to the west.
fn back(kit: &mut Kit) {
    let north = Face::new(PLAN[0], PLAN[1]);
    let west = [Face::new(PLAN[1], PLAN[2]), Face::new(PLAN[3], PLAN[4])];
    for face in std::iter::once(&north).chain(&west) {
        let span = [1.2, face.length - 1.2];
        for [from, to] in [[GROUND + 0.9, FIRST - 0.5], [FIRST + 0.9, ROOF_TOP - 1.4]] {
            band(kit, face, span, [from, to]);
        }
    }
    band(kit, &north, [9.0, north.length - 2.0], [0.9, 2.7]);
    glass_doors(kit, &north, 6.0);
    door(kit, &west[1], 6.0, 1.0, STEEL);
    let louvre = west[1].strip([9.0, 11.4], [0.0, 0.08]);
    kit.fine.extrude(&louvre, 0.6, 2.4, LOUVRE, LOUVRE);
}

/// A band of glass over `span` along `face`, from `from` to `to` m up, its
/// frames flat on it every 1.5 m.
fn band(kit: &mut Kit, face: &Face, [s0, s1]: [f64; 2], [from, to]: [f64; 2]) {
    let f = &mut kit.fine;
    f.extrude(&face.strip([s0, s1], [-0.03, 0.06]), from, to, GLASS, GLASS);
    let facing = face.facing();
    let right = dir(facing - 90.0);
    let a = DVec2::from(face.point(s0, 0.08));
    let u = |s: f64| (DVec2::from(face.point(s, 0.08)) - a).dot(right);
    let bays = ((s1 - s0) / 1.5).round().max(1.0) as usize;
    let mut lines: Vec<[[f64; 2]; 2]> = (0..=bays)
        .map(|k| {
            let x = u(s0 + (s1 - s0) * k as f64 / bays as f64);
            [[x, from], [x, to]]
        })
        .collect();
    lines.extend([from, to].map(|y| [[0.0, y], [u(s1), y]]));
    f.strokes([a.x, 0.0, a.y], facing, &lines, 0.08, FRAME_INK);
}

/// A crimson-framed glass box standing `BOX` m out of `face` over `span`
/// on the first floor, the floor above it glazed behind a glass rail on
/// its top under a deep crimson eave, and grey columns under it. `wraps`
/// says which ends turn a corner onto the next box: the start meets the
/// previous face's box, which fills the corner; the end fills it.
fn glass_box(kit: &mut Kit, face: &Face, [s0, s1]: [f64; 2], wraps: [bool; 2]) {
    let span = [s0, s1];
    // How far past the span a part reaches at each end: round the corner
    // by its depth where the box wraps, not at all where it ends.
    let reach = |depth: f64, fill: bool| -> [f64; 2] {
        let past = |w: bool| if w { depth } else { 0.0 };
        if fill {
            [s0, s1 + past(wraps[1])]
        } else {
            [s0 - past(wraps[0]), s1 + past(wraps[1])]
        }
    };
    let b = &mut kit.body;
    for [from, to] in [[GROUND, GROUND + 0.7], [FIRST - 0.6, FIRST]] {
        let fascia = face.strip(reach(BOX, true), [0.0, BOX]);
        b.extrude(&fascia, from, to, MAROON, MAROON);
    }
    b.extrude(
        &face.strip(reach(EAVE, true), [0.0, EAVE]),
        ROOF_TOP - 0.8,
        ROOF_TOP,
        MAROON,
        MAROON,
    );
    let f = &mut kit.fine;
    for (wrap, s) in wraps.into_iter().zip([s0, s1 - 0.35]) {
        if !wrap {
            f.extrude(
                &face.strip([s, s + 0.35], [0.0, BOX]),
                GROUND + 0.7,
                FIRST - 0.6,
                MAROON,
                MAROON,
            );
        }
    }
    let glass = reach(BOX - 0.12, false);
    f.extrude(
        &face.strip(glass, [BOX - 0.2, BOX - 0.12]),
        GROUND + 0.7,
        FIRST - 0.6,
        GLASS,
        GLASS,
    );
    f.extrude(
        &face.strip(glass, [BOX - 0.12, BOX - 0.06]),
        GROUND + 1.55,
        GROUND + 1.62,
        METAL,
        METAL,
    );
    mullions(f, face, glass, BOX - 0.12, [GROUND + 0.7, FIRST - 0.6]);
    // The top floor's glass, and the rail on the box in front of it.
    f.extrude(
        &face.strip(span, [-0.03, 0.05]),
        FIRST + 0.3,
        ROOF_TOP - 0.8,
        GLASS,
        GLASS,
    );
    mullions(f, face, span, 0.05, [FIRST + 0.3, ROOF_TOP - 0.8]);
    let rail = reach(BOX - 0.09, false);
    f.extrude(
        &face.strip(rail, [BOX - 0.15, BOX - 0.09]),
        FIRST,
        FIRST + 1.05,
        RAIL,
        RAIL,
    );
    f.extrude(
        &face.strip(rail, [BOX - 0.17, BOX - 0.07]),
        FIRST + 1.05,
        FIRST + 1.12,
        METAL,
        METAL,
    );
    // Grey columns under the box, clear of the glass.
    let line = [face.point(s0 + 1.0, 0.75), face.point(s1 - 1.0, 0.75)];
    let columns = stations(&line, 5.0);
    for &c in &columns {
        kit.fine.extrude(
            &rect(c, [0.45, 0.45], face.facing()),
            0.0,
            GROUND,
            PANEL,
            PANEL,
        );
    }
    kit.posts(&columns, 0.3);
}

/// Upright mullions every 1.5 m or so over `span`, standing `d` m out
/// from `from` to `to` m up.
fn mullions(f: &mut Shapes, face: &Face, [s0, s1]: [f64; 2], d: f64, [from, to]: [f64; 2]) {
    let bays = ((s1 - s0) / 1.5).round().max(1.0) as usize;
    for k in 0..=bays {
        let s = s0 + (s1 - s0) * k as f64 / bays as f64;
        let bar = face.strip([s - 0.04, s + 0.04], [d, d + 0.07]);
        f.extrude(&bar, from, to, METAL, METAL);
    }
}

/// The glazed ground floor over `span`: glass to the head, mullions, the
/// thin crimson transom band over the doors and an aluminium head.
fn storefront(kit: &mut Kit, face: &Face, span: [f64; 2]) {
    let f = &mut kit.fine;
    let top = GROUND - 0.15;
    f.extrude(&face.strip(span, [-0.03, 0.05]), 0.0, top, LOBBY, LOBBY);
    mullions(f, face, span, 0.05, [0.0, top]);
    f.extrude(&face.strip(span, [0.05, 0.14]), 2.4, 2.6, MAROON, MAROON);
    f.extrude(&face.strip(span, [0.05, 0.12]), top, GROUND, METAL, METAL);
}

/// A pair of glass doors at `s` along `face`, in an aluminium frame under
/// the transom band.
fn glass_doors(kit: &mut Kit, face: &Face, s: f64) {
    let [x, z] = face.point(s, 0.1);
    kit.fine
        .doors([x, 0.0, z], face.facing(), [2.1, 2.3], [METAL, DOOR]);
}

/// A single solid leaf `width` m wide at `s` along `face`, in an aluminium
/// frame.
fn door(kit: &mut Kit, face: &Face, s: f64, width: f64, leaf: Finish) {
    let f = &mut kit.fine;
    let h = width / 2.0;
    // The frame stops under the transom band.
    f.extrude(
        &face.strip([s - h - 0.1, s + h + 0.1], [-0.03, 0.14]),
        0.0,
        2.4,
        METAL,
        METAL,
    );
    f.extrude(
        &face.strip([s - h, s + h], [0.14, 0.2]),
        0.03,
        2.32,
        leaf,
        leaf,
    );
    let [x, z] = face.point(s, 0.17);
    f.door_drawn([x, 0.0, z], face.facing(), width);
}

/// The flush stretch on Paseo de César Chávez: the two floors above glazed
/// between crimson bands and end fins under a beige parapet, over the
/// glazed ground floor.
fn flush(kit: &mut Kit, face: &Face) {
    let all = [0.0, face.length];
    storefront(kit, face, all);
    let f = &mut kit.fine;
    for [from, to] in [[GROUND + 0.6, FIRST - 0.3], [FIRST + 0.3, ROOF_TOP - 1.2]] {
        f.extrude(&face.strip(all, [-0.03, 0.05]), from, to, GLASS, GLASS);
        mullions(f, face, all, 0.05, [from, to]);
    }
    for [from, to] in [[GROUND - 0.1, GROUND + 0.6], [FIRST - 0.3, FIRST + 0.3]] {
        let band = face.strip([-0.2, face.length + 0.2], [-0.03, 0.16]);
        f.extrude(&band, from, to, MAROON, MAROON);
    }
    for s in [[-0.2, 0.3], [face.length - 0.3, face.length + 0.2]] {
        f.extrude(
            &face.strip(s, [-0.03, 0.2]),
            GROUND,
            ROOF_TOP - 1.2,
            MAROON,
            MAROON,
        );
    }
    f.extrude(
        &face.strip(all, [-0.03, 0.06]),
        ROOF_TOP - 1.2,
        ROOF_TOP,
        BEIGE,
        BEIGE,
    );
}

/// The entrance on Paseo de César Chávez: a crimson portal two floors
/// high and past the roof round a glass wall, the canopy with the name
/// over a pair of glass doors, and the beige block north of it with its
/// narrow windows, all over a glazed ground floor.
fn portal(kit: &mut Kit, face: &Face) {
    const LEGS: [f64; 2] = [0.3, 7.3];
    const NAME: f64 = 3.8;
    let b = &mut kit.body;
    for s in [[LEGS[0], LEGS[0] + 0.6], [LEGS[1] - 0.6, LEGS[1]]] {
        b.extrude(
            &face.strip(s, [-0.03, 0.45]),
            0.0,
            PANEL_TOP,
            MAROON,
            MAROON,
        );
    }
    b.extrude(
        &face.strip(LEGS, [-0.03, 0.45]),
        ROOF_TOP,
        PANEL_TOP,
        MAROON,
        MAROON,
    );
    // The canopy, its front the name's band.
    let canopy = face.strip([LEGS[0] + 0.6, face.length - 0.8], [0.0, 1.6]);
    b.extrude(&canopy, 3.6, 4.5, MAROON, MAROON);
    let inside = [LEGS[0] + 0.6, LEGS[1] - 0.6];
    let f = &mut kit.fine;
    f.extrude(
        &face.strip(inside, [-0.03, 0.05]),
        GROUND,
        ROOF_TOP,
        LOBBY,
        LOBBY,
    );
    mullions(f, face, inside, 0.05, [GROUND, ROOF_TOP]);
    f.extrude(
        &face.strip(inside, [0.05, 0.13]),
        FIRST - 0.15,
        FIRST + 0.15,
        METAL,
        METAL,
    );
    let beige = [LEGS[1], face.length];
    f.extrude(
        &face.strip(beige, [-0.03, 0.05]),
        GROUND,
        ROOF_TOP,
        BEIGE,
        BEIGE,
    );
    for s in [9.6, 12.4, 15.2] {
        for [from, to] in [[GROUND + 0.6, FIRST - 0.3], [FIRST + 0.4, ROOF_TOP - 0.9]] {
            f.extrude(
                &face.strip([s - 0.5, s + 0.5], [0.0, 0.1]),
                from - 0.08,
                to + 0.08,
                BAND,
                BAND,
            );
            f.extrude(
                &face.strip([s - 0.42, s + 0.42], [0.06, 0.14]),
                from,
                to,
                GLASS,
                GLASS,
            );
        }
    }
    storefront(kit, face, [LEGS[0] + 0.6, face.length - 0.8]);
    glass_doors(kit, face, NAME);
    // The name, its strokes doubled to read from across the paseo.
    let facing = face.facing();
    for shift in [-0.015, 0.015] {
        let [x, z] = face.point(NAME + shift, 1.62);
        kit.fine.letters(
            [x, 3.9, z],
            facing,
            "STUDENT WELLNESS CENTER",
            0.32,
            LETTERS,
        );
    }
}

/// Way 411545037, as corners toward 10th Street and toward San Salvador
/// Street from its middle.
const PLAN: [[f64; 2]; 18] = [
    [8.8, -30.5],
    [-20.6, -30.9],
    [-20.8, -1.0],
    [-23.9, -1.3],
    [-24.2, 27.2],
    [-7.0, 27.2],
    [-6.9, 30.6],
    [5.9, 30.5],
    [5.9, 17.6],
    [4.3, 17.5],
    [4.5, 1.8],
    [8.0, 1.9],
    [8.0, -2.6],
    [9.0, -2.6],
    [9.0, -10.6],
    [7.8, -10.6],
    [8.0, -27.8],
    [8.9, -27.7],
];

/// The faces on the paseos, from the outline: on Paseo de San Carlos the
/// stretch with the stair tower and the box at the corner; on Paseo de
/// César Chávez the box, the flush stretch, the panel tower and the
/// entrance.
const FACES: [[[f64; 2]; 2]; 6] = [
    [PLAN[4], PLAN[5]],
    [PLAN[6], PLAN[7]],
    [PLAN[7], PLAN[8]],
    [PLAN[9], PLAN[10]],
    [PLAN[13], PLAN[14]],
    [PLAN[15], PLAN[16]],
];
