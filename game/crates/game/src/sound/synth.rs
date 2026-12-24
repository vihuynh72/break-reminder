//! Everything the player hears, one sample at a time: the engine, tires,
//! road and wind, horns and knocks, mixed in stereo for the driver's seat or
//! the chase view.

use super::dsp::*;
use super::engine::{Drive, Engine, EngineVoice};
use super::jet::{Engines, Jet};
use super::knock::{Knock, Struck};
use super::outdoors::{Air, Outdoors};
use super::playhead::Playhead;
use super::rolling::{Bumps, Echo, Road, Rolling, Tires};
use super::traffic::{Passer, Wash, VOICES};
use crate::car::lights::FLASHES;
use std::f32::consts::{FRAC_PI_4, SQRT_2, TAU};

const KNOCKS: usize = 12;
/// One-off sounds waiting for their time.
const WAITING: usize = 32;
/// How far toward one ear a sound at the side is put: 1 would be all of it.
const WIDTH: f32 = 0.8;
/// Where things in the cabin are heard from the driver's seat on the left:
/// the signal relay under the dash, the stalk on the column, the hazard
/// button and the screen in the middle of the dash, and the handbrake
/// between the seats.
const RELAY: f32 = 0.1;
const STALK: f32 = -0.05;
const DASH: f32 = 0.3;
const HANDBRAKE: f32 = 0.35;
/// Where the wheels on the right are heard, and on the left the other way.
const WHEELS: f32 = 0.6;
/// The engine answers the throttle at once from these revs, rpm; below them
/// the intake is slower to fill the slower it turns.
const BREATHES: f32 = 2900.0;
/// Seconds after each pull on the handbrake that its ratchet clicks.
const PAWLS: [f32; 6] = [0.0, 0.045, 0.085, 0.12, 0.15, 0.175];
/// The chime's two notes, Hz, and the gap between them, s.
const CHIME: [f32; 2] = [880.0, 659.3];
const CHIME_GAP: f32 = 0.22;

/// The car after a step, as the engine and tires sound it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Car {
    pub rpm: f32,
    /// The throttle the engine gets, 0 to 1.
    pub throttle: f32,
    /// Boost as a share of full boost.
    pub boost: f32,
    /// m/s
    pub speed: f32,
    /// An upshift with the foot down is cutting the spark, 0 or 1.
    pub cut: f32,
    /// Tire squeal, 0 for none and about 1 for a hard slide.
    pub squeal: f32,
    /// Share of the wheels on the ground.
    pub grounded: f32,
    pub road: Road,
}

impl Car {
    /// A share `s` of the way from this to `b`.
    pub fn lerp(&self, b: &Car, s: f32) -> Car {
        let m = |x: f32, y: f32| x + (y - x) * s;
        Car {
            rpm: m(self.rpm, b.rpm),
            throttle: m(self.throttle, b.throttle),
            boost: m(self.boost, b.boost),
            speed: m(self.speed, b.speed),
            cut: m(self.cut, b.cut),
            squeal: m(self.squeal, b.squeal),
            grounded: m(self.grounded, b.grounded),
            road: self.road.lerp(&b.road, s),
        }
    }
}

/// What the game tells the synthesizer each frame, heard at once.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    pub horn: bool,
    pub chase: bool,
    /// Where the engine bay and the tailpipes are, from -1 at the left ear
    /// to 1 at the right.
    pub pan: [f32; 2],
    /// The other cars heard going by, and the rush of all the rest of the
    /// traffic and of a freeway some way off, at each ear.
    pub traffic: [Passer; VOICES],
    pub bed: [f32; 2],
    /// What else is around, and a plane coming in to land.
    pub air: Air,
    pub jet: Jet,
    /// The volume setting, 0 while the game is out of sight.
    pub gain: f32,
    /// Seconds since the turn signals or hazards came on, by the lamps' own
    /// clock; none while they are off.
    pub flasher: Option<f32>,
}

/// One-off sounds, each from -1 at the left ear to 1 at the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    /// The gear lever leaving its gate, 0 to 1.
    Shift(f32),
    /// The lever clicking into the new gate.
    Gate,
    /// The clutch taking up the drive, 0 to 1.
    Clunk(f32),
    /// The signal stalk clicking into a detent, or the hazard button.
    Switch {
        stalk: bool,
    },
    /// The handbrake pulled up, or let off.
    Handbrake(bool),
    /// The dashboard's soft two-note chime, 0 to 1.
    Chime(f32),
    /// One tooth of the handbrake's ratchet, and one note of the chime:
    /// parts the synthesizer times itself.
    Pawl(f32),
    Note {
        hz: f32,
        strength: f32,
    },
    /// Both axles in turn dropping over a joint of a bridge, 0 to 1, the rear
    /// one `gap` seconds later, and the one the synthesizer times itself.
    Joint {
        strength: f32,
        gap: f32,
    },
    Axle(f32),
    /// A tire striking a curb, 0 for a gentle roll to 1 for a hard strike.
    Curb {
        strength: f32,
        pan: f32,
    },
    /// A hit on `what`, 0 to 1.
    Hit {
        what: Struck,
        strength: f32,
        pan: f32,
    },
    /// Another car's horn for `seconds` at `gain`.
    Horn {
        seconds: f32,
        gain: f32,
        pan: f32,
    },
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
    /// The car's steps, played back evenly, and the car there now.
    playhead: Playhead,
    car: Car,
    /// One-off sounds and the time on the fixed clock each is heard.
    waiting: Vec<(f64, Cue)>,
    /// The turn signal relay: seconds since it started, and whether its
    /// lamps are lit.
    relay: Option<f32>,
    lit: bool,
    count: u32,
    limiting: bool,
    rpm: f32,
    throttle: f32,
    boost: f32,
    speed: f32,
    cut: f32,
    squeal: f32,
    horn: f32,
    view: f32,
    gain: f32,
    /// Smoothed pans of the engine bay and tailpipes, and their gains.
    pan: [f32; 2],
    at: [[f32; 2]; 2],
    engine: Engine,
    tires: Tires,
    bumps: Bumps,
    echo: Echo,
    squealer: Squeal,
    horns: Horns,
    knocks: [Knock; KNOCKS],
    washes: [Wash; VOICES],
    /// The traffic beyond those: its level at each ear.
    bed: [f32; 2],
    crowd: [Svf; 2],
    outdoors: Outdoors,
    jet: Engines,
    noise: Noise,
    bay: Svf,
    /// From the seat, other cars come in through the side windows.
    window: [Svf; 2],
    body: [Svf; 2],
    cabin: [Svf; 2],
}

impl Synth {
    pub fn new(redline: f32, voice: &'static EngineVoice) -> Self {
        Self {
            redline,
            frame: Frame::default(),
            playhead: Playhead::new(),
            car: Car::default(),
            waiting: Vec::with_capacity(WAITING),
            relay: None,
            lit: false,
            count: 0,
            limiting: false,
            rpm: 0.0,
            throttle: 0.0,
            boost: 0.0,
            speed: 0.0,
            cut: 0.0,
            squeal: 0.0,
            horn: 0.0,
            view: 0.0,
            gain: 0.0,
            pan: [0.0; 2],
            at: [[1.0; 2]; 2],
            engine: Engine::new(voice),
            tires: Tires::new(),
            bumps: Bumps::new(),
            echo: Echo::new(),
            squealer: Squeal::new(),
            horns: Horns::new(),
            knocks: Default::default(),
            washes: std::array::from_fn(|i| Wash::new(101 + i as u32)),
            bed: [0.0; 2],
            crowd: [Svf::new(420.0, 0.5); 2],
            outdoors: Outdoors::new(),
            jet: Engines::new(),
            noise: Noise::new(83),
            bay: Svf::new(1700.0, 0.7),
            window: [Svf::new(2500.0, 0.6); 2],
            body: [Svf::new(1000.0, 0.6); 2],
            cabin: [Svf::new(70.0, 1.0); 2],
        }
    }

    /// The engine speed being played, rpm.
    pub fn rpm(&self) -> f32 {
        self.rpm
    }

    /// Where the sound is on the fixed clock, s.
    pub fn clock(&self) -> f64 {
        self.playhead.clock()
    }

    pub fn set(&mut self, frame: Frame) {
        self.frame = frame;
        // The relay keeps its own time between frames, so its ticks stay
        // even, and follows the lamps' when the two drift apart.
        self.relay = match (frame.flasher, self.relay) {
            (Some(lamps), Some(own)) if (lamps - own).abs() < 0.05 => Some(own),
            (lamps, _) => lamps,
        };
    }

    /// The car after the step that ended at `t` on the fixed clock, s.
    pub fn step(&mut self, t: f64, car: Car) {
        self.playhead.push(t, car);
    }

    /// A one-off sound, heard when the playback reaches `t` on the fixed clock, s.
    pub fn cue(&mut self, t: f64, cue: Cue) {
        if self.waiting.len() < WAITING {
            self.waiting.push((t, cue));
        }
    }

    fn start(&mut self, cue: Cue) {
        let clock = self.playhead.clock();
        let later = |after: f32| clock + f64::from(after);
        let new = match cue {
            Cue::Shift(s) => Knock::unlatch(s, [1.0; 2]),
            Cue::Gate => Knock::lever(1.0, [1.0; 2]),
            Cue::Clunk(s) => Knock::clunk(s, [1.0; 2]),
            Cue::Switch { stalk } => Knock::switch(stalk, place(if stalk { STALK } else { DASH })),
            Cue::Handbrake(true) => {
                for (k, after) in PAWLS.iter().enumerate() {
                    let tighter = 0.5 + 0.5 * k as f32 / (PAWLS.len() - 1) as f32;
                    self.cue(later(*after), Cue::Pawl(tighter));
                }
                return;
            }
            Cue::Handbrake(false) => Knock::lever_down(place(HANDBRAKE)),
            Cue::Pawl(s) => Knock::pawl(s, place(HANDBRAKE)),
            Cue::Chime(strength) => {
                let hz = CHIME[1];
                self.cue(later(CHIME_GAP), Cue::Note { hz, strength });
                Knock::bell(CHIME[0], strength, place(DASH))
            }
            Cue::Note { hz, strength } => Knock::bell(hz, strength, place(DASH)),
            Cue::Joint { strength, gap } => {
                self.cue(later(gap), Cue::Axle(strength));
                Knock::joint(strength)
            }
            Cue::Axle(strength) => Knock::joint(strength),
            Cue::Curb { strength, pan } => Knock::curb(strength, place(pan)),
            Cue::Hit {
                what,
                strength,
                pan,
            } => Knock::hit(what, strength, place(pan)),
            Cue::Horn { seconds, gain, pan } => {
                self.horns.other = (seconds, gain, place(pan));
                return;
            }
        };
        self.knock(new);
    }

    fn knock(&mut self, new: Knock) {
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
            self.waiting.clear();
            return [0.0; 2];
        }
        if self.count.is_multiple_of(BLOCK) {
            self.playhead.pace();
            let now = self.playhead.clock();
            while let Some(i) = self.waiting.iter().position(|w| w.0 <= now) {
                let (_, cue) = self.waiting.swap_remove(i);
                self.start(cue);
            }
            if let Some(own) = &mut self.relay {
                *own += BLOCK_DT;
            }
            // Ticks as the lamps light and tocks as they go out.
            let lit = self
                .relay
                .is_some_and(|own| (own * FLASHES / 60.0).fract() < 0.5);
            if lit != self.lit {
                self.lit = lit;
                // Behind the car it has the tires to be heard over.
                let over = 1.0 + 4.0 * self.view;
                self.knock(Knock::relay(lit, place(RELAY).map(|g| g * over)));
            }
        }
        let c = self.playhead.next();
        self.car = c;
        // The steps are too far apart to follow the limiter's own cuts, so
        // it takes over from the redline until the revs or the throttle drop,
        // or the gear changes.
        let floor = if self.limiting { 300.0 } else { 10.0 };
        self.limiting = c.rpm > self.redline - floor && c.throttle > 0.5 && c.cut < 0.5;
        let rpm = if self.limiting {
            self.redline - 10.0
        } else {
            c.rpm
        };
        // Rounds the corners between steps.
        ease(&mut self.rpm, rpm.max(0.0), pole(0.004));
        let k = if c.throttle > self.throttle {
            pole(0.016) * (self.rpm / BREATHES).min(1.0).powi(3)
        } else {
            // Slowly enough that a gear change dips rather than cuts out.
            pole(0.12)
        };
        ease(&mut self.throttle, c.throttle, k);
        ease(&mut self.boost, c.boost, pole(0.03));
        ease(&mut self.speed, c.speed, pole(0.08));
        ease(&mut self.view, f32::from(u8::from(f.chase)), pole(0.12));
        ease(&mut self.gain, f.gain, pole(0.03));
        ease(&mut self.cut, c.cut, pole(0.005));
        let k = if c.squeal > self.squeal {
            pole(0.03)
        } else {
            pole(0.09)
        };
        ease(&mut self.squeal, c.squeal, k);
        ease(&mut self.horn, f32::from(u8::from(f.horn)), pole(0.008));
        let drive = Drive {
            rpm: self.rpm,
            throttle: self.throttle,
            boost: self.boost,
            limiting: self.limiting,
            cut: self.cut,
        };
        if self.count.is_multiple_of(BLOCK) {
            self.retune(&drive);
        }
        self.count = self.count.wrapping_add(1);

        let engine = self.engine.next(&drive);
        let squeal = self.squealer.next(self.squeal);
        let rolling = self.tires.next();
        let bumps = self.bumps.next(self.speed, &c.road);
        let (horn, other, other_at) = self.horns.next(self.horn);
        let [bay, pipes] = self.at;
        // What the body muffles from the seat, what comes in through the
        // floor and firewall, and the chase view's mix.
        let (mut out, mut inside, mut chase) = ([0.0; 2], [0.0; 2], [0.0; 2]);
        for (ear, Rolling { roar, tread, wind }) in rolling.into_iter().enumerate() {
            out[ear] += 0.6 * tread + 0.4 * wind;
            inside[ear] += roar;
            chase[ear] += 0.4 * roar + tread + 0.2 * wind;
        }
        for (side, bump) in [-WHEELS, WHEELS].into_iter().zip(bumps) {
            add(&mut inside, bump, place(side));
            add(&mut chase, 0.5 * bump, place(side));
        }
        let rolling = 0.5 * (chase[0] + chase[1]);
        add(&mut out, 0.5 * engine.exhaust, pipes);
        add(&mut chase, engine.exhaust, pipes);
        add(
            &mut inside,
            self.bay.low(0.7 * engine.intake + 0.5 * engine.turbo),
            bay,
        );
        add(&mut chase, 0.45 * engine.intake + 0.8 * engine.turbo, bay);
        add(&mut out, 0.55 * squeal, [1.0; 2]);
        add(&mut chase, squeal, [1.0; 2]);
        add(&mut out, 0.7 * horn, bay);
        add(&mut chase, horn, bay);
        add(&mut out, 0.7 * other, other_at);
        add(&mut chase, other, other_at);
        for knock in &mut self.knocks {
            let knocked = knock.next(&mut self.noise);
            let (bus, seat, gain) = if knock.inside {
                (&mut inside, 1.0, 0.5)
            } else {
                (&mut out, 0.5, 1.0)
            };
            add(bus, seat * knocked, knock.at);
            add(&mut chase, gain * knocked, knock.at);
        }
        // What stands around sends the car's own noise back: most of the
        // tires', which goes out to the sides, and less of the rest.
        let rest = 0.5 * (chase[0] + chase[1]) - rolling;
        let back = self.echo.next(rolling + 0.2 * rest);
        let (around, roof) = self.outdoors.next();
        let mut window = [0.0; 2];
        for ear in 0..2 {
            let bed = self.crowd[ear].low(self.noise.next()) * self.bed[ear];
            window[ear] += 0.6 * bed + 1.3 * back[ear] + 0.4 * around[ear];
            chase[ear] += 0.6 * bed + 1.6 * back[ear] + around[ear];
            // The high notes come in by the vents.
            inside[ear] += roof[ear] + 0.35 * around[ear];
        }
        let jet = self.jet.next();
        add(&mut window, 0.5 * jet, self.jet.at);
        add(&mut chase, jet, self.jet.at);
        for (wash, car) in self.washes.iter_mut().zip(&f.traffic) {
            let heard = wash.next(car);
            add(&mut window, heard * (0.2 + 0.35 * wash.pan.abs()), wash.at);
            add(&mut chase, 0.75 * heard, wash.at);
        }
        let mut mix = [0.0; 2];
        for ear in 0..2 {
            let seat =
                self.body[ear].low(out[ear]) + self.window[ear].low(window[ear]) + inside[ear];
            let seat = self.cabin[ear].peak(seat, 1.8);
            let chase = chase[ear];
            mix[ear] = soft((seat + (chase - seat) * self.view) * self.gain);
        }
        mix
    }

    fn retune(&mut self, d: &Drive) {
        self.engine.retune(d);
        self.squealer.retune(self.squeal);
        self.tires
            .retune(self.speed, self.car.grounded, &self.car.road);
        self.echo.retune(&self.car.road);
        self.outdoors
            .retune(&self.frame.air, self.car.road.roof > 0.0);
        self.jet.retune(&self.frame.jet);
        for (wash, car) in self.washes.iter_mut().zip(&self.frame.traffic) {
            wash.retune(car);
        }
        for i in 0..2 {
            ease(
                &mut self.pan[i],
                self.frame.pan[i],
                pole(0.05 / BLOCK as f32),
            );
            self.at[i] = place(self.pan[i]);
        }
        for ear in 0..2 {
            ease(
                &mut self.bed[ear],
                self.frame.bed[ear],
                pole(0.3 / BLOCK as f32),
            );
        }
    }
}

/// Rubber squealing as it slides: noise ringing three of the tire's own
/// modes, unrelated in pitch, which climb with the slip and wander as the
/// tread sticks and lets go, over a broad scrub on a heavy slide.
struct Squeal {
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

impl Squeal {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::engine;

    /// Plays `car` as a step every 1/60 s, with `frame`, for `seconds`, on
    /// the fixed clock `t`, and returns the left and right ears.
    fn run(synth: &mut Synth, t: &mut f64, frame: Frame, car: Car, seconds: f32) -> [Vec<f32>; 2] {
        synth.set(frame);
        let per = (RATE / 60.0) as usize;
        let mut out = [Vec::new(), Vec::new()];
        for i in 0..(seconds * RATE) as usize {
            if i % per == 0 {
                *t += 1.0 / 60.0;
                synth.step(*t, car);
            }
            let [l, r] = synth.next();
            out[0].push(l);
            out[1].push(r);
        }
        out
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    fn shown() -> Frame {
        Frame {
            gain: 1.0,
            ..Frame::default()
        }
    }

    fn cruising() -> Car {
        Car {
            rpm: 3000.0,
            speed: 20.0,
            grounded: 1.0,
            ..Car::default()
        }
    }

    #[test]
    fn silent_while_hidden_and_bounded_flat_out() {
        let (mut synth, mut t) = (Synth::new(6800.0, &engine::VOICES[0]), 0.0);
        let hidden = Frame {
            gain: 0.0,
            ..shown()
        };
        assert!(run(&mut synth, &mut t, hidden, cruising(), 0.5)
            .iter()
            .flatten()
            .all(|x| *x == 0.0));
        let everything = Car {
            rpm: 6800.0,
            throttle: 1.0,
            boost: 1.0,
            speed: 60.0,
            squeal: 1.5,
            ..cruising()
        };
        let loud = Frame {
            horn: true,
            chase: true,
            ..shown()
        };
        synth.cue(
            t,
            Cue::Hit {
                what: Struck::Pole,
                strength: 1.0,
                pan: -1.0,
            },
        );
        let loud = run(&mut synth, &mut t, loud, everything, 2.0);
        assert!(loud
            .iter()
            .flatten()
            .all(|x| x.is_finite() && x.abs() <= 1.0));
        assert!(rms(&loud[0][RATE as usize..]) > 0.05);
    }

    #[test]
    fn answers_the_throttle_within_two_steps() {
        let (mut synth, mut t) = (Synth::new(6800.0, &engine::VOICES[0]), 0.0);
        let closed = rms(&run(&mut synth, &mut t, shown(), cruising(), 1.0)[0][24_000..]);
        let open = Car {
            throttle: 1.0,
            ..cruising()
        };
        let [after, _] = run(&mut synth, &mut t, shown(), open, 1.0);
        let steady = rms(&after[24_000..]);
        // The step is played back a few ms late and reached gradually from
        // the one before.
        let step = (RATE / 60.0) as usize;
        let second = rms(&after[step..2 * step]);
        let third = rms(&after[2 * step..3 * step]);
        assert!(steady > 2.0 * closed, "{closed} {steady}");
        assert!(
            second > 0.5 * steady && third > 0.9 * steady,
            "{second} {third} {steady}"
        );
    }

    #[test]
    fn lifting_on_boost_vents() {
        // The hiss of the valve, above the engine's own sound.
        let hiss = |boost: f32| {
            let (mut synth, mut t) = (Synth::new(6800.0, &engine::VOICES[0]), 0.0);
            let pulling = Car {
                rpm: 5000.0,
                throttle: 1.0,
                boost,
                ..cruising()
            };
            let chase = Frame {
                chase: true,
                ..shown()
            };
            run(&mut synth, &mut t, chase, pulling, 1.0);
            let lifted = Car {
                throttle: 0.0,
                boost: 0.0,
                ..pulling
            };
            let mut high = Svf::new(2500.0, 0.7);
            let [after, _] = run(&mut synth, &mut t, chase, lifted, 0.3);
            rms(&after.iter().map(|x| high.high(*x)).collect::<Vec<_>>())
        };
        let (vented, without) = (hiss(1.0), hiss(0.0));
        assert!(vented > 3.0 * without, "{vented} {without}");
    }

    #[test]
    fn places_sounds_by_side() {
        // The engine bay to the right, a horn to the left.
        let (mut synth, mut t) = (Synth::new(6800.0, &engine::VOICES[0]), 0.0);
        let right = Frame {
            pan: [1.0, 1.0],
            chase: true,
            ..shown()
        };
        let [l, r] = run(&mut synth, &mut t, right, cruising(), 1.0);
        assert!(rms(&r[24_000..]) > 2.0 * rms(&l[24_000..]));
        let [l, r] = place(-1.0);
        assert!(l > 4.0 * r && (place(0.0)[0] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn signal_relay_ticks_as_the_lamps_change() {
        // Engine off and standing, the signal on from the start, its frames
        // coming late and unevenly.
        let mut synth = Synth::new(6800.0, &engine::VOICES[0]);
        synth.step(0.0, Car::default());
        let mut sound = Vec::new();
        let mut high = Svf::new(2000.0, 0.7);
        let gaps = [16, 17, 33, 16, 50, 17];
        let (mut sample, mut k) = (0, 0);
        while sample < 2 * RATE as usize {
            let flasher = Some(sample as f32 / RATE);
            synth.set(Frame { flasher, ..shown() });
            for _ in 0..gaps[k % gaps.len()] * RATE as usize / 1000 {
                sound.push(high.high(synth.next()[0]).abs());
                sample += 1;
            }
            k += 1;
        }
        // A click wherever the sound jumps out of silence.
        let mut clicks = Vec::new();
        for (i, x) in sound.iter().enumerate() {
            if *x > 1e-3 && clicks.last().is_none_or(|&c| i - c > RATE as usize / 10) {
                clicks.push(i);
            }
        }
        let half = 30.0 / FLASHES;
        assert_eq!(clicks.len(), (2.0 / half).ceil() as usize, "{clicks:?}");
        for (n, c) in clicks.iter().enumerate() {
            let off = *c as f32 / RATE - n as f32 * half;
            assert!(off.abs() < 0.003, "click {n} {off} s off");
        }
    }
}
