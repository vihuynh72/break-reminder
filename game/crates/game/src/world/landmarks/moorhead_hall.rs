//! Dudley Moorhead Hall, on San José State's north edge along East San
//! Fernando Street: three floors of tan stucco round a courtyard open to the
//! east. Ribbon windows in orange frames run along every floor of its long
//! faces under deep louvred sunshades; stair blocks stand out at the wings'
//! ends, the one on the walk to Hugh Gillis Hall with a tall glazed slot
//! over glass doors and the hall's name beside it.
//!
//! Sources: the outline is OpenStreetMap's way 25774770, 10.7 m tall (©
//! OpenStreetMap contributors, ODbL), simplified to half a meter. The rest
//! is by eye from the photograph "Dudley Moorhead Hall (San José State
//! University) - DSC03892" on Wikimedia Commons, for shape and color only.

use super::kit::{dir, inset, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const MOORHEAD_HALL: Landmark = Landmark {
    name: "Dudley Moorhead Hall",
    // The middle of the outline.
    at: (37.336416, -121.883719),
    // The map's outline has no name: a point in the west wing, as the
    // middle falls in the courtyard.
    replaces: &[Replace::Containing(37.336302, -121.883963)],
    bounds: [[-47.0, -1.5, -38.0], [44.0, 13.0, 52.0]],
    build,
};

/// Golden tan stucco, greyer than it looks because the sun warms it.
const STUCCO: Finish = Finish::Paint(0xCCB293, 0.9, 0.0);
/// The louvred sunshades.
const LOUVRES: Finish = Finish::Slats(0xD2D4D2, 0.6, 0.2);
/// The orange window frames.
const FRAME: Finish = Finish::Paint(0xA9552E, 0.6, 0.0);
/// The glass, onto classrooms and offices.
const GLASS: Finish = Finish::Glass {
    room: Room::Classroom,
    tint: 0x2E373C,
    floor: 3.5,
    ground: 3.5,
};
/// The entrance's stair behind its slot of glass, the lobby behind its
/// doors, and the doors' silver frames.
const STAIR_GLASS: Finish = Finish::Glass {
    room: Room::Stair,
    tint: 0x2E373C,
    floor: 3.5,
    ground: 3.5,
};
const DOOR_GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2E373C,
    floor: 3.5,
    ground: 3.5,
};
const METAL: Finish = Finish::Paint(0xBFC3C5, 0.35, 0.6);
const LETTERS: Finish = Finish::Paint(0xEDEBE4, 0.5, 0.0);
/// The pale grey membrane of the flat roof.
const ROOF: Finish = Finish::Paint(0xC4C5C1, 0.9, 0.0);

/// The bearing of San Fernando Street, toward 10th Street.
const EAST: f64 = 59.5;
const NORTH: f64 = EAST - 90.0;
const WEST: f64 = EAST + 180.0;
const SOUTH: f64 = EAST + 90.0;

/// The roof, the stair blocks' roofs and the floors.
const TOP: f64 = 10.7;
const STAIR_TOP: f64 = 11.6;
const FLOORS: [f64; 3] = [0.0, 3.5, 7.0];

/// Way 25774770 as [a, b]: a m toward 10th Street, b toward San Fernando
/// Street, from the middle.
const OUTLINE: [[f64; 2]; 22] = [
    [-34.9, -36.0],
    [-35.0, 14.6],
    [-37.1, 14.6],
    [-37.1, 23.3],
    [-33.4, 23.3],
    [-33.4, 25.3],
    [23.2, 25.3],
    [23.2, 23.8],
    [27.0, 23.8],
    [27.0, 15.1],
    [23.2, 15.1],
    [22.6, 5.7],
    [-0.6, 5.7],
    [-0.6, 6.7],
    [-14.5, 6.8],
    [-14.4, -17.0],
    [18.7, -17.1],
    [18.7, -25.2],
    [22.7, -25.2],
    [22.7, -34.0],
    [18.7, -34.1],
    [18.7, -36.0],
];
/// The stair blocks, each [a0, a1] and [b0, b1].
const STAIRS: [([f64; 2], [f64; 2]); 3] = [
    ([-37.1, -33.4], [14.6, 23.3]),
    ([23.2, 27.0], [15.1, 23.8]),
    ([18.7, 22.7], [-34.0, -25.2]),
];
/// The long faces with ribbon windows: ends [a, b] and the way they face.
const FACES: [([f64; 2], [f64; 2], f64); 6] = [
    ([-34.9, -36.0], [-35.0, 14.6], WEST),
    ([-33.4, 25.3], [23.2, 25.3], NORTH),
    ([-34.9, -36.0], [18.7, -36.0], SOUTH),
    ([-0.6, 5.7], [22.6, 5.7], SOUTH),
    ([-14.4, -17.0], [18.7, -17.1], NORTH),
    ([-14.5, 6.8], [-14.4, -17.0], EAST),
];

fn p(a: f64, b: f64) -> [f64; 2] {
    let v = dir(EAST) * a + dir(NORTH) * b;
    [v.x, v.y]
}

fn block([a0, a1]: [f64; 2], [b0, b1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        p((a0 + a1) / 2.0, (b0 + b1) / 2.0),
        [a1 - a0, b1 - b0],
        EAST,
    )
}

/// The point `out` m along `facing` from [a, b], at the ground.
fn on([a, b]: [f64; 2], facing: f64, out: f64) -> [f64; 3] {
    let q = DVec2::from(p(a, b)) + dir(facing) * out;
    [q.x, 0.0, q.y]
}

fn build(kit: &mut Kit) {
    let outline: Vec<[f64; 2]> = OUTLINE.iter().map(|&[a, b]| p(a, b)).collect();
    kit.body.extrude(&outline, 0.0, TOP, STUCCO, ROOF);
    kit.body
        .extrude(&inset(&outline, -0.15), TOP - 0.3, TOP + 0.05, STUCCO, ROOF);
    for (a, b) in STAIRS {
        kit.body
            .extrude(&block(a, b), TOP - 0.1, STAIR_TOP, STUCCO, ROOF);
    }
    kit.solid(&outline);
    for (start, end, facing) in FACES {
        ribbons(kit, start, end, facing);
    }
    entrance(kit);
}

/// A ribbon of windows on each floor of a face, with a frame every 3 m
/// and a louvred sunshade standing out over it.
fn ribbons(kit: &mut Kit, start: [f64; 2], end: [f64; 2], facing: f64) {
    let (s, e) = (DVec2::from(start), DVec2::from(end));
    let length = s.distance(e) - 1.6;
    let middle = s.lerp(e, 0.5).to_array();
    let frames = (length / 3.0).round().max(1.0) as usize;
    for floor in FLOORS {
        let (sill, head) = (floor + 0.9, floor + 2.5);
        let band = rect([0.0, (sill + head) / 2.0], [length, head - sill], 90.0);
        kit.fine
            .upright(&band, on(middle, facing, 0.0), facing, 0.16, GLASS);
        let shade = rect([0.0, head + 0.45], [length + 0.4, 0.8], 90.0);
        kit.body
            .upright(&shade, on(middle, facing, 0.45), facing, 0.9, LOUVRES);
        for k in 0..=frames {
            let t = 0.8 / (length + 1.6) + (length / (length + 1.6)) * k as f64 / frames as f64;
            let [x, _, z] = on(s.lerp(e, t).to_array(), facing, 0.1);
            kit.fine.bar([x, sill, z], [x, head, z], 0.12, FRAME);
        }
    }
}

/// The stair block on the walk to Hugh Gillis Hall: a slot of glass in
/// orange frames over a pair of glass doors in silver ones, from the doors
/// to the top floor, and the hall's name in letters beside it.
fn entrance(kit: &mut Kit) {
    // Seen from the walk, the slot is right of the middle and the name left.
    let ([a0, _], [b0, _]) = STAIRS[0];
    let slot = b0 + 2.4;
    let at = [a0, slot];
    let f: &mut Shapes = &mut kit.fine;
    let glass = rect([0.0, 5.0], [2.8, 10.0], 90.0);
    f.upright(&glass, on(at, WEST, 0.0), WEST, 0.16, STAIR_GLASS);
    let [x, _, z] = on(at, WEST, 0.14);
    f.doors([x, 0.0, z], WEST, [1.8, 2.4], [METAL, DOOR_GLASS]);
    let [x, _, z] = on(at, WEST, 0.1);
    let side = dir(WEST - 90.0) * 1.4;
    for k in 0..7 {
        let y = 2.6 + 1.25 * f64::from(k);
        f.bar(
            [x - side.x, y, z - side.y],
            [x + side.x, y, z + side.y],
            0.1,
            FRAME,
        );
    }
    for u in [-1.4, 1.4] {
        let d = dir(WEST - 90.0) * u;
        f.bar(
            [x + d.x, 0.0, z + d.y],
            [x + d.x, 10.0, z + d.y],
            0.12,
            FRAME,
        );
    }
    // Over the doors the slot is split down its middle.
    f.bar([x, 2.6, z], [x, 10.0, z], 0.08, FRAME);
    let name = on([a0, slot + 3.9], WEST, 0.02);
    f.letters(
        [name[0], 2.8, name[2]],
        WEST,
        "DUDLEY MOORHEAD HALL",
        0.32,
        LETTERS,
    );
}
