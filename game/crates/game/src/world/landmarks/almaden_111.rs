//! 111 Almaden Boulevard: seven floors of tan precast with wide deep windows
//! under a blank top band.
//!
//! Sources: the outline and heights are OpenStreetMap's (© OpenStreetMap
//! contributors, ODbL): way 39018097 and parts 963262110 and 963262111 of
//! relation 12938320. The windows and the colors are by eye from a
//! photograph on Wikimedia Commons, for shape and color only.

use super::kit::{inset, Finish, Kit, Room};
use super::office_walls::{glass, paint, Frame, Walls, ROOF};
use super::{Landmark, Replace};

pub const ALMADEN_111: Landmark = Landmark {
    name: "111 Almaden Boulevard",
    at: (37.3317, -121.894),
    // The map draws it as part of the towers behind it, whose lobbies run
    // on inside it.
    replaces: &[Replace::Containing(37.33169, -121.89396)],
    bounds: [[-27.0, -1.5, -27.0], [28.0, 37.5, 27.0]],
    build: almaden_111,
};

/// Seven floors of deep windows in tan precast over dark lobbies behind
/// columns, and a blank band round the top that stands out a little.
fn almaden_111(kit: &mut Kit) {
    const TAN: Finish = paint(0xA5948A);
    const GRID: Frame = Frame {
        origin: [0.0, 0.0],
        bearing: 59.2,
    };
    // Half a meter outside the lobbies of the towers behind.
    let plan = GRID.block([-19.4, 20.7], [-16.8, 17.5]);
    kit.solid(&plan);
    let b = &mut kit.body;
    let walls = Walls {
        from: 6.25,
        floors: 7,
        floor: 3.25,
        band: 1.05,
        cap: 0.6,
        bay: 5.3,
        pier: 0.95,
        recess: 0.8,
    };
    let windows = glass(Room::Office, 0x2C3138, 3.25, 6.25);
    walls.build(b, &plan, [TAN, windows]);
    b.extrude(&inset(&plan, -0.4), 29.4, 32.25, TAN, ROOF);
    let lobby = glass(Room::Lobby, 0x24211F, 6.25, 6.25);
    b.extrude(&inset(&plan, 0.4), 0.0, 6.3, lobby, ROOF);
    for column in walls.piers(&plan) {
        b.extrude(&column, 0.0, 6.3, TAN, TAN);
    }
    let plant = GRID.block([-9.8, 16.0], [-10.5, 6.0]);
    b.extrude(&plant, 32.2, 36.8, TAN, ROOF);
}
