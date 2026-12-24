//! A piston engine, one sample at a time, voiced for each car (see
//! [`VOICES`]).
//!
//! As in the open-source procedural engine models: a crank phase advanced
//! each sample, one pressure pulse per cylinder at its firing angle with a
//! little random wander in timing and strength, turbulence noise riding on
//! the gas flow, and fixed resonators for the pipes and boxes, so their
//! peaks stay put while the harmonics sweep through them as the revs change.
//! The cylinders blow into two banks whose pipes differ a little before they
//! meet, which is what lets a bank's own beat through, as in a V6's growl.

use super::dsp::*;
use std::f32::consts::TAU;

/// The most cylinders a voice has.
const MOST: usize = 8;
/// Each cylinder's fixed difference in strength.
const SPREAD: [f32; MOST] = [0.03, -0.02, 0.01, -0.035, 0.025, -0.01, 0.02, -0.025];

/// How an engine sounds: what a car picks by name with [`voice`].
pub struct EngineVoice {
    pub name: &'static str,
    /// When each cylinder fires, in firing order, as a share of the
    /// four-stroke cycle, and the exhaust bank it blows into, 0 or 1.
    pub firing: &'static [(f32, usize)],
    /// Mounted behind the seats rather than under the hood ahead.
    pub mid: bool,
    /// Each bank's tone, Hz, its pipes' length before the banks meet, s,
    /// and how much of it reaches the collector.
    pub banks: [(f32, f32, f32); 2],
    /// The downpipe's length, s, and the muffler's cutoff with the throttle
    /// shut and how far it opens at full load, Hz.
    pub pipe: f32,
    pub muffler: [f32; 2],
    /// The muffler's low boom, the band its chambers lift and the one its
    /// baffles take out, Hz, and the tailpipe's length, s.
    pub boom: f32,
    pub chamber: f32,
    pub baffle: f32,
    pub tailpipe: f32,
    /// The raspy edge at full load, how unevenly the cylinders burn at idle
    /// and how readily fuel left in the pipes pops, 1 for the first car.
    pub rasp: f32,
    pub rough: f32,
    pub pops: f32,
    /// The airbox's and the intake runners' ring, Hz, how loud the intake
    /// is, and the valvetrain's tick, 1 for the first car.
    pub airbox: f32,
    pub runner: f32,
    pub intake: f32,
    pub tick: f32,
    pub turbo: Option<TurboVoice>,
}

pub struct TurboVoice {
    /// The whistle with the turbines slow and how far it climbs at full spin, Hz.
    pub whistle: [f32; 2],
    /// The whistle and whoosh, and the blow-off valve, 1 for the first car.
    pub level: f32,
    pub valve: f32,
}

/// Six even firings blowing into two banks in turn.
const SIX: [(f32, usize); 6] = [
    (0.0, 0),
    (1.0 / 6.0, 1),
    (2.0 / 6.0, 0),
    (3.0 / 6.0, 1),
    (4.0 / 6.0, 0),
    (5.0 / 6.0, 1),
];

/// The same, but no two pulses have equally far to go to the turbos, so each
/// comes a little early or late: that roughens a six whose cylinders all pull
/// alike.
const UNEVEN_SIX: [(f32, usize); 6] = [
    (0.0, 0),
    (0.1747, 1),
    (0.3285, 0),
    (0.5032, 1),
    (0.6587, 0),
    (0.8389, 1),
];

/// The voices, the first car's first.
pub const VOICES: [EngineVoice; 4] = [
    // A 90s twin-turbo straight six: a turbo on each bank of three, a
    // free-flowing back box, a hard rasp at full boost and a loud valve.
    EngineVoice {
        name: "six-twin-turbo-90s",
        firing: &SIX,
        mid: false,
        banks: [(2400.0, 0.0016, 1.0), (1800.0, 0.0023, 0.93)],
        pipe: 0.0068,
        muffler: [650.0, 2800.0],
        boom: 105.0,
        chamber: 420.0,
        baffle: 1400.0,
        tailpipe: 0.0031,
        rasp: 1.0,
        rough: 1.0,
        pops: 1.0,
        airbox: 190.0,
        runner: 640.0,
        intake: 1.0,
        tick: 1.0,
        turbo: Some(TurboVoice {
            whistle: [1900.0, 5600.0],
            level: 1.0,
            valve: 1.0,
        }),
    },
    // A mid-engined, unblown V6 with its banks apart: each bank's own beat
    // at one and a half times the revs comes through as a growl that turns
    // to a howl near its high redline, the intake right behind the seats.
    EngineVoice {
        name: "v6-mid",
        firing: &SIX,
        mid: true,
        banks: [(2900.0, 0.0009, 1.0), (2300.0, 0.0034, 0.6)],
        pipe: 0.0052,
        muffler: [900.0, 3400.0],
        boom: 125.0,
        chamber: 520.0,
        baffle: 1750.0,
        tailpipe: 0.0024,
        rasp: 1.6,
        rough: 1.1,
        pops: 0.8,
        airbox: 260.0,
        runner: 880.0,
        intake: 1.5,
        tick: 1.3,
        turbo: None,
    },
    // A modern twin-turbo straight six with all-wheel drive: deep, a little
    // rough and muted by big mufflers, the turbos heard as a rising whoosh, the
    // valve breathing back into the intake rather than out.
    EngineVoice {
        name: "six-twin-turbo-awd",
        firing: &UNEVEN_SIX,
        mid: false,
        banks: [(2000.0, 0.0014, 1.0), (1700.0, 0.0019, 0.97)],
        pipe: 0.0075,
        muffler: [520.0, 2000.0],
        boom: 88.0,
        chamber: 360.0,
        baffle: 1500.0,
        tailpipe: 0.0036,
        rasp: 0.35,
        rough: 0.6,
        pops: 0.4,
        airbox: 170.0,
        runner: 560.0,
        intake: 0.8,
        tick: 0.6,
        turbo: Some(TurboVoice {
            whistle: [2300.0, 4600.0],
            level: 0.8,
            valve: 0.3,
        }),
    },
    // A small unblown 1.6 litre four in a light roadster: buzzy, eager to
    // rev, a thin raspy pipe and a honking intake.
    EngineVoice {
        name: "four-roadster",
        firing: &[(0.0, 0), (0.25, 1), (0.5, 0), (0.75, 1)],
        mid: false,
        banks: [(3000.0, 0.0012, 1.0), (2600.0, 0.0015, 0.9)],
        pipe: 0.0048,
        muffler: [1000.0, 3600.0],
        boom: 140.0,
        chamber: 600.0,
        baffle: 1900.0,
        tailpipe: 0.0022,
        rasp: 1.2,
        rough: 1.2,
        pops: 0.6,
        airbox: 300.0,
        runner: 1050.0,
        intake: 1.6,
        tick: 1.2,
        turbo: None,
    },
];

/// The voice called `name`, or the first car's.
pub fn voice(name: &str) -> &'static EngineVoice {
    VOICES.iter().find(|v| v.name == name).unwrap_or(&VOICES[0])
}
/// The limiter cuts the spark this many times a second, a little under
/// half the time, and the revs sag this far while it does, rpm.
const LIMITER_HZ: f32 = 17.0;
const LIMITER_SAG: f32 = 140.0;
/// The share of full boost up to which the blow-off valve stays shut, and
/// the share of its last high at which the pressure has dropped away.
const LIGHT: f32 = 0.35;
const DROPPED: f32 = 0.6;
/// How much of each firing an upshift's spark cut takes.
const CUT: f32 = 0.33;
/// Above these revs, rpm, a hard pull leaves fuel in the pipes, and down to
/// these a lift from it pops.
const RICH: f32 = 4000.0;
const POPS: f32 = 2200.0;

/// What the engine runs on this sample, already smoothed.
pub struct Drive {
    pub rpm: f32,
    /// The throttle the engine gets, 0 to 1.
    pub throttle: f32,
    /// Boost as a share of full boost.
    pub boost: f32,
    /// The throttle was held at the redline: the limiter is cutting.
    pub limiting: bool,
    /// An upshift with the foot down is cutting the spark, 0 to 1.
    pub cut: f32,
}

/// The engine's sound split by where it comes from.
pub struct Out {
    /// From the tailpipes at the back.
    pub exhaust: f32,
    /// From the air intake under the hood.
    pub intake: f32,
    /// Turbo whistle and the blow-off valve, also under the hood.
    pub turbo: f32,
}

pub struct Engine {
    voice: &'static EngineVoice,
    phase: f32,
    timing: [Wander; MOST],
    strength: [Wander; MOST],
    /// Per-block values: each cylinder's timing and strength, how hard the
    /// engine works and the pulse shape that follows from it.
    offset: [f32; MOST],
    gain: [f32; MOST],
    /// Each firing burns a little differently: its own strength and timing,
    /// drawn once the last one's pulse has passed.
    firing: [(f32, f32); MOST],
    drawn: [bool; MOST],
    hard: f32,
    inv_rise: f32,
    inv_fall: f32,
    noise: Noise,
    rough: Svf,
    banks: [Svf; 2],
    /// Each bank's runners, and any turbine housing, ring at their own
    /// lengths before the banks meet.
    runners: [(Delay, Svf); 2],
    pipe: Delay,
    pipe_loss: Svf,
    dc: Svf,
    muffler: Svf,
    boom: Svf,
    /// The muffler's chambers lift one band and take out another, and the
    /// tailpipe rings at its own length.
    chamber: Svf,
    baffle: Svf,
    tailpipe: Delay,
    presence: Svf,
    rasp: Svf,
    intake_dc: Svf,
    airbox: Svf,
    runner: Svf,
    hiss: Svf,
    /// The valvetrain: a tick as each valve seats, rung through the head.
    tick: f32,
    head: Svf,
    /// Limiter clock, 0 to 1, the smoothed spark gate and the rpm sag.
    limiter: f32,
    spark: f32,
    sag: f32,
    /// The boost the exhaust still has in it, and the throttle and the spark
    /// cut a moment ago.
    push: f32,
    open: f32,
    cut: f32,
    /// How hard it has pulled lately, 0 to 1, the pops still to come after a
    /// lift from that, the time to the next, s, and how much longer each waits.
    pulled: f32,
    pops: u32,
    wait: f32,
    gap: f32,
    bang: Bang,
    turbo: Option<Turbo>,
}

impl Engine {
    pub fn new(voice: &'static EngineVoice) -> Self {
        let bank = |i: usize| {
            let (hz, length, _) = voice.banks[i];
            (
                Svf::new(hz, 0.8),
                (Delay::new(length), Svf::new(2000.0, 0.6)),
            )
        };
        Self {
            voice,
            phase: 0.0,
            timing: std::array::from_fn(|i| Wander::new(11 + i as u32, 9.0, BLOCK_DT)),
            strength: std::array::from_fn(|i| Wander::new(31 + i as u32, 6.0, BLOCK_DT)),
            offset: [0.0; MOST],
            gain: [1.0; MOST],
            firing: [(1.0, 0.0); MOST],
            drawn: [false; MOST],
            hard: 0.0,
            inv_rise: 1.0,
            inv_fall: 1.0,
            noise: Noise::new(5),
            rough: Svf::new(1500.0, 0.7),
            banks: [bank(0).0, bank(1).0],
            runners: [bank(0).1, bank(1).1],
            pipe: Delay::new(voice.pipe),
            pipe_loss: Svf::new(1400.0, 0.6),
            dc: Svf::new(28.0, 0.6),
            muffler: Svf::new(voice.muffler[0], 0.75),
            boom: Svf::new(voice.boom, 1.2),
            chamber: Svf::new(voice.chamber, 3.0),
            baffle: Svf::new(voice.baffle, 2.0),
            tailpipe: Delay::new(voice.tailpipe),
            presence: Svf::new(2000.0, 0.9),
            rasp: Svf::new(2800.0, 0.8),
            intake_dc: Svf::new(40.0, 0.6),
            airbox: Svf::new(voice.airbox, 2.0),
            runner: Svf::new(voice.runner, 3.0),
            hiss: Svf::new(1500.0, 0.8),
            tick: 0.0,
            head: Svf::new(3800.0, 2.5),
            limiter: 0.0,
            spark: 1.0,
            sag: 0.0,
            push: 0.0,
            open: 0.0,
            cut: 0.0,
            pulled: 0.0,
            pops: 0,
            wait: 0.0,
            gap: 1.0,
            bang: Bang::new(),
            turbo: voice.turbo.as_ref().map(Turbo::new),
        }
    }

    /// Called once per block to move what follows the throttle slowly.
    pub fn retune(&mut self, d: &Drive) {
        // Without a turbo, wide open is as hard as it ever works. Turbos keep
        // the gas moving after a lift, for as long as they take to run down.
        let turbo = self.turbo.as_ref();
        let (blown, blows) = turbo.map_or((0.9, 0.0), |t| (0.6 + 0.4 * self.push, 0.4 * t.spin));
        self.hard = (d.throttle * blown).max(blows);
        // Pulses sharpen as the throttle opens; at idle they run together.
        self.inv_rise = 1.0 / (0.020 - 0.0165 * self.hard);
        self.inv_fall = 1.0 / (0.075 - 0.038 * self.hard);
        let v = self.voice;
        let loose = (1.5 - self.hard) * v.rough;
        for (k, &(at, _)) in v.firing.iter().enumerate() {
            let jitter = 0.004 * loose * self.timing[k].next();
            self.offset[k] = at + jitter;
            self.gain[k] = 1.0 + SPREAD[k] + 0.05 * loose * self.strength[k].next();
        }
        let [shut, open] = v.muffler;
        self.muffler
            .tune(shut + 1.4 * open * self.hard * self.hard.sqrt(), 0.75);
        // The throttle plate hisses narrowly when nearly shut and roars wide open.
        self.hiss
            .tune(900.0 + 1600.0 * d.throttle, 2.5 - 1.7 * d.throttle);
        if let Some(turbo) = &mut self.turbo {
            turbo.retune();
        }
        self.backfire(d);
    }

    /// The spark coming back after an upshift with the foot down lights what
    /// went into the pipes meanwhile with one crack, and a lift from a hard
    /// pull pops a few times over, each longer after the last.
    fn backfire(&mut self, d: &Drive) {
        let voice = self.voice;
        if self.cut > 0.5 && d.cut <= 0.5 {
            let loud = 0.9 * voice.pops.sqrt();
            self.bang.go(loud, &mut self.noise);
        }
        self.cut = d.cut;
        let pulls = f32::from(u8::from(self.hard > 0.5 && d.rpm > RICH));
        ease(&mut self.pulled, pulls, pole(0.8 / BLOCK as f32));
        let shut = d.throttle < 0.4;
        if shut && self.open >= 0.4 {
            if self.pulled > 0.5 {
                let most = 2.5 + 4.0 * voice.pops * self.pulled;
                self.pops = draw(&mut self.noise, [2.0, most]) as u32;
                (self.wait, self.gap) = (draw(&mut self.noise, [0.04, 0.14]), 1.0);
            }
            // A key tapped to hold a speed never pulls for long enough.
            self.pulled = 0.0;
        }
        self.open = d.throttle;
        self.wait -= BLOCK_DT;
        if !shut || d.rpm < POPS {
            self.pops = 0;
        } else if self.pops > 0 && self.wait <= 0.0 {
            self.pops -= 1;
            let loud = 2.4 * draw(&mut self.noise, [0.4, 1.0]) * voice.pops.sqrt();
            self.bang.go(loud, &mut self.noise);
            self.wait = draw(&mut self.noise, [0.05, 0.15]) * self.gap;
            self.gap *= 1.4;
        }
    }

    pub fn next(&mut self, d: &Drive) -> Out {
        let hard = self.hard;
        // An upshift's spark cut leaves the pipes as full as they were, and
        // they empty slowly after.
        let k = if d.boost > self.push {
            pole(0.03)
        } else {
            pole(0.2)
        };
        ease(&mut self.push, d.boost, k * (1.0 - d.cut));
        // Cylinder pressure follows the manifold: vacuum with the throttle
        // shut, less so the faster it turns, the atmosphere when open, more
        // under boost.
        let shut = 0.35 + 0.5 * smoothstep(1000.0, 3000.0, d.rpm);
        let pressure = (shut + (1.0 - shut) * d.throttle) * (1.0 + 0.6 * self.push) / 1.6;
        // Fewer pulses a second at low revs carry less sound; lift them a little.
        let running =
            smoothstep(150.0, 450.0, d.rpm) * (1.3 - 0.3 * smoothstep(800.0, 2500.0, d.rpm));

        // The limiter cuts the spark in bursts and the revs sag while it does.
        self.limiter = if d.limiting {
            (self.limiter + LIMITER_HZ * DT).fract()
        } else {
            0.0
        };
        let firing = self.limiter < 0.55;
        let rate = if firing { -6000.0 } else { 3500.0 };
        let sag = if d.limiting { LIMITER_SAG } else { 0.0 };
        self.sag = (self.sag + rate * DT).clamp(0.0, sag);
        ease(
            &mut self.spark,
            if firing { 1.0 } else { 0.05 },
            pole(0.0015),
        );
        let rpm = d.rpm - self.sag;

        let v = self.voice;
        self.phase = (self.phase + rpm / 120.0 * DT).fract();
        let (mut banks, mut flow) = ([0.0; 2], 0.0);
        // Idle and light load vary most from one firing to the next.
        let spread = (0.06 + 0.08 * (1.0 - hard)) * v.rough;
        for (k, &(_, bank)) in v.firing.iter().enumerate() {
            let (strength, late) = self.firing[k];
            // Time since this cylinder's exhaust valve opened, in cycles.
            let x = (self.phase - self.offset[k] - late).rem_euclid(1.0);
            // Its pulse and intake are both over: draw the next firing.
            if x >= 0.7 && !self.drawn[k] {
                let late = (0.003 + 0.004 * (1.0 - hard)) * v.rough * self.noise.next();
                self.firing[k] = (1.0 + spread * self.noise.next(), late);
                self.drawn[k] = true;
            } else if x < 0.5 {
                self.drawn[k] = false;
            }
            if x < 0.6 {
                // Starting flat keeps the pulse's top harmonics from folding
                // back below the sample rate's limit.
                let rise = 1.0 - exp(-x * self.inv_rise);
                banks[bank] += rise * rise * exp(-x * self.inv_fall) * self.gain[k] * strength;
            }
            // Its valves seat as the pulse starts and as the intake closes.
            if x < DT * rpm / 120.0 || (0.65..0.65 + DT * rpm / 120.0).contains(&x) {
                self.tick = 1.0;
            }
            // Its intake valve opens about 250 degrees later, for 0.3 cycles.
            let open = (x - 0.35).rem_euclid(1.0) / 0.3;
            if open < 1.0 {
                let hump = 4.0 * open * (1.0 - open);
                flow += hump * hump;
            }
        }

        let mut gas = 0.0;
        for (i, &(_, _, weight)) in v.banks.iter().enumerate() {
            let (runner, loss) = &mut self.runners[i];
            let ringing = self.banks[i].low(banks[i]) + 0.35 * loss.low(runner.tap());
            runner.push(ringing);
            gas += weight * ringing;
        }
        // Fewer cylinders make fewer, stronger-sounding pulses.
        gas *= (6.0 / v.firing.len() as f32).sqrt();
        let n = self.noise.next();
        let turbulence = 1.0 + (0.2 + 0.6 * hard) * self.rough.low(n);
        let spark = self.spark * pressure * running;
        let source = self.dc.high(gas * turbulence * spark);

        // Downpipe and muffler: a quarter-wave pipe, then the box.
        let pipe = source - 0.42 * self.pipe_loss.low(self.pipe.tap());
        self.pipe.push(pipe);
        let tone = self.muffler.low(pipe);
        let tone = self.boom.peak(tone, 1.6);
        let tone = self.baffle.peak(self.chamber.peak(tone, 1.6), 0.55);
        let tone = tone + 0.25 * self.tailpipe.tap();
        self.tailpipe.push(tone);
        let tone = self.presence.peak(tone, 1.0 + 2.4 * hard);
        let rasp = self.rasp.band(n * gas) * 0.3 * v.rasp * hard * hard * spark;
        let drive = 1.0 + 4.5 * hard;
        // An upshift's spark cut takes the same off every engine, so it comes
        // after the clip.
        let fires = 1.0 - CUT * d.cut;
        let exhaust = soft((tone + rasp) * drive) / drive.sqrt() * fires;
        let exhaust = exhaust + self.bang.next(n);

        // Intake: the pulses of air drawn in ring the airbox and runners;
        // the open throttle lets their roar and hiss through.
        let flow = flow * running * (0.3 + 0.7 * rpm / 7000.0);
        let pulse = self.intake_dc.high(flow);
        let tone = 0.6 * self.airbox.band(pulse) + 0.25 * self.runner.band(pulse);
        let hiss = 0.5 * self.hiss.band(self.noise.next() * flow);
        let intake = (tone * (0.35 + 0.65 * d.throttle) + hiss * (0.15 + 0.85 * d.throttle))
            * (0.6 + 0.4 * pressure)
            * v.intake
            * fires;
        // The valvetrain ticks on under everything, plainest at idle.
        let tick = self.head.band(self.tick * self.noise.next()) * 0.25 * v.tick * running;
        self.tick *= 1.0 - DT / 0.0008;

        Out {
            exhaust,
            intake: intake + tick,
            turbo: match &mut self.turbo {
                Some(turbo) => turbo.next(d, &mut self.noise),
                None => 0.0,
            },
        }
    }
}

/// Fuel going off in the pipes: a thud, the report and a snap on top of it.
struct Bang {
    level: f32,
    snap: f32,
    thud: f32,
    report: Svf,
    crack: Svf,
}

impl Bang {
    fn new() -> Self {
        Self {
            level: 0.0,
            snap: 0.0,
            thud: 0.0,
            report: Svf::new(700.0, 0.8),
            crack: Svf::new(2600.0, 0.7),
        }
    }

    fn go(&mut self, loud: f32, dice: &mut Noise) {
        (self.level, self.snap, self.thud) = (loud, loud, 0.0);
        // No two go off alike.
        self.report.tune(draw(dice, [480.0, 900.0]), 0.8);
    }

    fn next(&mut self, n: f32) -> f32 {
        if self.level < 1e-4 {
            return 0.0;
        }
        self.level *= 1.0 - DT / 0.014;
        self.snap *= 1.0 - DT / 0.0035;
        self.thud += DT;
        let thud = (TAU * 120.0 * self.thud).sin() * self.level;
        1.6 * self.report.band(n * self.level) + 1.2 * self.crack.band(n * self.snap) + 0.5 * thud
    }
}

/// Whistle while the turbines spin, and the blow-off valve venting the
/// boost when the throttle shuts.
struct Turbo {
    voice: &'static TurboVoice,
    spin: f32,
    whistle: [f32; 2],
    whoosh: Svf,
    /// The highest boost lately.
    recent: f32,
    /// Seconds since the valve opened, and how much boost it is venting.
    vent: f32,
    vented: f32,
    valve: Svf,
    valve_hp: Svf,
}

impl Turbo {
    fn new(voice: &'static TurboVoice) -> Self {
        Self {
            voice,
            spin: 0.0,
            whistle: [0.0; 2],
            whoosh: Svf::new(1000.0, 1.2),
            recent: 0.0,
            vent: 10.0,
            vented: 0.0,
            valve: Svf::new(3000.0, 1.1),
            valve_hp: Svf::new(700.0, 0.7),
        }
    }

    fn retune(&mut self) {
        self.whoosh.tune(500.0 + 2500.0 * self.spin, 1.2);
        self.valve
            .tune(1900.0 + 2400.0 * (-self.vent / 0.15).exp(), 1.6);
    }

    fn next(&mut self, d: &Drive, noise: &mut Noise) -> f32 {
        // The turbines spin up with the boost and coast down slowly after it vents.
        let k = if d.boost > self.spin {
            pole(0.15)
        } else {
            pole(1.1)
        };
        ease(&mut self.spin, d.boost, k);
        let mut sound = 0.0;
        if self.spin > 1e-3 {
            let [slow, climb] = self.voice.whistle;
            let hz = slow + climb * self.spin;
            self.whistle[0] = (self.whistle[0] + hz * DT).fract();
            self.whistle[1] = (self.whistle[1] + 1.023 * hz * DT).fract();
            let tone = (TAU * self.whistle[0]).sin() + 0.8 * (TAU * self.whistle[1]).sin();
            let level = self.voice.level;
            sound += tone * self.spin * self.spin * (0.3 + 0.7 * d.throttle) * 0.035 * level;
            sound += self.whoosh.band(noise.next()) * self.spin * d.throttle * 0.08 * level;
        }

        // Pressure that drops away went out by the valve: a sigh after a
        // light push, such as a tapped key's, and a blast after a full one.
        self.recent = d.boost.max(self.recent - DT * 2.0);
        if self.recent > LIGHT && d.boost < DROPPED * self.recent && self.vent > 0.3 {
            (self.vent, self.vented) = (0.0, smoothstep(LIGHT, 1.0, self.recent));
            self.recent = 0.0;
        }
        self.vent += DT;
        if self.vent < 2.0 {
            let attack = (self.vent / 0.004).min(1.0);
            let release = exp(-(self.vent - 0.004).max(0.0) / (0.08 + 0.22 * self.vented));
            let flutter =
                1.0 - 0.55 * exp(-self.vent / 0.12) * (0.5 + 0.5 * (TAU * 24.0 * self.vent).sin());
            let air = self.valve.band(self.valve_hp.high(noise.next()));
            sound += air * attack * release * flutter * self.vented * 1.5 * self.voice.valve;
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The exhaust's loudness over 10 ms windows, flat out at `rpm`.
    fn loudness(rpm: f32, limiting: bool) -> Vec<f32> {
        let mut engine = Engine::new(&VOICES[0]);
        let d = Drive {
            rpm,
            throttle: 1.0,
            boost: 1.0,
            limiting,
            cut: 0.0,
        };
        let sound: Vec<f32> = (0..RATE as u32)
            .map(|i| {
                if i % BLOCK == 0 {
                    engine.retune(&d);
                }
                engine.next(&d).exhaust
            })
            .collect();
        let window = (0.01 * RATE) as usize;
        sound[RATE as usize / 4..]
            .chunks(window)
            .map(|c| (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt())
            .collect()
    }

    fn spread(v: &[f32]) -> f32 {
        let (lo, hi) = v
            .iter()
            .fold((f32::MAX, 0.0_f32), |(lo, hi), x| (lo.min(*x), hi.max(*x)));
        hi / lo
    }

    /// One second of exhaust from `voice` at `rpm` and half throttle, and
    /// its strength at a share `order` of the crank's turns per second.
    fn strength(voice: &'static EngineVoice, rpm: f32, orders: &[f32]) -> Vec<f32> {
        let mut engine = Engine::new(voice);
        let d = Drive {
            rpm,
            throttle: 0.5,
            boost: 0.0,
            limiting: false,
            cut: 0.0,
        };
        let sound: Vec<f32> = (0..RATE as u32)
            .map(|i| {
                if i % BLOCK == 0 {
                    engine.retune(&d);
                }
                engine.next(&d).exhaust
            })
            .collect();
        assert!(
            sound.iter().all(|x| x.is_finite() && x.abs() < 1.0),
            "{}",
            voice.name
        );
        orders
            .iter()
            .map(|order| {
                let w = TAU * order * rpm / 60.0 * DT;
                let (re, im) = sound
                    .iter()
                    .enumerate()
                    .fold((0.0, 0.0), |(re, im), (i, x)| {
                        (re + x * (w * i as f32).cos(), im + x * (w * i as f32).sin())
                    });
                (re * re + im * im).sqrt() / sound.len() as f32
            })
            .collect()
    }

    #[test]
    fn each_voice_fires_at_its_own_rate() {
        for voice in &VOICES {
            // Even firing: as many pulses a turn as half the cylinders.
            let firing = voice.firing.len() as f32 / 2.0;
            let s = strength(voice, 3000.0, &[firing, firing * 1.1]);
            assert!(s[0] > 3.0 * s[1], "{} {s:?}", voice.name);
        }
        // A V6 with its banks apart lets each bank's beat through, at one and
        // a half times the revs; a straight six's banks hide it.
        let growl = |v| {
            let s = strength(v, 3000.0, &[1.5, 3.0]);
            s[0] / s[1]
        };
        let (v6, six) = (growl(voice("v6-mid")), growl(&VOICES[0]));
        assert!(v6 > 1.5 * six, "{v6} {six}");
        assert_eq!(voice("no such car").name, VOICES[0].name);
    }

    #[test]
    fn a_lift_from_a_hard_pull_pops_a_few_times() {
        // The bangs of an engine at 5,500 rpm with the throttle as told, and
        // after two seconds how far the loudest hundredth of a second stands
        // over the rest.
        let run = |throttle: fn(f32) -> f32| {
            let mut engine = Engine::new(&VOICES[0]);
            let (mut bangs, mut last, mut sound) = (0, 0.0, Vec::new());
            for i in 0..(3.5 * RATE) as u32 {
                let throttle = throttle(i as f32 * DT);
                let d = Drive {
                    rpm: 5500.0,
                    throttle,
                    boost: throttle,
                    limiting: false,
                    cut: 0.0,
                };
                if i.is_multiple_of(BLOCK) {
                    engine.retune(&d);
                }
                sound.push(engine.next(&d).exhaust);
                bangs += u32::from(engine.bang.level > last);
                last = engine.bang.level;
            }
            let mut loud: Vec<f32> = sound[(2.02 * RATE) as usize..]
                .chunks((0.01 * RATE) as usize)
                .map(|c| (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt())
                .collect();
            loud.sort_by(f32::total_cmp);
            (bangs, loud[loud.len() - 1] / loud[loud.len() / 2])
        };
        let hard = run(|t| if t < 2.0 { 1.0 } else { 0.0 });
        assert!((2..=6).contains(&hard.0) && hard.1 > 2.5, "{hard:?}");
        let light = run(|t| if t < 2.0 { 0.5 } else { 0.0 });
        assert!(light.0 == 0 && light.1 < 2.0, "{light:?}");
        let tapped = run(|t| if t % 0.4 < 0.25 { 1.0 } else { 0.0 });
        assert_eq!(tapped.0, 0);
    }

    #[test]
    fn hard_work_has_an_edge() {
        // Flat out, the share of the power between 800 and 3,200 Hz.
        let edge = |voice, rpm| {
            let mut engine = Engine::new(voice);
            let d = Drive {
                rpm,
                throttle: 1.0,
                boost: 1.0,
                limiting: false,
                cut: 0.0,
            };
            let (mut over, mut under) = (Svf::new(800.0, 0.7), Svf::new(3200.0, 0.7));
            let (mut between, mut all) = (0.0, 0.0);
            for i in 0..RATE as u32 {
                if i.is_multiple_of(BLOCK) {
                    engine.retune(&d);
                }
                let x = engine.next(&d).exhaust;
                between += under.low(over.high(x)).powi(2);
                all += x * x;
            }
            between / all
        };
        // It is a quarter in recordings of real ones.
        for voice in &VOICES {
            let shares = [3300.0, 4500.0, 5500.0, 6500.0].map(|rpm| edge(voice, rpm));
            let mean = shares.iter().sum::<f32>() / 4.0;
            assert!(mean > 0.12, "{} {shares:?}", voice.name);
        }
    }

    #[test]
    fn limiter_cuts_in_bursts() {
        let steady = spread(&loudness(6700.0, false));
        let cutting = spread(&loudness(6700.0, true));
        assert!(steady < 1.6 && cutting > 3.0, "{steady} {cutting}");
    }
}
