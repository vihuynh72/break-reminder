//! Scripted drives rendered to WAV files, to listen to and measure the sound
//! without playing it:
//! `PITSTOP_SOUND_OUT=<dir> cargo test -p pitstop-game sound::render -- --ignored --nocapture`

use super::*;
use pitstop_core::ground::FlatGround;
use pitstop_vehicle::{coupe90, Assists, Car, Controls, Telemetry};
use std::io::Write;
use std::time::Instant;

const STEP: f64 = 1.0 / 60.0;
/// Samples per step.
const PER_STEP: usize = dsp::RATE as usize / 60;
/// The audio device asks for this many samples at once, so the synthesizer
/// sees only the newest frame when each burst starts, as measured in the game.
const BURST: usize = super::DEVICE_BUFFER as usize;

/// One step of a recorded drive: what the synthesizer is told.
struct Step {
    frame: Frame,
    cues: Vec<Cue>,
    gear: i8,
}

/// Drives the car on flat ground, the script choosing controls from the
/// time and the car's state.
fn record(
    seconds: f64,
    assists: Assists,
    mut script: impl FnMut(f64, &Telemetry) -> Controls,
) -> Vec<Step> {
    let spec = coupe90();
    let mut car = Car::new(spec.clone(), DVec3::ZERO, 0.0);
    let mut watch = Watch::default();
    let ground = FlatGround(0.0);
    (0..(seconds / STEP) as usize)
        .map(|i| {
            let before = car.telemetry();
            let controls = script(i as f64 * STEP, &before);
            car.step(STEP, &controls, &assists, &ground);
            let now = car.telemetry();
            let mut frame = frame(&spec, &before, &now, &controls, &assists, STEP);
            frame.gain = 1.0;
            let mut cues = Vec::new();
            watch.see(&spec, &before, &now, controls.throttle, STEP, |c| {
                cues.push(c)
            });
            Step {
                frame,
                cues,
                gear: now.gear,
            }
        })
        .collect()
}

/// Renders a recorded drive and returns the left and right samples and the
/// seconds spent.
fn render(steps: &[Step], chase: bool) -> (Vec<[f32; 2]>, f64) {
    let mut synth = Synth::new(coupe90().engine.redline_rpm as f32);
    let total = steps.len() * PER_STEP;
    let mut out = Vec::with_capacity(total);
    let started = Instant::now();
    let mut sent = 0;
    // From the left seat the engine bay is a little to the right, and so are
    // the tailpipes behind; the chase view has the car in the middle.
    let pan = if chase { [0.0; 2] } else { [0.22, 0.16] };
    while out.len() < total {
        // The steps finished by the time this burst is asked for.
        let done = out.len() / PER_STEP;
        if done > sent {
            synth.set(Frame {
                chase,
                pan,
                ..steps[done - 1].frame
            });
            for cue in steps[sent..done].iter().flat_map(|s| &s.cues) {
                synth.cue(*cue);
            }
            sent = done;
        }
        let n = BURST.min(total - out.len());
        out.extend((0..n).map(|_| synth.next()));
    }
    (out, started.elapsed().as_secs_f64())
}

fn write_wav(path: &std::path::Path, samples: &[[f32; 2]]) {
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let bytes = samples.len() as u32 * 4;
    let rate = dsp::RATE as u32;
    f.write_all(b"RIFF").unwrap();
    f.write_all(&(36 + bytes).to_le_bytes()).unwrap();
    f.write_all(b"WAVEfmt ").unwrap();
    // PCM, two channels, the rate, bytes a second and a frame, 16 bits.
    for (v, n) in [
        (16, 4),
        (1, 2),
        (2, 2),
        (rate, 4),
        (rate * 4, 4),
        (4, 2),
        (16, 2),
    ] {
        f.write_all(&u32::to_le_bytes(v)[..n]).unwrap();
    }
    f.write_all(b"data").unwrap();
    f.write_all(&bytes.to_le_bytes()).unwrap();
    for s in samples.iter().flatten() {
        f.write_all(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes())
            .unwrap();
    }
}

/// The frames as a table, for marking up the pictures.
fn write_csv(path: &std::path::Path, steps: &[Step]) {
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    writeln!(f, "t,rpm,throttle,boost,speed,squeal,gear,cues").unwrap();
    for (i, s) in steps.iter().enumerate() {
        let r = &s.frame;
        let cues = s.cues.iter().map(|c| format!("{c:?}")).collect::<Vec<_>>();
        writeln!(
            f,
            "{:.4},{:.0},{:.2},{:.2},{:.2},{:.3},{},{}",
            i as f64 * STEP,
            r.rpm,
            r.throttle,
            r.boost,
            r.speed,
            r.squeal,
            s.gear,
            cues.join(" ")
        )
        .unwrap();
    }
}

/// Holds `speed` m/s in `gear` once there, shifting up at `shift` rpm on the way.
fn cruise(gear: i8, speed: f64, shift: f64) -> impl FnMut(f64, &Telemetry) -> Controls {
    let (mut integral, mut arrived, mut up) = (0.3, false, false);
    move |_, t| {
        let error = speed - t.speed;
        arrived |= t.gear == gear && error < 0.5;
        let throttle = if arrived {
            integral = (integral + error * STEP * 0.1).clamp(0.0, 1.0);
            (0.3 * error + integral).clamp(0.0, 1.0)
        } else {
            0.6
        };
        up = !up && t.gear < gear && t.gear == t.shift_from && t.rpm > shift;
        Controls {
            throttle,
            gear: Some(1),
            shift_up: up,
            ..Default::default()
        }
    }
}

#[test]
#[ignore = "writes WAV files; run by hand"]
fn drives() {
    let Some(dir) = std::env::var_os("PITSTOP_SOUND_OUT").map(std::path::PathBuf::from) else {
        panic!("set PITSTOP_SOUND_OUT to a folder");
    };
    std::fs::create_dir_all(&dir).unwrap();

    // Idle, then flat out through the gears: a second on the limiter in
    // first, then shifts at 6500 rpm to fourth, and a lift at boost.
    let mut up = false;
    let mut limiter = 0.0;
    let gears = record(14.0, Assists::default(), move |t, c| {
        let mut controls = Controls {
            gear: (t > 1.5).then_some(1),
            throttle: f64::from(u8::from(t > 1.6)),
            ..Default::default()
        };
        if c.gear == 1 && c.rpm > 6600.0 {
            limiter += STEP;
        }
        let ready = c.gear == c.shift_from && c.rpm > 6500.0 && (c.gear > 1 || limiter > 1.0);
        up = !up && ready && c.gear < 4;
        controls.shift_up = up;
        if c.gear == 4 && c.rpm > 6000.0 || t > 11.0 {
            controls.throttle = 0.0;
        }
        controls
    });

    // Pull in third, lift on boost, pull again, lift.
    let mut up = false;
    let lift = record(12.0, Assists::default(), move |t, c| {
        up = !up && c.gear < 3 && c.gear == c.shift_from && c.rpm > 4500.0;
        let on = !(5.0..6.5).contains(&t) && t < 8.5;
        Controls {
            gear: Some(1),
            throttle: f64::from(u8::from(on)),
            shift_up: up,
            ..Default::default()
        }
    });

    // Up to 20 m/s in second, then full lock with no steering help.
    let mut up = false;
    let assists = Assists {
        steering: false,
        ..Default::default()
    };
    let corner = record(9.0, assists, move |t, c| {
        up = !up && c.gear < 2 && c.gear == c.shift_from && c.rpm > 4000.0;
        let turning = t > 4.5 && t < 7.5;
        Controls {
            gear: Some(1),
            throttle: if turning {
                0.5
            } else if c.speed < 20.0 {
                0.7
            } else {
                0.2
            },
            steer: f64::from(u8::from(turning)),
            shift_up: up,
            ..Default::default()
        }
    });

    // Steady cruising, with a second on the horn at 30 mph and a knock from
    // traffic at 70.
    let mut thirty = record(30.0, Assists::default(), cruise(3, 30.0 * 0.44704, 3000.0));
    for step in &mut thirty[1500..1560] {
        step.frame.horn = true;
    }
    let mut seventy = record(50.0, Assists::default(), cruise(6, 70.0 * 0.44704, 3500.0));
    seventy[2700].cues.push(Cue::Hit {
        what: Struck::Car,
        strength: 0.5,
        pan: 0.8,
    });

    // Held still for measuring: two seconds flat out on boost at 4,500 rpm,
    // then two of a hard slide at part throttle.
    let held = |i: usize| Step {
        frame: Frame {
            rpm: if i < 120 { 4500.0 } else { 3000.0 },
            throttle: if i < 120 { 1.0 } else { 0.3 },
            boost: if i < 120 { 1.0 } else { 0.2 },
            speed: 20.0,
            squeal: if i < 120 { 0.0 } else { 1.0 },
            grounded: 1.0,
            gain: 1.0,
            ..Frame::default()
        },
        cues: Vec::new(),
        gear: 3,
    };
    let steady: Vec<Step> = (0..240).map(held).collect();

    let runs: [(&str, &[Step]); 6] = [
        ("gears", &gears),
        ("lift", &lift),
        ("corner", &corner),
        ("cruise30", &thirty[thirty.len() - 600..]),
        ("cruise70", &seventy[seventy.len() - 600..]),
        ("steady", &steady),
    ];
    for (name, steps) in runs {
        write_csv(&dir.join(format!("{name}.csv")), steps);
        for (view, chase) in [("seat", false), ("chase", true)] {
            let (samples, spent) = render(steps, chase);
            let seconds = samples.len() as f64 / f64::from(dsp::RATE);
            println!(
                "{name} {view}: {seconds:.1} s of sound in {:.1} ms, {:.2}% of one core",
                spent * 1e3,
                100.0 * spent / seconds
            );
            write_wav(&dir.join(format!("{name}-{view}.wav")), &samples);
        }
    }
}

#[test]
#[ignore = "measures time; run by hand"]
fn cost() {
    // Everything sounding at once: flat out on boost, sliding, horn on.
    let mut synth = Synth::new(6800.0);
    synth.set(Frame {
        rpm: 5000.0,
        throttle: 1.0,
        boost: 1.0,
        speed: 30.0,
        squeal: 0.8,
        grounded: 1.0,
        horn: true,
        gain: 1.0,
        ..Frame::default()
    });
    let seconds = 60.0;
    let started = Instant::now();
    let sum: f32 = (0..(seconds * dsp::RATE) as usize)
        .map(|_| synth.next()[0])
        .sum();
    let spent = started.elapsed().as_secs_f32();
    println!(
        "{seconds} s of sound in {spent:.3} s: {:.2}% of one core ({sum})",
        100.0 * spent / seconds
    );
}
