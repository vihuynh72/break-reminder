//! Everything the player hears, one sample at a time: the engine, tires,
//! road and wind, horns and knocks, mixed in stereo for the driver's seat or
//! the chase view.

use super::dsp::*;
use super::engine::{Drive, Engine};
use std::f32::consts::{FRAC_PI_4, SQRT_2, TAU};

/// The engine speed is carried forward along its last rate of change for
/// at most this long while waiting for the next frame, s.
const AHEAD: f32 = 0.05;
const KNOCKS: usize = 6;
/// How far toward one ear a sound at the side is put: 1 would be all of it.
const WIDTH: f32 = 0.8;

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
    /// Where the engine bay and the tailpipes are, from -1 at the left ear
    /// to 1 at the right.
    pub pan: [f32; 2],
    /// The volume setting, 0 while the game is out of sight.
    pub gain: f32,
}

/// One-off sounds, each from -1 at the left ear to 1 at the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    /// The gear lever clicking into a gate, 0 to 1.
    Shift(f32),
    /// The clutch taking up the drive after a shift, 0 to 1.
    Clunk(f32),
    /// A hit, 0 to 1.
    Hit { strength: f32, pan: f32 },
    /// Another car's horn for `seconds` at `gain`.
    Horn { seconds: f32, gain: f32, pan: f32 },
}

/// Left and right gains for a sound at `pan`, 1 each in the middle.
pub fn place(pan: f32) -> [f32; 2] {
    let a = (pan.clamp(-1.0, 1.0) * WIDTH + 1.0) * FRAC_PI_4;
    [a.cos() * SQRT_2, a.sin() * SQRT_2]
}

/// Sums a sound into a stereo pair at the gains `at`.
fn add(to: &mut [f32; 2], x: f32, at: [f32; 2]) {
    to[0] += x * at[0];
    to[1] += x * at[1];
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
    /// Smoothed pans of the engine bay and tailpipes, and their gains.
    pan: [f32; 2],
    at: [[f32; 2]; 2],
    engine: Engine,
    /// Road roar and tread hiss from the tires, and wind, each heard a
    /// little differently at either ear, with their levels for this block.
    noise: [Noise; 2],
    roar: [Svf; 2],
    tread: [Svf; 2],
    wind: [Svf; 2],
    gust: Wander,
    levels: [f32; 3],
    tires: Tires,
    horns: Horns,
    knocks: [Knock; KNOCKS],
    /// The knocks' clicks ring through one filter inside the car and one
    /// outside, for each ear.
    clicks: [[Svf; 2]; 2],
    bay: Svf,
    body: [Svf; 2],
    cabin: [Svf; 2],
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
            pan: [0.0; 2],
            at: [[1.0; 2]; 2],
            engine: Engine::new(),
            noise: [Noise::new(77), Noise::new(79)],
            roar: [Svf::new(160.0, 0.6); 2],
            tread: [Svf::new(1100.0, 0.8); 2],
            wind: [Svf::new(400.0, 0.5); 2],
            gust: Wander::new(3, 0.6, BLOCK_DT),
            levels: [0.0; 3],
            tires: Tires::new(),
            horns: Horns::new(),
            knocks: Default::default(),
            clicks: [[Svf::new(1600.0, 0.9); 2], [Svf::new(900.0, 0.9); 2]],
            bay: Svf::new(2800.0, 0.7),
            body: [Svf::new(1000.0, 0.6); 2],
            cabin: [Svf::new(70.0, 1.0); 2],
        }
    }

    pub fn set(&mut self, frame: Frame) {
        self.frame = frame;
        self.since = 0.0;
    }

    pub fn cue(&mut self, cue: Cue) {
        let knock = |f0, f1, tau, amp, click, pan, inside| Knock {
            t: 0.0,
            f0,
            f1,
            tau,
            amp,
            click,
            at: place(pan),
            inside,
            phase: 0.0,
        };
        let new = match cue {
            Cue::Shift(s) => knock(140.0, 90.0, 0.03, 0.10 * s, 0.25 * s, 0.0, true),
            Cue::Clunk(s) => knock(70.0, 48.0, 0.07, 0.22 * s, 0.03 * s, 0.0, true),
            Cue::Hit { strength: s, pan } => {
                knock(95.0, 38.0, 0.16 + 0.1 * s, 0.7 * s, 0.3 * s, pan, false)
            }
            Cue::Horn { seconds, gain, pan } => {
                self.horns.other = (seconds, gain, place(pan));
                return;
            }
        };
        // The quietest voice makes way.
        let slot = (0..KNOCKS)
            .min_by(|&a, &b| self.knocks[a].level().total_cmp(&self.knocks[b].level()))
            .unwrap();
        self.knocks[slot] = new;
    }

    pub fn next(&mut self) -> [f32; 2] {
        let f = self.frame;
        // Out of sight and faded out: nothing to work out.
        if f.gain == 0.0 && self.gain < 1e-6 {
            self.gain = 0.0;
            return [0.0; 2];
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
        let (horn, other, other_at) = self.horns.next(self.horn);
        let [bay, pipes] = self.at;
        // What the body muffles from the seat, what comes in through the
        // floor and firewall, and the chase view's mix.
        let (mut out, mut inside, mut chase) = ([0.0; 2], [0.0; 2], [0.0; 2]);
        for ear in 0..2 {
            let n = self.noise[ear].next();
            let roar = self.roar[ear].low(n) * roar;
            let tread = self.tread[ear].band(n) * tread;
            let wind = self.wind[ear].band(self.noise[ear].next()) * wind;
            out[ear] += 0.6 * tread + 0.4 * wind;
            inside[ear] += roar;
            chase[ear] += 0.5 * roar + tread + 0.7 * wind;
        }
        add(&mut out, 0.5 * engine.exhaust, pipes);
        add(&mut chase, engine.exhaust, pipes);
        add(
            &mut inside,
            0.7 * self.bay.low(engine.intake) + 0.5 * engine.turbo,
            bay,
        );
        add(&mut chase, 0.45 * engine.intake + 0.8 * engine.turbo, bay);
        add(&mut out, 0.55 * squeal, [1.0; 2]);
        add(&mut chase, squeal, [1.0; 2]);
        add(&mut out, 0.45 * horn, bay);
        add(&mut chase, horn, bay);
        add(&mut out, 0.45 * other, other_at);
        add(&mut chase, other, other_at);
        let mut clicks = [[0.0; 2]; 2];
        for knock in &mut self.knocks {
            let (thump, crack) = knock.next(&mut self.noise[0]);
            let (bus, seat, gain) = if knock.inside {
                (&mut inside, 1.0, 0.3)
            } else {
                (&mut out, 0.5, 1.0)
            };
            add(bus, seat * thump, knock.at);
            add(&mut chase, gain * thump, knock.at);
            let click = &mut clicks[usize::from(!knock.inside)];
            add(click, crack, knock.at);
        }
        let mut mix = [0.0; 2];
        for ear in 0..2 {
            let inner = self.clicks[0][ear].band(clicks[0][ear]);
            let outer = self.clicks[1][ear].band(clicks[1][ear]);
            let seat = self.body[ear].low(out[ear] + 0.5 * outer) + inside[ear] + inner;
            let seat = self.cabin[ear].peak(seat, 1.8);
            let chase = chase[ear] + outer + 0.3 * inner;
            mix[ear] = soft((seat + (chase - seat) * self.view) * self.gain);
        }
        mix
    }

    fn retune(&mut self, d: &Drive) {
        self.engine.retune(d);
        self.tires.retune(self.squeal);
        for i in 0..2 {
            ease(
                &mut self.pan[i],
                self.frame.pan[i],
                pole(0.05 / BLOCK as f32),
            );
            self.at[i] = place(self.pan[i]);
        }
        let v = self.speed / 30.0;
        for ear in 0..2 {
            self.roar[ear].tune(90.0 + 3.0 * self.speed, 0.6);
            self.wind[ear].tune(200.0 + 12.0 * self.speed, 0.5);
        }
        let grounded = self.frame.grounded;
        let gust = 1.0 + 0.35 * self.gust.next();
        self.levels = [
            0.6 * v * v.sqrt().sqrt() * grounded,
            0.03 * v * v.sqrt() * grounded,
            0.25 * (self.speed / 35.0).powi(2) * gust,
        ];
    }
}

/// Rubber squealing as it slides: noise ringing three of the tire's own
/// modes, unrelated in pitch, which climb with the slip and wander as the
/// tread sticks and lets go, over a broad scrub on a heavy slide.
struct Tires {
    hz: f32,
    level: f32,
    scrub_level: f32,
    modes: [Svf; 3],
    scrub: Svf,
    drift: [Wander; 2],
    chatter: Wander,
    noise: Noise,
}

/// The modes' pitches against the lowest, and how much each sings.
const MODES: [(f32, f32, f32); 3] = [(1.0, 30.0, 1.0), (1.52, 25.0, 0.55), (2.27, 20.0, 0.3)];

impl Tires {
    fn new() -> Self {
        Self {
            hz: 800.0,
            level: 0.0,
            scrub_level: 0.0,
            modes: MODES.map(|(ratio, q, _)| Svf::new(800.0 * ratio, q)),
            scrub: Svf::new(900.0, 0.7),
            drift: [
                Wander::new(41, 3.0, BLOCK_DT),
                Wander::new(43, 12.0, BLOCK_DT),
            ],
            chatter: Wander::new(47, 17.0, DT),
            noise: Noise::new(53),
        }
    }

    fn retune(&mut self, squeal: f32) {
        let squeal = squeal.max(0.0);
        let drift = 1.0 + 0.06 * self.drift[0].next() + 0.015 * self.drift[1].next();
        self.hz = (600.0 + 450.0 * squeal.min(1.3)) * drift;
        for (mode, (ratio, q, _)) in self.modes.iter_mut().zip(MODES) {
            mode.tune(self.hz * ratio, q);
        }
        self.level = squeal * squeal.sqrt() * 5.0;
        self.scrub_level = 0.15 * (squeal - 0.6).max(0.0);
    }

    fn next(&mut self, squeal: f32) -> f32 {
        if squeal < 1e-4 {
            return 0.0;
        }
        let n = self.noise.next();
        let sing: f32 = self
            .modes
            .iter_mut()
            .zip(MODES)
            .map(|(mode, (_, _, gain))| gain * mode.band(n))
            .sum();
        let chatter = 0.65 + 0.35 * self.chatter.next();
        (sing * self.level + self.scrub.band(n) * self.scrub_level) * chatter
    }
}

/// The player's horn, two notes a third apart, and another car's.
struct Horns {
    mine: [f32; 2],
    theirs: [f32; 2],
    /// Seconds left, gain and place of another car's horn, and its envelope.
    other: (f32, f32, [f32; 2]),
    level: f32,
    tone: Svf,
}

impl Horns {
    fn new() -> Self {
        Self {
            mine: [0.0; 2],
            theirs: [0.0; 2],
            other: (0.0, 0.0, [1.0; 2]),
            level: 0.0,
            tone: Svf::new(2500.0, 0.7),
        }
    }

    fn next(&mut self, on: f32) -> (f32, f32, [f32; 2]) {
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
        (mine, theirs, self.other.2)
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
    /// Left and right gains.
    at: [f32; 2],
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

    /// The left and right ears over `seconds`.
    fn run(synth: &mut Synth, frame: Frame, seconds: f32) -> [Vec<f32>; 2] {
        synth.set(frame);
        let mut out = [Vec::new(), Vec::new()];
        for _ in 0..(seconds * RATE) as usize {
            let [l, r] = synth.next();
            out[0].push(l);
            out[1].push(r);
        }
        out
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
        assert!(run(&mut synth, hidden, 0.5)
            .iter()
            .flatten()
            .all(|x| *x == 0.0));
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
        synth.cue(Cue::Hit {
            strength: 1.0,
            pan: -1.0,
        });
        let loud = run(&mut synth, everything, 2.0);
        assert!(loud
            .iter()
            .flatten()
            .all(|x| x.is_finite() && x.abs() <= 1.0));
        assert!(rms(&loud[0][RATE as usize..]) > 0.05);
    }

    #[test]
    fn answers_the_throttle_within_a_frame() {
        let mut synth = Synth::new(6800.0);
        let closed = rms(&run(&mut synth, cruising(), 1.0)[0][24_000..]);
        let open = Frame {
            throttle: 1.0,
            ..cruising()
        };
        let [after, _] = run(&mut synth, open, 1.0);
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
            let [after, _] = run(&mut synth, lifted, 0.3);
            rms(&after.iter().map(|x| high.high(*x)).collect::<Vec<_>>())
        };
        let (vented, without) = (hiss(1.0), hiss(0.0));
        assert!(vented > 3.0 * without, "{vented} {without}");
    }

    #[test]
    fn places_sounds_by_side() {
        // The engine bay to the right, a horn to the left.
        let mut synth = Synth::new(6800.0);
        let right = Frame {
            pan: [1.0, 1.0],
            chase: true,
            ..cruising()
        };
        let [l, r] = run(&mut synth, right, 1.0);
        assert!(rms(&r[24_000..]) > 2.0 * rms(&l[24_000..]));
        let [l, r] = place(-1.0);
        assert!(l > 4.0 * r && (place(0.0)[0] - 1.0).abs() < 1e-6);
    }
}
