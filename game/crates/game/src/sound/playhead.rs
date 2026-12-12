//! The car's steps reach the sound in bursts: one or two a frame, none
//! while a frame stalls, then several at once. They are played back at a
//! steady pace a little behind the newest, along straight lines between
//! them, so the engine's speed glides however unevenly they arrive. The
//! lead kept in hand grows after a stall and shrinks again while frames
//! come on time.

use super::dsp::{BLOCK_DT, DT};
use super::synth::Car;
use std::collections::VecDeque;

/// Steps kept: more than a second's worth.
const KEPT: usize = 96;
/// Lead kept beyond the lowest seen lately, s.
const MARGIN: f32 = 0.004;
/// Below this lead the pace slows toward a stop, rather than run out, s.
const STARVE: f32 = 0.006;
/// How fast the lowest lead seen lately is forgotten, s per s.
const FORGET: f32 = 0.01;
/// Pace change per second of lead beyond the margin, and its limits.
const STEER: f32 = 2.0;
const PACE: [f32; 2] = [0.95, 1.05];
/// A lead outside this means the clock was reset or the game slept: start
/// again just behind the newest step, s.
const LOST: [f32; 2] = [-0.25, 1.0];

pub struct Playhead {
    /// Times on the fixed clock, s, and the car then.
    steps: VecDeque<(f64, Car)>,
    /// Where the sound is on the fixed clock, s.
    clock: f64,
    /// The lowest lead lately, s.
    low: f32,
    pace: f32,
}

impl Playhead {
    pub fn new() -> Self {
        Self {
            steps: VecDeque::with_capacity(KEPT),
            clock: 0.0,
            low: 0.0,
            pace: 0.0,
        }
    }

    /// Where the sound is on the fixed clock, s.
    pub fn clock(&self) -> f64 {
        self.clock
    }

    pub fn push(&mut self, t: f64, car: Car) {
        match self.steps.back() {
            // The same step again replaces it; an earlier one starts afresh.
            Some(&(last, _)) if t <= last => {
                if t < last {
                    self.steps.clear();
                } else {
                    self.steps.pop_back();
                }
            }
            _ if self.steps.len() == KEPT => {
                self.steps.pop_front();
            }
            _ => {}
        }
        if self.steps.is_empty() {
            self.restart(t);
        }
        self.steps.push_back((t, car));
    }

    fn restart(&mut self, newest: f64) {
        self.clock = newest - f64::from(2.0 * MARGIN);
        self.low = 2.0 * MARGIN;
    }

    /// Sets the pace for the next block.
    pub fn pace(&mut self) {
        let Some(&(newest, _)) = self.steps.back() else {
            self.pace = 0.0;
            return;
        };
        let mut lead = (newest - self.clock) as f32;
        if !(LOST[0]..LOST[1]).contains(&lead) {
            self.restart(newest);
            lead = 2.0 * MARGIN;
        }
        self.low = (self.low + FORGET * BLOCK_DT).min(lead);
        self.pace = if lead < STARVE {
            lead.max(0.0) / STARVE
        } else {
            (1.0 + STEER * (self.low - MARGIN)).clamp(PACE[0], PACE[1])
        };
    }

    /// Moves on a sample and returns the car there.
    pub fn next(&mut self) -> Car {
        self.clock += f64::from(DT * self.pace);
        while self.steps.len() > 2 && self.steps[1].0 <= self.clock {
            self.steps.pop_front();
        }
        match (self.steps.front(), self.steps.get(1)) {
            (Some(&(t0, a)), Some(&(t1, b))) => {
                let s = ((self.clock - t0) / (t1 - t0)).clamp(0.0, 1.0) as f32;
                a.lerp(&b, s)
            }
            (Some(&(_, a)), None) => a,
            _ => Car::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::dsp::{BLOCK, RATE};

    /// Plays steps of a steady climb of 3000 rpm/s, sent in bursts as the
    /// frames in `frames` (ms each, the steps due by then sent at its end)
    /// allow, and returns the rpm played each sample.
    fn play(frames: &[f64]) -> Vec<f32> {
        let mut head = Playhead::new();
        let step = 1.0 / 60.0;
        let (mut wall, mut sent, mut out) = (0.0, 0, Vec::new());
        for ms in frames {
            wall += ms / 1000.0;
            while f64::from(sent) * step <= wall {
                let t = f64::from(sent) * step;
                let car = Car {
                    rpm: 1000.0 + 3000.0 * t as f32,
                    ..Car::default()
                };
                head.push(t, car);
                sent += 1;
            }
            // The device asks for its samples between frames.
            let samples = (ms / 1000.0 * f64::from(RATE)) as usize;
            for _ in 0..samples {
                if out.len() % BLOCK as usize == 0 {
                    head.pace();
                }
                out.push(head.next().rpm);
            }
        }
        out
    }

    #[test]
    fn glides_through_stalls() {
        // Frames at 60 Hz with a 50 ms stall every half second and a run of
        // late ones, as a loaded machine gives.
        let mut frames = Vec::new();
        for i in 0..240 {
            frames.push(match i % 30 {
                0 => 50.0,
                10..=13 => 33.0,
                _ => 1000.0 / 60.0,
            });
        }
        let rpm = play(&frames);
        let after = &rpm[RATE as usize..];
        // Never a jump: the climb is 0.0625 rpm a sample, and the pace
        // changes it by at most 5% except while waiting out a stall.
        let most = after
            .windows(2)
            .map(|w| w[1] - w[0])
            .fold(0.0_f32, |a, d| a.max(d.abs()));
        assert!(most < 0.07, "{most} rpm in one sample");
        // Behind the newest by a few steps at most.
        let climbed = after.last().unwrap() - after[0];
        let seconds = after.len() as f32 / RATE;
        assert!(climbed > 0.9 * 3000.0 * seconds, "{climbed}");
    }
}
