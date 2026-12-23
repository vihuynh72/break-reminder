//! The keyboard. The camera, ride-along and Esc
//! keys are read where they act; `KEYS` lists them all for the player.

use bevy::prelude::*;
use pitstop_vehicle::Controls;

/// Every key and what it does, as the menu shows them. Keep it in step with
/// the keys.
pub const KEYS: [(&str, &str); 19] = [
    ("W", "Accelerate"),
    ("S", "Brake, and reverse once stopped"),
    ("A  D", "Steer"),
    ("Space", "Handbrake"),
    ("V", "Cockpit or chase view"),
    ("Mouse", "Look around"),
    ("Hold R", "Back on the road"),
    ("Esc", "Menu, park and all keys"),
    ("Arrows", "Drive, as W A S D"),
    ("G", "Automatic or manual gearbox"),
    ("E  Q", "Shift up, down to reverse (manual)"),
    ("1 to 6", "Pick a gear (manual gearbox)"),
    ("Shift", "Clutch (manual clutch)"),
    ("J  K  L", "Look left, back, right"),
    ("Z  C  X", "Signal left, right, hazards"),
    ("F  B", "Headlights, high beams"),
    ("T  H", "Wipers, horn"),
    ("M  /", "Map, or find a place"),
    ("P", "Let the car drive itself"),
    ("Cmd Q", "End the drive at once"),
];

/// Switches the driver flips. They have no lamps or sounds yet.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Switches {
    pub signal_left: bool,
    pub signal_right: bool,
    pub hazards: bool,
    pub headlights: bool,
    pub high_beams: bool,
    pub wipers: bool,
    pub horn: bool,
}

/// Switches between the automatic and the manual gearbox.
pub const GEARBOX: KeyCode = KeyCode::KeyG;

const GEARS: [(KeyCode, i8); 6] = [
    (KeyCode::Digit1, 1),
    (KeyCode::Digit2, 2),
    (KeyCode::Digit3, 3),
    (KeyCode::Digit4, 4),
    (KeyCode::Digit5, 5),
    (KeyCode::Digit6, 6),
];

/// Pedals, steering and gearbox from the keys held now.
pub fn controls(keys: &ButtonInput<KeyCode>) -> Controls {
    let held = |any: &[KeyCode]| f64::from(u8::from(keys.any_pressed(any.iter().copied())));
    Controls {
        throttle: held(&[KeyCode::KeyW, KeyCode::ArrowUp]),
        brake: held(&[KeyCode::KeyS, KeyCode::ArrowDown]),
        clutch: held(&[KeyCode::ShiftLeft]),
        // Positive turns left.
        steer: held(&[KeyCode::KeyA, KeyCode::ArrowLeft])
            - held(&[KeyCode::KeyD, KeyCode::ArrowRight]),
        handbrake: keys.pressed(KeyCode::Space),
        shift_up: keys.pressed(KeyCode::KeyE),
        shift_down: keys.pressed(KeyCode::KeyQ),
        gear: GEARS
            .iter()
            .find(|(key, _)| keys.pressed(*key))
            .map(|&(_, gear)| gear),
    }
}

/// Whether a key that drives went down this frame.
pub fn takes_over(keys: &ButtonInput<KeyCode>) -> bool {
    let mut fresh = ButtonInput::default();
    keys.get_just_pressed().for_each(|&key| fresh.press(key));
    controls(&fresh) != Controls::default()
}

/// Slower than this the car stands, m/s; and slower than `ROLL` it may creep,
/// or shake against a wall, with S held for `WAIT` s, before it reverses.
const STANDS: f64 = 0.3;
const ROLL: f64 = 1.0;
const WAIT: f64 = 0.5;

/// What the keys mean with the automatic, from `keys` this step of `dt` s,
/// in `gear` at `ahead` m/s: W drives and S brakes. Stopped, S selects
/// reverse, where S drives and W brakes: at once when pressed afresh, and
/// after `WAIT` when held on from braking. Stopped in reverse, W selects
/// drive. The gear keys do nothing; the gearbox picks the forward gears.
/// `held` is how long S has been down with the car at rest, for the next
/// step: none with S up.
pub fn automatic(
    keys: Controls,
    held: &mut Option<f64>,
    gear: i8,
    ahead: f64,
    dt: f64,
) -> Controls {
    let stands = ahead.abs() < STANDS;
    let fresh = held.is_none() && stands;
    *held = (keys.brake > 0.0).then(|| {
        let still = if ahead.abs() < ROLL { dt } else { -dt };
        (held.unwrap_or(0.0) + still).max(0.0)
    });
    let back = held.is_some_and(|t| fresh || t >= WAIT);
    let select = if gear >= 0 && back && keys.throttle == 0.0 {
        Some(-1)
    } else if stands && gear < 0 && keys.throttle > 0.0 && keys.brake == 0.0 {
        Some(1)
    } else {
        None
    };
    let reverse = select.map_or(gear < 0, |g| g < 0);
    let (throttle, brake) = if reverse {
        (keys.brake, keys.throttle)
    } else {
        (keys.throttle, keys.brake)
    };
    Controls {
        throttle,
        brake,
        shift_up: false,
        shift_down: false,
        gear: select,
        ..keys
    }
}

/// A car in gear creeps on by itself slower than this, m/s, and is stopped
/// with this much brake.
const CREEP: f64 = 3.0;
const GENTLE: f64 = 0.15;

/// `c` with the brake stopping a car at `speed` m/s that is left to creep,
/// with no foot on the throttle, and holding it where it stands, so it does
/// not roll away down a street's slope, nor as it settles on one when a
/// drive starts. The brake would stall the engine of a driver who works the
/// `clutch`: there it holds only a car that all but stands.
pub fn hold(mut c: Controls, speed: f64, clutch: bool) -> Controls {
    if c.throttle > 0.0 {
        return c;
    }
    if speed < if clutch { ROLL } else { STANDS } {
        c.brake = 1.0;
    } else if speed < CREEP && !clutch {
        c.brake = c.brake.max(GENTLE);
    }
    c
}

/// Flips the switches whose keys went down this frame. The horn sounds
/// while H is held.
pub fn flip(keys: &ButtonInput<KeyCode>, s: &mut Switches) {
    let tap = |key| keys.just_pressed(key);
    if tap(KeyCode::KeyZ) {
        (s.signal_left, s.signal_right) = (!s.signal_left, false);
    }
    if tap(KeyCode::KeyC) {
        (s.signal_left, s.signal_right) = (false, !s.signal_right);
    }
    s.hazards ^= tap(KeyCode::KeyX);
    s.headlights ^= tap(KeyCode::KeyF);
    s.high_beams ^= tap(KeyCode::KeyB);
    s.wipers ^= tap(KeyCode::KeyT);
    s.horn = keys.pressed(KeyCode::KeyH);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::DVec3;

    #[test]
    fn keys_map_to_controls() {
        let mut keys = ButtonInput::<KeyCode>::default();
        assert_eq!(controls(&keys), Controls::default());

        for key in [
            KeyCode::KeyW,
            KeyCode::KeyA,
            KeyCode::Space,
            KeyCode::Digit3,
        ] {
            keys.press(key);
        }
        let c = controls(&keys);
        assert_eq!((c.throttle, c.brake, c.steer), (1.0, 0.0, 1.0));
        assert!(c.handbrake && !c.shift_up && !c.shift_down);
        assert_eq!(c.gear, Some(3));

        keys.reset_all();
        for key in [
            KeyCode::ArrowDown,
            KeyCode::ArrowRight,
            KeyCode::ShiftLeft,
            KeyCode::KeyE,
        ] {
            keys.press(key);
        }
        let c = controls(&keys);
        assert_eq!(
            (c.throttle, c.brake, c.steer, c.clutch),
            (0.0, 1.0, -1.0, 1.0)
        );
        assert!(c.shift_up && !c.handbrake);
        assert_eq!(c.gear, None);

        // Steering both ways cancels out.
        keys.press(KeyCode::KeyA);
        assert_eq!(controls(&keys).steer, 0.0);
    }

    #[test]
    fn in_the_manual_q_past_neutral_is_reverse() {
        use pitstop_core::ground::FlatGround;
        use pitstop_vehicle::{cars, Assists, Car};
        for entry in cars::catalogue() {
            let mut car = Car::new(entry.spec(), DVec3::ZERO, 0.0);
            let mut step = |c: Controls, seconds: f64| {
                for _ in 0..(seconds * 60.0) as usize {
                    car.step(1.0 / 60.0, &c, &Assists::default(), &FlatGround(0.0));
                }
                car.telemetry()
            };
            let mut keys = ButtonInput::<KeyCode>::default();
            let mut tap = |key: KeyCode| {
                keys.press(key);
                step(controls(&keys), 0.1);
                keys.release(key);
                step(controls(&keys), 0.6).gear
            };
            let gears = [KeyCode::KeyE, KeyCode::KeyQ, KeyCode::KeyQ, KeyCode::KeyQ].map(&mut tap);
            assert_eq!(gears, [1, 0, -1, -1], "{}", entry.id);
            keys.press(KeyCode::KeyW);
            assert!(step(controls(&keys), 2.0).pos.z > 1.0, "{}", entry.id);
        }
    }

    #[test]
    fn with_the_automatic_s_reverses_at_rest() {
        let keys = |w: f64, s: f64| Controls {
            throttle: w,
            brake: s,
            shift_up: true,
            gear: Some(3),
            ..Default::default()
        };
        const DT: f64 = 1.0 / 60.0;
        // Rolling, S brakes and the gear keys do nothing.
        let mut held = None;
        let c = automatic(keys(0.0, 1.0), &mut held, 2, 8.0, DT);
        assert_eq!(
            (c.throttle, c.brake, c.gear, c.shift_up),
            (0.0, 1.0, None, false)
        );
        // Held on through a stop, the brake for half a second, then reverse,
        // though the car creeps and now and then jumps.
        let mut steps = 0;
        let back = loop {
            let ahead = if steps % 10 == 9 { 2.0 } else { 0.6 };
            let c = automatic(keys(0.0, 1.0), &mut held, 1, ahead, DT);
            steps += 1;
            if c.gear.is_some() || steps > 100 {
                break c;
            }
            assert_eq!((c.throttle, c.brake), (0.0, 1.0));
        };
        assert!((28..45).contains(&steps), "{steps} steps");
        assert_eq!((back.throttle, back.brake, back.gear), (1.0, 0.0, Some(-1)));
        // Pressed at rest: reverse at once, and S drives.
        let back = automatic(keys(0.0, 1.0), &mut None, 1, 0.0, DT);
        assert_eq!((back.throttle, back.brake, back.gear), (1.0, 0.0, Some(-1)));
        // In reverse W brakes, and held on to a stop it selects drive.
        let c = automatic(keys(1.0, 0.0), &mut None, -1, -2.0, DT);
        assert_eq!((c.throttle, c.brake, c.gear), (0.0, 1.0, None));
        let c = automatic(keys(1.0, 0.0), &mut None, -1, -0.1, DT);
        assert_eq!((c.throttle, c.brake, c.gear), (1.0, 0.0, Some(1)));
    }

    #[test]
    fn a_car_braked_to_a_stop_backs_up_with_s_still_held() {
        use pitstop_core::ground::FlatGround;
        use pitstop_vehicle::{coupe90, Assists, Car};
        const DT: f64 = 1.0 / 60.0;
        let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
        let assists = Assists {
            auto_shift: true,
            ..Default::default()
        };
        let mut held = None;
        let mut run = Vec::new();
        for i in 0..480 {
            let t = car.telemetry();
            let ahead = t.vel.dot(t.rot * DVec3::NEG_Z);
            run.push(ahead);
            // Three seconds of W, then S alone.
            let go = f64::from(u8::from(i < 180));
            let keys = Controls {
                throttle: go,
                brake: 1.0 - go,
                ..Default::default()
            };
            let c = automatic(keys, &mut held, t.gear, ahead, DT);
            car.step(DT, &c, &assists, &FlatGround(0.0));
        }
        assert!(run[180] > 8.0, "{} m/s", run[180]);
        let stopped = 180 + run[180..].iter().position(|v| *v < 0.1).unwrap();
        let backing = run.iter().position(|v| *v < -1.0).unwrap();
        let waited = (backing - stopped) as f64 * DT;
        assert!((0.4..1.5).contains(&waited), "{waited} s");
        assert!(*run.last().unwrap() < -3.0, "{run:?}");
    }

    #[test]
    fn a_car_left_alone_on_a_slope_stands() {
        use pitstop_core::ground::{Contact, Ground, Surface};
        use pitstop_vehicle::{coupe90, Assists, Car};
        struct Slope;
        impl Ground for Slope {
            fn contact(&self, _: f64, z: f64, _: f64) -> Option<Contact> {
                Some(Contact {
                    height: 0.08 * z,
                    normal: DVec3::new(0.0, 1.0, -0.08).normalize(),
                    surface: Surface::Asphalt,
                })
            }
        }
        let rolled = |held: bool| {
            let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
            for _ in 0..600 {
                let mut c = Controls::default();
                if held {
                    c = hold(c, car.telemetry().speed, false);
                }
                car.step(1.0 / 60.0, &c, &Assists::default(), &Slope);
            }
            (car.telemetry().pos.length(), car.telemetry().speed)
        };
        assert!(rolled(false).0 > 5.0, "{:?}", rolled(false));
        let (far, speed) = rolled(true);
        assert!(far < 0.1 && speed < 0.05, "{far} m, {speed} m/s");
        // With a foot on the throttle, or on the move, the pedals are the driver's.
        let go = Controls {
            throttle: 0.2,
            ..Default::default()
        };
        assert_eq!(hold(go, 0.0, false).brake, 0.0);
        assert_eq!(hold(Controls::default(), 3.5, false).brake, 0.0);
        assert_eq!(hold(Controls::default(), 1.5, true).brake, 0.0);
    }

    #[test]
    fn a_car_left_to_creep_comes_gently_to_rest() {
        use pitstop_core::ground::FlatGround;
        use pitstop_vehicle::{cars, Assists, Car};
        const DT: f64 = 1.0 / 60.0;
        // In drive and in reverse with the automatic, and in the manual's first.
        for (auto_shift, gear) in [(true, 1), (true, -1), (false, 1)] {
            for entry in cars::catalogue() {
                let mut car = Car::new(entry.spec(), DVec3::ZERO, 0.0);
                let assists = Assists {
                    auto_shift,
                    auto_clutch: true,
                    ..Default::default()
                };
                let mut speeds = Vec::new();
                for i in 0..900 {
                    let c = Controls {
                        // Two seconds on the throttle, then no key at all.
                        throttle: f64::from(u8::from(i < 120)),
                        gear: (i < 120).then_some(gear),
                        ..Default::default()
                    };
                    car.step(
                        DT,
                        &hold(c, car.telemetry().speed, false),
                        &assists,
                        &FlatGround(0.0),
                    );
                    speeds.push(car.telemetry().speed);
                }
                let id = &entry.id;
                assert!(speeds[119] > CREEP, "{id} in {gear}: {} m/s", speeds[119]);
                assert!(speeds[899] < 0.05, "{id} in {gear}: {} m/s", speeds[899]);
                // Until it all but stands, and is held there.
                let walking = speeds.windows(2).skip(120);
                let walking = walking.filter(|v| v[0] < CREEP && v[1] > STANDS);
                let hardest = walking.map(|v| (v[0] - v[1]) / DT).fold(0.0, f64::max);
                assert!(hardest < 4.0, "{id} in {gear}: {hardest} m/s\u{b2}");
            }
        }
    }

    #[test]
    fn switches_toggle_on_each_tap() {
        let mut keys = ButtonInput::<KeyCode>::default();
        let mut s = Switches::default();
        let tap = |keys: &mut ButtonInput<KeyCode>, key, s: &mut Switches| {
            keys.press(key);
            flip(keys, s);
            keys.release(key);
            keys.clear();
        };
        tap(&mut keys, KeyCode::KeyZ, &mut s);
        assert!(s.signal_left && !s.signal_right);
        // The right signal cancels the left.
        tap(&mut keys, KeyCode::KeyC, &mut s);
        assert!(!s.signal_left && s.signal_right);
        tap(&mut keys, KeyCode::KeyC, &mut s);
        assert!(!s.signal_right);
        for key in [KeyCode::KeyX, KeyCode::KeyF, KeyCode::KeyT] {
            tap(&mut keys, key, &mut s);
        }
        assert!(s.hazards && s.headlights && s.wipers && !s.horn);
        tap(&mut keys, KeyCode::KeyX, &mut s);
        assert!(!s.hazards);

        keys.press(KeyCode::KeyH);
        flip(&keys, &mut s);
        assert!(s.horn);
        keys.release(KeyCode::KeyH);
        flip(&keys, &mut s);
        assert!(!s.horn);
    }
}
