//! Engine, tire, road and wind sound, made in code from the car's state after each
//! step and played as one endless stream straight to the sound device, with
//! a short buffer. Each step is sent with its time on the fixed clock, and
//! the synthesizer plays them back evenly (see `playhead`), however the
//! frames that carry them are spaced. Other parts of the game ask for a
//! horn or a hit with `SoundCue`.

mod dsp;
pub(crate) mod engine;
mod jet;
mod knock;
mod outdoors;
mod place;
mod playhead;
#[cfg(test)]
mod render;
mod road;
mod rolling;
mod rubber;
mod street;
mod synth;
mod tap;
mod traffic;
mod watch;

use crate::camera::View;
use crate::car::{Lanes, Player};
use crate::clock::Daytime;
use crate::ground::WorldGround;
use crate::input::Switches;
use crate::ipc::Received;
use crate::menu::Menu;
use crate::origin::{OriginFocus, WorldPos};
use crate::session::{Phase, Session, FADE};
use crate::step::Step;
use crate::traffic_view::Traffic;
use crate::world::{aircraft::Plane, Tiles};
use crate::Args;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
    window::PrimaryWindow,
};
use jet::Jet;
use knock::Struck;
use pitstop_core::ipc::ToGame;
use pitstop_map::graph::RoadGraph;
use pitstop_traffic::Vehicle;
use pitstop_vehicle::{CarSpec, Controls, Telemetry};
use place::Place;
use road::Roadside;
use rodio::{cpal::BufferSize, ChannelCount, DeviceSinkBuilder, Sample, SampleRate, Source};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use synth::{Car, Cue, Frame, Synth};
use watch::Watch;

/// A sound somewhere in the world, such as another car's horn or a crash
/// between two cars, or the dashboard's chime: write one as a message.
/// Nearer is louder.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct SoundCue {
    pub at: DVec3,
    pub kind: CueKind,
    /// 0 to 1.
    pub strength: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CueKind {
    Horn {
        seconds: f32,
    },
    Hit,
    /// A soft two-note chime from the dashboard, as before a turn; heard
    /// at `strength` wherever `at` is.
    Chime,
}

/// Cue strength halves this far from the car, m.
const HALF_DISTANCE: f64 = 12.0;
/// How loud a freeway close by is among the rest of the traffic.
const HUM: f32 = 0.27;
/// A post or wall this close to the car's box when it is jolted is what it
/// hit, looked for this far from its middle, m.
const TOUCH: f64 = 0.6;
const REACH: f64 = 6.0;
/// Samples the device asks for at a time: 11 ms at 48 kHz, which rides out
/// the audio thread being woken a few ms late on a busy machine.
const DEVICE_BUFFER: u32 = 512;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<SoundCue>()
            .add_plugins(tap::TapPlugin)
            .init_resource::<Stepped>()
            .add_systems(Startup, start)
            .add_systems(
                FixedPostUpdate,
                remember.in_set(Step::Tell).run_if(resource_exists::<Feed>),
            )
            .add_systems(Update, feed.run_if(resource_exists::<Feed>));
    }
}

enum Packet {
    /// The car after a step, at its time on the fixed clock, s.
    Step(f64, Car),
    Frame(Frame),
    /// A one-off sound, at a time on the fixed clock, s.
    Cue(f64, Cue),
    /// The synthesizer for another car, which takes over the stream.
    Voice(Box<Synth>),
}

/// The car's steps since the last frame: the time each ended on the fixed
/// clock, the car before and after it, and its controls.
#[derive(Resource, Default)]
struct Stepped(Vec<(f64, Telemetry, Telemetry, Controls)>);

/// Steps kept for a frame that is long in coming: a few seconds.
const STEPS_KEPT: usize = 240;

fn remember(time: Res<Time>, player: Res<Player>, mut stepped: ResMut<Stepped>) {
    if stepped.0.len() == STEPS_KEPT {
        stepped.0.remove(0);
    }
    let p = &*player;
    stepped
        .0
        .push((time.elapsed_secs_f64(), p.before, p.now, p.controls));
}

/// The game's end of the stream.
#[derive(Resource)]
struct Feed {
    tx: SyncSender<Packet>,
    volume: f32,
    watch: Watch,
    /// The car the stream is voiced for, and its engine's voice.
    car: &'static str,
    engine: &'static engine::EngineVoice,
    /// The newest step's time on the fixed clock, s.
    newest: f64,
    /// The switches and the handbrake as last heard, and when the lamps'
    /// flasher came on by the game's clock, s.
    switches: Switches,
    handbrake: bool,
    flasher: Option<f32>,
    /// Plays out of sight, for the tap.
    tapping: bool,
    around: Around,
}

/// What is heard around the car, kept from frame to frame.
struct Around {
    /// The traffic car each voice follows.
    voices: [Option<u32>; traffic::VOICES],
    /// What the car drives on and beside.
    roadside: Roadside,
    place: Place,
    /// Where the planes last were and how they moved, m/s.
    planes: [(DVec3, DVec3); 2],
}

impl Around {
    /// On a day of the year.
    fn new(graph: &RoadGraph, day: f32) -> Self {
        Self {
            voices: [None; traffic::VOICES],
            roadside: Roadside::new(graph),
            place: Place::new(day),
            planes: Default::default(),
        }
    }

    /// What `ear` hears besides the car itself, which moves at `vel`, `dt`
    /// seconds after it last listened.
    fn hear(
        &mut self,
        ear: &Ear,
        vel: DVec3,
        cars: &[Vehicle],
        (tiles, day): (&Tiles, &Daytime),
        planes: impl Iterator<Item = DVec3>,
        dt: f64,
    ) -> Frame {
        let others = cars.iter().map(|v| traffic::Other {
            id: v.id,
            pos: v.pos,
            ahead: DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos()),
            speed: v.speed,
            length: v.kind.size().0.into(),
        });
        let (traffic, mut bed) = traffic::hear(ear.at, ear.right, vel, others, &mut self.voices);
        if let Some((level, way)) = self.roadside.freeway() {
            let at = synth::place(way.dot(ear.right) as f32);
            for (bed, at) in bed.iter_mut().zip(at) {
                *bed += HUM * place::traffic(day.hour) * level * at;
            }
        }
        self.place.look(ear.at, &tiles.0, dt);
        let mut loudest = Jet::default();
        for ((was, vel), at) in self.planes.iter_mut().zip(planes) {
            if dt > 0.0 {
                (*vel, *was) = ((at - *was) / dt, at);
            }
            let jet = jet::hear(ear.at, ear.right, *was, *vel);
            if jet.gain > loudest.gain {
                loudest = jet;
            }
        }
        Frame {
            traffic,
            bed,
            air: self.place.heard(day, (ear.at, ear.right), vel.length()),
            jet: loudest,
            ..Frame::default()
        }
    }
}

/// Opens the sound device and starts the stream on it. Runs drawn off
/// screen stay silent unless the tap is on.
fn start(world: &mut World) {
    if world.resource::<Args>().offscreen() && tap::dir().is_none() {
        return;
    }
    // Room for the steps of a long stall and their cues.
    let (tx, rx) = sync_channel(512);
    let player = world.resource::<Player>();
    let car = player.entry.id.as_str();
    let (engine, synth) = voiced(player);
    let voice = Voice {
        synth,
        rx,
        count: 0,
        right: None,
        tap: tap::dir().map(|dir| tap::Tap::open(&dir)),
    };
    let tapping = voice.tap.is_some();
    let short = DeviceSinkBuilder::from_default_device().and_then(|b| {
        // A device at another rate is left to macOS, which converts better.
        b.with_sample_rate(SampleRate::new(dsp::RATE as u32).unwrap())
            .with_buffer_size(BufferSize::Fixed(DEVICE_BUFFER))
            .open_stream()
    });
    let mut device = match short.or_else(|_| DeviceSinkBuilder::open_default_sink()) {
        Ok(device) => device,
        Err(err) => {
            warn!("no sound: {err}");
            return;
        }
    };
    device.log_on_drop(false);
    device.mixer().add(voice);
    let day = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() / 86_400.0 % 365.2425);
    let around = Around::new(world.resource::<WorldGround>().ground.graph(), day as f32);
    // The device plays for as long as it is held.
    world.insert_non_send(device);
    world.insert_resource(Feed {
        tx,
        volume: 1.0,
        watch: Watch::default(),
        car,
        engine,
        newest: 0.0,
        switches: Switches::default(),
        handbrake: false,
        flasher: None,
        tapping,
        around,
    });
}

/// The voice the player's car names in its catalogue entry, and a
/// synthesizer that plays it.
fn voiced(player: &Player) -> (&'static engine::EngineVoice, Synth) {
    let engine = engine::voice(&player.entry.voice);
    let redline = player.spec.engine.redline_rpm as f32;
    (engine, Synth::new(redline, engine))
}

impl Feed {
    /// Voices the stream for the player's car once it has been swapped,
    /// trying again next frame if the stream's queue is full.
    fn follow(&mut self, player: &Player) {
        if self.car == player.entry.id {
            return;
        }
        let (engine, synth) = voiced(player);
        if self.tx.try_send(Packet::Voice(Box::new(synth))).is_ok() {
            (self.car, self.engine) = (player.entry.id.as_str(), engine);
        }
    }
}

/// Where the view hears from: its place and the way its right points.
struct Ear {
    at: DVec3,
    right: DVec3,
}

impl Ear {
    /// From -1 at the left to 1 at the right, for a sound at `p`.
    fn pan(&self, p: DVec3) -> f32 {
        (p - self.at).normalize_or_zero().dot(self.right) as f32
    }
}

#[allow(clippy::too_many_arguments)]
fn feed(
    mut feed: ResMut<Feed>,
    (player, world, lanes): (Res<Player>, Res<WorldGround>, Res<Lanes>),
    cars: Option<Res<Traffic>>,
    (view, switches, session, menu): (Res<View>, Res<Switches>, Res<Session>, Res<Menu>),
    (time, fixed, mut stepped): (Res<Time<Real>>, Res<Time<Fixed>>, ResMut<Stepped>),
    lamps: Res<Time>,
    (tiles, daytime, planes): (Res<Tiles>, Res<Daytime>, Query<&WorldPos, With<Plane>>),
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    camera: Option<Single<(&WorldPos, &Transform), With<OriginFocus>>>,
    mut received: MessageReader<Received>,
    mut cues: MessageReader<SoundCue>,
) {
    for Received(message) in received.read() {
        if let ToGame::Settings(s) = message {
            feed.volume = s.volume.clamp(0.0, 1.0);
        }
    }
    // Hushed while the player is in the menu or another app.
    let shown = (window.is_some_and(|w| w.visible) || feed.tapping) && !menu.paused();
    let fade = match session.phase {
        Phase::Fading { done, .. } => ((done - crate::session::now(&time)) / FADE).clamp(0.0, 1.0),
        Phase::Over(_) => 0.0,
        _ => 1.0,
    };
    let dt = fixed.timestep().as_secs_f64();
    let p = &*player;
    feed.follow(p);
    let ear = camera.map_or_else(
        || Ear {
            at: p.now.pos,
            right: p.now.rot * DVec3::X,
        },
        |c| Ear {
            at: c.0 .0,
            right: (c.1.rotation * Vec3::X).as_dvec3(),
        },
    );
    // The engine bay at the front, or behind the seats, and the tailpipes
    // at the back, in the car's frame: x right, y up, z back.
    let half = p.spec.half_extents.y;
    let ahead = if feed.engine.mid { 0.3 } else { 0.6 - half };
    let bay = p.now.pos + p.now.rot * DVec3::new(0.0, 0.6, ahead);
    let pipes = p.now.pos + p.now.rot * DVec3::new(0.0, 0.3, half);
    // The lamps flash from when they came on, by the game's clock (see `lights`).
    let flashing = switches.signal_left || switches.signal_right || switches.hazards;
    let flasher = if flashing {
        let now = lamps.elapsed_secs();
        Some(now - *feed.flasher.get_or_insert(now))
    } else {
        feed.flasher = None;
        None
    };
    // The planes fly by the game's own clock, as the lamps flash.
    let around = feed.around.hear(
        &ear,
        p.now.vel,
        cars.as_ref().map_or(&[][..], |cars| cars.cars()),
        (&tiles, &daytime),
        planes.iter().map(|p| p.0),
        lamps.delta_secs_f64(),
    );
    let frame = Frame {
        flasher,
        horn: switches.horn,
        chase: view.chase,
        pan: [ear.pan(bay), ear.pan(pipes)],
        gain: feed.volume * f32::from(u8::from(shown)) * fade as f32,
        ..around
    };
    // A full queue means the audio is not playing; nothing is lost by dropping.
    let tx = feed.tx.clone();
    let _ = tx.try_send(Packet::Frame(frame));
    let mut events = Vec::new();
    for (t, before, now, controls) in stepped.0.drain(..) {
        let step = (&p.spec, &now, dt);
        let (road, joint) = feed
            .around
            .roadside
            .read(step, &world, &lanes.0, world.ground.graph());
        let car = feed.watch.car(&p.spec, &now, controls.throttle, road, dt);
        let _ = tx.try_send(Packet::Step(t, car));
        events.extend(joint.map(|joint| (t, now, joint)));
        if controls.handbrake != feed.handbrake {
            feed.handbrake = controls.handbrake;
            events.push((t, now, Cue::Handbrake(controls.handbrake)));
        }
        feed.watch
            .see(&p.spec, &before, &now, controls.throttle, dt, |cue| {
                events.push((t, now, cue))
            });
        feed.newest = t;
    }
    // Sounds from elsewhere in the world come with the newest step.
    let newest = feed.newest;
    let send = |t, cue| {
        let _ = tx.try_send(Packet::Cue(t, cue));
    };
    let was = std::mem::replace(&mut feed.switches, *switches);
    let s = &*switches;
    if (was.signal_left, was.signal_right) != (s.signal_left, s.signal_right) {
        send(newest, Cue::Switch { stalk: true });
    }
    if was.hazards != s.hazards {
        send(newest, Cue::Switch { stalk: false });
    }
    // Traffic tells of its own knocks on the car; one sound serves both.
    let mut bumped = None;
    for cue in cues.read() {
        let near = (HALF_DISTANCE / (HALF_DISTANCE + cue.at.distance(p.now.pos))) as f32;
        let (strength, pan) = (cue.strength.clamp(0.0, 1.0) * near, ear.pan(cue.at));
        match cue.kind {
            CueKind::Horn { seconds } => send(
                newest,
                Cue::Horn {
                    seconds,
                    gain: strength,
                    pan,
                },
            ),
            CueKind::Hit => bumped = Some(pan),
            CueKind::Chime => send(newest, Cue::Chime(cue.strength.clamp(0.0, 1.0))),
        }
    }
    for (t, now, event) in events {
        let cue = match event {
            // An automatic's lever stays in drive.
            Cue::Shift(_) | Cue::Gate if p.assists.auto_shift => continue,
            Cue::Hit { strength, pan, .. } => {
                let what = match bumped.take() {
                    Some(_) => Struck::Car,
                    None => struck(&world, &p.spec, &now),
                };
                Cue::Hit {
                    what,
                    strength,
                    pan,
                }
            }
            other => other,
        };
        send(t, cue);
    }
    // One too light to jolt the car.
    if let Some(pan) = bumped {
        send(
            newest,
            Cue::Hit {
                what: Struck::Car,
                strength: 0.1,
                pan,
            },
        );
    }
}

/// What the car hit: the post or wall nearest its box.
fn struck(world: &WorldGround, spec: &CarSpec, now: &Telemetry) -> Struck {
    let flat = |v: DVec3| DVec2::new(v.x, v.z);
    let (fwd, right) = (
        flat(now.rot * DVec3::NEG_Z).normalize_or_zero(),
        flat(now.rot * DVec3::X).normalize_or_zero(),
    );
    let center = flat(now.pos) - fwd * spec.box_offset;
    let half = spec.half_extents;
    // How far a point is outside the car's box, negative inside.
    let gap = |q: DVec2| {
        let d = q - center;
        let (x, z) = (d.dot(right).abs() - half.x, d.dot(fwd).abs() - half.y);
        DVec2::new(x.max(0.0), z.max(0.0)).length() + x.max(z).min(0.0)
    };
    let mut best = (TOUCH, Struck::Unknown);
    for post in world.posts_near(center.x, center.y, REACH) {
        let d = gap(post.at) - post.radius;
        // shortcut: posts carry only their radius, so a sapling counts as a
        // pole; carry what each post is once trees, poles and signs differ more.
        let what = if post.radius < 0.08 {
            Struck::Sign
        } else if post.radius < 0.14 {
            Struck::Pole
        } else {
            Struck::Tree
        };
        if d < best.0 {
            best = (d, what);
        }
    }
    for wall in world.walls_near(center.x, center.y, REACH) {
        let along = wall.b - wall.a;
        let t = ((center - wall.a).dot(along) / along.length_squared().max(1e-9)).clamp(0.0, 1.0);
        let d = gap(wall.a + along * t);
        if d < best.0 {
            best = (d, Struck::Wall);
        }
    }
    best.1
}

/// The synthesizer as a stereo source for the device, fed from the game:
/// left, then right.
struct Voice {
    synth: Synth,
    rx: Receiver<Packet>,
    count: u32,
    right: Option<Sample>,
    /// Takes what would go to the device and sends it silence instead.
    tap: Option<tap::Tap>,
}

impl Iterator for Voice {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        if let Some(right) = self.right.take() {
            return Some(right);
        }
        if self.count.is_multiple_of(dsp::BLOCK) {
            for message in self.rx.try_iter() {
                match message {
                    Packet::Step(t, car) => {
                        if let Some(tap) = &mut self.tap {
                            tap.step(u64::from(self.count), t, &car);
                        }
                        self.synth.step(t, car)
                    }
                    Packet::Frame(f) => self.synth.set(f),
                    Packet::Cue(t, c) => self.synth.cue(t, c),
                    Packet::Voice(synth) => self.synth = *synth,
                }
            }
            if let Some(tap) = &mut self.tap {
                tap.block(u64::from(self.count), self.synth.rpm(), self.synth.clock());
            }
        }
        self.count = self.count.wrapping_add(1);
        let [left, right] = match &mut self.tap {
            Some(tap) => {
                tap.sample(self.synth.next());
                [0.0; 2]
            }
            None => self.synth.next(),
        };
        self.right = Some(right);
        Some(left)
    }
}

impl Source for Voice {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::new(2).unwrap()
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(dsp::RATE as u32).unwrap()
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swapped_car_is_heard_in_its_own_voice() {
        let (tx, rx) = sync_channel(8);
        let mut player = Player::new(DVec3::ZERO, 0.0);
        let (engine, _) = voiced(&player);
        let mut feed = Feed {
            tx,
            volume: 1.0,
            watch: Watch::default(),
            car: player.entry.id.as_str(),
            engine,
            newest: 0.0,
            switches: Switches::default(),
            handbrake: false,
            flasher: None,
            tapping: false,
            around: Around::new(&RoadGraph::default(), 0.0),
        };
        feed.follow(&player);
        assert!(rx.try_recv().is_err(), "revoiced for the same car");
        assert!(player.choose("wedge91", 0));
        feed.follow(&player);
        assert!(matches!(rx.try_recv(), Ok(Packet::Voice(_))));
        assert_eq!((feed.car, feed.engine.name), ("wedge91", "v6-mid"));
        assert_ne!(engine.name, feed.engine.name);
    }
}
