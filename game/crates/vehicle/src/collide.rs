//! Pushing the car out of building walls, posts and other cars, and telling
//! how it touched them.

use crate::body::Body;
use crate::{Car, Telemetry};
use glam::{DQuat, DVec2, DVec3};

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
    pub mass: f64,
}

/// Share of the speed into a hit that springs back at a touch; harder hits
/// crumple more and spring back less, half as much at `CRUMPLE` m/s.
const RESTITUTION: f64 = 0.3;
const CRUMPLE: f64 = 8.0;
/// Seen from above, a car's corners are rounded this much, m, so a post
/// at a corner turns it aside rather than catching it.
const CORNER: f64 = 0.3;
const FRICTION: f64 = 0.4;
/// Another body hits no harder than one moving this fast, m/s, whatever
/// speed it is given.
const MAX_OTHER: f64 = 40.0;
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

/// A box on the ground plane: center, right and forward axes, half extents.
struct Footprint {
    center: DVec2,
    axes: [DVec2; 2],
    half: DVec2,
}

impl Footprint {
    /// The spec's box at the ground point `Telemetry::pos` reports.
    fn of_car(car: &Car) -> Self {
        let rot = car.body.rot;
        let ground = car.body.pos - rot * DVec3::Y * car.spec.cg_height;
        let fwd = xz(rot * DVec3::NEG_Z).normalize();
        Self {
            center: xz(ground) - fwd * car.spec.box_offset,
            axes: [fwd.perp(), fwd],
            half: car.spec.half_extents,
        }
    }

    fn corners(&self) -> [DVec2; 4] {
        let [r, f] = [self.axes[0] * self.half.x, self.axes[1] * self.half.y];
        [-r - f, -r + f, r - f, r + f].map(|c| self.center + c)
    }

    fn project(&self, axis: DVec2) -> (f64, f64) {
        let c = self.center.dot(axis);
        let r =
            self.half.x * self.axes[0].dot(axis).abs() + self.half.y * self.axes[1].dot(axis).abs();
        (c - r, c + r)
    }
}

/// How the car met something.
struct Met {
    /// The way off it, and how far to go along that for room.
    dir: DVec2,
    depth: f64,
    /// From where to where on the car, as it stands now.
    at: [DVec2; 2],
}

impl Met {
    fn room(&self) -> DVec3 {
        flat(self.dir) * self.depth
    }

    /// The middle of where they touched, level with the car's `body`.
    fn middle(&self, body: &Body) -> DVec3 {
        flat(self.at[0].midpoint(self.at[1])).with_y(body.pos.y)
    }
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
            let shape = Footprint::of_car(car);
            let Some(met) = wall_contact(&shape, wall, joined, xz(car.start)) else {
                continue;
            };
            clear &= met.depth < 1e-3;
            let mut touch = strike(car, &met, None, touched(wall.base, wall.top, ground));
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
    let shape = Footprint::of_car(car);
    // The footprint's middle when the step began.
    let start = shape.center + xz(car.start - car.body.pos);
    let met = post_contact(&shape, post, start)?;
    let mut touch = strike(car, &met, None, touched(post.base, post.top, ground));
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
fn wall_contact(
    shape: &Footprint,
    wall: &Wall,
    joined: [bool; 2],
    came_from: DVec2,
) -> Option<Met> {
    let along = wall.b - wall.a;
    if along.length_squared() < 1e-12 {
        return None;
    }
    let n = along.perp().normalize();
    let side = if (came_from - wall.a).dot(n) >= 0.0 {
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
            best = Met { dir, depth, at };
        }
    }
    Some(best)
}

/// Separates the car from another car's box, sharing the push and the
/// impulse by mass: the other car gets as much as the touch tells of, the
/// other way.
pub fn resolve_box(car: &mut Car, other: &mut OtherBox) -> Option<Touch> {
    let a = Footprint::of_car(car);
    let fwd = DVec2::new(-other.yaw.sin(), -other.yaw.cos());
    let b = Footprint {
        center: xz(other.center),
        axes: [fwd.perp(), fwd],
        half: other.half_extents,
    };
    let mut best: Option<(f64, DVec2)> = None;
    for axis in a.axes.into_iter().chain(b.axes) {
        let ((alo, ahi), (blo, bhi)) = (a.project(axis), b.project(axis));
        let overlap = ahi.min(bhi) - alo.max(blo);
        if overlap <= 0.0 {
            return None;
        }
        let dir = if (a.center - b.center).dot(axis) >= 0.0 {
            axis
        } else {
            -axis
        };
        if best.is_none_or(|(d, _)| overlap < d) {
            best = Some((overlap, dir));
        }
    }
    let (depth, dir) = best?;
    let deepest = |corners: [DVec2; 4], sign: f64| {
        corners
            .into_iter()
            .max_by(|p, q| (p.dot(dir) * sign).total_cmp(&(q.dot(dir) * sign)))
    };
    let point = (deepest(a.corners(), -1.0)? + deepest(b.corners(), 1.0)?) / 2.0;
    let at = [point; 2];
    let met = Met { dir, depth, at };
    let [low, high] = BUMPERS.map(|h| h + other.center.y);
    let high = touched(low, high, level(car));
    let mut touch = strike(car, &met, Some(other), high);
    let share = other.mass / (other.mass + car.spec.mass);
    step_off(car, &mut touch, met.room() * share);
    other.center -= met.room() * (1.0 - share);
    other.vel -= touch.impulse / other.mass;
    Some(touch)
}

/// Applies a bouncing, rubbing push to the car where it `met` something, or
/// the `other` car, and tells how it touched that, `high` over its ground
/// point.
fn strike(car: &mut Car, met: &Met, other: Option<&OtherBox>, high: [f64; 2]) -> Touch {
    let ground = level(car);
    let body = &mut car.body;
    let (n, p) = (flat(met.dir), met.middle(body));
    let (theirs, gives) = other.map_or((DVec3::ZERO, 0.0), |o| {
        (o.vel.clamp_length_max(MAX_OTHER), 1.0 / o.mass)
    });
    let own = body.point_velocity(p);
    let v = own - theirs;
    let vn = v.dot(n);
    let slide = (v - n * vn).with_y(0.0);
    let mut push = DVec3::ZERO;
    if vn < 0.0 && vn.is_finite() {
        let bounce = RESTITUTION / (1.0 - vn / CRUMPLE);
        let j = -(1.0 + bounce) * vn / (body.inverse_mass(p, n) + gives);
        push = n * j;
        if slide.length() > 1e-9 {
            let t = slide.normalize();
            let k = body.inverse_mass(p, t) + gives;
            push -= t * (FRICTION * j).min(slide.length() / k);
        }
        body.apply_impulse(push, p);
    }
    Touch {
        at: met.at.map(|p| flat(p).with_y(ground)),
        dir: n,
        into: (-vn).max(0.0),
        own: -own.dot(n),
        along: slide,
        impulse: push,
        high,
        broke: false,
    }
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
            let shape = Footprint::of_car(&car);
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
                mass: spec.mass,
            };
            resolve_box(car, &mut other)
        });
        near(touch.dir, DVec3::NEG_Z);
        assert!((touch.into - 4.0).abs() < 1e-9 && (touch.own + 10.0).abs() < 1e-9);
        assert_eq!(touch.high, BUMPERS);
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
                    let across = Footprint::of_car(&car).project(DVec2::X);
                    if deg < 90.0 {
                        let out = across.1.max(-across.0) - gap / 2.0;
                        assert!(out < 0.01, "through the barrier {at}: {out} m");
                        assert!(net > 0.2, "stuck {at}: {net} m");
                    }
                }
            }
        }
    }
}
