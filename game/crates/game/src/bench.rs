//! `--bench <seconds>`: the car drives itself, the picture is drawn off
//! screen as fast as it can be, and after a few seconds to settle the frames
//! of the next `<seconds>` are timed. Then one line goes to the log with the
//! frame times' percentiles, and the game exits. Other work on the machine
//! slows the slow frames most, so the 10th percentile is the steadiest.
//!
//! Every frame slower than [`SLOW`] is logged as it happens, with where the
//! car was, how long the main and render threads worked, and what arrived in
//! it and the two frames before: tiles, meshes, images and mesh entities.

use crate::{car::Player, ipc, screen::Drawn, world::sky::Graphics, world::Tiles, Args};
use bevy::{
    prelude::*,
    render::{render_resource::PipelineCache, Render, RenderApp, RenderSystems},
};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Instant;

/// Seconds after `ready` before timing starts, for the car to get going and
/// the tiles around it to load.
const SETTLE: f64 = 5.0;
/// Frames slower than this, ms, are logged one by one.
const SLOW: f64 = 25.0;

/// The render thread's work on its last frame, µs, and the pipelines it had
/// left to compile.
static RENDER_US: AtomicU64 = AtomicU64::new(0);
static COMPILING: AtomicU64 = AtomicU64::new(0);
/// The main thread's time between its last frame's end and this one's
/// start, µs: the event loop and handing the frame to the render thread.
static BETWEEN_US: AtomicU64 = AtomicU64::new(0);
/// When the main and the render thread began their current frames, and
/// when the main thread ended its last.
static MAIN_START: Mutex<Option<Instant>> = Mutex::new(None);
static RENDER_START: Mutex<Option<Instant>> = Mutex::new(None);
static MAIN_END: Mutex<Option<Instant>> = Mutex::new(None);

fn stamp(start: &Mutex<Option<Instant>>) {
    *start.lock().unwrap() = Some(Instant::now());
}

/// Milliseconds since `start` was stamped.
fn since(start: &Mutex<Option<Instant>>) -> f64 {
    start
        .lock()
        .unwrap()
        .map_or(0.0, |t| t.elapsed().as_secs_f64() * 1000.0)
}

pub struct BenchPlugin;

impl Plugin for BenchPlugin {
    fn build(&self, app: &mut App) {
        if app.world().resource::<Args>().bench.is_none() {
            return;
        }
        app.add_systems(First, || {
            BETWEEN_US.store((since(&MAIN_END) * 1000.0) as u64, Relaxed);
            stamp(&MAIN_START);
        })
        .add_systems(Update, measure)
        .add_systems(Last, watch);
        app.sub_app_mut(RenderApp)
            .add_systems(
                Render,
                (|| stamp(&RENDER_START)).in_set(RenderSystems::ExtractCommands),
            )
            .add_systems(
                Render,
                (|cache: Res<PipelineCache>| {
                    RENDER_US.store((since(&RENDER_START) * 1000.0) as u64, Relaxed);
                    COMPILING.store(cache.waiting_pipelines().count() as u64, Relaxed);
                })
                .in_set(RenderSystems::Cleanup),
            );
    }
}

fn measure(
    args: Res<Args>,
    time: Res<Time<Real>>,
    graphics: Res<Graphics>,
    drawn: Res<Drawn>,
    mut start: Local<Option<f64>>,
    mut frames: Local<Vec<f64>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(seconds) = args.bench else {
        return;
    };
    if !ipc::READY.load(Relaxed) {
        return;
    }
    let now = time.elapsed_secs_f64();
    let start = *start.get_or_insert(now + SETTLE);
    if now < start {
        return;
    }
    frames.push(time.delta_secs_f64() * 1000.0);
    if now - start < seconds {
        return;
    }
    let [p10, median, p95, p99, worst] = percentiles(&mut frames, [0.1, 0.5, 0.95, 0.99, 1.0]);
    info!(
        "bench {}x{} drawn {}x{} {:?} {}: {} frames, 10% {p10:.1} ms, median {median:.1} ms, 95% {p95:.1} ms, \
         99% {p99:.1} ms, worst {worst:.1} ms, {:.0} fps",
        args.size[0],
        args.size[1],
        drawn.0.x,
        drawn.0.y,
        graphics.0,
        if args.chase { "chase" } else { "seat" },
        frames.len(),
        frames.len() as f64 / (now - start),
    );
    exit.write(AppExit::Success);
}

/// What arrived in one frame.
#[derive(Clone, Copy, Default)]
struct Arrived {
    tiles: usize,
    meshes: u32,
    images: u32,
    entities: u32,
}

/// Logs each slow frame once `ready` has been sent.
#[allow(clippy::too_many_arguments)]
fn watch(
    time: Res<Time<Real>>,
    player: Res<Player>,
    tiles: Res<Tiles>,
    mut meshes: MessageReader<AssetEvent<Mesh>>,
    mut images: MessageReader<AssetEvent<Image>>,
    spawned: Query<(), Added<Mesh3d>>,
    mut recent: Local<[Arrived; 3]>,
) {
    let main = since(&MAIN_START);
    stamp(&MAIN_END);
    recent.rotate_left(1);
    recent[2] = Arrived {
        tiles: if tiles.is_changed() { tiles.0.len() } else { 0 },
        meshes: meshes
            .read()
            .filter(|e| matches!(e, AssetEvent::Added { .. }))
            .count() as u32,
        images: images
            .read()
            .filter(|e| matches!(e, AssetEvent::Added { .. }))
            .count() as u32,
        entities: spawned.iter().count() as u32,
    };
    let ms = time.delta_secs_f64() * 1000.0;
    if ms < SLOW || !ipc::READY.load(Relaxed) {
        return;
    }
    let p = player.now.pos;
    let arrived =
        recent.map(|a| format!("{}t {}m {}i {}e", a.tiles, a.meshes, a.images, a.entities));
    info!(
        "slow frame at {:.2} s: {ms:.1} ms, main {main:.1} ms, between {:.1} ms, render {:.1} ms, {} compiling, at {:.0},{:.0}; arrived {}",
        time.elapsed_secs_f64(),
        BETWEEN_US.load(Relaxed) as f64 / 1000.0,
        RENDER_US.load(Relaxed) as f64 / 1000.0,
        COMPILING.load(Relaxed),
        p.x,
        p.z,
        arrived.join(" | "),
    );
}

/// The values below which each share of `values` lies.
fn percentiles<const N: usize>(values: &mut [f64], shares: [f64; N]) -> [f64; N] {
    values.sort_by(f64::total_cmp);
    let last = values.len().saturating_sub(1) as f64;
    shares.map(|s| {
        values
            .get((s * last).round() as usize)
            .copied()
            .unwrap_or(0.0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_of_frame_times() {
        let mut ms: Vec<f64> = (1..=100).rev().map(f64::from).collect();
        assert_eq!(
            percentiles(&mut ms, [0.0, 0.5, 0.95, 1.0]),
            [1.0, 51.0, 95.0, 100.0]
        );
        assert_eq!(percentiles(&mut [], [0.5]), [0.0]);
    }
}
