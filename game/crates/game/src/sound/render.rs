//! Scripted drives rendered to WAV files, to listen to and measure the sound
//! without playing it:
//! `PITSTOP_SOUND_OUT=<dir> cargo test -p pitstop-game sound::render -- --ignored --nocapture`

use super::engine::{EngineVoice, VOICES};
use super::rolling::Road;
use super::rubber::{Axle, Rubber};
use super::*;
use crate::autodrive::Autodrive;
use crate::car::Player;
use crate::ground::TileGround;
use crate::route;
use crate::world::{posts, source, TileIndex};
use pitstop_core::{geo::to_local, ground::FlatGround};
use pitstop_map::{
    fixtures::shaped_city,
    graph::{Lane, LaneKind, RoadClass, RoadGraph},
    ground::TilePlanner,
    index::LaneIndex,
    tile::{tile_of, HeightGrid, LightPole, Tile, Tree, TreeKind},
};
use pitstop_traffic::{TrafficConfig, TrafficSim};
use pitstop_vehicle::{cars::catalogue, coupe90, Assists, Car, Controls, Level};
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
            let heard = watch.car(spec, &now, controls.throttle, Road::default(), STEP);
            let mut cues = Vec::new();
            watch.see(spec, &before, &now, controls.throttle, STEP, |c| {
                // As the game leaves out an automatic's lever.
                if !(assists.auto_shift && matches!(c, Cue::Shift(_) | Cue::Gate)) {
                    cues.push(c)
                }
            });
            Step {
                car: heard,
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
            let car = watch.car(spec, &now, controls.throttle, Road::default(), STEP);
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
    writeln!(f, "t,rpm,throttle,boost,speed,cut,front,rear,gear,cues").unwrap();
    for (i, s) in steps.iter().enumerate() {
        let r = &s.car;
        let cues = s.cues.iter().map(|c| format!("{c:?}")).collect::<Vec<_>>();
        writeln!(
            f,
            "{:.4},{:.0},{:.2},{:.2},{:.2},{:.0},{:.2},{:.2},{},{}",
            i as f64 * STEP,
            r.rpm,
            r.throttle,
            r.boost,
            r.speed,
            r.cut,
            r.axles[0].slip,
            r.axles[1].slip,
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

/// Both tires of an axle sliding past their grip.
const SLIDE: Axle = Axle {
    slip: 1.4,
    slide: 5.0,
    load: 1.0,
    grass: 0.0,
    side: 0.0,
    locked: 0.0,
};

/// How loud a sound is over the 20 ms from each millisecond on, dB.
fn loudness(sound: &[[f32; 2]]) -> Vec<f32> {
    // Near enough what the ear makes of low notes.
    let mut ears = [dsp::Svf::new(300.0, 0.5); 2];
    let mut sums = vec![0.0];
    for sample in sound {
        let heard = ears.iter_mut().zip(sample).map(|(ear, s)| ear.high(*s));
        let power: f32 = heard.map(|s| s * s).sum();
        sums.push(sums[sums.len() - 1] + f64::from(power));
    }
    let (ms, window) = (dsp::RATE as usize / 1000, dsp::RATE as usize / 50);
    let power = sums
        .windows(window + 1)
        .step_by(ms)
        .map(|w| w[window] - w[0]);
    power
        .map(|p| 10.0 * (p / window as f64 + 1e-12).log10() as f32)
        .collect()
}

/// How loud `car` is, just as it is, dB.
fn level(car: synth::Car, chase: bool, spec: &CarSpec, voice: &'static EngineVoice) -> f32 {
    let step = |_| Step {
        car,
        ..Step::default()
    };
    let steps: Vec<Step> = (0..120).map(step).collect();
    let levels = &loudness(&render(&steps, chase, spec, voice).0)[1000..];
    levels.iter().sum::<f32>() / levels.len() as f32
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
            axles: if i < 120 {
                [Axle::default(); 2]
            } else {
                [SLIDE; 2]
            },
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

/// How far a drive's level above the rumble jumps from one twentieth of a
/// second to the next, dB.
fn jumps(steps: &[Step], chase: bool, spec: &CarSpec, voice: &'static EngineVoice) -> Vec<f32> {
    let (sound, _) = render(steps, chase, spec, voice);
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
    levels.windows(2).map(|w| (w[1] - w[0]).abs()).collect()
}

#[test]
fn tapping_the_key_changing_gear_and_stopping_do_not_bang() {
    let most = |jumps: &[f32]| jumps.iter().copied().fold(0.0, f32::max);
    let spec = coupe90();
    // From just before the first tap.
    let first = jumps(&tapped(&spec)[480..], false, &spec, &VOICES[0]);
    let (taps, stop) = (most(&first[20..100]), most(&first[140..239]));
    assert!(taps < 8.5, "a tap jumps {taps} dB");
    assert!(stop < 4.5, "slowing to a stop jumps {stop} dB");
    // No turbo fills the gaps in this one, which are plainest from behind.
    let entry = catalogue().iter().find(|e| e.id == "roadster90").unwrap();
    let spec = entry.spec();
    let steps = tapped(&spec);
    // Up to the lift from the last pull of half a second, which pops.
    let pulls = |w: &[Step]| w.iter().all(|s| s.car.throttle > 0.5);
    let lift = steps.windows(30).enumerate().filter(|(_, w)| pulls(w));
    let lift = lift.last().unwrap().0 / 3 + 9;
    let gears = jumps(&steps, true, &spec, engine::voice(&entry.voice));
    let gears = most(&gears[70..lift]);
    assert!(gears < 8.8, "a gear change jumps {gears} dB");
}

#[test]
fn an_upshift_with_the_foot_down_leaves_no_hole() {
    let auto = Assists::at(Level::Street);
    for entry in catalogue().iter().filter(|e| !e.fixture) {
        let (spec, voice) = (entry.spec(), engine::voice(&entry.voice));
        let steps = record(&spec, 24.0, auto, |t, _| Controls {
            throttle: f64::from(u8::from(t > 1.0)),
            ..Default::default()
        });
        let cut = |i: &usize| steps[*i].car.cut > steps[i - 1].car.cut;
        let ups: Vec<usize> = (1..steps.len()).filter(cut).collect();
        assert!(ups.len() >= 3, "{}: {} upshifts", entry.id, ups.len());
        for chase in [false, true] {
            let levels = loudness(&render(&steps, chase, &spec, voice).0);
            for (k, at) in ups.iter().map(|i| i * 1000 / 60).enumerate() {
                let mut before = levels[at - 300..at - 40].to_vec();
                before.sort_by(f32::total_cmp);
                let under: Vec<f32> = levels[at..at + 700]
                    .iter()
                    .map(|l| l - before[before.len() / 2])
                    .collect();
                let holes = under.split(|l| *l > -6.0).map(<[f32]>::len);
                let (hole, last) = (holes.max().unwrap(), &under[60..160]);
                let dip = last.iter().sum::<f32>() / last.len() as f32;
                let which = format!("{} chase {chase} at {at} ms", entry.id);
                assert!(hole <= 60, "{which}: 6 dB down for {hole} ms");
                // It is still heard to change gear; at speed the wind hides that.
                assert!(
                    k > 1 || (-6.0..-2.0).contains(&dip),
                    "{which}: dips {dip} dB"
                );
            }
        }
    }
}

#[test]
fn a_lift_takes_about_12_db_off_every_engine() {
    for entry in catalogue().iter().filter(|e| !e.fixture) {
        let (spec, voice) = (entry.spec(), engine::voice(&entry.voice));
        // Two seconds flat out, then the second after the lift.
        let drops = [3300.0, 4500.0, 5500.0].map(|rpm| {
            let step = |i| {
                let open = f32::from(u8::from(i < 120));
                let boost = if voice.turbo.is_some() { open } else { 0.0 };
                Step {
                    car: synth::Car {
                        rpm,
                        throttle: open,
                        boost,
                        ..synth::Car::default()
                    },
                    ..Step::default()
                }
            };
            let steps: Vec<Step> = (0..180).map(step).collect();
            let levels = loudness(&render(&steps, true, &spec, voice).0);
            let middle = |range: std::ops::Range<usize>| {
                let mut some = levels[range].to_vec();
                some.sort_by(f32::total_cmp);
                some[some.len() / 2]
            };
            middle(1000..2000) - middle(2300..2950)
        });
        let within = drops.iter().all(|d| (7.0..16.0).contains(d));
        assert!(within, "{}: {drops:?}", entry.id);
    }
}

#[test]
fn a_corner_held_on_the_key_only_scrubs() {
    // How loud an axle is, just as it is, dB.
    let loud = |mut tires: Rubber, axle: &Axle| {
        let sound: Vec<[f32; 2]> = (0..dsp::RATE as u32)
            .map(|i| {
                if i.is_multiple_of(dsp::BLOCK) {
                    tires.retune(axle);
                }
                [tires.next(); 2]
            })
            .collect();
        let levels = &loudness(&sound)[500..];
        levels.iter().sum::<f32>() / levels.len() as f32
    };
    let auto = Assists::at(Level::Street);
    for entry in catalogue().iter().filter(|e| !e.fixture) {
        for speed in [13.0, 27.0] {
            let steps = record(&entry.spec(), 30.0, auto, |t, c| Controls {
                throttle: f64::from(u8::from(c.speed < speed)),
                steer: f64::from(u8::from(t > 27.0)),
                ..Default::default()
            });
            let held = steps[steps.len() - 1].car.axles;
            let which = format!("{} at {speed} m/s: {held:?}", entry.id);
            assert!(held[0].slip > 0.75, "{which}");
            for (k, axle) in held.iter().enumerate() {
                let tires = || Rubber::pair().into_iter().nth(k).unwrap();
                let slides = Axle {
                    slip: 1.5,
                    slide: 1.5 * axle.slide / axle.slip,
                    ..*axle
                };
                let under = loud(tires(), axle) - loud(tires(), &slides);
                assert!(under < -10.0, "{which}: {under} dB under a slide");
            }
        }
    }
}

#[test]
fn flat_out_the_engine_stays_over_the_wind() {
    let pulls = |rpm: f32| synth::Car {
        rpm,
        throttle: 1.0,
        ..synth::Car::default()
    };
    let rolls = |speed: f32| synth::Car {
        speed,
        grounded: 1.0,
        // The engine itself taken out, but not what it leaves of the wind.
        ..pulls(0.0)
    };
    for entry in catalogue().iter().filter(|e| !e.fixture) {
        let (spec, voice) = (entry.spec(), engine::voice(&entry.voice));
        for chase in [false, true] {
            let level = |car| level(car, chase, &spec, voice);
            let flat_out = level(synth::Car {
                boost: f32::from(u8::from(voice.turbo.is_some())),
                ..pulls(6000.0)
            });
            let wind = [20.0, 40.0, 60.0, 80.0].map(|speed| level(rolls(speed)));
            let over = wind.map(|w| flat_out - w);
            let which = format!("{} chase {chase}", entry.id);
            assert!(
                over.iter().all(|o| *o > 6.0),
                "{which}: over it by {over:?}"
            );
            // Up to 90 mph it grows with the speed, beyond that only in pitch.
            assert!(wind[1] > wind[0] + 8.0, "{which}: {wind:?}");
            assert!(wind[3] < wind[1] + 4.0, "{which}: {wind:?}");
        }
    }
}

#[test]
fn a_crash_sounds_as_hard_as_it_is() {
    let (spec, voice) = (coupe90(), &VOICES[0]);
    // Against a wall at these speeds, mph, standing still after it.
    let loudest = [5.0, 10.0, 30.0, 60.0, 80.0].map(|mph: f64| {
        let mut steps: Vec<Step> = (0..60).map(|_| Step::default()).collect();
        steps[20].cues.push(Cue::Hit {
            what: Struck::Wall,
            strength: watch::force(mph * 0.44704),
            pan: 0.0,
        });
        let levels = loudness(&render(&steps, true, &spec, voice).0);
        levels.into_iter().fold(f32::MIN, f32::max)
    });
    let steps: Vec<f32> = loudest.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(steps[..3].iter().all(|s| *s > 3.0), "{loudest:?}");
    assert!(
        steps[3] > 0.5 && loudest[4] > loudest[0] + 18.0,
        "{loudest:?}"
    );
}

/// A place to listen at for a minute: where, latitude and longitude, whether
/// the car drives the freeway there in the lane nearest a sound wall or stands at
/// the curb, the hour, the sun's height, degrees, the day of the year, and
/// when a plane goes by, s.
type Stay = (&'static str, [f64; 2], bool, f32, f32, f32, Option<f64>);

const STAYS: [Stay; 6] = [
    (
        "downtown-noon",
        [37.33618, -121.88996],
        false,
        12.0,
        29.0,
        356.0,
        Some(30.0),
    ),
    (
        "freeway-65-wall",
        [37.35300, -121.86300],
        true,
        14.0,
        22.0,
        356.0,
        None,
    ),
    (
        "homes-19",
        [37.30450, -121.89350],
        false,
        19.0,
        -26.0,
        356.0,
        None,
    ),
    (
        "downtown-evening",
        [37.33640, -121.89430],
        false,
        20.0,
        -37.0,
        356.0,
        None,
    ),
    (
        "homes-august-night",
        [37.30450, -121.89350],
        false,
        21.5,
        -20.0,
        225.0,
        None,
    ),
    (
        "homes-morning",
        [37.30450, -121.89350],
        false,
        7.5,
        12.0,
        110.0,
        None,
    ),
];

/// Real places of the map at `PITSTOP_PACK` with the traffic of the hour,
/// heard by way of what the game itself listens with.
#[test]
#[ignore = "reads a whole map and writes WAV files; run by hand"]
fn stays() {
    let dir = folder();
    let source = source(Some(std::env::var("PITSTOP_PACK").unwrap().as_ref())).unwrap();
    let graph = source.graph();
    let (lanes, index) = (LaneIndex::new(&graph), TileIndex::new(&graph));
    let planner = TilePlanner::new(graph.clone());
    let mut world = WorldGround::new(graph.clone());
    let mut tiles = Tiles::default();
    let mut sim = TrafficSim::new(graph.clone(), TrafficConfig::default());
    let load = |at: DVec3, tiles: &mut Tiles, world: &mut WorldGround| {
        let (tx, tz) = tile_of(at.x, at.z);
        for id in (tx - 1..=tx + 1).flat_map(|x| (tz - 1..=tz + 1).map(move |z| (x, z))) {
            if tiles.0.contains_key(&id) {
                continue;
            }
            if let Some(mut tile) = source.tile(id.0, id.1) {
                let beside = index.roadside(&graph, &mut tile).solids();
                let part = planner.part(&tile);
                let posts = posts(&tile, &graph, &index);
                world.file(TileGround::build(part, &graph, &tile, posts, beside));
                tiles.0.insert(id, Arc::new(tile));
            }
        }
    };
    let flat = |p: DVec3| DVec2::new(p.x, p.z);
    // Whether a lane leads nowhere but on along the freeway for a minute.
    let goes_on = |lane: &Lane| {
        let (mut lane, mut left) = (lane, 2_300.0);
        while left > 0.0 {
            let on = &graph.segments[lane.segment as usize];
            let [only] = lane.outgoing[..] else {
                return false;
            };
            if on.class != RoadClass::Motorway {
                return false;
            }
            left -= lane.length;
            lane = &graph.lanes[graph.connections[only as usize].to as usize];
        }
        true
    };
    for (name, [lat, lon], drives, hour, height, day, plane) in STAYS {
        let there = to_local(lat, lon);
        load(DVec3::new(there.x, 0.0, there.y), &mut tiles, &mut world);
        // The middle of the lane to be in: on the freeway the one nearest a
        // wall, else the nearest.
        let middle = |l: &Lane| route::at(&l.path, f64::from(l.length) / 2.0);
        let (at, along) = graph
            .lanes
            .iter()
            .filter(|l| l.kind == LaneKind::Drive)
            .filter(|l| {
                let on = &graph.segments[l.segment as usize];
                match drives {
                    true => on.route == "US 101" && goes_on(l),
                    false => {
                        let street = [
                            RoadClass::Arterial,
                            RoadClass::Collector,
                            RoadClass::Residential,
                        ];
                        street.contains(&on.class) && l.length > 30.0
                    }
                }
            })
            .map(middle)
            .filter(|(p, _)| flat(*p).distance(there) < 700.0)
            .filter(|(p, _)| world.ground.overhead(p.x, p.z, p.y).is_none())
            .min_by_key(|(p, _)| {
                let wall = || {
                    let walls = world.walls_near(p.x, p.z, 14.0).into_iter();
                    // A sound wall, not a barrier or the rail of a bridge
                    // over the lane.
                    let walls = walls.filter(|w| w.meets(p.y) && w.top > p.y + 2.5);
                    let away = walls.map(|w| w.nearest(flat(*p)).distance(flat(*p)));
                    away.map(|d| (d * 1e3) as u64).min().unwrap_or(u64::MAX)
                };
                let near = (flat(*p).distance(there) * 1e3) as u64;
                if drives {
                    (wall(), near)
                } else {
                    (0, near)
                }
            })
            .expect("a road there");
        let right = along.cross(DVec3::Y).normalize();
        let curb = if drives { 0.0 } else { 2.6 };
        let mut player = Player::new(world.settle(at + right * curb), route::yaw_of(along));
        // A car just made would leave the freeway for the nearest street.
        player.arrived = drives;
        player.assists.auto_shift = true;
        let (mut auto, mut watch) = (Autodrive::new(drives), Watch::default());
        let mut around = Around::new(&graph, day);
        let sun = Vec3::Y;
        let day = Daytime { hour, sun, height };
        for k in 0..1200 {
            sim.step(
                STEP,
                f64::from(k) * STEP,
                hour,
                &player.observe(&Switches::default()),
            );
        }
        if drives {
            player.step(STEP, Controls::default(), &world, &lanes, &graph);
            let cg = player.now.pos + player.now.rot * DVec3::Y * player.spec.cg_height;
            let push = along * 29.0 * player.spec.mass;
            player.car.apply_impulse(push, cg);
        }
        let mut steps = Vec::new();
        // Ten seconds to settle, then the minute.
        for k in 0..(70.0 / STEP) as usize {
            let t = 20.0 + k as f64 * STEP;
            load(player.now.pos, &mut tiles, &mut world);
            auto.see(&player, sim.vehicles(), &world, &graph, t);
            let controls = if drives {
                auto.drive(&player, &graph, &lanes)
            } else {
                Controls::default()
            };
            let before = player.now;
            player.step(STEP, controls, &world, &lanes, &graph);
            let now = player.now;
            sim.step(STEP, t, hour, &player.observe(&Switches::default()));
            let step = (&player.spec, &now, STEP);
            let (road, joint) = around.roadside.read(step, &world, &lanes, &graph);
            let mut cues: Vec<Cue> = joint.into_iter().collect();
            let car = watch.car(&player.spec, &now, controls.throttle, road, STEP);
            watch.see(
                &player.spec,
                &before,
                &now,
                controls.throttle,
                STEP,
                |cue| {
                    if !matches!(cue, Cue::Shift(_) | Cue::Gate) {
                        cues.push(cue);
                    }
                },
            );
            let ear = Ear {
                at: now.pos + now.rot * DVec3::new(-0.37, 1.1, 0.0),
                right: now.rot * DVec3::X,
            };
            // Down the last kilometers to the airport's runway, as `aircraft`
            // has it.
            let jet = plane.map(|passes| {
                let way = DVec3::new(-0.6570, 0.0, -0.7539);
                let end = DVec3::new(-2901.1, 32.4, -2361.6);
                let along = (ear.at - end).dot(way) + 72.0 * (t - 30.0 - passes);
                end + (way - DVec3::Y * 0.0524) * along
            });
            let frame = around.hear(
                &ear,
                now.vel,
                sim.vehicles(),
                (&tiles, &day),
                jet.into_iter(),
                STEP,
            );
            steps.push(Step {
                car,
                cues,
                gear: now.gear,
                frame,
            });
        }
        let kept = &steps[600..];
        let share =
            |f: &dyn Fn(&Step) -> bool| 100 * kept.iter().filter(|s| f(s)).count() / kept.len();
        let most = |f: &dyn Fn(&Step) -> f32| kept.iter().map(f).fold(0.0, f32::max);
        println!(
            "{name}: {:.0} to {:.0} mph, a wall {}% of the time, at most {:.2}, under a bridge \
             {}%, a car heard {}%, a plane at most {:.2}, {:?}",
            kept.iter().map(|s| s.car.speed).fold(f32::MAX, f32::min) / 0.44704,
            most(&|s| s.car.speed) / 0.44704,
            share(&|s| s.car.road.wall != [0.0; 2]),
            most(&|s| s.car.road.wall[0].max(s.car.road.wall[1])),
            share(&|s| s.car.road.roof > 0.0),
            share(&|s| s.frame.traffic.iter().any(|p| p.gain > 0.05)),
            most(&|s| s.frame.jet.gain),
            kept[0].frame.air
        );
        write_csv(&dir.join(format!("{name}.csv")), kept);
        let voice = engine::voice(&player.entry.voice);
        for (view, chase) in [("seat", false), ("chase", true)] {
            let (samples, _) = render(&steps, chase, &player.spec, voice);
            write_wav(
                &dir.join(format!("{name}-{view}.wav")),
                &samples[600 * PER_STEP..],
            );
        }
    }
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
            cut: 0.0,
            axles: [SLIDE; 2],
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
