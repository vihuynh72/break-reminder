//! Ten Almaden (1988), the office tower on the south-east corner of
//! Almaden Boulevard and West Santa Clara Street: 16 floors of rose granite
//! spandrels and dark blue ribbon windows, its north-west end a round prow
//! turned to the corner over a two-storey colonnade, its face along the
//! boulevard serrated in steps, on a four-storey garage that wraps its other
//! two sides.
//!
//! Sources: the outlines and heights are OpenStreetMap's (© OpenStreetMap
//! contributors, ODbL): relation 7286793, its outline way 157806293 and
//! parts 435414626 (the tower, 16 floors to 63.4 m), 1077362235 (the plant
//! on its roof, to 65.5 m) and 1077362234 (the garage, 12.9 m). The steps
//! along the boulevard, the colonnade and the colors are by eye from
//! photographs on Wikimedia Commons ("10 Almaden Boulevard, San Jose,
//! California", "Downtown SJ 0589"), for shape and color only.

use super::kit::{arc, dir, inset, stations, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

pub const TEN_ALMADEN: Landmark = Landmark {
    name: "Ten Almaden",
    // The middle of the tower.
    at: (37.3340, -121.8943),
    replaces: &[Replace::Named("Ten Almaden")],
    bounds: [[-14.0, -1.5, -50.0], [83.0, 66.0, 70.0]],
    build,
};

/// Rose granite, warmer in the shade than in the sun.
const STONE: Finish = Finish::Paint(0xC4AA9C, 0.7, 0.0);
/// The dark blue ribbon windows, onto offices.
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x1B283C,
    floor: 3.9,
    ground: 7.5,
};
/// The lobby's glass behind the colonnade.
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x283036,
    floor: 3.9,
    ground: 7.5,
};
/// The colonnade's polished columns.
const COLUMNS: Finish = Finish::Paint(0xB39587, 0.4, 0.1);
const ROOF: Finish = Finish::Deck(0);
/// The garage's open floors.
const GARAGE: Finish = Finish::Windows {
    kind: Kind::Garage,
    look: 3,
    floor: 3.0,
    ground: 3.9,
};

/// The colonnade's height, where the ribbons start.
const LOBBY_TOP: f64 = 7.5;
/// The granite parapet's top.
const TOP: f64 = 63.4;
/// A granite band's depth and how far the glass between stands back.
const BAND: f64 = 1.6;
const RECESS: f64 = 0.3;

/// The tower's axes: `u` m from its north corner along its north-east
/// face, south-east, and `v` m across it, south-west.
fn at(u: f64, v: f64) -> [f64; 2] {
    const NORTH: DVec2 = DVec2::new(6.3, -25.9);
    const ALONG: f64 = 149.4;
    let p = NORTH + dir(ALONG) * u + dir(ALONG + 90.0) * v;
    p.to_array()
}

/// The prow: a quarter circle from the face along the boulevard round to
/// the short north-west end, about its middle.
const PROW: ([f64; 2], f64) = ([23.0, 9.6], 23.0);
/// The face along the boulevard, its line and the run it covers.
const BOULEVARD: f64 = 32.6;
const SOUTH_END: f64 = 61.1;

/// How deep the saw teeth along the boulevard are.
const TOOTH: f64 = 4.5;

/// The tower's outline: the north-east face, the south-east end, the
/// boulevard face in five saw teeth whose long sides turn to the corner
/// (or, without them, straight along their roots), the prow and the
/// north-west end.
fn plan(teeth: bool) -> Vec<[f64; 2]> {
    let ([cu, cv], r) = PROW;
    let root = BOULEVARD - TOOTH;
    let mut uv = vec![[0.0, 0.0], [SOUTH_END, 0.0]];
    if teeth {
        let pitch = (SOUTH_END - cu) / 5.0;
        for k in 0..5 {
            let tip = SOUTH_END - pitch * f64::from(k);
            uv.extend([[tip, BOULEVARD], [tip - TOOTH, root]]);
        }
    } else {
        uv.extend([[SOUTH_END, root], [cu, root]]);
    }
    // Round from the boulevard face (bearing 180 in these axes) to the end.
    uv.extend(arc([cu, cv], r, [180.0, 270.0], 9));
    uv.into_iter().map(|[u, v]| at(u, v)).collect()
}

fn build(kit: &mut Kit) {
    tower(kit);
    garage(kit);
}

/// The tower: the colonnade and lobby, fourteen ribbons of glass between
/// granite bands, and the plant on the roof.
fn tower(kit: &mut Kit) {
    let outline = plan(true);
    // The lobby stands back from the colonnade; the saw teeth start above.
    let lobby = inset(&plan(false), 2.5);
    kit.body.extrude(&lobby, 0.0, LOBBY_TOP + 0.1, LOBBY, ROOF);
    kit.solid(&lobby);
    let floor = (TOP - BAND - LOBBY_TOP) / 14.0;
    ribbons(
        &mut kit.body,
        &outline,
        LOBBY_TOP,
        14,
        floor,
        [STONE, GLASS],
    );
    kit.body.extrude(&PLANT, TOP, 65.5, STONE, ROOF);

    // Columns round the prow and the north-west end, under the first band.
    let ([cu, cv], r) = PROW;
    let mut line = arc([cu, cv], r - 1.0, [180.0, 270.0], 12);
    line.push([1.0, 1.0]);
    let along: Vec<[f64; 2]> = line.into_iter().map(|[u, v]| at(u, v)).collect();
    let columns = stations(&along, 6.0);
    kit.fine
        .columns(&columns, 1.1, 0.0, LOBBY_TOP + 0.1, COLUMNS);
    kit.posts(&columns, 0.55);
}

/// Ribbon windows round `plan`: a band of `stone` `BAND` m deep every
/// `floor` m from `from`, `floors` ribbons of `glass` between them standing
/// `RECESS` m back, and the last band the parapet.
fn ribbons(
    b: &mut Shapes,
    plan: &[[f64; 2]],
    from: f64,
    floors: u32,
    floor: f64,
    [stone, glass]: [Finish; 2],
) {
    let top = from + f64::from(floors) * floor;
    b.extrude(&inset(plan, RECESS), from, top + 0.05, glass, ROOF);
    for k in 0..=floors {
        let y = from + f64::from(k) * floor;
        b.extrude(plan, y, y + BAND, stone, ROOF);
    }
}

/// The garage on the tower's north-east and south-east sides, with the
/// terrace on its roof.
fn garage(kit: &mut Kit) {
    kit.body.extrude(&GARAGE_PLAN, 0.0, 12.9, GARAGE, ROOF);
    kit.solid(&GARAGE_PLAN);
}

// Outlines in meters from the landmark's point.

/// Way 1077362234, the garage, its stair notches on Santa Clara Street
/// straightened.
const GARAGE_PLAN: [[f64; 2]; 10] = [
    [6.3, -25.9],
    [5.5, -27.2],
    [14.0, -35.7],
    [35.8, -48.7],
    [81.6, 28.6],
    [27.8, 60.4],
    [14.4, 68.3],
    [2.2, 47.6],
    [9.3, 43.4],
    [37.4, 26.7],
];
/// Way 1077362235, the plant on the roof.
const PLANT: [[f64; 2]; 14] = [
    [11.2, 7.0],
    [10.3, 7.0],
    [9.0, 4.9],
    [9.4, 4.0],
    [5.1, -3.3],
    [-2.6, 1.2],
    [1.7, 8.6],
    [2.6, 8.7],
    [3.9, 10.9],
    [3.5, 11.6],
    [8.4, 19.8],
    [13.7, 16.7],
    [12.2, 14.1],
    [14.5, 12.7],
];
