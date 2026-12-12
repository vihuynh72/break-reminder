//! The keyboard, as spec 6.4 lays it out. The camera, ride-along and Esc
//! keys are read where they act; `KEYS` lists them all for the player.

use bevy::prelude::*;
use pitstop_vehicle::Controls;

/// Every key and what it does, as the key card and the menu show them; the
/// card shows the first `CARD`. Keep it in step with the keys.
pub const KEYS: [(&str, &str); 17] = [
    ("W", "Accelerate"),
    ("S", "Brake"),
    ("A  D", "Steer"),
    ("Space", "Handbrake"),
    ("V", "Cockpit or chase view"),
    ("Mouse", "Look around"),
    ("Esc", "Menu, park and all keys"),
    ("Arrows", "Drive, as W A S D"),
    ("E  Q", "Shift up, down (manual gearbox)"),
    ("1 to 6  R", "Pick a gear, reverse"),
    ("Shift", "Clutch (manual clutch)"),
    ("J  K  L", "Look left, back, right"),
    ("Z  C  X", "Signal left, right, hazards"),
    ("F  T  H", "Headlights, wipers, horn"),
    ("/", "Find a place"),
    ("P", "Let the car drive itself"),
    ("Cmd Q", "End the drive at once"),
];
pub const CARD: usize = 7;

/// Switches the driver flips. They have no lamps or sounds yet.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Switches {
    pub signal_left: bool,
    pub signal_right: bool,
    pub hazards: bool,
    pub headlights: bool,
    pub wipers: bool,
    pub horn: bool,
}

/// Switches between the automatic and the manual gearbox.
pub const GEARBOX: KeyCode = KeyCode::KeyG;

const GEARS: [(KeyCode, i8); 7] = [
    (KeyCode::KeyR, -1),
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

/// What the keys mean with the automatic, from `keys` now and `last` step,
/// in `gear` at `ahead` m/s: W drives and S brakes. Stopped, a fresh press
/// of S, not one held from braking, as at a red light, selects reverse,
/// where S drives and W brakes; stopped in reverse, W selects drive. The
/// gear keys do nothing; the gearbox picks the forward gears.
pub fn automatic(keys: Controls, last: &Controls, gear: i8, ahead: f64) -> Controls {
    let stopped = ahead.abs() < 0.3;
    let fresh = keys.brake > 0.0 && last.brake == 0.0;
    let select = if stopped && gear >= 0 && fresh && keys.throttle == 0.0 {
        Some(-1)
    } else if stopped && gear < 0 && keys.throttle > 0.0 && keys.brake == 0.0 {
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
    s.wipers ^= tap(KeyCode::KeyT);
    s.horn = keys.pressed(KeyCode::KeyH);
}

#[cfg(test)]
mod tests {
    use super::*;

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
            KeyCode::KeyR,
        ] {
            keys.press(key);
        }
        let c = controls(&keys);
        assert_eq!(
            (c.throttle, c.brake, c.steer, c.clutch),
            (0.0, 1.0, -1.0, 1.0)
        );
        assert!(c.shift_up && !c.handbrake);
        assert_eq!(c.gear, Some(-1));

        // Steering both ways cancels out.
        keys.press(KeyCode::KeyA);
        assert_eq!(controls(&keys).steer, 0.0);
    }

    #[test]
    fn with_the_automatic_s_reverses_on_a_fresh_press_at_rest() {
        let keys = |w: f64, s: f64| Controls {
            throttle: w,
            brake: s,
            shift_up: true,
            gear: Some(3),
            ..Default::default()
        };
        let none = keys(0.0, 0.0);
        // Rolling, S brakes and the gear keys do nothing.
        let c = automatic(keys(0.0, 1.0), &none, 2, 8.0);
        assert_eq!(
            (c.throttle, c.brake, c.gear, c.shift_up),
            (0.0, 1.0, None, false)
        );
        // Stopped with S held from braking: still the brake.
        let held = automatic(keys(0.0, 1.0), &keys(0.0, 1.0), 1, 0.0);
        assert_eq!((held.brake, held.gear), (1.0, None));
        // Pressed again: reverse, and S drives.
        let back = automatic(keys(0.0, 1.0), &none, 1, 0.0);
        assert_eq!((back.throttle, back.brake, back.gear), (1.0, 0.0, Some(-1)));
        // In reverse W brakes, and held on to a stop it selects drive.
        let c = automatic(keys(1.0, 0.0), &keys(1.0, 0.0), -1, -2.0);
        assert_eq!((c.throttle, c.brake, c.gear), (0.0, 1.0, None));
        let c = automatic(keys(1.0, 0.0), &keys(1.0, 0.0), -1, -0.1);
        assert_eq!((c.throttle, c.brake, c.gear), (1.0, 0.0, Some(1)));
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
