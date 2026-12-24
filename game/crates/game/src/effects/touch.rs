//! Where a car's body drags along something or runs into it. The physics
//! keeps its hits to itself, so they are worked out again here from where the
//! walls stand and how the car's speed jumped.
// shortcut: hits are guessed from the outside; make [`Scrape`]s from the
// physics' own record of them once it gives one.

use crate::ground::WorldGround;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_traffic::Vehicle;
use pitstop_vehicle::{
    collide::{Post, Wall},
    CarSpec, Telemetry,
};

/// A car's body as it drags along something or runs into it in a step.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Scrape {
    /// From where to where it touches; one place at a corner.
    pub at: [DVec3; 2],
    /// The height of the ground there, m.
    pub floor: f64,
    /// The level way from what it touches to the body.
    pub off: Vec3,
    /// How the body goes along it, m/s.
    pub along: Vec3,
    /// The change of speed if it was a hit, m/s, else zero.
    pub knock: f32,
}

/// Something this close to the body touches it, m: a hit throws the body off
/// it, and the push out of a wall leaves it right there.
const TOUCH: f64 = 0.03;
const HIT: f64 = 0.25;
/// A level change of speed beyond this is a hit, m/s², as the sound has it.
const JOLT: f64 = 30.0;
/// A car slower than this, m/s, only leans on what it touches.
const SLOW: f64 = 2.0;
/// How far from the car's middle to look, m.
const REACH: f64 = 6.0;
/// Trees are this thick, between poles and parked cars, m, and give no sparks.
const TRUNK: std::ops::Range<f64> = 0.14..0.6;
/// How high on the body it touches at most, m.
const HIGH: f64 = 0.5;

/// The corners of a box as (x, z), in order round it.
fn corners(middle: DVec2, fwd: DVec2, half: DVec2) -> [DVec2; 4] {
    let (side, ahead) = (fwd.perp() * half.x, fwd * half.y);
    [ahead - side, ahead + side, side - ahead, -side - ahead].map(|c| middle + c)
}

/// What a car of `spec` touched in the step of `dt` s from `before` to `now`,
/// with these other `cars` about.
pub fn touch(
    world: &WorldGround,
    cars: &[Vehicle],
    spec: &CarSpec,
    steps: [&Telemetry; 2],
    dt: f64,
) -> Option<Scrape> {
    let at = steps[1].pos;
    let hit = knock(steps).length() > JOLT * dt;
    if !hit && steps[1].speed < SLOW {
        return None;
    }
    let mut walls = world.walls_near(at.x, at.z, REACH);
    // Another car is four walls as high as its doors.
    for car in cars.iter().filter(|c| c.pos.distance(at) < 2.0 * REACH) {
        let fwd = DVec2::new(-car.yaw.sin(), -car.yaw.cos());
        let half = DVec2::new(car.width.into(), car.length.into()) / 2.0;
        let corners = corners(DVec2::new(car.pos.x, car.pos.z), fwd, half);
        walls.extend((0..4).map(|k| Wall {
            a: corners[k],
            b: corners[(k + 1) % 4],
            base: car.pos.y,
            top: car.pos.y + 0.8,
        }));
    }
    let posts = if hit {
        world.posts_near(at.x, at.z, REACH)
    } else {
        Vec::new()
    };
    find(&walls, &posts, spec, steps, hit)
}

/// The level change of the car's speed over a step, m/s.
fn knock([before, now]: [&Telemetry; 2]) -> DVec2 {
    flat(now.vel - before.vel)
}

fn flat(v: DVec3) -> DVec2 {
    DVec2::new(v.x, v.z)
}

/// Which of `walls` and `posts` the car touches, and where.
fn find(
    walls: &[Wall],
    posts: &[Post],
    spec: &CarSpec,
    [before, now]: [&Telemetry; 2],
    hit: bool,
) -> Option<Scrape> {
    let fwd = flat(now.rot * DVec3::NEG_Z).normalize_or_zero();
    let middle = flat(now.pos) - fwd * spec.box_offset;
    let near = if hit { HIT } else { TOUCH };
    let own = corners(middle, fwd, spec.half_extents);
    let ground = now.pos.y;

    // Of the body's corners those at a wall; or, against a wall's end or a
    // post, the place on the body nearest it.
    let walls = walls.iter().filter(|w| w.meets(ground));
    let along_wall = walls.clone().find_map(|w| {
        let line = w.b - w.a;
        let (length, line) = (line.length(), line.normalize_or_zero());
        let off = line.perp() * (middle - w.a).dot(line.perp()).signum();
        let mut at = own.into_iter().filter(|c| {
            let c = *c - w.a;
            (-0.2..near).contains(&c.dot(off)) && (0.0..length).contains(&c.dot(line))
        });
        let first = at.next()?;
        Some(([first, at.last().unwrap_or(first)], off, w.top))
    });
    let ends = walls.flat_map(|w| [(w.a, 0.0, w.top), (w.b, 0.0, w.top)]);
    let posts = posts.iter().filter(|p| p.meets(ground));
    let posts = posts.filter(|p| !TRUNK.contains(&p.radius));
    let mut points = ends.chain(posts.map(|p| (p.at, p.radius, p.top)));
    let ([a, b], off, top) = along_wall.or_else(|| {
        points.find_map(|(p, radius, top)| {
            let to = p - middle;
            let side = to
                .dot(fwd.perp())
                .clamp(-spec.half_extents.x, spec.half_extents.x);
            let ahead = to.dot(fwd).clamp(-spec.half_extents.y, spec.half_extents.y);
            let on = middle + fwd.perp() * side + fwd * ahead;
            let gap = on.distance(p) - radius;
            (gap < near).then(|| ([on; 2], (on - p).normalize_or(-to.normalize_or_zero()), top))
        })
    })?;

    let vel = flat(if hit { before.vel } else { now.vel });
    let along = vel - off * vel.dot(off);
    let high = ground + (top - ground - 0.05).clamp(0.1, HIGH);
    let level = |v: DVec2| Vec3::new(v.x as f32, 0.0, v.y as f32);
    Some(Scrape {
        at: [a, b].map(|p| DVec3::new(p.x, high, p.y)),
        floor: ground,
        off: level(off),
        along: level(along),
        knock: if hit {
            knock([before, now]).length() as f32
        } else {
            0.0
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_core::ground::FlatGround;
    use pitstop_vehicle::{collide, coupe90, Assists, Car, Controls};

    const DT: f64 = 1.0 / 60.0;

    /// The touches of a car that drives north at about 12 m/s, turning a
    /// little right, with these walls and posts about.
    fn drive(walls: Vec<Wall>, posts: Vec<Post>) -> Vec<Scrape> {
        let spec = coupe90();
        let mut car = Car::new(spec.clone(), DVec3::ZERO, 0.0);
        let at = car.telemetry().pos + DVec3::Y * spec.cg_height;
        car.apply_impulse(DVec3::NEG_Z * 12.0 * spec.mass, at);
        let mut touches = Vec::new();
        for _ in 0..180 {
            let before = car.telemetry();
            let controls = Controls {
                steer: -0.3,
                throttle: 0.3,
                gear: Some(2),
                ..default()
            };
            car.step(DT, &controls, &Assists::default(), &FlatGround(0.0));
            collide::resolve_static(&mut car, &walls);
            collide::resolve_posts(&mut car, &posts);
            let steps = [&before, &car.telemetry()];
            let hit = knock(steps).length() > JOLT * DT;
            touches.extend(find(&walls, &posts, &spec, steps, hit));
        }
        touches
    }

    fn rail(x: f64) -> Wall {
        Wall {
            a: DVec2::new(x, 50.0),
            b: DVec2::new(x, -80.0),
            base: -0.5,
            top: 0.8,
        }
    }

    #[test]
    fn a_body_along_a_rail_scrapes_it_where_it_touches() {
        let touches = drive(vec![rail(1.5)], Vec::new());
        assert!(touches.len() > 30, "{}", touches.len());
        for t in &touches {
            assert!(t.at.iter().all(|p| (p.x - 1.5).abs() < 0.1), "{t:?}");
            assert!(t.off.x < -0.99 && t.along.z < -4.0, "{t:?}");
            assert!((0.1..0.8).contains(&t.at[0].y), "{t:?}");
        }
        // With the rail out of its way it touches nothing.
        assert!(drive(vec![rail(60.0)], Vec::new()).is_empty());
    }

    #[test]
    fn a_pole_is_hit_once_and_a_tree_gives_nothing() {
        let post = |radius| Post::standing(DVec3::new(0.6, 0.0, -9.0), radius, 6.0);
        let touches = drive(Vec::new(), vec![post(0.1)]);
        let hits = touches.iter().filter(|t| t.knock > 2.0).count();
        assert!((1..=3).contains(&hits), "{touches:?}");
        assert!(drive(Vec::new(), vec![post(0.3)]).is_empty());
    }
}
