//! Draws the traffic simulation's vehicles in the world. The simulation steps
//! in the fixed 60 Hz schedule around the player's car, which shoves the
//! cars it hits; the cars are drawn between its last two steps, pitched with
//! the road, with wheels that roll and steer, brake lamps, turn signals and
//! head lamp flashes. Horns and hits go to the sound as cues.

mod body;

use crate::autodrive::Autodrive;
use crate::car::{Player, PlayerState};
use crate::clock::WorldClock;
use crate::input::Switches;
use crate::ipc::{Received, WORLD_LOADED};
use crate::origin::WorldPos;
use crate::sound::{CueKind, SoundCue};
use crate::world::Roads;
use bevy::{
    light::NotShadowCaster,
    math::{DVec2, DVec3},
    prelude::*,
};
use body::{mix, Part, Style, Wheel, STYLES};
use pitstop_core::ipc::{ToGame, TrafficLevel};
use pitstop_map::graph::RoadGraph;
use pitstop_traffic::{Blinker, Event, Kind, TrafficConfig, TrafficSim, Vehicle};
use pitstop_vehicle::collide::{self, OtherBox};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;

/// The hour traffic runs at, to match the mid-afternoon sun.
// shortcut: a fixed hour; the world clock counts seconds from the start and
// has no time of day yet. Read it from there once it has one.
const HOUR: f32 = 14.0;
/// Seconds of traffic run before the first frame, so queues have formed.
const WARM_UP: f64 = 15.0;
/// How long a head lamp flash lasts: two blinks, s.
const FLASH: f64 = 0.7;
/// The sharpest the front wheels are drawn turned, radians.
const LOCK: f64 = 0.6;

pub struct TrafficViewPlugin;

impl Plugin for TrafficViewPlugin {
    fn build(&self, app: &mut App) {
        let graph = app.world().resource::<Roads>().0.clone();
        app.insert_resource(Traffic::new(graph, TrafficLevel::default()))
            .init_resource::<Drawn>()
            .add_systems(Startup, Looks::setup)
            .add_systems(FixedPostUpdate, step)
            .add_systems(Update, (settings, place, lamps));
    }
}

#[derive(Resource)]
pub struct Traffic {
    pub sim: TrafficSim,
    warm: bool,
    /// Time spent stepping since the last report.
    took: std::time::Duration,
}

impl Traffic {
    fn new(graph: Arc<RoadGraph>, level: TrafficLevel) -> Self {
        // Buildings and fog hide cars past about 400 m downtown, and a lower
        // cap keeps rush hour from filling the streets.
        let cfg = TrafficConfig {
            level,
            radius_m: 400.0,
            max_vehicles: 250,
            ..TrafficConfig::default()
        };
        Self {
            sim: TrafficSim::new(graph, cfg),
            warm: false,
            took: Default::default(),
        }
    }
}

/// The drawn car of each vehicle id, and the step that last saw it.
#[derive(Resource, Default)]
struct Drawn {
    cars: HashMap<u32, (Entity, u64)>,
    stamp: u64,
}

/// Where a car is, which way it faces and how far its nose points up.
type Pose = (DVec3, f64, f64);

/// A drawn car: its pose before and after the last step, what its lamps
/// show, and how its wheels turn.
#[derive(Component)]
struct Car {
    id: u32,
    before: Pose,
    now: Pose,
    braking: bool,
    signal: Blinker,
    /// World time until which the head lamps flash.
    flash: f64,
    /// World time the player last struck it, to sound each hit once.
    struck: f64,
    /// Head, tail, left and right lamps.
    lamps: [Entity; 4],
    /// Front left, front right, rear left and rear right.
    wheels: [Entity; 4],
    radius: f32,
    /// Between the axles, m.
    base: f32,
    /// Meters rolled, and how far the front wheels are turned, radians.
    rolled: f64,
    steer: f64,
    /// Where and which way it was last drawn.
    drawn: Option<(DVec3, f64)>,
}

impl Car {
    /// Rolls the wheels on to where the car is drawn now, and turns the
    /// front ones to follow the curve it is driving, `dt` seconds on.
    fn roll_to(&mut self, pos: DVec3, yaw: f64, dt: f64) {
        if let Some((was, was_yaw)) = self.drawn {
            let fwd = DVec3::new(-yaw.sin(), 0.0, -yaw.cos());
            let ds = (pos - was).with_y(0.0).dot(fwd);
            self.rolled += ds;
            if ds.abs() > 1e-3 {
                let turn = (yaw - was_yaw + PI).rem_euclid(TAU) - PI;
                let wanted = (f64::from(self.base) * turn / ds).atan().clamp(-LOCK, LOCK);
                self.steer += (wanted - self.steer) * (1.0 - (-8.0 * dt).exp());
            }
        }
        self.drawn = Some((pos, yaw));
    }

    /// Which of the head, tail, left and right lamps are lit at world time `t`.
    fn lit(&self, t: f64) -> [bool; 4] {
        // About 90 blinks a minute, each car on its own beat.
        let beat = f64::from(mix(self.id) % 64) / 64.0;
        let blink = (t * 1.5 + beat).fract() < 0.5;
        let flash = self.flash > t && ((self.flash - t) / (FLASH / 2.0)).fract() > 0.4;
        [
            flash,
            self.braking,
            blink && self.signal == Blinker::Left,
            blink && self.signal == Blinker::Right,
        ]
    }
}

/// The shared meshes and materials every car is drawn from.
#[derive(Resource)]
struct Looks {
    /// Each style's meshes, by part.
    meshes: Vec<Vec<(Part, Handle<Mesh>)>>,
    /// Each style's left and right wheel, where its wheels sit, and the
    /// distance between its axles.
    wheels: Vec<([Handle<Mesh>; 2], [Wheel; 4], f32)>,
    /// Paints with how common each is, out of their sum.
    paints: Vec<(u32, Handle<StandardMaterial>)>,
    white: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    trim: Handle<StandardMaterial>,
    /// Rubber and metal, colored by vertex.
    wheel: Handle<StandardMaterial>,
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
            // Emissive ignores exposure: near 1.5 keeps its color on screen,
            // and a pure red needs less to stay red rather than salmon.
            // A matte black base keeps the sky's reflection from paling it.
            let lit = materials.add(StandardMaterial {
                base_color: Color::BLACK,
                emissive: LinearRgba::rgb(glow[0], glow[1], glow[2]),
                perceptual_roughness: 1.0,
                ..default()
            });
            [unlit, lit]
        };
        let head = lamp([0.7, 0.7, 0.68], [1.5, 1.45, 1.3]);
        let tail = lamp([0.28, 0.02, 0.02], [0.8, 0.0, 0.0]);
        let signal = lamp([0.45, 0.2, 0.02], [1.5, 0.6, 0.0]);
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
            wheels: STYLES
                .iter()
                .map(|&style| {
                    let (wheels, base) = body::wheels(style);
                    let r = wheels[0].radius;
                    let mut side = |s| meshes.add(body::wheel_mesh(r, s));
                    ([side(-1.0), side(1.0)], wheels, base)
                })
                .collect(),
            paints: paints.into_iter().collect(),
            white,
            glass,
            trim: mat(&mut materials, [0.03, 0.03, 0.03], 0.0, 0.6),
            wheel: mat(&mut materials, [1.0, 1.0, 1.0], 0.3, 0.5),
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
        let style = Style::of(v.kind);
        let root = commands
            .spawn((
                WorldPos(v.pos),
                Transform::from_rotation(rotation(v.yaw, v.pitch)),
                Visibility::default(),
            ))
            .id();
        let mut lamps = [root; 4];
        for (part, mesh) in &self.meshes[style as usize] {
            let material = match part {
                Part::Paint => self.paint(style, v.id),
                Part::Glass => self.glass.clone(),
                Part::Trim => self.trim.clone(),
                Part::Plate => self.plate.clone(),
                Part::Head => self.head[0].clone(),
                Part::Tail => self.tail[0].clone(),
                Part::Left | Part::Right => self.signal[0].clone(),
            };
            let mut entity = commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                ChildOf(root),
            ));
            // Only the body's volume casts a shadow worth drawing.
            if !matches!(part, Part::Paint | Part::Glass | Part::Trim) {
                entity.insert(NotShadowCaster);
            }
            let lamp = [Part::Head, Part::Tail, Part::Left, Part::Right]
                .iter()
                .position(|p| p == part);
            if let Some(k) = lamp {
                lamps[k] = entity.id();
            }
        }
        let (meshes, places, base) = &self.wheels[style as usize];
        let wheels = places.map(|w| {
            let mesh = meshes[usize::from(w.side > 0.0)].clone();
            commands
                .spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(self.wheel.clone()),
                    Transform::from_translation(w.at),
                    NotShadowCaster,
                    ChildOf(root),
                ))
                .id()
        });
        let pose = (v.pos, v.yaw, v.pitch);
        commands.entity(root).insert(Car {
            id: v.id,
            before: pose,
            now: pose,
            braking: v.braking,
            signal: v.signal,
            flash: f64::NEG_INFINITY,
            struck: f64::NEG_INFINITY,
            lamps,
            wheels,
            radius: places[0].radius,
            base: *base,
            rolled: 0.0,
            steer: 0.0,
            drawn: None,
        });
        root
    }
}

/// Where a car's cabin starts and ends, back from the front of its box, and
/// the top of its roof, as drawn, m.
pub fn cabin(kind: Kind) -> [f64; 3] {
    Style::of(kind).cabin().map(f64::from)
}

/// Mass by body, for sharing a shove with the player's car, kg.
fn mass(kind: Kind) -> f64 {
    match kind {
        Kind::Sedan => 1450.0,
        Kind::Hatchback => 1250.0,
        Kind::Suv => 2000.0,
        Kind::Pickup => 2300.0,
        Kind::Van => 2200.0,
    }
}

/// Pushes the player's car out of every traffic car it overlaps and returns
/// the push each of those cars takes, by id. A touch too light to change a
/// car's speed is left out, so a car merely brushed keeps driving.
fn contact(player: &mut Player, cars: &[Vehicle]) -> Vec<(u32, DVec3)> {
    let at = player.now.pos;
    let near = cars
        .iter()
        .filter(|v| v.pos.with_y(0.0).distance(at.with_y(0.0)) < 8.0);
    let (mut hits, mut touched) = (Vec::new(), false);
    for v in near {
        let mut other = OtherBox {
            center: v.pos,
            yaw: v.yaw,
            half_extents: DVec2::new(f64::from(v.width), f64::from(v.length)) / 2.0,
            vel: DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos()) * v.speed,
            mass: mass(v.kind),
        };
        if let Some(impulse) = collide::resolve_box(&mut player.car, &mut other) {
            touched = true;
            // About 0.1 m/s for a car.
            if impulse.length() > 150.0 {
                hits.push((v.id, impulse));
            }
        }
    }
    if touched {
        player.now = player.car.telemetry();
    }
    hits
}

/// Takes the traffic level the app's settings ask for. Cars come and go to
/// match it out of the player's sight.
fn settings(mut received: MessageReader<Received>, mut traffic: ResMut<Traffic>) {
    for Received(message) in received.read() {
        if let ToGame::Settings(s) = message {
            traffic.sim.set_level(s.traffic);
        }
    }
}

/// One fixed step, after the player's car has moved: shoves the cars it hit,
/// runs the traffic on with the world clock around it, then brings the
/// drawn cars up to date and passes on what their drivers did.
#[allow(clippy::too_many_arguments)]
fn step(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<WorldClock>,
    (mut player, mut state, switches): (ResMut<Player>, ResMut<PlayerState>, Res<Switches>),
    looks: Res<Looks>,
    mut traffic: ResMut<Traffic>,
    mut drawn: ResMut<Drawn>,
    mut cars: Query<&mut Car>,
    mut cues: MessageWriter<SoundCue>,
    (mut auto, roads): (ResMut<Autodrive>, Res<Roads>),
) {
    // Traffic fills in around the car once the ground there has loaded.
    if !WORLD_LOADED.load(Relaxed) {
        return;
    }
    let (dt, t) = (time.delta_secs_f64(), clock.0);
    for (id, impulse) in contact(&mut player, traffic.sim.vehicles()) {
        traffic.sim.bump(id, impulse);
        let car = drawn.cars.get(&id).and_then(|&(e, _)| cars.get_mut(e).ok());
        if let Some(mut car) = car.filter(|c| t - c.struck > 0.5) {
            car.struck = t;
            cues.write(SoundCue {
                at: player.now.pos,
                kind: CueKind::Hit,
                // A hard knock at walking pace is about 3,000 N·s.
                strength: (impulse.length() / 10_000.0).clamp(0.1, 1.0) as f32,
            });
        }
    }
    state.0 = player.observe(&switches);
    let me = state.0;
    if !traffic.warm {
        traffic.warm = true;
        let steps = (WARM_UP / dt) as u32;
        for k in 0..steps {
            let before = f64::from(steps - k) * dt;
            traffic.sim.step(dt, t - before, HOUR, &me);
        }
    }
    let start = std::time::Instant::now();
    let events = traffic.sim.step(dt, t, HOUR, &me).to_vec();
    traffic.took += start.elapsed();
    auto.see(&player, traffic.sim.vehicles(), &roads.0, t);
    drawn.stamp += 1;
    let stamp = drawn.stamp;
    if stamp % 600 == 0 {
        let cars = traffic.sim.vehicles();
        let stopped = cars.iter().filter(|v| v.speed < 0.1).count();
        let each = traffic.took.as_secs_f64() * 1000.0 / 600.0;
        info!(
            "traffic: {} cars, {stopped} stopped, {each:.2} ms a step",
            cars.len()
        );
        traffic.took = Default::default();
    }

    for v in traffic.sim.vehicles() {
        let entry = drawn
            .cars
            .entry(v.id)
            .or_insert_with(|| (looks.spawn(&mut commands, v), stamp));
        entry.1 = stamp;
        if let Ok(mut car) = cars.get_mut(entry.0) {
            car.before = car.now;
            car.now = (v.pos, v.yaw, v.pitch);
            (car.braking, car.signal) = (v.braking, v.signal);
        }
    }
    for event in events {
        match event {
            Event::Honk(id) => {
                let Some(v) = traffic.sim.vehicles().iter().find(|v| v.id == id) else {
                    continue;
                };
                // Some drivers tap the horn, some lean on it.
                let seconds = 0.3 + 0.2 * (mix(id) % 4) as f32;
                cues.write(SoundCue {
                    at: v.pos,
                    kind: CueKind::Horn { seconds },
                    strength: 0.8,
                });
            }
            Event::Flash(id) => {
                let car = drawn.cars.get(&id).and_then(|&(e, _)| cars.get_mut(e).ok());
                if let Some(mut car) = car {
                    car.flash = t + FLASH;
                }
            }
            Event::HardBrake(_) => {}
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

/// The rotation of a car facing `yaw` with its nose `pitch` up.
fn rotation(yaw: f64, pitch: f64) -> Quat {
    Quat::from_rotation_y(yaw as f32) * Quat::from_rotation_x(pitch as f32)
}

/// Places each car between the last two steps and turns its wheels.
fn place(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    mut cars: Query<(&mut Car, &mut WorldPos, &mut Transform)>,
    mut wheels: Query<&mut Transform, Without<Car>>,
) {
    let a = fixed.overstep_fraction_f64();
    for (mut car, mut at, mut transform) in &mut cars {
        let ((p0, y0, t0), (p1, y1, t1)) = (car.before, car.now);
        let turn = (y1 - y0 + PI).rem_euclid(TAU) - PI;
        let (pos, yaw) = (p0.lerp(p1, a), y0 + turn * a);
        at.0 = pos;
        transform.rotation = rotation(yaw, t0 + (t1 - t0) * a);
        car.roll_to(pos, yaw, time.delta_secs_f64());
        let spin = Quat::from_rotation_x((-car.rolled / f64::from(car.radius)) as f32);
        let steer = Quat::from_rotation_y(car.steer as f32);
        for (k, &wheel) in car.wheels.iter().enumerate() {
            if let Ok(mut w) = wheels.get_mut(wheel) {
                w.rotation = if k < 2 { steer * spin } else { spin };
            }
        }
    }
}

/// Lights brake lamps while braking, blinks turn signals, and flashes the
/// head lamps twice after a driver's flash.
fn lamps(
    clock: Res<WorldClock>,
    looks: Res<Looks>,
    cars: Query<&Car>,
    mut lit: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    for car in &cars {
        let on = car.lit(clock.0);
        let sets = [&looks.head, &looks.tail, &looks.signal, &looks.signal];
        for k in 0..4 {
            let wanted = &sets[k][usize::from(on[k])];
            if let Ok(mut material) = lit.get_mut(car.lamps[k]) {
                if material.0 != *wanted {
                    material.0 = wanted.clone();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car() -> Car {
        let at = (DVec3::ZERO, 0.0, 0.0);
        Car {
            id: 3,
            before: at,
            now: at,
            braking: true,
            signal: Blinker::Left,
            flash: f64::NEG_INFINITY,
            struck: f64::NEG_INFINITY,
            lamps: [Entity::PLACEHOLDER; 4],
            wheels: [Entity::PLACEHOLDER; 4],
            radius: 0.32,
            base: 2.8,
            rolled: 0.0,
            steer: 0.0,
            drawn: None,
        }
    }

    #[test]
    fn wheels_roll_with_the_distance_and_steer_into_the_curve() {
        // Ten meters straight north at 60 frames a second, then round a left
        // curve of 10 m radius.
        let mut c = car();
        for k in 0..=60 {
            c.roll_to(DVec3::new(0.0, 0.0, -f64::from(k) / 6.0), 0.0, 1.0 / 60.0);
        }
        assert!((c.rolled - 10.0).abs() < 1e-9 && c.steer.abs() < 1e-9);
        for k in 1..=120 {
            let a = f64::from(k) / 120.0;
            let pos = DVec3::new(-10.0 + 10.0 * a.cos(), 0.0, -10.0 - 10.0 * a.sin());
            c.roll_to(pos, a, 1.0 / 60.0);
        }
        let wanted = (2.8_f64 / 10.0).atan();
        assert!((c.steer - wanted).abs() < 0.02, "{} not {wanted}", c.steer);
        assert!((c.rolled - 20.0).abs() < 0.05, "{}", c.rolled);
    }

    #[test]
    fn lamps_blink_brake_and_flash() {
        let mut car = car();
        // Over ten seconds the left signal is on half the time, at 1.5 Hz.
        let samples: Vec<[bool; 4]> = (0..6000).map(|k| car.lit(f64::from(k) / 600.0)).collect();
        let on = samples.iter().filter(|s| s[2]).count();
        let flips = samples.windows(2).filter(|w| w[0][2] != w[1][2]).count();
        assert!(
            (2900..3100).contains(&on) && (29..=31).contains(&flips),
            "{on} {flips}"
        );
        assert!(samples.iter().all(|s| s[1] && !s[0] && !s[3]));
        // A flash lights the head lamps twice, then they stay dark.
        car.flash = 10.0 + FLASH;
        let head: Vec<bool> = (0..120)
            .map(|k| car.lit(10.0 + f64::from(k) / 100.0)[0])
            .collect();
        let pulses = head.windows(2).filter(|w| !w[0] && w[1]).count() + usize::from(head[0]);
        assert_eq!(pulses, 2, "{head:?}");
        assert!(!head[(FLASH * 100.0) as usize + 1..].iter().any(|&h| h));
    }

    #[test]
    fn a_car_driving_into_the_player_is_shoved_back() {
        let graph = Arc::new(pitstop_map::fixtures::grid_city(3));
        let mut sim = TrafficSim::new(graph, TrafficConfig::default());
        let aside = pitstop_traffic::PlayerObs {
            // Inside a block, clear of the lanes.
            pos: DVec3::new(60.0, 0.0, 60.0),
            ..default()
        };
        let mut steps = 0;
        let v = loop {
            sim.step(1.0 / 60.0, f64::from(steps) / 60.0, HOUR, &aside);
            steps += 1;
            assert!(steps < 600, "no car got going");
            if let Some(v) = sim.vehicles().iter().find(|v| v.speed > 3.0) {
                break v.clone();
            }
        };
        // The player's car stands just ahead, its rear inside the car's front.
        let fwd = DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos());
        let start = v.pos + fwd * 4.0;
        let mut player = Player::new(start, v.yaw);
        let hits = contact(&mut player, sim.vehicles());
        assert_eq!(hits.len(), 1);
        let (id, impulse) = hits[0];
        assert!(id == v.id && impulse.dot(fwd) < -150.0, "{impulse}");
        assert!(
            (player.now.pos - start).dot(fwd) > 0.0,
            "the player was not pushed on"
        );
        sim.bump(id, impulse);
        sim.step(1.0 / 60.0, f64::from(steps) / 60.0, HOUR, &aside);
        let after = sim.vehicles().iter().find(|c| c.id == id).unwrap();
        assert!(
            after.speed < v.speed - 0.1,
            "{} then {}",
            v.speed,
            after.speed
        );
    }
}
