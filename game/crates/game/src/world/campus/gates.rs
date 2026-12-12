//! The university's gates, where its malls meet the streets.
//!
//! Boccardo Gate (4th Street at Paseo de San Carlos), Lucas Gate (10th
//! Street at Paseo de San Carlos) and Boyce Gate (San Fernando Street at
//! 9th Street) are one design: two tan precast towers on brick feet, with
//! small square windows and a pair of arched windows under a dark hipped
//! cap, each joined by an arched span to a short pier outside it. SAN JOSE
//! STATE UNIVERSITY is cut in the towers and the gate's name in the piers,
//! on both faces. Swenson Gate (4th Street at Paseo de San Antonio) is two
//! slender pillars of the same make. At 7th Street on San Salvador Street
//! one such tower with short spans to two ball-topped piers stands at the
//! corner, and more ball-topped piers line the walk north of it.
//!
//! Sources: where each stands is OpenStreetMap's (© OpenStreetMap
//! contributors, ODbL): the entrances 9884186348 and 9884186349 (Boccardo),
//! 9884186374 and 9884186375 (Lucas), 9884186365 (Boyce) and 9884186354
//! (Swenson), and the gateposts 762193703, 762193704 and 1078087681 to
//! 1078087687. Which street each faces is from the university's campus map,
//! and the towers' spacing from their shadows in USGS aerial imagery (NAIP,
//! public domain). Shapes, sizes and colors are by eye from the photographs
//! "Boccardo Gate (San José State University) - DSC03952.JPG", "Boccardo
//! Gate12.jpg", "Sjsu gate way.JPG", "Boyce Gate at San Jose State
//! University.jpg", "San José State University 1 2016-09-12.jpg" and
//! "Portal (2529552181).jpg" on Wikimedia Commons, measured against the
//! bollards and people in them, for shape and color only. The Ridder and
//! Rotary gateposts are drawn as Swenson Gate's pillars, unlettered: no
//! photograph of them was found. The 7th Street pier's name is a bank's,
//! so it is left off.

use super::Lot;
use crate::world::landmarks::kit::{arch, arch_curve, dir, rect, Dome, Finish, Kit, Shapes};

/// The tan precast the towers are built of.
const PRECAST: Finish = Finish::Stucco(0xD6C5A8);
const BRICK: Finish = Finish::Paint(0x7C3227, 0.9, 0.0);
/// The pale stone of the plinths and ledges.
const STONE: Finish = Finish::Paint(0xCCC0AA, 0.85, 0.0);
/// The caps and the bands under them.
const CAP: Finish = Finish::Paint(0x3A3430, 0.6, 0.2);
const GLASS: Finish = Finish::Paint(0x1E2328, 0.2, 0.6);
/// The cut letters, in the precast's shade.
const CUT: Finish = Finish::Paint(0x857868, 0.8, 0.0);
/// The tile diamonds set in the brick.
const TILE: Finish = Finish::Paint(0x2E5A4C, 0.4, 0.0);
const TILE_LIGHT: Finish = Finish::Paint(0xD9D2C0, 0.4, 0.0);
const BOLLARD: Finish = Finish::Paint(0x1C1C1C, 0.5, 0.3);

/// A gate of two towers and two piers: its middle, the bearing of the line
/// it stands on (it faces that plus 90 degrees, toward the street), and the
/// name cut in its piers.
struct TowerGate {
    at: [f32; 2],
    along: f64,
    name: [&'static str; 2],
    /// Bollards in front, as offsets along the gate's line, m.
    bollards: &'static [f64],
}

const TOWER_GATES: &[TowerGate] = &[
    TowerGate {
        at: [556.2, 210.2],
        along: 149.7,
        name: ["BOCCARDO", "GATE"],
        bollards: &[-7.1, -4.4, -1.7, 1.7, 4.4, 7.1],
    },
    TowerGate {
        at: [1082.4, -101.9],
        along: 329.2,
        name: ["LUCAS", "GATE"],
        bollards: &[],
    },
    TowerGate {
        at: [832.0, -351.5],
        along: 238.4,
        name: ["BOYCE", "GATE"],
        bollards: &[-9.0, -4.0, 1.6],
    },
];

/// Pillars standing alone: where, the bearing they face, and whether
/// Swenson Gate's lines are cut in them.
const PILLARS: &[([f32; 2], f64, bool)] = &[
    // Swenson Gate, either side of the walk.
    ([499.8, 127.3], 239.7, true),
    ([496.2, 121.3], 239.7, true),
    // The Ridder and Rotary gateposts on San Fernando Street.
    ([495.4, -159.5], 330.3, false),
    ([568.1, -199.5], 330.3, false),
];

/// The 7th Street gate on San Salvador Street: its tower, the bearing of its
/// line, and the ball-topped piers along the walk north of it.
const SEVENTH: ([f32; 2], f64) = ([927.2, 189.6], 60.5);
const BALL_PIERS: &[[f32; 2]] = &[
    [920.1, 189.1],
    [915.7, 181.4],
    [910.8, 173.8],
    [907.0, 168.0],
    [900.0, 155.1],
];

/// A tower's side, the gap between a gate's towers, an arch's width and a
/// pier's side, m.
const TOWER: f64 = 3.3;
const GAP: f64 = 5.3;
const SPAN: f64 = 2.75;
const PIER: f64 = 1.85;
/// The brick feet's top, m.
const FOOT: f64 = 1.9;

pub fn build(lot: &mut Lot) {
    for gate in TOWER_GATES {
        if lot.owns(gate.at) {
            let mut kit = lot.kit(gate.at);
            tower_gate(&mut kit, gate);
            lot.keep(kit);
        }
    }
    for &(at, facing, lettered) in PILLARS {
        if lot.owns(at) {
            let mut kit = lot.kit(at);
            pillar(&mut kit, facing, lettered);
            lot.keep(kit);
        }
    }
    let (at, along) = SEVENTH;
    if lot.owns(at) {
        let mut kit = lot.kit(at);
        seventh(&mut kit, along);
        lot.keep(kit);
    }
    for &at in BALL_PIERS {
        if lot.owns(at) {
            let mut kit = lot.kit(at);
            ball_pier(&mut kit, [0.0, 0.0], SEVENTH.1);
            lot.keep(kit);
        }
    }
}

/// A point `s` m along a line of bearing `along` and `t` m in front of it.
fn on(along: f64, s: f64, t: f64) -> [f64; 2] {
    let p = dir(along) * s + dir(along + 90.0) * t;
    [p.x, p.y]
}

/// Two towers with the car's way between them, and the arches through to
/// their piers, which are clear under their spans.
fn tower_gate(kit: &mut Kit, gate: &TowerGate) {
    let along = gate.along;
    let university: &[&str] = &["SAN JOSE STATE", "UNIVERSITY"];
    for side in [-1.0, 1.0] {
        let tower_at = side * (GAP + TOWER) / 2.0;
        let pier_at = side * (GAP / 2.0 + TOWER + SPAN + PIER / 2.0);
        tower(kit, on(along, tower_at, 0.0), along, TOWER, university);
        pier(kit, on(along, pier_at, 0.0), along, &gate.name);
        span(kit, along, side * (GAP / 2.0 + TOWER), side);
    }
    for &s in gate.bollards {
        let at = on(along, s, 5.5);
        kit.fine.cylinder(at, 0.11, 0.0, 0.95, BOLLARD, BOLLARD);
        kit.posts(&[at], 0.11);
    }
}

/// A square shaft `side` m across from the ground up to `top` m: a stone
/// plinth, a brick foot with a tile diamond in each face, and precast above.
fn shaft(kit: &mut Kit, c: [f64; 2], along: f64, side: f64, top: f64) {
    let block = |grow: f64| rect(c, [side + grow, side + grow], along);
    kit.body.extrude(&block(0.2), 0.0, 0.25, STONE, STONE);
    kit.body.extrude(&block(0.0), 0.25, FOOT, BRICK, STONE);
    kit.body
        .extrude(&block(0.12), FOOT, FOOT + 0.15, STONE, STONE);
    kit.body
        .extrude(&block(0.0), FOOT + 0.15, top, PRECAST, PRECAST);
    let size = (side * 0.22).min(0.45);
    for facing in faces(along) {
        let at = face(c, side, facing, 0.0, FOOT / 2.0 + 0.1);
        let diamond = |r: f64| [[0.0, -r], [r, 0.0], [0.0, r], [-r, 0.0]];
        kit.fine.upright(&diamond(size), at, facing, 0.06, TILE);
        kit.fine
            .upright(&diamond(size * 0.45), at, facing, 0.08, TILE_LIGHT);
    }
}

/// The four bearings a square on a line of bearing `along` faces.
fn faces(along: f64) -> [f64; 4] {
    [0.0, 90.0, 180.0, 270.0].map(|turn| along + turn)
}

/// A point `u` m to the right on the face of a square `side` m across
/// centered on `c` that looks toward `facing`, `v` m up.
fn face(c: [f64; 2], side: f64, facing: f64, u: f64, v: f64) -> [f64; 3] {
    let p = dir(facing) * (side / 2.0) + dir(facing - 90.0) * u;
    [c[0] + p.x, v, c[1] + p.y]
}

/// Lines of cut letters, the first over the others, with their lowest
/// foot `v` m up, on both faces across a line of bearing `along`: 0.2 m
/// tall, or less on a face too narrow for a line that long.
fn cut(shapes: &mut Shapes, c: [f64; 2], side: f64, along: f64, lines: &[&str], v: f64) {
    let longest = lines.iter().map(|l| l.len()).max().unwrap_or(1) as f64;
    let height = (side * 0.8 / (0.75 * longest)).min(0.2);
    for facing in [along + 90.0, along - 90.0] {
        for (k, line) in lines.iter().rev().enumerate() {
            let at = face(c, side + 0.02, facing, 0.0, v + k as f64 * height * 1.8);
            shapes.letters(at, facing, line, height, CUT);
        }
    }
}

/// A gate tower: its shaft, rows of small square windows, a dark band, two
/// arched windows in each face, a cornice and a hipped cap.
fn tower(kit: &mut Kit, c: [f64; 2], along: f64, side: f64, lines: &[&str]) {
    let walls = 10.3;
    shaft(kit, c, along, side, walls);
    let block = |grow: f64| rect(c, [side + grow, side + grow], along);
    kit.body.extrude(&block(0.06), 8.25, 8.45, CAP, CAP);
    kit.body.extrude(&block(0.06), 10.15, 10.3, CAP, CAP);
    kit.body.extrude(&block(0.3), 10.3, 10.5, STONE, STONE);
    kit.body.roof(
        c,
        [side + 0.7, side + 0.7],
        along,
        [10.5, 11.7],
        true,
        [CAP, CAP],
    );
    let square = |r: f64| [[-r, 0.0], [r, 0.0], [r, 2.0 * r], [-r, 2.0 * r]];
    for facing in faces(along) {
        for u in [-0.75, 0.75] {
            for v in [3.6, 4.6, 5.6, 6.6, 7.5] {
                let at = face(c, side, facing, u, v);
                kit.fine.upright(&square(0.14), at, facing, 0.05, GLASS);
            }
            let at = face(c, side, facing, u * 0.75, 0.0);
            kit.fine
                .upright(&arch(0.72, [8.75, 9.6], 0.36), at, facing, 0.05, GLASS);
        }
    }
    cut(&mut kit.fine, c, side, along, lines, 2.3);
    kit.solid(&block(0.2));
}

/// A gate pier: a short shaft with a window and a flat cap under a low
/// pyramid.
fn pier(kit: &mut Kit, c: [f64; 2], along: f64, lines: &[&str]) {
    let top = 4.4;
    shaft(kit, c, along, PIER, top);
    let block = |grow: f64| rect(c, [PIER + grow, PIER + grow], along);
    kit.body.extrude(&block(0.25), top, top + 0.22, CAP, CAP);
    kit.body.roof(
        c,
        [PIER + 0.1, PIER + 0.1],
        along,
        [top + 0.22, top + 0.6],
        true,
        [CAP, CAP],
    );
    for facing in faces(along) {
        let at = face(c, PIER, facing, 0.0, 3.55);
        let square = [[-0.14, 0.0], [0.14, 0.0], [0.14, 0.28], [-0.14, 0.28]];
        kit.fine.upright(&square, at, facing, 0.05, GLASS);
    }
    cut(&mut kit.fine, c, PIER, along, lines, 2.4);
    kit.solid(&block(0.2));
}

/// The arched span from a tower's outer face, `from` m along the gate's
/// line, to its pier, `side` the way out: a wall a meter thick over a round
/// arch, its top sweeping up from the pier to the tower.
fn span(kit: &mut Kit, along: f64, from: f64, side: f64) {
    let spring = 2.3;
    let middle = from + side * SPAN / 2.0;
    // Facing the street, u runs along the gate's line: the arch's head
    // from its lower end to its higher, then the top back.
    let head = arch_curve(SPAN, [spring, SPAN / 2.0], 10)
        .into_iter()
        .map(|[u, v]| [u + middle, v]);
    let mut top: Vec<[f64; 2]> = (0..=10)
        .map(|k| {
            // Falling from 5.6 m at the tower to 4.4 m at the pier.
            let f = f64::from(k) / 10.0;
            let v = 4.4 + 1.2 * ((1.0 - f) * std::f64::consts::FRAC_PI_2).sin();
            [from + side * SPAN * f, v]
        })
        .collect();
    top.sort_by(|a, b| b[0].total_cmp(&a[0]));
    let wall: Vec<[f64; 2]> = head.chain(top.iter().copied()).collect();
    kit.body
        .upright(&wall, [0.0, 0.0, 0.0], along + 90.0, 1.0, PRECAST);
    let coping: Vec<[f64; 2]> = top
        .iter()
        .map(|&[s, v]| [s, v + 0.12])
        .chain(top.iter().rev().copied())
        .collect();
    kit.fine
        .upright(&coping, [0.0, 0.0, 0.0], along + 90.0, 1.12, STONE);
}

/// A slender pillar: a brick foot with its diamond, precast with Swenson
/// Gate's lines cut in it if `lettered`, a lantern of arched openings and a
/// hipped cap.
fn pillar(kit: &mut Kit, facing: f64, lettered: bool) {
    let (c, side, along) = ([0.0, 0.0], 1.4, facing - 90.0);
    shaft(kit, c, along, side, 5.05);
    let block = |grow: f64| rect(c, [side + grow, side + grow], along);
    kit.body.extrude(&block(0.05), 4.15, 4.3, CAP, CAP);
    kit.body.extrude(&block(0.05), 4.95, 5.05, CAP, CAP);
    kit.body.extrude(&block(0.2), 5.05, 5.2, STONE, STONE);
    kit.body.roof(
        c,
        [side + 0.45, side + 0.45],
        along,
        [5.2, 5.85],
        true,
        [CAP, CAP],
    );
    for facing in faces(along) {
        let at = face(c, side, facing, 0.0, 0.0);
        kit.fine
            .upright(&arch(0.5, [4.38, 4.66], 0.25), at, facing, 0.05, GLASS);
    }
    if lettered {
        cut(&mut kit.fine, c, side, along, &["SWENSON", "GATE"], 3.3);
        let university = ["SAN JOSE", "STATE", "UNIVERSITY"];
        cut(&mut kit.fine, c, side, along, &university, 2.1);
    }
    kit.solid(&block(0.2));
}

/// A pier topped by a stone ball, `c` m from the kit's point, its faces
/// square to `along`.
fn ball_pier(kit: &mut Kit, c: [f64; 2], along: f64) {
    let (side, top) = (1.05, 2.85);
    let block = |grow: f64| rect(c, [side + grow, side + grow], along);
    kit.body.extrude(&block(0.15), 0.0, 0.2, STONE, STONE);
    kit.body.extrude(&block(0.0), 0.2, 1.35, BRICK, STONE);
    kit.body.extrude(&block(0.1), 1.35, 1.5, STONE, STONE);
    kit.body.extrude(&block(0.0), 1.5, top, PRECAST, PRECAST);
    kit.body
        .extrude(&block(0.22), top, top + 0.18, STONE, STONE);
    kit.body
        .extrude(&block(-0.45), top + 0.18, top + 0.3, STONE, STONE);
    let (r, foot): (f64, f64) = (0.38, 0.15);
    let rise = r + (r * r - foot * foot).sqrt();
    let ball = Dome {
        center: c,
        radius: foot,
        base: top + 0.3,
        rise,
    };
    kit.body.dome(&ball, STONE);
    for facing in faces(along) {
        let at = face(c, side, facing, 0.0, 0.75);
        let diamond = |r: f64| [[0.0, -r], [r, 0.0], [0.0, r], [-r, 0.0]];
        kit.fine.upright(&diamond(0.22), at, facing, 0.06, TILE);
    }
    kit.solid(&block(0.15));
}

/// The 7th Street gate: a tower whose short spans reach two ball-topped
/// piers either side, along the street.
fn seventh(kit: &mut Kit, along: f64) {
    let side = 2.9;
    tower(
        kit,
        [0.0, 0.0],
        along,
        side,
        &["SAN JOSE STATE", "UNIVERSITY"],
    );
    for s in [-1.0, 1.0] {
        let reach = side / 2.0 + 2.0;
        ball_pier(kit, on(along, s * (reach + 0.55), 0.0), along);
        let middle = s * (side / 2.0 + 1.0);
        let mut wall: Vec<[f64; 2]> = arch_curve(2.0, [1.4, 1.0], 8)
            .into_iter()
            .map(|[u, v]| [u + middle, v])
            .collect();
        wall.extend([[middle + 1.0, 2.75], [middle - 1.0, 2.75]]);
        kit.body
            .upright(&wall, [0.0, 0.0, 0.0], along + 90.0, 0.6, PRECAST);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::DVec2;
    use pitstop_map::tile::{tile_of, HeightGrid, Tile};

    fn flat(tx: i32, tz: i32) -> Tile {
        Tile {
            tx,
            tz,
            terrain: HeightGrid {
                n: 129,
                cell: 4.0,
                heights: vec![27.0; 129 * 129],
            },
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        }
    }

    #[test]
    fn the_car_passes_between_a_gates_towers_and_not_through_them() {
        for gate in TOWER_GATES {
            let c = super::super::point(gate.at);
            let (tx, tz) = tile_of(c.x, c.y);
            let (outlines, posts) = super::super::solids(&flat(tx, tz));
            // Where a solid stands in the gate's frame: along its line, and
            // out toward the street.
            let frame = |p: DVec2| {
                let d = p - c;
                (d.dot(dir(gate.along)), d.dot(dir(gate.along + 90.0)))
            };
            let near: Vec<DVec2> = outlines
                .iter()
                .flatten()
                .copied()
                .chain(posts.iter().map(|&(p, _)| p))
                .filter(|&p| p.distance(c) < 15.0)
                .collect();
            // Both towers' corners.
            let towers = outlines
                .iter()
                .flatten()
                .filter(|&&p| p.distance(c) < 15.0 && frame(p).0.abs() < 6.5)
                .count();
            assert!(towers >= 8, "{}: {towers}", gate.name[0]);
            for p in near {
                let (s, t) = frame(p);
                assert!(s.abs() > 1.6 || t.abs() > 9.0, "{} {s} {t}", gate.name[0]);
            }
        }
    }
}
