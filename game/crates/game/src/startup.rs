//! Start-up. Each phase from the start of `main` to `ready` goes to the log,
//! as seconds since `main` began, and the app hears how far loading has
//! come, for the picture it shows meanwhile.
//!
//! On a first start nearly all the time goes to turning the engine's shaders
//! into GPU code: the engine makes its pipelines one after another inside a
//! single frame on macOS, so no frame runs to report from. Progress counts
//! the shaders instead, from the event the engine logs as it starts each one.

use crate::ipc::{self, READY};
use bevy::{
    log::{
        tracing::{Event, Level, Subscriber},
        tracing_subscriber::{filter::FilterFn, fmt, layer::Context, Layer},
        LogPlugin, DEFAULT_FILTER,
    },
    prelude::*,
    render::{
        render_resource::{PipelineCache, PipelineDescriptor},
        view::screenshot::ScreenshotToScreenPipeline,
        Render, RenderApp, RenderSystems,
    },
};
use pitstop_core::ipc::{FromGame, Quality};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::OnceLock;
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();

/// The engine logs an event here, at debug level, as it starts processing
/// each shader.
const SHADERS: &str = "bevy_shader::shader_cache";
/// Shaders processed on the way to `ready` at each level, as counted from
/// the seat downtown and at the 4th Street gate in December 2026 (Low 89
/// and 94, Medium 138 and 151, High 141 and 154). Runs drawn off screen warn
/// when the count strays by more than a tenth, so the loading picture's
/// progress is kept true.
fn expected_shaders(q: Quality) -> u32 {
    match q {
        Quality::Low => 92,
        Quality::Medium => 145,
        Quality::High => 148,
    }
}

static BUILT: AtomicU32 = AtomicU32::new(0);
static EXPECTED: AtomicU32 = AtomicU32::new(1);
/// Whether the run is drawn off screen from the seat or the chase view, and
/// so checks the count at `ready`.
static CHECKED: AtomicBool = AtomicBool::new(false);
static SHADERS_DONE: AtomicU32 = AtomicU32::new(0);
/// Tiles near the camera loaded, and wanted.
static TILES: AtomicU32 = AtomicU32::new(0);
static TILES_WANTED: AtomicU32 = AtomicU32::new(1);
/// The progress last sent, in hundredths.
static SENT: AtomicU32 = AtomicU32::new(0);

/// Seconds since `main` began.
pub fn seconds() -> f64 {
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// Logs that a phase of start-up has been reached. Goes straight to
/// standard error, as logging starts only once the app is built.
pub fn mark(phase: &str) {
    eprintln!("pitstop-game: {:6.2} s {phase}", seconds());
    if phase == "ready" && CHECKED.load(Relaxed) {
        let (done, expected) = (SHADERS_DONE.load(Relaxed), EXPECTED.load(Relaxed));
        if done.abs_diff(expected) * 10 > expected {
            warn!(
                "{done} shaders were processed on the way to ready, where {expected} are expected"
            );
        }
    }
}

/// The engine's logging, which also counts the shaders it processes.
pub fn log() -> LogPlugin {
    LogPlugin {
        filter: format!("{DEFAULT_FILTER},{SHADERS}=debug"),
        custom_layer: |_| Some(Box::new(ShaderCount)),
        fmt_layer: |_| {
            Some(Box::new(
                fmt::Layer::default()
                    .with_writer(std::io::stderr)
                    .with_filter(FilterFn::new(|meta| {
                        meta.target() != SHADERS || *meta.level() != Level::DEBUG
                    })),
            ))
        },
        ..default()
    }
}

struct ShaderCount;

impl<S: Subscriber> Layer<S> for ShaderCount {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        if event.metadata().target() == SHADERS {
            SHADERS_DONE.fetch_add(1, Relaxed);
            report();
        }
    }
}

/// The app has been built at quality `q`: everything up to the first
/// frame. With `checked`, the shader count is checked at `ready`.
pub fn built(q: Quality, checked: bool) {
    EXPECTED.store(expected_shaders(q), Relaxed);
    CHECKED.store(checked, Relaxed);
    mark("app built");
    BUILT.store(1, Relaxed);
    report();
}

/// `done` of the `wanted` tiles near the camera have loaded.
pub fn tiles(done: usize, wanted: usize) {
    TILES.store(done as u32, Relaxed);
    TILES_WANTED.store(wanted.max(1) as u32, Relaxed);
    report();
}

/// Tells the app how far loading has come, in steps of a hundredth.
fn report() {
    if READY.load(Relaxed) {
        return;
    }
    let share = |a: &AtomicU32, b: u32| (a.load(Relaxed) as f32 / b as f32).min(1.0);
    let done = 0.05 * share(&BUILT, 1)
        + 0.85 * share(&SHADERS_DONE, EXPECTED.load(Relaxed))
        + 0.1 * share(&TILES, TILES_WANTED.load(Relaxed));
    let hundredths = (done * 100.0) as u32;
    if SENT.fetch_max(hundredths, Relaxed) < hundredths {
        ipc::send(&FromGame::Loading {
            done: hundredths as f32 / 100.0,
        });
    }
}

pub struct StartupPlugin;

impl Plugin for StartupPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(First, (first_frame, warmed));
        app.sub_app_mut(RenderApp)
            .add_systems(Render, pipelines.in_set(RenderSystems::Cleanup));
    }
}

fn first_frame(mut done: Local<bool>) {
    if !*done {
        *done = true;
        mark("first frame");
    }
}

/// With `--warm`, ends the run at `ready`, when every pipeline the start of
/// a break makes is in the system's shader cache, so the next start finds
/// them there. It exits here rather than through the shell's exit, which
/// would store the car.
fn warmed(args: Res<crate::Args>) {
    if args.warm && READY.load(Relaxed) {
        mark("warm");
        std::process::exit(0);
    }
}

/// Pipelines made after `ready`: each one froze the frame that made it,
/// as the engine makes them in the frame on macOS.
pub static LATE_PIPELINES: AtomicU32 = AtomicU32::new(0);

/// Logs each render frame that made pipelines; after `ready`, warns of each
/// with its name and shader definitions, as such a frame is a hitch. A
/// picture's own pipeline, which copies it out, is made when it is taken
/// and is no hitch to drive through.
fn pipelines(
    cache: Res<PipelineCache>,
    screenshot: Option<Res<ScreenshotToScreenPipeline>>,
    mut last: Local<(usize, Option<Instant>)>,
) {
    let (made, at) = &mut *last;
    let now = Instant::now();
    let took = at.map_or(0.0, |t| (now - t).as_secs_f64() * 1000.0);
    if at.replace(now).is_none() {
        mark("first render frame");
    }
    // New pipelines join the end of the list.
    let new: Vec<_> = cache.pipelines().skip(*made).collect();
    if new.is_empty() {
        return;
    }
    *made += new.len();
    mark(&format!(
        "{} pipelines made ({} shaders so far), render frame {took:.0} ms",
        new.len(),
        SHADERS_DONE.load(Relaxed)
    ));
    if READY.load(Relaxed) {
        let picture = |descriptor: &PipelineDescriptor| match (descriptor, &screenshot) {
            (PipelineDescriptor::RenderPipelineDescriptor(d), Some(s)) => {
                d.vertex.shader == s.shader
            }
            _ => false,
        };
        for pipeline in new.iter().filter(|p| !picture(&p.descriptor)) {
            LATE_PIPELINES.fetch_add(1, Relaxed);
            warn!(
                "a pipeline was made after ready: {}",
                name(&pipeline.descriptor)
            );
        }
    }
}

/// A pipeline's label, and for a render pipeline the shader definitions
/// that set it apart, which say what kind of mesh and material it draws.
fn name(pipeline: &PipelineDescriptor) -> String {
    let (label, defs) = match pipeline {
        PipelineDescriptor::RenderPipelineDescriptor(d) => (&d.label, &d.vertex.shader_defs[..]),
        PipelineDescriptor::ComputePipelineDescriptor(d) => (&d.label, &d.shader_defs[..]),
        PipelineDescriptor::MeshPipelineDescriptor(d) => (&d.label, &[][..]),
    };
    let defs: Vec<String> = defs.iter().map(|d| format!("{d:?}")).collect();
    format!(
        "{} [{}]",
        label.as_deref().unwrap_or("unnamed"),
        defs.join(" ")
    )
}
