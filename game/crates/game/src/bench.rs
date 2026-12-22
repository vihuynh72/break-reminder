//! `--bench <seconds>`: the car drives itself, the picture is drawn off
//! screen as fast as it can be, and after a few seconds to settle the frames
//! of the next `<seconds>` are timed. Then one line goes to the log with the
//! frame times' percentiles, the main thread's time by stage and the render
//! thread's, and the game exits. Other work on the machine slows the slow
//! frames most, so the 10th percentile is the steadiest. Given no `--size`,
//! the picture is the main display's size in pixels, as a break's covering
//! window is, and the line names that size in points and the scale. With
//! `PITSTOP_BENCH_GO=<path>` the car waits parked until that file exists,
//! so the timing can run in a window when the machine is quiet.
//!
//! A census follows: the entities of each kind and how many each view
//! draws, and the draws and instances of each view's passes. It does not
//! depend on how busy the machine is, and it warns of any tile with more
//! entities than [`tile_budget`] allows.
//!
//! Every frame slower than [`SLOW`] is logged as it happens, with where the
//! car was, how long the main thread worked in all and in each of its
//! stages, how long the render thread worked and its slowest frame since
//! the last by stage and its `prepare` stage by part, the CPU time all the
//! game's threads spent in the frame, with their page faults that waited
//! on the disk and the times they were made to give way, and what arrived
//! in it and the two frames before: tiles, meshes, images and mesh
//! entities, these then by kind on a line of their own.
//!
//! Any run drawn off screen (`--bench`, `--screenshot`, `--shots`) ends with
//! an error as soon as a shader fails to load or to be made into a
//! pipeline, so a broken shader cannot pass as a picture.

use crate::{
    autodrive::Autodrive,
    camera::View,
    car::mirrors::{MirrorSun, MirrorView},
    car::Player,
    ipc,
    origin::OriginFocus,
    screen::Drawn,
    world::{
        props::Band, props::CampusObject, props::Grove, signals, sky::Graphics, sky::Sun, TileRoot,
        Tiles,
    },
    Args,
};
use bevy::{
    app::MainScheduleOrder,
    asset::AssetLoadFailedEvent,
    camera::visibility::{CascadesVisibleEntities, VisibilitySystems, VisibleEntities},
    core_pipeline::{
        core_3d::{AlphaMask3d, Opaque3d, Transparent3d},
        prepass::{AlphaMask3dPrepass, Opaque3dPrepass},
    },
    ecs::schedule::ScheduleLabel,
    light::SimulationLightSystems,
    mesh::skinning::SkinnedMesh,
    pbr::Shadow,
    prelude::*,
    render::{
        render_phase::{BinnedPhaseItem, ViewBinnedRenderPhases, ViewSortedRenderPhases},
        render_resource::{CachedPipelineState, PipelineCache},
        view::RetainedViewEntity,
        Render, RenderApp, RenderSystems,
    },
    shader::{Shader, ShaderCacheError},
    transform::TransformSystems,
    window::PrimaryWindow,
};
use pitstop_core::ipc::Quality;
use std::any::TypeId;
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// Seconds after `ready` before timing starts, for the car to get going and
/// the tiles around it to load.
const SETTLE: f64 = 5.0;
/// Frames slower than this, ms, are logged one by one.
const SLOW: f64 = 16.7;
/// Mesh entities a tile may hold at each quality level; the census warns of
/// any with more. The fullest tiles, downtown and on the campus, held about
/// 770, 1,300 and 2,250 in December 2026.
fn tile_budget(q: Quality) -> usize {
    match q {
        Quality::Low => 1_200,
        Quality::Medium => 2_000,
        Quality::High => 3_400,
    }
}

/// The main thread's frame between its stamps: its start, then the end of
/// `PreUpdate`, of the fixed steps, of `Update`, of `PostUpdate` up to
/// culling, of culling for the cameras and for the shadows, of `PostUpdate`,
/// of `Last`, and the next frame's start. Between frames the render world
/// is handed its share.
const MAIN_STAGES: [&str; 9] = [
    "pre-update",
    "fixed",
    "update",
    "to culling",
    "culling",
    "shadow culling",
    "post-update",
    "last",
    "between",
];
/// Where the render thread's frame is split, after each of these.
const RENDER_STAGES: [&str; 9] = [
    "extract+assets",
    "views",
    "specialize",
    "prepare views",
    "queue",
    "sort",
    "prepare",
    "render",
    "cleanup",
];
static MAIN_AT: [AtomicU64; 10] = [const { AtomicU64::new(0) }; 10];
static RENDER_AT: [AtomicU64; 10] = [const { AtomicU64::new(0) }; 10];
/// Each timed frame's stages, ms, while `TIMING` is set.
static TIMING: AtomicBool = AtomicBool::new(false);
static MAIN_FRAMES: Mutex<Vec<[f32; 9]>> = Mutex::new(Vec::new());
static RENDER_FRAMES: Mutex<Vec<[f32; 9]>> = Mutex::new(Vec::new());
/// The render world's half of the census, asked for and then written there.
static CENSUS_WANTED: AtomicBool = AtomicBool::new(false);
static RENDER_CENSUS: Mutex<Option<String>> = Mutex::new(None);
/// The views by their main-world entity, for naming them in the render world.
static VIEW_NAMES: Mutex<Vec<(Entity, String)>> = Mutex::new(Vec::new());
/// The compile counts the slow-frame line reports.
static COMPILING: AtomicU64 = AtomicU64::new(0);
/// The render thread's last whole frame, µs.
static RENDER_US: AtomicU64 = AtomicU64::new(0);
/// The render thread's slowest frame since the main thread last logged a
/// frame, by stage, ms, and its `prepare` stage by part (see
/// [`PREPARE_PARTS`]).
static SLOWEST_RENDER: Mutex<([f32; 9], [f32; 6])> = Mutex::new(([0.0; 9], [0.0; 6]));
/// Where the render thread's `prepare` stage is split: the end of its
/// resources, batching, writing and collecting the phase buffers, flushing,
/// and bind groups, after the start, which is `RENDER_AT[6]`.
static PREPARE_AT: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];
/// The process's use at this frame's start and the last's.
static USAGE: Mutex<[Usage; 2]> = Mutex::new([Usage::ZERO; 2]);
/// The mesh entities that arrived with the last slow frame, for
/// [`name_arrivals`] to sort by kind.
static SLOW_ARRIVALS: Mutex<Option<(f64, Vec<Entity>)>> = Mutex::new(None);

/// The process's CPU time over all its threads, µs; its page faults that
/// waited on the disk; and the times its threads were made to give way. A
/// frame long on the clock and short on CPU was waiting, not working.
#[derive(Clone, Copy)]
struct Usage {
    cpu_us: i64,
    faults: i64,
    preempted: i64,
}

impl Usage {
    const ZERO: Usage = Usage {
        cpu_us: 0,
        faults: 0,
        preempted: 0,
    };

    fn now() -> Usage {
        #[repr(C)]
        struct Timeval {
            sec: i64,
            usec: i32,
        }
        /// macOS's `struct rusage`: two times, then fourteen counts.
        #[repr(C)]
        struct Rusage {
            user: Timeval,
            system: Timeval,
            counts: [i64; 14],
        }
        unsafe extern "C" {
            fn getrusage(who: i32, usage: *mut Rusage) -> i32;
        }
        // SAFETY: all zeros is a valid `Rusage`, and `getrusage` only writes
        // into the struct it is given, laid out as the C one.
        let mut r: Rusage = unsafe { std::mem::zeroed() };
        if unsafe { getrusage(0, &mut r) } != 0 {
            return Usage::ZERO;
        }
        let us = |t: &Timeval| t.sec * 1_000_000 + i64::from(t.usec);
        Usage {
            cpu_us: us(&r.user) + us(&r.system),
            faults: r.counts[5],
            preempted: r.counts[13],
        }
    }
}
/// How long each timed frame that brought new mesh entities took, ms.
static ARRIVALS: Mutex<Vec<f64>> = Mutex::new(Vec::new());

/// Microseconds since the first stamp.
fn now_us() -> u64 {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    EPOCH.get_or_init(Instant::now).elapsed().as_micros() as u64
}

/// The stages of one frame, ms, from its stamps.
fn stages<const N: usize>(at: &[AtomicU64]) -> [f32; N] {
    std::array::from_fn(|k| {
        at[k + 1].load(Relaxed).saturating_sub(at[k].load(Relaxed)) as f32 / 1000.0
    })
}

macro_rules! stamp_schedule {
    ($($name:ident),*) => {$(
        #[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
        struct $name;
    )*};
}
stamp_schedule!(AfterPreUpdate, AfterFixed, AfterUpdate, AfterPostUpdate);

pub struct BenchPlugin;

impl Plugin for BenchPlugin {
    fn build(&self, app: &mut App) {
        let args = app.world().resource::<Args>().clone();
        if args.offscreen() {
            app.add_systems(Update, shader_not_loaded);
            app.sub_app_mut(RenderApp)
                .add_systems(Render, shader_failed.in_set(RenderSystems::Cleanup));
        }
        if args.bench.is_none() {
            return;
        }
        // A bench waiting to go waits parked.
        if !go() {
            if let Some(mut auto) = app.world_mut().get_resource_mut::<Autodrive>() {
                auto.on = false;
            }
        }
        let main = |k: usize| move || MAIN_AT[k].store(now_us(), Relaxed);
        let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
        order.insert_after(PreUpdate, AfterPreUpdate);
        order.insert_after(RunFixedMainLoop, AfterFixed);
        order.insert_after(Update, AfterUpdate);
        order.insert_after(PostUpdate, AfterPostUpdate);
        app.add_systems(AfterPreUpdate, main(1))
            .add_systems(AfterFixed, main(2))
            .add_systems(AfterUpdate, main(3))
            .add_systems(AfterPostUpdate, main(7))
            .add_systems(First, start_frame)
            .add_systems(
                PostUpdate,
                (
                    main(4)
                        .after(TransformSystems::Propagate)
                        .after(VisibilitySystems::CalculateBounds)
                        .after(VisibilitySystems::VisibilityPropagate)
                        .before(VisibilitySystems::CheckVisibility),
                    main(5)
                        .after(VisibilitySystems::CheckVisibility)
                        .before(SimulationLightSystems::CheckLightVisibility),
                    main(6).after(SimulationLightSystems::CheckLightVisibility),
                ),
            )
            .add_systems(Update, measure)
            .add_systems(Last, (watch, name_arrivals).chain());
        let render = |k: usize| move || RENDER_AT[k].store(now_us(), Relaxed);
        type S = RenderSystems;
        let order = [
            S::PrepareMeshes,
            S::CreateViews,
            S::Specialize,
            S::PrepareViews,
            S::Queue,
            S::PhaseSort,
            S::Prepare,
            S::Render,
            S::Cleanup,
        ];
        let render_app = app.sub_app_mut(RenderApp);
        render_app.add_systems(Render, render(0).in_set(S::ExtractCommands));
        for (k, pair) in order.windows(2).enumerate() {
            render_app.add_systems(
                Render,
                render(k + 1).after(pair[0].clone()).before(pair[1].clone()),
            );
        }
        let parts = [
            S::PrepareResources,
            S::PrepareResourcesBatchPhases,
            S::PrepareResourcesWritePhaseBuffers,
            S::PrepareResourcesCollectPhaseBuffers,
            S::PrepareResourcesFlush,
            S::PrepareBindGroups,
        ];
        for (k, pair) in parts.windows(2).enumerate() {
            render_app.add_systems(
                Render,
                (move || PREPARE_AT[k].store(now_us(), Relaxed))
                    .after(pair[0].clone())
                    .before(pair[1].clone()),
            );
        }
        render_app.add_systems(
            Render,
            (
                (|cache: Res<PipelineCache>| {
                    RENDER_AT[9].store(now_us(), Relaxed);
                    let at = |k: usize| RENDER_AT[k].load(Relaxed);
                    RENDER_US.store(at(9).saturating_sub(at(0)), Relaxed);
                    let split: [f32; 9] = stages(&RENDER_AT);
                    let mut slowest = SLOWEST_RENDER.lock().unwrap();
                    if split.iter().sum::<f32>() > slowest.0.iter().sum::<f32>() {
                        let marks = [
                            at(6),
                            PREPARE_AT[0].load(Relaxed),
                            PREPARE_AT[1].load(Relaxed),
                            PREPARE_AT[2].load(Relaxed),
                            PREPARE_AT[3].load(Relaxed),
                            PREPARE_AT[4].load(Relaxed),
                            at(7),
                        ];
                        let prepare = std::array::from_fn(|k| {
                            marks[k + 1].saturating_sub(marks[k]) as f32 / 1000.0
                        });
                        *slowest = (split, prepare);
                    }
                    COMPILING.store(cache.waiting_pipelines().count() as u64, Relaxed);
                    if TIMING.load(Relaxed) {
                        RENDER_FRAMES.lock().unwrap().push(stages(&RENDER_AT));
                    }
                })
                .in_set(S::Cleanup),
                render_census.after(S::PhaseSort).before(S::Prepare),
            ),
        );
    }
}

/// A shader that failed in the render world, for the main thread to end the
/// run with: ending the process from the render thread can hang.
static SHADER_ERROR: Mutex<Option<String>> = Mutex::new(None);

/// Ends the run with an error, for a picture or a timing in which whatever
/// uses a failed shader would silently draw nothing.
fn shader_not_loaded(
    mut failed: MessageReader<AssetLoadFailedEvent<Shader>>,
    mut exit: MessageWriter<AppExit>,
) {
    let error = failed
        .read()
        .next()
        .map(|failed| format!("{}: {}", failed.path, failed.error))
        .or_else(|| SHADER_ERROR.lock().unwrap().take());
    if let Some(error) = error {
        eprintln!("pitstop-game: a shader failed, so nothing that uses it is drawn: {error}");
        exit.write(AppExit::from_code(3));
    }
}

/// A pipeline whose shader could not be made: the cache gives up on it.
fn shader_failed(cache: Res<PipelineCache>) {
    for pipeline in cache.pipelines() {
        if let CachedPipelineState::Err(
            err @ (ShaderCacheError::ProcessShaderError(_)
            | ShaderCacheError::CreateShaderModule(_)),
        ) = &pipeline.state
        {
            SHADER_ERROR.lock().unwrap().get_or_insert(err.to_string());
        }
    }
}

/// Closes the last frame's main-thread stages and opens this one's.
fn start_frame() {
    MAIN_AT[9].store(now_us(), Relaxed);
    let mut usage = USAGE.lock().unwrap();
    *usage = [usage[1], Usage::now()];
    if TIMING.load(Relaxed) && MAIN_AT[0].load(Relaxed) > 0 {
        MAIN_FRAMES.lock().unwrap().push(stages(&MAIN_AT));
    }
    MAIN_AT[0].store(now_us(), Relaxed);
}

/// What each mesh entity is, for counting them by kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Kind {
    /// A tile's own meshes: ground, roads, paint, buildings, landmarks.
    Tile,
    /// Trees as cards by the square, and drawn in full near the camera.
    TreeCards,
    TreeParts,
    Signals,
    ParkedNear,
    ParkedFar,
    Small,
    Large,
    Poles,
    /// The campus's free-standing objects.
    Campus,
    People,
    /// The player's car, the traffic, and anything else.
    Cars,
}

impl Kind {
    const ALL: [Kind; 12] = [
        Kind::Tile,
        Kind::TreeCards,
        Kind::TreeParts,
        Kind::Signals,
        Kind::ParkedNear,
        Kind::ParkedFar,
        Kind::Small,
        Kind::Large,
        Kind::Poles,
        Kind::Campus,
        Kind::People,
        Kind::Cars,
    ];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Kind::Tile => "tiles",
            Kind::TreeCards => "tree-cards",
            Kind::TreeParts => "tree-parts",
            Kind::Signals => "signals",
            Kind::ParkedNear => "parked",
            Kind::ParkedFar => "parked-far",
            Kind::Small => "small",
            Kind::Large => "large",
            Kind::Poles => "poles",
            Kind::Campus => "campus",
            Kind::People => "people",
            Kind::Cars => "cars",
        }
    }
}

/// Every mesh entity's kind, and the tile it stands in if any.
pub(crate) fn kinds(world: &mut World) -> HashMap<Entity, (Kind, Option<Entity>)> {
    let roots: std::collections::HashSet<Entity> = world
        .query_filtered::<Entity, With<TileRoot>>()
        .iter(world)
        .collect();
    let mut uses: HashMap<AssetId<Mesh>, u32> = HashMap::new();
    for mesh in world.query::<&Mesh3d>().iter(world) {
        *uses.entry(mesh.id()).or_default() += 1;
    }
    let mut query = world.query::<(
        Entity,
        &Mesh3d,
        Option<&Band>,
        Has<Grove>,
        Has<signals::Lamp>,
        Has<signals::Post>,
        Has<CampusObject>,
        Has<SkinnedMesh>,
        Has<bevy::camera::visibility::VisibilityRange>,
        Option<&ChildOf>,
    )>();
    query
        .iter(world)
        .map(
            |(e, mesh, band, grove, lamp, post, campus, skinned, ranged, parent)| {
                let tile = parent.map(ChildOf::parent).filter(|p| roots.contains(p));
                let shared = uses[&mesh.id()] > 1;
                let kind = match band {
                    _ if lamp || post => Kind::Signals,
                    _ if campus => Kind::Campus,
                    Some(Band::CarNear) => Kind::ParkedNear,
                    Some(Band::CarFar) => Kind::ParkedFar,
                    Some(Band::Small) => Kind::Small,
                    Some(Band::Large) => Kind::Large,
                    Some(Band::Pole | Band::Signal) => Kind::Poles,
                    None if grove => Kind::TreeCards,
                    None if skinned => Kind::People,
                    None if tile.is_none() => Kind::Cars,
                    None if !shared => Kind::Tile,
                    None if ranged => Kind::Campus,
                    None => Kind::TreeParts,
                };
                (e, (kind, tile))
            },
        )
        .collect()
}

/// The main world's half of the census, one line a kind.
fn census(world: &mut World) -> String {
    let kinds = kinds(world);
    // Every camera and sun by name; 2D cameras count too, as the suns cast
    // shadows for them.
    let mut names: Vec<(Entity, String)> = Vec::new();
    let mut seen: BTreeMap<String, Vec<Entity>> = BTreeMap::new();
    let mesh = TypeId::of::<Mesh3d>();
    let mut cameras = world.query::<(
        Entity,
        &Camera,
        &VisibleEntities,
        Has<OriginFocus>,
        Has<MirrorView>,
    )>();
    for (e, camera, visible, main, mirror) in cameras.iter(world) {
        let name = match (main, mirror) {
            (true, _) => "main".to_string(),
            (_, true) => "mirrors".to_string(),
            _ => format!("2d#{}", camera.order),
        };
        if camera.is_active && (main || mirror) {
            seen.insert(name.clone(), visible.get(mesh).to_vec());
        }
        names.push((e, name));
    }
    let mut suns = world.query::<(Entity, &CascadesVisibleEntities, Has<Sun>, Has<MirrorSun>)>();
    for (e, cascades, sun, mirror) in suns.iter(world) {
        let name = match (sun, mirror) {
            (true, _) => "sun",
            (_, true) => "mirror sun",
            _ => continue,
        };
        for (view, views) in &cascades.entities {
            let view = names.iter().find(|n| n.0 == *view).map_or("?", |n| &n.1);
            for (k, cascade) in views.iter().enumerate() {
                seen.insert(format!("{name}/{view} c{k}"), cascade.entities.clone());
            }
        }
        names.push((e, name.to_string()));
    }
    *VIEW_NAMES.lock().unwrap() = names;
    let mut lines = Vec::new();
    let total_entities = world.query::<Entity>().iter(world).count();
    lines.push(format!(
        "census: {total_entities} entities, {} with meshes; columns: entities, then drawn in {}",
        kinds.len(),
        seen.keys().cloned().collect::<Vec<_>>().join(", ")
    ));
    for kind in Kind::ALL {
        let count = kinds.values().filter(|k| k.0 == kind).count();
        let drawn: Vec<String> = seen
            .values()
            .map(|v| {
                v.iter()
                    .filter(|e| kinds.get(e).is_some_and(|k| k.0 == kind))
                    .count()
                    .to_string()
            })
            .collect();
        lines.push(format!(
            "  {:<11}{count:>7}  {}",
            kind.name(),
            drawn.join(" ")
        ));
    }
    let mut per_tile: HashMap<Entity, usize> = HashMap::new();
    for tile in kinds.values().filter_map(|k| k.1) {
        *per_tile.entry(tile).or_default() += 1;
    }
    let mut counts: Vec<usize> = per_tile.values().copied().collect();
    counts.sort_unstable();
    let most = counts.last().copied().unwrap_or(0);
    lines.push(format!(
        "  {} tiles, mesh entities a tile: median {}, most {most}",
        counts.len(),
        counts.get(counts.len() / 2).copied().unwrap_or(0),
    ));
    let budget = tile_budget(world.resource::<Graphics>().0);
    if most > budget {
        warn!("a tile holds {most} mesh entities, over the budget of {budget}");
    }
    lines.join("\n")
}

/// Counts each view's draws and instances, once asked.
#[allow(clippy::too_many_arguments)]
fn render_census(
    opaque: Option<Res<ViewBinnedRenderPhases<Opaque3d>>>,
    alpha: Option<Res<ViewBinnedRenderPhases<AlphaMask3d>>>,
    opaque_pre: Option<Res<ViewBinnedRenderPhases<Opaque3dPrepass>>>,
    alpha_pre: Option<Res<ViewBinnedRenderPhases<AlphaMask3dPrepass>>>,
    shadow: Option<Res<ViewBinnedRenderPhases<Shadow>>>,
    transparent: Option<Res<ViewSortedRenderPhases<Transparent3d>>>,
) {
    if !CENSUS_WANTED.swap(false, Relaxed) {
        return;
    }
    let names = VIEW_NAMES.lock().unwrap().clone();
    // A view by its camera, or a shadow view by its sun, camera and cascade.
    let label = |view: &RetainedViewEntity| {
        let name = |e: Entity| {
            names
                .iter()
                .find(|n| n.0 == e)
                .map_or("?", |n| n.1.as_str())
        };
        match view.auxiliary_entity {
            Some(camera) => format!(
                "{}/{} c{}",
                name(view.main_entity.id()),
                name(camera.id()),
                view.subview_index
            ),
            None => name(view.main_entity.id()).to_string(),
        }
    };
    // Per view, per pass: draws and instances.
    let mut views: BTreeMap<String, BTreeMap<&str, (usize, usize)>> = BTreeMap::new();
    fn binned<I: BinnedPhaseItem>(
        pass: &'static str,
        phases: Option<Res<ViewBinnedRenderPhases<I>>>,
        label: &dyn Fn(&RetainedViewEntity) -> String,
        views: &mut BTreeMap<String, BTreeMap<&str, (usize, usize)>>,
    ) {
        let Some(phases) = phases else { return };
        for (view, phase) in phases.0.iter() {
            let batched: usize = phase
                .batchable_meshes
                .values()
                .map(|b| b.entities().len())
                .sum();
            let single: usize = phase
                .unbatchable_meshes
                .values()
                .map(|u| u.entities.len())
                .sum();
            let draws = phase.multidrawable_meshes.len() + phase.batchable_meshes.len() + single;
            let entry = views
                .entry(label(view))
                .or_default()
                .entry(pass)
                .or_default();
            entry.0 += draws;
            entry.1 += batched + single;
        }
    }
    binned("opaque", opaque, &label, &mut views);
    binned("alpha", alpha, &label, &mut views);
    binned("prepass", opaque_pre, &label, &mut views);
    binned("alpha prepass", alpha_pre, &label, &mut views);
    binned("shadow", shadow, &label, &mut views);
    if let Some(phases) = transparent {
        for (view, phase) in phases.0.iter() {
            let entry = views
                .entry(label(view))
                .or_default()
                .entry("transparent")
                .or_default();
            entry.0 += phase.items.len();
            entry.1 += phase.items.len();
        }
    }
    let lines: Vec<String> = views
        .into_iter()
        .map(|(view, passes)| {
            let passes: Vec<String> = passes
                .into_iter()
                .map(|(pass, (draws, instances))| format!("{pass} {draws} draws {instances} items"))
                .collect();
            format!("  view {view}: {}", passes.join(", "))
        })
        .collect();
    *RENDER_CENSUS.lock().unwrap() = Some(lines.join("\n"));
}

/// The state of a bench run.
struct Run {
    start: f64,
    frames: Vec<f64>,
}

/// The main display's size in pixels and its pixels per point, which a
/// timing given no `--size` stands for.
#[cfg(target_os = "macos")]
pub fn main_display() -> Option<([u32; 2], f32)> {
    let mtm = objc2_foundation::MainThreadMarker::new()?;
    // The first screen is the one with the menu bar.
    let screen = objc2_app_kit::NSScreen::screens(mtm).first_retained()?;
    let (points, scale) = (screen.frame().size, screen.backingScaleFactor());
    let pixels = |points: f64| (points * scale).round() as u32;
    Some(([pixels(points.width), pixels(points.height)], scale as f32))
}

#[cfg(not(target_os = "macos"))]
pub fn main_display() -> Option<([u32; 2], f32)> {
    None
}

/// With `PITSTOP_BENCH_GO=<path>`, timing waits until that file exists, so
/// it can start in a window when the machine is quiet.
fn go() -> bool {
    std::env::var_os("PITSTOP_BENCH_GO").is_none_or(|p| std::path::Path::new(&p).exists())
}

fn measure(world: &mut World, mut run: Local<Option<Run>>) {
    let args = world.resource::<Args>().clone();
    let Some(seconds) = args.bench else {
        return;
    };
    if !ipc::READY.load(Relaxed) {
        return;
    }
    let time = world.resource::<Time<Real>>();
    let (now, ms) = (time.elapsed_secs_f64(), time.delta_secs_f64() * 1000.0);
    let run = run.get_or_insert_with(|| Run {
        start: now + SETTLE,
        frames: Vec::new(),
    });
    if !go() {
        if run.start < now + 1e8 {
            info!("bench waiting to go");
        }
        run.start = now + 1e9;
        return;
    }
    if run.start > now + 1e8 {
        world.resource_mut::<Autodrive>().on = true;
        run.start = now + SETTLE;
    }
    if now < run.start {
        return;
    }
    if run.frames.is_empty() {
        TIMING.store(true, Relaxed);
        info!("{}", census(world));
        CENSUS_WANTED.store(true, Relaxed);
    }
    run.frames.push(ms);
    if now - run.start < seconds {
        return;
    }
    TIMING.store(false, Relaxed);
    // The pixels per point the overlays and the world's share are sized by.
    let scale = args.scale.unwrap_or_else(|| {
        world
            .query_filtered::<&Window, With<PrimaryWindow>>()
            .iter(world)
            .next()
            .map_or(1.0, |w| w.resolution.base_scale_factor())
    });
    info!(
        "{}",
        summary(&args, scale, world, &mut run.frames, now - run.start)
    );
    if let Some(render) = RENDER_CENSUS.lock().unwrap().take() {
        info!("draws by view and pass:\n{render}");
    }
    world.write_message(AppExit::Success);
}

/// One line on the frames timed: their percentiles and the stages' medians.
fn summary(args: &Args, scale: f32, world: &World, frames: &mut [f64], span: f64) -> String {
    let n = frames.len();
    let [p10, median, p95, p99, worst] = percentiles(frames, [0.1, 0.5, 0.95, 0.99, 1.0]);
    let drawn = world.resource::<Drawn>().0;
    let medians = |names: &[&str], rows: Vec<Vec<f32>>| -> String {
        names
            .iter()
            .enumerate()
            .map(|(k, name)| {
                let mut column: Vec<f64> = rows.iter().map(|r| f64::from(r[k])).collect();
                format!("{name} {:.2}", percentiles(&mut column, [0.5])[0])
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let main = std::mem::take(&mut *MAIN_FRAMES.lock().unwrap());
    let render = std::mem::take(&mut *RENDER_FRAMES.lock().unwrap());
    let arrivals = std::mem::take(&mut *ARRIVALS.lock().unwrap());
    let slowest = arrivals.iter().copied().fold(0.0, f64::max);
    format!(
        "bench {}x{} ({:.0}x{:.0} points at {scale}x) drawn {}x{} {:?} {}: {n} frames, \
         10% {p10:.1} ms, median {median:.1} ms, 95% {p95:.1} ms, 99% {p99:.1} ms, worst \
         {worst:.1} ms, {:.0} fps; {} brought new mesh entities, the slowest of them \
         {slowest:.1} ms; {} pipelines made after ready\n  main: {}\n  render: {}",
        args.size[0],
        args.size[1],
        args.size[0] as f32 / scale,
        args.size[1] as f32 / scale,
        drawn.x,
        drawn.y,
        world.resource::<Graphics>().0,
        if world.resource::<View>().chase {
            "chase"
        } else {
            "seat"
        },
        n as f64 / span,
        arrivals.len(),
        crate::startup::LATE_PIPELINES.load(Relaxed),
        medians(&MAIN_STAGES, main.iter().map(|r| r.to_vec()).collect()),
        medians(&RENDER_STAGES, render.iter().map(|r| r.to_vec()).collect()),
    )
}

/// What arrived in one frame.
#[derive(Clone, Default)]
struct Arrived {
    tiles: usize,
    meshes: u32,
    images: u32,
    entities: Vec<Entity>,
}

/// Logs each slow frame once `ready` has been sent.
#[allow(clippy::too_many_arguments)]
fn watch(
    time: Res<Time<Real>>,
    player: Res<Player>,
    tiles: Res<Tiles>,
    mut meshes: MessageReader<AssetEvent<Mesh>>,
    mut images: MessageReader<AssetEvent<Image>>,
    spawned: Query<Entity, Added<Mesh3d>>,
    mut recent: Local<[Arrived; 3]>,
) {
    MAIN_AT[8].store(now_us(), Relaxed);
    let main = MAIN_AT[8]
        .load(Relaxed)
        .saturating_sub(MAIN_AT[0].load(Relaxed)) as f64
        / 1000.0;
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
        entities: spawned.iter().collect(),
    };
    let ms = time.delta_secs_f64() * 1000.0;
    if TIMING.load(Relaxed) && !recent[2].entities.is_empty() {
        ARRIVALS.lock().unwrap().push(ms);
    }
    let (slowest, prepare) = std::mem::take(&mut *SLOWEST_RENDER.lock().unwrap());
    if ms < SLOW || !ipc::READY.load(Relaxed) {
        return;
    }
    let p = player.now.pos;
    let render = RENDER_US.load(Relaxed) as f64 / 1000.0;
    let fmt = |split: &[f32]| -> String {
        let split: Vec<String> = split.iter().map(|ms| format!("{ms:.1}")).collect();
        split.join("/")
    };
    let arrived = recent.each_ref().map(|a| {
        format!(
            "{}t {}m {}i {}e",
            a.tiles,
            a.meshes,
            a.images,
            a.entities.len()
        )
    });
    let [then, now] = *USAGE.lock().unwrap();
    // This frame's main-thread stages so far, through `Last`.
    let split: [f32; 8] = stages(&MAIN_AT[..9]);
    info!(
        "slow frame at {:.2} s: {ms:.1} ms, main {main:.1} ms ({}), render {render:.1} ms, slowest render frame since the last ({}; prepare {}), cpu {:.1} ms, {} faults, {} preempted, {} compiling, at {:.0},{:.0}; arrived {}",
        time.elapsed_secs_f64(),
        fmt(&split),
        fmt(&slowest),
        fmt(&prepare),
        (now.cpu_us - then.cpu_us) as f64 / 1000.0,
        now.faults - then.faults,
        now.preempted - then.preempted,
        COMPILING.load(Relaxed),
        p.x,
        p.z,
        arrived.join(" | "),
    );
    let entities = recent.iter().flat_map(|a| a.entities.iter().copied());
    *SLOW_ARRIVALS.lock().unwrap() = Some((time.elapsed_secs_f64(), entities.collect()));
}

/// After a slow frame with mesh entities arriving, logs what they were.
fn name_arrivals(world: &mut World) {
    let Some((at, arrived)) = SLOW_ARRIVALS.lock().unwrap().take() else {
        return;
    };
    if arrived.is_empty() {
        return;
    }
    let kinds = kinds(world);
    let mut counts: BTreeMap<Kind, usize> = BTreeMap::new();
    for e in &arrived {
        if let Some(&(kind, _)) = kinds.get(e) {
            *counts.entry(kind).or_default() += 1;
        }
    }
    let counts: Vec<String> = counts
        .iter()
        .map(|(kind, n)| format!("{} {n}", kind.name()))
        .collect();
    info!("slow frame at {at:.2} s brought {}", counts.join(", "));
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
