//! Draws the traffic simulation's vehicles in the world. The simulation steps
//! in the fixed 60 Hz schedule around the player's car; the cars are drawn
//! between its last two steps.

mod body;

use crate::car::Player;
use crate::clock::WorldClock;
use crate::input::Switches;
use crate::ipc::WORLD_LOADED;
use crate::origin::WorldPos;
use crate::world::Roads;
use bevy::{light::NotShadowCaster, math::DVec3, prelude::*};
use body::{mix, Part, Style, STYLES};
use pitstop_core::ipc::TrafficLevel;
use pitstop_map::graph::RoadGraph;
use pitstop_traffic::{TrafficConfig, TrafficSim, Vehicle};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;

/// The hour traffic runs at, to match the mid-afternoon sun.
// shortcut: a fixed hour; follow the world's time of day once it has one.
const HOUR: f32 = 14.0;
/// Seconds of traffic run before the first frame, so queues have formed.
const WARM_UP: f64 = 15.0;

pub struct TrafficViewPlugin;

impl Plugin for TrafficViewPlugin {
    fn build(&self, app: &mut App) {
        let graph = app.world().resource::<Roads>().0.clone();
        app.insert_resource(Traffic::new(graph, TrafficLevel::default()))
            .init_resource::<Drawn>()
            .add_systems(Startup, Looks::setup)
            .add_systems(FixedPostUpdate, step)
            .add_systems(Update, place);
    }
}

#[derive(Resource)]
pub struct Traffic {
    pub sim: TrafficSim,
    warm: bool,
}

impl Traffic {
    fn new(graph: Arc<RoadGraph>, level: TrafficLevel) -> Self {
        let cfg = TrafficConfig {
            level,
            ..TrafficConfig::default()
        };
        Self {
            sim: TrafficSim::new(graph, cfg),
            warm: false,
        }
    }
}

/// The drawn car of each vehicle id, and the step that last saw it.
#[derive(Resource, Default)]
struct Drawn {
    cars: HashMap<u32, (Entity, u64)>,
    stamp: u64,
}

/// A drawn car: its pose before and after the last step, as (position, yaw).
#[derive(Component)]
struct Car {
    before: (DVec3, f64),
    now: (DVec3, f64),
}

/// The shared meshes and materials every car is drawn from.
#[derive(Resource)]
struct Looks {
    /// Each style's meshes, by part.
    meshes: Vec<Vec<(Part, Handle<Mesh>)>>,
    /// Paints with how common each is, out of their sum.
    paints: Vec<(u32, Handle<StandardMaterial>)>,
    white: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    trim: Handle<StandardMaterial>,
    tire: Handle<StandardMaterial>,
    rim: Handle<StandardMaterial>,
    plate: Handle<StandardMaterial>,
    /// Head, tail and signal lamps, unlit and lit.
    head: [Handle<StandardMaterial>; 2],
    tail: [Handle<StandardMaterial>; 2],
    signal: [Handle<StandardMaterial>; 2],
}

impl Looks {
    fn setup(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
    ) {
        let mat = |materials: &mut Assets<StandardMaterial>, rgb: [f32; 3], metal, rough| {
            materials.add(StandardMaterial {
                base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
                metallic: metal,
                perceptual_roughness: rough,
                ..default()
            })
        };
        let m = &mut *materials;
        // Roughly how often each color is seen on the road.
        let paints = [
            (22, [0.82, 0.83, 0.83], 0.0, 0.3),
            (18, [0.015, 0.015, 0.018], 0.0, 0.2),
            (14, [0.55, 0.56, 0.58], 0.8, 0.3),
            (15, [0.22, 0.23, 0.24], 0.6, 0.35),
            (7, [0.03, 0.06, 0.16], 0.4, 0.3),
            (4, [0.12, 0.25, 0.5], 0.3, 0.3),
            (9, [0.5, 0.03, 0.03], 0.0, 0.3),
            (3, [0.22, 0.02, 0.03], 0.4, 0.3),
            (3, [0.55, 0.5, 0.4], 0.0, 0.4),
            (2, [0.25, 0.17, 0.11], 0.4, 0.35),
            (2, [0.08, 0.18, 0.12], 0.4, 0.3),
            (1, [0.7, 0.55, 0.08], 0.0, 0.3),
        ]
        .map(|(n, rgb, metal, rough)| (n, mat(m, rgb, metal, rough)));
        let white = paints[0].1.clone();
        let glass = materials.add(StandardMaterial {
            base_color: Color::srgb(0.04, 0.05, 0.06),
            perceptual_roughness: 0.08,
            reflectance: 0.7,
            ..default()
        });
        let mut lamp = |lens: [f32; 3], glow: [f32; 3]| {
            let unlit = materials.add(StandardMaterial {
                base_color: Color::srgb(lens[0], lens[1], lens[2]),
                perceptual_roughness: 0.15,
                ..default()
            });
            // Emissive ignores exposure; near 1.5 keeps its color on screen.
            // A matte black base keeps the sky's reflection from paling it.
            let lit = materials.add(StandardMaterial {
                base_color: Color::BLACK,
                emissive: LinearRgba::rgb(glow[0], glow[1], glow[2]) * 1.5,
                perceptual_roughness: 1.0,
                ..default()
            });
            [unlit, lit]
        };
        let head = lamp([0.7, 0.7, 0.68], [1.0, 0.97, 0.88]);
        let tail = lamp([0.28, 0.02, 0.02], [1.0, 0.02, 0.01]);
        let signal = lamp([0.45, 0.2, 0.02], [1.0, 0.42, 0.0]);
        let looks = Looks {
            meshes: STYLES
                .iter()
                .map(|&style| {
                    body::meshes(style)
                        .into_iter()
                        .map(|(part, mesh)| (part, meshes.add(mesh)))
                        .collect()
                })
                .collect(),
            paints: paints.into_iter().collect(),
            white,
            glass,
            trim: mat(&mut materials, [0.03, 0.03, 0.03], 0.0, 0.6),
            tire: mat(&mut materials, [0.025, 0.025, 0.025], 0.0, 0.9),
            rim: mat(&mut materials, [0.6, 0.6, 0.62], 0.9, 0.3),
            plate: mat(&mut materials, [0.85, 0.85, 0.8], 0.0, 0.5),
            head,
            tail,
            signal,
        };
        commands.insert_resource(looks);
    }

    /// The paint of a car, fixed by its id. Most vans are white.
    fn paint(&self, style: Style, id: u32) -> Handle<StandardMaterial> {
        let roll = mix(id.wrapping_add(7)) % 100;
        if style == Style::Van && roll < 60 {
            return self.white.clone();
        }
        let total: u32 = self.paints.iter().map(|p| p.0).sum();
        let mut pick = roll * total / 100;
        for (n, paint) in &self.paints {
            if pick < *n {
                return paint.clone();
            }
            pick -= n;
        }
        self.white.clone()
    }

    fn spawn(&self, commands: &mut Commands, v: &Vehicle) -> Entity {
        let style = Style::of(v.kind, v.id);
        let pose = (v.pos, v.yaw);
        let root = commands
            .spawn((
                Car {
                    before: pose,
                    now: pose,
                },
                WorldPos(v.pos),
                Transform::from_rotation(Quat::from_rotation_y(v.yaw as f32)),
                Visibility::default(),
            ))
            .id();
        for (part, mesh) in &self.meshes[style as usize] {
            let material = match part {
                Part::Paint => self.paint(style, v.id),
                Part::Glass => self.glass.clone(),
                Part::Trim => self.trim.clone(),
                Part::Tire => self.tire.clone(),
                Part::Rim => self.rim.clone(),
                Part::Plate => self.plate.clone(),
                Part::Head => self.head[0].clone(),
                Part::Tail => self.tail[0].clone(),
                Part::Left | Part::Right => self.signal[0].clone(),
            };
            let entity = commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                ChildOf(root),
            ));
            let entity = entity.id();
            // Only the body's volume casts a shadow worth drawing.
            if !matches!(part, Part::Paint | Part::Glass | Part::Trim) {
                commands.entity(entity).insert(NotShadowCaster);
            }
        }
        root
    }
}

/// One fixed step, after the player's car has moved: runs the traffic on
/// with the world clock around it, then brings the drawn cars up to date.
#[allow(clippy::too_many_arguments)]
fn step(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<WorldClock>,
    (player, switches): (Res<Player>, Res<Switches>),
    looks: Res<Looks>,
    mut traffic: ResMut<Traffic>,
    mut drawn: ResMut<Drawn>,
    mut cars: Query<&mut Car>,
) {
    // Traffic fills in around the car once the ground there has loaded.
    if !WORLD_LOADED.load(Relaxed) {
        return;
    }
    let (dt, t) = (time.delta_secs_f64(), clock.0);
    let me = player.observe(&switches);
    if !traffic.warm {
        traffic.warm = true;
        let steps = (WARM_UP / dt) as u32;
        for k in 0..steps {
            let before = f64::from(steps - k) * dt;
            traffic.sim.step(dt, t - before, HOUR, &me);
        }
    }
    traffic.sim.step(dt, t, HOUR, &me);
    if drawn.stamp % 600 == 0 {
        let cars = traffic.sim.vehicles();
        let stopped = cars.iter().filter(|v| v.speed < 0.1).count();
        info!("traffic: {} cars, {stopped} stopped", cars.len());
    }

    drawn.stamp += 1;
    let stamp = drawn.stamp;
    for v in traffic.sim.vehicles() {
        let entry = drawn
            .cars
            .entry(v.id)
            .or_insert_with(|| (looks.spawn(&mut commands, v), stamp));
        entry.1 = stamp;
        if let Ok(mut car) = cars.get_mut(entry.0) {
            car.before = car.now;
            car.now = (v.pos, v.yaw);
        }
    }
    // The simulation removes cars only out of the player's sight.
    drawn.cars.retain(|_, &mut (entity, seen)| {
        if seen != stamp {
            commands.entity(entity).despawn();
        }
        seen == stamp
    });
}

/// Places each car between the last two steps.
fn place(time: Res<Time<Fixed>>, mut cars: Query<(&Car, &mut WorldPos, &mut Transform)>) {
    let a = time.overstep_fraction_f64();
    for (car, mut at, mut transform) in &mut cars {
        let ((p0, y0), (p1, y1)) = (car.before, car.now);
        let turn = (y1 - y0 + PI).rem_euclid(TAU) - PI;
        at.0 = p0.lerp(p1, a);
        transform.rotation = Quat::from_rotation_y((y0 + turn * a) as f32);
    }
}
