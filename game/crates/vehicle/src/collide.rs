//! Pushing the car out of building walls, posts and other cars, and telling
//! how it touched them.

use crate::body::Body;
use crate::{Car, Telemetry};
use glam::{DQuat, DVec2, DVec3};
use std::f64::consts::SQRT_2;

/// How a car touched something: the hardest contact of one call, if they
/// overlapped.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Touch {
    /// From where to where on the car, level with its ground point; one
    /// place at a corner.
    pub at: [DVec3; 2],
    /// The level way off what it touched, length 1.
    pub dir: DVec3,
    /// How fast they closed, m/s, and the car's own part of it: the one with
    /// the larger part ran into the other.
    pub into: f64,
    pub own: f64,
    /// How the car slid along it, m/s.
    pub along: DVec3,
    /// The push the car got, N·s.
    pub impulse: DVec3,
    /// From and to how high over its ground point it was touched, m.
    pub high: [f64; 2],
    /// What it touched broke off and is out of its way.
    pub broke: bool,
}

impl Touch {
    /// The middle of where it touched.
    pub fn middle(&self) -> DVec3 {
        self.at[0].midpoint(self.at[1])
    }

    /// That middle and the way off it as the car at `t` has them: right, up
    /// and back.
    pub fn on(&self, t: &Telemetry) -> [DVec3; 2] {
        let turn = t.rot.inverse();
        [turn * (self.middle() - t.pos), turn * self.dir]
    }
}

/// A wall standing on the segment from `a` to `b`, as (x, z), from height
/// `base` to `top`, m.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wall {
    pub a: DVec2,
    pub b: DVec2,
    pub base: f64,
    pub top: f64,
}

impl Wall {
    /// A wall at every height, as a building's.
    pub fn tall(a: DVec2, b: DVec2) -> Self {
        Self {
            a,
            b,
            base: f64::NEG_INFINITY,
            top: f64::INFINITY,
        }
    }

    /// Whether a car with its ground point at height `ground` meets it.
    pub fn meets(&self, ground: f64) -> bool {
        meets(self.base, self.top, ground)
    }

    /// Whether `other` carries this wall on past its end `end`, nearly
    /// straight, as the next piece of a barrier does. On a bend one piece
    /// may start a little before or after the last one ends, and to its side.
    fn runs_on(&self, other: &Wall, end: DVec2) -> bool {
        let out = self.off(end);
        let [a, b] = [other.a, other.b].map(|p| (p - end).dot(out));
        let along = (other.b - other.a).normalize_or_zero();
        // How far to the side of it the end lies.
        let aside = (end - other.a).perp_dot(along).abs();
        along.dot(out).abs() > 0.8 && a.max(b) > 1e-6 && a.min(b) < JOINT[0] && aside < JOINT[1]
    }

    /// The way off the wall at its end `end`.
    fn off(&self, end: DVec2) -> DVec2 {
        let from = if end == self.a { self.b } else { self.a };
        (end - from).normalize_or_zero()
    }

    /// The point of the wall nearest `p`.
    pub fn nearest(&self, p: DVec2) -> DVec2 {
        let along = self.b - self.a;
        let t = (p - self.a).dot(along) / along.length_squared().max(1e-12);
        self.a + along * t.clamp(0.0, 1.0)
    }

    /// Where this wall ends at `end` beside another of `walls` or a little
    /// past its end, with no room for a car between the two, a slanted wall
    /// from there back to the other: it turns a car that slides along the
    /// other one aside, where the bare end would stop it dead.
    fn ramp(&self, end: DVec2, walls: &[Wall]) -> Option<Wall> {
        let others = || walls.iter().filter(|w| *w != self);
        if others().any(|w| self.runs_on(w, end)) {
            return None;
        }
        let gaps = others().map(|w| (w, w.nearest(end).distance(end)));
        // One that touches it there, as a cap across its end does, is no gap.
        let gaps = gaps.filter(|g| (0.01..NARROW).contains(&g.1));
        // How far back along this wall's line a ramp to `to` leans, 0 to 1.
        let lean = |to: DVec2| (to - end).normalize_or_zero().dot(self.off(end));
        let to = gaps.map(|(w, gap)| w.nearest(end + self.off(end) * gap * SLANT));
        let to = to.max_by(|p, q| lean(*p).total_cmp(&lean(*q)))?;
        (lean(to) > 0.5).then_some(Wall {
            a: end,
            b: to,
            ..*self
        })
    }
}

/// A round post standing at `at` (x, z), such as a tree trunk or a pole,
/// from height `base` to `top`, m.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Post {
    pub at: DVec2,
    pub radius: f64,
    pub base: f64,
    pub top: f64,
}

impl Post {
    /// A post `height` tall with its foot at `foot`, met by a car a little
    /// below it too, as on a slope.
    pub fn standing(foot: DVec3, radius: f64, height: f64) -> Self {
        Self {
            at: xz(foot),
            radius,
            base: foot.y - FOOTING,
            top: foot.y + height,
        }
    }

    /// Whether a car with its ground point at height `ground` meets it.
    pub fn meets(&self, ground: f64) -> bool {
        meets(self.base, self.top, ground)
    }
}

fn meets(base: f64, top: f64, ground: f64) -> bool {
    base < ground + ROOF && top > ground
}

/// Another car's footprint and motion, such as a traffic car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OtherBox {
    pub center: DVec3,
    /// Yaw 0 faces -z; positive turns left.
    pub yaw: f64,
    /// Half width and half length, m.
    pub half_extents: DVec2,
    pub vel: DVec3,
    /// How fast it turns to the left, rad/s.
    pub spin: f64,
    pub mass: f64,
}

/// Share of the speed into a hit that springs back at a touch; harder hits
/// crumple more and spring back less, half as much at `CRUMPLE` m/s.
const RESTITUTION: f64 = 0.3;
const CRUMPLE: f64 = 8.0;
/// Seen from above, a car's corners are rounded this much, m, so a post
/// or another car's corner turns it aside there rather than catching it.
const CORNER: f64 = 0.3;
const FRICTION: f64 = 0.4;
/// Two cars press each other flat by this much, m, for each m/s they close
/// at, but by at least and at most so much: they touch along all of that.
const CRUSH: f64 = 0.03;
const PRESSED: [f64; 2] = [0.02, 0.5];
/// Two that cut each other's corners by less than this within a step, m,
/// have not touched.
const GRAZE: f64 = 0.001;
/// Cars touch each other from and to this far over their ground points, m.
const BUMPERS: [f64; 2] = [0.25, 0.9];

/// The longest gap between two pieces of one barrier, and how far one may
/// stand to the side of the other, m.
const JOINT: [f64; 2] = [1.0, 0.15];
/// No car fits between two walls this close, m, and how many times as long as
/// the gap is wide a ramp across it is.
const NARROW: f64 = 1.5;
const SLANT: f64 = 4.0;
/// The car meets walls up to this far above its ground point, m: its roof.
const ROOF: f64 = 1.4;
/// Times the walls push on a car that they push into each other.
const PASSES: usize = 12;
/// How far a post reaches into the ground, m.
const FOOTING: f64 = 1.0;

/// A box on the ground plane with rounded corners: its center, its right and
/// forward axes, half its width and length, and how much is rounded.
#[derive(Clone, Copy)]
struct Footprint {
    center: DVec2,
    axes: [DVec2; 2],
    half: DVec2,
    round: f64,
}

impl Footprint {
    fn new(center: DVec2, fwd: DVec2, half: DVec2, round: f64) -> Self {
        let axes = [fwd.perp(), fwd];
        Self {
            center,
            axes,
            half,
            round,
        }
    }

    /// The spec's box at the car's ground point, when its last step began
    /// and now.
    fn way_of(car: &Car) -> [Self; 2] {
        let spec = &car.spec;
        [car.start, (car.body.pos, car.body.rot)].map(|(pos, rot)| {
            let fwd = xz(rot * DVec3::NEG_Z).normalize_or(DVec2::NEG_Y);
            let ground = xz(pos - rot * DVec3::Y * spec.cg_height);
            let center = ground - fwd * spec.box_offset;
            Self::new(center, fwd, spec.half_extents, CORNER)
        })
    }

    /// A share `t` of the way from one to the next.
    fn on_way([from, to]: &[Self; 2], t: f64) -> Self {
        let fwd = from.axes[1].lerp(to.axes[1], t).normalize_or(to.axes[1]);
        Self::new(from.center.lerp(to.center, t), fwd, to.half, to.round)
    }

    /// The box inside it that its rounding goes round.
    fn core(&self) -> Self {
        let half = (self.half - self.round).max(DVec2::ZERO);
        Self { half, ..*self }
    }

    /// Its corners as if they were square.
    fn corners(&self) -> [DVec2; 4] {
        let [r, f] = [self.axes[0] * self.half.x, self.axes[1] * self.half.y];
        [-r - f, -r + f, r - f, r + f].map(|c| self.center + c)
    }

    /// How far it reaches from its center along `axis`, with square corners.
    fn reach(&self, axis: DVec2) -> f64 {
        self.half.x * self.axes[0].dot(axis).abs() + self.half.y * self.axes[1].dot(axis).abs()
    }

    fn project(&self, axis: DVec2) -> (f64, f64) {
        let (c, r) = (self.center.dot(axis), self.reach(axis));
        (c - r, c + r)
    }

    /// How far the point `p` is outside it, and which way.
    fn outside(&self, p: DVec2) -> (f64, DVec2) {
        let beyond = |axis: DVec2, half: f64| {
            let x = (p - self.center).dot(axis);
            axis * (x - x.clamp(-half, half))
        };
        let out = beyond(self.axes[0], self.half.x) + beyond(self.axes[1], self.half.y);
        (out.length(), out.normalize_or_zero())
    }

    /// From where to where along `across` it touches what `way` leads to,
    /// pressed `deep` m flat against it.
    fn side(&self, way: DVec2, across: DVec2, deep: f64) -> [f64; 2] {
        let core = self.core();
        // The edges back from its foremost corner.
        let half = [core.axes[0] * core.half.x, core.axes[1] * core.half.y];
        let edges = half.map(|e| e * -2.0 * e.dot(way).signum());
        let tip = core.center - (edges[0] + edges[1]) / 2.0;
        let ends = edges.map(|e| tip + e * (deep / e.dot(way).abs().max(1e-9)).min(1.0));
        let deep = deep.min(self.round);
        let round = (deep * (2.0 * self.round - deep)).sqrt();
        let x = [tip, ends[0], ends[1]].map(|p| p.dot(across));
        let from = x.into_iter().fold(f64::MAX, f64::min);
        let to = x.into_iter().fold(f64::MIN, f64::max);
        [from - round, to + round]
    }
}

/// How far `a` is from `b`, below zero by how deep it is in it, and the way
/// off `b` there.
fn apart(a: &Footprint, b: &Footprint) -> (f64, DVec2) {
    let round = a.round + b.round;
    let (a, b) = (a.core(), b.core());
    let off = a.center - b.center;
    let mut best = (f64::MIN, DVec2::ZERO);
    for axis in a.axes.into_iter().chain(b.axes) {
        let along = off.dot(axis);
        let gap = along.abs() - a.reach(axis) - b.reach(axis);
        if gap > best.0 {
            best = (gap, axis * along.signum());
        }
    }
    if best.0 > 1e-9 {
        // Clear of each other, a corner of one is what is nearest.
        let of_a = a.corners().map(|p| b.outside(p));
        let of_b = b.corners().map(|p| a.outside(p)).map(|(d, n)| (d, -n));
        best = (f64::MAX, DVec2::ZERO);
        for near in of_a.into_iter().chain(of_b) {
            if near.0 < best.0 {
                best = near;
            }
        }
    }
    (best.0 - round, best.1)
}

/// How two footprints met.
struct Met {
    /// The way off the other one, and how far to go along it for room.
    dir: DVec2,
    depth: f64,
    /// From where to where on the first one, as it stands now, and how far
    /// from there the same places are on the other.
    at: [DVec2; 2],
    slip: DVec2,
}

impl Met {
    /// How far the two have to go apart, as the first one does.
    fn room(&self) -> DVec3 {
        flat(self.dir) * self.depth
    }

    /// The middle of where they touched, level with the first one's `body`.
    fn middle(&self, body: &Body) -> DVec3 {
        flat(self.at[0].midpoint(self.at[1])).with_y(body.pos.y)
    }
}

/// How `a`, moving at `vel` against `b`, met it, each on its way through the
/// step: as they first touched, however deep in each other, or past each
/// other, they are by the end of it.
fn meet(a: &[Footprint; 2], b: &[Footprint; 2], vel: DVec2) -> Option<Met> {
    let at = |t: f64| (Footprint::on_way(a, t), Footprint::on_way(b, t));
    let gap = |t: f64| {
        let (a, b) = at(t);
        apart(&a, &b).0
    };
    // As far as any point of one can have moved against the other.
    let turned = |w: &[Footprint; 2]| w[1].axes[1].distance(w[0].axes[1]) * w[1].half.length();
    let went = (a[1].center - a[0].center) - (b[1].center - b[0].center);
    let most = went.length() + turned(a) + turned(b);
    let size = a[1].half.length() + b[1].half.length();
    if a[1].center.distance(b[1].center) > size + most {
        return None;
    }
    let mut into = 1.0;
    let now = gap(1.0);
    if now >= 0.0 {
        if now > most {
            return None;
        }
        // The nearest they came on the way.
        let mut far = 0.0;
        for _ in 0..20 {
            let third = (into - far) / 3.0;
            if gap(far + third) < gap(into - third) {
                into -= third;
            } else {
                far += third;
            }
        }
        if gap(into) > -GRAZE {
            return None;
        }
    }
    let mut clear = 0.0;
    if gap(clear) > 0.0 {
        for _ in 0..20 {
            let t = (clear + into) / 2.0;
            if gap(t) > 0.0 {
                clear = t;
            } else {
                into = t;
            }
        }
    } else {
        // They leaned on each other already.
        clear = into;
    }
    let (then_a, then_b) = at(clear);
    let dir = apart(&then_a, &then_b).1;
    let (on_a, on_b) = (a[1].center - then_a.center, b[1].center - then_b.center);
    // Back out the way they came, then out of what they turned into since.
    let mut depth = (on_b - on_a).dot(dir).max(0.0);
    for _ in 0..4 {
        let center = a[1].center + dir * depth;
        depth -= apart(&Footprint { center, ..a[1] }, &b[1]).0.min(0.0);
    }

    let across = dir.perp();
    let deep = (CRUSH * -vel.dot(dir)).clamp(PRESSED[0], PRESSED[1]);
    let (p, q) = (
        then_a.side(-dir, across, deep),
        then_b.side(dir, across, deep),
    );
    let (from, to) = (p[0].max(q[0]), p[1].min(q[1]));
    let middle = (from + to) / 2.0;
    let from_to = [from.min(middle), to.max(middle)];
    let front = then_a.center.dot(dir) - then_a.core().reach(dir) - then_a.round;
    Some(Met {
        dir,
        depth,
        at: from_to.map(|x| across * x + dir * front + on_a),
        slip: on_b - on_a,
    })
}

fn xz(v: DVec3) -> DVec2 {
    DVec2::new(v.x, v.z)
}

fn flat(v: DVec2) -> DVec3 {
    DVec3::new(v.x, 0.0, v.y)
}

/// The height of the car's ground point.
fn level(car: &Car) -> f64 {
    (car.body.pos - car.body.rot * DVec3::Y * car.spec.cg_height).y
}

/// What the car whose ground point is at height `ground` meets of something
/// from height `base` to `top`, from and to over that point.
fn touched(base: f64, top: f64, ground: f64) -> [f64; 2] {
    [base, top].map(|y| (y - ground).clamp(0.0, ROOF))
}

/// What the car whose ground point is at height `ground` meets of another car
/// standing at height `up`.
fn bumpers(up: f64, ground: f64) -> [f64; 2] {
    touched(BUMPERS[0] + up, BUMPERS[1] + up, ground)
}

/// Keeps the harder of two contacts.
fn harder(kept: &mut Option<Touch>, touch: Touch) {
    let hard = |t: &Touch| t.impulse.length_squared();
    if kept.as_ref().is_none_or(|k| hard(&touch) > hard(k)) {
        *kept = Some(touch);
    }
}

/// Pushes the car out of each wall it overlaps, back toward the side its
/// center was on when the last step began, and takes away the speed into it.
/// Pushed off one wall into another, as between two barriers, it is turned
/// too until it fits, where it can. A wall wholly above or below the car, as a bridge's
/// barrier is from the street under it, is passed by. Call after each
/// `Car::step` with the walls near the car.
pub fn resolve_static(car: &mut Car, walls: &[Wall]) -> Option<Touch> {
    let ground = level(car);
    let met: Vec<Wall> = walls.iter().filter(|w| w.meets(ground)).copied().collect();
    let ends = met.iter().flat_map(|w| [(w, w.a), (w, w.b)]);
    // The ramps first, so they turn the car before it meets a cap square on.
    let mut walls: Vec<Wall> = ends.filter_map(|(w, end)| w.ramp(end, &met)).collect();
    walls.extend(met);
    let joined: Vec<[bool; 2]> = walls
        .iter()
        .map(|w| [w.a, w.b].map(|end| walls.iter().any(|o| w.runs_on(o, end))))
        .collect();
    let mut hardest = None;
    let mut pushed = (car.body.pos, car.body.rot);
    for pass in 0..PASSES {
        let mut clear = true;
        for (wall, &joined) in walls.iter().zip(&joined) {
            let Some(met) = wall_contact(car, wall, joined) else {
                continue;
            };
            clear &= met.depth < 1e-3;
            let mut touch = strike(car, None, &met, touched(wall.base, wall.top, ground));
            if pass == 0 {
                step_off(car, &mut touch, met.room());
            } else {
                turn_out(car, &met);
            }
            harder(&mut hardest, touch);
        }
        if clear {
            return hardest;
        }
        if pass == 0 {
            pushed = (car.body.pos, car.body.rot);
        }
    }
    // No way to turn makes room: it stays put instead of shaking.
    (car.body.pos, car.body.rot) = pushed;
    hardest
}

/// Moves the car `by` that much out of what it touched, and the touch with it.
fn step_off(car: &mut Car, touch: &mut Touch, by: DVec3) {
    car.body.pos += by;
    touch.at = touch.at.map(|p| p + by);
}

/// Moves and turns the car, as a push where it `met` something would, until
/// it has room there.
fn turn_out(car: &mut Car, met: &Met) {
    let body = &mut car.body;
    let (n, p) = (flat(met.dir), met.middle(body));
    let push = met.depth / body.inverse_mass(p, n);
    let turn = (p - body.pos).cross(n).y * push / body.inertia.y;
    body.pos += n * push / body.mass;
    body.rot = (DQuat::from_rotation_y(turn) * body.rot).normalize();
}

/// Pushes the car off each post it overlaps, out the side it came in by,
/// and takes away the speed into it. One wholly above or below the car is
/// passed by. Call after each `Car::step` with the posts near the car. Tells
/// of the one it hit hardest.
pub fn resolve_posts(car: &mut Car, posts: &[Post]) -> Option<(Post, Touch)> {
    let mut hardest: Option<(Post, Touch)> = None;
    for post in posts {
        let Some(touch) = resolve_post(car, post) else {
            continue;
        };
        let hard = |t: &Touch| t.impulse.length_squared();
        if hardest.is_none_or(|(_, h)| hard(&touch) > hard(&h)) {
            hardest = Some((*post, touch));
        }
    }
    hardest
}

/// As [`resolve_posts`], for one post.
pub fn resolve_post(car: &mut Car, post: &Post) -> Option<Touch> {
    let ground = level(car);
    if !post.meets(ground) {
        return None;
    }
    let [start, now] = Footprint::way_of(car);
    let met = post_contact(&now, post, start.center)?;
    let mut touch = strike(car, None, &met, touched(post.base, post.top, ground));
    step_off(car, &mut touch, met.room());
    Some(touch)
}

/// How the car met one post, its middle at `start` when the step began.
fn post_contact(shape: &Footprint, post: &Post, start: DVec2) -> Option<Met> {
    // The post in the box's axes, now and when the step began.
    let local = |center: DVec2| {
        let d = post.at - center;
        DVec2::new(d.dot(shape.axes[0]), d.dot(shape.axes[1]))
    };
    let (p, before) = (local(shape.center), local(start));
    let (half, r) = (shape.half, post.radius);
    let (gap, normal) = rounded(p, half, r);
    if gap >= 0.0 {
        return None;
    }
    // From the box toward the post: where the post came in this step, which
    // a fast car can carry it well past, or else where it is nearest.
    let toward = if rounded(before, half, r).0 > 0.0 {
        let (mut clear, mut into) = (0.0, 1.0);
        for _ in 0..20 {
            let t = (clear + into) / 2.0;
            if rounded(before.lerp(p, t), half, r).0 > 0.0 {
                clear = t;
            } else {
                into = t;
            }
        }
        rounded(before.lerp(p, clear), half, r).1
    } else {
        normal
    };
    // How far to push the car that way for the post to be clear.
    let mut depth = 0.0;
    for _ in 0..4 {
        depth -= rounded(p + toward * depth, half, r).0;
    }
    let touch = (p - toward * r).clamp(-half, half);
    let dir = -(shape.axes[0] * toward.x + shape.axes[1] * toward.y);
    let point = shape.center + shape.axes[0] * touch.x + shape.axes[1] * touch.y;
    Some(Met {
        dir,
        depth,
        at: [point; 2],
        slip: DVec2::ZERO,
    })
}

/// How far `p`, in a footprint's axes, lies from the footprint with its
/// corners rounded by `CORNER` and grown by `r`, negative inside, and the
/// outward direction there.
fn rounded(p: DVec2, half: DVec2, r: f64) -> (f64, DVec2) {
    let q = p.abs() - (half - CORNER);
    let out = q.max(DVec2::ZERO);
    let (d, n) = if out != DVec2::ZERO {
        (out.length(), out.normalize())
    } else if q.x > q.y {
        (q.x, DVec2::X)
    } else {
        (q.y, DVec2::Y)
    };
    (d - CORNER - r, n * p.signum())
}

/// How the car met one wall, whose ends `a` and `b` are `joined` to a wall
/// that carries it on.
fn wall_contact(car: &Car, wall: &Wall, joined: [bool; 2]) -> Option<Met> {
    let shape = Footprint::way_of(car)[1];
    let along = wall.b - wall.a;
    if along.length_squared() < 1e-12 {
        return None;
    }
    let n = along.perp().normalize();
    let side = if (xz(car.start.0) - wall.a).dot(n) >= 0.0 {
        n
    } else {
        -n
    };
    let past = |p: DVec2| (wall.a - p).dot(side);
    let corners = shape.corners();
    let depth = corners.into_iter().map(past).fold(f64::MIN, f64::max);
    if depth <= 0.0 {
        return None;
    }
    // A face that meets the wall square-on touches with both its corners.
    let mut face = [f64::MAX, f64::MIN];
    for corner in corners.into_iter().filter(|&c| past(c) > depth - 0.02) {
        let t = (corner - wall.a).dot(along) / along.length_squared();
        face = [face[0].min(t), face[1].max(t)];
    }
    let mut best = Met {
        dir: side,
        depth,
        at: face.map(|t| wall.a + along * t.clamp(0.0, 1.0) - side * depth),
        slip: DVec2::ZERO,
    };
    for axis in shape.axes {
        let (lo, hi) = shape.project(axis);
        let (a, b) = (wall.a.dot(axis), wall.b.dot(axis));
        let (wlo, whi) = (a.min(b), a.max(b));
        if hi <= wlo || whi <= lo {
            return None;
        }
        let (depth, dir) = if shape.center.dot(axis) >= (wlo + whi) / 2.0 {
            (whi - lo, axis)
        } else {
            (hi - wlo, -axis)
        };
        let (end, joined) = if wall.a.dot(dir) > wall.b.dot(dir) {
            (wall.a, joined[0])
        } else {
            (wall.b, joined[1])
        };
        // Past an end only where the wall ends: the next piece is there.
        if depth < best.depth && !joined {
            let at = [end - dir * depth; 2];
            let slip = DVec2::ZERO;
            best = Met {
                dir,
                depth,
                at,
                slip,
            };
        }
    }
    Some(best)
}

/// Pushes the car out of another car's box and takes away the speed they
/// closed at: what the one loses the other gets, and each turns by where it
/// was hit. The box stays where it is, for its owner to move on.
pub fn resolve_box(car: &mut Car, other: &mut OtherBox) -> Option<Touch> {
    let OtherBox {
        center, yaw, spin, ..
    } = *other;
    let way = [car.took, 0.0].map(|ago| {
        let (at, yaw) = (center - other.vel * ago, yaw - spin * ago);
        let fwd = DVec2::new(-yaw.sin(), -yaw.cos());
        Footprint::new(xz(at), fwd, other.half_extents, CORNER)
    });
    let met = meet(&Footprint::way_of(car), &way, xz(car.body.vel - other.vel))?;
    let mut body = Body {
        pos: center,
        rot: DQuat::IDENTITY,
        vel: other.vel,
        spin: DVec3::Y * spin,
        mass: other.mass,
        // As a box that is as heavy all over.
        inertia: DVec3::splat(other.mass * other.half_extents.length_squared() / 3.0),
    };
    let high = bumpers(center.y, level(car));
    let mut touch = strike(car, Some(&mut body), &met, high);
    step_off(car, &mut touch, met.room());
    (other.vel, other.spin) = (body.vel, body.spin.y);
    Some(touch)
}

/// Pushes the car off what it `met`, and that the other way if it is a body
/// that moves, and tells how the car touched it, `high` over its ground point.
fn strike(car: &mut Car, other: Option<&mut Body>, met: &Met, high: [f64; 2]) -> Touch {
    let ground = level(car);
    let body = &mut car.body;
    let (n, p) = (flat(met.dir), met.middle(body));
    let own = body.point_velocity(p);
    let (v, push) = match other {
        None => (own, blow(own, n, false, |d| body.inverse_mass(p, d))),
        Some(other) => {
            let q = (p + flat(met.slip)).with_y(other.pos.y);
            let v = own - other.point_velocity(q);
            let gives = |d| body.inverse_mass(p, d) + other.inverse_mass(q, d);
            let push = blow(v, n, true, gives);
            other.apply_impulse(-push, q);
            (v, push)
        }
    };
    body.apply_impulse(push, p);
    Touch {
        at: met.at.map(|p| flat(p).with_y(ground)),
        dir: n,
        into: (-v.dot(n)).max(0.0),
        own: -own.dot(n),
        along: (v - n * v.dot(n)).with_y(0.0),
        impulse: push,
        high,
        broke: false,
    }
}

/// The push of a meeting at velocity `v`, with `n` the way off the other one:
/// it stops them, springs back a little, and rubs along by at most `FRICTION`
/// of that. `gives` tells how freely they move along a direction there, 1/kg.
/// Two cars `catch` in each other: the rub then holds what the push itself
/// would set sliding too, they no longer close after it whichever way they
/// turn, and never have more energy than before (A. Chatterjee and A. Ruina's
/// law of 1998). Walls and posts are smooth.
fn blow(v: DVec3, n: DVec3, catch: bool, gives: impl Fn(DVec3) -> f64) -> DVec3 {
    let vn = v.dot(n);
    if vn >= 0.0 || !vn.is_finite() {
        return DVec3::ZERO;
    }
    let t = n.cross(DVec3::Y);
    let (nn, tt) = (gives(n), gives(t));
    // How much a push along one of them moves it along the other.
    let nt = if catch {
        gives((n + t) / SQRT_2) - (nn + tt) / 2.0
    } else {
        0.0
    };
    let lean = nt / nn;
    let bounce = RESTITUTION / (1.0 - vn / CRUMPLE);
    let stop = -(1.0 + bounce) * vn / nn;
    // The rub that would end the slide too, or as much of it as holds.
    let mut rub = -(v.dot(t) - lean * vn) / (tt - lean * nt);
    if rub.abs() > FRICTION * (stop - lean * rub) {
        let way = rub.signum();
        rub = way * FRICTION * stop / (1.0 + way * FRICTION * lean);
    }
    n * (stop - lean * rub) + t * rub
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{DT, GROUND};
    use crate::{coupe90, Assists, Controls};

    /// The spec's box at the telemetry ground point, flat on the ground.
    fn corners(car: &Car) -> [DVec2; 4] {
        let t = car.telemetry();
        let spec = coupe90();
        let f3 = t.rot * DVec3::NEG_Z;
        let fwd = DVec2::new(f3.x, f3.z).normalize();
        let right = DVec2::new(-fwd.y, fwd.x);
        let center = DVec2::new(t.pos.x, t.pos.z) - fwd * spec.box_offset;
        let (w, l) = (spec.half_extents.x, spec.half_extents.y);
        [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
            .map(|(s, f)| center + right * (s * w) + fwd * (f * l))
    }

    #[test]
    fn wall_stops_car() {
        let wall = [Wall::tall(
            DVec2::new(-300.0, -30.0),
            DVec2::new(300.0, -30.0),
        )];
        for yaw in [0.0, 0.5] {
            let mut car = Car::new(coupe90(), DVec3::ZERO, yaw);
            car.roll(20.0, 2);
            let full = Controls {
                throttle: 1.0,
                ..Default::default()
            };
            let mut hit_at = None;
            for i in 0..240 {
                car.step(DT, &full, &Assists::OFF, &GROUND);
                resolve_static(&mut car, &wall);
                for c in corners(&car) {
                    assert!(c.y >= -30.0 - 1e-6, "yaw {yaw}: corner inside at {c}");
                    if c.y < -30.0 + 1e-3 && hit_at.is_none() {
                        hit_at = Some(i);
                    }
                }
                // The hit takes the speed into the wall away, bar a small bounce.
                if hit_at == Some(i) {
                    assert!(
                        car.telemetry().vel.z > -1.0,
                        "yaw {yaw}: {}",
                        car.telemetry().vel
                    );
                }
            }
            assert!(hit_at.is_some(), "yaw {yaw}: never reached the wall");
        }
    }

    #[test]
    fn a_barrier_holds_the_car_on_its_level_and_lets_it_pass_under() {
        let barrier = |y: f64| Wall {
            a: DVec2::new(-300.0, -30.0),
            b: DVec2::new(300.0, -30.0),
            base: y - 0.5,
            top: y + 1.0,
        };
        for (level, held) in [(0.0, true), (7.0, false)] {
            let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
            car.roll(20.0, 2);
            for _ in 0..240 {
                car.step(DT, &Controls::default(), &Assists::OFF, &GROUND);
                resolve_static(&mut car, &[barrier(level)]);
            }
            let z = car.telemetry().pos.z;
            assert_eq!(z > -30.0, held, "barrier at {level} m: car at z {z}");
        }
    }

    #[test]
    fn slides_along_a_wall() {
        // A building's west face; the car heads slightly right into it.
        let walls = [Wall::tall(DVec2::new(1.5, 10.0), DVec2::new(1.5, -80.0))];
        let mut car = Car::new(coupe90(), DVec3::ZERO, -0.1);
        car.roll(15.0, 2);
        let mut touched = false;
        for _ in 0..240 {
            car.step(DT, &Controls::default(), &Assists::OFF, &GROUND);
            resolve_static(&mut car, &walls);
            for c in corners(&car) {
                let inside = c.x > 1.5 + 1e-6 && c.y < 10.0 && c.y > -80.0;
                assert!(!inside, "corner inside at {c}");
                touched |= c.x > 1.5 - 1e-3;
            }
        }
        let t = car.telemetry();
        assert!(touched && t.pos.z < -40.0, "{} {}", t.pos, t.vel);
    }

    /// Where `into_post` stands the post, a second's drive from the car's front.
    fn post_z(speed: f64) -> f64 {
        -(2.3 + 0.25 + speed)
    }

    /// Coasts at `speed` for two seconds toward a post 0.25 m round at
    /// `post_z`, `offset` meters right of the car's middle line, checking
    /// at every step that the post stays out of the car.
    fn into_post(speed: f64, offset: f64) -> Car {
        let post = Post::standing(DVec3::new(offset, 0.0, post_z(speed)), 0.25, 5.0);
        let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
        car.roll(speed, (speed / 9.0).ceil().clamp(1.0, 5.0) as i8);
        // Clutch down, so the engine does not drive the car on after the hit.
        let coast = Controls {
            clutch: 1.0,
            ..Default::default()
        };
        for i in 0..120 {
            car.step(DT, &coast, &Assists::OFF, &GROUND);
            resolve_posts(&mut car, &[post]);
            let shape = Footprint::way_of(&car)[1];
            let d = post.at - shape.center;
            let local = DVec2::new(d.dot(shape.axes[0]), d.dot(shape.axes[1]));
            let gap = rounded(local, shape.half, post.radius).0;
            assert!(
                gap > -1e-6,
                "{speed} m/s, {offset} m: {gap} m in the post at step {i}"
            );
        }
        car
    }

    #[test]
    fn a_post_on_another_level_is_passed_by() {
        // A light pole in the car's way: on its level, on a deck over it,
        // and on the street under the deck it is on.
        for (foot, held) in [(0.0, true), (6.0, false), (-10.0, false)] {
            let pole = Post::standing(DVec3::new(0.0, foot, -30.0), 0.12, 9.0);
            let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
            car.roll(20.0, 2);
            for _ in 0..240 {
                car.step(DT, &Controls::default(), &Assists::OFF, &GROUND);
                resolve_posts(&mut car, &[pole]);
            }
            let z = car.telemetry().pos.z;
            assert_eq!(z > -30.0, held, "pole from {foot} m: car at z {z}");
        }
    }

    #[test]
    fn posts_stop_the_car_with_a_bounce_for_its_speed() {
        // About 5, 20, 60 and 100 mph, square on and a little off the middle.
        for speed in [2.0, 9.0, 27.0, 45.0] {
            for offset in [0.0, 0.5] {
                let t = into_post(speed, offset).telemetry();
                // Held short of the post, slowed to a crawl, or spun round
                // it sliding a little.
                assert!(
                    t.pos.z > post_z(speed) + 2.0,
                    "{speed} m/s, {offset} m: at {}",
                    t.pos
                );
                let crawl = 0.3 * speed.min(8.0) + offset * 0.15 * speed;
                assert!(t.speed < crawl, "{speed} m/s, {offset} m: {}", t.vel);
                // Square on, rolling back no faster than a light knock
                // springs back; hit fast off the middle, turned by it.
                let fwd = t.rot * DVec3::NEG_Z;
                let turned = fwd.x.atan2(-fwd.z).abs();
                if offset == 0.0 {
                    assert!(
                        t.vel.z > -0.05 && turned < 1e-3,
                        "{speed} m/s: {} turned {turned}",
                        t.vel
                    );
                } else if speed > 5.0 {
                    assert!(turned > 0.05, "{speed} m/s: turned {turned} rad");
                }
            }
        }
        // Harder hits spring back more, but less for each m/s.
        let back = |speed: f64| into_post(speed, 0.0).telemetry().vel.z;
        assert!(back(27.0) > back(9.0) && back(27.0) / 27.0 < back(9.0) / 9.0);
    }

    #[test]
    fn a_post_at_the_corner_turns_the_car_aside() {
        // The post's middle is 0.1 m outside the car's right side.
        for speed in [9.0, 27.0, 45.0] {
            let car = into_post(speed, 1.0);
            let t = car.telemetry();
            assert!(t.pos.z < post_z(speed), "{speed} m/s: held at {}", t.pos);
            assert!(
                t.pos.x < -0.1,
                "{speed} m/s: not pushed aside, at {}",
                t.pos
            );
            assert!(t.speed > 0.3 * speed, "{speed} m/s: slowed to {}", t.speed);
        }
    }

    #[test]
    fn a_touch_tells_where_it_was_and_how_hard() {
        let spec = coupe90();
        let nose = spec.box_offset - spec.half_extents.y;
        // At 10 m/s, its nose a centimeter into each of them.
        let meet = |hit: &dyn Fn(&mut Car) -> Option<Touch>| {
            let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
            car.body.vel = DVec3::NEG_Z * 10.0;
            (hit(&mut car).expect("a touch"), car.telemetry())
        };
        let near = |a: DVec3, b: DVec3| assert!(a.distance(b) < 0.03, "{a} is not {b}");
        let wall = Wall {
            a: DVec2::new(-9.0, nose + 0.01),
            b: DVec2::new(9.0, nose + 0.01),
            base: -0.5,
            top: 1.0,
        };
        let (touch, t) = meet(&|car| resolve_static(car, &[wall]));
        // Along all of its nose, as the car has it too.
        let ends = touch.at.map(|p| p.x.abs());
        assert!(ends.iter().all(|x| (x - spec.half_extents.x).abs() < 1e-6));
        near(touch.middle(), DVec3::new(0.0, 0.0, nose));
        let [place, dir] = touch.on(&t);
        near(place, DVec3::new(0.0, 0.0, nose));
        near(dir, DVec3::Z);
        assert!((touch.into - 10.0).abs() < 1e-9 && (touch.own - 10.0).abs() < 1e-9);
        near(touch.along, DVec3::ZERO);
        let push = (touch.impulse / spec.mass).z;
        assert!((10.0..12.0).contains(&push), "{push} m/s");
        assert!(touch.high == [0.0, 1.0] && !touch.broke);
        // Of two poles, the one it runs into, not the one beside it.
        let pole = |x: f64, z: f64| Post::standing(DVec3::new(x, 0.0, z), 0.1, 9.0);
        let beside = pole(spec.half_extents.x + 0.099, 0.0);
        let ahead = pole(0.4, nose - 0.09);
        let (touch, _) = meet(&|car| {
            let (post, touch) = resolve_posts(car, &[beside, ahead])?;
            assert_eq!(post, ahead);
            Some(touch)
        });
        near(touch.middle(), DVec3::new(0.4, 0.0, nose));
        assert_eq!(touch.high, [0.0, ROOF]);
        // A car that runs into its tail: that one's doing.
        let (touch, _) = meet(&|car| {
            let mut other = OtherBox {
                center: DVec3::Z * (spec.box_offset + 2.0 * spec.half_extents.y - 0.01),
                yaw: 0.0,
                half_extents: spec.half_extents,
                vel: DVec3::NEG_Z * 14.0,
                spin: 0.0,
                mass: spec.mass,
            };
            resolve_box(car, &mut other)
        });
        near(touch.dir, DVec3::NEG_Z);
        assert!((touch.into - 4.0).abs() < 1e-9 && (touch.own + 10.0).abs() < 1e-9);
        assert_eq!(touch.high, BUMPERS);
    }

    /// A car at `mph` runs into the tail of a box like it that goes the same
    /// way at `theirs`, `off` m to its right, a share `at` of a step before
    /// that step ends. Both a step later.
    fn into_tail(mph: f64, theirs: f64, off: f64, at: f64) -> (Car, OtherBox) {
        const MPH: f64 = 0.44704;
        let spec = coupe90();
        let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
        car.roll(mph * MPH, 5);
        let closing = (mph - theirs) * MPH;
        let gap = 2.0 * spec.half_extents.y + closing * DT * (1.0 - at);
        let vel = DVec3::NEG_Z * theirs * MPH;
        let mut other = OtherBox {
            center: DVec3::new(off, 0.0, spec.box_offset - gap) - vel * DT,
            yaw: 0.0,
            half_extents: spec.half_extents,
            vel,
            spin: 0.0,
            mass: spec.mass,
        };
        let coast = Controls {
            clutch: 1.0,
            ..Default::default()
        };
        for _ in 0..2 {
            car.step(DT, &coast, &Assists::OFF, &GROUND);
            other.center += other.vel * DT;
            resolve_box(&mut car, &mut other);
        }
        (car, other)
    }

    #[test]
    fn a_light_touch_is_as_light_at_any_speed() {
        const MPH: f64 = 0.44704;
        for (mph, theirs) in [(30.0, 25.0), (65.0, 60.0), (120.0, 115.0), (170.0, 165.0)] {
            for at in [0.05, 0.4, 0.9] {
                let (car, other) = into_tail(mph, theirs, 0.0, at);
                let lost = mph + car.body.vel.z / MPH;
                let won = -other.vel.z / MPH - theirs;
                let told = format!("{mph} into {theirs} mph, {at} of a step in: {lost} {won}");
                // They share the 5 mph they closed at, bar a small bounce,
                // and go straight on.
                assert!(
                    (2.0..4.0).contains(&lost) && (2.0..4.0).contains(&won),
                    "{told}"
                );
                let turning = car.body.spin.y.abs().max(other.spin.abs());
                assert!(turning < 0.01, "{told}, turning {turning} rad/s");
            }
        }
    }

    #[test]
    fn what_a_fast_car_runs_into_stops_it_whenever_in_a_step_they_meet() {
        const MPH: f64 = 0.44704;
        // Into a standing car with half its nose, and with a third of it.
        for (mph, off) in [(65.0, 0.9), (120.0, 0.9), (170.0, 0.9), (170.0, 1.2)] {
            let after = [0.02, 0.2, 0.4, 0.6, 0.8, 0.98].map(|at| {
                let (car, other) = into_tail(mph, 0.0, off, at);
                [
                    car.body.vel.z,
                    car.body.vel.x,
                    car.body.spin.y,
                    other.vel.z,
                    other.spin,
                ]
            });
            let ahead = -after[0][0] / MPH;
            assert!(
                ahead < 0.55 * mph,
                "{mph} mph, {off} m aside: goes on at {ahead}"
            );
            for k in 0..5 {
                let all = after.map(|a| a[k]);
                let (lo, hi) = all
                    .iter()
                    .fold((f64::MAX, f64::MIN), |(l, h), &x| (l.min(x), h.max(x)));
                // Its tires pull on it for up to a step after.
                assert!(hi - lo < 0.4, "{mph} mph, {off} m aside: {k} is {all:?}");
            }
        }
    }

    #[test]
    fn shoves_another_car() {
        let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
        car.roll(10.0, 2);
        let mut other = OtherBox {
            center: DVec3::new(0.0, 0.7, -8.0),
            yaw: 0.0,
            half_extents: DVec2::new(0.9, 2.3),
            vel: DVec3::ZERO,
            spin: 0.0,
            mass: 1500.0,
        };
        let mut pushed = DVec3::ZERO;
        for _ in 0..60 {
            car.step(DT, &Controls::default(), &Assists::OFF, &GROUND);
            if let Some(touch) = resolve_box(&mut car, &mut other) {
                pushed -= touch.impulse;
            }
            other.center += other.vel * DT;
            let gap = (car.telemetry().pos.z + 0.04 - 2.26) - (other.center.z + 2.3);
            assert!(gap > -1e-6, "overlap {gap}");
        }
        assert!(pushed.z < -5000.0, "{pushed}");
        assert!(other.vel.z < -3.0 && (other.vel.z * other.mass - pushed.z).abs() < 1e-6);
        assert!(car.telemetry().vel.z > other.vel.z - 0.5);
    }

    #[test]
    fn a_car_wedged_between_barriers_settles_and_drives_out() {
        // Barriers in pieces, as a deck's are, either side of z.
        for gap in [3.3, 3.6, 4.0] {
            let walls: Vec<Wall> = (-40..40)
                .flat_map(|k| [-gap, gap].map(|x| (x / 2.0, f64::from(k) * 1.75)))
                .map(|(x, z)| Wall {
                    a: DVec2::new(x, z),
                    b: DVec2::new(x, z + 1.75),
                    base: -0.5,
                    top: 1.0,
                })
                .collect();
            for deg in [10.0, 25.0, 40.0, 60.0, 90.0_f64] {
                for gear in [1, -1] {
                    let at = format!("{gap} m apart, {deg} degrees, gear {gear}");
                    let mut car = Car::new(coupe90(), DVec3::ZERO, deg.to_radians());
                    let mut run = vec![DVec3::ZERO];
                    for i in 0..300 {
                        let c = Controls {
                            throttle: 1.0,
                            gear: Some(if i < 10 { 0 } else { gear }),
                            ..Default::default()
                        };
                        car.step(DT, &c, &Assists::default(), &GROUND);
                        resolve_static(&mut car, &walls);
                        run.push(car.telemetry().pos);
                    }
                    let last = &run[240..];
                    let path: f64 = last.windows(2).map(|w| w[0].distance(w[1])).sum();
                    let net = last[0].distance(last[60]);
                    assert!(path < net + 0.05, "shakes {at}: {path} m for {net} m");
                    assert!(run.iter().all(|p| p.y < 0.05), "climbs {at}");
                    // Longer than the gap, it cannot stand square across it.
                    let shape = Footprint::way_of(&car)[1];
                    if deg < 90.0 {
                        let out = shape.center.x.abs() + shape.reach(DVec2::X) - gap / 2.0;
                        assert!(out < 0.01, "through the barrier {at}: {out} m");
                        assert!(net > 0.2, "stuck {at}: {net} m");
                    }
                }
            }
        }
    }
}
