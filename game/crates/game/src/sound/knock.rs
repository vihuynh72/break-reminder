//! One-off knocks: the gear lever, the clutch taking up, a tire striking a
//! curb, and hits on walls, trees, poles, signs and other cars, each a low
//! thump with its own crack and ring.

use super::dsp::*;
use std::f32::consts::TAU;

/// What a hit struck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Struck {
    Wall,
    Tree,
    /// A lamp or signal pole: a hollow steel tube.
    Pole,
    /// A thin sign post with its sign.
    Sign,
    Car,
    Unknown,
}

#[derive(Clone, Copy, Default)]
pub struct Knock {
    t: f32,
    /// A falling low tone: from and to Hz, its decay, s, and level.
    thump: [f32; 4],
    phase: f32,
    /// A burst of noise rung through a band: its level and decay, s.
    crack: [f32; 2],
    band: Svf,
    /// Up to four ringing modes: Hz, decay, s, and level.
    modes: [[f32; 3]; 4],
    phases: [f32; 4],
    /// A sign or leaves rattling on after the hit: level and decay, s.
    rattle: [f32; 2],
    /// Left and right gains.
    pub at: [f32; 2],
    /// Made inside the car, such as the gear lever, rather than outside.
    pub inside: bool,
    /// When it has died away, s; 0 when silent.
    end: f32,
    /// How long it takes to sound fully, s.
    attack: f32,
}

impl Knock {
    fn new(thump: [f32; 4], crack: [f32; 2], band: (f32, f32), at: [f32; 2], inside: bool) -> Self {
        Self {
            thump,
            crack,
            band: Svf::new(band.0, band.1),
            at,
            inside,
            end: 6.0 * thump[2].max(crack[1]),
            attack: 0.002,
            ..Default::default()
        }
    }

    fn ring(mut self, modes: [[f32; 3]; 4], rattle: [f32; 2]) -> Self {
        self.modes = modes;
        self.rattle = rattle;
        let longest = modes.iter().map(|m| m[1]).fold(rattle[1], f32::max);
        self.end = self.end.max(5.0 * longest);
        self
    }

    /// The gear lever clicking into its gate.
    pub fn lever(s: f32, at: [f32; 2]) -> Self {
        Self::new(
            [140.0, 90.0, 0.03, 0.10 * s],
            [0.25 * s, 0.008],
            (1600.0, 0.9),
            at,
            true,
        )
    }

    /// The gear lever leaving its gate: lighter than going in.
    pub fn unlatch(s: f32, at: [f32; 2]) -> Self {
        Self::new(
            [260.0, 180.0, 0.012, 0.04 * s],
            [0.12 * s, 0.005],
            (2400.0, 1.2),
            at,
            true,
        )
        .ring(
            [[1300.0, 0.012, 0.02 * s], [0.0; 3], [0.0; 3], [0.0; 3]],
            [0.0; 2],
        )
    }

    /// The turn signal relay behind the dash: a bright tick as it closes
    /// and the lamps light, a duller tock as it opens.
    pub fn relay(closing: bool, at: [f32; 2]) -> Self {
        let (hz, level) = if closing { (1.0, 1.0) } else { (0.78, 0.8) };
        Self::new(
            [700.0 * hz, 450.0 * hz, 0.004, 0.015 * level],
            [0.09 * level, 0.003],
            (3200.0 * hz, 1.6),
            at,
            true,
        )
        .ring(
            [
                [2350.0 * hz, 0.010, 0.030 * level],
                [5100.0 * hz, 0.005, 0.012 * level],
                [950.0 * hz, 0.014, 0.018 * level],
                [0.0; 3],
            ],
            [0.0; 2],
        )
    }

    /// A switch flipped: the hazard button on the dash, or the signal
    /// stalk on the column clicking into its detent.
    pub fn switch(stalk: bool, at: [f32; 2]) -> Self {
        let hz = if stalk { 0.7 } else { 1.0 };
        Self::new(
            [300.0 * hz, 200.0 * hz, 0.010, 0.05],
            [0.16, 0.006],
            (2600.0 * hz, 1.0),
            at,
            true,
        )
        .ring(
            [
                [1350.0 * hz, 0.018, 0.035],
                [3100.0 * hz, 0.008, 0.015],
                [0.0; 3],
                [0.0; 3],
            ],
            [0.0; 2],
        )
    }

    /// One tooth of the handbrake's ratchet as the lever is pulled up,
    /// `s` rising as it tightens.
    pub fn pawl(s: f32, at: [f32; 2]) -> Self {
        Self::new(
            [420.0, 300.0, 0.006, 0.03 * s],
            [0.12 * s, 0.0025],
            (3400.0, 2.0),
            at,
            true,
        )
        .ring(
            [
                [1900.0, 0.009, 0.04 * s],
                [4300.0, 0.005, 0.015 * s],
                [0.0; 3],
                [0.0; 3],
            ],
            [0.0; 2],
        )
    }

    /// The handbrake let off: the button clicks and the lever drops.
    pub fn lever_down(at: [f32; 2]) -> Self {
        Self::new(
            [130.0, 85.0, 0.05, 0.12],
            [0.14, 0.006],
            (2200.0, 1.2),
            at,
            true,
        )
        .ring(
            [[700.0, 0.03, 0.03], [0.0; 3], [0.0; 3], [0.0; 3]],
            [0.0; 2],
        )
    }

    /// One soft note of the dashboard's chime at `hz`, `s` from 0 to 1:
    /// mostly its fundamental, rung like a small bar, with a gentle start.
    pub fn bell(hz: f32, s: f32, at: [f32; 2]) -> Self {
        let mut bell = Self::new([0.0; 4], [0.0; 2], (hz, 1.0), at, true).ring(
            [
                [hz, 0.45, 0.07 * s],
                [2.0 * hz, 0.2, 0.012 * s],
                [3.0 * hz, 0.12, 0.005 * s],
                [4.16 * hz, 0.06, 0.003 * s],
            ],
            [0.0; 2],
        );
        bell.attack = 0.008;
        bell
    }

    /// The clutch taking up the drive after a shift.
    pub fn clunk(s: f32, at: [f32; 2]) -> Self {
        Self::new(
            [70.0, 48.0, 0.07, 0.22 * s],
            [0.03 * s, 0.008],
            (1600.0, 0.9),
            at,
            true,
        )
    }

    /// A tire striking a curb, `s` from 0 for a gentle roll to 1 for a hard
    /// strike: a dull thump through the car and a slap of rubber.
    pub fn curb(s: f32, at: [f32; 2]) -> Self {
        let pitch = 1.0 + 0.3 * s;
        Self::new(
            [95.0 * pitch, 55.0, 0.04 + 0.04 * s, 0.25 * s],
            [0.35 * s * s, 0.012],
            (450.0, 1.0),
            at,
            true,
        )
    }

    /// One axle dropping over the joint of a bridge, `s` from 0 to 1.
    pub fn joint(s: f32) -> Self {
        Self::new(
            [78.0, 46.0, 0.035, 0.55 * s],
            [1.7 * s, 0.012],
            (320.0, 0.8),
            [1.0; 2],
            true,
        )
    }

    /// A hit on `what`, `s` from 0 for a touch to 1 for a crash at 80 mph,
    /// even steps of it even steps in loudness.
    pub fn hit(what: Struck, s: f32, at: [f32; 2]) -> Self {
        let long = 0.1 + 0.2 * s;
        let s = 2.2 * exp(-3.6 * (1.0 - s));
        let thump = [95.0, 38.0, long, 0.5 * s];
        match what {
            Struck::Wall | Struck::Unknown => {
                Self::new(thump, [0.5 * s, 0.03 + 0.2 * long], (900.0, 0.8), at, false)
            }
            // A dull wooden knock, and the crown shaking.
            Struck::Tree => Self::new(
                [110.0, 55.0, long, 0.5 * s],
                [0.25 * s, 0.025],
                (1500.0, 1.5),
                at,
                false,
            )
            .ring(
                [
                    [220.0, 0.08, 0.2 * s],
                    [480.0, 0.05, 0.12 * s],
                    [0.0; 3],
                    [0.0; 3],
                ],
                [0.05 * s, 0.5],
            ),
            // A hollow steel tube rings on.
            Struck::Pole => Self::new(thump, [0.2 * s, 0.02], (2500.0, 1.2), at, false).ring(
                [
                    [310.0, 0.9, 0.10 * s],
                    [860.0, 0.6, 0.08 * s],
                    [1690.0, 0.4, 0.05 * s],
                    [2780.0, 0.3, 0.03 * s],
                ],
                [0.0; 2],
            ),
            // A thin post twangs higher and the sign on it rattles.
            Struck::Sign => Self::new(
                [120.0, 70.0, 0.08, 0.4 * s],
                [0.2 * s, 0.015],
                (3000.0, 1.2),
                at,
                false,
            )
            .ring(
                [
                    [520.0, 0.3, 0.08 * s],
                    [1440.0, 0.25, 0.05 * s],
                    [2900.0, 0.2, 0.03 * s],
                    [0.0; 3],
                ],
                [0.08 * s, 0.25],
            ),
            // Body panels drum and plastic crunches.
            Struck::Car => Self::new(
                [100.0, 50.0, long, 0.45 * s],
                [0.3 * s, 0.03 + 0.15 * long],
                (2200.0, 1.0),
                at,
                false,
            )
            .ring(
                [
                    [190.0, 0.1, 0.15 * s],
                    [340.0, 0.08, 0.1 * s],
                    [0.0; 3],
                    [0.0; 3],
                ],
                [0.0; 2],
            ),
        }
    }

    /// What a hard hit adds, `s` as for the hit: panels folding for a third
    /// of a second and glass falling on after.
    pub fn wreck(s: f32, at: [f32; 2]) -> Self {
        let s = exp(-3.6 * (1.0 - s));
        Self::new(
            [150.0, 60.0, 0.2, 0.3 * s],
            [1.1 * s, 0.13],
            (1900.0, 0.6),
            at,
            false,
        )
        .ring(
            [
                [410.0, 0.22, 0.22 * s],
                [770.0, 0.18, 0.16 * s],
                [3400.0, 0.3, 0.05 * s],
                [5200.0, 0.24, 0.04 * s],
            ],
            [0.5 * s, 0.3],
        )
    }

    /// How loud it still is, for choosing which voice makes way.
    pub fn level(&self) -> f32 {
        if self.end == 0.0 {
            return 0.0;
        }
        self.thump[3] * exp(-self.t / self.thump[2].max(1e-3))
            + self.modes[0][2] * exp(-self.t / self.modes[0][1].max(1e-3))
    }

    pub fn next(&mut self, noise: &mut Noise) -> f32 {
        if self.end == 0.0 {
            return 0.0;
        }
        self.t += DT;
        if self.t > self.end {
            self.end = 0.0;
            return 0.0;
        }
        let t = self.t;
        let [from, to, decay, level] = self.thump;
        let hz = to + (from - to) * exp(-t / 0.04);
        self.phase = (self.phase + hz * DT).fract();
        let attack = (t / self.attack).min(1.0);
        let mut out = (TAU * self.phase).sin() * level * exp(-t / decay.max(1e-3)) * attack;
        let n = noise.next();
        let rattle = self.rattle[0]
            * exp(-t / self.rattle[1].max(1e-3))
            * (0.5 + 0.5 * (TAU * 18.0 * t).sin());
        out += self
            .band
            .band(n * (self.crack[0] * exp(-t / self.crack[1].max(1e-3)) + rattle));
        for (mode, phase) in self.modes.iter().zip(&mut self.phases) {
            if mode[2] > 0.0 {
                *phase = (*phase + mode[0] * DT).fract();
                out += (TAU * *phase).sin() * mode[2] * exp(-t / mode[1]) * attack;
            }
        }
        out
    }
}
