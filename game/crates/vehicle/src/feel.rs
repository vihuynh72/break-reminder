//! How every car answers the keys with street and race parts at every level of
//! help, the automatic gearbox on. `calm` in the table is
//! [`Assists::default`]. Print one table per car with
//! `cargo test -p pitstop-vehicle -- --ignored feel_table --nocapture`.

use crate::cars::catalogue;
use crate::gearbox::Gearbox;
use crate::tests::{cruise, DT, G, GROUND};
use crate::{engine::RPM, Assists, Car, CarSpec, Controls, Level, Stage, Telemetry, Tune};
use glam::DVec3;
use pitstop_core::ground::{Contact, Ground, Surface};

const MPH: f64 = 0.44704;

#[derive(Clone, Copy, Default)]
struct Keys {
    /// 1 left, -1 right.
    steer: f64,
    gas: f64,
    brake: f64,
    hand: bool,
}

const GAS: Keys = Keys {
    steer: 0.0,
    gas: 1.0,
    brake: 0.0,
    hand: false,
};

/// The left key as well.
fn left(k: Keys) -> Keys {
    Keys { steer: 1.0, ..k }
}

/// A car driven on flat asphalt.
struct Run {
    car: Car,
    help: Assists,
    now: Telemetry,
    /// Along the nose and to the left over the last step, g.
    pull: f64,
    side: f64,
    /// Turned since the start, degrees, positive left.
    turned: f64,
}

impl Run {
    /// Half a second at rest in neutral, the engine idling.
    fn at_rest(spec: &CarSpec, help: Assists) -> Self {
        let car = Car::new(spec.clone(), DVec3::ZERO, 0.0);
        let mut run = Self {
            now: car.telemetry(),
            car,
            help,
            pull: 0.0,
            side: 0.0,
            turned: 0.0,
        };
        run.keys(0.5, |_| Keys::default());
        run
    }

    /// Half a second at `mph`, from the lowest gear that turns the engine at
    /// under 60% of its redline.
    fn rolling(spec: &CarSpec, help: Assists, mph: f64) -> Self {
        let mut run = Self::at_rest(spec, help);
        let top = spec.gearbox.ratios.len() as i8;
        let wheel = mph * MPH / spec.rear.tire.radius / RPM;
        let calm =
            |&g: &i8| wheel * Gearbox::ratio_of(&spec.gearbox, g) < 0.6 * spec.engine.redline_rpm;
        run.car.roll(mph * MPH, (1..top).find(calm).unwrap_or(top));
        run.now = run.car.telemetry();
        run.keys(0.5, |r| r.hold(mph));
        run
    }

    fn step(&mut self, k: Keys) {
        let c = Controls {
            throttle: k.gas,
            brake: k.brake,
            steer: k.steer,
            handbrake: k.hand,
            ..Default::default()
        };
        let before = self.now.vel;
        self.car.step(DT, &c, &self.help, &GROUND);
        self.now = self.car.telemetry();
        let push = (self.now.vel - before) / DT / G;
        self.pull = push.dot(self.now.rot * DVec3::NEG_Z);
        self.side = push.dot(self.now.rot * DVec3::NEG_X);
        self.turned += self.yaw_rate() * DT;
    }

    fn keys(&mut self, seconds: f64, mut keys: impl FnMut(&Self) -> Keys) {
        for _ in 0..(seconds / DT).round() as usize {
            let k = keys(self);
            self.step(k);
        }
    }

    /// The throttle key as a driver holding `mph` works it.
    fn hold(&self, mph: f64) -> Keys {
        Keys {
            gas: f64::from(u8::from(self.mph() < mph)),
            ..Keys::default()
        }
    }

    fn mph(&self) -> f64 {
        self.now.speed / MPH
    }

    /// Degrees per second, positive left.
    fn yaw_rate(&self) -> f64 {
        self.car.body.spin.y.to_degrees()
    }

    /// How far the car points left of where it goes, degrees; past 90 either
    /// way it has spun.
    fn slide(&self) -> f64 {
        let v = self.now.rot.inverse() * self.now.vel;
        v.x.atan2(-v.z).to_degrees()
    }

    fn straight(&self) -> bool {
        self.slide().abs() < 3.0 && self.yaw_rate().abs() < 5.0 || self.now.speed < 1.0
    }
}

/// The throttle key down from rest.
#[derive(Debug, Default, Clone)]
struct FlatOut {
    /// Seconds to 60 mph.
    sixty: f64,
    /// Seconds after one foot of rollout, and mph, at the quarter mile.
    quarter: f64,
    trap: f64,
    /// The most, mph.
    top: f64,
    /// Seconds the change from first to second goes with under 36% of the
    /// pull before it.
    hole: f64,
}

fn flat_out(spec: &CarSpec, help: Assists) -> FlatOut {
    let mut run = Run::at_rest(spec, help);
    let start = run.now.pos;
    let (mut out, mut rolled, mut before, mut was) = (FlatOut::default(), 0.0, 0.0, 0.0);
    for i in 1..=(100.0 / DT) as usize {
        run.step(GAS);
        let (t, mph, far) = (i as f64 * DT, run.mph(), run.now.pos.distance(start));
        if rolled == 0.0 && far > 0.3048 {
            rolled = t;
        }
        if out.sixty == 0.0 && mph > 60.0 {
            out.sixty = t;
        }
        if out.quarter == 0.0 && far > 402.336 {
            (out.quarter, out.trap) = (t - rolled, mph);
        }
        if run.now.gear == 1 && run.now.shift_progress == 0.0 {
            before = run.pull;
        } else if run.now.gear == 2 && run.pull < 0.36 * before {
            out.hole += DT;
        }
        out.top = out.top.max(mph);
        if i % 300 == 0 && out.quarter > 0.0 {
            if mph - was < 0.2 {
                break;
            }
            was = mph;
        }
    }
    out
}

/// Meters from 60 mph to rest on the brake key.
fn stop(spec: &CarSpec, help: Assists) -> f64 {
    let mut run = Run::rolling(spec, help, 60.0);
    while run.mph() > 60.0 {
        run.step(Keys::default());
    }
    let (from, was) = (run.now.pos, run.mph());
    while run.now.speed > 0.05 {
        run.step(Keys {
            brake: 1.0,
            ..Keys::default()
        });
    }
    run.now.pos.distance(from) * (60.0 / was).powi(2)
}

/// Sideways grip on a slowly tightening circle at 20 m/s, no helpers, g.
fn skidpad(spec: &CarSpec) -> f64 {
    let mut run = Run::at_rest(spec, Assists::OFF);
    run.car.roll(20.0, 3);
    run.now = run.car.telemetry();
    let (mut side, mut most, mut n) = (0.0, 0.0_f64, 0.0);
    run.keys(25.0, |r| {
        n += DT;
        side += (r.side.abs() - side) * DT / 0.5;
        if n > 0.5 {
            most = most.max(side);
        }
        Keys {
            gas: cruise(&r.now, 20.0),
            steer: (n / 20.0).min(1.0) * 0.45,
            ..Keys::default()
        }
    });
    most
}

/// The left key held at a speed held on the throttle key.
#[derive(Debug)]
struct Held {
    /// Seconds until the car turns half as fast as it does in the end, and
    /// how much faster than that it turns at first, as a share.
    answer: f64,
    over: f64,
    /// In the last second: sideways g, and the radius turned, m.
    side: f64,
    radius: f64,
    /// The most slide, degrees.
    slide: f64,
}

fn held(spec: &CarSpec, help: Assists, mph: f64, seconds: f64) -> Held {
    let mut run = Run::rolling(spec, help, mph);
    // Yaw rate, sideways g and speed.
    let (mut log, mut slide): (Vec<[f64; 3]>, f64) = (Vec::new(), 0.0);
    run.keys(seconds, |r| {
        log.push([r.yaw_rate(), r.side, r.now.speed]);
        slide = slide.max(r.slide().abs());
        left(r.hold(mph))
    });
    let last = &log[log.len() - 60..];
    let mean = |k: usize| last.iter().map(|l| l[k]).sum::<f64>() / 60.0;
    let answer = log.iter().position(|l| l[0] >= 0.5 * mean(0));
    Held {
        answer: answer.unwrap_or(log.len()) as f64 * DT,
        over: log.iter().map(|l| l[0]).fold(0.0, f64::max) / mean(0) - 1.0,
        side: mean(1),
        radius: mean(2) / mean(0).to_radians(),
        slide,
    }
}

/// The most sideways g any fixed angle of the wheels gives at `mph`.
fn best_side(spec: &CarSpec, help: Assists, mph: f64) -> f64 {
    let help = Assists {
        steering: false,
        counter_steer: false,
        trail: false,
        stability: false,
        ..help
    };
    let at = |k: i32| {
        let mut run = Run::rolling(spec, help, mph);
        let steer = 0.16 * f64::from(k) / 20.0 / spec.steering.max_angle;
        let keys = |r: &Run| Keys {
            steer,
            ..r.hold(mph)
        };
        run.keys(3.0, keys);
        let (mut side, mut slide) = (0.0, 0.0_f64);
        run.keys(1.0, |r| {
            side += r.side / 60.0;
            slide = slide.max(r.slide().abs());
            keys(r)
        });
        if slide < 15.0 {
            side
        } else {
            0.0
        }
    };
    (5..=20).map(at).fold(0.0, f64::max)
}

/// Out of a corner: from 70 mph on the brake to 30, a second with nothing
/// pressed, then the throttle key.
#[derive(Debug)]
struct Exit {
    /// Seconds from the key until the car pulls 0.2 g, and to 60 mph.
    pulls: f64,
    sixty: f64,
    /// The gear at the key, and how long it is kept, s.
    gear: i8,
    kept: f64,
    /// The most revs on the brake, as a share of the redline.
    revs: f64,
}

fn exit(spec: &CarSpec, help: Assists) -> Exit {
    let mut run = Run::rolling(spec, help, 70.0);
    run.keys(4.0, |r| r.hold(70.0));
    let mut revs = 0.0_f64;
    while run.mph() > 30.0 {
        run.step(Keys {
            brake: 1.0,
            ..Keys::default()
        });
        revs = revs.max(run.now.rpm / spec.engine.redline_rpm);
    }
    run.keys(1.0, |_| Keys::default());
    let gear = run.now.gear;
    let (mut t, mut pulls, mut kept) = (0.0, 0.0, 0.0);
    while run.mph() < 60.0 {
        run.step(GAS);
        t += DT;
        if pulls == 0.0 && run.pull > 0.2 {
            pulls = t;
        }
        if kept == 0.0 && run.now.gear != gear {
            kept = t;
        }
    }
    Exit {
        pulls,
        sixty: t,
        gear,
        kept: if kept > 0.0 { kept } else { t },
        revs,
    }
}

/// Cruising at 65 mph on a steady foot, the gear and the revs; then the
/// throttle key, seconds to 85 mph.
fn passing(spec: &CarSpec, help: Assists) -> (i8, f64, f64) {
    let mut run = Run::rolling(spec, help, 65.0);
    run.keys(15.0, |r| Keys {
        gas: cruise(&r.now, 65.0 * MPH),
        ..Keys::default()
    });
    let (gear, rpm, mut t) = (run.now.gear, run.now.rpm, 0.0);
    while run.mph() < 85.0 {
        run.step(GAS);
        t += DT;
    }
    (gear, rpm, t)
}

/// The right key for 1.5 s at `mph`, then the left: seconds until the car
/// corners at 72% of its tires' friction the other way, and the most slide.
fn flick(spec: &CarSpec, help: Assists, mph: f64) -> (f64, f64) {
    let mut run = Run::rolling(spec, help, mph);
    run.keys(1.5, |r| Keys {
        steer: -1.0,
        ..r.hold(mph)
    });
    let (mut t, mut there, mut slide) = (0.0, f64::INFINITY, 0.0_f64);
    run.keys(3.0, |r| {
        slide = slide.max(r.slide().abs());
        if there.is_infinite() && r.side > 0.72 * spec.front.tire.mu_y {
            there = t;
        }
        t += DT;
        left(r.hold(mph))
    });
    (there, slide)
}

/// The left key held for 1.5 s at `mph` and let go: seconds until the car
/// runs straight for good, and how fast it turns the other way meanwhile, as
/// a share of how fast it turned.
fn let_go(spec: &CarSpec, help: Assists, mph: f64) -> (f64, f64) {
    let mut run = Run::rolling(spec, help, mph);
    run.keys(1.5, |r| left(r.hold(mph)));
    let held = run.yaw_rate();
    let (mut t, mut straight, mut back) = (0.0, 0.0, 0.0_f64);
    run.keys(3.0, |r| {
        t += DT;
        if !r.straight() {
            straight = t;
        }
        back = back.max(-r.yaw_rate());
        r.hold(mph)
    });
    (straight, back / held)
}

/// The most slide, degrees, in the last two of eight seconds of a bend on the
/// left key, `mph` held on the throttle key, or that key down as well.
fn long_bend(spec: &CarSpec, help: Assists, mph: f64, floored: bool) -> f64 {
    let mut run = Run::rolling(spec, help, mph);
    let (mut most, mut t) = (0.0_f64, 0.0);
    run.keys(8.0, |r| {
        t += DT;
        if t > 6.0 {
            most = most.max(r.slide().abs());
        }
        left(if floored { GAS } else { r.hold(mph) })
    });
    most
}

/// Meters to the side two seconds after a 60 ms tap of the left key.
fn tap(spec: &CarSpec, help: Assists, mph: f64) -> f64 {
    let mut run = Run::rolling(spec, help, mph);
    let (at, across) = (run.now.pos, run.now.rot * DVec3::NEG_X);
    run.keys(4.0 * DT, |r| left(r.hold(mph)));
    run.keys(2.0, |r| r.hold(mph));
    (run.now.pos - at).dot(across)
}

/// Degrees of slide added within two seconds by the brake key, or by letting
/// the throttle go, with the left key held in a corner at `mph`.
fn upset(spec: &CarSpec, help: Assists, mph: f64, brake: f64) -> f64 {
    let mut run = Run::rolling(spec, help, mph);
    run.keys(2.5, |r| left(r.hold(mph)));
    let before = run.slide().abs();
    let mut most = before;
    run.keys(2.0, |r| {
        // At a crawl on full lock the body points in by geometry alone.
        if r.now.speed > 8.0 {
            most = most.max(r.slide().abs());
        }
        left(Keys {
            brake,
            ..Keys::default()
        })
    });
    most - before
}

/// Full brake and the left key from 60 mph, 1.2 s: degrees turned, mph left,
/// and the most slide.
fn turn_in(spec: &CarSpec, help: Assists) -> (f64, f64, f64) {
    let mut run = Run::rolling(spec, help, 60.0);
    run.keys(0.4, |_| Keys {
        brake: 1.0,
        ..Keys::default()
    });
    let from = run.turned;
    let mut most = 0.0_f64;
    run.keys(1.2, |r| {
        most = most.max(r.slide().abs());
        left(Keys {
            brake: 1.0,
            ..Keys::default()
        })
    });
    (run.turned - from, run.mph(), most)
}

/// A slide, and how it ends.
#[derive(Debug, Default, Clone, Copy)]
struct Slide {
    /// The most, degrees; past 90 the car has spun.
    most: f64,
    /// Once the steering key is let go: seconds until the car runs straight
    /// for good, and how far it turns on meanwhile, degrees.
    straight: f64,
    turns_on: f64,
    /// Speed two seconds after that, mph.
    mph: f64,
}

impl Slide {
    /// Lets go of the left key in `run`, `k` still held.
    fn let_go(mut self, mut run: Run, k: Keys) -> Self {
        let from = run.turned;
        for i in 1..=300 {
            run.step(k);
            self.most = self.most.max(run.slide().abs());
            if !run.straight() {
                self.straight = f64::from(i) * DT;
            }
            if i == 120 {
                self.mph = run.mph();
            }
        }
        self.turns_on = run.turned - from;
        self
    }

    fn during(&mut self, run: &mut Run, seconds: f64, k: Keys) {
        run.keys(seconds, |r| {
            if r.now.speed > 3.0 {
                self.most = self.most.max(r.slide().abs());
            }
            k
        });
    }
}

/// The handbrake and the left key for `seconds` at `mph`, then no key.
fn handbrake(spec: &CarSpec, help: Assists, mph: f64, seconds: f64) -> Slide {
    let mut run = Run::rolling(spec, help, mph);
    let mut out = Slide::default();
    let hand = Keys {
        hand: true,
        ..Keys::default()
    };
    out.during(&mut run, seconds, left(hand));
    out.let_go(run, Keys::default())
}

/// The left key into a corner at `mph`, the throttle key with it for
/// `seconds`, then the throttle alone or no key.
fn power_out(spec: &CarSpec, help: Assists, mph: f64, seconds: f64, gas: bool) -> Slide {
    let mut run = Run::rolling(spec, help, mph);
    let mut out = Slide::default();
    out.during(&mut run, 0.7, left(Keys::default()));
    out.during(&mut run, seconds, left(GAS));
    out.let_go(run, if gas { GAS } else { Keys::default() })
}

/// A drift to the left on the keys for six seconds after `hand` seconds of
/// handbrake at `mph`, by a driver who sees the car 0.18 s late, steers in
/// under `aim[0]` degrees and out over `aim[1]`: the longest time between 15
/// and 55 degrees.
fn drift(spec: &CarSpec, help: Assists, mph: f64, hand: f64, aim: [f64; 2]) -> f64 {
    const LATE: usize = 11;
    let mut run = Run::rolling(spec, help, mph);
    let mut seen = Vec::new();
    run.keys(hand, |r| {
        seen.push(r.slide());
        Keys {
            steer: 1.0,
            hand: true,
            ..Keys::default()
        }
    });
    let (mut key, mut since, mut on, mut longest) = (0.0, 9, 0.0, 0.0_f64);
    run.keys(6.0, |r| {
        let slide = r.slide();
        seen.push(slide);
        let there = (15.0..55.0).contains(&slide) && r.now.speed > 6.0;
        on = if there { on + DT } else { 0.0 };
        longest = longest.max(on);
        let k = seen.len().saturating_sub(LATE + 1);
        let swing = (seen[k] - seen[k.saturating_sub(3)]) / (3.0 * DT);
        let soon = seen[k] + 0.22 * swing;
        let want = f64::from(u8::from(soon < aim[0])) - f64::from(u8::from(soon > aim[1]));
        if want != key && since >= 5 {
            (key, since) = (want, 0);
        }
        since += 1;
        Keys {
            steer: key,
            gas: f64::from(u8::from(soon < 48.0)),
            ..Keys::default()
        }
    });
    longest
}

/// A handbrake slide at `mph` caught on the keys by a driver who sees the car
/// 0.18 s late and holds the key against it: seconds from letting the
/// handbrake go until it runs straight, and the most slide, degrees.
fn catch(spec: &CarSpec, help: Assists, mph: f64, hand: f64) -> (f64, f64) {
    const LATE: usize = 11;
    let mut run = Run::rolling(spec, help, mph);
    let mut seen = Vec::new();
    run.keys(hand, |r| {
        seen.push(r.slide());
        Keys {
            steer: 1.0,
            hand: true,
            ..Keys::default()
        }
    });
    let (mut t, mut straight, mut most) = (0.0, 0.0, 0.0_f64);
    run.keys(5.0, |r| {
        let slide = r.slide();
        seen.push(slide);
        most = most.max(slide.abs());
        t += DT;
        if !r.straight() {
            straight = t;
        }
        let then = seen[seen.len().saturating_sub(LATE + 1)];
        let on = |b: bool| f64::from(u8::from(b));
        Keys {
            steer: on(then < -5.0) - on(then > 5.0),
            gas: on(r.mph() < mph - 15.0),
            ..Keys::default()
        }
    });
    (straight, most)
}

/// The median time of [`catch`] over 25 handbrake slides, and how many spin.
fn catches(spec: &CarSpec, help: Assists) -> (f64, usize) {
    let ways: Vec<(f64, f64)> = [35.0, 45.0, 55.0, 65.0, 75.0]
        .into_iter()
        .flat_map(|mph| [0.4, 0.6, 0.8, 1.0, 1.2].map(|hand| (mph, hand)))
        .map(|(mph, hand)| catch(spec, help, mph, hand))
        .collect();
    (
        median(ways.iter().map(|w| w.0).collect()),
        ways.iter().filter(|w| w.1 > 90.0).count(),
    )
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    (v[(v.len() - 1) / 2] + v[v.len() / 2]) / 2.0
}

/// The median time held over sixteen ways into a drift, by a driver who has
/// learned whether this car wants the key let go early, late or hardly.
fn drifts(spec: &CarSpec, help: Assists) -> f64 {
    let ways = || {
        [30.0, 40.0, 50.0, 60.0]
            .into_iter()
            .flat_map(|mph| [0.3, 0.45, 0.6, 0.8].map(|hand| (mph, hand)))
    };
    [[24.0, 36.0], [30.0, 40.0], [36.0, 44.0]]
        .map(|aim| {
            median(
                ways()
                    .map(|(mph, hand)| drift(spec, help, mph, hand, aim))
                    .collect(),
            )
        })
        .into_iter()
        .fold(0.0, f64::max)
}

/// How differently one slide goes when the driver is not quite as quick or as
/// fast each time: the spread of its most, degrees, between the 2nd and the
/// 8th of nine.
fn spread(slide: impl Fn(f64, f64) -> Slide) -> f64 {
    let mut v: Vec<f64> = [-2.0, 0.0, 2.0]
        .into_iter()
        .flat_map(|mph| [-0.05, 0.0, 0.05].map(|s| (mph, s)))
        .map(|(mph, s)| slide(mph, s).most)
        .collect();
    v.sort_by(f64::total_cmp);
    v[7] - v[1]
}

/// The calm helpers and those of each level, the automatic gearbox on.
fn helps() -> [(&'static str, Assists); 4] {
    let calm = Assists {
        auto_shift: true,
        ..Assists::default()
    };
    let [street, sport, simulation] = Level::ALL.map(Assists::at);
    [
        ("calm", calm),
        ("Street", street),
        ("Sport", sport),
        ("Simul.", simulation),
    ]
}

/// Every car a player can drive, as built, by its id.
fn cars() -> Vec<(&'static str, CarSpec)> {
    catalogue()
        .iter()
        .filter(|c| !c.fixture)
        .map(|c| (c.id.as_str(), c.spec()))
        .collect()
}

/// Street parts, race parts, and the race engine on the lesser tires.
const TUNES: [(&str, Tune); 3] = [
    ("street", Tune::STREET),
    ("race", Tune::RACE),
    (
        "race engine",
        Tune {
            engine: Stage::Race,
            ..Tune::STREET
        },
    ),
];

/// Checks every car with these parts at every level, each car on a thread of
/// its own.
fn each(check: impl Fn(&str, &CarSpec, Level) + Sync) {
    std::thread::scope(|s| {
        for (id, car) in cars() {
            let check = &check;
            s.spawn(move || {
                for (parts, tune) in TUNES {
                    let spec = car.clone().fitted(tune);
                    for level in Level::ALL {
                        check(&format!("{id}, {parts}, at {level:?}"), &spec, level);
                    }
                }
            });
        }
    });
}

/// One limit for each level, in their order.
fn by<T: Copy>(level: Level, limits: [T; 3]) -> T {
    limits[level as usize]
}

/// With street and with race parts at Street, from and to: seconds to 60 mph,
/// seconds and mph at the quarter mile, the most mph, meters from 60 mph to
/// rest, and sideways g on a circle.
type Figures = [[f64; 2]; 6];
const FIGURES: [(&str, [Figures; 2]); 4] = [
    (
        "coupe90",
        [
            [
                [4.5, 4.9],
                [12.0, 12.6],
                [115.0, 122.0],
                [185.0, 202.0],
                [31.0, 34.0],
                [0.97, 1.03],
            ],
            [
                [3.9, 4.4],
                [11.1, 11.7],
                [126.0, 137.0],
                [198.0, 210.0],
                [27.0, 30.0],
                [1.07, 1.13],
            ],
        ],
    ),
    (
        "wedge91",
        [
            [
                [4.4, 4.9],
                [12.0, 12.6],
                [113.0, 119.0],
                [180.0, 190.0],
                [31.0, 34.0],
                [0.94, 1.0],
            ],
            [
                [3.8, 4.3],
                [11.0, 11.7],
                [124.0, 133.0],
                [190.0, 205.0],
                [27.0, 30.0],
                [1.05, 1.11],
            ],
        ],
    ),
    (
        "gt99",
        [
            [
                [4.0, 4.45],
                [11.8, 12.3],
                [113.0, 121.5],
                [180.0, 195.0],
                [31.0, 34.0],
                [0.94, 1.0],
            ],
            [
                [3.4, 3.9],
                [10.8, 11.5],
                [124.0, 134.0],
                [200.0, 210.0],
                [27.0, 30.0],
                [1.05, 1.11],
            ],
        ],
    ),
    (
        "roadster90",
        [
            [
                [5.3, 5.9],
                [13.3, 14.2],
                [99.0, 105.0],
                [130.0, 140.0],
                [32.0, 35.0],
                [0.92, 0.97],
            ],
            [
                [4.2, 4.8],
                [11.7, 12.5],
                [114.0, 125.0],
                [150.0, 160.0],
                [28.0, 31.0],
                [1.02, 1.08],
            ],
        ],
    ),
];

#[test]
fn street_and_race_parts_make_each_car_as_quick_as_such_cars_are() {
    let help = Assists::at(Level::Street);
    std::thread::scope(|s| {
        for (id, car) in cars() {
            s.spawn(move || {
                let wanted = FIGURES.iter().find(|f| f.0 == id).unwrap().1;
                for ((parts, tune), wanted) in TUNES.into_iter().zip(wanted) {
                    let spec = car.clone().fitted(tune);
                    let f = flat_out(&spec, help);
                    let stops = stop(&spec, help);
                    let got = [f.sixty, f.quarter, f.trap, f.top, stops, skidpad(&spec)];
                    for (got, [from, to]) in got.into_iter().zip(wanted) {
                        assert!(
                            (from..=to).contains(&got),
                            "{id}, {parts}: {got}, not {from} to {to}"
                        );
                    }
                    assert!(f.hole < 0.2, "{id}, {parts}: no pull for {} s", f.hole);
                }
            });
        }
    });
}

#[test]
fn out_of_a_corner_the_engine_pulls_at_once_and_keeps_its_gear() {
    each(|who, spec, level| {
        let e = exit(spec, Assists::at(level));
        // Wheels that spin freely take the engine to its redline sooner.
        let keeps = by(level, [0.9, 0.9, 0.4]);
        assert!(e.pulls <= 0.12 && e.kept >= keeps, "{who}: {e:?}");
        assert!(e.revs < 0.8, "{who} screams on the brake: {e:?}");
    });
}

#[test]
fn cruising_stays_calm_and_the_throttle_key_wakes_it() {
    each(|who, spec, level| {
        let (gear, rpm, slow) = passing(spec, helps()[0].1);
        let (now, revs, quick) = passing(spec, Assists::at(level));
        assert!(now == gear && (revs - rpm).abs() < 50.0, "{who}: {revs}");
        assert!(quick < 0.95 * slow, "{who}: 65 to 85 mph in {quick} s");
    });
}

#[test]
fn a_held_key_corners_at_the_limit_and_no_further() {
    each(|who, spec, level| {
        let help = Assists::at(level);
        let h = held(spec, help, 60.0, 3.0);
        let share = h.side / best_side(spec, help, 60.0);
        assert!(share > by(level, [0.95, 0.95, 0.9]), "{who}: {share}");
        assert!(h.slide < 8.0, "{who}: {h:?}");
        assert!(h.answer <= by(level, [0.3, 0.25, 0.25]), "{who}: {h:?}");
        assert!(h.over < by(level, [0.4, 0.4, 0.55]), "{who}: {h:?}");
        let tight = held(spec, help, 17.0, 4.0).radius;
        assert!(tight < by(level, [10.0, 8.0, 8.0]), "{who}: {tight} m");
        let fast = held(spec, help, 130.0, 2.0).slide;
        assert!(fast < by(level, [8.0, 8.0, 25.0]), "{who}: {fast}");
    });
}

#[test]
fn a_corner_ends_when_the_key_is_let_go() {
    each(|who, spec, level| {
        // Without traction control the driver has to lift for it as well.
        let gas = level != Level::Simulation;
        for mph in [27.0, 45.0] {
            let s = power_out(spec, Assists::at(level), mph, 1.0, gas);
            assert!(
                s.most < by(level, [25.0, 30.0, 60.0])
                    && s.straight < by(level, [1.0, 1.2, 3.0])
                    && s.turns_on < by(level, [12.0, 12.0, 90.0]),
                "{who}, {mph} mph: {s:?}"
            );
        }
    });
}

#[test]
fn a_key_held_through_a_long_bend_holds_the_bend() {
    each(|who, spec, level| {
        if level == Level::Simulation {
            return;
        }
        for mph in [30.0, 40.0, 60.0, 80.0] {
            let slide = long_bend(spec, Assists::at(level), mph, false);
            assert!(slide < 9.0, "{who}, {mph} mph held: {slide} degrees");
        }
        for mph in [60.0, 80.0] {
            let slide = long_bend(spec, Assists::at(level), mph, true);
            assert!(slide < 12.0, "{who}, floored at {mph} mph: {slide} degrees");
        }
    });
}

#[test]
fn a_town_corner_floored_brings_the_tail_out_and_back() {
    each(|who, spec, level| {
        // The others grip more than they pull.
        if level == Level::Sport && matches!(spec.id, "coupe90" | "wedge91") {
            let s = power_out(spec, Assists::at(level), 25.0, 1.5, true);
            assert!(
                (15.0..35.0).contains(&s.most) && s.straight < 1.3,
                "{who}: {s:?}"
            );
        }
    });
}

#[test]
fn letting_go_of_a_bend_does_not_throw_the_car_the_other_way() {
    each(|who, spec, level| {
        for (mph, most) in [(30.0, 0.1), (45.0, 0.1), (60.0, 0.15), (80.0, 0.4)] {
            let (t, back) = let_go(spec, Assists::at(level), mph);
            let most = most + by(level, [0.0, 0.0, 0.5]);
            assert!(
                t < 0.8 && back < most,
                "{who}, {mph} mph: straight after {t} s, {back} back"
            );
        }
    });
}

#[test]
fn flicks_and_taps_stay_in_hand() {
    each(|who, spec, level| {
        let (t, slide) = flick(spec, Assists::at(level), 70.0);
        assert!(
            t < 0.85 && slide < by(level, [18.0, 18.0, 45.0]),
            "{who}: right to left in {t} s, {slide} degrees"
        );
        let across = tap(spec, Assists::at(level), 60.0);
        assert!((0.03..0.25).contains(&across), "{who}: a tap, {across} m");
    });
}

#[test]
fn the_brake_or_a_lift_alone_starts_no_slide() {
    each(|who, spec, level| {
        for brake in [0.0, 1.0] {
            let more = upset(spec, Assists::at(level), 40.0, brake);
            let most = by(level, [5.0, 6.0, 32.0]);
            assert!(more < most, "{who}, brake {brake}: {more} degrees");
        }
    });
}

#[test]
fn the_brake_down_the_car_turns_in_further_and_does_not_slide() {
    each(|who, spec, level| {
        let help = Assists::at(level);
        let shut = Assists {
            brake_opens: 0.0,
            ..help
        };
        let ((turned, _, slide), (before, ..)) = (turn_in(spec, help), turn_in(spec, shut));
        assert!(
            turned > before + 1.0 && slide < 7.0,
            "{who}: {turned} degrees, {before} with the lock shut, slides {slide}"
        );
    });
}

#[test]
fn a_slide_is_caught_on_the_key_against_it() {
    each(|who, spec, level| {
        let (t, _) = catches(spec, Assists::at(level));
        assert!(t < by(level, [1.4, 1.4, 1.6]), "{who}: caught in {t} s");
    });
}

#[test]
fn a_handbrake_slide_ends_by_itself_and_goes_the_same_way_each_time() {
    each(|who, spec, level| {
        let slide = |mph: f64, s: f64| handbrake(spec, Assists::at(level), 45.0 + mph, 0.6 + s);
        let s = slide(0.0, 0.0);
        assert!(s.most > 10.0 && s.straight < 2.2, "{who}: {s:?}");
        assert!(spread(slide) < 6.0, "{who}: {}", spread(slide));
    });
}

#[test]
fn rear_drive_cars_hold_a_drift_on_the_keys() {
    each(|who, spec, level| {
        if spec.drive.split()[0] == 0.0 {
            let t = drifts(spec, Assists::at(level));
            assert!(t > by(level, [2.8, 5.0, 2.0]), "{who}: {t} s of 6");
        }
        // Both keys held on for good: far out, but no spin with traction
        // control.
        let s = power_out(spec, Assists::at(level), 25.0, 3.0, true);
        assert!(s.most < by(level, [55.0, 60.0, 180.0]), "{who}: {s:?}");
    });
}

#[test]
fn the_telemetry_tells_the_slip_the_slide_and_the_cut() {
    each(|who, spec, level| {
        let mut run = Run::rolling(spec, Assists::at(level), 45.0);
        let slips = |r: &Run, i: usize| r.now.wheels[i].slip.max(r.now.wheels[i + 1].slip);
        assert!(slips(&run, 0).max(slips(&run, 2)) < 0.5, "{who}: rolling");
        assert!(run.now.slide.abs() < 0.01 && run.now.cut < 0.01, "{who}");
        // The tail out to the right: the car goes right of its nose, on rear
        // tires far past their peak.
        run.keys(0.6, |_| Keys {
            steer: 1.0,
            hand: true,
            ..Keys::default()
        });
        let t = run.now;
        assert!(t.slide < -0.1 && slips(&run, 2) > 3.0, "{who}: {t:?}");
        // At rest there is none, and from rest traction control takes some of
        // the throttle, if any helper may.
        let mut run = Run::at_rest(spec, Assists::at(level));
        assert!(
            run.now.slide.abs() < 0.01,
            "{who}: {} at rest",
            run.now.slide
        );
        let mut cut = 0.0_f64;
        run.keys(4.0, |r| {
            cut = cut.max(r.now.cut);
            GAS
        });
        let helped = level != Level::Simulation;
        assert!(helped || cut == 0.0, "{who}: {cut} cut");
        assert!((0.0..=1.0).contains(&cut), "{who}: {cut} cut");
    });
}

/// A road that climbs at 6% from x = 40 m and falls again from 140 m, with a
/// curb 15 cm high to run up at 0.
struct Rough;

impl Ground for Rough {
    fn contact(&self, x: f64, _: f64, _: f64) -> Option<Contact> {
        let (up, down) = ((x - 40.0).clamp(0.0, 100.0), (x - 140.0).clamp(0.0, 100.0));
        let slope = if up > 0.0 && down < 100.0 {
            0.06 * if down > 0.0 { -1.0 } else { 1.0 }
        } else {
            0.0
        };
        Some(Contact {
            height: 0.06 * (up - down) + if x > 0.0 { 0.15 } else { 0.0 },
            normal: DVec3::new(-slope, 1.0, 0.0).normalize(),
            surface: Surface::Asphalt,
        })
    }
}

#[test]
fn a_curb_and_a_crest_at_speed_leave_it_on_its_wheels() {
    each(|who, spec, level| {
        for mph in [100.0, 150.0] {
            let from = DVec3::new(-20.0, 0.0, 0.0);
            let mut car = Car::new(spec.clone(), from, -std::f64::consts::FRAC_PI_2);
            car.roll(mph * MPH, spec.gearbox.ratios.len() as i8);
            let mut upright = 1.0_f64;
            for _ in 0..360 {
                let c = Controls {
                    throttle: 0.5,
                    ..Default::default()
                };
                car.step(DT, &c, &Assists::at(level), &Rough);
                upright = upright.min((car.telemetry().rot * DVec3::Y).y);
            }
            let t = car.telemetry();
            assert!(
                upright > 0.9 && t.speed > 0.6 * mph * MPH && t.wheels.iter().all(|w| w.contact),
                "{who} at {mph} mph: leaned to {upright}, {t:?}"
            );
        }
    });
}

#[test]
#[ignore]
fn feel_table() {
    let tables: Vec<String> = std::thread::scope(|s| {
        let runs: Vec<_> = cars()
            .into_iter()
            .map(|(id, car)| s.spawn(move || format!("\n{id}\n{}", table(&car))))
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    eprintln!("{}", tables.join("\n"));
}

fn table(car: &CarSpec) -> String {
    let builds = [
        ("built", car.clone()),
        ("street", car.clone().fitted(Tune::STREET)),
        ("race", car.clone().fitted(Tune::RACE)),
    ];
    let columns: Vec<_> = builds
        .iter()
        .flat_map(|(parts, spec)| {
            helps().map(|(level, help)| {
                let mut c = vec![("", parts.to_string()), ("helpers", level.to_string())];
                c.extend(figures(spec, help));
                c
            })
        })
        .collect();
    let line = |k: usize| {
        let cells: String = columns.iter().map(|c| format!("{:>8}", c[k].1)).collect();
        format!("{:<22}{cells}", columns[0][k].0)
    };
    let lines: Vec<String> = (0..columns[0].len()).map(line).collect();
    lines.join("\n")
}

fn figures(spec: &CarSpec, help: Assists) -> Vec<(&'static str, String)> {
    let e = exit(spec, help);
    let (gear, rpm, passes) = passing(spec, help);
    let h = held(spec, help, 60.0, 3.0);
    let (flicks, flicked) = flick(spec, help, 70.0);
    let hand = handbrake(spec, help, 45.0, 0.6);
    let f = flat_out(spec, help);
    let mut all = vec![
        ("0-60 mph, s", format!("{:.2}", f.sixty)),
        ("quarter mile, s", format!("{:.2}", f.quarter)),
        ("  at, mph", format!("{:.0}", f.trap)),
        ("top, mph", format!("{:.0}", f.top)),
        ("60-0 mph, m", format!("{:.1}", stop(spec, help))),
        ("skidpad, g", format!("{:.2}", skidpad(spec))),
        ("first to second, s", format!("{:.2}", f.hole)),
        ("corner exit 0.2 g, s", format!("{:.2}", e.pulls)),
        ("  to 60 mph, s", format!("{:.2}", e.sixty)),
        ("  gear, kept s", format!("{}/{:.1}", e.gear, e.kept)),
        ("  revs braking, %", format!("{:.0}", 100.0 * e.revs)),
        ("cruise 65: gear", gear.to_string()),
        ("  rpm", format!("{rpm:.0}")),
        ("65 to 85 mph, s", format!("{passes:.2}")),
        ("key at 60: turns, s", format!("{:.2}", h.answer)),
        ("  too fast by, %", format!("{:.0}", 100.0 * h.over)),
        ("  g", format!("{:.2}", h.side)),
        (
            "  share of the best",
            format!("{:.2}", h.side / best_side(spec, help, 60.0)),
        ),
        ("  slide, deg", format!("{:.0}", h.slide)),
        (
            "key at 17: radius, m",
            format!("{:.1}", held(spec, help, 17.0, 4.0).radius),
        ),
        (
            "key at 130: slide",
            format!("{:.0}", held(spec, help, 130.0, 2.0).slide),
        ),
        ("right-left at 70, s", format!("{flicks:.2}")),
        ("  slide, deg", format!("{flicked:.0}")),
        ("tap at 60, m", format!("{:.2}", tap(spec, help, 60.0))),
        (
            "brake and turn, deg",
            format!("{:.0}", turn_in(spec, help).0),
        ),
        (
            "brake in a bend, +deg",
            format!("{:.0}", upset(spec, help, 40.0, 1.0)),
        ),
        (
            "lift in a bend, +deg",
            format!("{:.0}", upset(spec, help, 40.0, 0.0)),
        ),
        ("handbrake: slide, deg", format!("{:.0}", hand.most)),
        ("  straight in, s", format!("{:.2}", hand.straight)),
    ];
    for (name, mph) in [
        ("gas out at 27: slide", 27.0),
        ("gas out at 45: slide", 45.0),
    ] {
        let s = power_out(spec, help, mph, 1.0, true);
        all.extend([
            (name, format!("{:.0}", s.most)),
            ("  straight in, s", format!("{:.2}", s.straight)),
            ("  turns on, deg", format!("{:.0}", s.turns_on)),
            ("  mph after 2 s", format!("{:.0}", s.mph)),
        ]);
    }
    let gas = spread(|mph, s| power_out(spec, help, 25.0 + mph, 2.0 + s, true));
    let pull = spread(|mph, s| handbrake(spec, help, 45.0 + mph, 0.6 + s));
    let (caught, spins) = catches(spec, help);
    all.extend([
        ("caught on the key, s", format!("{caught:.2}")),
        ("  spins of 25", spins.to_string()),
        (
            "gas held 3 s: slide",
            format!("{:.0}", power_out(spec, help, 25.0, 3.0, true).most),
        ),
        ("drift held, s of 6", format!("{:.1}", drifts(spec, help))),
        ("spread gas, hand, deg", format!("{gas:.0}/{pull:.0}")),
    ]);
    all
}
