//! First Unitarian Church (George W. Page, 1891), on North 3rd Street
//! facing St. James Park: cream stucco under tan shingles, a wide low dome
//! with a lantern behind a gabled front of three red brick arches, between
//! a round turret and a square tower with an eight-sided belfry.
//!
//! Sources: the outline is OpenStreetMap's way 34852721 (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter. Santa Clara County's
//! building outlines give 19.6 m to the top of the tower; the heights
//! under it are measured on photographs on Wikimedia Commons ("First
//! Unitarian Church of San Jose"), scaled by the outline, for shape and
//! color only. The date and the architect are on the state's plaque at its
//! door, Historical Landmark 902.

use super::kit::{arch, circle, dir, rect, Finish, Kit};
use super::st_james_square::{across, at, block, lay, oblong, relief, up};
use super::st_james_square::{EAST, NORTH, SOUTH, WEST};
use super::{Landmark, Replace};

pub const UNITARIAN: Landmark = Landmark {
    name: "First Unitarian Church",
    // Under the front of the dome.
    at: (37.339708, -121.889921),
    replaces: &[Replace::Named("The First Unitarian Church of San José")],
    bounds: [[-26.0, -1.5, -19.5], [23.0, 21.5, 21.0]],
    build,
};

/// Dark openings.
const DARK: Finish = Finish::Paint(0x24272B, 0.9, 0.0);
/// Red brick of the arches and the feet of the turret and the tower.
const BRICK: Finish = Finish::Brick(0x9C4A3A);

/// Warm cream stucco.
const CREAM: Finish = Finish::Stucco(0xE3C892);
/// Tan shingles on the domes, cones and roofs.
const TAN: Finish = Finish::Paint(0xAD8B5C, 0.95, 0.0);
/// The dark taupe of cornices, sashes and doors.
const TAUPE: Finish = Finish::Paint(0x5A5048, 0.8, 0.0);
/// The salmon red of the steps.
const SALMON: Finish = Finish::Paint(0x9C5847, 0.85, 0.0);
/// The green glass of the fanlights.
const FANLIGHT: Finish = Finish::Paint(0x5F8272, 0.4, 0.0);
/// Stained glass, dark from outside.
const STAINED: Finish = Finish::Paint(0x2B333D, 0.85, 0.0);
/// The finials' pink copper.
const COPPER: Finish = Finish::Paint(0xB9796A, 0.6, 0.2);

fn build(kit: &mut Kit) {
    let dome = at(-6.1, 0.8);
    let hall = block([2.8, 19.1], [-9.7, 9.5]);
    let b = &mut kit.body;
    b.extrude(&circle(dome, 10.4, 24), 0.0, 7.65, CREAM, TAN);
    b.extrude(&circle(dome, 10.75, 24), 7.3, 7.65, TAUPE, TAUPE);
    let slope = [
        [10.95, 7.6],
        [9.4, 9.7],
        [7.0, 11.8],
        [4.2, 13.5],
        [1.6, 14.7],
    ];
    b.turned(dome, &slope, 24, EAST, TAN);
    b.extrude(&circle(dome, 1.35, 12), 14.5, 16.0, STAINED, TAN);
    b.turned(
        dome,
        &[[1.75, 15.95], [1.3, 16.9], [0.0, 18.2]],
        12,
        EAST,
        TAN,
    );
    b.gabled(at(-12.0, 0.1), [12.0, 8.9], EAST, [8.5, 11.6], CREAM, TAN);
    b.hipped(
        at(10.95, -0.1),
        [19.2, 16.3],
        NORTH,
        [5.6, 11.2],
        CREAM,
        TAN,
    );
    b.flight(at(-18.0, 0.1), WEST, 8.6, [1.8, 0.6], 6, SALMON);
    kit.fine
        .turned(dome, &[[0.14, 18.1], [0.0, 19.0]], 6, EAST, COPPER);
    front(kit);
    turret(kit);
    tower(kit);
    // Sashes along the back.
    for along in [-7.6, -4.6, -1.5, 1.5, 4.6, 7.6] {
        let c = across(at(19.1, -0.1), EAST, along);
        let f = &mut kit.fine;
        relief(f, &oblong(1.3, [1.7, 4.1]), c, EAST, 0.08, TAUPE);
        lay(f, &oblong(1.0, [1.85, 3.95]), c, EAST, 0.1, DARK);
    }

    let f = &mut kit.fine;
    for along in [-4.8, 0.0, 4.8] {
        for (facing, v) in [(NORTH, 9.5), (SOUTH, -9.7)] {
            let c = across(at(10.95, v), facing, along);
            relief(f, &oblong(1.3, [1.7, 4.1]), c, facing, 0.08, TAUPE);
            lay(f, &oblong(1.0, [1.85, 3.95]), c, facing, 0.1, DARK);
        }
    }
    // Arched windows round the hall under the dome.
    for facing in [128.0, 149.0, 170.0, 306.0, 328.0, 350.0] {
        let p = dir(facing) * 10.36;
        let wall = [dome[0] + p.x, dome[1] + p.y];
        relief(f, &arch(1.5, [2.4, 4.9], 0.75), wall, facing, 0.12, TAUPE);
        lay(f, &arch(1.1, [2.55, 4.9], 0.55), wall, facing, 0.14, DARK);
    }

    kit.solid(&circle(dome, 10.4, 16));
    kit.solid(&hall);
    kit.solid(&block([-21.6, -12.0], [-4.3, 4.5]));
}

/// The gabled front: doors in three brick arches under three stained
/// windows.
fn front(kit: &mut Kit) {
    let c = at(-18.0, 0.1);
    let b = &mut kit.body;
    b.extrude(
        &block([-18.15, -17.0], [-4.35, 4.55]),
        5.6,
        5.85,
        TAUPE,
        TAUPE,
    );
    let f = &mut kit.fine;
    for along in [-2.85, 0.0, 2.85] {
        let c = across(c, WEST, along);
        relief(f, &arch(2.84, [0.0, 4.0], 1.42), c, WEST, 0.16, BRICK);
        lay(f, &arch(2.05, [1.8, 3.8], 1.02), c, WEST, 0.18, FANLIGHT);
        lay(f, &oblong(2.05, [1.8, 3.7]), c, WEST, 0.2, TAUPE);
        f.door_drawn([c[0], 1.8, c[1]], WEST, 2.0);
    }
    relief(f, &oblong(9.2, [8.1, 8.35]), c, WEST, 0.06, TAUPE);
    for along in [-1.9, 0.0, 1.9] {
        let c = across(c, WEST, along);
        relief(f, &arch(1.5, [6.45, 8.1], 0.75), c, WEST, 0.08, TAUPE);
        lay(f, &arch(1.1, [6.6, 8.1], 0.55), c, WEST, 0.1, STAINED);
    }
    f.barge(up(at(-18.05, 0.1), 8.25), WEST, [4.75, 3.35], 0.3, TAUPE);
}

/// The round turret at the front's north corner.
fn turret(kit: &mut Kit) {
    let c = at(-18.0, 6.9);
    let b = &mut kit.body;
    b.extrude(&circle(c, 2.45, 16), 0.0, 1.6, BRICK, SALMON);
    b.extrude(&circle(c, 2.35, 16), 1.5, 6.1, CREAM, CREAM);
    b.extrude(&circle(c, 2.6, 16), 6.0, 6.25, TAUPE, TAUPE);
    let slope = [[2.7, 6.2], [2.2, 7.6], [1.2, 8.6], [0.0, 9.3]];
    b.turned(c, &slope, 16, EAST, TAN);
    let f = &mut kit.fine;
    f.turned(c, &[[0.2, 9.1], [0.0, 10.1]], 6, EAST, COPPER);
    for facing in [WEST, WEST + 67.5, NORTH + 45.0] {
        let p = dir(facing) * 2.33;
        let wall = [c[0] + p.x, c[1] + p.y];
        relief(f, &arch(1.5, [2.3, 4.2], 0.75), wall, facing, 0.08, TAUPE);
        lay(f, &arch(1.1, [2.45, 4.2], 0.55), wall, facing, 0.1, DARK);
    }
    kit.solid(&circle(c, 2.45, 8));
}

/// The square tower at the south corner, its eight-sided belfry and cone.
fn tower(kit: &mut Kit) {
    const HALF: f64 = 2.45;
    let (u, v) = (-16.8, -6.75);
    let c = at(u, v);
    let square = |size: f64| rect(c, [size, size], EAST);
    let b = &mut kit.body;
    b.extrude(&square(2.0 * HALF), 0.0, 13.6, CREAM, TAUPE);
    b.extrude(&square(5.05), 0.0, 1.7, BRICK, SALMON);
    b.extrude(&square(5.3), 13.0, 13.45, TAUPE, TAUPE);
    b.extrude(&square(5.6), 13.4, 13.75, TAUPE, TAUPE);
    b.extrude(&circle(c, 2.05, 8), 13.7, 16.0, CREAM, CREAM);
    b.extrude(&circle(c, 2.3, 8), 15.8, 16.05, TAUPE, TAUPE);
    b.turned(c, &[[2.4, 16.0], [1.55, 17.4], [0.0, 20.2]], 8, EAST, TAN);
    let f = &mut kit.fine;
    f.turned(c, &[[0.16, 19.9], [0.0, 20.9]], 6, EAST, COPPER);
    // The belfry's sides look 22.5 degrees off the compass points.
    for facing in [67.5, 157.5, 247.5, 337.5] {
        let p = dir(facing) * 2.05 * 22.5f64.to_radians().cos();
        let wall = [c[0] + p.x, c[1] + p.y];
        let slats = Finish::Slats(0x5A5048, 0.8, 0.0);
        lay(f, &arch(1.0, [14.2, 15.0], 0.5), wall, facing, 0.05, slats);
    }
    for (facing, c) in [
        (WEST, at(u - HALF, v)),
        (NORTH, at(u, v + HALF)),
        (SOUTH, at(u, v - HALF)),
    ] {
        for along in [-1.0, 0.0, 1.0] {
            let c = across(c, facing, along);
            relief(f, &arch(0.85, [11.0, 12.0], 0.42), c, facing, 0.06, TAUPE);
            lay(f, &arch(0.6, [11.1, 12.0], 0.3), c, facing, 0.08, DARK);
        }
        lay(f, &arch(0.45, [8.0, 9.5], 0.22), c, facing, 0.05, DARK);
        if facing != NORTH {
            lay(f, &arch(0.5, [3.6, 5.6], 0.25), c, facing, 0.05, DARK);
        }
    }
    kit.solid(&square(5.05));
}
