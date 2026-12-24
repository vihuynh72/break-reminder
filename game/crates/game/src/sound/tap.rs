//! For test runs, a tap on the sound.
//!
//! `PITSTOP_SOUND_TAP=<dir>` writes every sample sent to the sound device to
//! `<dir>/tap.wav`, silences the device itself, and plays the sound even with
//! the game out of sight. Beside it: `blocks.csv`, when each block of samples
//! was made, which shows the device's bursts and any that came late, with the
//! engine speed played and where the playback was on the fixed clock;
//! `arrivals.csv`, when each step reached the synthesizer and what it said;
//! and `steps.csv`, the car after each step. Times are nanoseconds since the
//! game started. Off-screen runs, such as `--bench` with keys from
//! `PITSTOP_KEYS`, are heard this way.

use super::dsp::BLOCK;
use super::synth::Car;
use crate::car::Player;
use crate::ipc;
use crate::step::Step;
use bevy::prelude::*;
use std::io::{Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::OnceLock;
use std::time::Instant;

/// Sample frames sent to the writer at a time: about 85 ms.
const CHUNK: usize = 4096;

pub fn dir() -> Option<PathBuf> {
    std::env::var_os("PITSTOP_SOUND_TAP").map(PathBuf::from)
}

fn nanos() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

pub struct TapPlugin;

impl Plugin for TapPlugin {
    fn build(&self, app: &mut App) {
        nanos();
        if let Some(dir) = dir() {
            std::fs::create_dir_all(&dir).expect("the tap's folder");
            let steps = std::fs::File::create(dir.join("steps.csv")).expect("steps.csv");
            let mut steps = std::io::BufWriter::new(steps);
            let _ = writeln!(
                steps,
                "ns,sim,rpm,throttle_key,brake,handbrake,gear,shift_from,shift_progress,speed,boost,slip_rpm,stalled"
            );
            app.insert_resource(Steps(steps))
                .add_systems(FixedPostUpdate, log_step.in_set(Step::Tell));
        }
    }
}

/// The audio thread's end: hands samples and times to a writer thread
/// without waiting and without allocating.
pub struct Tap {
    chunk: Chunk,
    full: SyncSender<Chunk>,
    empty: Receiver<Chunk>,
}

#[derive(Default)]
struct Chunk {
    /// Left and right, interleaved.
    samples: Vec<f32>,
    /// (sample, ns, rpm played, the playback's time on the fixed clock).
    blocks: Vec<(u64, u64, f32, f64)>,
    /// (sample, ns, the step's time on the fixed clock, the car).
    arrivals: Vec<(u64, u64, f64, Car)>,
}

impl Chunk {
    fn new() -> Self {
        Self {
            samples: Vec::with_capacity(2 * CHUNK),
            blocks: Vec::with_capacity(CHUNK / BLOCK as usize + 1),
            arrivals: Vec::with_capacity(512),
        }
    }
}

impl Tap {
    pub fn open(dir: &std::path::Path) -> Self {
        let (full, from_audio) = sync_channel::<Chunk>(64);
        let (to_audio, empty) = sync_channel(64);
        for _ in 0..32 {
            let _ = to_audio.try_send(Chunk::new());
        }
        let dir = dir.to_path_buf();
        std::thread::spawn(move || write(&dir, from_audio, to_audio));
        Self {
            chunk: Chunk::new(),
            full,
            empty,
        }
    }

    pub fn block(&mut self, sample: u64, rpm: f32, clock: f64) {
        self.chunk.blocks.push((sample, nanos(), rpm, clock));
    }

    pub fn step(&mut self, sample: u64, t: f64, car: &Car) {
        if self.chunk.arrivals.len() < self.chunk.arrivals.capacity() {
            self.chunk.arrivals.push((sample, nanos(), t, *car));
        }
    }

    pub fn sample(&mut self, pair: [f32; 2]) {
        self.chunk.samples.extend(pair);
        if self.chunk.samples.len() >= 2 * CHUNK {
            // Only when the writer has fallen far behind is there no chunk to swap in.
            if let Ok(next) = self.empty.try_recv() {
                let _ = self.full.try_send(std::mem::replace(&mut self.chunk, next));
            } else {
                self.chunk.samples.clear();
            }
        }
    }
}

fn write(dir: &std::path::Path, chunks: Receiver<Chunk>, back: SyncSender<Chunk>) {
    let create = |name: &str| std::fs::File::create(dir.join(name)).expect("the tap's files");
    let mut wav = create("tap.wav");
    let mut blocks = std::io::BufWriter::new(create("blocks.csv"));
    let mut arrivals = std::io::BufWriter::new(create("arrivals.csv"));
    let _ = writeln!(blocks, "sample,ns,rpm,clock");
    let _ = writeln!(
        arrivals,
        "sample,ns,t,rpm,throttle,boost,speed,cut,front,rear"
    );
    let rate = super::dsp::RATE as u32;
    // Float samples, two channels; the sizes are written as the data grows.
    let mut header = Vec::new();
    header.extend(b"RIFF\0\0\0\0WAVEfmt ");
    for (v, n) in [
        (16, 4),
        (3, 2),
        (2, 2),
        (rate, 4),
        (rate * 8, 4),
        (8, 2),
        (32, 2),
    ] {
        header.extend(&u32::to_le_bytes(v)[..n]);
    }
    header.extend(b"data\0\0\0\0");
    let _ = wav.write_all(&header);
    let mut bytes = 0u32;
    for mut chunk in chunks {
        let data: Vec<u8> = chunk.samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        bytes += data.len() as u32;
        let _ = wav.write_all(&data);
        // The process ends without warning, so the header is kept whole.
        for (at, v) in [(4, 36 + bytes), (40, bytes)] {
            let _ = wav.seek(SeekFrom::Start(at));
            let _ = wav.write_all(&v.to_le_bytes());
        }
        let _ = wav.seek(SeekFrom::End(0));
        for (s, ns, rpm, clock) in &chunk.blocks {
            let _ = writeln!(blocks, "{s},{ns},{rpm:.1},{clock:.5}");
        }
        for (s, ns, t, c) in &chunk.arrivals {
            let _ = writeln!(
                arrivals,
                "{s},{ns},{t:.5},{:.1},{:.3},{:.3},{:.2},{:.2},{:.3},{:.3}",
                c.rpm, c.throttle, c.boost, c.speed, c.cut, c.axles[0].slip, c.axles[1].slip
            );
        }
        let _ = blocks.flush();
        let _ = arrivals.flush();
        chunk.samples.clear();
        chunk.blocks.clear();
        chunk.arrivals.clear();
        let _ = back.try_send(chunk);
    }
}

#[derive(Resource)]
struct Steps(std::io::BufWriter<std::fs::File>);

fn log_step(time: Res<Time>, player: Res<Player>, mut steps: ResMut<Steps>) {
    if !ipc::READY.load(Relaxed) {
        return;
    }
    let (p, t) = (&*player, &player.now);
    let gearbox = &p.spec.gearbox;
    let ratio = pitstop_vehicle::gearbox::Gearbox::ratio_of(gearbox, t.gear).abs();
    let wheels = (t.wheels[2].omega + t.wheels[3].omega) / 2.0;
    let slip = t.rpm - ratio * wheels.abs() * 30.0 / std::f64::consts::PI;
    let c = &p.controls;
    let _ = writeln!(
        steps.0,
        "{},{:.4},{:.1},{},{},{},{},{},{:.2},{:.3},{:.3},{:.0},{}",
        nanos(),
        time.elapsed_secs_f64(),
        t.rpm,
        c.throttle,
        c.brake,
        u8::from(c.handbrake),
        t.gear,
        t.shift_from,
        t.shift_progress,
        t.speed,
        t.boost,
        slip,
        u8::from(t.stalled)
    );
    let _ = steps.0.flush();
}
