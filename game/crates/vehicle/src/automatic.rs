//! When an automatic gearbox shifts.

use crate::gearbox::Gearbox;
use crate::spec::CarSpec;

/// The gear to move to from `gear` at this rpm and throttle, if any. Shifts
/// up near the redline under full power and early when cruising; shifts down
/// when the revs sag or the driver asks for power. Leaves neutral and reverse
/// to the driver.
pub fn decide(spec: &CarSpec, gear: i8, rpm: f64, throttle: f64) -> Option<i8> {
    let top = spec.gearbox.ratios.len() as i8;
    if gear < 1 {
        return None;
    }
    let (idle, red) = (spec.engine.idle_rpm, spec.engine.redline_rpm);
    let throttle = throttle.clamp(0.0, 1.0);
    let up = idle + (red - 200.0 - idle) * (0.3 + 0.7 * throttle * throttle);
    let down = idle + 600.0 + 1500.0 * throttle;
    let ratio = |g| Gearbox::ratio_of(&spec.gearbox, g);
    if gear < top && rpm > up {
        Some(gear + 1)
    } else if gear > 1 && rpm < down && rpm * ratio(gear - 1) / ratio(gear) < up {
        Some(gear - 1)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coupe90;

    #[test]
    fn shifts_up_late_under_power_and_early_when_cruising() {
        let spec = coupe90();
        assert_eq!(decide(&spec, 2, 6700.0, 1.0), Some(3));
        assert_eq!(decide(&spec, 2, 5000.0, 1.0), None);
        assert_eq!(decide(&spec, 2, 3200.0, 0.2), Some(3));
        assert_eq!(decide(&spec, 6, 6700.0, 1.0), None);
    }

    #[test]
    fn shifts_down_when_slow_or_asked_for_power() {
        let spec = coupe90();
        assert_eq!(decide(&spec, 4, 1100.0, 0.0), Some(3));
        assert_eq!(decide(&spec, 4, 1900.0, 1.0), Some(3));
        // Not when the lower gear would run past the upshift point.
        assert_eq!(decide(&spec, 2, 4000.0, 1.0), None);
        assert_eq!(decide(&spec, 1, 900.0, 0.0), None);
        assert_eq!(decide(&spec, 0, 6000.0, 1.0), None);
    }
}
