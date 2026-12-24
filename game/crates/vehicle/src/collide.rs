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
    /// The push a car takes that breaks it off, N·s, as one does that runs
    /// into it faster than [`SNAPS`]; none where it holds whatever hits it.
    pub gives: Option<f64>,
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
            gives: None,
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
/// Two no deeper in each other than this, m, only touch.
const GRAZE: f64 = 0.001;
/// With less than this of the one in the other's way, m, they clip each other.
const CLIPS: f64 = 0.3;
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
/// Times the walls push on a car that they push into each other, and how deep
/// in one it may be left, m.
const PASSES: usize = 12;
const STUCK: f64 = 0.05;
/// What gives way breaks off when a car runs into it faster than this, m/s:
/// 15 mph.
pub const SNAPS: f64 = 6.7;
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

    /// A post's, which is all rounding.
    fn of_post(at: DVec2, radius: f64) -> Self {
        Self::new(at, DVec2::NEG_Y, DVec2::splat(radius), radius)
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

    /// The same with its corners rounded.
    fn extent(&self, axis: DVec2) -> f64 {
        self.core().reach(axis) + self.round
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
    // As far as any point of the one can have come nearer the other by
    // turning, and by going on.
    let turned = |w: &[Footprint; 2]| w[1].axes[1].distance(w[0].axes[1]) * w[1].half.length();
    let turn = turned(a) + turned(b);
    let went = (a[1].center - a[0].center) - (b[1].center - b[0].center);
    let size = a[1].half.length() + b[1].half.length();
    if a[1].center.distance(b[1].center) > size + went.length() + turn {
        return None;
    }
    let at = |t: f64| (Footprint::on_way(a, t), Footprint::on_way(b, t));
    let near = |t: f64| {
        let (a, b) = at(t);
        apart(&a, &b)
    };
    let mut t = 0.0;
    if near(1.0).0 >= 0.0 {
        // Clear of each other now, they may have cut each other's corners on
        // the way: on to where they can touch at the soonest, until they do.
        let mut cut = false;
        for _ in 0..20 {
            let (gap, dir) = near(t);
            cut = t > 0.0 && gap < 1e-6;
            let next = t + gap / (turn - went.dot(dir));
            if cut || !(0.0..=1.0).contains(&next) {
                break;
            }
            t = next;
        }
        if !cut {
            return None;
        }
    } else if near(0.0).0 < -GRAZE {
        // Deep in each other before this step, they are as they are now.
        t = 1.0;
    } else {
        let mut into = 1.0;
        for _ in 0..20 {
            let middle = (t + into) / 2.0;
            if near(middle).0 > 0.0 {
                t = middle;
            } else {
                into = middle;
            }
        }
    }
    let (then_a, then_b) = at(t);
    let dir = apart(&then_a, &then_b).1;
    // The less of the one is in the other's way, the more the push points
    // aside: what only clips a corner crumples there and slips by.
    let aside = vel.normalize_or(dir.perp()).perp();
    let aside = aside * aside.dot(dir).signum();
    let off = (then_a.center - then_b.center).dot(aside).abs();
    let over = then_a.extent(aside) + then_b.extent(aside) - off;
    let dir = aside
        .lerp(dir, (over / CLIPS).clamp(0.0, 1.0))
        .normalize_or(dir);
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
    // Between the two outlines, which are apart along a push turned aside.
    let front = (then_a.center + then_b.center).dot(dir);
    let front = (front - then_a.extent(dir) + then_b.extent(dir)) / 2.0;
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
    let ramps = walls.len();
    walls.extend(met);
    let joined: Vec<[bool; 2]> = walls
        .iter()
        .map(|w| [w.a, w.b].map(|end| walls.iter().any(|o| w.runs_on(o, end))))
        .collect();
    let mut hardest = None;
    let mut pushed = (car.body.pos, car.body.rot);
    for pass in 0..PASSES {
        let mut clear = true;
        for (i, (wall, &joined)) in walls.iter().zip(&joined).enumerate() {
            let Some(mut met) = wall_contact(car, wall, joined) else {
                continue;
            };
            clear &= met.depth < 1e-3;
            let at = met.at;
            if i < ramps {
                // Nothing one sees: it leads the car past, and does not spin it.
                met.at = [xz(car.body.pos); 2];
            }
            let mut touch = strike(car, None, &met, touched(wall.base, wall.top, ground));
            touch.at = at.map(|p| flat(p).with_y(ground));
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
    // No way to turn makes room: it stays put instead of shaking, and where
    // the step began if a fast one is deep in a wall there.
    (car.body.pos, car.body.rot) = pushed;
    let met = walls.iter().zip(&joined);
    let deep = met.filter_map(|(wall, &joined)| Some(wall_contact(car, wall, joined)?.depth));
    if deep.fold(0.0, f64::max) > STUCK {
        (car.body.pos, car.body.rot) = car.start;
    }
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
/// and takes away the speed into it. One that gives way only knocks a fast
/// car, which then drives on over it. One wholly above or below the car is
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
    if !post.meets(ground) || car.broken.contains(&post.at) {
        return None;
    }
    let stands = [Footprint::of_post(post.at, post.radius); 2];
    let met = meet(&Footprint::way_of(car), &stands, xz(car.body.vel))?;
    let (vel, spin) = (car.body.vel, car.body.spin);
    let mut touch = strike(car, None, &met, touched(post.base, post.top, ground));
    if let Some(gives) = post.gives.filter(|_| touch.into > SNAPS) {
        // It takes that much of the car's speed and is out of its way.
        let share = (gives / touch.impulse.length()).min(1.0);
        car.body.vel = vel.lerp(car.body.vel, share);
        car.body.spin = spin.lerp(car.body.spin, share);
        (touch.impulse, touch.broke) = (touch.impulse * share, true);
        car.broken.rotate_right(1);
        car.broken[0] = post.at;
    } else {
        step_off(car, &mut touch, met.room());
    }
    Some(touch)
}

/// How the car met one wall, whose ends `a` and `b` are `joined` to a wall
/// that carries it on: its face, or its end where the car ran past that.
fn wall_contact(car: &Car, wall: &Wall, joined: [bool; 2]) -> Option<Met> {
    let way = Footprint::way_of(car);
    let shape = &way[1];
    let long = wall.a.distance(wall.b);
    let along = (wall.b - wall.a).normalize_or_zero();
    let n = along.perp();
    let side = if (xz(car.start.0) - wall.a).dot(n) >= 0.0 {
        n
    } else {
        -n
    };
    let past = |p: DVec2| (wall.a - p).dot(side);
    let corners = shape.corners();
    let depth = corners.into_iter().map(past).fold(f64::MIN, f64::max);
    let beside = |axis: DVec2| {
        let (c, r) = (shape.center.dot(axis), shape.reach(axis));
        let (a, b) = (wall.a.dot(axis), wall.b.dot(axis));
        c + r <= a.min(b) || a.max(b) <= c - r
    };
    if long < 1e-6 || depth <= 0.0 || shape.axes.into_iter().any(beside) {
        return None;
    }
    // Where along the wall its front was as it came over the wall's line.
    let into = (way[0].center - shape.center).dot(side);
    let over = if into > depth {
        1.0 - depth / into
    } else {
        0.0
    };
    let front = Footprint::on_way(&way, over).core().corners();
    let (mut then, mut now) = ([f64::MAX, f64::MIN], [f64::MAX, f64::MIN]);
    // A face that meets the wall square-on touches with both its corners.
    for i in (0..4).filter(|&i| past(corners[i]) > depth - 0.02) {
        for (x, corner) in [(&mut then, front[i]), (&mut now, corners[i])] {
            let at = (corner - wall.a).dot(along);
            *x = [x[0].min(at), x[1].max(at)];
        }
    }
    if then[1] < 0.0 && !joined[0] || then[0] > long && !joined[1] {
        let end = if then[1] < 0.0 { wall.a } else { wall.b };
        return meet(&way, &[Footprint::of_post(end, 0.0); 2], xz(car.body.vel));
    }
    Some(Met {
        dir: side,
        depth,
        at: now.map(|x| wall.a + along * x.clamp(0.0, long) - side * depth),
        slip: DVec2::ZERO,
    })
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

/// As [`resolve_box`], for two cars, which both make room by the other's share
/// of their masses, and how each of them touched the other. Two on different
/// levels pass.
pub fn resolve_cars(a: &mut Car, b: &mut Car) -> Option<[Touch; 2]> {
    let up = [level(a), level(b)];
    if (up[0] - up[1]).abs() >= ROOF {
        return None;
    }
    let vel = xz(a.body.vel - b.body.vel);
    let met = meet(&Footprint::way_of(a), &Footprint::way_of(b), vel)?;
    let mut touch = strike(a, Some(&mut b.body), &met, bumpers(up[1], up[0]));
    let share = b.body.mass / (a.body.mass + b.body.mass);
    step_off(a, &mut touch, met.room() * share);
    b.body.pos -= met.room() * (1.0 - share);
    let off = flat(met.slip) - met.room();
    let back = Touch {
        at: touch.at.map(|p| (p + off).with_y(up[1])),
        dir: -touch.dir,
        own: touch.into - touch.own,
        along: -touch.along,
        impulse: -touch.impulse,
        high: bumpers(up[0], up[1]),
        ..touch
    };
    Some([touch, back])
}

/// Whether two cars stand in each other.
pub fn overlap(a: &Car, b: &Car) -> bool {
    let [p, q] = [a, b].map(|car| Footprint::way_of(car)[1]);
    (level(a) - level(b)).abs() < ROOF && apart(&p, &q).0 < 0.0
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
            let stands = Footprint::of_post(post.at, post.radius);
            let gap = apart(&Footprint::way_of(&car)[1], &stands).0;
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
                    t.pos.z > post_z(speed) + 1.9,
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

    /// A car that coasts straight on at `mph` past a building to its right,
    /// whose near corner stands `over` m into its way, a few steps after it
    /// got there, a share `at` of a step before one ended.
    fn past_a_corner(mph: f64, over: f64, at: f64) -> Car {
        const MPH: f64 = 0.44704;
        let spec = coupe90();
        let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
        car.roll(mph * MPH, 5);
        let nose = spec.box_offset - spec.half_extents.y;
        let corner = DVec2::new(
            spec.half_extents.x - over,
            nose - mph * MPH * DT * (2.0 - at),
        );
        let walls = [
            Wall::tall(corner, corner + DVec2::new(20.0, 0.0)),
            Wall::tall(corner, corner - DVec2::new(0.0, 60.0)),
        ];
        let coast = Controls {
            clutch: 1.0,
            ..Default::default()
        };
        for _ in 0..5 {
            car.step(DT, &coast, &Assists::OFF, &GROUND);
            resolve_static(&mut car, &walls);
        }
        car
    }

    #[test]
    fn a_fast_car_does_not_slip_by_the_corner_of_a_building() {
        const MPH: f64 = 0.44704;
        for mph in [30.0, 65.0, 120.0, 170.0] {
            // Square on with a part of its nose it is stopped and turned; a
            // corner it only clips turns it aside.
            for (over, keeps) in [(0.6, [-0.1, 0.2]), (1.2, [-0.1, 0.2]), (0.05, [0.9, 1.0])] {
                let ahead = [0.02, 0.3, 0.5, 0.7, 0.98].map(|at| {
                    let car = past_a_corner(mph, over, at);
                    -car.body.vel.z / MPH / mph
                });
                println!("{mph} mph, {over} m of it: keeps {ahead:.2?}");
                assert!(
                    ahead.iter().all(|a| (keeps[0]..keeps[1]).contains(a)),
                    "{mph} mph, {over} m of it: keeps {ahead:.2?} of its speed"
                );
            }
        }
    }

    #[test]
    fn what_gives_way_breaks_off_and_lets_the_car_by() {
        // Three in a row, 3 m apart, 0.5 m right of its middle.
        let meters = [0.0, 3.0, 6.0].map(|z| Post {
            gives: Some(800.0),
            ..Post::standing(DVec3::new(0.5, 0.0, -20.0 - z), 0.07, 2.5)
        });
        for (speed, breaks) in [(5.0, false), (10.0, true), (27.0, true), (76.0, true)] {
            let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
            car.roll(speed, (speed / 9.0).ceil().clamp(1.0, 5.0) as i8);
            let coast = Controls {
                clutch: 1.0,
                ..Default::default()
            };
            let mut broke = Vec::new();
            for _ in 0..(30.0 / speed / DT) as usize {
                car.step(DT, &coast, &Assists::OFF, &GROUND);
                for post in &meters {
                    let touch = resolve_post(&mut car, post);
                    if let Some(touch) = touch.filter(|t| t.broke) {
                        assert!(touch.impulse.length() < 800.1, "{touch:?}");
                        broke.push(post.at.y);
                    }
                }
            }
            let t = car.telemetry();
            if breaks {
                // Each once, and the car goes on nearly as fast.
                assert_eq!(broke, [-20.0, -23.0, -26.0], "at {speed} m/s");
                assert!(t.speed > speed - 2.5, "{speed} m/s: slowed to {}", t.speed);
                assert!(t.pos.z < -24.0, "{speed} m/s: at {}", t.pos);
            } else {
                // Slowly it is as solid as a pole.
                assert!(broke.is_empty() && t.pos.z > -20.0, "at {}", t.pos);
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
