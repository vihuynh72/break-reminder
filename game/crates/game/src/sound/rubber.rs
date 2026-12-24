//! The tires at work, a voice for each axle, so that one hears a push from a
//! slide. A corner held on the key keeps the front ones close to their best
//! grip, so up to there they only scrub, quietly and rising; past it they
//! squeal, the rear ones sooner; and far past it, or locked, the note breaks
//! into a rough roar that falls.
//!
//! As recordings have it, a tire sings one note with a strong octave over
//! it, and never holds either still: they waver by most of a semitone some
//! fourteen times a second, and swell by four decibels nearly as often.

use super::dsp::*;
use super::synth::place;
use std::f32::consts::TAU;

/// How hard one axle's tires work.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Axle {
    /// Slip, as a share of the slip that grips best.
    pub slip: f32,
    /// How fast the rubber slides over the road, m/s.
    pub slide: f32,
    /// The weight it carries on pavement and on grass, against what its tires
    /// are made for.
    pub load: f32,
    pub grass: f32,
    /// Where that weight is, from -1 on its left wheel to 1 on its right.
    pub side: f32,
    /// How far its wheels are from rolling, 0 to 1 for locked.
    pub locked: f32,
}

impl Axle {
    /// A share `s` of the way from this to `b`.
    pub fn lerp(&self, b: &Axle, s: f32) -> Axle {
        let m = |x: f32, y: f32| x + (y - x) * s;
        Axle {
            slip: m(self.slip, b.slip),
            slide: m(self.slide, b.slide),
            load: m(self.load, b.load),
            grass: m(self.grass, b.grass),
            side: m(self.side, b.side),
            locked: m(self.locked, b.locked),
        }
    }
}

/// Levels: of an axle's squeal in a full slide, of the air round that note
/// and the hint of it at the best grip, of the scrub for each m/s it slides,
/// of the roar of a broken note at `DRAGGED` m/s, and of grass.
const SQUEAL: f32 = 1.1;
const BREATH: f32 = 6.0;
const HINT: f32 = 0.5;
const SCRUB: f32 = 0.7;
const ROUGH: f32 = 7.0;
const DRAGGED: f32 = 9.0;
const SCATTER: f32 = 1.2;

/// One axle's voice.
pub struct Rubber {
    /// The note it sings, Hz, and the slip it begins at, as a share of the
    /// one that grips best.
    note: f32,
    sings: f32,
    /// How far to the side it is heard.
    wide: f32,
    axle: Axle,
    /// Its left and right gains.
    pub at: [f32; 2],
    hz: f32,
    phase: f32,
    /// Levels of the note, its octave and the fifth over that, the air round
    /// the note, the scrub, the roar and the grass for this block.
    note_level: [f32; 3],
    breath_level: f32,
    noise_level: [f32; 3],
    /// How much the note stutters.
    shake: f32,
    waver: [Wander; 2],
    swell: [Wander; 3],
    chatter: Wander,
    noise: Noise,
    breath: Svf,
    scrub: Svf,
    rough: Svf,
    scatter: Svf,
}

impl Rubber {
    /// The front axle's voice and the rear one's. A corner held on the key takes
    /// the front tires to at most 1.08 of their best slip in any car and the
    /// rear ones to 0.84, so neither sings there; the rear past its best is
    /// what the driver has to hear first.
    pub fn pair() -> [Self; 2] {
        [
            Self::new(980.0, 1.1, 0.35, 41),
            Self::new(720.0, 1.0, 0.7, 53),
        ]
    }

    fn new(note: f32, sings: f32, wide: f32, seed: u32) -> Self {
        Self {
            note,
            sings,
            wide,
            axle: Axle::default(),
            at: [1.0; 2],
            hz: note,
            phase: 0.0,
            note_level: [0.0; 3],
            breath_level: 0.0,
            noise_level: [0.0; 3],
            shake: 0.0,
            waver: [
                Wander::new(seed, 4.0, BLOCK_DT),
                Wander::new(seed + 2, 45.0, BLOCK_DT),
            ],
            swell: [8, 10, 12].map(|k| Wander::new(seed + k, 38.0, BLOCK_DT)),
            chatter: Wander::new(seed + 4, 38.0, DT),
            noise: Noise::new(seed + 6),
            breath: Svf::new(note, 9.0),
            scrub: Svf::new(520.0, 0.7),
            rough: Svf::new(400.0, 0.9),
            scatter: Svf::new(1100.0, 0.5),
        }
    }

    /// Called once per block with how hard the axle works.
    pub fn retune(&mut self, now: &Axle) {
        // A note takes a moment to build up, and longer to die away.
        let toward = |x: &mut f32, target: f32| {
            let time = if target > *x { 0.035 } else { 0.07 };
            ease(x, target, pole(time / BLOCK as f32));
        };
        let a = &mut self.axle;
        toward(&mut a.slip, now.slip);
        toward(&mut a.slide, now.slide);
        toward(&mut a.load, now.load);
        toward(&mut a.grass, now.grass);
        toward(&mut a.side, now.side);
        toward(&mut a.locked, now.locked);
        self.at = place(self.wide * a.side);

        let s = a.slip;
        // Rubber that hardly moves is silent, whatever share of its grip is used.
        let works = smoothstep(0.15, 1.2, a.slide) * a.load.min(1.5);
        let broken = (0.6 * smoothstep(1.6, 2.8, s)).max(a.locked);
        let note = SQUEAL * smoothstep(self.sings, self.sings + 0.35, s);
        let note = note * (1.0 - 0.75 * broken) * works;
        self.note_level = [note, 0.6 * note, 0.2 * note];
        for (level, swell) in self.note_level.iter_mut().zip(&mut self.swell) {
            *level *= (1.0 + 1.2 * swell.next()).max(0.1);
        }
        let hint = HINT * smoothstep(0.7, 1.1, s) * (1.0 - broken) * works;
        self.breath_level = BREATH * note + hint;
        self.noise_level = [
            SCRUB * smoothstep(0.45, 1.05, s) * a.slide.min(4.0) * works,
            // The faster it is dragged the louder it roars.
            ROUGH * broken * works * (a.slide / DRAGGED).min(1.2),
            SCATTER * smoothstep(0.5, 6.0, a.slide) * a.grass,
        ];
        self.shake = 0.3 * smoothstep(1.1, 1.5, s) + 0.6 * broken;

        // It climbs to the best grip and sinks far beyond it.
        let climb = 0.72 + 0.28 * smoothstep(0.5, 1.05, s);
        let sink = 1.0 - 0.12 * smoothstep(1.2, 2.0, s) - 0.3 * broken;
        let waver = 0.02 * self.waver[0].next() + 0.1 * self.waver[1].next();
        self.hz = self.note * climb * sink * (1.0 + waver);
        self.breath.tune(self.hz, 9.0);
        self.scrub.tune(430.0 + 18.0 * a.slide.min(20.0), 0.7);
        self.rough.tune(170.0 + 26.0 * a.slide.min(22.0), 0.9);
    }

    pub fn next(&mut self) -> f32 {
        let [scrub, rough, scatter] = self.noise_level;
        if scrub + rough + scatter < 1e-5 && self.note_level[0] < 1e-5 {
            return 0.0;
        }
        let n = self.noise.next();
        let chatter = 0.5 + 0.5 * self.chatter.next();
        self.phase = (self.phase + self.hz * DT).fract();
        let (sin, cos) = (TAU * self.phase).sin_cos();
        let [one, two, three] = self.note_level;
        let sings = one * sin + two * 2.0 * sin * cos + three * sin * (3.0 - 4.0 * sin * sin);
        let sings = sings + self.breath_level * self.breath.band(n);
        let grinds =
            scrub * self.scrub.band(n) + rough * self.rough.band(n) * (0.3 + 1.4 * chatter);
        (sings * (1.0 - self.shake * chatter) + grinds) + scatter * self.scatter.band(n) * chatter
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How loud the front or the rear axle is at 20 m/s with a slip, a share
    /// of the best, and the share of its power that is under 500 Hz.
    fn heard(which: usize, slip: f32, change: impl Fn(&mut Axle)) -> (f32, f32) {
        let mut axle = Axle {
            slip,
            slide: 20.0 * (0.12 * slip).atan().sin(),
            load: 1.0,
            ..Axle::default()
        };
        change(&mut axle);
        let tires = &mut Rubber::pair()[which];
        let sound: Vec<f32> = (0..2 * RATE as u32)
            .map(|i| {
                if i.is_multiple_of(BLOCK) {
                    tires.retune(&axle);
                }
                tires.next()
            })
            .collect();
        let sound = &sound[RATE as usize..];
        let power = |x: &[f32]| x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32;
        let mut low = Svf::new(500.0, 0.7);
        let under: Vec<f32> = sound.iter().map(|x| low.low(*x)).collect();
        let all = power(sound).max(1e-12);
        (10.0 * all.log10(), power(&under) / all)
    }

    #[test]
    fn tires_scrub_up_to_their_grip_and_sing_past_it() {
        let front = |slip| heard(0, slip, |_| {}).0;
        let slides = front(1.5);
        // Silent while they roll easily, then a scrub that rises to the best
        // grip and stays far under a slide.
        let scrubs = [0.4, 0.6, 0.75, 0.9, 1.05].map(front);
        assert!(scrubs.windows(2).all(|w| w[1] > w[0] + 1.5), "{scrubs:?}");
        assert!(scrubs[0] < slides - 60.0, "{scrubs:?} {slides}");
        assert!(
            (-20.0..-9.0).contains(&(scrubs[4] - slides)),
            "{scrubs:?} {slides}"
        );
        // The rear ones sing sooner.
        let rear = |slip| heard(1, slip, |_| {}).0;
        assert!(front(1.3) > slides - 6.0, "{}", front(1.3) - slides);
        assert!(rear(1.2) > front(1.2) + 3.0, "{} {}", rear(1.2), front(1.2));
        // Locked, the note breaks and falls; on grass there is none.
        let (sings, breaks) = (heard(0, 1.5, |_| {}).1, heard(0, 3.0, |a| a.locked = 1.0).1);
        assert!(breaks > 2.0 * sings, "{sings} {breaks}");
        let grass = heard(0, 1.5, |a| (a.load, a.grass) = (0.0, 1.0)).0;
        assert!((-60.0..slides - 10.0).contains(&grass), "{grass} {slides}");
    }
}
