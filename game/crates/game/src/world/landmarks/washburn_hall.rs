//! Washburn Hall, the last of San José State University's older
//! three-floor residence halls, on East San Salvador Street east of the
//! South Garage: two red brick wings set at 45 degrees to the street grid,
//! meeting in a lobby, with rows of wide windows of dark glass in white
//! frames, each parted down the middle, under a thin flat roof that
//! overhangs a little; the lobby's doors open on the east side of the
//! crossing under a white hood.
//!
//! Sources: the outline, the floors and the height are OpenStreetMap's
//! (relation 10631685, way 25774828; © OpenStreetMap contributors, ODbL),
//! simplified to half a meter. The look is by eye from the photographs on
//! the university's housing page for the hall and on Wikimedia Commons
//! ("Modern Brick Building (2530369838)"), for shape and color only; the
//! door is where the university's building access map (2017) marks one.

use super::kit::{bearing, dir, inset, rect, Finish, Kit, Room};
use super::{Landmark, Replace};
use bevy::math::DVec2;
use pitstop_map::tile::inside;

pub const WASHBURN_HALL: Landmark = Landmark {
    name: "Washburn Hall",
    // Between the wings, in the same map tile as the outline.
    at: (37.333664, -121.879348),
    replaces: &[Replace::Named("Washburn Hall")],
    bounds: [[-50.0, -1.5, -22.0], [50.0, 12.0, 30.0]],
    build,
};

/// Orange-red brick, its courses drawn by the shader; the windows are
/// drawn.
const BRICK: Finish = Finish::Brick(0x8C4632);
/// The windows: dark glass onto the residents' rooms, in white frames.
const WINDOW: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x56646C,
    floor: 3.2,
    ground: 3.6,
};
const FRAME: Finish = Finish::Paint(0xEDEDE8, 0.6, 0.0);
/// The doors' glass, onto the lobby.
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x5A6670,
    floor: 3.2,
    ground: 3.6,
};
/// The lobby's doors: a corner of the outline (the face from it to the
/// next) on the east side of the crossing.
const DOOR_FACE: usize = 19;
const COPING: Finish = Finish::Paint(0xD9D4C8, 0.8, 0.0);
const ROOF: Finish = Finish::Deck(4);

/// Three floors, and OpenStreetMap's height.
const WALLS: f64 = 3.6 + 2.0 * 3.2;
const TOP: f64 = 10.6;
/// The bearing along San Salvador eastward, and across it southward.
const ACROSS: f64 = 59.5;
const ALONG: f64 = ACROSS + 90.0;

fn build(kit: &mut Kit) {
    let hall = HALL.map(|[u, v]| (dir(ACROSS) * u + dir(ALONG) * v).to_array());
    kit.solid(&hall);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, WALLS, BRICK, ROOF);
    b.extrude(&inset(&hall, -0.4), WALLS, TOP, COPING, ROOF);
    windows(kit, &hall);
}

/// Wide windows about 3.6 m apart on the three floors of every wall long
/// enough for one, standing a little out of the brick.
fn windows(kit: &mut Kit, hall: &[[f64; 2]]) {
    let ring: Vec<DVec2> = hall.iter().map(|&p| DVec2::from(p)).collect();
    let n = ring.len();
    for k in 0..n {
        let (a, b) = (ring[k], ring[(k + 1) % n]);
        let length = a.distance(b);
        let count = ((length - 2.4) / 3.6).floor();
        let along = (b - a) / length;
        // Of the two sides, the one away from the hall's inside.
        let mut out = along.perp();
        if inside(std::slice::from_ref(&ring), (a + b) / 2.0 + out * 0.5) {
            out = -out;
        }
        let facing = bearing([0.0, 0.0], out.to_array());
        if k == DOOR_FACE {
            entrance(kit, (a + b) / 2.0, out);
        }
        if count < 1.0 {
            continue;
        }
        for j in 0..=count as i32 {
            let s = 1.2 + (length - 2.4) * f64::from(j) / count;
            let middle = a + along * s;
            let pane = rect((middle + out * 0.05).to_array(), [0.2, 1.9], facing);
            for sill in [0.9, 4.4, 7.6] {
                kit.fine.extrude(&pane, sill, sill + 1.5, WINDOW, WINDOW);
                // The frame round the glass and down its middle.
                let [x, z] = (middle + out * 0.17).to_array();
                let frame = [
                    [[-0.95, 0.0], [0.95, 0.0]],
                    [[0.95, 0.0], [0.95, 1.5]],
                    [[0.95, 1.5], [-0.95, 1.5]],
                    [[-0.95, 1.5], [-0.95, 0.0]],
                    [[0.0, 0.0], [0.0, 1.5]],
                ];
                kit.fine.strokes([x, sill, z], facing, &frame, 0.09, FRAME);
            }
        }
    }
}

/// The lobby's doors in the middle of the face at `on` whose way out is
/// `out`, under a white hood.
fn entrance(kit: &mut Kit, on: DVec2, out: DVec2) {
    let facing = bearing([0.0, 0.0], out.to_array());
    let [x, z] = (on + out * 0.12).to_array();
    kit.fine
        .doors([x, 0.0, z], facing, [2.4, 2.5], [FRAME, LOBBY]);
    let hood = rect((on + out * 0.9).to_array(), [1.8, 3.4], facing);
    kit.fine.extrude(&hood, 2.75, 2.95, FRAME, FRAME);
}

/// Way 25774828, in meters along San Salvador eastward and across it
/// southward from the landmark's point.
const HALL: [[f64; 2]; 26] = [
    [-9.7, 24.9],
    [-22.2, 13.1],
    [-21.8, 12.7],
    [-15.8, 6.3],
    [-13.6, 8.4],
    [-9.8, 4.3],
    [-16.7, -2.2],
    [-39.4, -23.5],
    [-39.7, -23.8],
    [-36.4, -27.3],
    [-38.5, -29.4],
    [-33.4, -34.9],
    [-3.2, -6.6],
    [7.1, -17.6],
    [13.9, -11.2],
    [8.1, -5.0],
    [6.0, -7.0],
    [4.0, -4.9],
    [5.1, -3.8],
    [5.9, -4.6],
    [9.5, -1.2],
    [39.5, 27.0],
    [34.2, 32.6],
    [32.0, 30.6],
    [28.8, 34.0],
    [3.8, 10.6],
];
