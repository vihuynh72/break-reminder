//! Engine, tire and wind sound, made in code from the car's state each frame
//! and played as one endless stream straight to the sound device, with a
//! short buffer so the throttle is heard within a frame. Other parts of the
//! game ask for a horn or a hit with `SoundCue`.

mod dsp;
mod engine;
#[cfg(test)]
mod render;
mod synth;
mod watch;

use crate::camera::View;
use crate::car::Player;
use crate::input::Switches;
use crate::ipc::Received;
use crate::session::{Phase, Session, FADE};
use crate::Args;
use bevy::{math::DVec3, prelude::*, window::PrimaryWindow};
use pitstop_core::ipc::ToGame;
use rodio::{cpal::BufferSize, ChannelCount, DeviceSinkBuilder, Sample, SampleRate, Source};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::time::Duration;
use synth::{Cue, Frame, Synth};
use watch::{frame, Watch};

/// A sound somewhere in the world, such as another car's horn or a crash
/// between two cars: write one as a message. Nearer is louder.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct SoundCue {
    pub at: DVec3,
    pub kind: CueKind,
    /// 0 to 1.
    pub strength: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CueKind {
    Horn { seconds: f32 },
    Hit,
}

/// Cue strength halves this far from the car, m.
const HALF_DISTANCE: f64 = 12.0;
/// Samples the device asks for at a time: 5 ms at 48 kHz.
const DEVICE_BUFFER: u32 = 256;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<SoundCue>()
            .add_systems(Startup, start)
            .add_systems(Update, feed.run_if(resource_exists::<Feed>));
    }
}

enum Packet {
    Frame(Frame),
    Cue(Cue),
}

/// The game's end of the stream.
#[derive(Resource)]
struct Feed {
    tx: SyncSender<Packet>,
    volume: f32,
    watch: Watch,
}

/// Opens the sound device and starts the stream on it. Runs that only take
/// a picture stay silent.
fn start(world: &mut World) {
    if world.resource::<Args>().screenshot.is_some() {
        return;
    }
    let (tx, rx) = sync_channel(64);
    let voice = Voice {
        synth: Synth::new(world.resource::<Player>().spec.engine.redline_rpm as f32),
        rx,
        count: 0,
    };
    let short = DeviceSinkBuilder::from_default_device().and_then(|b| {
        b.with_buffer_size(BufferSize::Fixed(DEVICE_BUFFER))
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
    // The device plays for as long as it is held.
    world.insert_non_send(device);
    world.insert_resource(Feed {
        tx,
        volume: 1.0,
        watch: Watch::default(),
    });
}

fn feed(
    mut feed: ResMut<Feed>,
    player: Res<Player>,
    (view, switches, session): (Res<View>, Res<Switches>, Res<Session>),
    (time, fixed): (Res<Time<Real>>, Res<Time<Fixed>>),
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut received: MessageReader<Received>,
    mut cues: MessageReader<SoundCue>,
) {
    for Received(message) in received.read() {
        if let ToGame::Settings(s) = message {
            feed.volume = s.volume.clamp(0.0, 1.0);
        }
    }
    let shown = window.is_some_and(|w| w.visible);
    let fade = match session.phase {
        Phase::Fading { done, .. } => ((done - time.elapsed_secs_f64()) / FADE).clamp(0.0, 1.0),
        Phase::Over(_) => 0.0,
        _ => 1.0,
    };
    let dt = fixed.timestep().as_secs_f64();
    let p = &*player;
    let mut frame = frame(&p.spec, &p.before, &p.now, &p.controls, &p.assists, dt);
    frame.horn = switches.horn;
    frame.chase = view.chase;
    frame.gain = feed.volume * f32::from(u8::from(shown)) * fade as f32;
    // A full queue means the audio is not playing; nothing is lost by dropping.
    let tx = feed.tx.clone();
    let _ = tx.try_send(Packet::Frame(frame));
    let send = |cue| {
        let _ = tx.try_send(Packet::Cue(cue));
    };
    feed.watch
        .see(&p.before, &p.now, p.controls.throttle, dt, send);
    for cue in cues.read() {
        let near = (HALF_DISTANCE / (HALF_DISTANCE + cue.at.distance(p.now.pos))) as f32;
        let strength = cue.strength.clamp(0.0, 1.0) * near;
        send(match cue.kind {
            CueKind::Horn { seconds } => Cue::Horn {
                seconds,
                gain: strength,
            },
            CueKind::Hit => Cue::Hit(strength),
        });
    }
}

/// The synthesizer as a source for the device, fed from the game.
struct Voice {
    synth: Synth,
    rx: Receiver<Packet>,
    count: u32,
}

impl Iterator for Voice {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        if self.count.is_multiple_of(dsp::BLOCK) {
            for message in self.rx.try_iter() {
                match message {
                    Packet::Frame(f) => self.synth.set(f),
                    Packet::Cue(c) => self.synth.cue(c),
                }
            }
        }
        self.count = self.count.wrapping_add(1);
        Some(self.synth.next())
    }
}

impl Source for Voice {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::MIN
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(dsp::RATE as u32).unwrap()
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
