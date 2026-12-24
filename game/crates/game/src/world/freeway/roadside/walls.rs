//! What a freeway's land ends at: a wall of concrete block that keeps its
//! sound from the homes close behind, and elsewhere a chain-link fence. One
//! function, `walls`, says where they stand, for drawing them and for the
//! car to meet.

use super::banks::Bank;
use super::edges::{Place, STEP};
use super::{flat, off, Past, Verge, What};
use crate::world::facade::{tag, Pattern, Surface};
use crate::world::landcover::noise;
use crate::world::{roads, Geometry};
use bevy::math::{DVec2, DVec3, Vec2};
use bevy::prelude::Color;
use pitstop_map::tile::TILE_SIZE;
use pitstop_vehicle::collide::Wall;

/// How far off the pavement they stand, m, and where the ground on the way
/// there is not level or a post stands before them: a car against one there
/// has its driven wheels on the pavement still, as it cannot back up a slope
/// of grass, nor turn beside a post.
const OFF: f64 = 4.0;
const CLOSE: f64 = 1.85;
/// The ground there is level that rises or falls less than this, m, and a
/// post stands before them this near along the road, m.
const LEVEL: f64 = 0.4;
const BESIDE: f64 = 10.0;
/// They are at least this far off, m.
const LEAST: f64 = 1.7;
/// Where the next street is this much higher they stand at the top of the
/// bank, along its walk, so far off at most, m.
const HIGHER: f64 = 1.5;
const TOP: f64 = 24.0;
/// This far short of what comes next, and clear of a sign's or lamp's post,
/// m.
const BEHIND: f64 = 0.5;
const POSTS: f64 = 0.3;
/// A street this far off has its homes beside the freeway, m.
const STREET: f64 = 90.0;
/// How many places either way the line of it is evened out over, twice.
const EVEN: usize = 6;
/// Homes this near a point this far behind it need a wall, m.
const HOMES: f64 = 40.0;
const DEEP: f64 = 25.0;
/// A wall goes on over breaks in the homes this many places long, and is at
/// least so many long; and no line of either has fewer panels than `SHORT`.
const GAP: usize = 8;
const LONG: usize = 8;
const SHORT: usize = 4;
/// How high a wall stands over the higher of the road and the ground, and at
/// most over the ground, m: 12 and 16 feet, the usual and about the most.
const HIGH: f64 = 3.6;
const MOST: f64 = 4.8;
/// A course of its blocks, which its top steps by, and a block's length, m.
const COURSE: f64 = 0.2;
const BLOCK: f64 = 0.4;
/// Half its thickness, half the width of a pilaster and of its cap, how high
/// the cap is, and how far down it all goes, m.
const HALF: f64 = 0.1;
const PILASTER: f64 = 0.25;
const CAP: [f64; 2] = [0.17, 0.1];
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
/// The blocks' colors, by the part of the city.
const BLOCKS: [u32; 4] = [0x958469, 0x8b765f, 0x8f897b, 0x927a65];

const fn paint(rgb: u32, rough: f32) -> Surface {
    Surface::Paint {
        rgb,
        rough,
        metal: 0.0,
        pattern: Pattern::Flat,
    }
}

/// One length of a wall or fence, from post to post.
#[derive(Clone, Copy, Debug)]
pub struct Panel {
    /// On the ground.
    pub a: DVec3,
    pub b: DVec3,
    /// Away from the road.
    out: DVec2,
    /// How high a wall's top is; a fence has none.
    pub top: Option<f64>,
    /// Whether nothing goes on from `b`.
    last: bool,
}

/// Where the freeway's land ends beside each place of a run: how far off, if
/// it does there, and whether homes lie close behind.
pub struct End {
    pub far: Vec<Option<f64>>,
    pub homes: Vec<bool>,
}

impl End {
    pub fn new(verge: &Verge, run: &[Place], banks: &[Option<Bank>]) -> Self {
        let past = run.iter().map(|place| verge.land.past(place));
        let past: Vec<Past> = past.collect();
        Self {
            far: line(verge, run, &past, banks),
            homes: homes(verge, run, &past),
        }
    }
}

/// How far off each place of `run` the freeway's land ends, if it does.
fn line(verge: &Verge, run: &[Place], past: &[Past], banks: &[Option<Bank>]) -> Vec<Option<f64>> {
    let most = run
        .iter()
        .zip(past)
        .zip(banks)
        .map(|((place, past), bank)| {
            if !place.open || place.inner {
                return None;
            }
            let far = match past.road {
                // But on top of a wall, or a car from up there would go behind it.
                Some((What::Fast, ..)) if bank.is_none() => return None,
                Some((What::Homes | What::Street, x, up)) if up > HIGHER && x < TOP => x,
                _ if bank.is_none() && !roomy(verge, place) => CLOSE,
                _ => OFF,
            };
            // On top of a wall that holds the bank there.
            let far = bank.map_or(far, |bank| far.max(bank.back + BEHIND));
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

/// Whether a car has level ground and no post in its way between the pavement
/// at `place` and a wall `OFF` from it.
fn roomy(verge: &Verge, place: &Place) -> bool {
    let at = flat(place.at);
    let ground = |off: f64| verge.ground(at + place.out * off);
    let post = verge.posts.iter().any(|post| {
        let (off, along) = ((post - at).dot(place.out), (post - at).dot(place.way));
        (0.0..OFF).contains(&off) && along.abs() < BESIDE
    });
    (ground(OFF) - ground(0.5)).abs() < LEVEL && !post
}

/// Whether homes lie close behind each place of `run`, evened out.
fn homes(verge: &Verge, run: &[Place], past: &[Past]) -> Vec<bool> {
    let lo = DVec2::new(f64::from(verge.tile.tx), f64::from(verge.tile.tz)) * TILE_SIZE;
    let mut homes: Vec<bool> = run
        .iter()
        .zip(past)
        .map(|(place, past)| {
            let p = flat(place.at) + place.out * DEEP;
            // The tile knows its own homes; over its border a street of them
            // has to do.
            let inner = (p - lo)
                .min_element()
                .min((lo + TILE_SIZE - p).min_element());
            let street = matches!(past.road, Some((What::Homes, x, _)) if x < STREET);
            let fast = matches!(past.road, Some((What::Fast, ..)));
            !fast && (verge.land.room(p).house < HOMES || (inner < HOMES && street))
        })
        .collect();
    even(&mut homes, true, GAP);
    even(&mut homes, false, LONG);
    homes
}

/// Turns stretches of `!to` shorter than `most` into `to`, but at the ends.
fn even(line: &mut [bool], to: bool, most: usize) {
    let mut start = None;
    for k in 0..line.len() {
        if line[k] == to {
            if let Some(from) = start.take().filter(|from| k - from < most && *from > 0) {
                line[from..k].fill(to);
            }
        } else if start.is_none() {
            start = Some(k);
        }
    }
}

/// The walls and fences in the verge's tile.
pub fn walls(verge: &Verge, ends: &[End]) -> Vec<Panel> {
    let mut found: Vec<Panel> = Vec::new();
    for (run, End { far, homes }) in verge.runs.iter().zip(ends) {
        // The panels of this tile, and where another has one.
        let panels = (1..run.len()).map(|k| {
            let (from, to) = far[k - 1].zip(far[k])?;
            let ends = [&run[k - 1], &run[k]];
            match verge.owns(ends[0]) {
                true => Some(Some(panel(verge, ends, [from, to], homes[k])?)),
                false => Some(None),
            }
        });
        let panels: Vec<Option<Option<Panel>>> = panels.collect();
        for some in panels.split(Option::is_none).filter(|s| s.len() >= SHORT) {
            for (k, panel) in some.iter().enumerate() {
                let next = some.get(k + 1).copied().flatten().flatten();
                // The post at its far end is its own at the end of the line,
                // or where a fence takes over from a wall.
                found.extend(panel.flatten().map(|panel| Panel {
                    last: next.is_none_or(|n| n.top.is_none() && panel.top.is_some()),
                    ..panel
                }));
            }
        }
    }
    found
}

/// The panel between two places, each with how far off it the line is.
fn panel(verge: &Verge, places: [&Place; 2], far: [f64; 2], wall: bool) -> Option<Panel> {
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
    let high = (a.y.max(b.y).max(road) + HIGH).min(a.y.min(b.y) + MOST);
    let top = (high / COURSE).ceil() * COURSE;
    // Where a wall would hide a sign one looks through a fence.
    let hides = || {
        let past = flat(b - a).normalize_or_zero() * 2.0 * PILASTER;
        let ends = [flat(a) - past, flat(b) + past];
        verge.hides(top, |eye, to| {
            // By its end too, for who looks nearly along it.
            let by = ends.iter().map(|&p| off(eye, to, p));
            let by = by.filter(|(far, _)| *far < 2.0 * HALF).map(|(_, t)| t);
            crossing([eye, to], ends).or(by.reduce(f64::min))
        })
    };
    Some(Panel {
        a,
        b,
        out: (places[0].out + places[1].out).normalize_or_zero(),
        top: (wall && !hides()).then_some(top),
        last: false,
    })
}

/// How far along the line from `p` to `q` it crosses the one from `a` to `b`,
/// 0 to 1, if it does.
fn crossing([p, q]: [DVec2; 2], [a, b]: [DVec2; 2]) -> Option<f64> {
    let (d, e) = (q - p, b - a);
    let across = d.perp_dot(e);
    let (t, u) = ((a - p).perp_dot(e) / across, (a - p).perp_dot(d) / across);
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then_some(t)
}

impl Panel {
    /// What the car meets.
    pub fn wall(&self) -> Wall {
        let (a, b) = (self.a, self.b);
        Wall {
            a: flat(a),
            b: flat(b),
            base: a.y.min(b.y) - FOOT,
            top: self.top.unwrap_or(a.y.max(b.y) + FENCE),
        }
    }

    pub fn build(&self, walls: &mut Geometry, posts: &mut Geometry, links: &mut Geometry) {
        match self.top {
            Some(top) => self.block(walls, top),
            None => self.fence(posts, links),
        }
    }

    /// A panel of block wall, with the pilaster at its start.
    fn block(&self, geometry: &mut Geometry, top: f64) {
        let (a, b) = (flat(self.a), flat(self.b));
        let foot = self.a.y.min(self.b.y) - FOOT;
        let middle = (self.a + self.b) / 2.0;
        let kind = (noise(middle, 900.0) * BLOCKS.len() as f64) as usize % BLOCKS.len();
        let rgb = BLOCKS[kind];
        let blocks = Surface::Panels {
            rgb,
            size: [BLOCK as f32, COURSE as f32],
            joint: 0.012,
            tone: 0.35,
        };
        let (blocks, plain) = (tag(0, 0, blocks), tag(0, 0, paint(rgb, 0.9)));
        let way = (b - a).normalize_or_zero();
        bar(geometry, [a, b], HALF, [foot, top], false, blocks);
        bar(geometry, [a, b], CAP[0], [top, top + CAP[1]], false, plain);
        for p in [Some(a), self.last.then_some(b)].into_iter().flatten() {
            let line = [p - way * PILASTER, p + way * PILASTER];
            let up = [foot, top + 2.0 * CAP[1]];
            bar(geometry, line, PILASTER, up, true, blocks);
        }
    }

    /// The chain link of a fence, on two posts and a rail.
    fn fence(&self, posts: &mut Geometry, links: &mut Geometry) {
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
