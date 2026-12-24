//! A jet coming in to land: a deep roar with the whine of its fans over it,
//! which arrives as late as sound does, so it comes from behind where the
//! plane is seen.

use super::dsp::*;
use super::synth::place;
use super::traffic::SOUND;
use bevy::math::DVec3;
use std::f32::consts::TAU;

/// It is as loud as it gets from this near, m, and the air takes the rest of
/// it over so many meters.
const FULL: f64 = 180.0;
const AIR: f64 = 4_000.0;
/// Its fans' two notes, Hz.
const FANS: [f32; 2] = [2_150.0, 3_020.0];

/// What the synthesizer is told of a plane.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Jet {
    /// How loud from where it is, 0 for none.
    pub gain: f32,
    /// From -1 at the left ear to 1 at the right.
    pub pan: f32,
    /// How much higher it sounds nearing, or lower going.
    pub shift: f32,
    /// m
    pub distance: f32,
}

/// The plane at `at` moving at `vel`, m/s, for an ear whose right points
/// along `right`.
pub fn hear(ear: DVec3, right: DVec3, at: DVec3, vel: DVec3) -> Jet {
    let speed = vel.length();
    // Standing, its engines are off, and one faster than it flies was put
    // somewhere else.
    if !(1.0..100.0).contains(&speed) {
        return Jet::default();
    }
    let (to, sound) = (at - ear, f64::from(SOUND));
    // What is heard now left it `ago` seconds ago, from where the way here
    // takes sound that long.
    let (along, slower) = (to.dot(vel), sound * sound - speed * speed);
    let ago = ((along * along + slower * to.length_squared()).sqrt() - along) / slower;
    let from = to - vel * ago;
    let d = from.length().max(1.0);
    let speed = speed as f32;
    // On the runway it brakes with its engines, then rolls on them idling.
    let braking = smoothstep(16.0, 25.0, speed) * (1.0 - smoothstep(66.0, 71.0, speed));
    let power = 0.12 + 0.88 * smoothstep(12.0, 20.0, speed) + 0.7 * braking;
    let gain = (FULL / d).min(1.0) * (-d / AIR).exp();
    Jet {
        gain: gain as f32 * power,
        pan: (from / d).dot(right) as f32,
        shift: (sound / (sound + vel.dot(from) / d)) as f32,
        distance: d as f32,
    }
}

/// Its sound.
pub struct Engines {
    gain: f32,
    pan: f32,
    /// Its left and right gains.
    pub at: [f32; 2],
    shift: f32,
    fans: [f32; 2],
    rumble: Svf,
    roar: Svf,
    far: Svf,
    /// The air it comes through is never still.
    waver: Wander,
    wavers: f32,
    noise: Noise,
}

impl Engines {
    pub fn new() -> Self {
        Self {
            gain: 0.0,
            pan: 0.0,
            at: [1.0; 2],
            shift: 1.0,
            fans: [0.0; 2],
            rumble: Svf::new(150.0, 0.7),
            roar: Svf::new(620.0, 0.6),
            far: Svf::new(8000.0, 0.6),
            waver: Wander::new(131, 1.3, BLOCK_DT),
            wavers: 1.0,
            noise: Noise::new(137),
        }
    }

    /// Called once per block.
    pub fn retune(&mut self, jet: &Jet) {
        ease(&mut self.gain, jet.gain, pole(0.3 / BLOCK as f32));
        if jet.gain == 0.0 {
            return;
        }
        let k = pole(0.2 / BLOCK as f32);
        ease(&mut self.pan, jet.pan, k);
        self.at = place(self.pan);
        ease(&mut self.shift, jet.shift, k);
        self.wavers = 1.0 + 0.35 * self.waver.next();
        self.rumble.tune(150.0 * self.shift, 0.7);
        self.roar.tune(620.0 * self.shift, 0.6);
        // The further off, the duller.
        self.far.tune(9000.0 / (1.0 + jet.distance / 350.0), 0.6);
    }

    pub fn next(&mut self) -> f32 {
        if self.gain < 1e-4 {
            return 0.0;
        }
        let n = self.noise.next();
        // Opposite signs, or the two would cancel where they meet.
        let mut x = 0.55 * self.roar.band(n) - 1.1 * self.rumble.low(n);
        for (phase, hz) in self.fans.iter_mut().zip(FANS) {
            *phase = (*phase + hz * self.shift * DT).fract();
            x += 0.02 * (TAU * *phase).sin();
        }
        self.far.low(x) * self.gain * self.wavers * LOUD
    }
}

/// Its level overhead.
const LOUD: f32 = 1.2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jet_is_heard_behind_where_it_is_and_falls_in_pitch() {
        // Coming in 200 m up from the left, 1 km off, over and away.
        let (ear, vel) = (DVec3::ZERO, DVec3::X * 72.0);
        let at = |x: f64| hear(ear, DVec3::X, DVec3::new(x, 200.0, 0.0), vel);
        let (coming, over, going) = (at(-1_000.0), at(0.0), at(1_000.0));
        assert!(coming.shift > 1.2 && going.shift < 0.86, "{coming:?}");
        // Overhead to the eye, its sound still comes from the left.
        assert!(over.pan < -0.15, "{over:?}");
        assert!(over.gain > 3.0 * coming.gain && over.gain > 3.0 * going.gain);
        // Standing at its gate it is silent, and so is one put elsewhere.
        for vel in [DVec3::ZERO, DVec3::X * 9_000.0] {
            assert_eq!(hear(ear, DVec3::X, DVec3::Y * 50.0, vel).gain, 0.0);
        }
    }
}
