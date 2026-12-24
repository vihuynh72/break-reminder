//! The tower hotel in the corner of Interstate 880 and Highway 237 in
//! Milpitas (1987): a cream slab of twelve floors, 70 m long and 40 m tall,
//! with a wide window to every room, a blank band round its head, a bay at
//! either end and a low wing on the south.
//!
//! Sources: the plan is the outline the map has of it (Santa Clara County);
//! the slab, the wing, the machine rooms and every height are measured in
//! the USGS 3DEP point cloud of Santa Clara County (2020, public domain).
//! The windows follow two photographs of its rooms on Wikimedia Commons;
//! none there shows it from outside, so the color is a guess. No signs.

use super::kit::{Finish, Kit, Room};
use super::office_walls::{Frame, Walls, ROOF};
use super::{Landmark, Replace};

pub const BELLEW_HOTEL: Landmark = Landmark {
    name: "Bellew Drive Hotel",
    at: (37.4226, -121.9194),
    replaces: &[Replace::Containing(37.4226, -121.9194)],
    bounds: [[-38.0, -1.5, -29.0], [47.0, 43.0, 29.0]],
    build,
};

/// The bearing the slab runs on.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 65.0,
};
const SLAB: [[f64; 2]; 2] = [[-34.2, 35.6], [-10.4, 8.4]];
/// The guests' floors start over two tall ones.
const ROOMS: Walls = Walls {
    from: 9.0,
    floors: 10,
    floor: 2.75,
    band: 1.0,
    cap: 3.1,
    bay: 3.9,
    pier: 0.75,
    recess: 0.4,
};
const FOOT: Walls = Walls {
    from: 0.0,
    floors: 2,
    floor: 4.5,
    band: 0.9,
    cap: 0.5,
    bay: 7.8,
    pier: 1.0,
    recess: 0.4,
};
const WING: Walls = Walls {
    from: 0.0,
    floors: 1,
    floor: 5.0,
    band: 0.6,
    cap: 5.8,
    bay: 6.0,
    pier: 1.2,
    recess: 0.6,
};

const CREAM: Finish = Finish::Paint(0xD6CAB4, 0.9, 0.0);
const PALE: Finish = Finish::Paint(0xBDB4A3, 0.9, 0.0);
const GLASS: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x4C5F6B,
    floor: 2.75,
    ground: 9.0,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x4C5F6B,
    floor: 4.5,
    ground: 4.5,
};

fn build(kit: &mut Kit) {
    let [u, v] = SLAB;
    let slab = AXES.block(u, v);
    FOOT.build(&mut kit.body, &slab, [CREAM, LOBBY]);
    ROOMS.build(&mut kit.body, &slab, [CREAM, GLASS]);
    kit.solid(&slab);
    // A bay at the end of the corridor on each floor.
    for (u, v, wall) in [
        ([-37.0, -34.0], [-2.9, 4.7], [[-37.0, 4.7], [-37.0, -2.9]]),
        ([35.4, 37.9], [-7.9, 0.4], [[37.9, -7.9], [37.9, 0.4]]),
    ] {
        let bay = AXES.block(u, v);
        kit.body.extrude(&bay, 0.0, 39.6, CREAM, ROOF);
        kit.solid(&bay);
        let wall = AXES.wall(wall[0], wall[1]);
        let middle = wall.length() / 2.0;
        wall.pane(&mut kit.signature, middle, 9.6, [2.6, 26.6], GLASS);
    }
    for (u, v, top) in [
        ([-4.4, 14.7], [-6.7, 7.6], 42.3),
        ([14.6, 25.9], [-7.4, 7.4], 41.0),
    ] {
        kit.body.extrude(&AXES.block(u, v), 39.5, top, PALE, ROOF);
    }
    // The wing of halls, and the roof cars draw up under.
    let wing = AXES.plan(&[
        [-12.8, 8.0],
        [33.6, 8.0],
        [33.5, 26.2],
        [3.2, 26.5],
        [3.2, 23.6],
    ]);
    WING.build(&mut kit.body, &wing, [CREAM, LOBBY]);
    kit.solid(&wing);
    let porch = AXES.block([11.1, 16.5], [26.0, 32.5]);
    kit.body.extrude(&porch, 4.3, 5.1, CREAM, ROOF);
    let posts = [11.7, 15.9].map(|u| AXES.at(u, 31.9));
    kit.body.columns(&posts, 0.7, 0.0, 4.4, CREAM);
    kit.posts(&posts, 0.5);
}
