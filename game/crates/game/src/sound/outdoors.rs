//! What lives and moves around the car, a sample at a time: birds, crickets,
//! the wind, leaves and rain, and the street (see `street`). Every note and
//! gust is drawn as it comes, so nothing goes round again.

use super::dsp::*;
use super::street::Street;
use super::synth::place;
use std::f32::consts::{PI, TAU};

/// How loud each is around the car, 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Air {
    pub birds: f32,
    pub crickets: f32,
    pub voices: f32,
    pub music: f32,
    /// Where the music's door is, from -1 at the left ear to 1 at the right,
    /// and which tune is played behind it.
    pub door: f32,
    pub tune: u32,
    pub wind: f32,
    pub leaves: f32,
    pub rain: f32,
}

/// Levels with each at 1.
const BIRDS: f32 = 0.025;
const CRICKETS: f32 = 0.024;
const WIND: f32 = 0.24;
const LEAVES: f32 = 0.055;
const RAIN: f32 = 0.1;
/// Below this one is silent, and costs nothing.
pub const STILL: f32 = 1e-3;

/// A number between the two of `range`.
pub fn draw(dice: &mut Noise, range: [f32; 2]) -> f32 {
    range[0] + (range[1] - range[0]) * (0.5 + 0.5 * dice.next())
}

/// How a kind of bird sings: how many notes, how long each and the gap after
/// it, s, their pitch, Hz, how much of it a note slides over, how loud it is
/// and whether it is hoarse.
struct Song {
    notes: [f32; 2],
    long: [f32; 2],
    gap: [f32; 2],
    hz: [f32; 2],
    slide: f32,
    loud: f32,
    hoarse: bool,
}

const fn song(notes: [f32; 2], long: [f32; 2], gap: [f32; 2], hz: [f32; 2], slide: f32) -> Song {
    Song {
        notes,
        long,
        gap,
        hz,
        slide,
        loud: 1.0,
        hoarse: false,
    }
}

/// A finch's warble, a sparrow's whistle, a tit's chips, a dove's coo and a
/// crow's caw.
const SONGS: [Song; 5] = [
    song(
        [7.0, 14.0],
        [0.05, 0.12],
        [0.02, 0.06],
        [2500.0, 4500.0],
        0.35,
    ),
    song(
        [2.0, 4.0],
        [0.2, 0.45],
        [0.04, 0.09],
        [2900.0, 4000.0],
        0.05,
    ),
    song(
        [2.0, 6.0],
        [0.025, 0.045],
        [0.1, 0.3],
        [4600.0, 5800.0],
        0.4,
    ),
    Song {
        loud: 0.4,
        ..song([3.0, 4.0], [0.3, 0.6], [0.25, 0.5], [470.0, 540.0], 0.08)
    },
    Song {
        loud: 0.6,
        hoarse: true,
        ..song([2.0, 5.0], [0.22, 0.34], [0.18, 0.4], [430.0, 540.0], 0.15)
    },
];

/// One bird, somewhere around: it sings a phrase and rests.
struct Bird {
    dice: Noise,
    song: usize,
    notes: u32,
    /// Seconds into the note, or until it when below 0, and its length.
    t: f32,
    long: f32,
    hz: f32,
    slide: f32,
    phase: f32,
    level: f32,
    at: [f32; 2],
    throat: Svf,
}

impl Bird {
    fn new(seed: u32) -> Self {
        let mut dice = Noise::new(seed);
        Self {
            // The first is heard soon after one gets there.
            t: -draw(&mut dice, [0.3, 5.0]),
            dice,
            song: 0,
            notes: 0,
            long: 0.0,
            hz: 0.0,
            slide: 0.0,
            phase: 0.0,
            level: 0.0,
            at: [1.0; 2],
            throat: Svf::new(1350.0, 1.3),
        }
    }

    fn next(&mut self, much: f32) -> f32 {
        self.t += DT;
        if self.t < 0.0 {
            return 0.0;
        }
        if self.t >= self.long {
            let d = &mut self.dice;
            if self.notes == 0 {
                // Another phrase, after a rest, from another tree.
                self.song = draw(d, [0.0, SONGS.len() as f32 - 0.01]) as usize;
                self.notes = draw(d, SONGS[self.song].notes) as u32;
                self.level = draw(d, [0.3, 1.0]).powi(2) * SONGS[self.song].loud;
                self.at = place(d.next());
                self.t = -draw(d, [1.0, 9.0]) / much;
            } else {
                self.t = -draw(d, SONGS[self.song].gap);
            }
            let song = &SONGS[self.song];
            self.notes -= 1;
            self.long = draw(d, song.long);
            self.hz = draw(d, song.hz);
            self.slide = song.slide * d.next();
            return 0.0;
        }
        let x = self.t / self.long;
        let hz = self.hz * (1.0 + self.slide * (x - 0.5));
        self.phase = (self.phase + hz * DT).fract();
        let swell = (2.5 * (PI * x).sin()).min(1.0);
        let tone = if SONGS[self.song].hoarse {
            let rasp = 2.0 * self.phase - 1.0 + 0.8 * self.dice.next();
            1.5 * self.throat.band(rasp)
        } else {
            (TAU * self.phase).sin()
        };
        tone * swell * self.level
    }
}

/// One cricket near by: three pulses to a chirp, some chirps a second.
struct Cricket {
    rate: f32,
    hz: f32,
    chirp: f32,
    phase: f32,
    /// It chirps faster and slower, and falls silent now and then.
    mood: Wander,
    pace: f32,
    sings: f32,
    at: [f32; 2],
}

impl Cricket {
    fn next(&mut self) -> f32 {
        self.chirp = (self.chirp + self.pace * DT).fract();
        self.phase = (self.phase + self.hz * DT).fract();
        let part = self.chirp / 0.32;
        if part >= 1.0 || self.sings <= 0.0 {
            return 0.0;
        }
        let pulse = (PI * (3.0 * part).fract()).sin().powi(2);
        (TAU * self.phase).sin() * pulse * self.sings
    }
}

pub struct Outdoors {
    /// What is around, coming and going slowly.
    air: Air,
    birds: [Bird; 3],
    crickets: [Cricket; 4],
    /// The crickets further off, all at about one beat.
    field: [Svf; 2],
    beat: f32,
    beats: f32,
    street: Street,
    gust: Wander,
    gusts: [Wander; 2],
    /// Levels of the wind and the leaves in it for this block.
    blow: [[f32; 2]; 2],
    wind: [Svf; 2],
    leaves: [Svf; 2],
    noise: [Noise; 2],
    drops: [Svf; 2],
    patter: [Svf; 2],
}

impl Outdoors {
    pub fn new() -> Self {
        let mut dice = Noise::new(211);
        Self {
            air: Air::default(),
            birds: [0, 1, 2].map(|k| Bird::new(223 + 97 * k)),
            crickets: [0, 1, 2, 3].map(|k| Cricket {
                rate: draw(&mut dice, [2.1, 3.0]),
                hz: draw(&mut dice, [4100.0, 4900.0]),
                chirp: 0.0,
                phase: 0.0,
                mood: Wander::new(307 + k, 0.12, BLOCK_DT),
                pace: 0.0,
                sings: 0.0,
                at: place([-0.9, 0.8, -0.3, 0.4][k as usize]),
            }),
            field: [Svf::new(4300.0, 7.0); 2],
            beat: 0.0,
            beats: 0.0,
            street: Street::new(),
            gust: Wander::new(503, 0.22, BLOCK_DT),
            gusts: [
                Wander::new(509, 0.9, BLOCK_DT),
                Wander::new(521, 0.9, BLOCK_DT),
            ],
            blow: [[0.0; 2]; 2],
            wind: [Svf::new(250.0, 0.7); 2],
            leaves: [Svf::new(3000.0, 0.7); 2],
            noise: [Noise::new(541), Noise::new(547)],
            drops: [Svf::new(620.0, 1.6), Svf::new(710.0, 1.6)],
            patter: [Svf::new(2600.0, 0.5); 2],
        }
    }

    /// Called once per block with what is around; `roof`: something is over
    /// the car and keeps the rain off.
    pub fn retune(&mut self, air: &Air, roof: bool) {
        let k = pole(0.6 / BLOCK as f32);
        let to = |x: &mut f32, target: f32| _ = ease(x, target, k);
        to(&mut self.air.birds, air.birds);
        to(&mut self.air.crickets, air.crickets);
        to(&mut self.air.wind, air.wind);
        to(&mut self.air.leaves, air.leaves);
        let rain = if roof { 0.0 } else { air.rain };
        ease(&mut self.air.rain, rain, pole(0.06 / BLOCK as f32));
        self.street.retune(air);

        for cricket in &mut self.crickets {
            let mood = cricket.mood.next();
            cricket.pace = cricket.rate * (1.0 + 0.2 * mood);
            cricket.sings = (0.2 + 1.5 * mood).clamp(0.0, 0.6);
        }
        self.beat = (self.beat + 2.6 * BLOCK_DT).fract();
        self.beats = 0.55 + 0.45 * (TAU * self.beat).sin();

        let gust = 0.5 + 0.5 * self.gust.next();
        for ear in 0..2 {
            let g = 0.25 + 0.75 * (gust + 0.2 * self.gusts[ear].next()).max(0.0);
            self.wind[ear].tune(170.0 + 260.0 * g, 0.8);
            self.blow[ear] = [
                self.air.wind * WIND * g * g,
                self.air.leaves * LEAVES * g * g,
            ];
        }
    }

    /// What comes from outside at each ear, and the rain on the car's roof.
    pub fn next(&mut self) -> ([f32; 2], [f32; 2]) {
        let a = self.air;
        let (mut out, mut roof) = (self.street.next(), [0.0; 2]);
        let mut add = |x: f32, at: [f32; 2]| {
            out[0] += x * at[0];
            out[1] += x * at[1];
        };
        if a.birds > STILL {
            for bird in &mut self.birds {
                add(BIRDS * bird.next(a.birds) * a.birds.sqrt(), bird.at);
            }
        }
        let n = [self.noise[0].next(), self.noise[1].next()];
        if a.crickets > STILL {
            for cricket in &mut self.crickets {
                add(CRICKETS * cricket.next() * a.crickets, cricket.at);
            }
        }
        for ear in 0..2 {
            let [wind, leaves] = self.blow[ear];
            if a.crickets > STILL {
                let field = self.field[ear].band(n[ear]) * self.beats;
                out[ear] += 2.5 * CRICKETS * field * a.crickets;
            }
            if wind > 1e-6 {
                out[ear] += self.wind[ear].band(n[ear]) * wind;
            }
            if leaves > 1e-6 {
                out[ear] += self.leaves[ear].band(n[1 - ear]) * leaves;
            }
            if a.rain > STILL {
                out[ear] += 0.5 * RAIN * self.patter[ear].band(n[ear]) * a.rain;
                // Now and then a drop falls right overhead.
                let hit = n[1 - ear].abs() > 1.0 - 0.012 * a.rain;
                let drop = if hit { 9.0 * n[ear] } else { 0.4 * n[ear] };
                roof[ear] = RAIN * self.drops[ear].band(drop) * a.rain.sqrt();
            }
        }
        (out, roof)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `seconds` of `air` at both ears.
    fn listen(air: Air, seconds: f32) -> Vec<f32> {
        let mut around = Outdoors::new();
        (0..(seconds * RATE) as u32)
            .map(|i| {
                if i.is_multiple_of(BLOCK) {
                    around.retune(&air, false);
                }
                let (out, roof) = around.next();
                out[0] + out[1] + roof[0] + roof[1]
            })
            .collect()
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn everything_around_is_heard_and_stays_quiet_and_an_empty_place_is_silent() {
        let one = |set: fn(&mut Air)| {
            let mut air = Air::default();
            set(&mut air);
            air
        };
        assert!(listen(Air::default(), 2.0).iter().all(|&x| x == 0.0));
        for (what, air) in [
            ("birds", one(|a| a.birds = 1.0)),
            ("crickets", one(|a| a.crickets = 1.0)),
            ("voices", one(|a| a.voices = 1.0)),
            ("music", one(|a| (a.music, a.tune) = (1.0, 9))),
            ("wind", one(|a| a.wind = 1.0)),
            ("leaves", one(|a| a.leaves = 1.0)),
            ("rain", one(|a| a.rain = 1.0)),
        ] {
            let heard = listen(air, 20.0);
            let level = rms(&heard);
            assert!(level > 2e-4, "no {what}: {level}");
            let peak = heard.iter().fold(0.0_f32, |a, x| a.max(x.abs()));
            assert!(peak < 0.35, "{what} peaks at {peak}");
        }
    }
}
