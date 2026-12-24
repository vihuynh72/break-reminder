//! The car: a rigid body on four wheels with a drivetrain, stepped together.

use crate::assists::{self, Assists, ABS_MIN_SPEED};
use crate::automatic::Asked;
use crate::body::Body;
use crate::collide::Touch;
use crate::drivetrain::Drivetrain;
use crate::engine::RPM;
use crate::gearbox::Gearbox;
use crate::spec::{AxleSpec, CarSpec, GRAVITY};
use crate::tire::Tire;
use crate::{clutch, input, suspension};
use glam::{DQuat, DVec2, DVec3};
use pitstop_core::ground::{Ground, Surface};

/// Longest inner step, s: the game steps at 60 Hz, the car ten times inside.
/// A step of the game is a whole number of nanoseconds, a hair over a
/// sixtieth, and must not take an eleventh.
const MAX_SUBSTEP: f64 = 1.0 / 600.0 + 1e-8;
const AIR_DENSITY: f64 = 1.225;
/// Helpers read slip speed over at least this road speed, m/s, so that
/// pulling away allows some slip, as real wheel speed systems do.
const SLIP_FLOOR: f64 = 5.0;
/// Below this speed, m/s, a driven wheel is braked that carries less than
/// this share of what the other one on its axle does.
const BRAKES_ONE: f64 = 8.0;
const LIGHT: f64 = 0.25;
/// The speed limiter closes the throttle over this much speed, m/s.
const LIMITER_BAND: f64 = 0.5;
/// Below this speed, m/s, the throttle in neutral selects first.
const CREEP: f64 = 1.0;
/// Counter-steer and stability control work above this speed, m/s.
const SLIDE_SPEED: f64 = 3.0;
/// The most a step may add to the car's speed, as an acceleration, m/s²:
/// several times what tires, engine, springs and gravity give, a curb hit
/// fast included.
const MAX_GAIN: f64 = 100.0;
/// A wheel's tread runs at most this much faster than the car, m/s.
const MAX_SPIN: f64 = 40.0;
/// Tipped past `TIP`, rad, more than cornering or two wheels up a curb
/// ever lean it, the car stops tipping further at `STEADY` per second and
/// is eased back onto its wheels at up to `RIGHTING` rad/s², below
/// `UPRIGHT_SPEED` m/s and less so up to twice that: a curb clipped while
/// sliding in town trips it onto two wheels, never onto its roof.
const TIP: f64 = 0.3;
const STEADY: f64 = 25.0;
const RIGHTING: f64 = 6.0;
const UPRIGHT_SPEED: f64 = 20.0;
/// Where the body can touch the ground: heights over it at rest, m, of its
/// underside and its roof, the friction each slides with, and points across
/// and along each, as shares of its half width and half length. The
/// underside is slick, so wheels still on a ledge can drag the car off it.
const BODY: [(f64, f64, [&[f64]; 2]); 2] = [
    (
        0.13,
        0.05,
        [
            &[-0.8, -0.4, 0.0, 0.4, 0.8],
            &[-0.9, -0.6, -0.3, 0.0, 0.3, 0.6, 0.9],
        ],
    ),
    (1.2, 0.35, [&[-0.7, 0.7], &[-0.3, 0.4]]),
];
/// Lying on its side or its roof, that is with its up pointing up by less
/// than this, all of it rubs with this friction, as metal on a road does.
const LIES: f64 = 0.5;
const SCRAPES: f64 = 0.6;
/// The body comes out of the ground at `RISE` m/s for each meter it is in,
/// never faster than `MAX_RISE` m/s, so the ground never throws the car.
const RISE: f64 = 1.0;
const MAX_RISE: f64 = 1.0;
/// What a sparing car's body falls faster by, on average, from one look at the
/// ground to the next than one held up in every inner step, m/s.
const BETWEEN: f64 = 2.0 * GRAVITY * MAX_SUBSTEP;

/// What the driver does this frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Controls {
    /// 0 to 1.
    pub throttle: f64,
    pub brake: f64,
    /// Pedal travel, 0 up (engaged) to 1 down. Ignored with the automatic clutch.
    pub clutch: f64,
    /// -1 full right to 1 full left: positive turns left, like yaw.
    pub steer: f64,
    pub handbrake: bool,
    /// Shift on the frame these become true.
    pub shift_up: bool,
    pub shift_down: bool,
    /// Pick a gear directly when this changes: -1 reverse, 0 neutral, 1 to 6.
    pub gear: Option<i8>,
}

/// What the game reads back to draw the car, its gauges and the shifting hand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Telemetry {
    /// The point on the ground under the center of mass at rest: the model's origin.
    pub pos: DVec3,
    pub rot: DQuat,
    pub vel: DVec3,
    /// m/s
    pub speed: f64,
    pub rpm: f64,
    /// The gear engaged, or the one the lever is moving to.
    pub gear: i8,
    /// The gear the lever is leaving; equal to `gear` when not shifting.
    pub shift_from: i8,
    /// 0 to 1 while a shift is in progress, 0 otherwise.
    pub shift_progress: f64,
    /// The throttle the engine got over the last step, 0 to 1: the pedal as
    /// the helpers eased and cut it, and none while the automatic clutch
    /// shifts up.
    pub throttle: f64,
    /// Share of the pedal's throttle that traction control and stability
    /// control held back over the last step, 0 to 1. A gear change is not in
    /// it.
    pub cut: f64,
    /// Boost pressure above the atmosphere, bar.
    pub boost: f64,
    /// Road wheel angle, rad, positive left.
    pub steer: f64,
    pub steering_wheel: f64,
    /// How far the car slides: the rear axle's direction of travel against
    /// the nose, rad, positive left, so negative with the tail out in a left
    /// turn. Nothing in a turn the tires roll through, however tight, nor at
    /// rest.
    pub slide: f64,
    pub stalled: bool,
    /// Front left, front right, rear left, rear right.
    pub wheels: [WheelTelemetry; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WheelTelemetry {
    /// Wheel center in the world.
    pub center: DVec3,
    /// Steer angle, rad, and the wheel's turn about its axle, rad.
    pub steer: f64,
    pub spin: f64,
    /// rad/s
    pub omega: f64,
    pub slip_ratio: f64,
    /// rad
    pub slip_angle: f64,
    /// Both as a share of the slip the tire grips best at: at 1 it does, and
    /// beyond it slides.
    pub slip: f64,
    /// Load on the tire, N.
    pub load: f64,
    pub contact: bool,
}

#[derive(Debug, Clone, Default)]
struct Wheel {
    omega: f64,
    angle: f64,
    /// Strut length, m.
    length: f64,
    steer: f64,
    load: f64,
    contact: bool,
    tire: Tire,
    /// Contact point speed along the tire, m/s.
    speed: f64,
    /// Slip ratio from wheel and road speed, as a wheel speed sensor sees it.
    slip: f64,
    /// Surface friction scale under the tire.
    grip: f64,
    /// Share of brake ABS lets off.
    release: f64,
}

#[derive(Debug, Clone)]
pub struct Car {
    pub(crate) spec: CarSpec,
    pub(crate) body: Body,
    wheels: [Wheel; 4],
    pub(crate) drivetrain: Drivetrain,
    steer: f64,
    /// Controls as given, and as the keyboard helpers eased them, at the last step.
    last: Controls,
    smoothed: Controls,
    /// The throttle the engine got over the last step, and the share of it
    /// the helpers held back.
    fed: f64,
    held_back: f64,
    /// How much the driver wants the slide the car is in, 0 to 1, and how
    /// long the throttle has been down, as a share of what asks for one.
    wanted: f64,
    floored: f64,
    /// Slip traction control allows, as a multiple of the tires' peak, and
    /// its running total.
    allowed: f64,
    cut: f64,
    /// Time since the lever last settled in a gear, s.
    since_shift: f64,
    /// Whether the automatic clutch is letting the car pull away.
    pulling_away: bool,
    /// Stability control's share for this step, and the wheel it brakes.
    stability: (f64, usize),
    /// Center of mass and rotation when the last step began, and how long it
    /// took, s, for telling where on its way the car met something.
    pub(crate) start: (DVec3, DQuat),
    pub(crate) took: f64,
    /// Looks at the ground at most 118 times a step instead of up to 550, for
    /// the cars around the player's own.
    pub sparing: bool,
    /// Where the posts stood that it broke off last: it drives on over them.
    pub(crate) broken: [DVec2; 8],
    /// How its body touched the ground in the last step.
    scraped: Option<Touch>,
}

impl Car {
    /// A car at rest in neutral with the engine idling. `pos` is the ground
    /// point under the center of mass, as `Telemetry::pos` reports it.
    pub fn new(spec: CarSpec, pos: DVec3, yaw: f64) -> Self {
        let front_share = spec.rear.z / (spec.rear.z - spec.front.z);
        let wheel = |axle: &AxleSpec, share: f64| Wheel {
            length: axle.free_length - spec.mass * GRAVITY * share / 2.0 / axle.spring,
            ..Default::default()
        };
        let front = wheel(&spec.front, front_share);
        let rear = wheel(&spec.rear, 1.0 - front_share);
        let center = pos + DVec3::Y * spec.cg_height;
        let rot = DQuat::from_rotation_y(yaw);
        Self {
            start: (center, rot),
            took: 0.0,
            sparing: false,
            broken: [DVec2::NAN; 8],
            scraped: None,
            body: Body {
                pos: center,
                rot,
                vel: DVec3::ZERO,
                spin: DVec3::ZERO,
                mass: spec.mass,
                inertia: spec.inertia,
            },
            wheels: [front.clone(), front, rear.clone(), rear],
            drivetrain: Drivetrain::new(&spec),
            steer: 0.0,
            last: Controls::default(),
            smoothed: Controls::default(),
            fed: 0.0,
            held_back: 0.0,
            wanted: 1.0,
            floored: 0.0,
            allowed: 1.0,
            cut: 0.0,
            since_shift: 1.0,
            pulling_away: false,
            stability: (0.0, 0),
            spec,
        }
    }

    pub fn step(&mut self, dt: f64, controls: &Controls, assists: &Assists, ground: &dyn Ground) {
        if dt <= 0.0 {
            return;
        }
        (self.start, self.took) = ((self.body.pos, self.body.rot), dt);
        self.scraped = None;
        let ahead = self.body.vel.dot(self.body.rot * DVec3::NEG_Z);
        let eased = input::ease(*controls, &self.smoothed, ahead, dt, assists);
        let mut c = *controls;
        if assists.pedals {
            (c.throttle, c.brake) = (eased.throttle, eased.brake);
        }
        if assists.steering {
            c.steer = eased.steer;
        }
        let clutch_free = assists.auto_clutch || clutch::engagement(controls.clutch) < 0.1;
        self.shift(controls, clutch_free);
        let gearbox = &self.drivetrain.gearbox;
        // With the automatic clutch the throttle pulls away from neutral.
        if assists.auto_clutch
            && gearbox.gear() == 0
            && gearbox.shifting_from().is_none()
            && c.throttle > 0.0
            && ahead.abs() < CREEP
        {
            self.drivetrain.request(1, true);
        }
        let (rear, yaw_rate) = (self.travel(self.spec.rear.z), self.yaw_rate());
        let asked = Asked {
            throttle: c.throttle,
            brake: c.brake,
            lateral: yaw_rate * ahead,
            race: assists.race_shift,
        };
        let next = self
            .drivetrain
            .next_gear(assists.auto_shift, dt, asked, ahead);
        if let Some(g) = next {
            self.drivetrain.request(g, clutch_free);
        }
        // The key held into a slide, toward where the nose turns.
        let into = (-c.steer * rear.signum()).clamp(0.0, 1.0);
        self.wanted = match assists.wanted {
            Some(time) => into.max(self.wanted - dt / time),
            None => 1.0,
        };
        let peak = self.spec.rear.tire.peak_angle.atan();
        let throttle = if c.handbrake { 1.0 } else { c.throttle };
        self.floored = assists::floored(self.floored, throttle, dt);
        let asked = self.wanted * self.floored;
        let side = (yaw_rate * ahead).abs() / (self.spec.rear.tire.mu_y * GRAVITY);
        self.allowed = assists.allowed(rear.abs(), peak, side, ahead.abs(), asked);
        let most = self.spec.steering.max_angle;
        self.steer = if assists.steering {
            c.steer * input::lock_in(&self.spec, ahead, assists, c.brake)
        } else {
            c.steer.clamp(-1.0, 1.0) * most
        };
        if assists.trail && ahead > SLIDE_SPEED {
            if c.steer * rear > 0.0 {
                self.steer += c.steer * input::catch(rear.abs(), peak);
            }
            let trails = input::follow(self.travel(self.spec.front.z), peak);
            self.steer = (self.steer + (1.0 - c.steer.abs()) * trails).clamp(-most, most);
        }
        // Against a sliding rear, unless the driver asks for the slide.
        let sliding = ahead > SLIDE_SPEED && !c.handbrake;
        if assists.counter_steer && sliding {
            let more = input::counter_steer(&self.spec, rear, yaw_rate, self.wanted);
            self.steer = (self.steer + more).clamp(-most, most);
        }
        self.stability = if assists.stability && sliding {
            // By what the ground under the wheels gives, as each is loaded.
            let load: f64 = self.wheels.iter().map(|w| w.load).sum();
            let held: f64 = self.wheels.iter().map(|w| w.load * w.grip).sum();
            let ground = if load > 0.0 { held / load } else { 1.0 };
            let grip = ground * self.spec.rear.tire.mu_y * GRAVITY;
            let (share, wheel) = assists::stability(yaw_rate, ahead, grip);
            (share * assists.minds(rear.abs(), ahead), wheel)
        } else {
            (0.0, 0)
        };
        let before = self.body.clone();
        let n = (dt / MAX_SUBSTEP).ceil();
        (self.fed, self.held_back) = (0.0, 0.0);
        for i in 0..n as usize {
            // Twice a step is enough to hold up a body.
            let rests = !self.sparing || i % 5 == 0;
            let [fed, held_back] = self.substep(dt / n, &c, assists, ground, rests);
            self.fed += fed / n;
            self.held_back += held_back / n;
        }
        self.keep_upright(dt);
        self.bound(&before, dt);
        self.last = *controls;
        self.smoothed = c;
    }

    /// Tipped past `TIP`, on its side or its nose, damps the spin that takes
    /// the car further over and turns it back toward its wheels.
    fn keep_upright(&mut self, dt: f64) {
        let b = &mut self.body;
        let help = (2.0 - b.vel.length() / UPRIGHT_SPEED).clamp(0.0, 1.0);
        let up = b.rot * DVec3::Y;
        if help == 0.0 || up.y > TIP.cos() {
            return;
        }
        // Spin about this axis turns the car's up toward the sky.
        let back = up.cross(DVec3::Y).normalize_or_zero();
        let rate = b.spin.dot(back);
        let mut to = rate;
        if rate < 0.0 {
            to *= (-STEADY * help * dt).exp();
        }
        to += RIGHTING * help * dt;
        b.spin += back * (to - rate);
    }

    /// Holds a step to what the car's own forces can do: no faster by more
    /// than `MAX_GAIN` and nothing that is not a number, so a contact or a
    /// patch of ground solved badly can neither throw the car nor poison the
    /// drivetrain. A step that went wrong that way leaves the car at rest
    /// where it was.
    pub(crate) fn bound(&mut self, before: &Body, dt: f64) {
        let b = &self.body;
        let finite =
            b.pos.is_finite() && b.rot.is_finite() && b.vel.is_finite() && b.spin.is_finite();
        if !finite || self.wheels.iter().any(|w| !w.omega.is_finite()) {
            self.body = Body {
                vel: DVec3::ZERO,
                spin: DVec3::ZERO,
                ..before.clone()
            };
            for w in &mut self.wheels {
                w.omega = 0.0;
                w.tire = Tire::default();
            }
            return;
        }
        let (was, now) = (before.vel.length(), b.vel.length());
        let most = was + MAX_GAIN * dt;
        if now > most {
            let k = most / now;
            self.body.vel *= k;
            self.body.spin *= k;
            for w in &mut self.wheels {
                w.omega *= k;
            }
        }
        // Nor may a wheel's tread run much faster than the road, as an
        // engine at its limit in first, spinning the tires, makes it.
        let road = self.body.vel.length() + MAX_SPIN;
        for i in 0..4 {
            let most = road / self.axle(i).tire.radius;
            self.wheels[i].omega = self.wheels[i].omega.clamp(-most, most);
        }
    }

    /// The direction an axle at `z` in the body travels in against the nose,
    /// rad, positive left.
    fn travel(&self, z: f64) -> f64 {
        let local = self.body.rot.inverse() * self.body.vel;
        (-local.x - self.yaw_rate() * z).atan2(-local.z)
    }

    /// rad/s, positive left.
    fn yaw_rate(&self) -> f64 {
        self.body.spin.dot(self.body.rot * DVec3::Y)
    }

    fn shift(&mut self, c: &Controls, clutch_free: bool) {
        let gear = self.drivetrain.gearbox.gear();
        let target = if c.shift_up && !self.last.shift_up {
            Some(gear + 1)
        } else if c.shift_down && !self.last.shift_down {
            Some(gear - 1)
        } else if c.gear != self.last.gear {
            c.gear
        } else {
            None
        };
        if let Some(g) = target {
            self.drivetrain.request(g, clutch_free);
        }
    }

    fn mount(&self, i: usize) -> DVec3 {
        let axle = self.axle(i);
        let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
        self.body.pos + self.body.rot * DVec3::new(side * axle.half_track, axle.mount_y, axle.z)
    }

    fn axle(&self, i: usize) -> &AxleSpec {
        if i < 2 {
            &self.spec.front
        } else {
            &self.spec.rear
        }
    }

    /// Returns the throttle the engine got, and the share the helpers held
    /// back. `rests` says whether the body, too, meets the ground.
    fn substep(
        &mut self,
        h: f64,
        c: &Controls,
        assists: &Assists,
        ground: &dyn Ground,
        rests: bool,
    ) -> [f64; 2] {
        let up = self.body.rot * DVec3::Y;
        let steering = &self.spec.steering;
        let (left, right) = ackermann(self.steer, steering.wheelbase, self.spec.front.half_track);

        // Struts.
        let mut hits = [None; 4];
        let mut push = [0.0; 4];
        for i in 0..4 {
            let (mount, axle) = (self.mount(i), self.axle(i).clone());
            let w = &mut self.wheels[i];
            let near_y = mount.y - w.length - axle.tire.radius;
            hits[i] = if self.sparing {
                suspension::follow(ground, mount, -up, &axle, near_y, w.length)
            } else {
                suspension::cast(ground, mount, -up, &axle, near_y)
            };
            if let Some(hit) = hits[i] {
                let rate = if w.contact {
                    (hit.length - w.length) / h
                } else {
                    0.0
                };
                push[i] = suspension::force(&axle, hit.length, rate);
                w.length = hit.length;
            } else {
                w.length = axle.travel;
            }
            w.contact = hits[i].is_some();
        }
        for (a, bar) in [
            (0, self.spec.front.anti_roll),
            (2, self.spec.rear.anti_roll),
        ] {
            let roll = bar * (self.wheels[a + 1].length - self.wheels[a].length);
            push[a] += roll;
            push[a + 1] -= roll;
        }

        // Tires.
        let body = &self.body;
        let mut force = DVec3::new(0.0, -self.spec.mass * GRAVITY, 0.0)
            - body.vel * body.vel.length() * 0.5 * AIR_DENSITY * self.spec.drag_area;
        let mut torque = DVec3::ZERO;
        let mut rolling = [0.0; 4];
        // Driven wheels before the tires pull on them: the speed a closed
        // clutch held the engine to at the end of the last substep.
        let carrier = self
            .drivetrain
            .shaft(self.wheels.each_ref().map(|w| w.omega));
        for i in 0..4 {
            let axle = if i < 2 {
                &self.spec.front
            } else {
                &self.spec.rear
            };
            let w = &mut self.wheels[i];
            w.steer = [left, right, 0.0, 0.0][i];
            w.load = 0.0;
            w.slip = 0.0;
            let Some(hit) = hits[i] else {
                w.tire = Tire::default();
                continue;
            };
            w.load = push[i].max(0.0);
            let heading = body.rot * (DQuat::from_rotation_y(w.steer) * DVec3::NEG_Z);
            let fwd = (heading - hit.normal * heading.dot(hit.normal)).normalize();
            let side = fwd.cross(hit.normal);
            let v = body.point_velocity(hit.point);
            let (grip, roll) = surface(hit.surface);
            w.grip = grip;
            w.speed = v.dot(fwd);
            w.slip = (w.omega * axle.tire.radius - w.speed) / w.speed.abs().max(SLIP_FLOOR);
            let f = w
                .tire
                .step(&axle.tire, h, w.speed, v.dot(side), w.omega, w.load, grip);
            let total = hit.normal * w.load + fwd * f.x + side * f.y;
            force += total;
            torque += (hit.point - body.pos).cross(total);
            w.omega -= f.x * axle.tire.radius / axle.wheel_inertia * h;
            rolling[i] = axle.tire.rolling_resistance * roll * w.load * axle.tire.radius;
        }

        // Drivetrain, with the speed limiter, traction control and the
        // automatic clutch on the pedals.
        let ahead = self.body.vel.dot(self.body.rot * DVec3::NEG_Z);
        let limiter = ((self.spec.speed_limit - ahead) / LIMITER_BAND).clamp(0.0, 1.0);
        let gearbox = &self.drivetrain.gearbox;
        let driven = self.drivetrain.driven();
        let driven = || {
            self.wheels
                .iter()
                .zip(driven)
                .filter(|(_, d)| *d)
                .map(|(w, _)| w)
        };
        let mut cut = 0.0;
        if assists.traction_control {
            let drive = if gearbox.gear() < 0 { -1.0 } else { 1.0 };
            let slip = driven().fold(f64::MIN, |a, w| a.max(w.slip * drive));
            let allowed = self.spec.driven_axle().tire.peak_slip * self.allowed;
            (self.cut, cut) = assists::traction(self.cut, slip, allowed, h);
        } else {
            self.cut = 0.0;
        }
        let leaves = (1.0 - cut) * (1.0 - self.stability.0);
        let mut throttle = c.throttle.clamp(0.0, 1.0) * limiter * leaves;
        let rpm = self.drivetrain.engine.rpm();
        let gearbox_rpm = Gearbox::ratio_of(&self.spec.gearbox, gearbox.gear()) * carrier / RPM;
        let engagement = if !assists.auto_clutch {
            clutch::engagement(c.clutch)
        } else if gearbox.shifting_from().is_some() {
            throttle = assists::rev_match(rpm, gearbox_rpm);
            self.since_shift = 0.0;
            self.pulling_away = false;
            0.0
        } else if c.handbrake {
            // Open, so the rear wheels can lock, and closing again after.
            self.since_shift = 0.0;
            0.0
        } else {
            self.since_shift += h;
            let (spec, tire) = (&self.spec, &self.spec.driven_axle().tire);
            let ratio = Gearbox::ratio_of(&spec.gearbox, gearbox.gear()).abs();
            let road: f64 = driven().map(|w| w.load * w.grip).sum();
            let grip = road * tire.mu_x * tire.radius
                / (ratio * spec.gearbox.efficiency * spec.clutch.torque).max(1e-9);
            let since = self.since_shift;
            let away = &mut self.pulling_away;
            let (e, t) = assists::auto_clutch(spec, rpm, gearbox_rpm, throttle, since, grip, away);
            throttle = t;
            // Traction control eases the clutch too while pulling away, or a
            // slipping clutch would keep spinning the wheels whatever the
            // engine makes.
            if *away {
                e * (1.0 - cut)
            } else {
                e
            }
        };
        let spins = self.wheels.each_ref().map(|w| w.omega);
        let t = self.drivetrain.step(h, throttle, engagement, spins);
        for (i, torque) in t.into_iter().enumerate() {
            self.wheels[i].omega += torque / self.axle(i).wheel_inertia * h;
        }

        // At low speed a driven wheel that carries little is braked down to
        // the speed of the other one on its axle, or it would spin and take
        // all the torque, and the car would stand.
        if self.body.vel.length() < BRAKES_ONE {
            let driven = self.drivetrain.driven();
            for (light, other) in [(0, 1), (1, 0), (2, 3), (3, 2)] {
                let carries = self.wheels[light].load;
                if driven[light] && carries < LIGHT * self.wheels[other].load {
                    let axle = self.axle(light);
                    let most = axle.brake_torque / axle.wheel_inertia * h;
                    let faster = self.wheels[light].omega - self.wheels[other].omega;
                    self.wheels[light].omega -= faster.clamp(-most, most);
                }
            }
        }

        // Brakes, which can hold a wheel still, with ABS letting off.
        for i in 0..4 {
            let axle = if i < 2 {
                &self.spec.front
            } else {
                &self.spec.rear
            };
            let w = &mut self.wheels[i];
            let (esc, braked) = self.stability;
            let pedal = c.brake.clamp(0.0, 1.0);
            let pedal = if i == braked {
                pedal.max(esc)
            } else {
                pedal * (1.0 - esc)
            };
            w.release = if assists.abs && pedal > 0.0 && w.speed.abs() > ABS_MIN_SPEED {
                let slip = w.slip * w.speed.signum();
                assists::abs(w.release, slip, axle.tire.peak_slip, h)
            } else {
                0.0
            };
            let mut hold = pedal * axle.brake_torque * (1.0 - w.release) + rolling[i];
            if c.handbrake {
                hold += axle.handbrake_torque;
            }
            let stop = hold / axle.wheel_inertia * h;
            w.omega -= w.omega.clamp(-stop, stop);
            w.angle = (w.angle + w.omega * h) % std::f64::consts::TAU;
        }

        self.body.integrate(h, force, torque);
        let held = |w: &Wheel| w.contact && w.length > suspension::BUMP_STOP;
        if rests && !self.wheels.iter().all(held) {
            self.rest_body(ground);
        }
        [throttle, 1.0 - leaves]
    }

    /// Where the body can touch the ground, how deep it is in it there, m, and
    /// the friction it slides with.
    fn depths<'a>(
        &'a self,
        ground: &'a dyn Ground,
    ) -> impl Iterator<Item = (DVec3, f64, f64)> + 'a {
        let (half, spec, body) = (self.spec.half_extents, &self.spec, &self.body);
        let lies = (body.rot * DVec3::Y).y < LIES;
        BODY.into_iter().flat_map(move |(y, friction, [xs, zs])| {
            let friction = if lies { SCRAPES } else { friction };
            let all = zs.iter().flat_map(move |z| xs.iter().map(move |x| (x, z)));
            all.filter_map(move |(x, z)| {
                let at = DVec3::new(x * half.x, y - spec.cg_height, z * half.y + spec.box_offset);
                let p = body.pos + body.rot * at;
                let under = ground.contact(p.x, p.z, p.y)?;
                Some((p, under.height - p.y, friction))
            })
        })
    }

    /// How deep the lowest of the body is in `ground`, m.
    #[cfg(test)]
    pub(crate) fn sunk(&self, ground: &dyn Ground) -> f64 {
        self.depths(ground).fold(f64::MIN, |d, p| d.max(p.1))
    }

    /// Stops the body where it touches the ground, as it can once a wheel
    /// hangs or its spring is at its end: on its belly over an edge, on its
    /// side or its roof, or down from a fall.
    fn rest_body(&mut self, ground: &dyn Ground) {
        let more = if self.sparing { BETWEEN } else { 0.0 };
        let deep = self.depths(ground).filter(|p| p.1 > 0.0);
        let rise = |deep: f64| (deep * RISE + more).min(MAX_RISE);
        let mut points: Vec<_> = deep.map(|(p, d, f)| (p, rise(d), f, 0.0)).collect();
        let (spec, body) = (&self.spec, &mut self.body);
        let (vel, spin) = (body.vel, body.spin);
        // Each push turns the car on the other points, so in a few rounds
        // each takes back what the others made too much.
        for _ in 0..8 {
            for (p, rise, _, push) in &mut points {
                // Straight up, or a curb met at speed would be a ramp.
                let short = *rise - body.point_velocity(*p).y;
                let more = (short / body.inverse_mass(*p, DVec3::Y)).max(-*push);
                *push += more;
                body.apply_impulse(DVec3::Y * more, *p);
            }
        }
        for &(p, _, friction, push) in &points {
            let slide = body.point_velocity(p).with_y(0.0);
            let way = slide.normalize_or_zero();
            let rub = (friction * push).min(slide.length() / body.inverse_mass(p, way));
            body.apply_impulse(-way * rub, p);
        }
        // Of the whole step it keeps the hardest touch and all of the push.
        let hardest = points.iter().max_by(|a, b| a.3.total_cmp(&b.3));
        let Some(&(p, ..)) = hardest.filter(|h| h.3 > 0.0) else {
            return;
        };
        let v = vel + spin.cross(p - body.pos);
        let up = (body.rot.inverse() * (p - body.pos)).y + spec.cg_height;
        let touch = Touch {
            at: [p; 2],
            dir: DVec3::Y,
            into: (-v.y).max(0.0),
            own: -v.y,
            along: v.with_y(0.0),
            impulse: (body.vel - vel) * body.mass,
            high: [up; 2],
            broke: false,
        };
        let kept = self.scraped.unwrap_or(touch);
        let harder = if touch.into > kept.into { touch } else { kept };
        let before = self.scraped.map_or(DVec3::ZERO, |t| t.impulse);
        self.scraped = Some(Touch {
            impulse: before + touch.impulse,
            ..harder
        });
    }

    /// How the car's body touched the ground in the last step, if it did:
    /// its hardest touch, with all the push it got. `Touch::dir` is up.
    pub fn scraped(&self) -> Option<Touch> {
        self.scraped
    }

    pub fn telemetry(&self) -> Telemetry {
        let up = self.body.rot * DVec3::Y;
        let gearbox = &self.drivetrain.gearbox;
        let gear = gearbox.gear();
        Telemetry {
            pos: self.body.pos - up * self.spec.cg_height,
            rot: self.body.rot,
            vel: self.body.vel,
            speed: self.body.vel.length(),
            rpm: self.drivetrain.engine.rpm(),
            gear,
            shift_from: gearbox.shifting_from().unwrap_or(gear),
            shift_progress: gearbox.progress(&self.spec.gearbox),
            throttle: self.fed,
            cut: self.held_back,
            boost: self.drivetrain.turbo.bar(&self.spec.turbo),
            steer: self.steer,
            steering_wheel: self.steer * self.spec.steering.ratio,
            slide: self.travel(self.spec.rear.z) * (self.body.vel.length() / SLIDE_SPEED).min(1.0),
            stalled: self.drivetrain.engine.stalled,
            wheels: std::array::from_fn(|i| {
                let w = &self.wheels[i];
                let tire = &self.axle(i).tire;
                let (slip_ratio, slip_angle) = w.tire.slip(tire);
                WheelTelemetry {
                    center: self.mount(i) - up * w.length,
                    steer: w.steer,
                    spin: w.angle,
                    omega: w.omega,
                    slip_ratio,
                    slip_angle,
                    slip: w.tire.share(tire).length(),
                    load: w.load,
                    contact: w.contact,
                }
            }),
        }
    }

    /// Turns the car about its center of mass to `rot`, as a scene to test
    /// from needs.
    pub fn set_rotation(&mut self, rot: DQuat) {
        self.body.rot = rot;
    }

    /// Adds momentum `impulse` (N·s) at world point `at`.
    pub fn apply_impulse(&mut self, impulse: DVec3, at: DVec3) {
        self.body.apply_impulse(impulse, at);
    }

    /// Puts other parts on the car, on the move as well: `spec` is this car
    /// with other numbers.
    pub fn fit(&mut self, spec: CarSpec) {
        self.drivetrain.spec = spec.clone();
        self.spec = spec;
    }

    /// Puts the car in `gear` rolling straight at `speed`, engine and wheels matched.
    pub fn roll(&mut self, speed: f64, gear: i8) {
        self.body.vel = self.body.rot * DVec3::NEG_Z * speed;
        for i in 0..4 {
            self.wheels[i].omega = speed / self.axle(i).tire.radius;
        }
        let gearbox = &mut self.drivetrain.gearbox;
        gearbox.begin(gear);
        gearbox.update(&self.spec.gearbox, 1.0);
        self.drivetrain.engine.omega = gearbox.ratio(&self.spec.gearbox) * self.wheels[2].omega;
    }
}

/// Inner wheel turns more, so both roll about one center.
fn ackermann(angle: f64, wheelbase: f64, half_track: f64) -> (f64, f64) {
    if angle.abs() < 1e-9 {
        return (angle, angle);
    }
    let radius = wheelbase / angle.tan();
    (
        (wheelbase / (radius - half_track)).atan(),
        (wheelbase / (radius + half_track)).atan(),
    )
}

/// Grip and rolling resistance of each surface relative to asphalt.
fn surface(s: Surface) -> (f64, f64) {
    match s {
        Surface::Asphalt => (1.0, 1.0),
        Surface::Sidewalk => (0.9, 1.1),
        Surface::Grass => (0.55, 4.0),
    }
}
