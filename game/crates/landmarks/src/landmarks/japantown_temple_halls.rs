//! The halls round San José Buddhist Church Betsuin, which share its
//! outline in the map: the tiled office north of the church, the flat rooms
//! behind it, the low tiled hall that closes its garden, and the flat
//! two-storey annex south of it, dark glass over red-brown panels between
//! steel posts. The church is in `japantown_temple.rs`.
//!
//! Sources: the outlines are OpenStreetMap's (ways 350497031 and 350497030;
//! © OpenStreetMap contributors, ODbL). Heights, windows and colors are by
//! eye from photographs on Wikimedia Commons (category "Betsuin Buddhist
//! Temple (San Jose, California)") and photo 5 of the city's Initial Study
//! (May 2025), beside the church's measured eaves.

use super::japantown_temple::{
    at, block, plan, sash, up, ALONG, CHURCH, EAVES, FRONT, GUTTER, OUTLINE, ROW, TILE, TIMBER,
    WHITE,
};
use super::kit::{dir, inset, rect, stations, Finish, Kit, Room, Shapes};
use super::Landmark;

pub const HALLS: Landmark = Landmark {
    name: "San José Buddhist Church Betsuin, halls",
    at: OUTLINE,
    replaces: CHURCH,
    bounds: [[-35.0, -1.5, -29.0], [43.5, 8.5, 65.5]],
    build,
};

const PALE: Finish = Finish::Stucco(0xDAD7CF);
const STEEL: Finish = Finish::Paint(0x7C8480, 0.6, 0.2);
const PANEL: Finish = Finish::Paint(0x9A6353, 0.85, 0.0);
const CLASSROOMS: Finish = Finish::Glass {
    room: Room::Classroom,
    tint: 0x33404A,
    floor: 3.5,
    ground: 3.6,
};
/// The tiles set along a hip.
const HIP: Finish = Finish::Paint(0x7A5A4E, 0.9, 0.0);
const DECK: Finish = Finish::Deck(3);

fn build(kit: &mut Kit) {
    office(kit);
    low_hall(kit);
    annex(kit);
}

/// White walls under a tiled hip roof that stands out over them, rows of
/// tile down its slopes and a cream gutter round it.
fn tiled(kit: &mut Kit, u: [f64; 2], v: [f64; 2], [eave, ridge]: [f64; 2]) {
    kit.body.extrude(&block(u, v), 0.0, eave, WHITE, EAVES);
    let (along, across) = (u[1] - u[0] + 1.4, v[1] - v[0] + 1.4);
    let (size, bearing) = if along >= across {
        ([along, across], ALONG)
    } else {
        ([across, along], FRONT)
    };
    let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    let heights = [eave - 0.05, ridge];
    kit.body
        .roof(middle, size, bearing, heights, true, [TILE, EAVES]);
    let [long, deep] = size.map(|x| x / 2.0);
    let s = &mut kit.fine;
    for (facing, half, out) in [
        (bearing, deep, long),
        (bearing + 90.0, long, deep),
        (bearing + 180.0, deep, long),
        (bearing + 270.0, long, deep),
    ] {
        rows(s, middle, facing, [half, out], deep, heights);
        let (right, ahead) = (dir(facing - 90.0), dir(facing));
        let place = |u: f64, o: f64, h: f64| {
            let p = right * u + ahead * o;
            [middle[0] + p.x, h, middle[1] + p.y]
        };
        s.bar(
            place(-half, out, heights[0] - 0.06),
            place(half, out, heights[0] - 0.06),
            0.16,
            GUTTER,
        );
        let hip = [
            place(half, out, heights[0] + 0.05),
            place(half - deep, out - deep, ridge + 0.05),
        ];
        s.bar(hip[0], hip[1], 0.22, HIP);
    }
}

/// Rows of tile down one slope of a roof about `middle`, from its hips or
/// its ridge to an eave `out` m from there and `half` m either way, on a
/// roof whose ridge is `deep` m in from its eaves.
fn rows(
    s: &mut Shapes,
    middle: [f64; 2],
    facing: f64,
    [half, out]: [f64; 2],
    deep: f64,
    [eave, ridge]: [f64; 2],
) {
    let count = (2.0 * half / 0.5).round();
    for k in 0..count as usize {
        let u = (k as f64 + 0.5) * 2.0 * half / count - half;
        let long = (half - u.abs()).min(deep);
        let p = dir(facing - 90.0) * u;
        let row = [
            [out + 0.02, eave - 0.02],
            [out + 0.02, eave + 0.14],
            [out - long, eave + (ridge - eave) * long / deep + 0.01],
        ];
        let from = [middle[0] + p.x, 0.0, middle[1] + p.y];
        s.upright(&row, from, facing + 90.0, 0.2, ROW);
    }
}

/// A window in a brown frame.
fn framed(s: &mut Shapes, at: [f64; 3], facing: f64, [w, h]: [f64; 2]) {
    let (a, b) = (w / 2.0 + 0.08, h + 0.08);
    let frame = [
        [[-a, -0.08], [a, -0.08]],
        [[-a, b], [a, b]],
        [[-a, -0.08], [-a, b]],
        [[a, -0.08], [a, b]],
    ];
    s.strokes(at, facing, &frame, 0.18, TIMBER);
    sash(s, at, facing, [w, h]);
}

/// The office at the north corner: a storey toward the street, two behind,
/// and the low link to the church.
fn office(kit: &mut Kit) {
    let u = [-23.9, -14.1];
    tiled(kit, u, [-12.1, 7.0], [5.4, 7.8]);
    tiled(kit, u, [7.0, 16.9], [2.8, 4.7]);
    let link = block([-14.1, -8.9], [-12.1, -0.2]);
    kit.body.extrude(&link, 0.0, 3.2, WHITE, DECK);
    kit.solid(&block(u, [-12.1, 16.9]));
    kit.solid(&link);
    let s = &mut kit.fine;
    for x in [-21.8, -19.0, -16.2] {
        framed(s, up(x, 16.92, 0.9), FRONT, [1.7, 1.3]);
    }
    for (u, facing) in [(u[0] - 0.02, ALONG + 180.0), (u[1] + 0.02, ALONG)] {
        for v in [-9.0, -4.5, 0.0, 4.5] {
            framed(s, up(u, v, 3.7), facing, [1.6, 1.2]);
        }
        framed(s, up(u, 12.0, 0.9), facing, [1.7, 1.3]);
    }
}

/// The flat rooms behind the church and the low tiled hall that closes the
/// garden.
fn low_hall(kit: &mut Kit) {
    let back = block([-5.7, 15.1], [-13.0, -5.0]);
    kit.body.extrude(&back, 0.0, 4.2, WHITE, DECK);
    kit.solid(&back);
    let hall = [15.1, 28.4];
    kit.body
        .extrude(&block(hall, [-13.0, -5.8]), 0.0, 3.1, WHITE, DECK);
    // Its wall stands back under the roof, behind brown posts.
    kit.body
        .extrude(&block(hall, [-5.8, 0.0]), 0.0, 2.7, WHITE, EAVES);
    let (middle, heights) = (at(21.75, -2.1), [2.68, 3.95]);
    kit.body
        .roof(middle, [13.3, 8.2], ALONG, heights, false, [TILE, WHITE]);
    let s = &mut kit.fine;
    // Rows as wide as the eave: a gable has no hips.
    for k in 0..27 {
        let u = 15.35 + 0.49 * f64::from(k);
        let row = [[4.12, 2.66], [4.12, 2.82], [0.0, 3.96]];
        s.upright(&row, up(u, -2.1, 0.0), FRONT + 90.0, 0.2, ROW);
    }
    s.bar(up(15.1, 1.95, 2.6), up(28.4, 1.95, 2.6), 0.26, TIMBER);
    for u in [16.0, 19.0, 22.0, 25.0, 28.0] {
        let post = rect(at(u, 1.6), [0.24, 0.24], ALONG);
        s.extrude(&post, 0.0, 2.6, TIMBER, TIMBER);
    }
    kit.solid(&block(hall, [-13.0, 0.0]));
}

/// The annex: two storeys under a flat roof with wide eaves.
fn annex(kit: &mut Kit) {
    let outline = plan(&[
        [28.4, -12.6],
        [33.1, -12.6],
        [33.1, -11.9],
        [59.9, -11.9],
        [59.9, 24.1],
        [29.9, 24.1],
        [29.9, 19.0],
        [28.4, 19.0],
    ]);
    kit.body.extrude(&outline, 0.0, 7.0, PALE, DECK);
    kit.body
        .extrude(&inset(&outline, -0.7), 7.0, 7.3, PALE, DECK);
    let band = inset(&outline, -0.06);
    for (from, to, finish) in [
        (1.0, 2.9, CLASSROOMS),
        (3.4, 4.4, PANEL),
        (4.4, 6.6, CLASSROOMS),
    ] {
        kit.body.extrude(&band, from, to, finish, PALE);
    }
    kit.solid(&outline);
    let s = &mut kit.fine;
    for (a, b, facing) in [
        ([29.9, 24.25], [59.9, 24.25], FRONT),
        ([28.25, 19.0], [28.25, -12.6], ALONG + 180.0),
        ([60.05, -11.9], [60.05, 24.1], ALONG),
    ] {
        let posts = stations(&plan(&[a, b]), 3.75);
        for p in &posts {
            s.extrude(&rect(*p, [0.26, 0.26], ALONG), 0.0, 7.0, STEEL, STEEL);
        }
        // Each bay's window: a bar up its middle and one across.
        for w in posts.windows(2) {
            let out = dir(facing) * -0.07;
            let middle = [
                (w[0][0] + w[1][0]) / 2.0 + out.x,
                0.0,
                (w[0][1] + w[1][1]) / 2.0 + out.y,
            ];
            let bars = [
                [[0.0, 1.0], [0.0, 2.9]],
                [[0.0, 4.4], [0.0, 6.6]],
                [[-1.8, 5.0], [1.8, 5.0]],
            ];
            s.strokes(middle, facing, &bars, 0.09, STEEL);
        }
    }
}
