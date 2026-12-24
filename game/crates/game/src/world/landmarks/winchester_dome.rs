//! The domed movie theatre of 1964 on Olsen Drive, behind the Winchester
//! Mystery House, the last of three: a low gray shingled dome with a red
//! spire on its crown, and toward the boulevard a rose-colored drum over a
//! glass lobby under a white canopy whose edge hangs in scallops.
//!
//! Sources: the outline is OpenStreetMap's (way 197945157; © OpenStreetMap
//! contributors, ODbL). The dome's sphere, the drum and the canopy are
//! fitted to the United States Geological Survey's 2020 lidar survey of the
//! county (public domain). The rest is by eye from photographs of the three
//! domes on Wikimedia Commons, for shape and color only; its sign is left
//! off.

use super::kit::{arc, bearing, circle, dir, rect, Dome, Finish, Kit, Room};
use super::{Landmark, Replace};

pub const DOME: Landmark = Landmark {
    name: "Winchester Dome Theatre",
    at: (37.319137, -121.952572),
    replaces: &[Replace::Containing(37.319135, -121.952516)],
    bounds: [[-28.0, -2.5, -28.0], [32.0, 25.0, 28.0]],
    build,
};

/// The dome where it meets its walls: part of a sphere 25.7 m in radius.
const SHELL: Dome = Dome {
    center: [0.0, 0.0],
    radius: 22.84,
    base: 3.3,
    rise: 13.95,
};
/// The bearings the drum and the canopy run between, and how far out.
const DRUM: [f64; 2] = [44.0, 132.0];
const CANOPY: [f64; 2] = [38.0, 140.0];
const LOBBY: f64 = 23.6;
const EDGE: f64 = 28.4;

/// Shingles in courses, a little darker at the seams.
const SHINGLES: Finish = Finish::Panels {
    rgb: 0x8A8F90,
    size: [3.0, 0.6],
    joint: 0.06,
    tone: 0.22,
};
const SEAM: Finish = Finish::Paint(0x9FA3A2, 0.9, 0.0);
const ROSE: Finish = Finish::Stucco(0xB99C90);
/// The pierced blocks of the walls under the dome.
const BLOCKS: Finish = Finish::Panels {
    rgb: 0xA98B80,
    size: [0.4, 0.4],
    joint: 0.08,
    tone: 0.35,
};
const WHITE: Finish = Finish::Paint(0xEDEAE0, 0.7, 0.0);
const GOLD: Finish = Finish::Paint(0xD8BE62, 0.7, 0.0);
const RED: Finish = Finish::Paint(0x9C3A30, 0.6, 0.1);
const FRAME: Finish = Finish::Paint(0x55524C, 0.5, 0.3);
const FLAT: Finish = Finish::Deck(0);
const GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2C3436,
    floor: 4.2,
    ground: 4.2,
};

fn out(b: f64, r: f64) -> [f64; 2] {
    (dir(b) * r).to_array()
}

/// What lies between two bearings from inside the dome out to `r`.
fn sector([from, to]: [f64; 2], r: f64) -> Vec<[f64; 2]> {
    let mut outline = arc([0.0, 0.0], r, [from, to], 18);
    outline.extend([out(to, 15.0), out(from, 15.0)]);
    outline
}

fn build(kit: &mut Kit) {
    let b = &mut kit.body;
    b.dome(&SHELL, SHINGLES);
    b.ribs(&SHELL, 24, [0.3, 0.07], SEAM);
    b.cylinder([0.0, 0.0], 21.6, 0.0, 3.6, BLOCKS, FLAT);
    b.ring([0.0, 0.0], [22.4, 23.0], 3.05, 3.4, WHITE);
    // White legs lean out from the shell's edge to the ground.
    for k in 0..12 {
        let at = CANOPY[1] + 12.0 + (360.0 - CANOPY[1] + CANOPY[0] - 24.0) * f64::from(k) / 11.0;
        let ([x0, z0], [x1, z1]) = (out(at, 22.7), out(at, 24.4));
        b.bar([x0, 3.3, z0], [x1, -0.4, z1], 0.5, WHITE);
    }

    // The crown and its spire.
    b.turned(
        [0.0, 0.0],
        &[[4.1, 16.8], [3.9, 17.4], [0.6, 17.6]],
        20,
        0.0,
        SEAM,
    );
    for x in [-7.2, 7.2] {
        b.cylinder([x, 1.0], 0.35, 15.8, 17.2, SEAM, SEAM);
    }
    let spire = [[0.45, 17.4], [0.3, 18.6], [0.16, 21.6], [0.1, 23.2]];
    kit.signature.turned([0.0, 0.0], &spire, 6, 0.0, RED);
    let ball = [[0.0, 23.1], [0.26, 23.35], [0.0, 23.65]];
    kit.signature.turned([0.0, 0.0], &ball, 6, 0.0, WHITE);

    // The drum over the lobby, and the lobby under its canopy.
    let b = &mut kit.body;
    let lobby = sector(CANOPY, LOBBY);
    b.extrude(&sector(DRUM, 22.4), 5.2, 9.5, ROSE, FLAT);
    b.extrude(&sector(DRUM, 22.52), 9.3, 9.55, SEAM, FLAT);
    b.extrude(&lobby, 0.0, 4.6, GLASS, FLAT);
    b.extrude(&sector(CANOPY, EDGE - 0.12), 4.35, 5.0, GOLD, WHITE);
    b.extrude(&sector(CANOPY, EDGE), 4.95, 5.6, WHITE, FLAT);
    kit.solid(&circle([0.0, 0.0], 23.2, 24));
    kit.solid(&lobby);

    // The scallops along the canopy's edge.
    let edge = arc([0.0, 0.0], EDGE, CANOPY, 34);
    let f = &mut kit.fine;
    for w in edge.windows(2) {
        let middle = [(w[0][0] + w[1][0]) / 2.0, (w[0][1] + w[1][1]) / 2.0];
        let tooth = [
            [-0.75, 5.0],
            [-0.6, 4.45],
            [-0.32, 4.1],
            [0.32, 4.1],
            [0.6, 4.45],
            [0.75, 5.0],
        ];
        let facing = bearing([0.0, 0.0], middle);
        f.upright(&tooth, [middle[0], 0.0, middle[1]], facing, 0.12, WHITE);
    }
    // Slim posts under it, and the lobby's frames, doors and foot.
    let mut posts = Vec::new();
    for k in 0..8 {
        let at = CANOPY[0] + 3.0 + (CANOPY[1] - CANOPY[0] - 6.0) * f64::from(k) / 7.0;
        let p = out(at, 27.2);
        f.extrude(&rect(p, [0.2, 0.2], at), 0.0, 4.4, WHITE, WHITE);
        posts.push(p);
    }
    kit.posts(&posts, 0.2);
    let f = &mut kit.fine;
    let wall = arc([0.0, 0.0], LOBBY, CANOPY, 18);
    for w in wall.windows(2) {
        let run = bearing(w[0], w[1]);
        let long = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        let middle = [(w[0][0] + w[1][0]) / 2.0, (w[0][1] + w[1][1]) / 2.0];
        let half = long / 2.0;
        let mut lines = vec![[[-half, 0.12], [half, 0.12]], [[-half, 2.6], [half, 2.6]]];
        lines.extend([-half, 0.0].map(|u| [[u, 0.0], [u, 4.35]]));
        let p = dir(run - 90.0) * 0.03;
        let at = [middle[0] + p.x, 0.0, middle[1] + p.y];
        f.strokes(at, run - 90.0, &lines, 0.12, FRAME);
    }
    for at in [80.0, 89.0, 98.0] {
        let [x, z] = out(at, LOBBY - 0.02);
        f.doors([x, 0.0, z], at, [1.9, 2.4], [FRAME, GLASS]);
    }
}
