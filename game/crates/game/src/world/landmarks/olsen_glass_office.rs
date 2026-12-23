//! The blue glass office on Olsen Drive at Winchester Boulevard (2022),
//! eight storeys over an open corner: a dark glass block with two white
//! frames pushed through it, each round four floors of blue glass, the one
//! toward the boulevard faced with dark fins; two darker glass storeys on
//! top; and a tall ground floor behind gray piers and round columns.
//!
//! Sources: the outline is OpenStreetMap's (way 978869055; ©
//! OpenStreetMap contributors, ODbL). It is newer than the county's
//! survey, so its heights are read off photographs against its length and
//! its eight storeys: on Wikimedia Commons (category "Santana Row") and in
//! a building newspaper's report, looked at for shape and color only. Its
//! west end and the west half of its north side, which none shows, repeat
//! the dark glass.

use super::kit::{inset, rect, Finish, Kit, Room, Shapes};
use super::office_walls::{glass, paint, Frame, Wall, ROOF};
use super::Landmark;

pub const GLASS_OFFICE: Landmark = Landmark {
    name: "Olsen Drive Glass Office",
    // On the walk by the boulevard, level with the street: the map's
    // ground was surveyed while its foundations were dug.
    at: (37.320109, -121.950308),
    // Newer than the map's buildings.
    replaces: &[],
    bounds: [[-130.0, -8.0, -30.0], [4.0, 40.0, 30.0]],
    build,
};

/// The streets here run with the compass: u east, v south.
const PLAN: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 90.0,
};
/// The top of the open ground floor, of the white frames, of the storey
/// that runs through over them, and of the glass.
const SOFFIT: f64 = 8.2;
const FRAME: f64 = 26.2;
const TERRACE: f64 = 30.5;
const TOP: f64 = 34.8;
/// A white frame's thickness, and a storey's.
const RIM: f64 = 1.3;
const STOREY: f64 = 4.3;

const WHITE: Finish = paint(0xE9E9E4);
const DARK: Finish = paint(0x33393E);
const RIB: Finish = paint(0x9EA2A4);
const COLUMN: Finish = Finish::Paint(0xA5A29B, 0.9, 0.0);
const FIN: Finish = Finish::Paint(0x23262E, 0.5, 0.3);
const BLUE: Finish = glass(Room::Lobby, 0x2A6A9C, STOREY as f32, SOFFIT as f32);
const DEEP: Finish = glass(Room::Office, 0x1F3F59, STOREY as f32, SOFFIT as f32);
const LOBBY: Finish = glass(Room::Lobby, 0x20282D, SOFFIT as f32, SOFFIT as f32);
/// The bars on the glass, and the darker bands at its floors.
const BAR: Finish = Finish::Ink {
    rgb: 0x2B333A,
    under: 0x24405A,
    rough: 0.7,
    metal: 0.1,
};
const BAND: Finish = Finish::Paint(0x1B3E5C, 0.6, 0.0);

fn build(kit: &mut Kit) {
    ground_floor(kit);
    let b = &mut kit.body;
    let middle = PLAN.block([-124.6, -12.0], [-23.4, 16.4]);
    b.extrude(&middle, SOFFIT, FRAME, DEEP, ROOF);
    grid(
        &mut kit.fine,
        &PLAN.walls(&corners([-124.6, -12.0], [-23.4, 16.4])),
        [SOFFIT, FRAME],
        3.0,
    );
    east_frame(kit);
    west_frame(kit);
    crown(kit);
}

fn corners([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> [[f64; 2]; 4] {
    [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
}

/// Bars over dark glass on `walls` between two heights, `bay` m apart, and
/// a level bar at every floor.
fn grid(s: &mut Shapes, walls: &[Wall], [from, to]: [f64; 2], bay: f64) {
    for wall in walls {
        let count = (wall.length() / bay).round().max(1.0) as usize;
        wall.uprights(s, count, [from, to], 0.22, BAR);
        let floors = ((to - from) / STOREY).round() as usize;
        let ys: Vec<f64> = (0..=floors)
            .map(|k| from + 0.15 + (to - from - 0.3) * k as f64 / floors as f64)
            .collect();
        wall.lines(s, &ys, 0.3, BAR);
    }
}

/// The ground floor, two storeys tall, set back from the boulevard behind
/// round columns, with gray piers between its dark windows.
fn ground_floor(kit: &mut Kit) {
    let hall = corners([-124.0, -14.6], [-22.6, 15.6]);
    let outline = PLAN.plan(&hall);
    kit.body.extrude(&outline, 0.0, SOFFIT, LOBBY, ROOF);
    kit.solid(&outline);
    let walls = PLAN.walls(&hall);
    let f = &mut kit.fine;
    for wall in [walls[0], walls[2], walls[3]] {
        let count = (wall.length() / 3.0).round() as usize;
        for k in 0..=count {
            let along = wall.length() * k as f64 / count as f64;
            let rib = rect(wall.at(along, 0.15), [0.5, 1.25], wall.facing());
            f.extrude(&rib, 0.0, SOFFIT, RIB, RIB);
        }
        wall.lines(f, &[4.0], 0.35, DARK);
    }
    let street = walls[1];
    street.uprights(f, 13, [0.0, SOFFIT], 0.2, DARK);
    street.lines(f, &[0.2, 4.0], 0.4, DARK);
    for v in [-9.0, 6.0] {
        let [x, z] = PLAN.at(-14.5, v);
        f.doors([x, 0.0, z], 90.0, [2.0, 2.6], [DARK, LOBBY]);
    }
    let feet: Vec<[f64; 2]> = (0..6)
        .map(|k| PLAN.at(-10.4, -21.0 + 7.4 * f64::from(k)))
        .collect();
    kit.body.columns(&feet, 0.8, 0.0, SOFFIT + 0.2, COLUMN);
    kit.posts(&feet, 0.4);
}

/// The joints of a frame's blue glass between two heights: a darker band at
/// each floor and fine upright lines.
fn blue(kit: &mut Kit, wall: Wall, [from, to]: [f64; 2]) {
    let f = &mut kit.fine;
    let ys = [1.0, 2.0, 3.0].map(|k| from + (to - from) * k / 4.0);
    wall.lines(f, &ys, 0.95, BAND);
    let count = (wall.length() / 1.55).round() as usize;
    wall.uprights(f, count, [from, to], 0.09, BAR);
}

/// The white frame at the boulevard's end, open north and south, its face
/// to the street cut by two rows of windows between dark fins.
fn east_frame(kit: &mut Kit) {
    let (u, v) = ([-35.0, -8.9], [-24.6, 18.4]);
    let inside = [u[0] + RIM, u[1] - RIM];
    let b = &mut kit.body;
    for (u, y) in [
        (u, [SOFFIT, SOFFIT + RIM]),
        (u, [FRAME - RIM, FRAME]),
        ([u[0], inside[0]], [SOFFIT + RIM, FRAME - RIM]),
        ([inside[1], u[1]], [SOFFIT + RIM, FRAME - RIM]),
    ] {
        b.extrude(&PLAN.block(u, v), y[0], y[1], WHITE, ROOF);
    }
    // The glass stands half a meter inside the frame.
    let lights = [SOFFIT + RIM, FRAME - RIM];
    let (north, south) = (v[0] + 0.5, v[1] - 0.5);
    b.extrude(
        &PLAN.block(inside, [north, south]),
        lights[0],
        lights[1],
        BLUE,
        ROOF,
    );
    blue(
        kit,
        PLAN.wall([inside[0], north], [inside[1], north]),
        lights,
    );
    blue(
        kit,
        PLAN.wall([inside[1], south], [inside[0], south]),
        lights,
    );

    let face = PLAN.wall([u[1], v[0]], [u[1], v[1]]);
    let count = 20;
    let (from, step) = (1.9, (face.length() - 3.8) / f64::from(count - 1));
    let f = &mut kit.fine;
    for low in [9.9, 18.2] {
        for k in 0..count {
            let along = from + step * f64::from(k);
            // Every third fin starts a little lower, as they do.
            let drop = if k % 3 == 1 { 0.45 } else { 0.0 };
            face.pane(f, along + 0.55, low, [0.75, 6.6], DEEP);
            let fin = rect(face.at(along, 0.3), [0.62, 0.32], face.facing());
            f.extrude(&fin, low - drop, low + 6.7 - drop, FIN, FIN);
        }
    }
}

/// The other frame, toward the west end, standing out of the south side.
fn west_frame(kit: &mut Kit) {
    let (u, v) = ([-115.1, -86.9], [14.0, 25.3]);
    let inside = [u[0] + RIM, u[1] - RIM];
    let b = &mut kit.body;
    for (u, y) in [
        (u, [SOFFIT, SOFFIT + RIM]),
        (u, [FRAME - RIM, FRAME]),
        ([u[0], inside[0]], [SOFFIT + RIM, FRAME - RIM]),
        ([inside[1], u[1]], [SOFFIT + RIM, FRAME - RIM]),
    ] {
        b.extrude(&PLAN.block(u, v), y[0], y[1], WHITE, ROOF);
    }
    let lights = [SOFFIT + RIM, FRAME - RIM];
    let south = v[1] - 0.5;
    b.extrude(
        &PLAN.block(inside, [v[0], south]),
        lights[0],
        lights[1],
        BLUE,
        ROOF,
    );
    blue(
        kit,
        PLAN.wall([inside[1], south], [inside[0], south]),
        lights,
    );
    // The floor under it stands out with it.
    let foot = PLAN.block([u[0] + 1.0, u[1] - 1.0], [15.0, 24.0]);
    kit.body.extrude(&foot, 0.0, SOFFIT, LOBBY, ROOF);
    kit.solid(&foot);
    let wall = PLAN.wall([u[1] - 1.0, 24.0], [u[0] + 1.0, 24.0]);
    for k in 0..=8 {
        let along = wall.length() * f64::from(k) / 8.0;
        let rib = rect(wall.at(along, 0.15), [0.5, 1.25], wall.facing());
        kit.fine.extrude(&rib, 0.0, SOFFIT, RIB, RIB);
    }
}

/// The two dark storeys on top, the upper one cut back over a terrace on
/// the south, and the screens round the machines on the roof.
fn crown(kit: &mut Kit) {
    let whole = corners([-121.0, -13.0], [-23.6, 11.5]);
    let north = corners([-119.0, -13.0], [-23.6, -4.0]);
    let b = &mut kit.body;
    b.extrude(&PLAN.plan(&whole), FRAME, TERRACE, DEEP, ROOF);
    b.extrude(&PLAN.plan(&north), TERRACE, TOP, DEEP, ROOF);
    let blocks = [
        corners([-117.0, -72.0], [-4.0, 8.0]),
        corners([-64.0, -26.0], [-4.0, 8.0]),
    ];
    for block in &blocks {
        b.extrude(&PLAN.plan(block), TERRACE, TOP, DEEP, ROOF);
    }
    for (u, v) in [
        ([-112.0, -74.0], [-14.0, 3.0]),
        ([-62.0, -30.0], [-14.0, 3.0]),
    ] {
        b.extrude(&PLAN.block(u, v), TOP, TOP + 2.4, DARK, ROOF);
    }
    for (plan, top) in [
        (&whole, TERRACE),
        (&north, TOP),
        (&blocks[0], TOP),
        (&blocks[1], TOP),
    ] {
        let lip = inset(&PLAN.plan(plan), -0.15);
        b.extrude(&lip, top - 0.35, top + 0.1, DARK, ROOF);
    }
    let f = &mut kit.fine;
    grid(f, &PLAN.walls(&whole), [FRAME, TERRACE], 3.6);
    let walls = PLAN.walls(&north);
    grid(f, &[walls[0], walls[1], walls[3]], [TERRACE, TOP], 3.6);
    for block in &blocks {
        grid(f, &PLAN.walls(block)[1..], [TERRACE, TOP], 3.6);
    }
}
