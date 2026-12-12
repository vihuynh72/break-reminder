//! What stands on the courts and pitches: tennis nets, soccer goals and
//! football goalposts, to the rules' measures, at the lines the ground
//! shader paints. Their posts stop the car; their nets are chain link's
//! see-through mesh.

use super::ground::laid;
use super::plan::Cover;
use super::{point, Lot};
use crate::world::landmarks::kit::Finish;
use bevy::{math::DVec2, prelude::*};

const WHITE: Finish = Finish::Paint(0xf0f0ec, 0.5, 0.0);
const YELLOW: Finish = Finish::Paint(0xe8b923, 0.45, 0.0);
const DARK: Finish = Finish::Paint(0x2a2c2e, 0.6, 0.3);
/// Nets are dark cord: the chain link's grey darkened near to black.
const CORD: Color = Color::srgb(0.16, 0.16, 0.16);

pub fn build(lot: &mut Lot) {
    for area in lot.precinct().areas {
        if !matches!(area.cover, Cover::Tennis | Cover::Soccer | Cover::Football) {
            continue;
        }
        let outline: Vec<DVec2> = area.outline.iter().map(|&p| point(p)).collect();
        let finish = laid(area.cover, &outline);
        let middle = finish.origin;
        if !lot.owns([middle.x as f32, middle.y as f32]) {
            continue;
        }
        let b = finish.bearing.to_radians();
        let along = DVec2::new(b.sin(), -b.cos());
        let frame = Frame {
            middle,
            along,
            across: along.perp(),
            half: DVec2::from(finish.size),
        };
        match area.cover {
            Cover::Tennis => net(lot, &frame),
            Cover::Soccer => soccer(lot, &frame),
            _ => football(lot, &frame),
        }
    }
}

/// A court's or pitch's middle and its axes, and half its size.
struct Frame {
    middle: DVec2,
    along: DVec2,
    across: DVec2,
    half: DVec2,
}

impl Frame {
    /// The point `a` m along from the middle and `c` across.
    fn at(&self, a: f64, c: f64) -> DVec2 {
        self.middle + self.along * a + self.across * c
    }
}

/// A tennis net across the court's middle: posts 3 ft outside the doubles
/// sidelines, the net 3.5 ft high at them and 3 ft at the middle, under a
/// white band.
fn net(lot: &mut Lot, f: &Frame) {
    let ends = [f.at(0.0, -6.4), f.at(0.0, 6.4)];
    let mut kit = lot.kit([f.middle.x as f32, f.middle.y as f32]);
    let o = kit.origin();
    let local = |p: DVec2, y: f64| [p.x - o.x, y, p.y - o.z];
    for p in ends {
        kit.fine.bar(local(p, 0.0), local(p, 1.07), 0.08, DARK);
    }
    let sag = f.at(0.0, 0.0);
    for (a, b) in [(ends[0], sag), (sag, ends[1])] {
        let height = |p: DVec2| if p == sag { 0.914 } else { 1.07 };
        let (ya, yb) = (height(a), height(b));
        kit.fine.bar(local(a, ya), local(b, yb), 0.05, WHITE);
        let y = o.y;
        let span = [
            (a, y + 0.05),
            (b, y + 0.05),
            (b, y + yb - 0.03),
            (a, y + ya - 0.03),
        ];
        lot.net(span, CORD);
    }
    kit.posts(&ends.map(|p| [p.x - o.x, p.y - o.z]), 0.05);
    lot.keep(kit);
}

/// A soccer goal at each end: 8 yards between white posts, 8 ft to the
/// crossbar, its net running back 2 m.
fn soccer(lot: &mut Lot, f: &Frame) {
    let (line, half, high, deep) = (f.half.x - 1.0, 3.66, 2.44, 2.0);
    for end in [-1.0, 1.0] {
        let posts = [f.at(end * line, -half), f.at(end * line, half)];
        let back = [
            f.at(end * (line + deep), -half),
            f.at(end * (line + deep), half),
        ];
        let mut kit = lot.kit([posts[0].x as f32, posts[0].y as f32]);
        let o = kit.origin();
        let local = |p: DVec2, y: f64| [p.x - o.x, y, p.y - o.z];
        for p in posts {
            kit.fine.bar(local(p, 0.0), local(p, high), 0.12, WHITE);
        }
        kit.fine
            .bar(local(posts[0], high), local(posts[1], high), 0.12, WHITE);
        let (y, top) = (o.y, o.y + high);
        for (p, q) in [(posts[0], back[0]), (posts[1], back[1])] {
            kit.fine.bar(local(p, high), local(q, 0.0), 0.04, WHITE);
            // The side: from the post down to the back's foot.
            lot.net([(p, y), (q, y), (q, y + 0.01), (p, top)], CORD);
        }
        // The back, sloping from the crossbar to the ground behind.
        let back = [(back[0], y), (back[1], y), (posts[1], top), (posts[0], top)];
        lot.net(back, CORD);
        kit.posts(&posts.map(|p| [p.x - o.x, p.y - o.z]), 0.08);
        lot.keep(kit);
    }
}

/// An American football goalpost at each end line: a yellow post set back
/// behind it, bending forward to a crossbar 10 ft up, and uprights 18.5 ft
/// apart rising 20 ft over it.
fn football(lot: &mut Lot, f: &Frame) {
    let end_line = f.half.x.min(54.86 + 0.5) - 0.5;
    let (bar, wide, tall) = (3.05, 2.82, 6.1);
    for end in [-1.0, 1.0] {
        let foot = f.at(end * (end_line + 1.8), 0.0);
        let over = f.at(end * end_line, 0.0);
        let mut kit = lot.kit([foot.x as f32, foot.y as f32]);
        let o = kit.origin();
        let local = |p: DVec2, y: f64| [p.x - o.x, y, p.y - o.z];
        kit.fine
            .bar(local(foot, 0.0), local(foot, bar + 0.6), 0.2, YELLOW);
        kit.fine
            .bar(local(foot, bar + 0.6), local(over, bar), 0.16, YELLOW);
        let (left, right) = (f.at(end * end_line, -wide), f.at(end * end_line, wide));
        kit.fine
            .bar(local(left, bar), local(right, bar), 0.12, YELLOW);
        for p in [left, right] {
            kit.fine
                .bar(local(p, bar), local(p, bar + tall), 0.1, YELLOW);
        }
        kit.posts(&[[foot.x - o.x, foot.y - o.z]], 0.15);
        lot.keep(kit);
    }
}
