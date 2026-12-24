//! The Intelligent Driver Model: an acceleration from the car's speed, the
//! speed it wants, and the gap to whatever is ahead.

/// Usual acceleration, m/s².
pub(crate) const A_MAX: f64 = 1.5;
/// Comfortable braking, m/s².
pub(crate) const B_COMF: f64 = 2.0;
/// Gap kept when stopped, m.
pub(crate) const S0: f64 = 2.0;
/// How hard drivers brake to open a gap that is too short, m/s².
const GENTLE: f64 = 2.5;
/// The hardest a car can brake, m/s².
pub(crate) const DECEL_MAX: f64 = 8.0;

/// Acceleration for a car at `v` that wants `v0` and keeps `time_gap` seconds,
/// with something `gap` meters ahead moving at `v_lead`. An infinite gap means
/// the road is clear.
pub(crate) fn accel(v: f64, v0: f64, time_gap: f64, gap: f64, v_lead: f64) -> f64 {
    let (free, wanted) = terms(v, v0, time_gap, v_lead);
    (A_MAX * (free - (wanted / gap.max(0.1)).powi(2))).max(-DECEL_MAX)
}

/// The same on a freeway, where the free road and the gap each set a limit
/// and the lower one holds: a car goes its own speed at the time gap it keeps,
/// where `accel` would have it hang back to two or three times that.
pub(crate) fn cruise(v: f64, v0: f64, time_gap: f64, gap: f64, v_lead: f64) -> f64 {
    let (free, wanted) = terms(v, v0, time_gap, v_lead);
    (A_MAX * free.min(1.0 - (wanted / gap.max(0.1)).powi(2))).max(-DECEL_MAX)
}

/// `acc` as a person on a freeway brakes: behind a car that is no slower a
/// short gap is opened gently, and otherwise with twice what just avoids it.
/// Bumper to bumper it stays as it is.
pub(crate) fn soften(acc: f64, v: f64, gap: f64, v_lead: f64) -> f64 {
    if gap < 2.0 * S0 {
        return acc;
    }
    let closing = (v - v_lead).max(0.0);
    acc.max(-(closing * closing / (gap - S0)).clamp(GENTLE, DECEL_MAX))
}

/// How much of its usual acceleration a free road leaves a car, and the gap
/// it wants to what is ahead.
fn terms(v: f64, v0: f64, time_gap: f64, v_lead: f64) -> (f64, f64) {
    let free = 1.0 - (v / v0.max(0.1)).powi(4);
    let closing = v * (v - v_lead) / (2.0 * (A_MAX * B_COMF).sqrt());
    (free, S0 + (v * time_gap + closing).max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_short_of_a_wall() {
        let (mut x, mut v) = (0.0, 12.0);
        for _ in 0..60 * 30 {
            let a = accel(v, 12.0, 1.5, 60.0 - x, 0.0);
            v = (v + a / 60.0).max(0.0);
            x += v / 60.0;
            assert!(x < 60.0);
        }
        assert!(
            v < 0.1 && (57.0..59.0).contains(&x),
            "stopped at {x} m going {v} m/s"
        );
    }
}
