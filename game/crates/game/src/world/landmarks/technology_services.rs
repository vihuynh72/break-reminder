//! University Technology Services, San José State's computing building,
//! between Dudley Moorhead Hall and Tower Hall: a two-storey block of pale
//! walls under a flat roof, with windows in rows along both floors.
//!
//! Sources: the outline is OpenStreetMap's way 25775903, 8.4 m tall (©
//! OpenStreetMap contributors, ODbL), simplified to half a meter, and the
//! flat roof is from the USGS National Agriculture Imagery Program's
//! photograph (public domain). No photograph of its walls was found.

use super::kit::{dir, rect, Finish, Kit, Room};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const TECHNOLOGY_SERVICES: Landmark = Landmark {
    name: "University Technology Services",
    // The middle of the outline.
    at: (37.335989, -121.883336),
    replaces: &[Replace::Named("University Technology Services")],
    bounds: [[-24.0, -1.5, -24.0], [24.0, 10.0, 24.0]],
    build,
};

const WALL: Finish = Finish::Paint(0xD4CFC4, 0.85, 0.0);
/// The windows' glass, onto offices.
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x2E373C,
    floor: 4.2,
    ground: 4.0,
};
const FRAME: Finish = Finish::Paint(0x6C7177, 0.5, 0.4);
const ROOF: Finish = Finish::Paint(0xC4C5C1, 0.9, 0.0);
/// The entrance's glass onto the lobby, and its aluminium.
const DOORS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2E373C,
    floor: 4.2,
    ground: 4.0,
};
const METAL: Finish = Finish::Paint(0xB4B8BA, 0.4, 0.6);

/// The campus grid, toward 10th Street.
const EAST: f64 = 58.9;
const NORTH: f64 = EAST - 90.0;
const SOUTH: f64 = EAST + 90.0;
const WEST: f64 = EAST + 180.0;

const TOP: f64 = 8.36;

/// Way 25775903 as [a, b]: a m toward 10th Street, b toward San Fernando
/// Street, from the middle.
const OUTLINE: [[f64; 2]; 6] = [
    [-18.5, -14.7],
    [-18.5, 3.6],
    [-3.3, 3.5],
    [-2.1, 8.0],
    [13.6, 3.5],
    [13.5, -14.6],
];
/// The faces with windows: ends [a, b] and the way they face.
const FACES: [([f64; 2], [f64; 2], f64); 3] = [
    ([-18.5, -14.7], [13.5, -14.6], SOUTH),
    ([-18.5, -14.7], [-18.5, 3.6], WEST),
    ([13.6, 3.5], [13.5, -14.6], EAST),
];

fn p(a: f64, b: f64) -> [f64; 2] {
    let v = dir(EAST) * a + dir(NORTH) * b;
    [v.x, v.y]
}

/// A pair of glass doors at `q` on the east face under a thin flat
/// canopy.
fn entrance(kit: &mut Kit, q: DVec2) {
    let at = q + dir(EAST) * 0.1;
    kit.fine
        .doors([at.x, 0.0, at.y], EAST, [1.8, 2.4], [METAL, DOORS]);
    let canopy = rect((q + dir(EAST) * 0.8).to_array(), [1.6, 3.0], EAST);
    kit.fine.extrude(&canopy, 2.75, 2.95, METAL, METAL);
}

fn build(kit: &mut Kit) {
    let outline: Vec<[f64; 2]> = OUTLINE.iter().map(|&[a, b]| p(a, b)).collect();
    kit.body.extrude(&outline, 0.0, TOP, WALL, ROOF);
    kit.solid(&outline);
    for (start, end, facing) in FACES {
        let (s, e) = (DVec2::from(start), DVec2::from(end));
        let length = s.distance(e);
        let windows = (length / 3.0).floor().max(1.0) as usize;
        for k in 0..windows {
            let at = s.lerp(e, (k as f64 + 0.5) / windows as f64);
            let q = DVec2::from(p(at.x, at.y));
            // The entrance takes the middle bay of the east face, where the
            // university's access map marks the door.
            let door = facing == EAST && k == windows / 2;
            if door {
                entrance(kit, q);
            }
            for sill in [1.0, 5.0] {
                if door && sill < 2.0 {
                    continue;
                }
                let pane = rect([0.0, sill + 0.9], [1.8, 1.8], 90.0);
                kit.fine
                    .upright(&pane, [q.x, 0.0, q.y], facing, 0.16, GLASS);
                let m = q + dir(facing) * 0.1;
                kit.fine
                    .bar([m.x, sill, m.y], [m.x, sill + 1.8, m.y], 0.1, FRAME);
            }
        }
    }
}
