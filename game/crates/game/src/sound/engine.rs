//! An inline six with a turbo on each bank of three, one sample at a time.
//!
//! As in the open-source procedural engine models: a crank phase advanced
//! each sample, one pressure pulse per cylinder at its firing angle with a
//! little random wander in timing and strength, turbulence noise riding on
//! the gas flow, and fixed resonators for the pipes and boxes, so their
//! peaks stay put while the harmonics sweep through them as the revs change.

use super::dsp::*;
use std::f32::consts::TAU;

const CYLINDERS: usize = 6;
/// Each cylinder's fixed difference in strength.
const SPREAD: [f32; CYLINDERS] = [0.03, -0.02, 0.01, -0.035, 0.025, -0.01];
/// The limiter cuts the spark this many times a second, a little under
/// half the time, and the revs sag this far while it does, rpm.
const LIMITER_HZ: f32 = 17.0;
const LIMITER_SAG: f32 = 140.0;

/// What the engine runs on this sample, already smoothed.
pub struct Drive {
    pub rpm: f32,
    /// The throttle the engine gets, 0 to 1.
    pub throttle: f32,
    /// Boost as a share of full boost.
    pub boost: f32,
    /// The throttle was held at the redline: the limiter is cutting.
    pub limiting: bool,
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
    phase: f32,
    timing: [Wander; CYLINDERS],
    strength: [Wander; CYLINDERS],
    /// Per-block values: each cylinder's timing and strength, how hard the
    /// engine works and the pulse shape that follows from it.
    offset: [f32; CYLINDERS],
    gain: [f32; CYLINDERS],
    /// Each firing burns a little differently: its own strength and timing,
    /// drawn once the last one's pulse has passed.
    firing: [(f32, f32); CYLINDERS],
    drawn: [bool; CYLINDERS],
    hard: f32,
    inv_rise: f32,
    inv_fall: f32,
    noise: Noise,
    rough: Svf,
    banks: [Svf; 2],
    /// Each bank's three runners and its turbine housing ring at their own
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
    /// Limiter clock, 0 to 1, the smoothed spark gate and the rpm sag.
    limiter: f32,
    spark: f32,
    sag: f32,
    /// Overrun pops: the cylinder that fired last and the pop's envelope.
    cylinder: usize,
    pop: f32,
    lifted: f32,
    turbo: Turbo,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            phase: 0.0,
            timing: std::array::from_fn(|i| Wander::new(11 + i as u32, 9.0, BLOCK_DT)),
            strength: std::array::from_fn(|i| Wander::new(31 + i as u32, 6.0, BLOCK_DT)),
            offset: std::array::from_fn(|k| k as f32 / CYLINDERS as f32),
            gain: [1.0; CYLINDERS],
            firing: [(1.0, 0.0); CYLINDERS],
            drawn: [false; CYLINDERS],
            hard: 0.0,
            inv_rise: 1.0,
            inv_fall: 1.0,
            noise: Noise::new(5),
            rough: Svf::new(1500.0, 0.7),
            banks: [Svf::new(2400.0, 0.8), Svf::new(1800.0, 0.8)],
            runners: [
                (Delay::new(0.0016), Svf::new(2000.0, 0.6)),
                (Delay::new(0.0023), Svf::new(2000.0, 0.6)),
            ],
            pipe: Delay::new(0.0068),
            pipe_loss: Svf::new(1400.0, 0.6),
            dc: Svf::new(28.0, 0.6),
            muffler: Svf::new(1000.0, 0.75),
            boom: Svf::new(105.0, 1.2),
            chamber: Svf::new(420.0, 3.0),
            baffle: Svf::new(1400.0, 2.0),
            tailpipe: Delay::new(0.0031),
            presence: Svf::new(1100.0, 1.0),
            rasp: Svf::new(2800.0, 0.8),
            intake_dc: Svf::new(40.0, 0.6),
            airbox: Svf::new(190.0, 2.0),
            runner: Svf::new(640.0, 3.0),
            hiss: Svf::new(1500.0, 0.8),
            limiter: 0.0,
            spark: 1.0,
            sag: 0.0,
            cylinder: 0,
            pop: 0.0,
            lifted: 10.0,
            turbo: Turbo::new(),
        }
    }

    /// Called once per block to move what follows the throttle slowly.
    pub fn retune(&mut self, d: &Drive) {
        self.hard = d.throttle * (0.6 + 0.4 * d.boost);
        // Pulses sharpen as the throttle opens; at idle they run together.
        self.inv_rise = 1.0 / (0.020 - 0.013 * self.hard);
        self.inv_fall = 1.0 / (0.075 - 0.033 * self.hard);
        let loose = 1.5 - self.hard;
        for k in 0..CYLINDERS {
            let jitter = 0.004 * loose * self.timing[k].next();
            self.offset[k] = k as f32 / CYLINDERS as f32 + jitter;
            self.gain[k] = 1.0 + SPREAD[k] + 0.05 * loose * self.strength[k].next();
        }
        self.muffler
            .tune(650.0 + 2800.0 * self.hard * self.hard.sqrt(), 0.75);
        // The throttle plate hisses narrowly when nearly shut and roars wide open.
        self.hiss
            .tune(900.0 + 1600.0 * d.throttle, 2.5 - 1.7 * d.throttle);
        self.turbo.retune();
    }

    pub fn next(&mut self, d: &Drive) -> Out {
        let hard = self.hard;
        // Cylinder pressure follows the manifold: vacuum with the throttle
        // shut, the atmosphere when open, more under boost.
        let pressure = (0.35 + 0.65 * d.throttle) * (1.0 + 0.6 * d.boost) / 1.6;
        // Fewer pulses a second at low revs carry less sound; lift them a little.
        let running =
            smoothstep(150.0, 450.0, d.rpm) * (1.6 - 0.6 * smoothstep(800.0, 2500.0, d.rpm));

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

        self.phase = (self.phase + rpm / 120.0 * DT).fract();
        let (mut banks, mut flow) = ([0.0; 2], 0.0);
        // Idle and light load vary most from one firing to the next.
        let spread = 0.04 + 0.08 * (1.0 - hard);
        for k in 0..CYLINDERS {
            let (strength, late) = self.firing[k];
            // Time since this cylinder's exhaust valve opened, in cycles.
            let x = (self.phase - self.offset[k] - late).rem_euclid(1.0);
            // Its pulse and intake are both over: draw the next firing.
            if x >= 0.7 && !self.drawn[k] {
                let late = (0.003 + 0.004 * (1.0 - hard)) * self.noise.next();
                self.firing[k] = (1.0 + spread * self.noise.next(), late);
                self.drawn[k] = true;
            } else if x < 0.5 {
                self.drawn[k] = false;
            }
            if x < 0.6 {
                // Starting flat keeps the pulse's top harmonics from folding
                // back below the sample rate's limit.
                let rise = 1.0 - exp(-x * self.inv_rise);
                banks[k % 2] += rise * rise * exp(-x * self.inv_fall) * self.gain[k] * strength;
            }
            // Its intake valve opens about 250 degrees later, for 0.3 cycles.
            let open = (x - 0.35).rem_euclid(1.0) / 0.3;
            if open < 1.0 {
                let hump = 4.0 * open * (1.0 - open);
                flow += hump * hump;
            }
        }

        // Overrun: now and then unburnt fuel pops in the hot exhaust.
        self.lifted = if d.throttle < 0.05 {
            self.lifted + DT
        } else {
            0.0
        };
        let cylinder = (self.phase * CYLINDERS as f32) as usize;
        if cylinder != self.cylinder {
            self.cylinder = cylinder;
            let overrun = d.throttle < 0.05 && self.lifted < 2.5 && rpm > 2400.0;
            let chance = 0.012 * smoothstep(2400.0, 6000.0, rpm);
            if overrun && self.noise.next().abs() < chance {
                self.pop = 0.5 + 0.5 * self.noise.next().abs();
            }
        }
        self.pop *= 1.0 - DT / 0.004;

        let mut gas = 0.0;
        for (i, weight) in [1.0, 0.93].into_iter().enumerate() {
            let (runner, loss) = &mut self.runners[i];
            let ringing = self.banks[i].low(banks[i]) + 0.35 * loss.low(runner.tap());
            runner.push(ringing);
            gas += weight * ringing;
        }
        let n = self.noise.next();
        let turbulence = 1.0 + (0.2 + 0.6 * hard) * self.rough.low(n);
        let spark = self.spark * pressure * running;
        let pop = self.pop * (0.6 + 0.4 * n) * running;
        let source = self.dc.high(gas * turbulence * spark + 0.5 * pop);

        // Downpipe and muffler: a quarter-wave pipe, then the box.
        let pipe = source - 0.42 * self.pipe_loss.low(self.pipe.tap());
        self.pipe.push(pipe);
        let tone = self.muffler.low(pipe);
        let tone = self.boom.peak(tone, 2.0);
        let tone = self.baffle.peak(self.chamber.peak(tone, 1.6), 0.55);
        let tone = tone + 0.25 * self.tailpipe.tap();
        self.tailpipe.push(tone);
        let tone = self.presence.peak(tone, 1.0 + 0.8 * hard);
        let rasp = self.rasp.band(n * gas) * 0.3 * hard * hard * spark;
        let drive = 1.0 + 3.0 * hard;
        let exhaust = soft((tone + rasp) * drive) / drive.sqrt();

        // Intake: the pulses of air drawn in ring the airbox and runners;
        // the open throttle lets their roar and hiss through.
        let flow = flow * running * (0.3 + 0.7 * rpm / 7000.0);
        let pulse = self.intake_dc.high(flow);
        let tone = 0.6 * self.airbox.band(pulse) + 0.25 * self.runner.band(pulse);
        let hiss = 0.5 * self.hiss.band(self.noise.next() * flow);
        let intake = (tone * (0.35 + 0.65 * d.throttle) + hiss * (0.15 + 0.85 * d.throttle))
            * (0.6 + 0.4 * pressure);

        Out {
            exhaust,
            intake,
            turbo: self.turbo.next(d, &mut self.noise),
        }
    }
}

/// Whistle while the turbines spin, and the blow-off valve venting the
/// boost when the throttle shuts.
struct Turbo {
    spin: f32,
    whistle: [f32; 2],
    whoosh: Svf,
    /// The highest boost lately and the throttle a moment ago.
    recent: f32,
    open: f32,
    /// Seconds since the valve opened, and how much boost it is venting.
    vent: f32,
    vented: f32,
    valve: Svf,
    valve_hp: Svf,
}

impl Turbo {
    fn new() -> Self {
        Self {
            spin: 0.0,
            whistle: [0.0; 2],
            whoosh: Svf::new(1000.0, 1.2),
            recent: 0.0,
            open: 0.0,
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
            let hz = 1900.0 + 5600.0 * self.spin;
            self.whistle[0] = (self.whistle[0] + hz * DT).fract();
            self.whistle[1] = (self.whistle[1] + 1.023 * hz * DT).fract();
            let tone = (TAU * self.whistle[0]).sin() + 0.8 * (TAU * self.whistle[1]).sin();
            sound += tone * self.spin * self.spin * (0.3 + 0.7 * d.throttle) * 0.035;
            sound += self.whoosh.band(noise.next()) * self.spin * d.throttle * 0.08;
        }

        // Shutting the throttle on boost opens the valve.
        self.recent = d.boost.max(self.recent - DT * 2.0);
        if self.open >= 0.3 && d.throttle < 0.3 && self.recent > 0.2 {
            (self.vent, self.vented) = (0.0, self.recent);
        }
        self.open = d.throttle;
        self.vent += DT;
        if self.vent < 2.0 {
            let attack = (self.vent / 0.004).min(1.0);
            let release = exp(-(self.vent - 0.004).max(0.0) / (0.08 + 0.22 * self.vented));
            let flutter =
                1.0 - 0.55 * exp(-self.vent / 0.12) * (0.5 + 0.5 * (TAU * 24.0 * self.vent).sin());
            let air = self.valve.band(self.valve_hp.high(noise.next()));
            sound += air * attack * release * flutter * self.vented * 1.5;
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The exhaust's loudness over 10 ms windows, flat out at `rpm`.
    fn loudness(rpm: f32, limiting: bool) -> Vec<f32> {
        let mut engine = Engine::new();
        let d = Drive {
            rpm,
            throttle: 1.0,
            boost: 1.0,
            limiting,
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

    #[test]
    fn limiter_cuts_in_bursts() {
        let steady = spread(&loudness(6700.0, false));
        let cutting = spread(&loudness(6700.0, true));
        assert!(steady < 1.6 && cutting > 3.0, "{steady} {cutting}");
    }
}
