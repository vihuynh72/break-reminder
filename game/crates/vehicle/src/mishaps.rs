//! Rails, bends and corners, each car into each of them, checked for what a
//! driver would call wrong. Every car faces +x and meets the trouble about
//! where x is 0. Print the whole table with
//! `cargo test -p pitstop-vehicle mishap -- --nocapture`.

use crate::cars::catalogue;
use crate::collide::{resolve_posts, resolve_static, Post, Wall};
use crate::tests::{cruise, DT};
use crate::{Assists, Car, CarSpec, Controls};
use glam::{DQuat, DVec2, DVec3};
use pitstop_core::ground::{Contact, Ground, Surface};
use std::f64::consts::FRAC_PI_2;

const MPH: f64 = 0.44704;
/// Yaw that faces +x.
const EAST: f64 = -FRAC_PI_2;

/// Ground given by its height and normal at (x, z), asked near a height.
struct Made<F>(F);

impl<F: Fn(f64, f64, f64) -> (f64, DVec3)> Ground for Made<F> {
    fn contact(&self, x: f64, z: f64, near_y: f64) -> Option<Contact> {
        let (height, normal) = (self.0)(x, z, near_y);
        Some(Contact {
            height,
            normal,
            surface: Surface::Asphalt,
        })
    }
}

fn level() -> Box<dyn Ground> {
    Box::new(Made(|_, _, _| (0.0, DVec3::Y)))
}

/// Something that happens to a car, and what may come of it.
struct Mishap {
    name: String,
    ground: Box<dyn Ground>,
    walls: Vec<Wall>,
    posts: Vec<Post>,
    /// Where the car starts, its yaw and its speed.
    at: DVec3,
    yaw: f64,
    mph: f64,
    /// What the driver does for the first `seconds`, from the speed held.
    keys: Keys,
    seconds: f64,
    /// A light touch, which must not turn the car round.
    light: bool,
    /// The least share of its speed it keeps along a wall.
    keeps: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum Keys {
    /// The throttle holds the speed.
    Hold,
    /// The throttle down.
    Go,
}

impl Mishap {
    fn new(name: impl Into<String>, ground: Box<dyn Ground>, mph: f64) -> Self {
        Self {
            name: name.into(),
            ground,
            walls: Vec::new(),
            posts: Vec::new(),
            at: DVec3::new(-3.0 - mph * MPH * 0.2, 0.0, 0.0),
            yaw: EAST,
            mph,
            keys: Keys::Hold,
            seconds: 2.0,
            light: false,
            keeps: 0.0,
        }
    }
}

/// A rail along z = 0 from x = -40 to 200 in pieces, as the map's are, each
/// `out` m out of line with the last.
fn rail(out: f64) -> Vec<Wall> {
    (0..120)
        .map(|k| {
            let (x, z) = (f64::from(k) * 2.0 - 40.0, out * f64::from(k % 2));
            Wall {
                a: DVec2::new(x, z),
                b: DVec2::new(x + 2.0, z),
                base: -0.5,
                top: 1.0,
            }
        })
        .collect()
}

/// The rail on the outside of a left-hand bend of radius 150 m, along the
/// edge of a road 10 m wide that starts at the origin, one piece beside each
/// 10 m of its middle line, so its pieces do not quite meet.
fn bend() -> Vec<Wall> {
    let on = |k: u32| {
        let (s, c) = (f64::from(k) * 10.0 / 150.0).sin_cos();
        DVec2::new(150.0 * s, 150.0 * (c - 1.0))
    };
    (0..20)
        .map(|k| {
            let (a, b) = (on(k), on(k + 1));
            let out = (b - a).normalize().perp() * 5.0;
            Wall {
                a: a + out,
                b: b + out,
                base: -0.5,
                top: 1.0,
            }
        })
        .collect()
}

fn mishaps(spec: &CarSpec) -> Vec<Mishap> {
    let mut all = Vec::new();
    let half = spec.half_extents;
    for (what, out, speeds) in [
        ("rail", 0.0, &[10.0, 30.0, 65.0][..]),
        ("rail 4 cm out of line", 0.04, &[30.0, 65.0][..]),
    ] {
        for &mph in speeds {
            for (deg, keeps) in [(5.0_f64, 0.85), (15.0, 0.7), (45.0, 0.0)] {
                let mut m = Mishap::new(format!("{what} {mph} mph {deg} deg"), level(), mph);
                // The rail is on the car's right, 0.3 m from its corner.
                let (s, c) = deg.to_radians().sin_cos();
                let reach = half.x * c + (half.y + 0.2) * s;
                m.at = DVec3::new(-20.0, 0.0, -reach - 0.3);
                m.yaw = EAST - deg.to_radians();
                m.walls = rail(out);
                (m.light, m.keeps) = (deg < 20.0, keeps);
                all.push(m);
            }
        }
    }
    for mph in [30.0, 65.0] {
        let mut m = Mishap::new(format!("rail round a bend {mph} mph"), level(), mph);
        (m.at, m.walls) = (DVec3::ZERO, bend());
        (m.seconds, m.keeps, m.light) = (3.5, 0.7, true);
        all.push(m);
    }
    for deg in [15.0, 30.0, 60.0, 90.0_f64] {
        for mph in [10.0, 30.0, 65.0] {
            // Two walls meet ahead, `deg` apart, the nose not quite between.
            let mut m = Mishap::new(format!("corner {deg} deg {mph} mph"), level(), mph);
            let tip = DVec2::new(5.0, 0.3);
            m.walls = [0.45, -0.55]
                .map(|side| {
                    let (s, c) = (deg.to_radians() * side).sin_cos();
                    Wall::tall(tip, tip - DVec2::new(c, s) * 30.0)
                })
                .to_vec();
            m.at.x = -20.0;
            m.keys = Keys::Go;
            all.push(m);
        }
    }
    for gap in [1.5, 1.7] {
        let mut m = Mishap::new(format!("between a wall and a post {gap} m"), level(), 10.0);
        m.walls = vec![Wall::tall(DVec2::new(-9.0, 0.8), DVec2::new(30.0, 0.8))];
        m.posts = vec![Post::standing(
            DVec3::new(5.0, 0.0, 0.8 - gap - 0.2),
            0.2,
            5.0,
        )];
        (m.at, m.keys) = (DVec3::new(-3.0, 0.0, -0.4), Keys::Go);
        all.push(m);
    }
    all
}

/// The worst of what came of a mishap.
#[derive(Default, Debug)]
struct Worst {
    /// Lean from upright, and turn either way, degrees.
    lean: f64,
    turn: f64,
    /// Its wheels' height over the highest ground under them once it has
    /// touched the ground, m.
    air: f64,
    /// Its underside's depth in the ground while driven and at rest, m.
    sunk: f64,
    sits: f64,
    /// A corner's depth in a wall while driven and at rest, m.
    through: f64,
    stays: f64,
    /// Least share of its speed it kept once it touched a wall.
    kept: f64,
    /// Path over a second of standing, m.
    shakes: f64,
    /// How far it drives forward or back in 5 s after, m.
    leaves: f64,
    finite: bool,
}

/// The underside of the car above flat ground at rest, m, for telling
/// whether the ground is in the cabin.
const BELLY: f64 = 0.10;

struct Run<'a> {
    m: &'a Mishap,
    car: Car,
    worst: Worst,
    t: f64,
    landed: bool,
    turned: f64,
}

impl Run<'_> {
    /// One step as the game takes it.
    fn step(&mut self, c: &Controls) {
        let assists = Assists {
            auto_shift: true,
            ..Assists::default()
        };
        let before = self.car.telemetry();
        self.car.step(DT, c, &assists, &*self.m.ground);
        resolve_static(&mut self.car, &self.m.walls);
        resolve_posts(&mut self.car, &self.m.posts);
        self.t += DT;
        self.look(before.rot);
    }

    fn look(&mut self, before: DQuat) {
        let t = self.car.telemetry();
        let spec = &self.car.spec;
        let w = &mut self.worst;
        w.finite = t.pos.is_finite() && t.vel.is_finite() && t.rot.is_finite();
        if !w.finite {
            return;
        }
        let up = t.rot * DVec3::Y;
        w.lean = w.lean.max(up.y.clamp(-1.0, 1.0).acos().to_degrees());
        let (a, b) = (before * DVec3::NEG_Z, t.rot * DVec3::NEG_Z);
        self.turned += a.cross(b).y.atan2(a.dot(b));
        let height = |p: DVec3| self.m.ground.contact(p.x, p.z, p.y).unwrap().height;
        let wheels = t.wheels.iter().enumerate().map(|(i, wheel)| {
            let axle = if i < 2 { &spec.front } else { &spec.rear };
            wheel.center.y - axle.tire.radius
        });
        let bottom = wheels.fold(f64::INFINITY, f64::min);
        let ground = t.wheels.iter().map(|w| height(w.center));
        let ground = ground.fold(f64::NEG_INFINITY, f64::max);
        self.landed |= t.wheels.iter().any(|w| w.contact);
        if self.landed {
            w.air = w.air.max(bottom - ground);
        }
        let mut deep = f64::NEG_INFINITY;
        for i in -4..=4 {
            for side in [-0.8, 0.0, 0.8] {
                let z = f64::from(i) / 4.0 * spec.half_extents.y * 0.9 + spec.box_offset;
                let p = t.pos + t.rot * DVec3::new(side * spec.half_extents.x, BELLY, z);
                deep = deep.max(height(p) - p.y);
            }
        }
        w.sunk = w.sunk.max(deep);
        w.sits = deep;
        let fwd = DVec2::new(b.x, b.z).normalize();
        let middle = DVec2::new(t.pos.x, t.pos.z) - fwd * spec.box_offset;
        w.stays = f64::NEG_INFINITY;
        for wall in &self.m.walls {
            // Its inside is where the car began.
            let n = (wall.b - wall.a).perp().normalize();
            let from = DVec2::new(self.m.at.x, self.m.at.z);
            let n = n * (from - wall.a).dot(n).signum();
            let (side, half) = (fwd.perp(), spec.half_extents);
            for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                let corner = middle + side * x * half.x + fwd * z * half.y - wall.a;
                let along = corner.dot(wall.b - wall.a) / (wall.b - wall.a).length_squared();
                if (0.0..=1.0).contains(&along) {
                    w.stays = w.stays.max(-corner.dot(n));
                }
            }
        }
        w.through = w.through.max(w.stays);
    }
}

fn run(spec: &CarSpec, m: &Mishap) -> Worst {
    let mut car = Car::new(spec.clone(), m.at, m.yaw);
    let speed = m.mph * MPH;
    if speed > 0.0 {
        car.roll(speed, (speed / 9.0).ceil().clamp(1.0, 5.0) as i8);
    }
    let mut run = Run {
        m,
        car,
        worst: Worst {
            kept: 1.0,
            through: f64::NEG_INFINITY,
            ..Default::default()
        },
        t: 0.0,
        landed: false,
        turned: 0.0,
    };
    let along = |run: &Run| run.car.telemetry().speed;
    let (from, mut touched) = (along(&run), false);
    while run.t < m.seconds {
        let t = run.car.telemetry();
        let c = match m.keys {
            Keys::Hold => Controls {
                throttle: cruise(&t, speed),
                ..Default::default()
            },
            Keys::Go => Controls {
                throttle: 1.0,
                ..Default::default()
            },
        };
        run.step(&c);
        if m.keeps > 0.0 {
            touched |= run.worst.through > -1e-3;
            if touched {
                run.worst.kept = run.worst.kept.min(along(&run) / from);
            }
        }
        if !run.worst.finite {
            return run.worst;
        }
    }
    // Brought to a stop and left to stand, then driven off either way.
    let stop = Controls {
        brake: 1.0,
        ..Default::default()
    };
    for _ in 0..(6.0 / DT) as usize {
        run.step(&stop);
    }
    for _ in 0..(1.0 / DT) as usize {
        let before = run.car.telemetry().pos;
        run.step(&stop);
        run.worst.shakes += run.car.telemetry().pos.distance(before);
    }
    let (car, mut worst) = (run.car.clone(), std::mem::take(&mut run.worst));
    worst.turn = run.turned.to_degrees().abs();
    for gear in [-1, 1] {
        run.car = car.clone();
        let from = run.car.telemetry().pos;
        let c = Controls {
            throttle: 1.0,
            gear: Some(gear),
            ..Default::default()
        };
        for _ in 0..(5.0 / DT) as usize {
            run.step(&c);
        }
        let to = run.car.telemetry().pos;
        worst.leaves = worst.leaves.max((to - from).with_y(0.0).length());
        worst.finite &= run.worst.finite;
    }
    worst
}

/// What a driver would call wrong with it.
fn wrong(m: &Mishap, w: &Worst) -> Vec<String> {
    if !w.finite {
        return vec!["not a number".into()];
    }
    let checks = [
        (w.lean > 60.0, format!("over, {:.0} deg", w.lean)),
        (m.light && w.turn > 180.0, format!("spun {:.0} deg", w.turn)),
        (w.air > 0.35, format!("thrown {:.2} m up", w.air)),
        (w.sunk > 0.2, format!("{:.2} m into the ground", w.sunk)),
        (w.sits > 0.1, format!("rests {:.2} m deep", w.sits)),
        (w.through > 0.2, format!("{:.2} m into a wall", w.through)),
        (w.stays > 0.05, format!("left {:.2} m in a wall", w.stays)),
        (w.kept < m.keeps, format!("kept {:.0}%", w.kept * 100.0)),
        (w.shakes > 0.01, format!("shakes {:.3} m/s", w.shakes)),
        (w.leaves < 3.0, format!("stuck, {:.1} m in 5 s", w.leaves)),
    ];
    let found = checks.into_iter().filter(|(bad, _)| *bad);
    found.map(|(_, what)| what).collect()
}

/// Prints the whole table, and fails on anything in it a driver would call
/// wrong.
#[test]
fn no_mishap_leaves_a_car_in_trouble() {
    let cars = catalogue().iter().filter(|e| !e.fixture);
    let runs: Vec<_> = cars
        .map(|e| {
            std::thread::spawn(move || {
                let spec = e.spec();
                let row = |m: Mishap| {
                    let w = run(&spec, &m);
                    let faults = wrong(&m, &w).join(", ");
                    (m.name, w, faults)
                };
                mishaps(&spec).into_iter().map(row).collect::<Vec<_>>()
            })
        })
        .collect();
    let mut found = String::new();
    for (e, rows) in catalogue().iter().filter(|e| !e.fixture).zip(runs) {
        for (name, w, faults) in rows.join().unwrap() {
            println!(
                "{name:<44} {:<11} lean {:3.0} turn {:4.0} air {:5.2} sunk {:5.2} sits {:5.2} \
                 wall {:5.2} stays {:5.2} kept {:3.0}% shakes {:.3} leaves {:5.1} | {faults}",
                e.id,
                w.lean,
                w.turn,
                w.air,
                w.sunk,
                w.sits,
                w.through,
                w.stays,
                w.kept * 100.0,
                w.shakes,
                w.leaves,
            );
            if !faults.is_empty() {
                found += &format!("{name}, {}: {faults}\n", e.id);
            }
        }
    }
    assert!(found.is_empty(), "\n{found}");
}
