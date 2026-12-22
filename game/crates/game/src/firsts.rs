//! Firsts: everything a break can draw is drawn once behind the loading
//! picture, so its pipelines are made before `ready`. The engine makes a
//! pipeline in the frame that first draws something new, which on macOS
//! freezes that frame: tens of milliseconds, seconds on a cold start.
//!
//! Once the sky's light is kept, the main camera and the mirrors' camera look
//! right round with a wide view, and the main camera once from the seat the
//! drive does not start in, driver's or chase, which covers whatever stands
//! near the start. What the start may not
//! have near it is covered by [`Sample`]s: each plugin that draws a kind only
//! now and then (people, the map, the search box) adds one with
//! [`AddSample::add_sample`], which shows one of each of its kind on stands
//! just ahead of and behind the camera, or opens its view, until `ready`.
//! A new kind of thing needs its sample here; `first-use.sh` and `--strict`
//! catch one that was forgotten.

use crate::camera::View;
use crate::car::mirrors::MirrorView;
use crate::ipc::{READY, SKY_KEPT};
use crate::origin::OriginFocus;
use bevy::{
    camera::{CameraOutputMode, NormalizedRenderTarget},
    core_pipeline::blit::{BlitPipeline, BlitPipelineKey},
    ecs::entity::ContainsEntity,
    prelude::*,
    render::{
        camera::ExtractedCamera,
        render_resource::{BlendState, PipelineCache, SpecializedRenderPipelines},
        sync_world::MainEntity,
        view::{ExtractedWindow, ResolvedCompositingSpace},
        Render, RenderApp, RenderSystems,
    },
};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Set once the cameras have looked round, and once every sample is up.
static LOOKED: AtomicBool = AtomicBool::new(false);
static SHOWN: AtomicBool = AtomicBool::new(false);

/// Whether all is drawn that `ready` waits on, beside its quiet frames.
pub fn done() -> bool {
    LOOKED.load(Relaxed) && SHOWN.load(Relaxed)
}

/// Frames the cameras spend looking round, a quarter turn each, and then
/// from the other seat.
const LOOK: u32 = 8;
const OTHER: u32 = 3;

/// Something the game draws only now and then. `show` puts one of each of
/// its kind up, under the two stands it is given if it is a mesh (ahead of
/// the main camera and behind it, where the mirrors look, a thousandth of
/// their size: below the dashboard's edge from the seat should a frame of
/// them show), or by opening its view; it says false if what it needs has
/// not loaded yet, and is asked again the next frame. The stands go at
/// `ready`, with whatever stands on them; `hide` closes whatever else
/// `show` opened.
pub struct Sample {
    pub show: fn(&mut World, [Entity; 2]) -> bool,
    pub hide: fn(&mut World),
}

#[derive(Resource, Default)]
struct Samples(Vec<Sample>);

pub trait AddSample {
    fn add_sample(&mut self, sample: Sample) -> &mut Self;
}

impl AddSample for App {
    fn add_sample(&mut self, sample: Sample) -> &mut Self {
        self.world_mut()
            .get_resource_or_init::<Samples>()
            .0
            .push(sample);
        self
    }
}

/// A sample's own `hide` for those with nothing to close.
pub fn nothing_to_hide(_: &mut World) {}

pub struct FirstsPlugin;

impl Plugin for FirstsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Samples>()
            .add_systems(Update, (look_around.after(crate::camera::follow), samples));
        app.sub_app_mut(RenderApp)
            .add_systems(Render, window_blit.in_set(RenderSystems::Prepare));
    }
}

/// Once the sky's light is kept, turns the main camera and the mirrors'
/// camera right round with a wide view, twice, then puts the main camera
/// in the other seat for a few frames, then puts all back.
fn look_around(
    mut mirrors: Query<(&mut Transform, &mut Projection), With<MirrorView>>,
    mut main: Query<(&mut Transform, &mut Projection), (With<OriginFocus>, Without<MirrorView>)>,
    mut view: ResMut<View>,
    mut step: Local<u32>,
    mut saved: Local<Vec<(Transform, f32)>>,
    mut main_rest: Local<Option<(Transform, f32)>>,
    mut chase: Local<bool>,
) {
    if LOOKED.load(Relaxed) || !SKY_KEPT.load(Relaxed) {
        return;
    }
    if *step == 0 {
        *chase = view.chase;
    }
    let turn = std::f32::consts::FRAC_PI_2 * (*step % 4) as f32;
    for (i, (mut transform, mut projection)) in mirrors.iter_mut().enumerate() {
        let Projection::Perspective(p) = &mut *projection else {
            continue;
        };
        if i >= saved.len() {
            saved.push((*transform, p.fov));
        }
        let (rest, fov) = saved[i];
        if *step < LOOK {
            transform.rotation = rest.rotation * Quat::from_rotation_y(turn);
            p.fov = 1.7;
        } else {
            (*transform, p.fov) = (rest, fov);
        }
    }
    // From the seat the main camera is placed afresh each frame, after which
    // this turns it; a free camera is put back as it was.
    for (mut transform, mut projection) in &mut main {
        let Projection::Perspective(p) = &mut *projection else {
            continue;
        };
        let (rest, fov) = *main_rest.get_or_insert((*transform, p.fov));
        if *step < LOOK {
            transform.rotation *= Quat::from_rotation_y(turn);
            p.fov = 1.7;
        } else if *step == LOOK {
            (*transform, p.fov) = (rest, fov);
        }
    }
    view.chase = (LOOK..LOOK + OTHER).contains(&*step) != *chase;
    if *step == LOOK + OTHER {
        LOOKED.store(true, Relaxed);
    }
    *step += 1;
}

/// Shows every sample once the sky's light is kept, and takes them down at
/// `ready`.
fn samples(world: &mut World, mut stands: Local<Option<[Entity; 2]>>, mut shown: Local<Vec<bool>>) {
    if READY.load(Relaxed) {
        if let Some(stands) = stands.take() {
            for stand in stands {
                world.entity_mut(stand).despawn();
            }
            world.resource_scope(|world, samples: Mut<Samples>| {
                for sample in &samples.0 {
                    (sample.hide)(world);
                }
            });
        }
        return;
    }
    if SHOWN.load(Relaxed) || !SKY_KEPT.load(Relaxed) {
        return;
    }
    let Some(camera) = world
        .query_filtered::<Entity, With<OriginFocus>>()
        .iter(world)
        .next()
    else {
        return;
    };
    let up = *stands.get_or_insert_with(|| {
        [-6.0, 6.0].map(|z| {
            let at = Transform::from_xyz(0.0, -1.0, z).with_scale(Vec3::splat(0.001));
            world
                .spawn((at, Visibility::default(), ChildOf(camera)))
                .id()
        })
    });
    world.resource_scope(|world, samples: Mut<Samples>| {
        shown.resize(samples.0.len(), false);
        for (sample, shown) in samples.0.iter().zip(shown.iter_mut()) {
            *shown = *shown || (sample.show)(world, up);
        }
    });
    SHOWN.store(shown.iter().all(|&s| s), Relaxed);
}

/// While the window is hidden its surface gives no picture to draw on, so
/// the engine would make the pipeline that copies each camera's frame onto
/// it in the first frame it is shown. Made here before `ready` instead, keyed
/// as the engine's upscaling keys it, from the surface's format.
fn window_blit(
    windows: Query<(&MainEntity, &ExtractedWindow)>,
    cameras: Query<(&ExtractedCamera, Option<&ResolvedCompositingSpace>)>,
    cache: Res<PipelineCache>,
    blit: Res<BlitPipeline>,
    mut pipelines: ResMut<SpecializedRenderPipelines<BlitPipeline>>,
) {
    if READY.load(Relaxed) {
        return;
    }
    for (camera, space) in &cameras {
        let Some(NormalizedRenderTarget::Window(on)) = &camera.target else {
            continue;
        };
        let format = windows
            .iter()
            .find(|(main, _)| main.id() == on.entity())
            .and_then(|(_, w)| w.swap_chain_texture_format);
        let Some(format) = format else {
            continue;
        };
        let blend_state = match camera.output_mode {
            CameraOutputMode::Skip => None,
            CameraOutputMode::Write {
                blend_state: None, ..
            } if camera.sorted_camera_index_for_target > 0 => Some(BlendState::ALPHA_BLENDING),
            CameraOutputMode::Write { blend_state, .. } => blend_state,
        };
        let key = BlitPipelineKey {
            target_format: format.add_srgb_suffix(),
            blend_state,
            samples: 1,
            source_space: ResolvedCompositingSpace::space(space),
        };
        pipelines.specialize(&cache, &blit, key);
    }
}
