//! The old fruit cannery between the Campbell water tower and the railroad
//! (1909 and later), now Water Tower Plaza: long brick halls under rows of
//! north lights, a two-storey brick warehouse with a ridge vent and one
//! with red shutters along the tracks, an arched way in on Orchard City
//! Drive, and at the south-west corner gabled lofts in pale blue boards
//! over brick.
//!
//! Sources: every plan and height (north lights 7.1 and 8.8 m, hall gable
//! 11.9 m, warehouse 7.4 m at its eaves and 12.6 m at its vent, lofts 15.8
//! m) is measured from the 2020 USGS 3DEP lidar survey of the county. The
//! walls and colors are by eye from photographs on Wikimedia Commons
//! (category "Buildings in Campbell, California") and the city's "Historic
//! Downtown Walking Tour", for shape and color only. The way in stands
//! where the street trees leave a gap; the sides toward the yards, in no
//! picture, are plain brick.

use super::campbell_fronts::{Face, FLAT_ROOF, LOBBY, OFFICE};
use super::kit::{Finish, Kit, Room};
use super::office_walls::Frame;
use super::trim::bands;
use super::{Landmark, Replace};

pub const CANNERY: Landmark = Landmark {
    name: "Water Tower Plaza",
    at: (37.285450, -121.944050),
    // The map runs the halls and the lofts together as one.
    replaces: &[Replace::Containing(37.285640, -121.944250)],
    bounds: [[-72.0, -2.5, -70.0], [51.0, 17.5, 67.0]],
    build,
};

const BRICK: Finish = Finish::Brick(0x9A4A37);
const COPING: Finish = Finish::Paint(0xDEDACE, 0.8, 0.0);
const CREAM: Finish = Finish::Paint(0xDDD3BB, 0.8, 0.0);
const SHINGLE: Finish = Finish::Paint(0x6A6158, 0.95, 0.0);
const SLATE: Finish = Finish::Paint(0x54585C, 0.95, 0.0);
const TIN: Finish = Finish::Paint(0xA4A7A6, 0.7, 0.2);
const CORRUGATED: Finish = Finish::Panels {
    rgb: 0xA8AFB3,
    size: [0.22, 12.0],
    joint: 0.07,
    tone: 0.25,
};
/// White boards and battens, and the lofts' pale blue boards.
const BATTENS: Finish = Finish::Panels {
    rgb: 0xD8D3C6,
    size: [0.42, 14.0],
    joint: 0.05,
    tone: 0.3,
};
const BOARDS: Finish = Finish::Panels {
    rgb: 0xB3C2C8,
    size: [60.0, 0.24],
    joint: 0.03,
    tone: 0.3,
};
const SASH: Finish = Finish::Paint(0xDAD8CF, 0.6, 0.0);
const STEEL: Finish = Finish::Paint(0x33393D, 0.6, 0.2);
const SHUTTER: Finish = Finish::Paint(0xA04048, 0.8, 0.0);
const AWNING: Finish = Finish::Paint(0x2F4D8C, 0.85, 0.0);
const INK: Finish = Finish::Paint(0x6F6552, 0.7, 0.0);
const IRON: Finish = Finish::Paint(0x4A2E28, 0.7, 0.1);
/// The north lights' glass.
const LIGHTS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x39454A,
    floor: 9.0,
    ground: 9.0,
};

/// u runs along Orchard City Drive's side of the cannery toward the tracks
/// and v away from the drive.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 123.1,
};
const DRIVE: f64 = 33.1;
const TRACKS: f64 = 123.1;
const TOWER: f64 = 303.1;

fn block(u: [f64; 2], v: [f64; 2]) -> Vec<[f64; 2]> {
    AXES.block(u, v)
}

/// A wall facing `facing` whose left end, as one faces it, is at `[u, v]`.
fn wall(left: [f64; 2], facing: f64) -> Face {
    Face {
        left: AXES.at(left[0], left[1]),
        facing,
    }
}

fn build(kit: &mut Kit) {
    halls(kit);
    way_in(kit);
    yard_sheds(kit);
    warehouses(kit);
    lofts(kit);
}

/// A row of north lights over `u`, from each `v` to the next, falling from
/// `y[1]` at its glass to `y[0]`.
fn north_lights(kit: &mut Kit, u: [f64; 2], vs: &[f64], y: [f64; 2]) {
    let long = u[1] - u[0];
    for v in vs.windows(2) {
        let plan = block(u, [v[0], v[1]]);
        kit.body
            .sloped(&plan, y[0] - 1.0, y, DRIVE, COPING, SHINGLE);
        let glass = wall([u[1], v[0]], DRIVE);
        let size = [long - 1.6, y[1] - y[0] - 0.55];
        let lights = (long / 1.5) as u32;
        let at = [long / 2.0, y[0] + 0.3];
        glass.window(kit, at, size, [lights, 1], [LIGHTS, SASH]);
    }
}

/// The two halls on the drive: brick to a pale coping, the north lights
/// behind it, and the west one's long gable at the back.
fn halls(kit: &mut Kit) {
    let west = block([-47.4, -9.0], [-48.7, 0.0]);
    let east = block([-9.0, 24.3], [-48.7, -23.0]);
    kit.solid(&west);
    kit.solid(&east);
    let b = &mut kit.body;
    b.extrude(&west, 0.0, 7.1, BRICK, FLAT_ROOF);
    b.extrude(&east, 0.0, 5.3, BRICK, FLAT_ROOF);
    bands(b, &west, [7.0, 7.9], 0.4, -0.2, BRICK);
    bands(b, &west, [7.8, 8.25], 0.55, -0.27, COPING);
    bands(b, &east, [5.2, 7.0], 0.4, -0.2, BRICK);
    // The drive's side has a deeper parapet.
    let drive = wall([24.3, -48.7], DRIVE);
    drive.block(b, [0.0, 71.7], [6.95, 8.7], [-0.5, 0.3], COPING);
    drive.block(b, [0.0, 71.7], [8.55, 8.8], [-0.5, 0.45], COPING);
    let teeth = [-47.6, -42.0, -36.6, -31.0, -25.4, -19.8, -14.2];
    north_lights(kit, [-46.8, -9.5], &teeth, [7.2, 8.8]);
    north_lights(kit, [-8.6, 23.9], &[-47.9, -40.4, -32.1, -23.6], [5.3, 7.1]);
    let middle = AXES.at(-28.2, -7.1);
    kit.body
        .gabled(middle, [38.0, 14.2], TRACKS, [9.3, 11.9], COPING, SHINGLE);
    let north = wall([-9.5, -14.2], DRIVE);
    north.window(kit, [18.6, 8.2], [36.0, 0.85], [24, 1], [LIGHTS, SASH]);
    // The side toward the water tower.
    let side = wall([-47.4, -48.7], TOWER);
    for v in [6.0, 13.5, 21.0, 28.5, 37.5, 44.5] {
        for y in [1.0, 4.5] {
            side.window(kit, [v, y], [2.3, 1.8], [2, 1], [OFFICE, SASH]);
        }
    }
    side.window(kit, [41.2, 8.35], [5.0, 1.1], [6, 1], [OFFICE, STEEL]);
    let yard = wall([24.3, -23.0], TRACKS);
    for x in [5.0, 13.0, 21.0] {
        yard.window(kit, [x, 1.0], [2.4, 2.2], [2, 2], [OFFICE, SASH]);
    }
}

/// The drive's front: a cream portal round a great half-round window with
/// the plaza's name over the doors, and windows under blue awnings between
/// brick piers.
fn way_in(kit: &mut Kit) {
    let drive = wall([24.3, -48.7], DRIVE);
    let middle = 50.3;
    let b = &mut kit.body;
    drive.block(
        b,
        [middle - 4.0, middle + 4.0],
        [0.0, 7.1],
        [-0.1, 0.35],
        CREAM,
    );
    let portal = Face {
        left: [drive.p(0.0, 0.0, 0.35)[0], drive.p(0.0, 0.0, 0.35)[2]],
        facing: DRIVE,
    };
    let look = [LOBBY, STEEL, CREAM];
    portal.arched(kit, [middle, 4.15, 4.2], [5.2, 2.55, 0.35], 4, look);
    portal.shop(
        kit,
        [middle - 1.7, middle + 1.7],
        [0.3, 2.9],
        [3, 1],
        [LOBBY, STEEL, CREAM],
    );
    let s = &mut kit.fine;
    let at = portal.p(middle, 3.3, 0.04);
    s.weighted_letters(at, DRIVE, "WATER TOWER PLAZA", 0.5, 0.15, INK);
    for k in 0..15 {
        let x = 3.4 + 4.65 * f64::from(k);
        if (x - middle).abs() < 6.0 {
            continue;
        }
        drive.window(kit, [x, 0.9], [3.3, 2.0], [3, 1], [OFFICE, STEEL]);
        let run = [x - 1.8, x + 1.8];
        drive.awning(&mut kit.fine, run, [2.9, 3.6], 0.9, AWNING);
    }
}

/// The lower roofs between the halls and the tracks.
fn yard_sheds(kit: &mut Kit) {
    for (u, v, top) in [
        ([-9.0, 3.0], [-16.4, -4.9], 6.4),
        ([5.5, 16.0], [-15.4, -4.9], 6.4),
        ([-47.2, -28.0], [-0.1, 4.0], 6.8),
        ([26.0, 40.8], [8.5, 16.1], 7.4),
    ] {
        let plan = block(u, v);
        kit.solid(&plan);
        kit.body.extrude(&plan, 0.0, top, BATTENS, FLAT_ROOF);
    }
    let long = [
        ([2.2, 5.7], [27.6, 20.6], 0.0),
        ([20.8, 0.4], [32.0, 11.0], 90.0),
    ];
    for (middle, size, turn) in long {
        let along = TRACKS + turn;
        let ridge = if turn == 0.0 { 9.2 } else { 8.6 };
        let plan = super::kit::rect(AXES.at(middle[0], middle[1]), size, along);
        kit.solid(&plan);
        kit.body.gabled(
            AXES.at(middle[0], middle[1]),
            size,
            along,
            [7.1, ridge],
            BRICK,
            SHINGLE,
        );
    }
}

/// The brick warehouses along the tracks. The north one has two storeys of
/// windows with low arches, iron ties across its front and a vent along its
/// ridge; the south one has shuttered windows under a screen of tin.
fn warehouses(kit: &mut Kit) {
    let north = block([26.4, 41.0], [-15.5, 8.6]);
    kit.solid(&north);
    let middle = AXES.at(33.7, -3.45);
    let b = &mut kit.body;
    b.gabled(middle, [24.1, 14.6], DRIVE, [7.3, 10.8], BRICK, TIN);
    // Brick gables stand a little over the roof.
    for (v, facing) in [(-15.5, DRIVE), (8.6, DRIVE + 180.0)] {
        let [x, z] = AXES.at(33.7, v);
        let gable = [
            [-7.4, 6.5],
            [7.4, 6.5],
            [7.4, 7.6],
            [0.0, 11.2],
            [-7.4, 7.6],
        ];
        b.upright(&gable, [x, 0.0, z], facing, 0.5, BRICK);
    }
    let vent = AXES.at(33.7, -3.5);
    b.gabled(vent, [10.8, 2.6], DRIVE, [11.7, 12.6], CORRUGATED, TIN);
    let track = wall([41.0, 8.6], TRACKS);
    for x in [6.5, 11.8, 17.3] {
        let look = [OFFICE, SASH, BRICK];
        track.arched(kit, [x, 1.0, 3.1], [1.75, 0.35, 0.3], 2, look);
        track.arched(kit, [x, 4.15, 5.65], [1.75, 0.35, 0.3], 2, look);
        let sill = [x - 1.1, x + 1.1];
        track.block(&mut kit.fine, sill, [0.8, 1.0], [-0.1, 0.12], COPING);
    }
    for y in [0.55, 3.8, 6.45] {
        track.block(
            &mut kit.fine,
            [0.0, 24.1],
            [y, y + 0.12],
            [-0.1, 0.08],
            IRON,
        );
    }

    let south = block([17.0, 41.0], [16.0, 43.0]);
    let end = block([17.0, 41.0], [42.9, 51.5]);
    kit.solid(&south);
    kit.solid(&end);
    let b = &mut kit.body;
    b.extrude(&south, 0.0, 5.7, BRICK, FLAT_ROOF);
    let middle = AXES.at(29.0, 29.5);
    b.roof(
        middle,
        [27.0, 23.6],
        DRIVE,
        [5.65, 9.2],
        false,
        [SHINGLE, BATTENS],
    );
    b.extrude(&end, 0.0, 5.4, BRICK, FLAT_ROOF);
    let track = wall([41.0, 51.5], TRACKS);
    track.block(b, [2.0, 35.5], [5.65, 7.4], [-0.35, 0.05], CORRUGATED);
    track.block(b, [0.0, 35.5], [5.5, 5.75], [-0.4, 0.1], BRICK);
    for x in [12.0, 28.8] {
        track.arched(
            kit,
            [x, 0.95, 2.7],
            [1.9, 0.95, 0.25],
            2,
            [OFFICE, SASH, BRICK],
        );
        for side in [-1.5, 1.5] {
            let leaf = [x + side - 0.48, x + side + 0.48];
            track.block(&mut kit.fine, leaf, [0.95, 3.4], [-0.1, 0.08], SHUTTER);
        }
    }
}

/// The lofts: two pairs of gabled ranges, pale boards over a brick base,
/// with steel windows, a flat block at each end and a court between.
fn lofts(kit: &mut Kit) {
    const BASE: f64 = 6.6;
    for (u, v, top) in [
        ([-47.5, -34.0], [4.0, 12.6], 11.3),
        ([-47.5, -34.0], [41.1, 49.6], 11.0),
        ([-38.5, -34.0], [12.5, 41.2], 10.4),
        ([-34.1, -7.0], [21.9, 30.6], 3.8),
        ([-46.0, -39.5], [45.8, 51.2], 12.8),
    ] {
        let plan = block(u, v);
        kit.solid(&plan);
        let look = if top < BASE { BRICK } else { BOARDS };
        kit.body.extrude(&plan, 0.0, top, look, FLAT_ROOF);
    }
    for (u, v, [eave, ridge]) in [
        ([-47.6, -36.0], [12.5, 25.6], [12.7, 15.3]),
        ([-47.6, -36.0], [28.2, 41.3], [12.9, 15.3]),
        ([-36.1, -17.0], [7.0, 22.0], [13.0, 15.7]),
        ([-36.1, -4.5], [30.5, 45.8], [13.1, 15.8]),
    ] {
        kit.solid(&block(u, v));
        let middle = AXES.at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
        let size = [u[1] - u[0], v[1] - v[0]];
        kit.body
            .gabled(middle, size, TRACKS, [eave, ridge], BOARDS, SLATE);
    }
    // The brick base, a little proud, on the street's side and the south.
    let street = wall([-47.6, 4.0], TOWER);
    let south = wall([-36.0, 45.8], DRIVE + 180.0);
    let court = wall([-17.0, 22.0], TRACKS);
    let b = &mut kit.body;
    street.block(b, [0.0, 45.6], [0.0, BASE], [-0.1, 0.12], BRICK);
    south.block(b, [0.0, 31.5], [0.0, BASE], [-0.1, 0.12], BRICK);
    for (x, top) in [
        (4.3, 3),
        (12.0, 4),
        (18.0, 4),
        (27.6, 4),
        (33.6, 4),
        (41.0, 3),
    ] {
        for k in 0..top {
            let y = 1.0 + 3.4 * f64::from(k);
            let out = if y < BASE { 0.13 } else { 0.01 };
            let [px, _, pz] = street.p(0.0, 0.0, out);
            let face = Face {
                left: [px, pz],
                facing: TOWER,
            };
            face.window(kit, [x, y], [2.6, 2.1], [3, 2], [OFFICE, STEEL]);
        }
    }
    let [px, _, pz] = south.p(0.0, 0.0, 0.13);
    let lower = Face {
        left: [px, pz],
        facing: DRIVE + 180.0,
    };
    for k in 0..6 {
        let x = 3.0 + 5.0 * f64::from(k);
        for y in [1.0, 4.4] {
            lower.window(kit, [x, y], [2.6, 2.0], [3, 2], [OFFICE, STEEL]);
        }
        south.window(kit, [x, 8.2], [2.6, 2.6], [3, 2], [OFFICE, STEEL]);
    }
    for x in [3.5, 7.5, 11.5] {
        court.window(kit, [x, 8.0], [2.2, 2.4], [2, 2], [OFFICE, STEEL]);
    }
}
