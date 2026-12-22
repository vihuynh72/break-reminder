//! The Scottish Rite Temple (Carl Werner, 1924), on North 3rd Street facing
//! St. James Park: a white temple front of six giant Ionic columns up a
//! broad flight, under a tall blank attic with a robed figure at each end.
//! The hall stands across the back, gabled, with a sphinx on each corner.
//!
//! Sources: the outlines are OpenStreetMap's ways 39018611, 1018837524 (the
//! hall and the attic) and 1018837525 (the wings) (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter, and the block behind
//! along St. James Street is the map's. Santa Clara County's building
//! outlines give 23.4 m to the top; the heights under it are measured on
//! photographs on Wikimedia Commons ("Scottish Rite Temple (San Jose,
//! California)"), scaled by the outline, for shape and color only.

use super::kit::{arch, circle, dir, rect, Dome, Finish, Kit};
use super::st_james_square::{across, at, block, lay, oblong, relief, up};
use super::st_james_square::{EAST, NORTH, SOUTH, WEST};
use super::{Landmark, Replace};
use crate::world::{buildings::Kind, facade::Room};

pub const SCOTTISH_RITE: Landmark = Landmark {
    name: "Scottish Rite Temple",
    // Toward the back of the temple, in the map tile that holds it.
    at: (37.340055, -121.889976),
    replaces: &[Replace::Named("Scottish Rite Temple")],
    bounds: [[-44.0, -1.5, -47.0], [40.5, 24.0, 41.0]],
    build,
};

/// Dark openings.
const DARK: Finish = Finish::Paint(0x24272B, 0.9, 0.0);
/// The gilt doors.
const GOLD: Finish = Finish::Paint(0xC9A247, 0.35, 0.7);

/// White stone and terra cotta, and the shade in its niches.
const STONE: Finish = Finish::Panels {
    rgb: 0xE4E0D4,
    size: [1.5, 0.75],
    joint: 0.03,
    tone: 0.1,
};
const TRIM: Finish = Finish::Paint(0xE8E4D9, 0.75, 0.0);
const NICHE: Finish = Finish::Paint(0xB9B4A6, 0.9, 0.0);
/// The hall's roof.
const ROOF: Finish = Finish::Paint(0xB3AEA2, 0.9, 0.0);
/// The worn tan of the steps.
const STEP: Finish = Finish::Paint(0xCDBFA8, 0.9, 0.0);
/// The windows' brown frames, and the glass in them.
const BROWN: Finish = Finish::Paint(0x6E4A36, 0.7, 0.0);
const PANES: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x2A2E33,
    floor: 4.8,
    ground: 7.6,
};
/// The pierced screen over the doors.
const BRONZE: Finish = Finish::Paint(0x46584E, 0.6, 0.4);

/// Its wall to 3rd Street and that wall's middle, the top of the portico's
/// floor, and the middle of the columns.
const WALL: f64 = -30.0;
const MIDDLE: f64 = -0.2;
const FLOOR: f64 = 2.5;
const COLUMNS: f64 = -32.2;

fn build(kit: &mut Kit) {
    let (front, floor) = (WALL, FLOOR);
    let b = &mut kit.body;
    // The wings: `out` m proud of their walls between two heights.
    let wings = |out: f64| block([front - out, -15.0], [-21.9 - out, 21.5 + out]);
    b.extrude(&wings(0.0), 0.0, 14.0, STONE, TRIM);
    b.extrude(&wings(0.25), 0.0, 1.5, TRIM, TRIM);
    b.extrude(&wings(0.1), 8.3, 8.6, TRIM, TRIM);
    b.extrude(&wings(0.6), 13.9, 14.5, TRIM, TRIM);
    b.extrude(&wings(-0.1), 14.4, 16.2, TRIM, Finish::Deck(0));
    hall(kit);
    let b = &mut kit.body;
    // Behind it along St. James Street.
    let annex = Finish::Windows {
        kind: Kind::Office,
        look: 13,
        floor: 4.0,
        ground: 4.5,
    };
    let annex_plan = block([5.0, 45.0], [-1.8, 26.3]);
    b.extrude(&annex_plan, 0.0, 9.0, annex, Finish::Deck(0));

    // The portico's floor, entablature and attic.
    b.extrude(
        &block([-33.2, front + 0.5], [-9.5, 9.4]),
        0.0,
        floor,
        TRIM,
        TRIM,
    );
    b.extrude(
        &block([-33.0, front + 0.5], [-9.4, 9.3]),
        12.8,
        14.7,
        TRIM,
        TRIM,
    );
    b.extrude(
        &block([-33.6, front + 0.5], [-10.0, 9.9]),
        14.65,
        15.5,
        TRIM,
        TRIM,
    );
    b.extrude(&block([-32.0, -15.0], [-9.2, 9.1]), 15.4, 18.5, STONE, TRIM);
    b.extrude(&block([-32.3, -26.7], [-9.5, 9.4]), 18.4, 18.75, TRIM, TRIM);
    b.flight(at(-33.2, -0.05), WEST, 17.1, [floor, 0.38], 9, STEP);
    columns(kit);
    figures(kit);
    windows(kit);

    kit.solid(&block([front, -15.0], [-21.9, 21.5]));
    kit.solid(&block([-15.8, 5.1], [-23.0, 22.5]));
    kit.solid(&annex_plan);
    kit.solid(&block([-36.6, front], [-11.0, 10.9]));
}

/// The hall across the back: a low gable to each side, crested, between
/// corner blocks with a sphinx on each.
fn hall(kit: &mut Kit) {
    const EAVE: f64 = 19.0;
    const RISE: f64 = 3.6;
    let (u, v, half) = (-5.35, [-23.0, 22.5], 10.45);
    let c = at(u, -0.25);
    let b = &mut kit.body;
    let size = [45.5, 2.0 * half];
    b.gabled(c, size, NORTH, [EAVE, EAVE + RISE], STONE, ROOF);
    for (low, high, out) in [(17.0, 17.2, 0.1), (18.5, 19.0, 0.35)] {
        let band = rect(c, [size[0] + 2.0 * out, size[1] + 2.0 * out], NORTH);
        b.extrude(&band, low, high, TRIM, TRIM);
    }
    for (facing, v) in [(SOUTH, v[0]), (NORTH, v[1])] {
        let wall = at(u, v);
        let f = &mut kit.fine;
        f.barge(up(wall, EAVE), facing, [half, RISE], 0.5, TRIM);
        // The cresting up both slopes.
        for k in -6..=6 {
            let along = f64::from(k) * 1.3;
            let [x, z] = across(wall, facing, along);
            let y = EAVE + 0.15 + RISE * (1.0 - along.abs() / half);
            let leaf = [[0.35, 0.0], [0.0, 0.75], [-0.35, 0.0]];
            f.upright(&leaf, [x, y, z], facing, 0.2, TRIM);
        }
        for along in [1.2 - half, half - 1.2] {
            let c = across(wall, facing, along);
            relief(f, &oblong(2.4, [0.0, 18.5]), c, facing, 0.35, TRIM);
            relief(f, &oblong(1.9, [17.35, 18.3]), c, facing, 0.42, NICHE);
            let [inward, away] = [-1.0, 0.6].map(|out| {
                let p = dir(facing) * out;
                [c[0] + p.x, c[1] + p.y]
            });
            f.extrude(&rect(inward, [2.4, 2.4], EAST), 18.9, 19.8, TRIM, TRIM);
            f.extrude(
                &rect(inward, [1.0, 2.0], facing + 90.0),
                19.7,
                20.5,
                TRIM,
                TRIM,
            );
            let chest = [(inward[0] + away[0]) / 2.0, (inward[1] + away[1]) / 2.0];
            f.frustum(chest, [0.5, 0.35], [19.7, 21.6], 8, [TRIM, TRIM]);
        }
    }
}

/// Six Ionic columns on square bases.
fn columns(kit: &mut Kit) {
    for k in 0..6 {
        let v = -7.95 + 3.16 * f64::from(k);
        let c = at(COLUMNS, v);
        let b = &mut kit.body;
        b.extrude(&circle(c, 0.62, 12), FLOOR, 12.1, TRIM, TRIM);
        b.extrude(&rect(c, [1.2, 1.7], EAST), 12.0, 12.85, TRIM, TRIM);
        let f = &mut kit.fine;
        let base = rect(c, [1.6, 1.6], EAST);
        f.extrude(&base, FLOOR - 0.05, FLOOR + 0.4, TRIM, TRIM);
        // The volutes, rolled out past the shaft.
        for along in [-0.72, 0.72] {
            let [x, z] = across(at(COLUMNS - 0.6, v), WEST, along);
            f.upright(&circle([0.0, 0.0], 0.36, 8), [x, 12.2, z], WEST, 0.2, TRIM);
        }
    }
}

/// What stands about the front: the robed figures at the attic's ends and
/// the leaves along its top, the tripod urns beside the steps and the two
/// sphinxes before the wings.
fn figures(kit: &mut Kit) {
    let f = &mut kit.fine;
    let attic = at(-32.0, -0.05);
    for along in [-7.7, 7.7] {
        lay(
            f,
            &arch(1.9, [15.55, 17.4], 0.9),
            across(attic, WEST, along),
            WEST,
            0.05,
            NICHE,
        );
        let c = across(at(-32.35, -0.05), WEST, along);
        f.frustum(c, [0.5, 0.32], [15.5, 17.4], 8, [TRIM, TRIM]);
        let head = Dome {
            center: c,
            radius: 0.22,
            base: 17.38,
            rise: 0.42,
        };
        f.dome(&head, TRIM);
    }
    // A low cresting of leaves, the ones at the ends taller.
    for k in -8i32..=8 {
        let [x, z] = across(attic, WEST, 1.12 * f64::from(k));
        let tall = if k.abs() == 8 { 0.8 } else { 0.45 };
        let leaf = [[0.4, 0.0], [0.0, tall], [-0.4, 0.0]];
        f.upright(&leaf, [x, 18.7, z], WEST, 0.25, TRIM);
    }
    for v in [-9.9, 9.8] {
        let pedestal = block([-36.4, -34.4], [v - 1.0, v + 1.0]);
        kit.body.extrude(&pedestal, 0.0, 2.4, TRIM, TRIM);
        let c = at(-35.4, v);
        f.frustum(c, [0.42, 0.3], [2.35, 4.3], 8, [TRIM, TRIM]);
        f.frustum(c, [0.45, 1.05], [4.25, 4.8], 12, [TRIM, NICHE]);
    }
    for v in [MIDDLE - 15.7, MIDDLE + 15.7] {
        f.extrude(
            &block([-33.2, -30.6], [v - 0.6, v + 0.6]),
            0.0,
            1.0,
            TRIM,
            TRIM,
        );
        f.extrude(
            &block([-33.0, -30.8], [v - 0.35, v + 0.35]),
            0.95,
            1.6,
            TRIM,
            TRIM,
        );
        f.frustum(at(-32.6, v), [0.38, 0.25], [1.55, 2.4], 8, [TRIM, TRIM]);
    }
}

/// The doors under their bronze screen, and two rows of windows round the
/// wings.
fn windows(kit: &mut Kit) {
    let f = &mut kit.fine;
    let c = at(WALL, -0.05);
    relief(f, &oblong(3.4, [FLOOR, 9.0]), c, WEST, 0.12, TRIM);
    lay(f, &oblong(2.6, [5.2, 8.6]), c, WEST, 0.14, BRONZE);
    lay(f, &oblong(2.2, [FLOOR, 5.0]), c, WEST, 0.14, GOLD);
    f.door_drawn([c[0], FLOOR, c[1]], WEST, 2.2);
    for side in [-1.0, 1.0] {
        let c = across(c, WEST, 3.16 * side);
        lay(f, &oblong(1.4, [9.4, 11.6]), c, WEST, 0.05, DARK);
        // The outer bays: a medallion over a narrow grille.
        let [x, z] = across(c, WEST, 3.16 * side);
        let round = circle([0.0, 11.2], 0.55, 10);
        lay(f, &round, [x, z], WEST, 0.05, BRONZE);
        lay(f, &oblong(0.8, [5.2, 7.9]), [x, z], WEST, 0.05, DARK);
    }
    let front = at(WALL, MIDDLE);
    let side = |v: f64| at(-22.9, v);
    let bays = [-19.0, -15.7, -12.4, 12.4, 15.7, 19.0].map(|along| (front, WEST, along));
    let north = [-4.2, 0.0, 4.2].map(|along| (side(21.5), NORTH, along));
    let south = [-4.2, 0.0, 4.2].map(|along| (side(-21.9), SOUTH, along));
    for (c, facing, along) in bays.into_iter().chain(north).chain(south) {
        let c = across(c, facing, along);
        for (width, sill, head) in [(1.7, 4.3, 7.2), (1.3, 9.4, 11.4)] {
            let frame = oblong(width + 0.3, [sill - 0.15, head + 0.15]);
            relief(f, &frame, c, facing, 0.08, BROWN);
            lay(f, &oblong(width, [sill, head]), c, facing, 0.1, PANES);
        }
        // Under each a pierced panel, or the niche behind a sphinx.
        if along.abs() == 15.7 {
            relief(f, &oblong(2.3, [1.4, 3.6]), c, facing, 0.2, TRIM);
            lay(f, &oblong(1.5, [1.5, 3.1]), c, facing, 0.22, NICHE);
        } else {
            lay(f, &oblong(0.8, [2.0, 3.2]), c, facing, 0.05, NICHE);
        }
    }
}
