//! The automatic gearbox: when it shifts, and the creep its torque
//! converter gives at rest.
//!
//! It shifts on the engine speed the road gives, not the engine's own, so a
//! slipping clutch pulling away never reads as revs to shift on. The shift
//! points follow the driver's demand, the throttle smoothed, quicker up than
//! down, so a key tapped to hold a speed reads as the steady foot it stands
//! for. What keeps it from hunting: a gear is held a while after each
//! shift, an upshift lands well above the next downshift point, and a
//! downshift well below the next upshift point. A key held down pulls in
//! the gear it is in, as a press to hold a speed in town should: it kicks
//! down, two gears at most, into the gear that turns the engine nearest its
//! most torque, a moment after the key goes down if the engine would lug,
//! and otherwise only once the key has been held well past such a press, and
//! not again while the key keeps coming back down. It holds its gear through
//! a corner and a moment after.
//!
//! Driven hard ([`Asked::race`]) it keeps the engine ready as well: while the
//! brake is down and a moment after, and once the throttle key has been down
//! longer than a tap, it goes straight to the lowest gear with a good pull
//! left in it before the redline. At a cruise it is the same gearbox.

use crate::engine::{Engine, RPM};
use crate::gearbox::Gearbox;
use crate::spec::{CarSpec, GRAVITY};

/// After a shift the gear is held this long, s, unless the engine would run
/// past its redline or below idle.
const HOLD: f64 = 1.0;
/// How quickly the demand follows the throttle up and down, s.
const DEMAND_UP: f64 = 0.5;
const DEMAND_DOWN: f64 = 3.0;
/// A throttle held down this long, s, kicks down when the engine is below
/// `USEFUL` of its most torque, and otherwise when held `LONG`.
const KICKDOWN: f64 = 0.6;
const LONG: f64 = 1.5;
const USEFUL: f64 = 0.8;
/// After a kickdown the upshift points stay a floored throttle's while the
/// throttle keeps going back down, and fade back over this long once it
/// stops, s; until under `KEEP` a long press does not kick down again.
const KICKED: f64 = 4.0;
const KEEP: f64 = 0.05;
/// Sideways acceleration that holds the gear, m/s², and for how long after, s.
const CORNER: f64 = 3.0;
const CORNER_HOLD: f64 = 1.5;
/// Share of the engine's torque at idle that the converter puts through at
/// rest, which creeps the car along at a walk.
const CREEP: f64 = 0.2;
/// Driven hard: the brake key down this long, s, is more than a dab, and the
/// engine is kept ready for `READY` after it; the throttle key down this long
/// is more than a tap; and a gear is kept at least `BETWEEN`.
const DAB: f64 = 0.25;
const READY: f64 = 1.5;
const TAP: f64 = 0.25;
const BETWEEN: f64 = 0.25;
/// The lowest gear of use still pulls flat out this long before the redline,
/// s, with `CARRIED` of the car on two driven tires, and leaves at least
/// `ROOM` of the redline, or fast, where a gear lasts long, the speed a shift
/// costs would call for the last gear back.
const PULL: f64 = 1.0;
const ROOM: f64 = 0.1;
const CARRIED: f64 = 0.7;

#[derive(Debug, Clone, Default)]
pub struct Automatic {
    /// The throttle as the shift points read it, 0 to 1, how long it has
    /// been held down, s, and the engine speed when it went down, rpm.
    demand: f64,
    floored: f64,
    pressed_at: f64,
    /// 1 just after a kickdown, fading.
    kicked: f64,
    /// The gear last seen, and the time since it changed, s.
    gear: i8,
    held: f64,
    /// Time since the car last cornered hard, s.
    straight: f64,
    /// How long the brake has been down, s, and for how much longer the
    /// engine is kept ready.
    braked: f64,
    ready: f64,
}

/// What the automatic reads of the driver and the road in a step.
#[derive(Debug, Clone, Copy, Default)]
pub struct Asked {
    /// The pedals, 0 to 1.
    pub throttle: f64,
    pub brake: f64,
    /// Cornering, m/s².
    pub lateral: f64,
    /// Whether the car is driven hard ([`crate::Assists::race_shift`]).
    pub race: bool,
}

impl Automatic {
    /// The gear to move to, if any, from `gear` with the engine turning at
    /// `rpm` with the clutch closed. Called each step of `dt`; leaves reverse
    /// to the driver.
    pub fn decide(
        &mut self,
        spec: &CarSpec,
        gear: i8,
        rpm: f64,
        asked: Asked,
        dt: f64,
    ) -> Option<i8> {
        let throttle = asked.throttle.clamp(0.0, 1.0);
        let tau = if throttle > self.demand {
            DEMAND_UP
        } else {
            DEMAND_DOWN
        };
        self.demand += (throttle - self.demand) * (1.0 - (-dt / tau).exp());
        if throttle > 0.9 && self.floored == 0.0 {
            self.pressed_at = rpm;
        }
        self.floored = if throttle > 0.9 {
            self.floored + dt
        } else {
            0.0
        };
        self.kicked = if throttle > 0.9 && self.kicked > KEEP {
            1.0
        } else {
            self.kicked * (-dt / KICKED).exp()
        };
        self.held = if gear == self.gear {
            self.held + dt
        } else {
            0.0
        };
        self.gear = gear;
        self.straight = if asked.lateral.abs() > CORNER {
            0.0
        } else {
            self.straight + dt
        };
        self.braked = if asked.brake > 0.5 {
            self.braked + dt
        } else {
            0.0
        };
        self.ready = if self.braked > DAB {
            READY
        } else {
            self.ready - dt
        };
        let top = spec.gearbox.ratios.len() as i8;
        if gear < 1 {
            return None;
        }
        let (idle, red) = (spec.engine.idle_rpm, spec.engine.redline_rpm);
        let up = |demand: f64| idle + (red - 200.0 - idle) * (0.3 + 0.7 * demand * demand);
        let down = |demand: f64| idle + 300.0 + 2000.0 * demand * demand;
        let ratio = |g| Gearbox::ratio_of(&spec.gearbox, g);
        let rpm_in = |g| rpm * ratio(g) / ratio(gear);
        let demand = self.demand;
        // At the limiter or about to lug, at once.
        if gear < top && rpm > red - 150.0 {
            return Some(gear + 1);
        }
        if gear > 1 && rpm < idle + 150.0 {
            let lower = (1..gear).rev().find(|&g| rpm_in(g) > idle + 300.0);
            return Some(lower.unwrap_or(1));
        }
        let pressed = self.floored > TAP;
        if asked.race && (pressed || self.ready > 0.0) {
            if pressed {
                self.kicked = 1.0;
            }
            let lowest = || (1..gear).find(|&g| pulls_on(spec, g, rpm_in(g)));
            return (self.held > BETWEEN).then(lowest).flatten();
        }
        let (peak, useful, _) = torque_band(spec);
        let lugging = self.pressed_at < useful;
        let wait = if lugging { KICKDOWN } else { LONG };
        if self.floored > wait
            && self.pressed_at < down(1.0)
            && self.held > KICKDOWN
            && (lugging || self.kicked < KEEP)
        {
            // Into the gear that turns the engine nearest its most torque,
            // if nearer than now.
            let off = |g: i8| (rpm_in(g) - peak).abs();
            let fits = |g: i8| g >= 1 && rpm_in(g) < 0.8 * up(1.0) && off(g) < off(gear);
            let best = [gear - 2, gear - 1]
                .into_iter()
                .filter(|&g| fits(g))
                .min_by(|&a, &b| off(a).total_cmp(&off(b)));
            if let Some(g) = best {
                self.kicked = 1.0;
                return Some(g);
            }
        }
        if self.held < HOLD {
            return None;
        }
        // Only into a gear the foot would have to press a good deal harder
        // to shift down from again.
        let firmer = (demand + 0.2).min(1.0);
        if gear < top
            && rpm > up(demand.max(self.kicked))
            && self.straight > CORNER_HOLD
            && rpm_in(gear + 1) > down(firmer) + 100.0
        {
            Some(gear + 1)
        } else if gear > 1
            // Held down, only a kickdown shifts down; let go, it never does.
            && self.floored == 0.0
            && rpm < down(demand.min(throttle))
            && rpm_in(gear - 1) < 0.85 * up(demand)
        {
            Some(gear - 1)
        } else {
            None
        }
    }
}

/// Whether `gear`, turning the engine at `rpm`, still pulls for `PULL` s flat
/// out before the redline, by the engine's most torque or as much of it as
/// the driven tires take.
fn pulls_on(spec: &CarSpec, gear: i8, rpm: f64) -> bool {
    let ratio = Gearbox::ratio_of(&spec.gearbox, gear);
    let tire = &spec.driven_axle().tire;
    let (_, _, torque) = torque_band(spec);
    let engine = torque * spec.gearbox.efficiency * ratio / tire.radius / spec.mass;
    let carried = if spec.drive.split().contains(&0.0) {
        CARRIED
    } else {
        1.0
    };
    let pull = engine.min(carried * tire.mu_x * GRAVITY);
    let red = spec.engine.redline_rpm;
    rpm + (PULL * pull / tire.radius * ratio / RPM).max(ROOM * red) < red
}

/// The engine speed of its most torque, the lowest at which it makes
/// `USEFUL` of that, rpm, and that torque, N·m.
fn torque_band(spec: &CarSpec) -> (f64, f64, f64) {
    let curve = &spec.engine.torque_curve;
    let (peak, most) = curve
        .iter()
        .copied()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or_default();
    let want = USEFUL * most;
    let useful = curve.windows(2).find(|w| w[1].1 >= want).map_or(0.0, |w| {
        let ((r0, t0), (r1, t1)) = (w[0], w[1]);
        r0 + (r1 - r0) * ((want - t0) / (t1 - t0)).clamp(0.0, 1.0)
    });
    (peak, useful, most)
}

/// The share of the clutch's torque the converter carries at rest.
pub fn creep(spec: &CarSpec) -> f64 {
    CREEP * Engine::full_torque(&spec.engine, spec.engine.idle_rpm, 0.0) / spec.clutch.torque
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cars::catalogue;
    use crate::tests::{cruise, forward, DT, GROUND};
    use crate::{coupe90, Assists, Car, Controls, Telemetry};
    use glam::DVec3;

    const MPH: f64 = 0.44704;

    /// Drives with the automatic for `seconds`, the controls chosen from
    /// each step's telemetry, and returns each step's telemetry with the
    /// sideways acceleration, m/s².
    fn drive(
        car: &mut Car,
        seconds: f64,
        mut keys: impl FnMut(&Telemetry) -> Controls,
    ) -> Vec<(Telemetry, f64)> {
        let assists = Assists {
            auto_shift: true,
            ..Assists::default()
        };
        (0..(seconds / DT).round() as usize)
            .map(|_| {
                let before = car.telemetry();
                car.step(DT, &keys(&before), &assists, &GROUND);
                let t = car.telemetry();
                let side = (t.vel - before.vel) / DT;
                (t, side.dot(t.rot * DVec3::X))
            })
            .collect()
    }

    #[test]
    fn driven_hard_flat_out_every_car_gets_as_fast_and_never_hunts() {
        for entry in catalogue().iter().filter(|e| !e.fixture) {
            let flat_out = |race_shift: bool| {
                let help = Assists {
                    auto_shift: true,
                    race_shift,
                    ..Assists::default()
                };
                let mut car = Car::new(entry.spec(), DVec3::ZERO, 0.0);
                let mut order: Vec<i8> = Vec::new();
                for _ in 0..(75.0 / DT) as usize {
                    car.step(DT, &pedals(1.0, 0.0), &help, &GROUND);
                    let gear = car.telemetry().gear;
                    if order.last() != Some(&gear) {
                        order.push(gear);
                    }
                }
                (car.telemetry().speed / MPH, order)
            };
            let ((calm, _), (hard, order)) = (flat_out(false), flat_out(true));
            let id = &entry.id;
            assert!(order.windows(2).all(|w| w[1] > w[0]), "{id}: {order:?}");
            assert!(hard > calm - 1.0, "{id}: {hard} mph, {calm} before");
        }
    }

    #[test]
    fn driven_hard_every_car_is_in_the_gear_it_pulls_in() {
        let hard = Assists {
            auto_shift: true,
            race_shift: true,
            ..Assists::default()
        };
        for entry in catalogue().iter().filter(|e| !e.fixture) {
            let (id, spec) = (&entry.id, entry.spec());
            let red = spec.engine.redline_rpm;
            let mut car = Car::new(spec, DVec3::ZERO, 0.0);
            let mut step = |c: Controls| {
                car.step(DT, &c, &hard, &GROUND);
                car.telemetry()
            };
            // Cruising the engine turns slowly, and a dab of the brake or a
            // tap of the throttle does not wake it.
            let mut t = step(pedals(1.0, 0.0));
            for _ in 0..2400 {
                t = step(pedals(cruise(&t, 65.0 * MPH), 0.0));
            }
            let calm = t.gear;
            assert!(t.rpm < 0.5 * red, "{id}: {} rpm at 65 mph", t.rpm);
            for c in [pedals(0.0, 1.0), pedals(1.0, 0.0)] {
                for _ in 0..12 {
                    t = step(c);
                }
                assert_eq!(t.gear, calm, "{id}");
            }
            // On the brake to 30 mph, a second of nothing, and the throttle:
            // it pulls at once in the gear it is in, and holds it a while.
            while t.speed > 30.0 * MPH {
                t = step(pedals(0.0, 1.0));
                assert!(t.rpm < 0.8 * red, "{id}: {} rpm braking", t.rpm);
            }
            for _ in 0..60 {
                t = step(pedals(0.0, 0.0));
            }
            let (gear, slow) = (t.gear, t.speed);
            for _ in 0..30 {
                t = step(pedals(1.0, 0.0));
            }
            assert_eq!(t.gear, gear, "{id} shifts on the way out");
            // Half a second on the throttle, pedal and boost included.
            let pull = (t.speed - slow) / 0.5 / 9.81;
            assert!(pull > 0.18, "{id}: {pull} g out of the corner in {gear}");
        }
    }

    /// The gears in the order they were engaged.
    fn gears(run: &[(Telemetry, f64)]) -> Vec<i8> {
        let mut out: Vec<i8> = Vec::new();
        for (t, _) in run {
            if out.last() != Some(&t.gear) {
                out.push(t.gear);
            }
        }
        out
    }

    /// The revs just before each upshift.
    fn upshifts(run: &[(Telemetry, f64)]) -> Vec<f64> {
        run.windows(2)
            .filter(|w| w[1].0.gear > w[0].0.gear && w[0].0.gear > 0)
            .map(|w| w[0].0.rpm)
            .collect()
    }

    fn pedals(throttle: f64, brake: f64) -> Controls {
        Controls {
            throttle,
            brake,
            ..Default::default()
        }
    }

    fn cruising(mph: f64) -> Car {
        let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
        drive(&mut car, 20.0, |t| pedals(cruise(t, mph * MPH), 0.0));
        car
    }

    /// From rest, the throttle held until `hi` mph and let go until `lo`,
    /// over and over for 40 s, as a key is in town: the gears engaged in
    /// the last 20 s.
    fn on_and_off(spec: CarSpec, lo: f64, hi: f64) -> Vec<i8> {
        let mut car = Car::new(spec, DVec3::ZERO, 0.0);
        let mut on = true;
        let run = drive(&mut car, 40.0, |t| {
            let mph = t.speed / MPH;
            on = if on { mph < hi } else { mph < lo };
            pedals(f64::from(u8::from(on)), 0.0)
        });
        gears(&run[run.len() / 2..])
    }

    #[test]
    fn every_car_keeps_its_gear_on_a_key_pressed_and_let_go() {
        for entry in catalogue() {
            for (lo, hi) in [(13.0, 18.0), (25.0, 32.0), (32.0, 40.0), (45.0, 55.0)] {
                let id = &entry.id;
                let order = on_and_off(entry.spec(), lo, hi);
                assert!(order.len() <= 3, "{id} {lo}-{hi} mph: {order:?}");
                // Never more than a gear below a steady cruise between.
                let mid = (lo + hi) / 2.0;
                let mut car = Car::new(entry.spec(), DVec3::ZERO, 0.0);
                drive(&mut car, 30.0, |t| pedals(cruise(t, mid * MPH), 0.0));
                let steady = car.telemetry().gear;
                assert!(
                    order.iter().all(|&g| g >= steady - 1),
                    "{id} {lo}-{hi} mph: {order:?}, {steady} cruising"
                );
            }
        }
    }

    #[test]
    fn every_car_kicks_down_at_once_from_below_its_useful_revs() {
        for entry in catalogue() {
            let id = &entry.id;
            let (_, useful, _) = torque_band(&entry.spec());
            let mut car = Car::new(entry.spec(), DVec3::ZERO, 0.0);
            drive(&mut car, 30.0, |t| pedals(cruise(t, 40.0 * MPH), 0.0));
            // Coasting until the engine is well below its useful revs.
            let below = (0..3600).any(|_| {
                drive(&mut car, DT, |_| pedals(0.0, 0.0));
                car.telemetry().rpm < useful - 50.0
            });
            assert!(below, "{id}");
            let gear = car.telemetry().gear;
            let run = drive(&mut car, 0.7, |_| pedals(1.0, 0.0));
            let kicked = run.iter().map(|(t, _)| t.gear).min().unwrap();
            assert!(kicked < gear, "{id}: still in {gear}");
        }
    }

    #[test]
    fn every_car_holds_its_gear_cruising() {
        for entry in catalogue() {
            for mph in (2..=14).map(|k| f64::from(k) * 5.0) {
                let mut car = Car::new(entry.spec(), DVec3::ZERO, 0.0);
                drive(&mut car, 30.0, |t| pedals(cruise(t, mph * MPH), 0.0));
                let order = gears(&drive(&mut car, 20.0, |t| {
                    pedals(cruise(t, mph * MPH), 0.0)
                }));
                assert_eq!(order.len(), 1, "{} at {mph} mph: {order:?}", entry.id);
            }
        }
    }

    #[test]
    fn every_car_pulls_away_and_shifts_up_late_when_floored() {
        for entry in catalogue() {
            let spec = entry.spec();
            let mut car = Car::new(spec.clone(), DVec3::ZERO, 0.0);
            let run = drive(&mut car, 20.0, |_| pedals(1.0, 0.0));
            let order = gears(&run);
            let id = &entry.id;
            assert!(order.len() >= 4, "{id}: {order:?}");
            assert!(order.windows(2).all(|w| w[1] > w[0]), "{id}: {order:?}");
            for rpm in upshifts(&run) {
                let red = spec.engine.redline_rpm;
                assert!(rpm > red - 700.0, "{id}: shifted up at {rpm} rpm");
            }
        }
    }

    #[test]
    fn every_car_shifts_up_as_the_engine_meets_its_limiter() {
        for entry in catalogue() {
            let red = entry.spec().engine.redline_rpm;
            let mut car = Car::new(entry.spec(), DVec3::ZERO, 0.0);
            let run = drive(&mut car, 12.0, |_| pedals(1.0, 0.0));
            // The shift is asked for 150 rpm under the redline, where the
            // engine cuts out; it is not left turning up there.
            for gear in 1..=2 {
                let there = |(t, _): &&(Telemetry, f64)| t.gear == gear && t.rpm > red - 150.0;
                let steps = run.iter().filter(there).count();
                assert!(steps <= 1, "{}: {steps} steps in {gear}", entry.id);
            }
        }
    }

    #[test]
    fn locking_the_rear_wheels_keeps_the_gear() {
        for entry in catalogue().iter().filter(|e| !e.fixture) {
            let mut car = Car::new(entry.spec(), DVec3::ZERO, 0.0);
            drive(&mut car, 20.0, |t| pedals(cruise(t, 45.0 * MPH), 0.0));
            let gear = car.telemetry().gear;
            let run = drive(&mut car, 0.6, |_| Controls {
                handbrake: true,
                ..Controls::default()
            });
            assert!(car.telemetry().wheels[2].omega < 1.0, "{}", entry.id);
            let kept = run.iter().all(|(t, _)| t.gear >= gear - 1);
            assert!(kept, "{}: {gear} to {:?}", entry.id, gears(&run));
        }
    }

    #[test]
    fn shifts_up_early_on_a_light_foot() {
        let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
        let run = drive(&mut car, 25.0, |_| pedals(0.4, 0.0));
        let order = gears(&run);
        assert!(order.len() >= 4, "{order:?}");
        assert!(order.windows(2).all(|w| w[1] > w[0]), "{order:?}");
        for rpm in upshifts(&run) {
            assert!(rpm < 3500.0, "shifted up at {rpm} rpm");
        }
    }

    #[test]
    fn holds_its_gear_on_a_key_tapped_to_hold_a_speed() {
        for mph in [20.0, 35.0, 50.0, 65.0] {
            let mut car = cruising(mph);
            // The key down below the speed and up above it.
            let mut on = false;
            let run = drive(&mut car, 30.0, |t| {
                let limit = if on { mph + 1.0 } else { mph - 1.0 };
                on = t.speed < limit * MPH;
                pedals(f64::from(u8::from(on)), 0.0)
            });
            // Settling into a gear is fine; going back and forth is not.
            let order = gears(&run);
            let turns = order
                .windows(3)
                .filter(|w| (w[1] - w[0]) * (w[2] - w[1]) < 0);
            assert!(turns.count() <= 1, "{mph} mph: {order:?}");
            let off = run.iter().map(|(t, _)| (t.speed / MPH - mph).abs());
            assert!(off.fold(0.0, f64::max) < 4.0, "{mph} mph");
        }
    }

    #[test]
    fn kicks_down_when_floored() {
        let mut car = cruising(50.0);
        let gear = car.telemetry().gear;
        assert!(gear >= 4, "cruising in {gear}");
        let run = drive(&mut car, 3.0, |_| pedals(1.0, 0.0));
        // The engine pulls well at a cruise, so held longer than a press
        // to hold a speed.
        let kicked = run[..96].iter().map(|(t, _)| t.gear).min().unwrap();
        assert!(
            (gear - 2..gear).contains(&kicked),
            "{gear} down to {kicked}"
        );
        let speed = run.last().unwrap().0.speed / MPH;
        assert!(speed > 60.0, "{speed} mph after 3 s");
    }

    #[test]
    fn holds_its_gear_through_a_corner() {
        // Floored to 30 mph, high in first, then the throttle lifted for
        // 3 s, turning into a corner or straight on.
        let lift = |steer: f64| {
            let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
            while car.telemetry().speed < 30.0 * MPH {
                drive(&mut car, DT, |_| pedals(1.0, 0.0));
            }
            let gear = car.telemetry().gear;
            let run = drive(&mut car, 3.0, |_| Controls {
                steer,
                ..pedals(0.0, 0.0)
            });
            let cornering = run[30..].iter().all(|(_, side)| side.abs() > CORNER);
            (gear, run.last().unwrap().0.gear, cornering)
        };
        let (before, after, _) = lift(0.0);
        assert!(after > before, "on the straight: {before} to {after}");
        let (before, after, cornering) = lift(1.0);
        assert!(cornering, "the corner was too gentle to tell");
        assert_eq!(before, after, "in the corner");
    }

    #[test]
    fn every_car_creeps_from_rest_and_holds_on_the_brake() {
        for entry in catalogue() {
            let id = &entry.id;
            // Set down in neutral it stays put; put in drive on the brake,
            // it holds there.
            let mut car = Car::new(entry.spec(), DVec3::ZERO, 0.0);
            let parked = drive(&mut car, 2.0, |_| pedals(0.0, 0.0));
            assert!(
                parked.iter().all(|(t, _)| t.gear == 0 && t.speed < 0.01),
                "{id}"
            );
            let held = drive(&mut car, 3.0, |_| Controls {
                gear: Some(1),
                ..pedals(0.0, 1.0)
            });
            let t = &held.last().unwrap().0;
            assert_eq!(t.gear, 1, "{id}");
            assert!(t.speed < 0.05 && !t.stalled, "{id}: {} m/s", t.speed);
            let run = drive(&mut car, 8.0, |_| pedals(0.0, 0.0));
            let speed = run.last().unwrap().0.speed;
            assert!((0.8..3.0).contains(&speed), "{id}: creeps at {speed} m/s");
            let surge = run
                .windows(2)
                .map(|w| (w[1].0.vel - w[0].0.vel).dot(forward(&w[1].0)) / DT)
                .fold(0.0, f64::max);
            assert!(surge < 1.5, "{id}: {surge} m/s2");
            assert!(run.iter().all(|(t, _)| !t.stalled && t.gear == 1), "{id}");
        }
    }

    #[test]
    fn stops_in_first_without_stalling() {
        let mut car = cruising(50.0);
        let run = drive(&mut car, 6.0, |_| pedals(0.0, 1.0));
        let order = gears(&run);
        assert!(order.windows(2).all(|w| w[1] < w[0]), "{order:?}");
        let t = &run.last().unwrap().0;
        assert!(t.speed < 0.05 && t.gear == 1 && !t.stalled, "{t:?}");
    }

    /// The car's speed along its nose, m/s: negative backwards.
    fn ahead(car: &Car) -> f64 {
        let t = car.telemetry();
        t.vel.dot(forward(&t))
    }

    #[test]
    fn the_automatic_drives_against_the_way_it_rolls() {
        // Backing at 3 mph, drive asked for with the throttle down: it goes
        // in and takes the car forward; driving forward at 3 mph, reverse
        // takes it back.
        for (gear, sign) in [(1, 1.0), (-1, -1.0)] {
            let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
            while sign * ahead(&car) > -3.0 * MPH {
                drive(&mut car, DT, |_| Controls {
                    gear: Some(-gear),
                    ..pedals(0.5, 0.0)
                });
            }
            let run = drive(&mut car, 4.0, |_| Controls {
                gear: Some(gear),
                ..pedals(1.0, 0.0)
            });
            let held = |t: &Telemetry| t.gear.signum() == gear.signum() && !t.stalled;
            let lost = run[20..].iter().find(|(t, _)| !held(t));
            assert!(lost.is_none(), "{gear}: {lost:?}");
            assert!(sign * ahead(&car) > 3.0, "{gear}: {} m/s", ahead(&car));
        }
    }

    #[test]
    fn first_goes_in_backing_slowly_and_waits_in_neutral_when_faster() {
        let manual = Assists::default();
        let first = |throttle, brake| Controls {
            gear: Some(1),
            ..pedals(throttle, brake)
        };
        for mph in [2.0, 15.0] {
            let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
            // The speed along the nose and the gear after `seconds`.
            let mut step = |c: Controls, seconds: f64| {
                for _ in 0..(seconds / DT).round() as usize {
                    car.step(DT, &c, &manual, &GROUND);
                }
                (ahead(&car), car.telemetry().gear)
            };
            let back = Controls {
                gear: Some(-1),
                ..pedals(1.0, 0.0)
            };
            while step(back, DT).0 > -mph * MPH {}
            if mph < 5.0 {
                // First goes in and the throttle takes the car forward.
                assert!(step(first(1.0, 0.0), 4.0).0 > 3.0, "{mph} mph");
                continue;
            }
            // Too fast for first: out to neutral, where the throttle no
            // longer drives it back, and in once the brake has slowed it.
            let (speed, gear) = step(first(1.0, 0.0), 1.0);
            assert_eq!(gear, 0, "{mph} mph");
            assert!(speed > -mph * MPH, "{mph} mph: {speed} m/s");
            step(first(0.0, 1.0), 2.0);
            assert_eq!(step(first(1.0, 0.0), 4.0).1, 1);
            assert!(ahead(&car) > 3.0, "{mph} mph");
        }
    }
}
