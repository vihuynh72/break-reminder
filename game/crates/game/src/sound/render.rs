//! Scripted drives rendered to WAV files, to listen to and measure the sound
//! without playing it:
//! `PITSTOP_SOUND_OUT=<dir> cargo test -p pitstop-game sound::render -- --ignored --nocapture`

use super::engine::{EngineVoice, VOICES};
use super::rolling::Road;
use super::*;
use crate::car::Player;
use crate::route;
use pitstop_core::ground::FlatGround;
use pitstop_map::{
    fixtures::shaped_city,
    graph::{RoadClass, RoadGraph},
    index::LaneIndex,
    tile::{tile_of, HeightGrid, LightPole, Tile, Tree, TreeKind},
};
use pitstop_vehicle::{cars::catalogue, coupe90, Assists, Car, Controls};
use std::io::Write;
use std::sync::Arc;
use std::time::Instant;

const STEP: f64 = 1.0 / 60.0;
/// Samples per step.
const PER_STEP: usize = dsp::RATE as usize / 60;
/// The audio device asks for this many samples at once, so the synthesizer
/// hears of the steps finished when each burst starts.
const BURST: usize = super::DEVICE_BUFFER as usize;

/// One step of a recorded drive: what the synthesizer is told.
#[derive(Default)]
struct Step {
    car: synth::Car,
    cues: Vec<Cue>,
    gear: i8,
    frame: Frame,
}

/// Drives a car on flat ground, the script choosing controls from the
/// time and the car's state.
fn record(
    spec: &CarSpec,
    seconds: f64,
    assists: Assists,
    mut script: impl FnMut(f64, &Telemetry) -> Controls,
) -> Vec<Step> {
    let mut car = Car::new(spec.clone(), DVec3::ZERO, 0.0);
    let mut watch = Watch::default();
    let ground = FlatGround(0.0);
    (0..(seconds / STEP) as usize)
        .map(|i| {
            let before = car.telemetry();
            let controls = script(i as f64 * STEP, &before);
            car.step(STEP, &controls, &assists, &ground);
            let now = car.telemetry();
            let mut cues = Vec::new();
            watch.see(spec, &before, &now, controls.throttle, STEP, |c| {
                // As the game leaves out an automatic's lever.
                if !(assists.auto_shift && matches!(c, Cue::Shift(_) | Cue::Gate)) {
                    cues.push(c)
                }
            });
            Step {
                car: watch::car(spec, &now, Road::default()),
                cues,
                gear: now.gear,
                ..Step::default()
            }
        })
        .collect()
}

/// A small city of arterial streets with walks and curbs on flat ground,
/// with trees 9 m tall at `trees` and lamp poles at `poles`, as the car's
/// own tests build it.
fn city(trees: &[DVec3], poles: &[DVec3]) -> (Arc<RoadGraph>, LaneIndex, WorldGround) {
    let mut graph = shaped_city(3);
    for segment in &mut graph.segments {
        segment.class = RoadClass::Arterial;
    }
    let graph = Arc::new(graph);
    let lanes = LaneIndex::new(&graph);
    let mut world = WorldGround::new(graph.clone());
    for (tx, tz) in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
        world.add(&Tile {
            tx,
            tz,
            terrain: HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![0.0; 4],
            },
            buildings: Vec::new(),
            trees: trees
                .iter()
                .filter(|p| tile_of(p.x, p.z) == (tx, tz))
                .map(|&pos| Tree {
                    pos,
                    height: 9.0,
                    crown: 6.0,
                    kind: TreeKind::Broadleaf,
                })
                .collect(),
            lights: poles
                .iter()
                .filter(|p| tile_of(p.x, p.z) == (tx, tz))
                .map(|&pos| LightPole { pos, height: 8.0 })
                .collect(),
            areas: Vec::new(),
            rails: Vec::new(),
        });
    }
    (graph, lanes, world)
}

/// Sets the car rolling at `speed` m/s from `from` toward `dir` in `gear`,
/// holding the line, and records `seconds` of it, braking hard after
/// `brake_after` m.
fn ride(
    (graph, lanes, world): &(Arc<RoadGraph>, LaneIndex, WorldGround),
    from: DVec3,
    dir: DVec3,
    (speed, gear): (f64, i8),
    seconds: f64,
    brake_after: f64,
) -> Vec<Step> {
    let mut player = Player::new(world.settle(from), route::yaw_of(dir));
    player.step(STEP, Controls::default(), world, lanes, graph);
    let cg = player.now.pos + player.now.rot * DVec3::Y * player.spec.cg_height;
    let mass = player.spec.mass;
    player.car.apply_impulse(dir * speed * mass, cg);
    let right = DVec3::new(-dir.z, 0.0, dir.x);
    let mut watch = Watch::default();
    (0..(seconds / STEP) as usize)
        .map(|_| {
            let before = player.now;
            let off = (before.pos - from).dot(right);
            let braking = (before.pos - from).dot(dir) > brake_after;
            let controls = Controls {
                throttle: if braking {
                    0.0
                } else {
                    (0.3 + 0.5 * (speed - before.speed)).clamp(0.0, 1.0)
                },
                brake: f64::from(u8::from(braking)),
                steer: (0.3 * off).clamp(-1.0, 1.0),
                gear: Some(gear),
                ..Default::default()
            };
            player.step(STEP, controls, world, lanes, graph);
            let now = player.now;
            let spec = &player.spec;
            let car = watch::car(spec, &now, Road::default());
            let mut cues = Vec::new();
            watch.see(spec, &before, &now, controls.throttle, STEP, |c| {
                cues.push(c)
            });
            for cue in &mut cues {
                if let Cue::Hit { what, .. } = cue {
                    *what = struck(world, spec, &now);
                }
            }
            Step {
                car,
                cues,
                gear: now.gear,
                ..Step::default()
            }
        })
        .collect()
}

/// Renders a recorded drive and returns the left and right samples and the
/// seconds spent.
fn render(
    steps: &[Step],
    chase: bool,
    spec: &CarSpec,
    voice: &'static EngineVoice,
) -> (Vec<[f32; 2]>, f64) {
    let mut synth = Synth::new(spec.engine.redline_rpm as f32, voice);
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
            let last = &steps[done - 1];
            synth.set(Frame {
                chase,
                pan,
                gain: 1.0,
                ..last.frame
            });
            for (i, step) in steps.iter().enumerate().take(done).skip(sent) {
                let t = (i + 1) as f64 * STEP;
                synth.step(t, step.car);
                for cue in &step.cues {
                    synth.cue(t, *cue);
                }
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
        let r = &s.car;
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

/// Twenty seconds by the key alone in automatic: stand, pull away flat out
/// into third, tap the key five times, hold it, lift, and brake to a stop.
fn tapped(spec: &CarSpec) -> Vec<Step> {
    let assists = Assists {
        auto_shift: true,
        ..Default::default()
    };
    let mut third = None;
    record(spec, 20.5, assists, |t, c| {
        if c.gear == 3 && c.shift_from == 3 {
            third.get_or_insert(t);
        }
        // Seconds since the key was let go for the first tap.
        let since = third.map_or(-1.0, |at| t - at - 1.0);
        let on = match since {
            s if s < 0.0 => t > 1.5,
            s if s < 2.5 => s % 0.5 >= 0.3,
            s => s < 3.5,
        };
        Controls {
            throttle: f64::from(u8::from(on)),
            brake: if since > 6.0 { 0.6 } else { 0.0 },
            ..Default::default()
        }
    })
}

/// Where the WAV files go.
fn folder() -> std::path::PathBuf {
    let dir = std::env::var_os("PITSTOP_SOUND_OUT").expect("set PITSTOP_SOUND_OUT to a folder");
    std::fs::create_dir_all(&dir).unwrap();
    dir.into()
}

#[test]
#[ignore = "writes WAV files; run by hand"]
fn drives() {
    let dir = folder();
    let spec = coupe90();

    // Idle, then flat out through the gears: a second on the limiter in
    // first, then shifts at 6500 rpm to fourth, and a lift at boost.
    let mut up = false;
    let mut limiter = 0.0;
    let gears = record(&spec, 14.0, Assists::default(), move |t, c| {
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
    let lift = record(&spec, 12.0, Assists::default(), move |t, c| {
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
    let corner = record(&spec, 9.0, assists, move |t, c| {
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
    let mut thirty = record(
        &spec,
        30.0,
        Assists::default(),
        cruise(3, 30.0 * 0.44704, 3000.0),
    );
    for step in &mut thirty[1500..1560] {
        step.frame.horn = true;
    }
    let mut seventy = record(
        &spec,
        50.0,
        Assists::default(),
        cruise(6, 70.0 * 0.44704, 3500.0),
    );
    seventy[2700].cues.push(Cue::Hit {
        what: Struck::Car,
        strength: 0.5,
        pan: 0.8,
    });

    // Held still for measuring: two seconds flat out on boost at 4,500 rpm,
    // then two of a hard slide at part throttle.
    let held = |i: usize| Step {
        car: synth::Car {
            rpm: if i < 120 { 4500.0 } else { 3000.0 },
            throttle: if i < 120 { 1.0 } else { 0.3 },
            boost: if i < 120 { 1.0 } else { 0.2 },
            speed: 20.0,
            squeal: if i < 120 { 0.0 } else { 1.0 },
            grounded: 1.0,
            ..synth::Car::default()
        },
        gear: 3,
        ..Step::default()
    };
    let steady: Vec<Step> = (0..240).map(held).collect();

    // Standing at idle: the left signal on for three seconds, the hazards
    // for two, the handbrake pulled up and let off, then the chime.
    let cabin: Vec<Step> = (0..600)
        .map(|i| {
            let t = i as f32 / 60.0;
            let mut cues = Vec::new();
            for (at, cue) in [
                (30, Cue::Switch { stalk: true }),
                (210, Cue::Switch { stalk: true }),
                (240, Cue::Switch { stalk: false }),
                (360, Cue::Switch { stalk: false }),
                (390, Cue::Handbrake(true)),
                (450, Cue::Handbrake(false)),
                (500, Cue::Chime(1.0)),
            ] {
                if at == i {
                    cues.push(cue);
                }
            }
            let flasher = match i {
                30..210 => Some(t - 0.5),
                240..360 => Some(t - 4.0),
                _ => None,
            };
            Step {
                car: synth::Car {
                    rpm: 750.0,
                    grounded: 1.0,
                    ..synth::Car::default()
                },
                cues,
                frame: Frame {
                    flasher,
                    ..Frame::default()
                },
                ..Step::default()
            }
        })
        .collect();

    // Cruising north at 15 m/s: a car overtakes in the lane to the right at
    // 25 m/s, then one comes the other way in the lane to the left.
    let mut voices = [None; traffic::VOICES];
    let passing: Vec<Step> = (0..600)
        .map(|i| {
            let t = i as f64 * STEP;
            let me = DVec3::new(0.0, 0.0, -15.0 * t);
            let north = DVec3::new(0.0, 0.0, -1.0);
            let cars = [
                (1, DVec3::new(3.5, 0.0, 40.0 - 25.0 * t), north, 25.0),
                (2, DVec3::new(-3.5, 0.0, -240.0 + 15.0 * t), -north, 15.0),
            ]
            .map(|(id, pos, ahead, speed)| traffic::Other {
                id,
                pos,
                ahead,
                speed,
                length: 4.7,
            });
            let ear = me + DVec3::new(-0.37, 1.1, 0.0);
            let cars = cars.into_iter();
            let (heard, _) = traffic::hear(ear, DVec3::X, north * 15.0, cars, &mut voices);
            Step {
                car: synth::Car {
                    rpm: 2200.0,
                    throttle: 0.25,
                    boost: 0.05,
                    speed: 15.0,
                    grounded: 1.0,
                    ..synth::Car::default()
                },
                gear: 4,
                frame: Frame {
                    traffic: heard,
                    ..Frame::default()
                },
                ..Step::default()
            }
        })
        .collect();

    // Straight at a curb at 5, 20 and 50 mph: west into the T junction whose
    // walk starts at x = -188, braking once the front wheels are on it.
    const MPH: f64 = 0.44704;
    let plain = city(&[], &[]);
    let curbs = [(5.0, 1), (20.0, 2), (50.0, 3)].map(|(mph, gear)| {
        let (speed, from) = (mph * MPH, DVec3::new(-170.0, 0.0, -61.65));
        let seconds = 18.0 / speed + 2.5;
        ride(&plain, from, DVec3::NEG_X, (speed, gear), seconds, 19.8)
    });
    // A tree at 60 mph and a lamp pole at 40 in the eastbound lane of the
    // street at z = -180.
    let post = DVec3::new(-100.0, 0.0, -178.35);
    let hit = |world, mph: f64| {
        let from = post + DVec3::new(-5.0 - mph * MPH, 0.0, 0.0);
        ride(world, from, DVec3::X, (mph * MPH, 3), 3.0, 1e9)
    };
    let (wood, steel) = (city(&[post], &[]), city(&[], &[post]));
    let (tree, pole) = (hit(&wood, 60.0), hit(&steel, 40.0));

    let runs: [(&str, &[Step]); 13] = [
        ("gears", &gears),
        ("lift", &lift),
        ("corner", &corner),
        ("cruise30", &thirty[thirty.len() - 600..]),
        ("cruise70", &seventy[seventy.len() - 600..]),
        ("steady", &steady),
        ("curb5", &curbs[0]),
        ("curb20", &curbs[1]),
        ("curb50", &curbs[2]),
        ("tree60", &tree),
        ("pole40", &pole),
        ("passing", &passing),
        ("cabin", &cabin),
    ];
    for (name, steps) in runs {
        write_csv(&dir.join(format!("{name}.csv")), steps);
        for (view, chase) in [("seat", false), ("chase", true)] {
            let (samples, spent) = render(steps, chase, &spec, &VOICES[0]);
            let seconds = samples.len() as f64 / f64::from(dsp::RATE);
            println!(
                "{name} {view}: {seconds:.1} s of sound in {:.1} ms, {:.2}% of one core",
                spent * 1e3,
                100.0 * spent / seconds
            );
            write_wav(&dir.join(format!("{name}-{view}.wav")), &samples);
        }
    }
    for entry in catalogue().iter().filter(|e| !e.fixture) {
        let (spec, voice) = (entry.spec(), engine::voice(&entry.voice));
        let steps = tapped(&spec);
        write_csv(&dir.join(format!("tapped-{}.csv", entry.id)), &steps);
        for (view, chase) in [("seat", false), ("chase", true)] {
            let (samples, _) = render(&steps, chase, &spec, voice);
            write_wav(
                &dir.join(format!("tapped-{}-{view}.wav", entry.id)),
                &samples,
            );
        }
    }
}

#[test]
fn tapping_the_key_and_stopping_do_not_bang() {
    let spec = coupe90();
    // From just before the first tap.
    let (sound, _) = render(&tapped(&spec)[480..], false, &spec, &VOICES[0]);
    // Its level above the rumble over each twentieth of a second, dB.
    let mut high = dsp::Svf::new(200.0, 0.7);
    let levels: Vec<f32> = sound
        .chunks(dsp::RATE as usize / 20)
        .map(|w| {
            w.iter()
                .map(|s| high.high(s[0] + s[1]).powi(2))
                .sum::<f32>()
        })
        .map(|power| 10.0 * power.log10())
        .collect();
    let jump = |from: usize, to: usize| {
        let steps = levels[from * 20..to * 20].windows(2);
        steps.map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max)
    };
    let (taps, stop) = (jump(1, 5), jump(7, 12));
    assert!(taps < 8.5, "a tap jumps {taps} dB");
    assert!(stop < 4.5, "slowing to a stop jumps {stop} dB");
}

#[test]
#[ignore = "measures time; run by hand"]
fn cost() {
    // Everything sounding at once: flat out on boost, sliding, horn on,
    // four trucks going by, a pole ringing, both sides on a rumble strip and
    // walls and a bridge around.
    let mut synth = Synth::new(6800.0, &VOICES[0]);
    let car = traffic::Passer {
        gain: 0.3,
        pan: 0.5,
        speed: 15.0,
        closing: 5.0,
        distance: 10.0,
        bulk: 1.0,
    };
    synth.set(Frame {
        horn: true,
        traffic: [car; traffic::VOICES],
        gain: 1.0,
        ..Frame::default()
    });
    synth.step(
        0.0,
        synth::Car {
            rpm: 5000.0,
            throttle: 1.0,
            boost: 1.0,
            speed: 30.0,
            squeal: 0.8,
            grounded: 1.0,
            road: Road {
                strip: [1.0; 2],
                wall: [0.7; 2],
                roof: 0.5,
                away: [4.0, 4.0, 6.0],
                ..Road::default()
            },
        },
    );
    synth.cue(
        0.0,
        Cue::Hit {
            what: Struck::Pole,
            strength: 1.0,
            pan: 0.0,
        },
    );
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
