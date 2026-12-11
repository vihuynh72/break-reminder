//! What the synthesizer hears of the car: a frame of its state after each
//! step, and one-off cues for gear changes and hits.

use super::dsp::smoothstep;
use super::synth::{Cue, Frame};
use bevy::math::DVec3;
use pitstop_vehicle::{Assists, CarSpec, Controls, Telemetry};

/// A change of velocity over one step beyond this is a hit, m/s².
const HIT: f64 = 30.0;

/// What the synthesizer needs from the car's last step, `dt` seconds long.
pub fn frame(
    spec: &CarSpec,
    before: &Telemetry,
    now: &Telemetry,
    controls: &Controls,
    assists: &Assists,
    dt: f64,
) -> Frame {
    // The automatic clutch shuts the throttle while the lever moves.
    let shifting = now.shift_progress > 0.0 || now.gear != now.shift_from;
    let throttle = if now.stalled || (shifting && assists.auto_clutch) {
        0.0
    } else {
        controls.throttle.clamp(0.0, 1.0)
    };
    let mut squeal = 0.0;
    for (i, w) in now.wheels.iter().enumerate().filter(|(_, w)| w.contact) {
        let tire = if i < 2 {
            &spec.front.tire
        } else {
            &spec.rear.tire
        };
        let sideways = w.slip_angle.tan() / tire.peak_angle;
        let combined = sideways.hypot(w.slip_ratio / tire.peak_slip) as f32;
        let along = now.speed * w.slip_angle.cos();
        let slide = (w.omega * tire.radius - along).hypot(now.speed * w.slip_angle.sin()) as f32;
        let load = (w.load / tire.nominal_load).min(1.5) as f32;
        squeal += smoothstep(0.8, 1.8, combined) * smoothstep(0.8, 4.0, slide) * load / 2.0;
    }
    let grounded = now.wheels.iter().filter(|w| w.contact).count() as f32 / 4.0;
    Frame {
        rpm: now.rpm as f32,
        rpm_rate: ((now.rpm - before.rpm) / dt) as f32,
        throttle: throttle as f32,
        boost: (now.boost / spec.turbo.max_boost_bar) as f32,
        speed: now.speed as f32,
        squeal,
        grounded,
        ..Frame::default()
    }
}

/// Finds gear changes and hits in the car's steps.
#[derive(Default)]
pub struct Watch {
    last: Option<Telemetry>,
    shifting: bool,
    /// Seconds before another hit can sound.
    quiet: f64,
}

impl Watch {
    pub fn see(
        &mut self,
        before: &Telemetry,
        now: &Telemetry,
        throttle: f64,
        dt: f64,
        mut send: impl FnMut(Cue),
    ) {
        // Frames can come faster than steps; each step is seen once.
        let Some(last) = self.last.replace(*now) else {
            return;
        };
        if last == *now {
            return;
        }
        self.quiet -= dt;
        if now.gear != last.gear {
            send(Cue::Shift(1.0));
        }
        let shifting = now.shift_progress > 0.0 || now.gear != now.shift_from;
        if self.shifting && !shifting && now.gear != 0 {
            send(Cue::Clunk((0.4 + 0.6 * throttle) as f32));
        }
        self.shifting = shifting;
        let change = now.vel - before.vel;
        let jolt = change.length() / dt;
        if jolt > HIT && self.quiet <= 0.0 {
            self.quiet = 0.25;
            // What was hit pushed the car away from it.
            let side = -change.normalize().dot(now.rot * DVec3::X);
            send(Cue::Hit {
                strength: ((jolt - HIT) / 250.0).min(1.0) as f32,
                pan: side as f32,
            });
        }
    }
}
