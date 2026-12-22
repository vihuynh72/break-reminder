//! Other cars going by: the few loudest near the view each get a wash of
//! tire noise and engine hum that swells as they near, drops in pitch as
//! they pass, and dulls with distance.

use super::dsp::*;
use super::synth::place;
use bevy::math::DVec3;

/// Cars heard at once, and the furthest heard, m.
pub const VOICES: usize = 4;
const RANGE: f64 = 60.0;
/// Speed of sound, m/s.
pub const SOUND: f32 = 343.0;

/// What the synthesizer is told of one car going by.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Passer {
    /// How loud from where it is, 0 for none.
    pub gain: f32,
    /// From -1 at the left ear to 1 at the right.
    pub pan: f32,
    /// Its speed and how fast it closes on the ear, positive nearing, m/s.
    pub speed: f32,
    pub closing: f32,
    /// m
    pub distance: f32,
}

/// Picks the loudest cars near the ear at `at`, whose right points along
/// `right` and which moves at `moving` m/s, from `cars` (id, place and
/// velocity). A car keeps its voice while it stays among them, in `slots`.
pub fn hear(
    at: DVec3,
    right: DVec3,
    moving: DVec3,
    cars: impl Iterator<Item = (u32, DVec3, DVec3)>,
    slots: &mut [Option<u32>; VOICES],
) -> [Passer; VOICES] {
    let mut near: Vec<(u32, Passer)> = cars
        .filter_map(|(id, pos, vel)| {
            let to = pos - at;
            let d = to.length();
            if d > RANGE {
                return None;
            }
            let toward = -to / d.max(0.1);
            let fade = (1.0 - d / RANGE).powi(2);
            let passer = Passer {
                gain: (fade / (1.0 + d / 5.0)) as f32,
                pan: (to / d.max(0.1)).dot(right) as f32,
                speed: vel.length() as f32,
                closing: (vel - moving).dot(toward) as f32,
                distance: d as f32,
            };
            Some((id, passer))
        })
        .collect();
    let loudness = |p: &Passer| p.gain * (0.3 + p.speed / 15.0);
    near.sort_by(|a, b| loudness(&b.1).total_cmp(&loudness(&a.1)));
    near.truncate(VOICES);
    // Cars still heard keep their voice; the rest take the free ones.
    for slot in slots.iter_mut() {
        if slot.is_some_and(|id| !near.iter().any(|n| n.0 == id)) {
            *slot = None;
        }
    }
    for (id, _) in &near {
        if !slots.contains(&Some(*id)) {
            if let Some(free) = slots.iter_mut().find(|s| s.is_none()) {
                *free = Some(*id);
            }
        }
    }
    slots.map(|slot| {
        slot.and_then(|id| near.iter().find(|n| n.0 == id))
            .map_or_else(Passer::default, |n| n.1)
    })
}

/// One car's wash of sound.
#[derive(Clone)]
pub struct Wash {
    gain: f32,
    /// Where it is and its left and right gains.
    pub pan: f32,
    pub at: [f32; 2],
    speed: f32,
    shift: f32,
    hum: f32,
    noise: Noise,
    tires: Svf,
    engine: Svf,
    air: Svf,
}

impl Wash {
    pub fn new(seed: u32) -> Self {
        Self {
            gain: 0.0,
            pan: 0.0,
            at: [1.0; 2],
            speed: 0.0,
            shift: 1.0,
            hum: 0.0,
            noise: Noise::new(seed),
            tires: Svf::new(500.0, 0.6),
            engine: Svf::new(250.0, 0.7),
            air: Svf::new(8000.0, 0.6),
        }
    }

    /// Called once per block with what the car is doing.
    pub fn retune(&mut self, p: &Passer) {
        let k = pole(0.05 / BLOCK as f32);
        ease(&mut self.pan, p.pan, k);
        self.at = place(self.pan);
        ease(&mut self.speed, p.speed, k);
        // Pitch rises as it nears and falls as it goes.
        let shift = SOUND / (SOUND - p.closing.clamp(-60.0, 60.0));
        ease(&mut self.shift, shift, k);
        self.tires
            .tune((250.0 + 35.0 * self.speed) * self.shift, 0.6);
        self.air.tune(9000.0 / (1.0 + p.distance / 20.0), 0.6);
    }

    pub fn next(&mut self, p: &Passer) -> f32 {
        ease(&mut self.gain, p.gain, pole(0.04));
        if self.gain < 1e-4 {
            return 0.0;
        }
        let v = self.speed / 15.0;
        let tires = self.tires.low(self.noise.next()) * v * v.sqrt().sqrt();
        // A small four turning at about 100 rpm for each m/s.
        self.hum = (self.hum + (25.0 + 1.8 * self.speed) * self.shift * DT).fract();
        let engine = self.engine.low(2.0 * self.hum - 1.0) * 0.25;
        self.air.low(tires + engine) * self.gain * 0.8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hears_the_nearest_and_keeps_their_voices() {
        let car = |id, x: f64, z: f64| (id, DVec3::new(x, 0.0, z), DVec3::new(0.0, 0.0, -15.0));
        let mut slots = [None; VOICES];
        let cars = [car(1, 3.0, 0.0), car(2, -3.0, 20.0), car(3, 0.0, 200.0)];
        let heard = hear(
            DVec3::ZERO,
            DVec3::X,
            DVec3::ZERO,
            cars.into_iter(),
            &mut slots,
        );
        // Out of range is not heard; the near one is loudest, on the right.
        assert_eq!(slots, [Some(1), Some(2), None, None]);
        assert!(heard[0].gain > heard[1].gain && heard[0].pan > 0.9 && heard[1].pan < 0.0);
        // Coming from behind it closes; once past it goes away.
        assert!(heard[1].closing > 0.0);
        let later = [car(2, -3.0, -20.0), car(4, 2.0, 5.0)];
        let heard = hear(
            DVec3::ZERO,
            DVec3::X,
            DVec3::ZERO,
            later.into_iter(),
            &mut slots,
        );
        assert_eq!(slots, [Some(4), Some(2), None, None]);
        assert!(heard[1].closing < 0.0);
    }
}
