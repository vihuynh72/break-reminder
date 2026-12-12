//! People on the campus: the crowd of `pitstop_crowd` on the campus's
//! paths and steps, drawn as students who walk, stand about and sit, and
//! who stop the car as a post would if it reaches one of them.
//!
//! The crowd steps in the fixed 60 Hz schedule around the car, as the
//! traffic does. Each person is a figure skinned to thirteen bones, posed
//! every frame from the crowd's walk cycle so the feet keep pace with the
//! ground (`gait`). Figures are fine near the camera and coarse further
//! out (`figure`). How many people there are, and how far out, follows the
//! quality level.

mod figure;
mod gait;
mod places;

use crate::car::Player;
use crate::ground::WorldGround;
use crate::input::Switches;
use crate::ipc::WORLD_LOADED;
use crate::origin::WorldPos;
use crate::world::sky::Graphics;
use bevy::{
    camera::{primitives::Aabb, visibility::VisibilityRange},
    light::NotShadowCaster,
    math::{DVec2, DVec3},
    mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    prelude::*,
};
use gait::{Act, Frame, Mind, JOINTS, TALL};
use pitstop_core::ipc::Quality;
use pitstop_crowd::{Car, Config, Crowd, Doing, Person};
use pitstop_traffic::PlayerObs;
use pitstop_vehicle::collide::{self, Post};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

/// Fine figures nearer the camera than this, m, and coarse ones beyond.
const NEAR: f32 = 30.0;
/// Seconds the crowd walks before the first frame, so it is under way.
const WARM_UP: f64 = 4.0;
/// People this near the car can stop it, m.
const REACH: f64 = 6.0;

pub struct PeoplePlugin;

impl Plugin for PeoplePlugin {
    fn build(&self, app: &mut App) {
        let (most, radius) = budget(app.world().resource::<crate::Args>().quality);
        let cfg = Config {
            most,
            riders: 0,
            radius,
            seed: 11,
        };
        app.insert_resource(People {
            crowd: Crowd::new(places::walkways(), places::seats(), cfg),
            warm: false,
            drawn: HashMap::new(),
            stamp: 0,
            took: Default::default(),
            frames: 0,
        })
        .add_systems(Startup, Looks::setup)
        .add_systems(FixedPostUpdate, step)
        .add_systems(Update, (settings, pose));
    }
}

/// The most people, and how far from the car they are, at each quality.
fn budget(quality: Quality) -> (usize, f64) {
    match quality {
        Quality::Low => (40, 110.0),
        Quality::Medium => (80, 150.0),
        Quality::High => (130, 190.0),
    }
}

#[derive(Resource)]
struct People {
    crowd: Crowd,
    warm: bool,
    /// Each person's drawn figure, and the step that last saw them.
    drawn: HashMap<u32, (Entity, u64)>,
    stamp: u64,
    /// Time spent stepping and posing since the last report, and the
    /// frames posed.
    took: [Duration; 2],
    frames: u32,
}

/// Where a person stands, which way they face and how far through their
/// walk they are.
type State = (DVec3, f64, f64);

/// A drawn person.
#[derive(Component)]
struct Walker {
    /// Their state before and after the last step.
    before: State,
    now: State,
    /// Meters a walk cycle, and their speed, m/s.
    stride: f64,
    speed: f64,
    doing: Doing,
    look: Option<DVec2>,
    /// How far the head is turned, rad.
    head: f32,
    /// Their height over the figure's.
    scale: f32,
    frame: Frame,
    quirk: f32,
    bones: [Entity; JOINTS],
}

/// Every outfit's frame, fine and coarse figure and bind poses, and the
/// one material they share, colored by their vertices.
#[derive(Resource)]
struct Looks {
    outfits: Vec<(
        Frame,
        [Handle<Mesh>; 2],
        Handle<SkinnedMeshInverseBindposes>,
    )>,
    material: Handle<StandardMaterial>,
}

impl Looks {
    fn setup(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    ) {
        let outfits = (0..figure::OUTFITS)
            .map(|n| {
                let (frame, fine) = figure::figure(n, true);
                let (_, coarse) = figure::figure(n, false);
                let bind = binds.add(SkinnedMeshInverseBindposes::from(figure::binds(&frame)));
                (frame, [meshes.add(fine), meshes.add(coarse)], bind)
            })
            .collect();
        let material = materials.add(StandardMaterial {
            perceptual_roughness: 0.85,
            reflectance: 0.3,
            ..default()
        });
        commands.insert_resource(Looks { outfits, material });
    }

    fn spawn(&self, commands: &mut Commands, p: &Person, state: State) -> Entity {
        let (frame, figures, bind) = &self.outfits[places::mix(p.id) as usize % self.outfits.len()];
        let scale = (p.height / f64::from(TALL)) as f32;
        let root = commands
            .spawn((
                WorldPos(state.0),
                Transform::from_rotation(Quat::from_rotation_y(state.1 as f32))
                    .with_scale(Vec3::splat(scale)),
                Visibility::default(),
            ))
            .id();
        let rest = frame.rest();
        let bones: [Entity; JOINTS] = std::array::from_fn(|k| {
            commands
                .spawn((Transform::from_translation(rest[k]), ChildOf(root)))
                .id()
        });
        // Room for a stride or a seated body's legs either way.
        let reach = Aabb::from_min_max(Vec3::new(-0.8, -0.1, -0.9), Vec3::new(0.8, 1.9, 0.9));
        let ranges = [
            VisibilityRange::abrupt(0.0, NEAR),
            VisibilityRange::abrupt(NEAR, f32::INFINITY),
        ];
        for (k, (mesh, range)) in figures.iter().zip(ranges).enumerate() {
            let mut figure = commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(self.material.clone()),
                SkinnedMesh {
                    inverse_bindposes: bind.clone(),
                    joints: bones.to_vec(),
                },
                reach,
                range,
                ChildOf(root),
            ));
            // A distant figure's shadow is a few pixels, and would be drawn
            // again into every shadow map.
            if k > 0 {
                figure.insert(NotShadowCaster);
            }
        }
        commands.entity(root).insert(Walker {
            before: state,
            now: state,
            stride: p.stride,
            speed: p.vel.length(),
            doing: p.doing,
            look: p.look,
            head: 0.0,
            scale,
            frame: *frame,
            quirk: (places::mix(p.id ^ 0x5bd1) % 1000) as f32 / 1000.0,
            bones,
        });
        root
    }
}

/// What people see of the car.
fn car(obs: &PlayerObs) -> Car {
    let ahead = DVec3::new(-obs.yaw.sin(), 0.0, -obs.yaw.cos());
    Car {
        pos: DVec2::new(obs.pos.x, obs.pos.z),
        yaw: obs.yaw,
        speed: obs.vel.dot(ahead),
        half: DVec2::new(obs.half_extents.x, obs.half_extents.z),
    }
}

/// Takes the quality level's number of people.
fn settings(graphics: Res<Graphics>, mut people: ResMut<People>) {
    if graphics.is_changed() {
        let (most, radius) = budget(graphics.0);
        people.crowd.resize(most, 0, radius);
    }
}

/// One fixed step, after the car has moved: anyone it has come up against
/// stops it as a post does; then the crowd walks on around it, and the
/// drawn people come, go and follow.
#[allow(clippy::too_many_arguments)]
fn step(
    mut commands: Commands,
    time: Res<Time>,
    (mut player, switches): (ResMut<Player>, Res<Switches>),
    world: Res<WorldGround>,
    looks: Option<Res<Looks>>,
    mut people: ResMut<People>,
    mut walkers: Query<&mut Walker>,
) {
    let Some(looks) = looks.filter(|_| WORLD_LOADED.load(Relaxed)) else {
        return;
    };
    let people = &mut *people;
    let dt = time.delta_secs_f64();
    let at = player.now.pos;
    let posts: Vec<Post> = people
        .crowd
        .people()
        .iter()
        .filter(|p| p.pos.distance(DVec2::new(at.x, at.z)) < REACH)
        .map(|p| Post {
            at: p.pos,
            radius: match p.doing {
                Doing::Sit(h) if h < 0.2 => 0.4,
                _ => 0.25,
            },
        })
        .collect();
    if !posts.is_empty() {
        collide::resolve_posts(&mut player.car, &posts);
        player.now = player.car.telemetry();
    }
    let car = car(&player.observe(&switches));
    if !people.warm {
        people.warm = true;
        for _ in 0..(WARM_UP / dt) as u32 {
            people.crowd.step(dt, &car);
        }
    }
    let start = Instant::now();
    people.crowd.step(dt, &car);
    people.took[0] += start.elapsed();
    people.stamp += 1;
    let stamp = people.stamp;
    if stamp % 600 == 0 {
        let [step, posed] = people.took.map(|t| t.as_secs_f64() * 1000.0);
        info!(
            "people: {} near the car, {:.2} ms a step, {:.2} ms a frame posing them",
            people.crowd.people().len(),
            step / 600.0,
            posed / f64::from(people.frames.max(1)),
        );
        (people.took, people.frames) = (Default::default(), 0);
    }
    for p in people.crowd.people() {
        let drawn = people.drawn.get_mut(&p.id);
        let mut walker = drawn.as_ref().and_then(|d| walkers.get_mut(d.0).ok());
        let guess = walker.as_ref().map_or(at.y, |w| w.now.0.y);
        let state = (
            world.settle(DVec3::new(p.pos.x, guess, p.pos.y)),
            p.yaw,
            p.phase,
        );
        match (drawn, walker.as_mut()) {
            (Some(d), Some(w)) => {
                d.1 = stamp;
                w.before = w.now;
                w.now = state;
                (w.stride, w.speed, w.doing, w.look) = (p.stride, p.vel.length(), p.doing, p.look);
            }
            (Some(d), None) => d.1 = stamp,
            (None, _) => {
                let e = looks.spawn(&mut commands, p, state);
                people.drawn.insert(p.id, (e, stamp));
            }
        }
    }
    people.drawn.retain(|_, &mut (entity, seen)| {
        if seen != stamp {
            commands.entity(entity).despawn();
        }
        seen == stamp
    });
}

/// Places each person between the last two steps and poses their bones.
fn pose(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    mut walkers: Query<(&mut Walker, &mut WorldPos, &mut Transform)>,
    mut bones: Query<&mut Transform, Without<Walker>>,
    mut people: ResMut<People>,
) {
    let start = Instant::now();
    let a = fixed.overstep_fraction_f64();
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    for (mut w, mut at, mut transform) in &mut walkers {
        let ((p0, y0, f0), (p1, y1, f1)) = (w.before, w.now);
        let yaw = y0 + ((y1 - y0 + PI).rem_euclid(TAU) - PI) * a;
        let pos = p0.lerp(p1, a);
        at.0 = pos;
        transform.rotation = Quat::from_rotation_y(yaw as f32);
        // The head turns to what they look at, unless it is behind them.
        let look = w.look.map_or(0.0, |q| {
            let d = q - DVec2::new(pos.x, pos.z);
            let turn = ((-d.x).atan2(-d.y) - yaw + PI).rem_euclid(TAU) - PI;
            if turn.abs() < 1.7 {
                turn as f32
            } else {
                0.0
            }
        });
        w.head += (look - w.head) * (1.0 - (-4.0 * dt).exp());
        let act = match w.doing {
            Doing::Sit(h) => Act::Sit {
                height: h as f32 / w.scale,
            },
            _ => Act::Walk {
                phase: (f0 + (f1 - f0) * a).rem_euclid(1.0) as f32,
                stride: w.stride as f32 / w.scale,
                amount: ((w.speed as f32 - 0.15) / 0.45).clamp(0.0, 1.0),
            },
        };
        let mind = Mind {
            look: w.head,
            t: t + 50.0 * w.quirk,
            quirk: w.quirk,
            // About one in six reads their phone.
            phone: w.quirk > 0.83,
        };
        let posed = gait::pose(&w.frame, act, mind);
        for (bone, &entity) in posed.iter().zip(&w.bones) {
            if let Ok(mut b) = bones.get_mut(entity) {
                b.translation = bone.pos;
                b.rotation = bone.rot;
            }
        }
    }
    people.took[1] += start.elapsed();
    people.frames += 1;
}
