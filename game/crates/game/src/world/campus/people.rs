//! People on the campus: the crowd of `pitstop_crowd` on the campus's
//! paths and steps, drawn as students who walk, stand about and sit, and
//! who stop the car as a post would if it reaches one of them.
//!
//! The crowd steps in the fixed 60 Hz schedule around the car, as the
//! traffic does. Each person is a figure skinned to thirteen bones, posed
//! every frame from the crowd's walk cycle so the feet keep pace with the
//! ground (`gait`). Figures are fine near the camera and coarse further
//! out (`figure`). A few ride bikes, boards and scooters (`rides`), their
//! cranks and pushes in step with the ground too (`riding`). How many
//! people there are, and how far out, follows the quality level.

mod figure;
mod gait;
mod places;
mod rides;
mod riding;

use crate::car::Player;
use crate::clock::WorldClock;
use crate::firsts::{nothing_to_hide, AddSample, Sample};
use crate::ground::WorldGround;
use crate::input::Switches;
use crate::ipc::WORLD_LOADED;
use crate::origin::WorldPos;
use crate::race::Racing;
use crate::step::Step;
use crate::traffic_view::Traffic;
use crate::world::{lamps::Takes, sky::Graphics};
use bevy::{
    camera::{primitives::Aabb, visibility::VisibilityRange},
    light::NotShadowCaster,
    math::{DVec2, DVec3},
    mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    prelude::*,
};
use gait::{Act, Frame, Mind, JOINTS, TALL};
use pitstop_core::ipc::Quality;
use pitstop_crowd::{Car, Config, Crowd, Doing, Person, Ride};
use pitstop_map::graph::{ConnId, Light, RoadGraph};
use pitstop_traffic::{Crossing, PlayerObs, Vehicle};
use pitstop_vehicle::collide::{self, Post};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;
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
        let (most, riders, radius) = budget(app.world().resource::<crate::Args>().quality);
        let graph = app.world().resource::<crate::world::Roads>().0.clone();
        let (walkways, crosswalks) = places::walkways(&graph);
        let cfg = Config {
            most,
            riders,
            radius,
            seed: 11,
        };
        app.insert_resource(People {
            crowd: Crowd::new(walkways, places::seats(), cfg),
            crosswalks,
            graph: graph.clone(),
            warm: false,
            drawn: HashMap::new(),
            stamp: 0,
            took: Default::default(),
            frames: 0,
        })
        .add_systems(Startup, Looks::setup)
        .add_systems(FixedPostUpdate, step.in_set(Step::People))
        .add_systems(Update, (settings, pose))
        .add_sample(Sample {
            show: Looks::sample,
            hide: nothing_to_hide,
        });
    }
}

/// The most people, the most of them riding, and how far from the car
/// they are, at each quality.
fn budget(quality: Quality) -> (usize, usize, f64) {
    match quality {
        Quality::Low => (40, 2, 110.0),
        Quality::Medium => (80, 5, 150.0),
        Quality::High => (130, 8, 190.0),
    }
}

/// Paints for frames, decks and stems.
const PAINTS: [[f32; 3]; 6] = [
    [0.05, 0.05, 0.06],
    [0.85, 0.85, 0.83],
    [0.07, 0.2, 0.5],
    [0.55, 0.08, 0.07],
    [0.45, 0.46, 0.47],
    [0.12, 0.38, 0.36],
];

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
    /// The crosswalks people use, by number, and the roads they cross.
    crosswalks: Vec<places::Crosswalk>,
    graph: Arc<RoadGraph>,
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
    /// What they ride, its wheels' pivots and radius, and a bike's cranks.
    ride: Option<(Ride, Vec<Entity>, f32, Option<Entity>)>,
}

/// A ride's fine and coarse frame, wheel and cranks, where its wheels turn,
/// and how big they are.
struct RideLook {
    frame: [Handle<Mesh>; 2],
    wheel: [Handle<Mesh>; 2],
    cranks: Option<[Handle<Mesh>; 2]>,
    axles: Vec<Vec3>,
    radius: f32,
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
    /// Each ride in each paint.
    rides: Vec<(Ride, RideLook)>,
    material: Handle<StandardMaterial>,
}

impl Looks {
    fn setup(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
        mut takes: ResMut<Takes>,
    ) {
        let outfits = (0..figure::OUTFITS)
            .map(|n| {
                let (frame, fine) = figure::figure(n, true);
                let (_, coarse) = figure::figure(n, false);
                let bind = binds.add(SkinnedMeshInverseBindposes::from(figure::binds(&frame)));
                (frame, [meshes.add(fine), meshes.add(coarse)], bind)
            })
            .collect();
        let mut rides = Vec::new();
        for ride in [Ride::Bike, Ride::Board, Ride::Scooter] {
            for paint in PAINTS {
                let [fine, coarse] = [true, false].map(|fine| {
                    rides::parts(ride, figure::rgb(paint[0], paint[1], paint[2]), fine)
                });
                let look = RideLook {
                    axles: fine.axles,
                    radius: fine.radius,
                    cranks: fine
                        .cranks
                        .zip(coarse.cranks)
                        .map(|(a, b)| [a, b].map(|m| meshes.add(m))),
                    frame: [fine.frame, coarse.frame].map(|m| meshes.add(m)),
                    wheel: [fine.wheel, coarse.wheel].map(|m| meshes.add(m)),
                };
                rides.push((ride, look));
            }
        }
        let material = materials.add(StandardMaterial {
            perceptual_roughness: 0.85,
            reflectance: 0.3,
            ..default()
        });
        takes.add([&material]);
        commands.insert_resource(Looks {
            outfits,
            rides,
            material,
        });
    }

    /// For `firsts`: a person, fine and coarse, and a ride of each kind, on
    /// each stand, drawn as a person and their ride are.
    fn sample(world: &mut World, stands: [Entity; 2]) -> bool {
        let looks = world.resource::<Looks>();
        let (frame, figures, bind) = looks.outfits[0].clone();
        let material = looks.material.clone();
        let mut parts: Vec<[Handle<Mesh>; 2]> = Vec::new();
        for ride in [Ride::Bike, Ride::Board, Ride::Scooter] {
            if let Some((_, look)) = looks.rides.iter().find(|(r, _)| *r == ride) {
                parts.extend([look.frame.clone(), look.wheel.clone()]);
                parts.extend(look.cranks.clone());
            }
        }
        for stand in stands {
            let rest = frame.rest();
            let bones: Vec<Entity> = (0..JOINTS)
                .map(|k| {
                    let bone = (Transform::from_translation(rest[k]), ChildOf(stand));
                    world.spawn(bone).id()
                })
                .collect();
            for (k, mesh) in figures.iter().enumerate() {
                let skin = SkinnedMesh {
                    inverse_bindposes: bind.clone(),
                    joints: bones.clone(),
                };
                let mut figure = world.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    skin,
                    ChildOf(stand),
                ));
                if k > 0 {
                    figure.insert(NotShadowCaster);
                }
            }
            for [fine, coarse] in &parts {
                let draw =
                    |mesh: &Handle<Mesh>| (Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()));
                world.spawn((draw(fine), ChildOf(stand)));
                world.spawn((draw(coarse), NotShadowCaster, ChildOf(stand)));
            }
        }
        true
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
        let ride = p.ride.map(|ride| {
            let paint = places::mix(p.id ^ 0x2c9e) as usize % PAINTS.len();
            let looks = self.rides.iter().filter(|(r, _)| *r == ride);
            let (_, look) = looks
                .clone()
                .nth(paint)
                .unwrap_or_else(|| looks.clone().next().unwrap());
            self.ride(commands, root, ride, look)
        });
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
            ride,
        });
        root
    }

    /// Draws `look` under `root`, fine near and coarse far, and gives back
    /// what turns.
    fn ride(
        &self,
        commands: &mut Commands,
        root: Entity,
        ride: Ride,
        look: &RideLook,
    ) -> (Ride, Vec<Entity>, f32, Option<Entity>) {
        let pivot = |commands: &mut Commands, at: Vec3, parent: Entity| {
            let place = (Transform::from_translation(at), Visibility::default());
            commands.spawn((place, ChildOf(parent))).id()
        };
        let wheels: Vec<Entity> = look
            .axles
            .iter()
            .map(|&at| pivot(commands, at, root))
            .collect();
        let cranks = look
            .cranks
            .as_ref()
            .map(|_| pivot(commands, rides::CRANK, root));
        let mut parts = vec![(&look.frame, root)];
        parts.extend(wheels.iter().map(|&w| (&look.wheel, w)));
        if let (Some(meshes), Some(c)) = (&look.cranks, cranks) {
            // The cranks are built round the crank point, which they turn about.
            parts.push((meshes, pivot(commands, -rides::CRANK, c)));
        }
        for (meshes, parent) in parts {
            for (k, mesh) in meshes.iter().enumerate() {
                let range = if k == 0 {
                    VisibilityRange::abrupt(0.0, NEAR)
                } else {
                    VisibilityRange::abrupt(NEAR, f32::INFINITY)
                };
                let mut part = commands.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(self.material.clone()),
                    range,
                    ChildOf(parent),
                ));
                if k > 0 {
                    part.insert(NotShadowCaster);
                }
            }
        }
        (ride, wheels, look.radius, cranks)
    }
}

/// Whether people may step onto `crosswalk` now: the street it crosses has
/// a red long enough for them to cross before it turns green, and no car
/// is on the crosswalk or about to drive over it.
fn walk(graph: &RoadGraph, crosswalk: &places::Crosswalk, cars: &[Vehicle], t: f64) -> bool {
    let signal = &graph.signals[crosswalk.signal as usize];
    let ([a, b], needed) = (crosswalk.ends, needed(crosswalk));
    let red = |dt: f64| {
        let all = |c: &ConnId| signal.light(*c, t + dt) == Light::Red;
        crosswalk.along.iter().all(all)
    };
    // Where each car will be over the next three seconds; one waiting at
    // its line stays where it is.
    let clear = cars.iter().all(|v| {
        let ahead = DVec2::new(-v.yaw.sin(), -v.yaw.cos()) * v.speed;
        let p = DVec2::new(v.pos.x, v.pos.z);
        (0..=6).all(|k| apart(p + ahead * (f64::from(k) * 0.5), a, b) > 2.5)
    });
    clear && [0.0, needed / 2.0, needed].into_iter().all(red)
}

/// Seconds it takes to cross at a slow walk, with a moment to spare.
fn needed(crosswalk: &places::Crosswalk) -> f64 {
    let [a, b] = crosswalk.ends;
    a.distance(b) / 1.0 + 2.0
}

/// Whether `p` stands at one end of `crosswalk` until it opens.
fn waits(p: &Person, crosswalk: &places::Crosswalk) -> bool {
    let near = |end: &DVec2| p.pos.distance(*end) < 2.0;
    p.doing == Doing::Walk && p.vel.length() < 0.3 && crosswalk.ends.iter().any(near)
}

/// How far `p` is from the piece from `a` to `b`.
fn apart(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let d = b - a;
    p.distance(a + d * ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0))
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
        let (most, riders, radius) = budget(graphics.0);
        people.crowd.resize(most, riders, radius);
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
    (clock, racing): (Res<WorldClock>, Res<Racing>),
    mut traffic: Option<ResMut<Traffic>>,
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
        .map(|p| {
            let walker = people.drawn.get(&p.id).and_then(|d| walkers.get(d.0).ok());
            let y = walker.map_or(at.y, |w| w.now.0.y);
            let radius = match p.doing {
                Doing::Sit(h) if h < 0.2 => 0.4,
                _ => 0.25,
            };
            Post::standing(DVec3::new(p.pos.x, y, p.pos.y), radius, p.height)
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
    let cars = traffic.as_ref().map_or(&[][..], |t| t.cars());
    let mut opened = 0;
    let roam = racing.rules().roam;
    for (k, crosswalk) in people.crosswalks.iter().enumerate() {
        // Nobody sets out before a race or a chase.
        let open = roam && walk(&people.graph, crosswalk, cars, clock.0);
        people.crowd.open(k as u32, open);
        opened += usize::from(open);
    }
    let start = Instant::now();
    people.crowd.step(dt, &car);
    people.took[0] += start.elapsed();
    // Cars wait at their lines while anyone is out on a crosswalk they would
    // drive through.
    if let Some(traffic) = traffic.as_mut() {
        let used = people.crowd.crossings_in_use();
        let held: Vec<ConnId> = used
            .iter()
            .flat_map(|&k| people.crosswalks[k as usize].across.iter().copied())
            .collect();
        traffic.sim.hold(&held);
        // The lights take note of them and of those who wait to cross.
        let crowd = people.crowd.people();
        traffic
            .sim
            .people(people.crosswalks.iter().enumerate().filter_map(|(k, x)| {
                let out = used.contains(&(k as u32));
                let someone = out || crowd.iter().any(|p| waits(p, x));
                someone.then(|| Crossing {
                    signal: x.signal,
                    along: &x.along,
                    secs: needed(x),
                    out,
                })
            }));
    }
    people.stamp += 1;
    let stamp = people.stamp;
    if stamp.is_multiple_of(600) {
        let [step, posed] = people.took.map(|t| t.as_secs_f64() * 1000.0);
        info!(
            "people: {} near the car, {:.2} ms a step, {:.2} ms a frame posing them; \
             {} of {} crosswalks open, {} in use",
            people.crowd.people().len(),
            step / 600.0,
            posed / f64::from(people.frames.max(1)),
            opened,
            people.crosswalks.len(),
            people.crowd.crossings_in_use().len(),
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
        let phase = f0 + (f1 - f0) * a;
        let amount = ((w.speed as f32 - 0.15) / 0.45).clamp(0.0, 1.0);
        let mind = Mind {
            look: w.head,
            t: t + 50.0 * w.quirk,
            quirk: w.quirk,
            // About one in six on foot reads their phone.
            phone: w.quirk > 0.83 && w.ride.is_none(),
        };
        let cycle = w.stride as f32 / w.scale;
        let posed = match (&w.ride, w.doing) {
            (Some((ride, ..)), _) => riding::pose(
                &w.frame,
                *ride,
                phase.rem_euclid(1.0) as f32,
                cycle,
                amount,
                mind,
            ),
            (None, Doing::Sit(h)) => {
                let height = h as f32 / w.scale;
                gait::pose(&w.frame, Act::Sit { height }, mind)
            }
            (None, _) => {
                let phase = phase.rem_euclid(1.0) as f32;
                let walk = Act::Walk {
                    phase,
                    stride: cycle,
                    amount,
                };
                gait::pose(&w.frame, walk, mind)
            }
        };
        for (bone, &entity) in posed.iter().zip(&w.bones) {
            if let Ok(mut b) = bones.get_mut(entity) {
                b.translation = bone.pos;
                b.rotation = bone.rot;
            }
        }
        // Wheels roll and cranks turn with the distance ridden.
        if let Some((_, wheels, radius, cranks)) = &w.ride {
            let rolled = (phase * w.stride / f64::from(radius * w.scale)).rem_euclid(TAU);
            let spin = Quat::from_rotation_x(-rolled as f32);
            let turn = Quat::from_rotation_x(-(TAU * phase.rem_euclid(1.0)) as f32);
            let turning = wheels
                .iter()
                .map(|&e| (e, spin))
                .chain(cranks.map(|e| (e, turn)));
            for (e, rotation) in turning {
                if let Ok(mut t) = bones.get_mut(e) {
                    t.rotation = rotation;
                }
            }
        }
    }
    people.took[1] += start.elapsed();
    people.frames += 1;
}
