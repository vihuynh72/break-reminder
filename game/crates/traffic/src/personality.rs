//! How one driver differs from the next.

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Personality {
    /// Desired speed as a share of the limit.
    pub speed: f64,
    /// Seconds kept to the car ahead.
    pub time_gap: f64,
    /// 0 never makes room for others, 1 always does.
    pub politeness: f64,
    /// The shortest gap in priority traffic, in seconds, this driver will cross in front of.
    pub gap_accept: f64,
    /// Below this speed a stop counts as made, so aggressive drivers roll stop signs.
    pub stop_speed: f64,
}

impl Personality {
    pub fn draw(rng: &mut fastrand::Rng) -> Self {
        let rank = rng.f64();
        Self::ranked(rank, rng)
    }

    /// The driver less pushy than all but a share `rank` of the others.
    pub fn ranked(rank: f64, rng: &mut fastrand::Rng) -> Self {
        // Squared so that most drivers are calm and a few are aggressive.
        Self::new(rank * rank, rng.f64())
    }

    /// The same driver in a truck, which has a lower limit and leaves more room.
    pub fn in_truck(self) -> Self {
        Self {
            speed: self.speed - 0.12,
            time_gap: self.time_gap + 0.4,
            ..self
        }
    }

    /// What share of drivers are calmer than this one.
    pub fn rank(&self) -> f64 {
        (1.0 - self.politeness).sqrt()
    }

    /// `aggression` and `jitter` run from 0 to 1.
    pub fn new(aggression: f64, jitter: f64) -> Self {
        Self {
            speed: 0.95 + 0.12 * aggression + 0.04 * jitter,
            time_gap: 1.8 - 0.9 * aggression,
            politeness: 1.0 - aggression,
            gap_accept: 5.5 - 2.0 * aggression,
            stop_speed: if aggression > 0.8 { 1.5 } else { 0.3 },
        }
    }
}
