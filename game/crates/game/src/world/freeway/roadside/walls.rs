//! What a freeway's land ends at: a chain-link fence. One function, `walls`,
//! says where it stands, for drawing it and for the car to meet.

use super::edges::{Place, STEP};
use super::{flat, Verge, What};
use crate::world::facade::{tag, Pattern, Surface};
use crate::world::{roads, Geometry};
use bevy::math::{DVec2, DVec3, Vec2};
use bevy::prelude::Color;
use pitstop_vehicle::collide::Wall;

/// How far off the pavement it stands at most and at least, m.
const ELSEWHERE: f64 = 8.0;
const LEAST: f64 = 2.5;
/// Where the next street is this much higher it stands at the top of the
/// bank, along its walk, so far off at most, m.
const HIGHER: f64 = 1.5;
const TOP: f64 = 24.0;
/// This far short of what comes next, and clear of a sign's or lamp's post,
/// m.
const BEHIND: f64 = 0.5;
const POSTS: f64 = 0.7;
/// How many places either way the line of it is evened out over, twice.
const EVEN: usize = 6;
/// No line of it has fewer panels.
const SHORT: usize = 4;
/// How far down it all goes, m.
const FOOT: f64 = 0.6;
/// A fence is 6 feet high, on a post every half `STEP`; half a post, m.
const FENCE: f64 = 1.8;
const POST: f64 = 0.035;
/// The most the ground may drop below the road and rise over it where one
/// stands, and change from one end of a panel to the other, m.
const DROP: f64 = 6.0;
const RISE: f64 = 9.0;
const STEEP: f64 = 2.5;

const STEEL: Surface = paint(0x7b8083, 0.5);

const fn paint(rgb: u32, rough: f32) -> Surface {
    Surface::Paint {
        rgb,
        rough,
        metal: 0.0,
        pattern: Pattern::Flat,
    }
}

/// One length of the fence, from post to post.
#[derive(Clone, Copy, Debug)]
pub struct Panel {
    /// On the ground.
    pub a: DVec3,
    pub b: DVec3,
    /// Away from the road.
    out: DVec2,
    /// Whether nothing goes on from `b`.
    last: bool,
}

/// How far off each place of `run` the freeway's land ends, if it does.
fn line(verge: &Verge, run: &[Place]) -> Vec<Option<f64>> {
    let most = run.iter().map(|place| {
        if !place.open || place.inner {
            return None;
        }
        let past = verge.land.past(place);
        let far = match past.road {
            Some((What::Fast, ..)) => return None,
            Some((_, x, up)) if up > HIGHER && x < TOP => x,
            _ => ELSEWHERE,
        };
        let far = far.min(past.free - BEHIND);
        (far > LEAST).then_some(far)
    });
    let most: Vec<Option<f64>> = most.collect();
    // The least of those around, then the middle of those: never past one.
    let around = |line: &[Option<f64>], k: usize| {
        let on = line[k..].iter().take(EVEN + 1).map_while(|&x| x);
        let back = line[..k].iter().rev().take(EVEN).map_while(|&x| x);
        back.chain(on).collect::<Vec<f64>>()
    };
    let least = (0..run.len()).map(|k| {
        most[k]?;
        around(&most, k).into_iter().reduce(f64::min)
    });
    let least: Vec<Option<f64>> = least.collect();
    let even = (0..run.len()).map(|k| {
        least[k]?;
        let near = around(&least, k);
        Some(near.iter().sum::<f64>() / near.len() as f64)
    });
    even.collect()
}

/// The fences in the verge's tile.
pub fn walls(verge: &Verge) -> Vec<Panel> {
    let mut found: Vec<Panel> = Vec::new();
    for run in &verge.runs {
        let far = line(verge, run);
        // The panels of this tile, and where another has one.
        let panels = (1..run.len()).map(|k| {
            let (from, to) = far[k - 1].zip(far[k])?;
            let ends = [&run[k - 1], &run[k]];
            match verge.owns(ends[0]) {
                true => Some(Some(panel(verge, ends, [from, to])?)),
                false => Some(None),
            }
        });
        let panels: Vec<Option<Option<Panel>>> = panels.collect();
        for some in panels.split(Option::is_none).filter(|s| s.len() >= SHORT) {
            for (k, panel) in some.iter().enumerate() {
                found.extend(panel.flatten().map(|panel| Panel {
                    last: k + 1 == some.len(),
                    ..panel
                }));
            }
        }
    }
    found
}

/// The panel between two places, each with how far off it the line is.
fn panel(verge: &Verge, places: [&Place; 2], far: [f64; 2]) -> Option<Panel> {
    let [a, b] = [0, 1].map(|k| {
        let p = flat(places[k].at) + places[k].out * far[k];
        DVec3::new(p.x, verge.ground(p), p.y)
    });
    let road = places[0].at.y.max(places[1].at.y);
    let long = flat(a).distance(flat(b));
    let level = (a.y - b.y).abs() < STEEP
        && [a.y, b.y]
            .iter()
            .all(|y| (road - DROP..road + RISE).contains(y));
    let free = (0..=4).all(|k| {
        let p = flat(a.lerp(b, f64::from(k) / 4.0));
        let room = verge.land.room(p);
        room.fast > LEAST - 0.3
            && room.street > 0.2
            && room.house.min(room.other) > 0.3
            && verge.post(p) > POSTS
    });
    if !(level && free && (0.5..3.0 * STEP).contains(&long)) {
        return None;
    }
    Some(Panel {
        a,
        b,
        out: (places[0].out + places[1].out).normalize_or_zero(),
        last: false,
    })
}

impl Panel {
    /// What the car meets.
    pub fn wall(&self) -> Wall {
        let (a, b) = (self.a, self.b);
        Wall {
            a: flat(a),
            b: flat(b),
            base: a.y.min(b.y) - FOOT,
            top: a.y.max(b.y) + FENCE,
        }
    }

    /// Draws its chain link, on two posts and a rail.
    pub fn build(&self, posts: &mut Geometry, links: &mut Geometry) {
        const LINK: f64 = 0.05;
        let steel = tag(0, 0, STEEL);
        let [a, b] = [self.a, self.b];
        let way = (flat(b) - flat(a)).normalize_or_zero() * POST;
        let middle = Some(a.lerp(b, 0.5));
        for p in [Some(a), middle, self.last.then_some(b)]
            .into_iter()
            .flatten()
        {
            let line = [flat(p) - way, flat(p) + way];
            let up = [p.y - FOOT, p.y + FENCE + 0.05];
            bar(posts, line, POST, up, true, steel);
        }
        let out = DVec3::new(self.out.x, 0.0, self.out.y);
        let (long, up) = (flat(a).distance(flat(b)), DVec3::Y * FENCE);
        for side in [out, -out] {
            let rail = [a + up, b + up, b + up * 0.97, a + up * 0.97];
            let rail = rail.map(|p| (p + side * POST, Vec2::ZERO, steel));
            roads::face(posts, rail, side);
        }
        let corners = [(a, 0.0), (b, long), (b + up, long), (a + up, 0.0)];
        let net = corners.map(|(p, s)| {
            let uv = DVec2::new(s, p.y - a.y) / LINK;
            links.vertex(p, out.as_vec3(), uv.as_vec2(), Color::WHITE)
        });
        links.quad(net);
    }
}

/// A box round the line from `a` to `b`, `half` to each side of it, from
/// `foot` to `top`, with its ends if it has them.
fn bar(
    geometry: &mut Geometry,
    [a, b]: [DVec2; 2],
    half: f64,
    [foot, top]: [f64; 2],
    ends: bool,
    color: Color,
) {
    let way = (b - a).normalize_or_zero();
    let long = a.distance(b);
    let mut side = |p: DVec2, q: DVec2, out: DVec2, long: f64| {
        let corners = [
            (p, 0.0, foot),
            (q, long, foot),
            (q, long, top),
            (p, 0.0, top),
        ];
        let corners = corners.map(|(p, s, y)| {
            let uv = Vec2::new((s / 3.0) as f32, y as f32);
            (DVec3::new(p.x, y, p.y), uv, color)
        });
        roads::face(geometry, corners, DVec3::new(out.x, 0.0, out.y));
    };
    let off = way.perp() * half;
    for off in [off, -off] {
        side(a + off, b + off, off, long);
    }
    if ends {
        for (p, out) in [(a, -way), (b, way)] {
            side(p - off, p + off, out, 2.0 * half);
        }
    }
    let up = [a - off, b - off, b + off, a + off]
        .map(|p| (DVec3::new(p.x, top, p.y), Vec2::ZERO, color));
    roads::face(geometry, up, DVec3::Y);
}
