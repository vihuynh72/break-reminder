//! The apartment towers that mark San Pedro Square from the freeway: the
//! brick and cream one at 77 North Almaden Avenue and the two of blue glass
//! at 188 West Saint James Street.
//!
//! Sources: the outlines are OpenStreetMap's (ways 353773314 at 77 North
//! Almaden; 495569630, 495569631, 1095063166 and 1095063167 at 188 West Saint
//! James; © OpenStreetMap contributors, ODbL), given here as spans along and
//! across the streets to half a meter, as are the 66 m, the 69 m and the
//! floors. The podium's height, where the tower stands on it and the rest are
//! by eye from photographs of the towers on Wikimedia Commons, for shape and
//! color only.

use super::kit::{rect, Finish, Kit, Room};
use super::san_pedro_parts::{at, block, glazed, plan, up, DINING, EAST, NORTH, SOUTH, WEST};
use super::trim::bands;
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const NORTH_ALMADEN: Landmark = Landmark {
    name: "77 North Almaden",
    at: (37.335818, -121.895056),
    replaces: &[Replace::Containing(37.335905, -121.895317)],
    bounds: [[-74.0, -1.5, -67.0], [28.0, 68.0, 46.0]],
    build: north_almaden,
};

pub const WEST_SAINT_JAMES: Landmark = Landmark {
    name: "188 West Saint James",
    at: (37.337248, -121.895316),
    replaces: &[Replace::Named("188 West Saint James")],
    bounds: [[-62.0, -1.5, -72.0], [58.0, 74.0, 40.0]],
    build: west_saint_james,
};

const ROOF: Finish = Finish::Deck(0);
/// The brick tower's windows, strips of them with grey panels between the
/// floors, and the pavilions' on its roof.
const STRIP: Finish = Finish::Windows {
    kind: Kind::Tower,
    look: 10,
    floor: 2.85,
    ground: 14.6,
};
const BRICK: Finish = Finish::Brick(0x7E3F35);
const CREAM: Finish = Finish::Stucco(0xD9D2C0);
const ROOMS: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x3A4C55,
    floor: 2.85,
    ground: 14.6,
};
const GRILLE: Finish = Finish::Slats(0x8F9492, 0.5, 0.4);
/// The glass towers' curtain walls, and the red that lines them.
const BLUE_GLASS: Finish = Finish::Windows {
    kind: Kind::Tower,
    look: 5,
    floor: 2.85,
    ground: 6.6,
};
const RED_LINE: Finish = Finish::Paint(0xC8432B, 0.5, 0.1);
/// Balconies' glass rails.
const RAIL: Finish = Finish::Paint(0x8797A2, 0.25, 0.3);
/// Balconies' floors and roofs' edges.
const SLAB: Finish = Finish::Paint(0xC9CDCF, 0.6, 0.1);
const BLACK: Finish = Finish::Paint(0x26282A, 0.6, 0.2);

/// A stack of balconies over the plan `[u, v]` spans, one `tall` m, its
/// floor and its rail, at each of `count` floors `floor` m apart from `from`
/// m up.
fn balconies(
    kit: &mut Kit,
    [us, vs]: [[f64; 2]; 2],
    [from, tall]: [f64; 2],
    [floor, count]: [f64; 2],
    finish: Finish,
) {
    for k in 0..count as u32 {
        let y = from + floor * f64::from(k);
        kit.body
            .extrude(&block(us, vs), y, y + tall, finish, finish);
    }
}

/// The tower at 77 North Almaden Avenue: a slab 21 storeys tall along the
/// avenue, brick at its ends and cream between them, crowned by cream
/// pavilions under flat roofs, on a brick podium four storeys high that
/// reaches west behind louvred openings.
fn north_almaden(kit: &mut Kit) {
    let podium = plan(&[
        [-41.4, -69.7],
        [6.8, -69.9],
        [15.6, 21.0],
        [11.9, 24.7],
        [-41.0, 24.9],
    ]);
    let b = &mut kit.body;
    b.extrude(&podium, 0.0, 14.6, BRICK, ROOF);
    bands(b, &podium, [11.0, 11.5], 0.3, -0.1, CREAM);
    b.extrude(
        &block([-41.6, -30.0], [-70.0, -58.0]),
        0.0,
        17.8,
        BRICK,
        ROOF,
    );
    // The tower's brick ends, each with a cream panel, its cream middle and
    // the bays that stand out from it.
    for (end, panel) in [
        ([-58.0, -43.0], [-58.8, -50.0]),
        ([6.0, 21.0], [13.0, 21.8]),
    ] {
        b.extrude(&block([-17.0, 5.0], end), 14.6, 60.2, BRICK, ROOF);
        b.extrude(&block([-13.5, 1.5], panel), 14.6, 61.0, CREAM, ROOF);
    }
    b.extrude(&block([-15.8, 3.8], [-43.0, 6.0]), 14.6, 61.6, CREAM, ROOF);
    for v in [[-26.0, -11.0], [-41.0, -34.0], [-3.0, 4.0]] {
        b.extrude(&block([-16.6, 4.6], v), 14.6, 61.6, CREAM, ROOF);
    }
    // Pavilions on the roof, glazed between their piers, under flat eaves.
    for [v0, v1] in [[-57.0, -44.5], [-25.0, -12.0], [7.5, 20.0]] {
        b.extrude(&block([-15.0, 3.2], [v0, v1]), 60.0, 64.9, CREAM, ROOF);
        b.extrude(
            &block([-15.2, 3.4], [v0 + 1.2, v1 - 1.2]),
            61.7,
            64.3,
            STRIP,
            ROOF,
        );
        b.extrude(
            &block([-13.4, 1.6], [v0 - 0.2, v1 + 0.2]),
            61.7,
            64.3,
            STRIP,
            ROOF,
        );
        let eaves = block([-16.4, 4.6], [v0 - 1.0, v1 + 1.0]);
        b.extrude(&eaves, 64.9, 65.4, CREAM, CREAM);
    }
    // Strips of windows up every face: `[west, east]` faces and the middles
    // of the strips along them, then the ends'.
    for (faces, width, middles) in [
        (
            [-17.0, 5.0],
            2.6,
            vec![-55.6, -51.6, -47.9, 12.0, 15.4, 18.9],
        ),
        (
            [-16.6, 4.6],
            2.5,
            vec![-39.2, -35.8, -23.9, -20.3, -16.7, -13.1, -1.2, 2.2],
        ),
        ([-15.8, 3.8], 2.7, vec![-32.1, -28.0, -9.0, -5.0]),
    ] {
        for v in middles {
            let strip = [v - width / 2.0, v + width / 2.0];
            b.extrude(
                &block([faces[0] - 0.12, faces[0] + 0.3], strip),
                15.2,
                59.7,
                STRIP,
                ROOF,
            );
            b.extrude(
                &block([faces[1] - 0.3, faces[1] + 0.12], strip),
                15.2,
                59.7,
                STRIP,
                ROOF,
            );
        }
    }
    for (faces, u, width) in [
        ([-58.0, 21.0], -15.3, 1.7),
        ([-58.8, 21.8], -11.3, 3.2),
        ([-58.8, 21.8], -0.7, 3.2),
        ([-58.0, 21.0], 3.3, 1.7),
    ] {
        let strip = [u - width / 2.0, u + width / 2.0];
        b.extrude(
            &block(strip, [faces[0] - 0.12, faces[0] + 0.3]),
            15.2,
            59.7,
            STRIP,
            ROOF,
        );
        b.extrude(
            &block(strip, [faces[1] - 0.3, faces[1] + 0.12]),
            15.2,
            59.7,
            STRIP,
            ROOF,
        );
    }
    kit.solid(&podium);
    let stacks = [
        [[5.0, 6.3], [-46.5, -43.0]],
        [[5.0, 6.3], [6.0, 9.5]],
        [[-18.3, -17.0], [-46.5, -43.0]],
        [[-18.3, -17.0], [6.0, 9.5]],
        [[-7.6, -4.4], [-60.0, -58.8]],
        [[-7.6, -4.4], [21.8, 23.0]],
    ];
    for stack in stacks {
        balconies(kit, stack, [17.4, 0.25], [2.85, 15.0], SLAB);
    }
    // Louvred openings between the podium's piers, over glazed ones at the
    // foot, on every side.
    let mut bay = |p: [f64; 3], facing: f64, width: f64| {
        let half = width / 2.0;
        for (from, to) in [(4.4, 6.8), (7.6, 10.2)] {
            let sheet = [[-half, from], [half, from], [half, to], [-half, to]];
            kit.fine.pane(&sheet, p, facing, GRILLE);
        }
        let foot = [p[0], 0.3, p[2]];
        glazed(kit, foot, facing, [width, 3.3], [4, 2], [DINING, BLACK]);
        let head = [p[0], 11.8, p[2]];
        glazed(kit, head, facing, [width, 1.7], [4, 1], [ROOMS, CREAM]);
    };
    for k in 0..5 {
        let u = -26.5 + 7.0 * f64::from(k);
        bay(up(u, 0.0, -69.95), NORTH, 5.2);
    }
    bay(up(-35.8, 0.0, -70.05), NORTH, 7.0);
    let almaden = EAST - 5.5;
    for k in 0..12 {
        let v = -64.0 + 7.1 * f64::from(k);
        let u = 6.85 + 8.8 * (v + 69.9) / 90.9;
        bay(up(u, 0.0, v), almaden, 5.2);
    }
    bay(up(-41.65, 0.0, -64.0), WEST, 7.0);
    for k in 0..11 {
        bay(up(-41.45, 0.0, -54.8 + 7.2 * f64::from(k)), WEST, 5.2);
    }
    for k in 0..7 {
        bay(up(-37.0 + 7.4 * f64::from(k), 0.0, 24.95), SOUTH, 5.2);
    }
}

/// The two glass towers at 188 West Saint James Street, 24 storeys each on
/// folded outlines, lined with red, a stack of balconies up each side, on
/// either side of a two-storey podium with a round pavilion. The west one
/// steps down to 17 storeys at its corner toward the square.
fn west_saint_james(kit: &mut Kit) {
    let west = plan(&[
        [-32.4, -48.1],
        [-36.7, -30.6],
        [-36.0, -18.7],
        [-34.8, 4.0],
        [-19.0, 4.0],
        [-19.0, 19.3],
        [-9.8, 20.5],
        [-8.7, -26.0],
        [-12.3, -49.5],
    ]);
    let step = plan(&[[-34.8, 4.0], [-34.0, 17.3], [-19.0, 19.3], [-19.0, 4.0]]);
    let east = plan(&[
        [22.7, -48.3],
        [21.8, -7.9],
        [26.0, 21.4],
        [45.6, 19.8],
        [51.0, -0.2],
        [48.1, -46.0],
    ]);
    let podium = plan(&[
        [-13.0, -49.0],
        [-9.5, -26.0],
        [-10.6, 20.0],
        [1.6, 21.4],
        [15.5, 20.1],
        [26.0, 19.7],
        [22.6, -7.9],
        [23.5, -49.0],
    ]);
    let b = &mut kit.body;
    for (tower, top) in [(&west, 69.2), (&step, 55.2), (&east, 69.2)] {
        b.extrude(tower, 0.0, top, BLUE_GLASS, ROOF);
        bands(b, tower, [6.3, 6.8], 0.5, -0.1, SLAB);
    }
    b.extrude(&podium, 0.0, 8.2, BLUE_GLASS, ROOF);
    bands(b, &podium, [7.7, 8.3], 0.5, 0.3, SLAB);
    b.cylinder(at(6.4, -20.0), 6.0, 8.2, 12.0, BLUE_GLASS, SLAB);
    // Plant rooms set back on the roofs.
    b.extrude(
        &block([-28.0, -16.0], [-34.0, -2.0]),
        69.2,
        73.0,
        SLAB,
        ROOF,
    );
    b.extrude(&block([29.0, 42.0], [-32.0, 4.0]), 69.2, 73.0, SLAB, ROOF);
    // Red lines up the walls, from the podium to the roof.
    for (u, v, top) in [
        (-33.2, -45.0, 69.6),
        (-35.1, -2.0, 69.6),
        (-28.6, 18.05, 55.6),
        (-23.4, 18.75, 55.6),
        (-9.0, -10.0, 69.6),
        (22.4, -36.0, 69.6),
        (36.0, 20.6, 69.6),
        (50.6, -6.0, 69.6),
        (48.9, -34.0, 69.6),
        (35.0, -47.2, 69.6),
    ] {
        b.extrude(&rect(at(u, v), [0.55, 0.7], EAST), 6.8, top, RED_LINE, SLAB);
    }
    for outline in [&west, &step, &east, &podium] {
        kit.solid(outline);
    }
    for (stack, floors) in [
        ([[-38.0, -35.0], [-29.0, -23.0]], 21.0),
        ([[-32.8, -29.2], [16.0, 19.0]], 16.0),
        ([[-17.0, -13.0], [18.5, 21.4]], 21.0),
        ([[47.0, 51.4], [-30.0, -24.0]], 21.0),
        ([[27.0, 33.0], [19.0, 22.4]], 21.0),
        ([[26.0, 32.0], [-49.6, -46.0]], 21.0),
    ] {
        balconies(kit, stack, [9.5, 1.15], [2.85, floors], RAIL);
    }
}
