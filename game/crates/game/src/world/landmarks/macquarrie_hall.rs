//! MacQuarrie Hall at San José State University, on the lawn south of
//! Paseo de San Carlos: five floors whose long faces are glass between
//! rust piers under green sunshades, over a glazed ground floor on red
//! columns toward the lawn and with the piers run down to the ground
//! toward the café terrace, closed at both ends by stair towers of cream
//! precast panels, their joints showing, with dark slots of landings
//! between them, the name lettered over a screen of dark brown blocks at
//! the paseo entrance.
//!
//! Sources: the outline and height are OpenStreetMap's (way 25774678 and
//! its part 962992420, 20.1 m; © OpenStreetMap contributors, ODbL),
//! simplified to a third of a meter. The rest is by eye from photographs
//! on Wikimedia Commons ("MacQuarrie Hall (San José State University) -
//! DSC03943", "MacQuarrie Hall, San José State University (2006)",
//! "Campus Building (5367672208)"), for shape and color only. No
//! photograph of the east face or the south end was found: the terrace
//! doors stand where the university's building access map (2017) marks a
//! door, by OpenStreetMap's café terrace (way 762193694), and the south
//! end's slots in the notches its outline has.

use super::kit::{bearing, rect, stations, Finish, Kit, Room};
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
/// The same panels on the walls, two to a floor, their joints showing.
const PANELS: Finish = Finish::Panels {
    rgb: 0xDCD2C0,
    size: [1.5, 1.85],
    joint: 0.03,
    tone: 0.4,
};
/// Blue-grey glass onto classrooms; on the ground floor onto the lobby
/// toward the lawn and the café toward the terrace, and in the end slots
/// onto the stairs.
const GLASS: Finish = Finish::Glass {
    room: Room::Classroom,
    tint: 0x4A5966,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
const CAFE: Finish = Finish::Glass {
    room: Room::Dining,
    tint: 0x4A5966,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
const STAIRS: Finish = Finish::Glass {
    room: Room::Stair,
    tint: 0x4A5966,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The rust-red piers between the bays and the red columns under them.
const RUST: Finish = Finish::Paint(0xA65A3E, 0.7, 0.0);
const RED: Finish = Finish::Paint(0xB8392C, 0.5, 0.1);
/// The green louvred sunshades over each floor's windows.
const SHADES: Finish = Finish::Slats(0x87A396, 0.5, 0.4);
/// Mullions, door frames and the lettering's metal.
const METAL: Finish = Finish::Paint(0x5E6266, 0.4, 0.6);
const LETTERS: Finish = Finish::Paint(0x3A3632, 0.4, 0.5);
/// The clearer glass of the doors and of the lobby toward the lawn.
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x5A6670,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The white canopy over the doors on the lawn.
const CANOPY: Finish = Finish::Paint(0xECECE6, 0.6, 0.1);
/// The dark brown concrete block screen at the paseo entrance: its
/// shadowed back and the webs of its blocks.
const SCREEN_BACK: Finish = Finish::Paint(0x2E2420, 0.9, 0.0);
const SCREEN: Finish = Finish::Paint(0x5A463B, 0.85, 0.0);
const ROOF: Finish = Finish::Deck(0);

/// The ground floor's top, the floors above it and the roof.
const GROUND: f64 = 4.4;
const FLOOR: f64 = 3.7;
const EAVES: f64 = 19.2;
const TOP: f64 = 20.1;

/// How far the ground floor stands back behind the red columns on the
/// lawn side.
const RECESS: f64 = 2.0;
/// The lawn face, from the south corner to the west.
const LAWN: [[f64; 2]; 2] = [[-0.4, 28.7], [-26.5, -15.1]];
/// The face toward the café terrace, from the north corner to the east.
const TERRACE: [[f64; 2]; 2] = [[0.0, -30.8], [26.0, 13.0]];

fn build(kit: &mut Kit) {
    let ground = ground_floor();
    kit.body.extrude(&ground, 0.0, GROUND, PANELS, ROOF);
    kit.body.extrude(&OUTLINE, GROUND, TOP, PANELS, ROOF);
    // The stair tower at the paseo end rises past the roof.
    kit.body.extrude(&STAIR_TOWER, 0.0, 22.4, PANELS, ROOF);
    kit.solid(&ground);
    kit.solid(&STAIR_TOWER);
    // The long faces: the one on the lawn toward 4th Street, its ground
    // floor set back behind red columns, and the north-east one.
    long_face(kit, LAWN, [3.0, 6.5], RECESS);
    long_face(kit, TERRACE, [6.5, 3.0], 0.0);
    lawn_entrance(kit);
    terrace_entrance(kit);
    paseo_end(kit);
    south_end(kit);
}

/// The doors to the café terrace between this hall and Sweeney Hall,
/// under a white canopy between the piers near the face's north end, where
/// the terrace comes up to the wall.
fn terrace_entrance(kit: &mut Kit) {
    let [n, s] = TERRACE.map(DVec2::from);
    let along = (s - n).normalize();
    let out = outward(along);
    let facing = bearing([0.0, 0.0], out.to_array());
    let at = |u: f64, v: f64| (n + along * u + out * v).to_array();
    let canopy = [at(6.5, 0.0), at(18.4, 0.0), at(18.4, 2.2), at(6.5, 2.2)];
    kit.fine.extrude(&canopy, 3.5, 3.75, CANOPY, CANOPY);
    // Clear of the mullions on the glass, whose faces they would share.
    for u in [9.5, 15.4] {
        door(kit, DVec2::from(at(u, 0.03)), facing, 2.4);
    }
}

/// The end away from the paseo: three cream towers like the paseo end's,
/// a dark slot of stair landings in each notch between them, and a door
/// out of each stair at its foot.
fn south_end(kit: &mut Kit) {
    for notch in [[[18.0, 19.0], [15.7, 20.3]], [[6.8, 24.9], [4.4, 26.3]]] {
        stair_slot(kit, notch);
        let [a, b] = notch.map(DVec2::from);
        let out = outward((b - a).normalize());
        door(kit, (a + b) / 2.0, bearing([0.0, 0.0], out.to_array()), 1.8);
    }
}

/// A dark slot of stair landings from the first floor to the roof on the
/// face from `a` to `b` at the back of a notch: glass just proud of it,
/// and a cream landing across it at each floor.
fn stair_slot(kit: &mut Kit, [a, b]: [[f64; 2]; 2]) {
    let (pa, pb) = (DVec2::from(a), DVec2::from(b));
    let out = outward((pb - pa).normalize());
    let strip = |from: f64, to: f64| -> Vec<[f64; 2]> {
        [
            pa + out * from,
            pb + out * from,
            pb + out * to,
            pa + out * to,
        ]
        .map(|p| p.to_array())
        .to_vec()
    };
    kit.body
        .extrude(&strip(-0.05, 0.1), 4.0, 18.6, STAIRS, STAIRS);
    for k in 1..=4 {
        let y = GROUND + FLOOR * f64::from(k) - 1.85;
        kit.fine
            .extrude(&strip(0.05, 0.25), y, y + 0.2, CREAM, CREAM);
    }
}

/// The outline with the ground floor on the lawn set back `RECESS` m
/// between the glass's ends.
fn ground_floor() -> Vec<[f64; 2]> {
    let [s, w] = LAWN.map(DVec2::from);
    let along = (w - s).normalize();
    let back = -outward(along) * RECESS;
    let (a, b) = (s + along * 3.0, w - along * 6.5);
    let recess = [a, a + back, b + back, b].map(|p| p.to_array());
    OUTLINE[..12]
        .iter()
        .copied()
        .chain(recess)
        .chain(OUTLINE[12..].iter().copied())
        .collect()
}

/// The doors on the lawn under a white canopy, between the red columns.
fn lawn_entrance(kit: &mut Kit) {
    let [s, w] = LAWN.map(DVec2::from);
    let along = (w - s).normalize();
    let out = outward(along);
    let facing = bearing([0.0, 0.0], out.to_array());
    let at = |u: f64, v: f64| (s + along * u + out * v).to_array();
    let canopy = [
        at(12.0, -RECESS),
        at(40.0, -RECESS),
        at(40.0, 2.2),
        at(12.0, 2.2),
    ];
    kit.fine.extrude(&canopy, 3.5, 3.75, CANOPY, CANOPY);
    for u in [18.0, 26.0, 34.0] {
        door(kit, DVec2::from(at(u, -RECESS)), facing, 2.4);
    }
}

/// A pair of glass doors `width` m wide in a metal frame on the wall at
/// `on`, facing `facing`.
fn door(kit: &mut Kit, on: DVec2, facing: f64, width: f64) {
    let at = on + super::kit::dir(facing) * 0.18;
    let size = [width, 2.5];
    kit.fine
        .doors([at.x, 0.0, at.y], facing, size, [METAL, LOBBY]);
}

/// A long face from `a` to `b`: glass between floor edges from `ends` m in
/// from each end, mullions and a transom on each floor, piers, and a
/// sunshade over each floor's windows; the ground floor's glass `recess`
/// m back, behind red columns if it is set back.
fn long_face(kit: &mut Kit, [a, b]: [[f64; 2]; 2], ends: [f64; 2], recess: f64) {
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
    let ground = strip(-recess - 0.1, -recess + 0.12);
    let room = if recess > 0.0 { LOBBY } else { CAFE };
    b.extrude(&ground, 0.2, GROUND - 0.5, room, room);
    for k in 0..4 {
        let sill = GROUND + FLOOR * f64::from(k) + 0.55;
        b.extrude(&strip(-0.1, 0.12), sill, sill + FLOOR - 0.55, GLASS, GLASS);
    }

    let f = &mut kit.fine;
    let line = [start.to_array(), end.to_array()];
    // Mullions every 1.4 m, the ground floor's on its glass; a transom a
    // meter over each sill; piers every bay, sunshades at each head.
    for p in stations(&line, 1.4) {
        for (v, [from, to]) in [(-recess, [0.2, GROUND - 0.5]), (0.0, [GROUND, EAVES])] {
            let q = DVec2::from(p) + out * (v + 0.16);
            f.extrude(
                &rect(q.to_array(), [0.08, 0.1], facing),
                from,
                to,
                METAL,
                METAL,
            );
        }
    }
    for k in 0..4 {
        let transom = GROUND + FLOOR * f64::from(k) + 1.55;
        f.extrude(&strip(0.12, 0.2), transom, transom + 0.08, METAL, METAL);
    }
    // The ground floor's glass as a storefront: a metal base under it and
    // a transom over the doors' heads, behind the mullions.
    let front = strip(-recess + 0.12, -recess + 0.18);
    f.extrude(&front, 0.0, 0.45, METAL, METAL);
    f.extrude(&front, 2.85, 2.95, METAL, METAL);
    let piers: Vec<[f64; 2]> = stations(&line, 5.6)
        .into_iter()
        .map(|p| (DVec2::from(p) + out * 0.4).to_array())
        .collect();
    // Where the ground floor is flush, the piers come down to the ground.
    let foot = if recess > 0.0 { GROUND } else { 0.0 };
    for &q in &piers {
        f.extrude(&rect(q, [0.8, 0.6], facing), foot, EAVES, RUST, RUST);
    }
    for k in 1..=4 {
        let head = GROUND + FLOOR * f64::from(k) - 0.2;
        f.extrude(&strip(0.1, 1.0), head - 0.45, head, SHADES, SHADES);
    }
    if recess > 0.0 {
        f.columns(&piers, 0.55, 0.0, GROUND, RED);
    }
    kit.posts(&piers, 0.3);
}

/// The end toward the paseo: the stair towers' blank cream panels, a dark
/// slot of stair landings between them, the name, and under it the dark
/// block screen and the doors beside it.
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
    let [a, b] = tower.map(DVec2::from);
    let along = (b - a).normalize();
    // The screen over the first three quarters, the doors beyond it.
    let split = (a + (b - a) * 0.72).to_array();
    let (screen, facing) = proud([tower[0], split], [-0.05, 0.1]);
    kit.fine
        .extrude(&screen, 0.0, 4.6, SCREEN_BACK, SCREEN_BACK);
    // The blocks' webs, a grid of 0.45 m squares standing out of it.
    let (s0, s1) = (DVec2::from(tower[0]), DVec2::from(split));
    let width = s0.distance(s1);
    let web = |p: DVec2, size: [f64; 2]| {
        let q = (p + outward(along) * 0.17).to_array();
        rect(q, size, facing)
    };
    let rows = (4.6_f64 / 0.45).round() as u32;
    for k in 0..=rows {
        let y = 4.6 * f64::from(k) / f64::from(rows);
        let bar = web(s0.lerp(s1, 0.5), [0.14, width]);
        kit.fine.extrude(
            &bar,
            (y - 0.05).max(0.0),
            (y + 0.05).min(4.6),
            SCREEN,
            SCREEN,
        );
    }
    let columns = (width / 0.45).round() as u32;
    for k in 0..=columns {
        let p = s0.lerp(s1, f64::from(k) / f64::from(columns));
        kit.fine
            .extrude(&web(p, [0.14, 0.1]), 0.0, 4.6, SCREEN, SCREEN);
    }
    door(kit, a + (b - a) * 0.86, facing, 2.0);
    // The name as the building carries it, with a space, its strokes
    // doubled to read from across the lawn.
    let middle = (a + b) / 2.0 + outward(along) * 0.05;
    for shift in [-0.02, 0.02] {
        let p = middle + along * shift;
        kit.fine
            .letters([p.x, 5.6, p.y], facing, "MAC QUARRIE HALL", 0.55, LETTERS);
    }
    // The slot of stair landings in the recess east of it.
    stair_slot(kit, [[-11.3, -25.6], [-9.3, -26.8]]);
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
