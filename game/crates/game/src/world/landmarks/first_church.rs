//! The old First Church of Christ, Scientist (Willis Polk, 1905), on St.
//! James Street facing St. James Park: a white Greek cross under a low
//! saucer dome, four giant columns and a pediment to the park. It has stood
//! empty for decades, and is drawn as it stands: windows boarded with
//! plywood, render fallen off the brick in places, roofs rusted.
//!
//! Sources: the outline is OpenStreetMap's way 158248745 (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter. Santa Clara County's
//! building outlines give 19.1 m to the top of the dome; the heights under
//! it are measured on photographs on Wikimedia Commons ("First Church of
//! Christ Scientist (San Jose, California)"), scaled by the outline, for
//! shape and color only.

use super::kit::{circle, inset, rect, Finish, Kit};
use super::st_james_square::{across, at, block, lay, oblong, up};
use super::st_james_square::{EAST, NORTH, SOUTH, WEST};
use super::{Landmark, Replace};

pub const FIRST_CHURCH: Landmark = Landmark {
    name: "First Church of Christ, Scientist",
    at: (37.339621, -121.892301),
    replaces: &[Replace::Named("First Church of Christ, Scientist")],
    bounds: [[-18.0, -1.5, -21.0], [19.5, 19.5, 21.0]],
    build,
};

/// White render, weathered.
const RENDER: Finish = Finish::Stucco(0xE4E1D8);
const CORNICE: Finish = Finish::Paint(0xDCD8CD, 0.85, 0.0);
/// Rusted standing seam roofs, and the dome's white metal.
const RUST: Finish = Finish::Paint(0x7A4A3A, 0.8, 0.1);
const SAUCER: Finish = Finish::Paint(0xD6D6D2, 0.7, 0.1);
/// Brick where the render has fallen.
const BRICK: Finish = Finish::Brick(0x7E4534);
/// The green cloth tied round the capitals.
const CLOTH: Finish = Finish::Paint(0x2F5445, 0.95, 0.0);
/// Plywood over the windows.
const PLYWOOD: Finish = Finish::Paint(0xA9683C, 0.9, 0.0);

/// The middle of the front, under the dome.
const MID: f64 = -0.3;

fn build(kit: &mut Kit) {
    let b = &mut kit.body;
    // One floor in the corners of the cross.
    let low = block([-10.2, 9.6], [-13.9, 14.0]);
    b.extrude(&low, 0.0, 5.7, RENDER, Finish::Deck(0));
    b.extrude(&inset(&low, -0.25), 5.55, 5.95, CORNICE, Finish::Deck(0));
    // The arms: to the portico, to both sides and to the back.
    b.extrude(
        &block([-6.3, 5.7], [-13.9, -8.0]),
        0.0,
        10.9,
        RENDER,
        CORNICE,
    );
    b.extrude(
        &block([-6.3, 5.7], [-8.6, 12.9]),
        0.0,
        11.8,
        RENDER,
        CORNICE,
    );
    b.extrude(
        &block([-11.7, 11.1], [-4.8, 8.3]),
        0.0,
        12.0,
        RENDER,
        CORNICE,
    );
    b.extrude(
        &block([-12.0, 11.4], [-5.1, 8.6]),
        11.55,
        12.0,
        CORNICE,
        CORNICE,
    );
    let gable = [RUST, RENDER];
    b.roof(
        at(MID, -12.4),
        [8.0, 13.0],
        NORTH,
        [10.9, 13.1],
        false,
        gable,
    );
    b.roof(
        at(MID, 2.0),
        [22.0, 12.8],
        NORTH,
        [11.75, 14.0],
        false,
        gable,
    );
    b.roof(
        at(MID, 1.75),
        [22.8, 13.8],
        EAST,
        [12.0, 14.3],
        false,
        gable,
    );
    b.extrude(&block([-5.6, 4.8], [12.5, 17.1]), 0.0, 8.0, RENDER, CORNICE);
    b.roof(
        at(-0.4, 15.0),
        [11.0, 5.0],
        EAST,
        [7.95, 9.0],
        true,
        [RUST, RENDER],
    );
    // The saucer dome on its drum.
    let c = at(MID, 1.75);
    b.extrude(&circle(c, 5.2, 24), 11.5, 15.45, RENDER, CORNICE);
    b.extrude(&circle(c, 5.75, 24), 15.4, 16.0, CORNICE, CORNICE);
    let slope = [
        [5.3, 15.95],
        [4.6, 17.2],
        [3.3, 18.3],
        [1.7, 18.95],
        [0.0, 19.1],
    ];
    b.turned(c, &slope, 24, EAST, SAUCER);

    // The portico.
    b.extrude(
        &block([-6.6, 6.0], [-16.6, -13.5]),
        0.0,
        1.0,
        CORNICE,
        CORNICE,
    );
    b.extrude(
        &block([-6.5, 5.9], [-16.3, -13.5]),
        9.15,
        10.5,
        CORNICE,
        CORNICE,
    );
    b.extrude(
        &block([-6.85, 6.25], [-16.65, -13.5]),
        10.45,
        10.95,
        CORNICE,
        CORNICE,
    );
    b.flight(at(MID, -16.6), SOUTH, 11.4, [1.0, 0.36], 6, CORNICE);
    for k in 0..4 {
        let c = at(-5.4 + 3.4 * f64::from(k), -15.6);
        b.extrude(&circle(c, 0.56, 12), 1.0, 8.6, CORNICE, CORNICE);
        b.extrude(&circle(c, 0.68, 8), 7.8, 8.6, CLOTH, CLOTH);
        b.extrude(&rect(c, [1.6, 1.2], EAST), 8.5, 9.2, CORNICE, CORNICE);
        kit.fine
            .extrude(&rect(c, [1.4, 1.4], EAST), 0.95, 1.35, CORNICE, CORNICE);
    }
    boards(kit);

    kit.solid(&block([-10.2, 9.6], [-13.9, 14.0]));
    kit.solid(&block([-11.7, 11.1], [-4.8, 8.3]));
    kit.solid(&block([-5.6, 4.8], [13.9, 17.1]));
    kit.solid(&block([-6.6, 6.0], [-18.4, -13.8]));
}

/// The boarded windows and doors, and the arms' raking cornices.
fn boards(kit: &mut Kit) {
    let f = &mut kit.fine;
    f.barge(up(at(MID, -16.45), 10.95), SOUTH, [6.5, 2.15], 0.3, CORNICE);
    // Each side's gable, the corners' wall and the wall over their roofs.
    for (gable, low, wall, facing) in [(-11.7, -10.2, -6.3, WEST), (11.1, 9.6, 5.7, EAST)] {
        let c = at(gable, 1.75);
        f.barge(up(c, 12.0), facing, [6.9, 2.30], 0.3, CORNICE);
        for along in [-3.0, 0.0, 3.0] {
            let c = across(c, facing, along);
            lay(f, &oblong(1.3, [6.3, 9.0]), c, facing, 0.05, PLYWOOD);
        }
        for (c, width, span) in [
            (at(wall, -10.8), 1.2, [6.8, 9.0]),
            (at(wall, -6.8), 1.2, [6.8, 9.0]),
            (at(wall, 10.7), 1.2, [6.8, 9.0]),
            (at(low, -7.6), 1.1, [1.8, 3.4]),
            (at(low, -11.6), 1.3, [1.0, 3.7]),
            (at(low, 11.0), 1.2, [1.6, 3.6]),
        ] {
            lay(f, &oblong(width, span), c, facing, 0.05, PLYWOOD);
        }
    }
    let c = at(MID, -13.9);
    for along in [-3.4, 0.0, 3.4] {
        let c = across(c, SOUTH, along);
        lay(f, &oblong(1.6, [1.0, 4.4]), c, SOUTH, 0.05, PLYWOOD);
        lay(f, &oblong(1.2, [6.4, 8.4]), c, SOUTH, 0.05, PLYWOOD);
    }
    f.door_drawn([c[0], 1.0, c[1]], SOUTH, 1.6);

    // The west arm's south corner is all plywood, with brick along it.
    let corner = at(-11.7, -4.8);
    let wall = across(corner, WEST, -1.15);
    lay(f, &oblong(2.3, [0.0, 11.5]), wall, WEST, 0.09, PLYWOOD);
    lay(
        f,
        &oblong(3.0, [0.0, 11.5]),
        across(corner, SOUTH, 1.5),
        SOUTH,
        0.09,
        PLYWOOD,
    );
    for (along, span) in [
        (-2.5, [0.0, 4.6]),
        (-2.35, [4.6, 6.2]),
        (-2.45, [9.0, 10.6]),
    ] {
        let c = across(corner, WEST, along);
        lay(f, &oblong(0.7, span), c, WEST, 0.07, BRICK);
    }
    // Brick shows under the west corner's eaves, in steps.
    let low = at(-10.2, -9.35);
    for ([left, right], span) in [
        ([-4.4, 2.8], [5.1, 5.55]),
        ([-2.2, 1.6], [4.3, 5.1]),
        ([-1.6, 0.9], [3.6, 4.3]),
        ([-0.9, 0.2], [2.8, 3.6]),
    ] {
        let c = across(low, WEST, (left + right) / 2.0);
        lay(f, &oblong(right - left, span), c, WEST, 0.06, BRICK);
    }
}
