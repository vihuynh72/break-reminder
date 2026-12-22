//! Other traffic going by: the few loudest near the view each get a wash of
//! tire noise and engine hum that swells as they near, drops in pitch as
//! they pass, and dulls with distance, a truck's with a deep rush of air
//! beside it; and all the rest of it together is one bed of noise.

use super::dsp::*;
use super::synth::place;
use bevy::math::DVec3;

/// Cars heard at once.
pub const VOICES: usize = 4;
/// The furthest a car, a truck and the bed of the rest are heard, m.
const RANGE: f64 = 60.0;
const TRUCK_RANGE: f64 = 120.0;
const BED_RANGE: f64 = 180.0;
/// Something longer than the first is a truck, the more so up to the second, m.
const BULK: [f64; 2] = [6.0, 16.8];
/// Speed of sound, m/s.
pub const SOUND: f32 = 343.0;
/// How loud the air a truck pushes aside is, right beside it.
const RUSH: f32 = 6.0;

/// Another car, for the ear.
#[derive(Clone, Copy, Debug)]
pub struct Other {
    pub id: u32,
    /// Its middle, the way it faces and its speed along that, m/s.
    pub pos: DVec3,
    pub ahead: DVec3,
    pub speed: f64,
    /// m
    pub length: f64,
}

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
    /// To the nearest part of it, m.
    pub distance: f32,
    /// 0 for a car to 1 for the longest truck.
    pub bulk: f32,
}

/// Picks the loudest cars near the ear at `at`, whose right points along
/// `right` and which moves at `moving` m/s, from `cars`, and sums the rest up
/// to the left and the right of it. A car keeps its voice while it stays
/// among them, in `slots`.
pub fn hear(
    at: DVec3,
    right: DVec3,
    moving: DVec3,
    cars: impl Iterator<Item = Other>,
    slots: &mut [Option<u32>; VOICES],
) -> ([Passer; VOICES], [f32; 2]) {
    let mut near: Vec<(u32, Passer)> = cars
        .filter_map(|car| {
            // From the nearest part of it: a long truck is beside for a while.
            let half = car.length / 2.0;
            let part = (at - car.pos).dot(car.ahead).clamp(-half, half);
            let to = car.pos + car.ahead * part - at;
            let d = to.length();
            if d > BED_RANGE {
                return None;
            }
            let toward = -to / d.max(0.1);
            let bulk = ((car.length - BULK[0]) / (BULK[1] - BULK[0])).clamp(0.0, 1.0);
            let bulk = bulk.sqrt();
            let range = RANGE + (TRUCK_RANGE - RANGE) * bulk;
            let fade = (1.0 - d / range).max(0.0).powi(2);
            let passer = Passer {
                gain: (fade / (1.0 + d / 5.0) * (1.0 + bulk)) as f32,
                pan: (to / d.max(0.1)).dot(right) as f32,
                speed: car.speed as f32,
                closing: (car.ahead * car.speed - moving).dot(toward) as f32,
                distance: d as f32,
                bulk: bulk as f32,
            };
            Some((car.id, passer))
        })
        .collect();
    let loudness = |p: &Passer| p.gain * (0.3 + p.speed / 15.0);
    near.sort_by(|a, b| loudness(&b.1).total_cmp(&loudness(&a.1)));
    let mut bed = [0.0; 2];
    for (_, p) in near.split_off(near.len().min(VOICES)) {
        let fade = (1.0 - p.distance / BED_RANGE as f32).powi(2) / (1.0 + p.distance / 8.0);
        let power = (fade * (1.0 + p.bulk)).powi(2) * (p.speed / 30.0).powi(3);
        bed[0] += power * (1.0 - p.pan);
        bed[1] += power * (1.0 + p.pan);
    }
    near.retain(|(_, p)| p.gain > 0.0);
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
    let heard = slots.map(|slot| {
        slot.and_then(|id| near.iter().find(|n| n.0 == id))
            .map_or_else(Passer::default, |n| n.1)
    });
    (heard, bed.map(f32::sqrt))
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
    bulk: f32,
    /// How loud the air it pushes aside is, which is heard only close by.
    rush: f32,
    hum: f32,
    noise: Noise,
    tires: Svf,
    engine: Svf,
    air: Svf,
    push: Svf,
}

impl Wash {
    pub fn new(seed: u32) -> Self {
        Self {
            gain: 0.0,
            pan: 0.0,
            at: [1.0; 2],
            speed: 0.0,
            shift: 1.0,
            bulk: 0.0,
            rush: 0.0,
            hum: 0.0,
            noise: Noise::new(seed),
            tires: Svf::new(500.0, 0.6),
            engine: Svf::new(250.0, 0.7),
            air: Svf::new(8000.0, 0.6),
            push: Svf::new(120.0, 0.7),
        }
    }

    /// Called once per block with what the car is doing.
    pub fn retune(&mut self, p: &Passer) {
        // One gone out of hearing dies away as it last was.
        if p.gain == 0.0 {
            return;
        }
        let k = pole(0.05 / BLOCK as f32);
        ease(&mut self.pan, p.pan, k);
        self.at = place(self.pan);
        ease(&mut self.speed, p.speed, k);
        ease(&mut self.bulk, p.bulk, k);
        let near = 1.0 / (1.0 + (p.distance / 4.0).powi(2));
        let rush = (0.15 + 0.85 * p.bulk) * near * (p.speed / 30.0).powi(2);
        ease(&mut self.rush, rush, k);
        // Pitch rises as it nears and falls as it goes.
        let shift = SOUND / (SOUND - p.closing.clamp(-60.0, 60.0));
        ease(&mut self.shift, shift, k);
        let hz = (250.0 + 35.0 * self.speed) * (1.0 - 0.35 * self.bulk);
        self.tires.tune(hz * self.shift, 0.6);
        self.air.tune(9000.0 / (1.0 + p.distance / 20.0), 0.6);
    }

    pub fn next(&mut self, p: &Passer) -> f32 {
        ease(&mut self.gain, p.gain, pole(0.04));
        if self.gain < 1e-4 {
            return 0.0;
        }
        let v = self.speed / 15.0;
        let n = self.noise.next();
        let tires = self.tires.low(n) * v * v.sqrt().sqrt();
        // A small four turning at about 100 rpm for each m/s, or a truck's
        // big diesel, which turns slowly whatever its speed.
        let small = 25.0 + 1.8 * self.speed;
        let hz = small + (72.0 - small) * self.bulk;
        self.hum = (self.hum + hz * self.shift * DT).fract();
        let engine = self.engine.low(2.0 * self.hum - 1.0) * (0.25 + 0.35 * self.bulk);
        let rush = self.push.low(n) * self.rush * RUSH;
        self.air.low(tires + engine + rush) * self.gain * 0.45
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hears_the_nearest_and_keeps_their_voices() {
        let car = |id, x: f64, z: f64| Other {
            id,
            pos: DVec3::new(x, 0.0, z),
            ahead: DVec3::NEG_Z,
            speed: 15.0,
            length: 4.7,
        };
        let mut slots = [None; VOICES];
        let cars = [car(1, 3.0, 0.0), car(2, -3.0, 20.0), car(3, 0.0, 200.0)];
        let (heard, _) = hear(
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
        let (heard, _) = hear(
            DVec3::ZERO,
            DVec3::X,
            DVec3::ZERO,
            later.into_iter(),
            &mut slots,
        );
        assert_eq!(slots, [Some(4), Some(2), None, None]);
        assert!(heard[1].closing < 0.0);
    }

    #[test]
    fn a_truck_is_beside_along_its_length_and_a_crowd_is_a_bed() {
        let other = |id, x: f64, z: f64, length| Other {
            id,
            pos: DVec3::new(x, 0.0, z),
            ahead: DVec3::NEG_Z,
            speed: 28.0,
            length,
        };
        let hear = |cars: &[Other]| {
            let cars = cars.iter().copied();
            hear(
                DVec3::ZERO,
                DVec3::X,
                DVec3::ZERO,
                cars,
                &mut Default::default(),
            )
        };
        // Its tail is still level with the ear.
        let ([truck, ..], _) = hear(&[other(1, 3.5, -7.0, 16.8)]);
        assert!(truck.distance < 3.6 && truck.pan > 0.99 && truck.bulk == 1.0);
        let ([car, ..], _) = hear(&[other(1, 3.5, -7.0, 4.7)]);
        assert!(truck.gain > 2.0 * car.gain && car.bulk == 0.0);
        // Ten cars down the left lane: four voices, and the rest a bed there.
        let crowd: Vec<_> = (0..10)
            .map(|k| other(k, -5.0, 9.0 * f64::from(k), 4.7))
            .collect();
        let (voices, bed) = hear(&crowd);
        assert!(voices.iter().all(|v| v.gain > 0.0) && bed[0] > 1.05 * bed[1]);
        assert_eq!(hear(&crowd[..4]).1, [0.0; 2]);
    }
}
