//! Walls of concrete that hold the banks which rise steeper from a freeway
//! than they could stand. One function, `walls`, says where they are, for
//! drawing them and for the car to meet.

use super::edges::Place;
use super::{cover, flat, Verge};
use crate::world::facade::{tag, Surface};
use crate::world::{roads, Geometry};
use bevy::math::{DVec3, Vec2};
use pitstop_vehicle::collide::Wall;

/// How far off the pavement the foot of a bank is looked for, and how far
/// back its top, m.
const FOOT: [f64; 2] = [1.5, 14.0];
const FAR: usize = 24;
/// How steep a bank may stand, measured over so many meters, and how steep
/// what is still a part of it is.
const STANDS: f64 = 0.62;
const OF_IT: f64 = 0.35;
const OVER: usize = 3;
/// How high such a bank is at least, and a wall at most, m.
const LOW: f64 = 1.6;
const HIGH: f64 = 5.0;
/// How many places long a break in it is closed, how many either way its line
/// is evened out over, and the fewest panels in a row that stand.
const BREAK: usize = 5;
const EVEN: usize = 2;
const SHORT: usize = 4;
/// How far it goes down and how thick its top is, and how near to other
/// things and to a post it comes, m.
const DOWN: f64 = 0.6;
const THICK: f64 = 0.3;
const OTHERS: f64 = 0.3;
const POSTS: f64 = 1.0;

/// The bank beside a place: how far off its wall stands and where the ground
/// behind reaches the wall's top, m, and how high that is.
#[derive(Clone, Copy, Debug)]
pub struct Bank {
    foot: f64,
    pub back: f64,
    top: f64,
}

/// The banks beside each place of `run` that need a wall, evened out.
pub fn banks(verge: &Verge, run: &[Place]) -> Vec<Option<Bank>> {
    let known = known(verge, run);
    let found = run.iter().zip(&known);
    let found = found.map(|(place, &known)| bank(verge, place).filter(|_| known));
    let mut found: Vec<Option<Bank>> = found.collect();
    // Over a short break in them the wall runs on.
    let some: Vec<usize> = (0..run.len()).filter(|&k| found[k].is_some()).collect();
    for w in some
        .windows(2)
        .filter(|w| (2..=BREAK).contains(&(w[1] - w[0])))
    {
        let Some((a, b)) = found[w[0]].zip(found[w[1]]) else {
            continue;
        };
        for k in w[0] + 1..w[1] {
            let t = (k - w[0]) as f64 / (w[1] - w[0]) as f64;
            let mix = |a: f64, b: f64| a + (b - a) * t;
            found[k] = Some(Bank {
                foot: mix(a.foot, b.foot),
                back: mix(a.back, b.back),
                top: mix(a.top, b.top),
            });
        }
    }
    let around = |banks: &[Option<Bank>], k: usize| {
        let on = banks[k..].iter().take(EVEN + 1).map_while(|b| *b);
        let back = banks[..k].iter().rev().take(EVEN).map_while(|b| *b);
        back.chain(on).collect::<Vec<Bank>>()
    };
    // Its foot comes forward of those around, so that none sticks out of it.
    let forward = (0..run.len()).map(|k| {
        let near = around(&found, k).into_iter().map(|b| b.foot);
        let foot = near.fold(f64::INFINITY, f64::min);
        found[k].map(|bank| Bank { foot, ..bank })
    });
    let forward: Vec<Option<Bank>> = forward.collect();
    let even = (0..run.len()).map(|k| {
        forward[k]?;
        let near = around(&forward, k);
        let mean = |of: fn(&Bank) -> f64| near.iter().map(of).sum::<f64>() / near.len() as f64;
        let bank = Bank {
            foot: mean(|b| b.foot),
            back: near.iter().map(|b| b.back).fold(0.0, f64::max),
            top: mean(|b| b.top),
        };
        free(verge, &run[k], &bank).then_some(bank)
    });
    even.collect()
}

/// Whether the tile knows the ground beside each place of `run`: its own, and
/// for one place more either way, where its walls end at the next tile's.
fn known(verge: &Verge, run: &[Place]) -> Vec<bool> {
    let own: Vec<bool> = run.iter().map(|place| verge.owns(place)).collect();
    let near = |k: usize| own[k.saturating_sub(1)..(k + 2).min(own.len())].iter();
    (0..run.len()).map(|k| near(k).any(|&own| own)).collect()
}

fn bank(verge: &Verge, place: &Place) -> Option<Bank> {
    let far = |k: usize| FOOT[0] + k as f64;
    let at = |k: usize| flat(place.at) + place.out * far(k);
    let ground: Vec<f64> = (0..=FAR).map(|k| verge.ground(at(k))).collect();
    let steep = |k: usize| (ground[k + OVER] - ground[k]) / OVER as f64;
    let last = FAR - OVER;
    let first = (0..=last).find(|&k| steep(k) > STANDS && far(k) < FOOT[1])?;
    let end = (first..=last).find(|&k| steep(k) < OF_IT).unwrap_or(last);
    // Not back into what stands on it, as a street does.
    let clear = |k: &usize| verge.land.room(at(*k)).others() > OTHERS;
    let end = (first..=end).take_while(clear).last()?;
    let rise = (ground[end] - ground[first]).min(HIGH);
    let back = (first..=end).find(|&k| ground[k] >= ground[first] + rise)?;
    (rise > LOW).then_some(Bank {
        foot: far(first),
        back: far(back),
        top: ground[first] + rise,
    })
}

/// Whether nothing else is where the wall of `bank` and what it holds are.
fn free(verge: &Verge, place: &Place, bank: &Bank) -> bool {
    let at = |x: f64| flat(place.at) + place.out * x;
    let on = |x: f64| {
        let room = verge.land.room(at(x));
        room.fast > FOOT[0] - 0.3 && room.others() > OTHERS
    };
    place.open
        && [0.0, 0.5, 1.0]
            .iter()
            .all(|t| on(bank.foot + (bank.back - bank.foot) * t))
        && verge.post(at(bank.foot)) > POSTS
}

/// One length of such a wall.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    /// The two ends of its foot, on the ground, how high its top is there, and
    /// where the ground behind meets that.
    pub foot: [DVec3; 2],
    top: [f64; 2],
    back: [DVec3; 2],
    /// Toward the road.
    toward: DVec3,
    /// Whether the wall ends there and turns back into the bank.
    ends: [bool; 2],
}

/// The walls in the verge's tile, given the banks beside each of its runs.
pub fn walls(verge: &Verge, banks: &[Vec<Option<Bank>>]) -> Vec<Held> {
    let mut found = Vec::new();
    for (run, banks) in verge.runs.iter().zip(banks) {
        // The banks of this tile, and where another may have one.
        let places = run.iter().zip(banks).zip(known(verge, run));
        let held = places.map(|((place, bank), known)| match known {
            true => bank.map(|bank| Some((place, bank))),
            false => Some(None),
        });
        let held: Vec<Option<Option<(&Place, Bank)>>> = held.collect();
        for some in held.split(Option::is_none).filter(|s| s.len() > SHORT) {
            let point = |(place, _): (&Place, Bank), off: f64| {
                let p = flat(place.at) + place.out * off;
                DVec3::new(p.x, verge.ground(p), p.y)
            };
            for (k, w) in some.windows(2).enumerate() {
                let [Some(Some(a)), Some(Some(b))] = [w[0], w[1]] else {
                    continue;
                };
                if !verge.owns(a.0) {
                    continue;
                }
                let toward = -(a.0.out + b.0.out).normalize_or_zero();
                found.push(Held {
                    foot: [a, b].map(|w| point(w, w.1.foot)),
                    top: [a.1.top, b.1.top],
                    back: [a, b].map(|w| point(w, w.1.back)),
                    toward: DVec3::new(toward.x, 0.0, toward.y),
                    ends: [k == 0, k + 2 == some.len()],
                });
            }
        }
    }
    found
}

impl Held {
    /// What the car meets: its face, and where it ends its side, as the ground
    /// behind it lies as deep as before.
    pub fn walls(&self) -> impl Iterator<Item = Wall> {
        let wall = |a: DVec3, b: DVec3, top: f64| Wall {
            a: flat(a),
            b: flat(b),
            base: a.y.min(b.y) - DOWN,
            top,
        };
        let Self {
            foot,
            top,
            back,
            ends,
            ..
        } = *self;
        let face = wall(foot[0], foot[1], top[0].min(top[1]));
        let sides = [0, 1].into_iter().filter(move |&k| ends[k]);
        std::iter::once(face).chain(sides.map(move |k| wall(foot[k], back[k], top[k])))
    }

    /// Draws it, and in `cover` what grows between its top and the bank.
    pub fn build(&self, geometry: &mut Geometry, cover: &mut Geometry) {
        let concrete = Surface::Panels {
            rgb: 0x848178,
            size: [2.5, 1.25],
            joint: 0.03,
            tone: 0.25,
        };
        let concrete = tag(0, 0, concrete);
        let mut side = |[p, q]: [DVec3; 2], [high_p, high_q]: [f64; 2], toward: DVec3| {
            let long = flat(p).distance(flat(q));
            let corners = [
                (p - DVec3::Y * DOWN, 0.0),
                (q - DVec3::Y * DOWN, long),
                (q.with_y(high_q), long),
                (p.with_y(high_p), 0.0),
            ];
            let corners = corners.map(|(p, s)| {
                let uv = Vec2::new((s / 3.0) as f32, p.y as f32);
                (p, uv, concrete)
            });
            roads::face(geometry, corners, toward);
        };
        let ([a, b], [high_a, high_b]) = (self.foot, self.top);
        side(self.foot, self.top, self.toward);
        let way = (b - a).with_y(0.0);
        for (k, out) in [(0, -way), (1, way)] {
            if self.ends[k] {
                let ends = [self.foot[k], self.back[k]];
                side(ends, [self.top[k]; 2], out);
            }
        }
        let (a, b) = (a.with_y(high_a), b.with_y(high_b));
        let inner = [a, b].map(|p| p - self.toward * THICK);
        let top = [a, b, inner[1], inner[0]].map(|p| (p, Vec2::ZERO, concrete));
        roads::face(geometry, top, DVec3::Y);
        let (green, uv) = cover::plants();
        let bank = [inner[0], inner[1], self.back[1], self.back[0]];
        roads::face(cover, bank.map(|p| (p, uv, green)), DVec3::Y);
    }
}
