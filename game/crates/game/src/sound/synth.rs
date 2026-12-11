//! Everything the player hears, one sample at a time: the engine, tires,
//! road and wind, horns and knocks, mixed for the driver's seat or the
//! chase view.

use super::dsp::*;
use super::engine::{Drive, Engine};
use std::f32::consts::TAU;

/// The engine speed is carried forward along its last rate of change for
/// at most this long while waiting for the next frame, s.
const AHEAD: f32 = 0.05;
const KNOCKS: usize = 6;

/// What the game tells the synthesizer each frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    /// Engine speed, rpm, and how fast it is changing, rpm/s.
    pub rpm: f32,
    pub rpm_rate: f32,
    /// The throttle the engine gets, 0 to 1.
    pub throttle: f32,
    /// Boost as a share of full boost.
    pub boost: f32,
    /// m/s
    pub speed: f32,
    /// Tire squeal, 0 for none and about 1 for a hard slide.
    pub squeal: f32,
    /// Share of the wheels on the ground.
    pub grounded: f32,
    pub horn: bool,
    pub chase: bool,
    /// The volume setting, 0 while the game is out of sight.
    pub gain: f32,
}

/// One-off sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    /// The gear lever clicking into a gate, 0 to 1.
    Shift(f32),
    /// The clutch taking up the drive after a shift, 0 to 1.
    Clunk(f32),
    /// A hit, 0 to 1.
    Hit(f32),
    /// Another car's horn for `seconds` at `gain`.
    Horn { seconds: f32, gain: f32 },
}

pub struct Synth {
    redline: f32,
    frame: Frame,
    /// Seconds since the last frame arrived.
    since: f32,
    count: u32,
    limiting: bool,
    rpm: f32,
    throttle: f32,
    boost: f32,
    speed: f32,
    squeal: f32,
    horn: f32,
    view: f32,
    gain: f32,
    engine: Engine,
    noise: Noise,
    tires: Tires,
    /// Road roar and tread hiss from the tires, and wind, with their
    /// levels for this block.
    roar: Svf,
    tread: Svf,
    wind: Svf,
    gust: Wander,
    levels: [f32; 3],
    horns: Horns,
    knocks: [Knock; KNOCKS],
    clicks: [Svf; 2],
    body: Svf,
    bay: Svf,
    cabin: Svf,
}

impl Synth {
    pub fn new(redline: f32) -> Self {
        Self {
            redline,
            frame: Frame::default(),
            since: 0.0,
            count: 0,
            limiting: false,
            rpm: 0.0,
            throttle: 0.0,
            boost: 0.0,
            speed: 0.0,
            squeal: 0.0,
            horn: 0.0,
            view: 0.0,
            gain: 0.0,
            engine: Engine::new(),
            noise: Noise::new(77),
            tires: Tires::new(),
            roar: Svf::new(160.0, 0.6),
            tread: Svf::new(1100.0, 0.8),
            wind: Svf::new(400.0, 0.5),
            gust: Wander::new(3, 0.6, BLOCK_DT),
            levels: [0.0; 3],
            horns: Horns::new(),
            knocks: Default::default(),
            clicks: [Svf::new(1600.0, 0.9), Svf::new(900.0, 0.9)],
            body: Svf::new(1000.0, 0.6),
            bay: Svf::new(2800.0, 0.7),
            cabin: Svf::new(70.0, 1.0),
        }
    }

    pub fn set(&mut self, frame: Frame) {
        self.frame = frame;
        self.since = 0.0;
    }

    pub fn cue(&mut self, cue: Cue) {
        let knock = |f0, f1, tau, amp, click, inside| Knock {
            t: 0.0,
            f0,
            f1,
            tau,
            amp,
            click,
            inside,
            phase: 0.0,
        };
        let new = match cue {
            Cue::Shift(s) => knock(140.0, 90.0, 0.03, 0.10 * s, 0.25 * s, true),
            Cue::Clunk(s) => knock(70.0, 48.0, 0.07, 0.22 * s, 0.03 * s, true),
            Cue::Hit(s) => knock(95.0, 38.0, 0.16 + 0.1 * s, 0.7 * s, 0.3 * s, false),
            Cue::Horn { seconds, gain } => {
                self.horns.other = (seconds, gain);
                return;
            }
        };
        // The quietest voice makes way.
        let slot = (0..KNOCKS)
            .min_by(|&a, &b| self.knocks[a].level().total_cmp(&self.knocks[b].level()))
            .unwrap();
        self.knocks[slot] = new;
    }

    pub fn next(&mut self) -> f32 {
        let f = self.frame;
        // Out of sight and faded out: nothing to work out.
        if f.gain == 0.0 && self.gain < 1e-6 {
            self.gain = 0.0;
            return 0.0;
        }
        self.since += DT;
        // Frames come too seldom to follow the limiter's own cuts, so it
        // takes over from the redline until the revs or the throttle drop.
        let floor = if self.limiting { 300.0 } else { 30.0 };
        self.limiting = f.rpm > self.redline - floor && f.throttle > 0.5;
        let rpm = if self.limiting {
            self.redline - 10.0
        } else {
            f.rpm + f.rpm_rate * self.since.min(AHEAD)
        };
        ease(&mut self.rpm, rpm.max(0.0), pole(0.015));
        let k = if f.throttle > self.throttle {
            pole(0.010)
        } else {
            pole(0.035)
        };
        ease(&mut self.throttle, f.throttle, k);
        ease(&mut self.boost, f.boost, pole(0.03));
        ease(&mut self.speed, f.speed, pole(0.08));
        ease(&mut self.view, f32::from(u8::from(f.chase)), pole(0.12));
        ease(&mut self.gain, f.gain, pole(0.03));
        let k = if f.squeal > self.squeal {
            pole(0.03)
        } else {
            pole(0.09)
        };
        ease(&mut self.squeal, f.squeal, k);
        ease(&mut self.horn, f32::from(u8::from(f.horn)), pole(0.008));
        let drive = Drive {
            rpm: self.rpm,
            throttle: self.throttle,
            boost: self.boost,
            limiting: self.limiting,
        };
        if self.count.is_multiple_of(BLOCK) {
            self.retune(&drive);
        }
        self.count = self.count.wrapping_add(1);

        let engine = self.engine.next(&drive);
        let squeal = self.tires.next(self.squeal);
        let [roar, tread, wind] = self.levels;
        let n = self.noise.next();
        let roar = self.roar.low(n) * roar;
        let tread = self.tread.band(n) * tread;
        let wind = self.wind.band(self.noise.next()) * wind;
        let (horn, other) = self.horns.next(self.horn);
        let (mut inner, mut outer) = ([0.0; 2], [0.0; 2]);
        for knock in &mut self.knocks {
            let (thump, crack) = knock.next(&mut self.noise);
            let bus = if knock.inside { &mut inner } else { &mut outer };
            bus[0] += thump;
            bus[1] += crack;
        }
        let inner = inner[0] + self.clicks[0].band(inner[1]);
        let outer = outer[0] + self.clicks[1].band(outer[1]);

        // Inside, the body muffles what comes from outside and booms low;
        // the engine bay and the road come through the floor and firewall.
        let outside = 0.5 * engine.exhaust
            + 0.55 * squeal
            + 0.45 * (horn + other)
            + 0.5 * outer
            + 0.4 * wind
            + 0.6 * tread;
        let seat = self.body.low(outside)
            + 0.7 * self.bay.low(engine.intake)
            + 0.5 * engine.turbo
            + roar
            + inner;
        let seat = self.cabin.peak(seat, 1.8);
        let chase = engine.exhaust
            + 0.45 * engine.intake
            + 0.8 * engine.turbo
            + squeal
            + 0.5 * roar
            + tread
            + 0.7 * wind
            + horn
            + other
            + outer
            + 0.3 * inner;
        let mix = seat + (chase - seat) * self.view;
        soft(mix * self.gain)
    }

    fn retune(&mut self, d: &Drive) {
        self.engine.retune(d);
        self.tires.retune(self.squeal);
        let v = self.speed / 30.0;
        self.roar.tune(90.0 + 3.0 * self.speed, 0.6);
        self.wind.tune(200.0 + 12.0 * self.speed, 0.5);
        let grounded = self.frame.grounded;
        let gust = 1.0 + 0.35 * self.gust.next();
        self.levels = [
            0.6 * v * v.sqrt().sqrt() * grounded,
            0.03 * v * v.sqrt() * grounded,
            0.25 * (self.speed / 35.0).powi(2) * gust,
        ];
    }
}

/// Rubber squealing as it slides: two wavering, unrelated tones from the
/// tread stuck and slipping, in a band of rough noise.
struct Tires {
    phases: [f32; 2],
    hz: f32,
    level: f32,
    wander: [Wander; 3],
    shake: Wander,
    noise: Noise,
    band: Svf,
}

impl Tires {
    fn new() -> Self {
        Self {
            phases: [0.0; 2],
            hz: 800.0,
            level: 0.0,
            wander: [
                Wander::new(41, 6.0, DT),
                Wander::new(43, 9.0, DT),
                Wander::new(45, 31.0, DT),
            ],
            shake: Wander::new(47, 13.0, DT),
            noise: Noise::new(53),
            band: Svf::new(800.0, 3.0),
        }
    }

    fn retune(&mut self, squeal: f32) {
        let squeal = squeal.max(0.0);
        self.hz = 650.0 + 400.0 * squeal.min(1.3);
        self.band.tune(self.hz * 1.1, 3.0);
        self.level = squeal * squeal.sqrt() * 0.45;
    }

    fn next(&mut self, squeal: f32) -> f32 {
        if squeal < 1e-4 {
            return 0.0;
        }
        let fast = 0.015 * self.wander[2].next();
        let mut tone = 0.0;
        for (i, ratio) in [1.0, 1.47].into_iter().enumerate() {
            let wobble = 0.07 * self.wander[i].next() + fast;
            let phase = &mut self.phases[i];
            *phase = (*phase + self.hz * ratio * (1.0 + wobble) * DT).fract();
            tone += soft(2.0 * (TAU * *phase).sin()) / (1.0 + i as f32);
        }
        let rough = 2.5 * self.band.band(self.noise.next());
        let shake = 0.6 + 0.4 * self.shake.next();
        (0.5 * tone + 0.5 * rough) * shake * self.level
    }
}

/// The player's horn, two notes a third apart, and another car's.
struct Horns {
    mine: [f32; 2],
    theirs: [f32; 2],
    /// Seconds left and gain of another car's horn, and its envelope.
    other: (f32, f32),
    level: f32,
    tone: Svf,
}

impl Horns {
    fn new() -> Self {
        Self {
            mine: [0.0; 2],
            theirs: [0.0; 2],
            other: (0.0, 0.0),
            level: 0.0,
            tone: Svf::new(2500.0, 0.7),
        }
    }

    fn next(&mut self, on: f32) -> (f32, f32) {
        let voice = |phases: &mut [f32; 2], hz: [f32; 2]| {
            phases[0] = (phases[0] + hz[0] * DT).fract();
            phases[1] = (phases[1] + hz[1] * DT).fract();
            soft(3.0 * (TAU * phases[0]).sin()) + soft(3.0 * (TAU * phases[1]).sin())
        };
        let mine = if on > 1e-4 {
            voice(&mut self.mine, [415.0, 498.0]) * on * 0.12
        } else {
            0.0
        };
        self.other.0 -= DT;
        let target = if self.other.0 > 0.0 {
            self.other.1
        } else {
            0.0
        };
        ease(&mut self.level, target, pole(0.01));
        let theirs = if self.level > 1e-4 {
            voice(&mut self.theirs, [370.0, 440.0]) * self.level * 0.12
        } else {
            0.0
        };
        let mine = self.tone.low(mine);
        (mine, theirs)
    }
}

/// A knock: a falling low tone with a click at its start.
#[derive(Clone, Copy, Default)]
struct Knock {
    t: f32,
    f0: f32,
    f1: f32,
    tau: f32,
    amp: f32,
    click: f32,
    phase: f32,
    /// Made inside the car, such as the gear lever, rather than outside.
    inside: bool,
}

impl Knock {
    fn level(&self) -> f32 {
        self.amp * (-self.t / self.tau.max(1e-3)).exp()
    }

    fn next(&mut self, noise: &mut Noise) -> (f32, f32) {
        if self.amp == 0.0 {
            return (0.0, 0.0);
        }
        self.t += DT;
        if self.t > 8.0 * self.tau {
            self.amp = 0.0;
        }
        let hz = self.f1 + (self.f0 - self.f1) * (-self.t / 0.04).exp();
        self.phase = (self.phase + hz * DT).fract();
        let attack = (self.t / 0.002).min(1.0);
        let thump = (TAU * self.phase).sin() * self.level() * attack;
        let click = noise.next() * self.click * (-self.t / 0.008).exp();
        (thump, click)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(synth: &mut Synth, frame: Frame, seconds: f32) -> Vec<f32> {
        synth.set(frame);
        (0..(seconds * RATE) as usize)
            .map(|_| synth.next())
            .collect()
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    fn cruising() -> Frame {
        Frame {
            rpm: 3000.0,
            speed: 20.0,
            grounded: 1.0,
            gain: 1.0,
            ..Frame::default()
        }
    }

    #[test]
    fn silent_while_hidden_and_bounded_flat_out() {
        let mut synth = Synth::new(6800.0);
        let hidden = Frame {
            gain: 0.0,
            ..cruising()
        };
        assert!(run(&mut synth, hidden, 0.5).iter().all(|x| *x == 0.0));
        let everything = Frame {
            rpm: 6800.0,
            throttle: 1.0,
            boost: 1.0,
            speed: 60.0,
            squeal: 1.5,
            horn: true,
            chase: true,
            ..cruising()
        };
        synth.cue(Cue::Hit(1.0));
        let loud = run(&mut synth, everything, 2.0);
        assert!(loud.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        assert!(rms(&loud[RATE as usize..]) > 0.05);
    }

    #[test]
    fn answers_the_throttle_within_a_frame() {
        let mut synth = Synth::new(6800.0);
        let closed = rms(&run(&mut synth, cruising(), 1.0)[24_000..]);
        let open = Frame {
            throttle: 1.0,
            ..cruising()
        };
        let after = run(&mut synth, open, 1.0);
        let steady = rms(&after[24_000..]);
        // Most of the way there in the first frame, all of it by the second.
        let frame = (RATE / 60.0) as usize;
        let first = rms(&after[..frame]);
        let second = rms(&after[frame..2 * frame]);
        assert!(steady > 2.0 * closed, "{closed} {steady}");
        assert!(
            first > 0.6 * steady && second > 0.85 * steady,
            "{first} {second} {steady}"
        );
    }

    #[test]
    fn lifting_on_boost_vents() {
        // The hiss of the valve, above the engine's own sound.
        let hiss = |boost: f32| {
            let mut synth = Synth::new(6800.0);
            let pulling = Frame {
                rpm: 5000.0,
                throttle: 1.0,
                boost,
                chase: true,
                ..cruising()
            };
            run(&mut synth, pulling, 1.0);
            let lifted = Frame {
                throttle: 0.0,
                ..pulling
            };
            let mut high = Svf::new(2500.0, 0.7);
            let after = run(&mut synth, lifted, 0.3);
            rms(&after.iter().map(|x| high.high(*x)).collect::<Vec<_>>())
        };
        let (vented, without) = (hiss(1.0), hiss(0.0));
        assert!(vented > 3.0 * without, "{vented} {without}");
    }
}
