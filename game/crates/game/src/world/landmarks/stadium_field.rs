//! The field of San José State University's football stadium: artificial
//! turf mown in five-yard stripes, its lines and numbers, blue end zones
//! lettered "SAN JOSE STATE" in gold, and yellow goalposts.
//!
//! Sources: the turf's edges, the end zones' color and lettering are from
//! USGS aerial imagery (NAIP, public domain); the measures are the college
//! rules': 120 by 53⅓ yards, numbers six feet tall nine yards in from the
//! sidelines, goalposts 18½ feet wide with the crossbar 10 feet up. See
//! `stadium.rs` for the rest.

use super::kit::{Finish, Kit, Shapes};
use super::stadium::{at, block, path, BLUE, FIELD, GRANDSTAND};
use super::Landmark;
use crate::street_names::signs;

pub const STADIUM_FIELD: Landmark = Landmark {
    name: "San José State's stadium, field",
    at: FIELD,
    replaces: GRANDSTAND,
    bounds: [[-70.0, -1.5, -75.0], [70.0, 14.0, 75.0]],
    build,
};

const TURF: Finish = Finish::Paint(0x3D7A3A, 0.85, 0.0);
const STRIPE: Finish = Finish::Paint(0x4C8E45, 0.85, 0.0);
const END_ZONE: Finish = Finish::Paint(0x133F7C, 0.8, 0.0);
const LINE: Finish = Finish::Paint(0xF0F0EA, 0.8, 0.0);
const GOLD: Finish = Finish::Paint(0xE2A72A, 0.7, 0.0);
const POST: Finish = Finish::Paint(0xF0D23A, 0.5, 0.1);

/// A yard in meters.
const YARD: f64 = 0.9144;
/// Half the field's width, and how far down it the goal lines and the end
/// lines are from midfield.
const HALF: f64 = 80.0 / 3.0 * YARD;
const GOAL: f64 = 50.0 * YARD;
const END: f64 = 60.0 * YARD;
/// The turf's top, the painted layer's and the lines'.
const GROUND: f64 = 0.1;
const PAINT: f64 = 0.13;
const LINES: f64 = 0.16;

fn build(kit: &mut Kit) {
    // The turf from wall to wall, its corners cut at the south end.
    let turf = path(&[
        [-33.4, -63.5],
        [33.0, -63.5],
        [33.0, 52.0],
        [22.5, 62.4],
        [-21.0, 62.4],
        [-33.4, 52.0],
    ]);
    kit.body.extrude(&turf, 0.0, GROUND, TURF, TURF);
    // Stripes five yards wide from goal line to goal line, every other one
    // lighter, and the end zones.
    for k in 0..20 {
        let v = -GOAL + 5.0 * YARD * f64::from(k);
        let finish = if k % 2 == 0 { STRIPE } else { TURF };
        let stripe = block([-HALF, HALF], [v, v + 5.0 * YARD]);
        kit.body.extrude(&stripe, GROUND, PAINT, finish, finish);
    }
    for sign in [-1.0, 1.0] {
        let zone = block([-HALF, HALF], [sign * GOAL, sign * END]);
        kit.body.extrude(&zone, GROUND, PAINT, END_ZONE, END_ZONE);
    }
    lines(&mut kit.fine);
    numbers(&mut kit.fine);
    for sign in [-1.0, 1.0] {
        // Read from the field looking toward the end line.
        let up = [0.0, sign];
        let foot = [0.0, sign * (GOAL + 2.4)];
        paint(&mut kit.fine, "SAN JOSE STATE", foot, up, 4.2, GOLD);
        goalpost(kit, sign);
    }
}

/// The sidelines and end lines, a wide white border, and a line every five
/// yards from goal line to goal line.
fn lines(f: &mut Shapes) {
    let border = 0.6;
    for sign in [-1.0, 1.0] {
        let u = sign * (HALF + border / 2.0);
        f.extrude(
            &block(
                [u - border / 2.0, u + border / 2.0],
                [-END - border, END + border],
            ),
            PAINT,
            LINES,
            LINE,
            LINE,
        );
        let v = sign * (END + border / 2.0);
        f.extrude(
            &block([-HALF, HALF], [v - border / 2.0, v + border / 2.0]),
            PAINT,
            LINES,
            LINE,
            LINE,
        );
    }
    for k in 0..=20 {
        let v = -GOAL + 5.0 * YARD * f64::from(k);
        let width = if k == 0 || k == 20 { 0.2 } else { 0.12 };
        f.extrude(
            &block([-HALF, HALF], [v - width / 2.0, v + width / 2.0]),
            PAINT,
            LINES,
            LINE,
            LINE,
        );
    }
}

/// The yard numbers every ten yards, six feet tall, their tops nine yards
/// in from each sideline, read from that sideline.
fn numbers(f: &mut Shapes) {
    let tall = 6.0 / 3.0 * YARD;
    for yards in [10, 20, 30, 40, 50, 40, 30, 20, 10].iter().enumerate() {
        let (k, &n) = yards;
        let v = -GOAL + 10.0 * YARD * (k as f64 + 1.0);
        for sign in [-1.0, 1.0] {
            // The foot toward the sideline, the top toward the middle.
            let up = [-sign, 0.0];
            let foot = [sign * (HALF - 7.0 * YARD), v];
            paint(f, &n.to_string(), foot, up, tall, LINE);
        }
    }
}

/// A gooseneck goalpost behind the end line at the end `sign` (-1 north):
/// a post from a padded foot, an arm out over the end line, the crossbar
/// and the uprights, yellow.
fn goalpost(kit: &mut Kit, sign: f64) {
    let foot = at(0.0, sign * (END + 2.0));
    let line = at(0.0, sign * (END + 0.15));
    let bar = 3.05;
    let f = &mut kit.fine;
    f.extrude(
        &block([-0.5, 0.5], [sign * (END + 1.5), sign * (END + 2.5)]),
        0.0,
        2.0,
        BLUE,
        BLUE,
    );
    f.bar(
        [foot[0], 0.0, foot[1]],
        [foot[0], bar - 0.6, foot[1]],
        0.3,
        POST,
    );
    f.bar(
        [foot[0], bar - 0.6, foot[1]],
        [line[0], bar, line[1]],
        0.25,
        POST,
    );
    let half = 18.5 / 2.0 * 0.3048;
    let (a, b) = (
        at(-half, sign * (END + 0.15)),
        at(half, sign * (END + 0.15)),
    );
    f.bar([a[0], bar, a[1]], [b[0], bar, b[1]], 0.18, POST);
    for p in [a, b] {
        f.bar([p[0], bar, p[1]], [p[0], bar + 9.1, p[1]], 0.14, POST);
    }
    kit.posts(&[foot], 0.5);
}

/// `text` painted flat on the turf: capitals `tall` m high whose foot's
/// middle is `foot` [u, v], their tops toward `up`, a unit way in the same
/// frame, each stroke a thin slab.
// shortcut: lettering laid flat belongs in the kit beside `letters`; move
// it there when a second landmark paints a court or a plaza.
fn paint(f: &mut Shapes, text: &str, foot: [f64; 2], up: [f64; 2], tall: f64, ink: Finish) {
    const STROKE: f64 = 0.17;
    let right = [-up[1], up[0]];
    let place = |a: f64, b: f64| {
        at(
            foot[0] + right[0] * a + up[0] * b,
            foot[1] + right[1] * a + up[1] * b,
        )
    };
    let bearing = f64::from(signs::advance('I')) / 2.0;
    let total: f64 = text
        .chars()
        .map(|c| f64::from(signs::advance(c)))
        .sum::<f64>()
        * tall;
    let mut left = -total / 2.0;
    let half = STROKE * tall / 2.0;
    for c in text.chars() {
        let advance = f64::from(signs::advance(c));
        let (_, lines) = signs::strokes(c);
        let ink_left = left + bearing * tall;
        for line in &lines {
            let points: Vec<[f64; 2]> = line
                .iter()
                .map(|p| {
                    let y = STROKE / 2.0 + f64::from(p.y) * (1.0 - STROKE);
                    [ink_left + f64::from(p.x) * tall, y * tall]
                })
                .collect();
            for w in simplify(&points).windows(2) {
                let ([ax, ay], [bx, by]) = (w[0], w[1]);
                let len = (bx - ax).hypot(by - ay).max(1e-6);
                let (dx, dy) = ((bx - ax) / len * half, (by - ay) / len * half);
                let corners = [
                    place(ax - dx + dy, ay - dy - dx),
                    place(bx + dx + dy, by + dy - dx),
                    place(bx + dx - dy, by + dy + dx),
                    place(ax - dx - dy, ay - dy + dx),
                ];
                f.extrude(&corners, LINES - 0.02, LINES, ink, ink);
            }
        }
        left += advance * tall;
    }
}

/// A stroke with the points dropped where it turns by less than 40°, so
/// its arcs take a few slabs each.
fn simplify(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut kept = vec![points[0]];
    for k in 1..points.len() {
        let last = kept[kept.len() - 1];
        let Some(next) = points.get(k + 1) else {
            kept.push(points[k]);
            break;
        };
        let a = (points[k][1] - last[1]).atan2(points[k][0] - last[0]);
        let b = (next[1] - points[k][1]).atan2(next[0] - points[k][0]);
        let turn =
            (b - a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        if turn.abs() > 40f64.to_radians() {
            kept.push(points[k]);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stroke_keeps_its_ends_and_corners_and_drops_its_arcs_steps() {
        let l = [[0.0, 0.0], [0.0, 1.0], [0.5, 1.0]];
        assert_eq!(simplify(&l), l.to_vec());
        let arc: Vec<[f64; 2]> = (0..=12)
            .map(|k| {
                let a = (15.0 * f64::from(k)).to_radians();
                [a.cos(), a.sin()]
            })
            .collect();
        let kept = simplify(&arc);
        assert!(kept.len() < arc.len() && kept.len() >= 3, "{kept:?}");
        assert_eq!((kept[0], kept[kept.len() - 1]), (arc[0], arc[12]));
    }
}
