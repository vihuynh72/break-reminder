//! People on the street: some talking further along the walk, and a band
//! heard through the wall behind a shop's door. Both are made up as they go.

use super::dsp::*;
use super::outdoors::{draw, Air, STILL};
use super::synth::place;
use std::f32::consts::TAU;

/// Levels with each at 1.
const VOICES: f32 = 0.045;
const MUSIC: f32 = 0.09;

pub struct Street {
    voices: f32,
    talkers: [Talker; 6],
    band: Band,
}

impl Street {
    pub fn new() -> Self {
        Self {
            voices: 0.0,
            talkers: [-0.9, 0.7, 0.2, -0.5, 1.0, -0.2].map(Talker::new),
            band: Band::new(),
        }
    }

    /// Called once per block.
    pub fn retune(&mut self, air: &Air) {
        let k = pole(0.6 / BLOCK as f32);
        ease(&mut self.voices, air.voices, k);
        let band = &mut self.band;
        // One tune dies away before the next door's begins.
        let same = air.tune == band.tune;
        ease(&mut band.level, if same { air.music } else { 0.0 }, k);
        if !same && band.level < STILL {
            band.start(air.tune);
        }
        band.at = place(air.door);
    }

    pub fn next(&mut self) -> [f32; 2] {
        let mut out = [0.0; 2];
        let mut add = |x: f32, at: [f32; 2]| {
            out[0] += x * at[0];
            out[1] += x * at[1];
        };
        if self.voices > STILL {
            let loud = VOICES * self.voices.sqrt();
            for talker in &mut self.talkers {
                add(loud * talker.next(), talker.at);
            }
        }
        if self.band.level > STILL {
            add(MUSIC * self.band.next() * self.band.level, self.band.at);
        }
        out
    }
}

/// The two lowest rings of the throat for some vowels, Hz.
const VOWELS: [[f32; 2]; 6] = [
    [300.0, 2200.0],
    [410.0, 1900.0],
    [560.0, 1700.0],
    [720.0, 1150.0],
    [470.0, 900.0],
    [320.0, 800.0],
];

/// Someone talking further along the walk: the tune of speech, a syllable at
/// a time, and no words.
struct Talker {
    dice: Noise,
    /// The voice's own pitch, Hz, and where it is now and heads.
    own: f32,
    hz: f32,
    toward: f32,
    phase: f32,
    /// Syllables left of the sentence, and seconds of this one.
    syllables: u32,
    left: f32,
    level: f32,
    loud: f32,
    rings: [Svf; 2],
    at: [f32; 2],
}

impl Talker {
    /// Heard from `pan`, which also gives them their voice.
    fn new(pan: f32) -> Self {
        let own = 155.0 + 60.0 * pan;
        Self {
            dice: Noise::new(401 + (own * 9.0) as u32),
            own,
            hz: own,
            toward: own,
            phase: 0.0,
            syllables: 0,
            left: 1.0 + pan,
            level: 0.0,
            loud: 0.0,
            rings: [Svf::new(500.0, 4.0), Svf::new(1500.0, 7.0)],
            at: place(pan),
        }
    }

    fn next(&mut self) -> f32 {
        self.left -= DT;
        if self.left <= 0.0 {
            let d = &mut self.dice;
            if self.syllables == 0 {
                // Someone else's turn.
                self.syllables = draw(d, [4.0, 18.0]) as u32;
                self.left = draw(d, [0.4, 5.0]);
                self.loud = 0.0;
            } else {
                self.syllables -= 1;
                self.left = draw(d, [0.11, 0.28]);
                self.loud = draw(d, [0.15, 1.0]);
                // It falls toward the end, with an accent now and then.
                let falls = 0.9 + 0.02 * self.syllables.min(10) as f32;
                self.toward = self.own * falls * (1.0 + 0.16 * d.next());
                let vowel = VOWELS[draw(d, [0.0, 5.99]) as usize];
                for (ring, (hz, q)) in self.rings.iter_mut().zip(vowel.into_iter().zip([4.0, 7.0]))
                {
                    ring.tune(hz * (0.85 + self.own / 800.0), q);
                }
            }
        }
        ease(&mut self.level, self.loud, pole(0.025));
        if self.level < STILL {
            return 0.0;
        }
        ease(&mut self.hz, self.toward, pole(0.05));
        self.phase = (self.phase + self.hz * DT).fract();
        let breath = 1.0 - 2.0 * self.phase + 0.2 * self.dice.next();
        let [low, high] = &mut self.rings;
        (low.band(breath) + 0.4 * high.band(breath)) * self.level
    }
}

/// A band heard through a wall: the drum, the bass, and little else. Its
/// line is drawn again every few bars and the whole tune every few minutes.
struct Band {
    dice: Noise,
    tune: u32,
    /// How far it is up, so one tune is gone before another starts.
    level: f32,
    /// Eighths a second, how far into this one and how many gone.
    tempo: f32,
    beat: f32,
    eighth: u32,
    /// The key, Hz, the bars' roots and the line over them, semitones.
    key: f32,
    roots: [f32; 4],
    line: [Option<f32>; 8],
    bass: f32,
    phase: f32,
    pluck: f32,
    loud: f32,
    drum: f32,
    wall: Svf,
    at: [f32; 2],
}

const SCALE: [f32; 5] = [0.0, 3.0, 5.0, 7.0, 10.0];
/// Eighths in a tune, about three minutes.
const TUNE: u32 = 64 * 8;

impl Band {
    fn new() -> Self {
        Self {
            dice: Noise::new(601),
            tune: 0,
            level: 0.0,
            tempo: 4.0,
            beat: 0.0,
            eighth: 0,
            key: 50.0,
            roots: [0.0; 4],
            line: [None; 8],
            bass: 50.0,
            phase: 0.0,
            pluck: 0.0,
            loud: 0.0,
            drum: 0.0,
            wall: Svf::new(260.0, 0.8),
            at: [1.0; 2],
        }
    }

    fn start(&mut self, tune: u32) {
        self.tune = tune;
        let d = &mut self.dice;
        self.tempo = draw(d, [92.0, 124.0]) / 30.0;
        self.key = 41.2 * 2f32.powf(draw(d, [0.0, 9.0]).floor() / 12.0);
        self.eighth = 0;
        self.beat = 0.0;
    }

    fn eighth(&mut self) {
        let d = &mut self.dice;
        if self.eighth.is_multiple_of(32) {
            self.roots = [0.0, 0.0, 0.0, 0.0].map(|_| SCALE[draw(d, [0.0, 3.99]) as usize]);
            self.roots[0] = 0.0;
            self.line = [None; 8].map(|_: Option<f32>| {
                (d.next() > -0.2).then(|| SCALE[draw(d, [0.0, 4.99]) as usize])
            });
            self.line[0] = Some(0.0);
        }
        let root = self.roots[(self.eighth / 8 % 4) as usize];
        if let Some(note) = self.line[(self.eighth % 8) as usize] {
            self.bass = self.key * 2f32.powf((root + note) / 12.0);
            self.pluck = 1.0;
        }
        if self.eighth.is_multiple_of(2) {
            self.drum = 1.0;
        }
        self.eighth += 1;
    }

    fn next(&mut self) -> f32 {
        self.beat += self.tempo * DT;
        if self.beat >= 1.0 {
            self.beat -= 1.0;
            if self.eighth == TUNE {
                self.start(self.tune);
                // A breath before the next.
                self.beat = -4.0 * self.tempo;
            } else {
                self.eighth();
            }
        }
        self.pluck *= 1.0 - DT / 0.22;
        self.drum *= 1.0 - DT / 0.07;
        self.phase = (self.phase + self.bass * DT).fract();
        // A finger takes a moment to pull the string.
        ease(&mut self.loud, self.pluck, pole(0.008));
        let bass = soft(2.0 * (TAU * self.phase).sin()) * self.loud;
        // The skin's pitch falls as it rings down.
        let hit = self.drum * self.drum;
        let drum = (TAU * (self.beat.max(0.0) / self.tempo) * (52.0 + 30.0 * hit)).sin();
        let on = if self.eighth % 2 == 1 { self.drum } else { 0.0 };
        self.wall.low(0.8 * bass + drum * on)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_band_does_not_go_round() {
        let air = Air {
            music: 1.0,
            tune: 9,
            ..Air::default()
        };
        // Its lines, each four bars long, in a minute.
        let (mut street, mut lines) = (Street::new(), Vec::new());
        for i in 0..(60.0 * RATE) as u32 {
            if i.is_multiple_of(BLOCK) {
                street.retune(&air);
                let line = street.band.line;
                if lines.last() != Some(&line) {
                    lines.push(line);
                }
            }
            street.next();
        }
        assert!(lines.len() >= 5, "{} lines in a minute", lines.len());
    }
}
