//! Moves roads apart whose lanes would lie on each other. OpenStreetMap draws
//! some closer than their lanes are wide, and runs the halves of a divided
//! street into one point where it ends.

use std::collections::HashMap;

use glam::DVec2;

use super::geom::{self, right};

/// Meters between the points roads are compared at.
const STEP: f64 = 5.0;
/// No road that is compared reaches further from its line than this.
const REACH: f64 = 40.0;
/// Meters a road moves sideways at most for each meter along it, and from an
/// end that stays where it is.
const SLANT: f64 = 0.06;
const PARTS: f64 = 0.1;

fn cell(p: DVec2) -> (i32, i32) {
    ((p.x / REACH).floor() as i32, (p.y / REACH).floor() as i32)
}

/// Whichever is further from 0.
fn more(a: f64, b: f64) -> f64 {
    if a.abs() < b.abs() {
        b
    } else {
        a
    }
}

/// How far each point of `lines` moves for `push`, which tells how far right
/// road `a` has to go where road `b` runs beside it `x` meters to its right. It
/// is also told how far they run `along` each other, from 1 for the same way to
/// -1 for the other way. A road goes over gently, on into those that `next`
/// says it runs on into; the ends of one that is `held` stay.
pub fn moves(
    lines: &[Vec<DVec2>],
    next: &[(usize, usize)],
    held: bool,
    push: impl Fn(usize, usize, f64, f64) -> f64,
) -> Vec<Vec<DVec2>> {
    let mut marks: HashMap<(i32, i32), Vec<(usize, DVec2, DVec2)>> = HashMap::new();
    for (b, line) in lines.iter().enumerate().filter(|(_, l)| l.len() > 1) {
        for w in geom::resample(line, STEP).windows(2) {
            let d = (w[1] - w[0]).normalize_or_zero();
            for p in w {
                marks.entry(cell(*p)).or_default().push((b, *p, d));
            }
        }
    }
    let dir = |line: &[DVec2], k: usize| {
        let last = line.len() - 1;
        (line[(k + 1).min(last)] - line[k.saturating_sub(1)]).normalize_or_zero()
    };
    let mut by: Vec<Vec<f64>> = (lines.iter().enumerate())
        .map(|(a, line)| {
            let at = |k: usize| {
                let (p, d) = (line[k], dir(line, k));
                let (cx, cy) = cell(p);
                let around = (-1..=1).flat_map(|x| (-1..=1).map(move |y| (cx + x, cy + y)));
                let beside = around.filter_map(|c| marks.get(&c)).flatten();
                let far = beside.filter_map(|&(b, q, e)| {
                    let (along, go) = (e.dot(d), q - p);
                    let runs = b != a && along.abs() > 0.7 && go.dot(d).abs() <= STEP / 2.0;
                    runs.then(|| push(a, b, along, go.dot(right(d))))
                });
                far.fold(0.0, more)
            };
            (0..line.len()).map(at).collect()
        })
        .collect();
    let ease = |line: &[DVec2], by: &mut [f64]| {
        let mut on = |k: usize, from: usize| {
            let left = by[from].abs() - SLANT * line[k].distance(line[from]);
            by[k] = more(by[k], left.max(0.0) * by[from].signum());
        };
        (1..line.len()).for_each(|k| on(k, k - 1));
        (1..line.len()).rev().for_each(|k| on(k - 1, k));
    };
    // Far enough to carry a move on over a few short pieces.
    for _ in 0..4 {
        for (line, by) in lines.iter().zip(&mut by) {
            ease(line, by);
        }
        for &(a, b) in next {
            let (Some(&x), Some(&y)) = (by[a].last(), by[b].first()) else {
                continue;
            };
            let last = by[a].len() - 1;
            (by[a][last], by[b][0]) = (more(x, y), more(x, y));
        }
    }
    for (line, by) in lines
        .iter()
        .zip(&mut by)
        .filter(|(_, by)| held && by.len() > 1)
    {
        let len = geom::length(line);
        let mut s = 0.0;
        for (k, by) in by.iter_mut().enumerate() {
            s += line[k].distance(line[k.saturating_sub(1)]);
            let most = PARTS * s.min(len - s).max(0.0);
            *by = by.clamp(-most, most);
        }
    }
    let ways = lines.iter().zip(by);
    ways.map(|(line, by)| {
        let moved = by.iter().enumerate();
        moved.map(|(k, x)| right(dir(line, k)) * *x).collect()
    })
    .collect()
}
