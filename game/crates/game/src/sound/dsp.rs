//! Small signal-processing parts for the synthesizer.

use std::f32::consts::PI;

/// Samples per second.
pub const RATE: f32 = 48_000.0;
pub const DT: f32 = 1.0 / RATE;
/// Controls that change slowly are worked out once per block of samples.
pub const BLOCK: u32 = 32;
pub const BLOCK_DT: f32 = DT * BLOCK as f32;

/// Share of the way a one-pole smoother with time constant `tau` (s) moves
/// toward its target each sample: 1 - e^(-DT/tau) for tau well over DT.
pub const fn pole(tau: f32) -> f32 {
    let x = DT / tau;
    x * (1.0 - 0.5 * x)
}

/// e^x for x from -80 to 0, to about 1e-4.
pub fn exp(x: f32) -> f32 {
    let t = x.max(-80.0) * std::f32::consts::LOG2_E;
    let i = t.floor();
    let f = t - i;
    let p = 1.0 + f * (0.696_065_6 + f * (0.224_494_34 + f * 0.079_440_24));
    f32::from_bits(((i as i32 + 127) << 23) as u32) * p
}

/// Moves `x` a share `k` of the way to `target` and returns it.
pub fn ease(x: &mut f32, target: f32, k: f32) -> f32 {
    *x += (target - *x) * k;
    *x
}

pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// White noise from -1 to 1.
#[derive(Clone)]
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Self {
        Self(seed | 1)
    }

    pub fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x as i32 as f32 / 2_147_483_648.0
    }
}

/// A number between the two of `range`.
pub fn draw(dice: &mut Noise, range: [f32; 2]) -> f32 {
    range[0] + (range[1] - range[0]) * (0.5 + 0.5 * dice.next())
}

/// A slow random value from -1 to 1 that drifts to a new target `hz` times
/// a second, for wobble, gusts and pitch wander. Read it every `dt` seconds.
#[derive(Clone)]
pub struct Wander {
    noise: Noise,
    value: f32,
    target: f32,
    k: f32,
    period: u32,
    left: u32,
}

impl Wander {
    pub fn new(seed: u32, hz: f32, dt: f32) -> Self {
        Self {
            noise: Noise::new(seed),
            value: 0.0,
            target: 0.0,
            k: (2.0 * hz * dt).min(1.0),
            period: (1.0 / (hz * dt)).max(1.0) as u32,
            left: 0,
        }
    }

    pub fn next(&mut self) -> f32 {
        if self.left == 0 {
            self.left = self.period;
            self.target = self.noise.next();
        }
        self.left -= 1;
        ease(&mut self.value, self.target, self.k)
    }
}

/// A state-variable filter (Simper's trapezoidal form), which stays stable
/// and quiet while its frequency moves.
#[derive(Clone, Copy, Default)]
pub struct Svf {
    ic1: f32,
    ic2: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    k: f32,
}

impl Svf {
    pub fn new(hz: f32, q: f32) -> Self {
        let mut f = Self::default();
        f.tune(hz, q);
        f
    }

    pub fn tune(&mut self, hz: f32, q: f32) {
        let g = (PI * hz.clamp(10.0, RATE * 0.45) / RATE).tan();
        self.k = 1.0 / q;
        self.a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }

    /// Low and band outputs; the band output peaks at 1/k.
    fn run(&mut self, x: f32) -> (f32, f32) {
        let v3 = x - self.ic2;
        let v1 = self.a1 * self.ic1 + self.a2 * v3;
        let v2 = self.ic2 + self.a2 * self.ic1 + self.a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        (v2, v1)
    }

    pub fn low(&mut self, x: f32) -> f32 {
        self.run(x).0
    }

    /// Unity gain at the center frequency.
    pub fn band(&mut self, x: f32) -> f32 {
        self.run(x).1 * self.k
    }

    pub fn high(&mut self, x: f32) -> f32 {
        let (low, band) = self.run(x);
        x - self.k * band - low
    }

    /// A bell that multiplies the center frequency by `gain`.
    pub fn peak(&mut self, x: f32, gain: f32) -> f32 {
        x + (gain - 1.0) * self.band(x)
    }
}

/// A delay line of a fixed number of samples.
pub struct Delay {
    buf: Vec<f32>,
    at: usize,
}

impl Delay {
    pub fn new(seconds: f32) -> Self {
        Self {
            buf: vec![0.0; (seconds * RATE) as usize],
            at: 0,
        }
    }

    /// The sample stored the length of the line ago.
    pub fn tap(&self) -> f32 {
        self.buf[self.at]
    }

    /// The sample stored `back` samples ago, from 1 to the length of the
    /// line, between two where it falls between them.
    pub fn back(&self, back: f32) -> f32 {
        let n = self.buf.len();
        let back = back.clamp(1.0, (n - 1) as f32);
        let whole = back as usize;
        let read = |k: usize| self.buf[(self.at + n - k) % n];
        let (new, old) = (read(whole), read(whole + 1));
        new + (old - new) * (back - whole as f32)
    }

    pub fn push(&mut self, x: f32) {
        self.buf[self.at] = x;
        self.at = (self.at + 1) % self.buf.len();
    }
}

/// A rounded clip that is close to `tanh` for |x| up to 3 and holds at ±1.
pub fn soft(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gain_at(hz: f32, mut filter: impl FnMut(f32) -> f32) -> f32 {
        let n = (RATE * 0.5) as usize;
        let peak = (0..n)
            .map(|i| filter((std::f32::consts::TAU * hz * i as f32 * DT).sin()))
            .skip(n / 2)
            .fold(0.0_f32, |a, y| a.max(y.abs()));
        peak
    }

    #[test]
    fn filters_pass_and_stop() {
        let mut low = Svf::new(500.0, 0.707);
        assert!((gain_at(100.0, |x| low.low(x)) - 1.0).abs() < 0.05);
        let mut low = Svf::new(500.0, 0.707);
        assert!(gain_at(5000.0, |x| low.low(x)) < 0.02);
        let mut band = Svf::new(1000.0, 4.0);
        assert!((gain_at(1000.0, |x| band.band(x)) - 1.0).abs() < 0.05);
        let mut band = Svf::new(1000.0, 4.0);
        assert!(gain_at(250.0, |x| band.band(x)) < 0.1);
        let mut high = Svf::new(1000.0, 0.707);
        assert!(gain_at(100.0, |x| high.high(x)) < 0.02);
        let mut bell = Svf::new(1000.0, 2.0);
        assert!((gain_at(1000.0, |x| bell.peak(x, 2.0)) - 2.0).abs() < 0.1);
    }

    #[test]
    fn delay_returns_what_it_stored() {
        let mut d = Delay::new(4.0 * DT);
        let out: Vec<f32> = (1..=6)
            .map(|i| {
                let old = d.tap();
                d.push(i as f32);
                old
            })
            .collect();
        assert_eq!(out, [0.0, 0.0, 0.0, 0.0, 1.0, 2.0]);
        assert_eq!([1.0, 2.5, 3.0].map(|back| d.back(back)), [6.0, 4.5, 4.0]);
        assert!((soft(0.1) - 0.1_f32.tanh()).abs() < 1e-3 && soft(9.0) == 1.0);
        for i in 0..=8000 {
            let x = -(i as f32) / 100.0;
            assert!((exp(x) / x.exp() - 1.0).abs() < 2e-3, "{x}");
        }
        assert!((pole(0.002) / (1.0 - (-DT / 0.002_f32).exp()) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn noise_and_wander_stay_in_range() {
        let mut n = Noise::new(7);
        let mut w = Wander::new(9, 5.0, DT);
        let (mut sum, mut square) = (0.0, 0.0);
        for _ in 0..48_000 {
            let x = n.next();
            assert!((-1.0..=1.0).contains(&x) && (-1.0..=1.0).contains(&w.next()));
            sum += x;
            square += x * x;
        }
        assert!((sum / 48_000.0_f32).abs() < 0.02 && (square / 48_000.0 - 1.0 / 3.0).abs() < 0.02);
    }
}
