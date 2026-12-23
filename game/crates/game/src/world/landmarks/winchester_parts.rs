//! What the Winchester Mystery House's parts share: its shingles, boards
//! and timbers, its gabled and hipped roofs with their white crests and
//! finials, and its windows. Where the sizes come from is said in
//! `winchester_house.rs`.

use super::kit::{arch, dir, Finish, Room, Shapes};

/// A point in the middle of the house; its walls run with the compass, so
/// everything below is in meters east and south of it.
pub(super) const AT: (f64, f64) = (37.3184, -121.9511);

pub(super) const NORTH: f64 = 0.0;
pub(super) const EAST: f64 = 90.0;
pub(super) const SOUTH: f64 = 180.0;
pub(super) const WEST: f64 = 270.0;

/// Tan shingles cut round like fish scales, laid in courses.
pub(super) const SCALES: Finish = Finish::Panels {
    rgb: 0xDDBF7E,
    size: [0.2, 0.25],
    joint: 0.03,
    tone: 0.3,
};
/// The dark boards of the ground floor.
pub(super) const BOARDS: Finish = Finish::Panels {
    rgb: 0x4C4739,
    size: [50.0, 0.2],
    joint: 0.03,
    tone: 0.35,
};
/// Red wooden shingles; a slope counts three of its meters to a wall's one.
pub(super) const SHINGLES: Finish = Finish::Panels {
    rgb: 0x93423A,
    size: [1.2, 0.3],
    joint: 0.045,
    tone: 0.3,
};
pub(super) const TAN: Finish = Finish::Paint(0xDDBF7E, 0.85, 0.0);
pub(super) const OLIVE: Finish = Finish::Paint(0x5A5138, 0.8, 0.0);
pub(super) const WHITE: Finish = Finish::Paint(0xEFEADA, 0.7, 0.0);
pub(super) const FLAT: Finish = Finish::Deck(0);
/// The dark of the porch and of the open rooms under the roofs.
pub(super) const SHADE: Finish = Finish::Paint(0x2B2820, 0.95, 0.0);
pub(super) const ROOMS: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x2A3034,
    floor: 3.3,
    ground: 3.8,
};

/// The rectangle over `x` and `z`, each [from, to].
pub(super) fn span([x0, x1]: [f64; 2], [z0, z1]: [f64; 2]) -> Vec<[f64; 2]> {
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// A gabled roof over `x` and `z` with its ridge along `along`, a white
/// crest on the ridge and white boards up the gables, which are shingled.
pub(super) fn gable(s: &mut Shapes, x: [f64; 2], z: [f64; 2], along: f64, [eave, ridge]: [f64; 2]) {
    let middle = [(x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0];
    let (dx, dz) = (x[1] - x[0], z[1] - z[0]);
    let (size, crest) = if along == EAST {
        ([dx, dz], span(x, [middle[1] - 0.07, middle[1] + 0.07]))
    } else {
        ([dz, dx], span([middle[0] - 0.07, middle[0] + 0.07], z))
    };
    s.roof(
        middle,
        size,
        along,
        [eave, ridge],
        false,
        [SHINGLES, SCALES],
    );
    s.extrude(&crest, ridge - 0.1, ridge + 0.17, WHITE, WHITE);
    for end in [along, along + 180.0] {
        let out = dir(end) * (size[0] / 2.0 - 0.05);
        let foot = [middle[0] + out.x, eave, middle[1] + out.y];
        s.barge(foot, end, [size[1] / 2.0, ridge - eave], 0.2, WHITE);
    }
}

/// A hipped roof over `x` and `z`.
pub(super) fn hip(s: &mut Shapes, x: [f64; 2], z: [f64; 2], heights: [f64; 2]) {
    let middle = [(x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0];
    let (dx, dz) = (x[1] - x[0], z[1] - z[0]);
    let (size, along) = if dx >= dz {
        ([dx, dz], EAST)
    } else {
        ([dz, dx], NORTH)
    };
    s.extrude(&span(x, z), heights[0] - 0.2, heights[0], WHITE, WHITE);
    s.roof(middle, size, along, heights, true, [SHINGLES, WHITE]);
}

/// A white wooden finial `tall` m high on a peak.
pub(super) fn finial(s: &mut Shapes, [x, y, z]: [f64; 3], tall: f64) {
    let profile = [
        [0.16, 0.0],
        [0.07, 0.3],
        [0.17, 0.42],
        [0.06, 0.55],
        [0.0, 1.0],
    ]
    .map(|[r, h]| [r * tall / 1.6, y - 0.1 + h * tall]);
    s.turned([x, z], &profile, 5, 0.0, WHITE);
}

/// A window `[width, height]` m, its sill's middle at `p` in a wall facing
/// `facing`: white sashes parted into `[columns, rows]` in an olive case.
pub(super) fn sash(
    s: &mut Shapes,
    p: [f64; 3],
    facing: f64,
    [w, h]: [f64; 2],
    [columns, rows]: [u32; 2],
) {
    let out = |by: f64| {
        let d = dir(facing) * by;
        [p[0] + d.x, p[1], p[2] + d.y]
    };
    let half = w / 2.0;
    let sheet = [[-half, 0.0], [half, 0.0], [half, h], [-half, h]];
    s.pane(&sheet, out(0.03), facing, ROOMS);
    let (cw, ch) = (half + 0.12, 0.12);
    let case = [
        [[-cw, -ch], [cw, -ch]],
        [[-cw, h + ch], [cw, h + ch]],
        [[-cw, 0.0], [-cw, h]],
        [[cw, 0.0], [cw, h]],
    ];
    s.strokes(out(0.04), facing, &case, 0.2, OLIVE);
    let mut lines = Vec::new();
    for k in 0..=columns {
        let u = w * f64::from(k) / f64::from(columns) - half;
        lines.push([[u, 0.0], [u, h]]);
    }
    for k in 0..=rows {
        let v = h * f64::from(k) / f64::from(rows);
        lines.push([[-half, v], [half, v]]);
    }
    s.strokes(out(0.05), facing, &lines, 0.09, WHITE);
}

/// An arched window, its sill's middle at `p`: glass in a frame `edge` m
/// wide of `frame`.
pub(super) fn arched(
    s: &mut Shapes,
    p: [f64; 3],
    facing: f64,
    [w, h]: [f64; 2],
    edge: f64,
    frame: Finish,
) {
    let out = |by: f64| {
        let d = dir(facing) * by;
        [p[0] + d.x, p[1], p[2] + d.y]
    };
    let case = arch(w + 2.0 * edge, [-edge, h - w / 2.0], w / 2.0 + edge);
    s.pane(&case, out(0.04), facing, frame);
    s.pane(
        &arch(w, [0.0, h - w / 2.0], w / 2.0),
        out(0.06),
        facing,
        ROOMS,
    );
    let bar = [[[-w / 2.0, h * 0.5], [w / 2.0, h * 0.5]]];
    s.strokes(out(0.07), facing, &bar, 0.07, frame);
}

/// Olive timbers laid on a wall: uprights at `us` and rails at `ys`, from
/// the point `[x, z]` in the wall.
pub(super) fn timbers(s: &mut Shapes, [x, z]: [f64; 2], facing: f64, us: &[f64], ys: &[f64]) {
    let out = dir(facing) * 0.02;
    let (left, right) = (us[0], us[us.len() - 1]);
    let (foot, top) = (ys[0], ys[ys.len() - 1]);
    let mut lines: Vec<_> = us.iter().map(|&u| [[u, foot], [u, top]]).collect();
    lines.extend(ys.iter().map(|&y| [[left, y], [right, y]]));
    s.strokes([x + out.x, 0.0, z + out.y], facing, &lines, 0.17, OLIVE);
}
