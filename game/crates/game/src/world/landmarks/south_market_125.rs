//! 125 South Market Street, San José: eleven floors of dark windows in a
//! grid of sand-grey concrete, its piers standing out from the bands and
//! running up into a tall blank top, on a podium of two high floors in the
//! same grid with a pergola on its roof.
//!
//! Sources: the outline is OpenStreetMap's (way 158245394 of relation
//! 7291999; © OpenStreetMap contributors, ODbL), simplified. The heights
//! (roof 61.3 m, podium 12.1 m, canopy 6.2 m, pergola 16.3 m) are measured
//! from the 2020 USGS 3DEP lidar survey of the county. Windows and colors
//! are by eye from a photograph of the west side on Wikimedia Commons, for
//! shape and color only; the other sides repeat it.

use super::kit::{inset, Finish, Kit, Room};
use super::office_walls::{glass, paint, Frame, Walls, ROOF};
use super::{Landmark, Replace};

pub const SOUTH_MARKET_125: Landmark = Landmark {
    name: "125 South Market",
    at: (37.33241, -121.89074),
    replaces: &[Replace::Containing(37.33241, -121.89074)],
    bounds: [[-45.0, -1.5, -45.0], [45.0, 64.0, 45.0]],
    build,
};

const CONCRETE: Finish = paint(0x9B9890);
const TINT: u32 = 0x23263A;
/// The windows' bronze frames.
const BRONZE: Finish = Finish::Ink {
    rgb: 0x857758,
    under: TINT,
    rough: 0.5,
    metal: 0.3,
};
const FRAME: Finish = Finish::Paint(0x857758, 0.5, 0.3);
const LOBBY: Finish = glass(Room::Lobby, 0x211F1E, 6.0, 6.0);
const TIMBER: Finish = paint(0x4A3428);

/// u runs across Market Street toward 1st Street, v along it,
/// south-south-east.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 59.4,
};
/// The tower's west and east sides, and its north and south ones.
const TOWER: [[f64; 2]; 2] = [[-9.6, 18.0], [-39.7, -3.6]];
/// The podium, the tower's foot in it, clockwise from the north-west.
const PODIUM: [[f64; 2]; 12] = [
    [-20.5, -25.8],
    [-9.6, -25.8],
    [-9.6, -39.7],
    [18.0, -39.7],
    [18.0, -3.6],
    [14.9, -3.6],
    [14.9, 38.7],
    [2.5, 38.7],
    [2.5, 31.8],
    [-7.5, 31.8],
    [-7.5, 38.7],
    [-20.5, 38.7],
];
const BAY: f64 = 4.5;
/// The podium's roof, a floor, and the foot of the tower's blank top.
const FOOT: f64 = 12.1;
const FLOOR: f64 = 3.9;
const BLANK: f64 = FOOT + 11.0 * FLOOR;

/// The tall ground floor, the podium's upper one and the tower's.
const GROUND: Walls = Walls {
    from: 0.0,
    floors: 1,
    floor: 6.3,
    band: 0.3,
    cap: 0.5,
    bay: BAY,
    pier: 1.0,
    recess: 0.8,
};
const UPPER: Walls = Walls {
    from: 6.3,
    floor: 4.4,
    band: 1.1,
    cap: FOOT - 10.7,
    ..GROUND
};
const FLOORS: Walls = Walls {
    from: FOOT,
    floors: 11,
    floor: FLOOR,
    band: 1.05,
    cap: 0.5,
    recess: 0.45,
    ..GROUND
};
/// How far the tower's piers stand out from its bands.
const PROUD: f64 = 0.35;

fn build(kit: &mut Kit) {
    let podium = AXES.plan(&PODIUM);
    kit.solid(&podium);
    // Dark glass that gives back the sky and shows no rooms.
    let dark = |floor: f64, from: f64| glass(Room::Service, TINT, floor as f32, from as f32);
    let b = &mut kit.body;
    GROUND.build(b, &podium, [CONCRETE, LOBBY]);
    UPPER.build(b, &podium, [CONCRETE, dark(4.4, 6.3)]);

    let [u, v] = TOWER;
    let tower = AXES.block(u, v);
    FLOORS.build(b, &inset(&tower, PROUD), [CONCRETE, dark(FLOOR, FOOT)]);
    let piers = Walls {
        recess: PROUD + 0.1,
        ..FLOORS
    };
    for pier in piers.piers(&tower) {
        b.extrude(&pier, FOOT - 0.5, BLANK + 0.1, CONCRETE, CONCRETE);
    }
    b.extrude(&tower, BLANK, 61.3, CONCRETE, ROOF);
    b.extrude(
        &AXES.block([-7.0, 2.5], [-12.5, -5.5]),
        61.2,
        62.8,
        CONCRETE,
        ROOF,
    );

    let round = [[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]];
    frames(kit, &round, &FLOORS, PROUD);
    frames(kit, &PODIUM, &UPPER, 0.0);
    frames(kit, &PODIUM, &GROUND, 0.0);
    south(kit);
    pergola(kit);
}

/// The bronze frames of every window: a bar up the middle and one across
/// its foot.
fn frames(kit: &mut Kit, plan: &[[f64; 2]], walls: &Walls, proud: f64) {
    for wall in AXES.walls(plan) {
        let count = (wall.length() / BAY).round().max(1.0);
        let bay = (wall.length() - walls.pier) / count;
        let half = (bay - walls.pier) / 2.0;
        let mut bars = Vec::new();
        for k in 0..count as usize {
            let u = bay * (k as f64 - (count - 1.0) / 2.0);
            for floor in 0..walls.floors {
                let y = walls.from + walls.floor * f64::from(floor);
                let (sill, head) = (y + walls.band, y + walls.floor);
                let low = sill + 0.24 * (head - sill);
                bars.push([[u, sill], [u, head]]);
                bars.push([[u - half, low], [u + half, low]]);
            }
        }
        let [x, z] = wall.at(wall.length() / 2.0, 0.05 - proud - walls.recess);
        kit.fine
            .strokes([x, 0.0, z], wall.facing(), &bars, 0.12, BRONZE);
    }
}

/// The entrance in the south side: doors at the back of a recess, under a
/// flat canopy on two columns.
fn south(kit: &mut Kit) {
    let canopy = AXES.block([-6.2, 1.2], [30.8, 41.9]);
    kit.body.extrude(&canopy, 5.5, 6.2, CONCRETE, ROOF);
    let posts = [[-5.6, 41.3], [0.6, 41.3]].map(|[u, v]| AXES.at(u, v));
    kit.body.columns(&posts, 0.7, 0.0, 5.6, CONCRETE);
    kit.posts(&posts, 0.45);
    let back = AXES.wall([2.5, 31.9], [-7.5, 31.9]);
    let [x, z] = back.at(5.0, 0.0);
    kit.fine
        .doors([x, 0.0, z], back.facing(), [3.4, 2.7], [FRAME, LOBBY]);
}

/// The pergola on the podium's roof, south of the tower.
fn pergola(kit: &mut Kit) {
    let [u0, u1, v0, v1] = [-15.0, -4.0, -2.4, 4.4];
    let s = &mut kit.fine;
    let posts = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]].map(|[u, v]| AXES.at(u, v));
    s.columns(&posts, 0.3, FOOT - 0.1, 15.9, TIMBER);
    for v in [v0, v1] {
        let beam = AXES.block([u0 - 0.6, u1 + 0.6], [v - 0.12, v + 0.12]);
        s.extrude(&beam, 15.7, 16.0, TIMBER, TIMBER);
    }
    for k in 0..12 {
        let u = u0 + f64::from(k);
        let slat = AXES.block([u - 0.1, u + 0.1], [v0 - 0.8, v1 + 0.8]);
        s.extrude(&slat, 15.95, 16.25, TIMBER, TIMBER);
    }
}
