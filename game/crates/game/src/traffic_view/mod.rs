//! Draws the traffic simulation's vehicles in the world. The simulation steps
//! in the fixed 60 Hz schedule around the player's car, which shoves the
//! cars it hits; the cars are drawn between its last two steps, pitched with
//! the road, with wheels that roll and steer, brake lamps, turn signals and
//! head lamp flashes. Horns and hits go to the sound as cues.

pub(crate) mod body;
pub(crate) mod finish;

use crate::autodrive::Autodrive;
use crate::car::{Player, PlayerState};
use crate::clock::{Daytime, WorldClock};
use crate::ground::WorldGround;
use crate::input::Switches;
use crate::ipc::{Received, WORLD_LOADED};
use crate::origin::WorldPos;
use crate::rescue::Rescue;
use crate::sound::{CueKind, SoundCue};
use crate::world::{glow::CarLamps, lamps::Takes, parked::CarKit, Roads};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{DVec2, DVec3},
    mesh::MeshTag,
    prelude::*,
};
use body::{mix, Part, Style, Wheel, STYLES, TRUCKS};
use finish::FinishPlugin;
use pitstop_core::ipc::{ToGame, TrafficLevel};
use pitstop_map::graph::RoadGraph;
use pitstop_traffic::{Blinker, Event, Kind, TrafficConfig, TrafficSim, Vehicle};
use pitstop_vehicle::collide::{self, OtherBox};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, LazyLock};

/// Seconds of traffic run before the first frame, so queues have formed.
const WARM_UP: f64 = 15.0;
/// How long a head lamp flash lasts: two blinks, s.
const FLASH: f64 = 0.7;
/// The sharpest the front wheels are drawn turned, radians.
const LOCK: f64 = 0.6;
/// Cars further than this are drawn in one plain mesh, m.
const NEAR: f32 = 110.0;
/// Cars further than this above or below the player's are on another road, m.
const LEVEL: f64 = 2.5;

pub struct TrafficViewPlugin;

impl Plugin for TrafficViewPlugin {
    fn build(&self, app: &mut App) {
        let graph = app.world().resource::<Roads>().0.clone();
        app.add_plugins(FinishPlugin)
            .insert_resource(Traffic::new(graph, TrafficLevel::default()))
            .init_resource::<Drawn>()
            .add_systems(Startup, (kit, Looks::setup).chain())
            .add_systems(FixedPostUpdate, step)
            .add_systems(Update, (settings, place, lamps));
    }
}

#[derive(Resource)]
pub struct Traffic {
    /// Worked out on a thread of its own, which the first look waits for: not
    /// before the world has loaded (see `cars`).
    pub sim: LazyLock<TrafficSim, Box<dyn FnOnce() -> TrafficSim + Send>>,
    /// The level asked for since the last step.
    level: Option<TrafficLevel>,
    warm: bool,
    /// Time spent stepping since the last report.
    took: std::time::Duration,
}

impl Traffic {
    fn new(graph: Arc<RoadGraph>, level: TrafficLevel) -> Self {
        // Buildings and fog hide cars past about 400 m downtown, and a lower
        // cap keeps rush hour from filling the streets. On a freeway the
        // simulation reaches further and holds more.
        let cfg = TrafficConfig {
            level,
            radius_m: 400.0,
            max_vehicles: 250,
            ..TrafficConfig::default()
        };
        let sim = std::thread::spawn(move || TrafficSim::new(graph, cfg));
        let ready = move || sim.join().expect("the traffic is worked out");
        Self {
            sim: LazyLock::new(Box::new(ready)),
            level: None,
            warm: false,
            took: Default::default(),
        }
    }

    /// The cars about: none until the world has loaded, as there are none
    /// yet, and looking for them would hold the loading up.
    pub fn cars(&self) -> &[Vehicle] {
        if WORLD_LOADED.load(Relaxed) {
            self.sim.vehicles()
        } else {
            &[]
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
    /// Front left, front right, then the rear ones.
    wheels: Vec<Entity>,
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

/// Makes the meshes shared with parked cars.
fn kit(world: &mut World) {
    CarKit::get(world);
}

/// The shared meshes and materials every car is drawn from.
#[derive(Resource)]
struct Looks {
    /// Each style's meshes, by part.
    meshes: Vec<Vec<(Part, Handle<Mesh>)>>,
    /// Each style's left and right wheel, where its wheels sit, and the
    /// distance between its axles.
    wheels: Vec<([Handle<Mesh>; 2], Vec<Wheel>, f32)>,
    /// Where each style's lamps glow after dark.
    lamps: Vec<CarLamps>,
    /// One per entry of `body::PAINTS`.
    paints: Vec<Handle<StandardMaterial>>,
    /// Glass and bright trim, colored by vertex.
    gloss: Handle<StandardMaterial>,
    /// Black trim, plates and the wheels, colored by vertex.
    matte: Handle<StandardMaterial>,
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
        mut takes: ResMut<Takes>,
    ) {
        let paints: Vec<_> = (0..body::PAINTS.len())
            .map(|k| materials.add(body::paint_material(k)))
            .collect();
        let gloss = materials.add(body::gloss_material());
        // Not the trim, whose material the unlit lenses share.
        takes.add(paints.iter().chain([&gloss]));
        // An unlit lens takes its color from the mesh, matte, so the sky's
        // reflection does not pale it.
        let matte = materials.add(body::matte_material());
        let mut lamp = |glow: [f32; 3]| {
            // Emissive ignores exposure: near 1.5 keeps its color on screen,
            // and a pure red needs less to stay red rather than salmon.
            // A matte black base keeps the sky's reflection from paling it.
            let lit = materials.add(StandardMaterial {
                base_color: Color::BLACK,
                emissive: LinearRgba::rgb(glow[0], glow[1], glow[2]),
                perceptual_roughness: 1.0,
                ..default()
            });
            [matte.clone(), lit]
        };
        let head = lamp([1.5, 1.45, 1.3]);
        let tail = lamp([0.8, 0.0, 0.0]);
        let signal = lamp([1.5, 0.6, 0.0]);
        let mut lamps = Vec::new();
        let looks = Looks {
            meshes: STYLES
                .iter()
                .chain(&TRUCKS)
                .map(|&style| {
                    let parts = body::meshes(style);
                    lamps.push(glow_of(&parts));
                    parts
                        .into_iter()
                        .map(|(part, mesh)| (part, meshes.add(mesh)))
                        .collect()
                })
                .collect(),
            wheels: STYLES
                .iter()
                .chain(&TRUCKS)
                .map(|&style| {
                    let (wheels, base) = body::wheels(style);
                    let r = wheels[0].radius;
                    let mut side = |s| meshes.add(body::wheel_mesh(r, s));
                    ([side(-1.0), side(1.0)], wheels, base)
                })
                .collect(),
            lamps,
            paints,
            gloss,
            matte,
            head,
            tail,
            signal,
        };
        commands.insert_resource(looks);
    }

    fn spawn(&self, commands: &mut Commands, kit: &CarKit, v: &Vehicle) -> Entity {
        let style = Style::of(v.kind);
        // Fixed by its id.
        let paint = body::paint(style, mix(v.id.wrapping_add(7)) % 100);
        let near = VisibilityRange::abrupt(0.0, NEAR);
        let root = commands
            .spawn((
                WorldPos(v.pos),
                Transform::from_rotation(rotation(v.yaw, v.pitch)),
                Visibility::default(),
            ))
            .id();
        commands.spawn((
            Mesh3d(kit.far[style as usize].clone()),
            MeshMaterial3d(kit.finish.clone()),
            MeshTag::new(finish::tag(paint) | finish::DRIVEN),
            VisibilityRange::abrupt(NEAR, f32::INFINITY),
            NotShadowCaster,
            ChildOf(root),
        ));
        let mut lamps = [root; 4];
        for (part, mesh) in &self.meshes[style as usize] {
            let material = match part {
                Part::Paint => self.paints[paint].clone(),
                Part::Gloss => self.gloss.clone(),
                Part::Matte => self.matte.clone(),
                Part::Head => self.head[0].clone(),
                Part::Tail => self.tail[0].clone(),
                Part::Left | Part::Right => self.signal[0].clone(),
            };
            let mut entity = commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                near.clone(),
                ChildOf(root),
            ));
            // Only the body's volume casts a shadow worth drawing.
            if !matches!(part, Part::Paint | Part::Gloss | Part::Matte) {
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
        let wheel = |w: &Wheel| {
            let mesh = meshes[usize::from(w.side > 0.0)].clone();
            commands
                .spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(self.matte.clone()),
                    Transform::from_translation(w.at),
                    NotShadowCaster,
                    near.clone(),
                    ChildOf(root),
                ))
                .id()
        };
        let wheels = places.iter().map(wheel).collect();
        let pose = (v.pos, v.yaw, v.pitch);
        commands.entity(root).insert(self.lamps[style as usize]);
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

/// Where the lamps of a car glow: at the middle of each side's lenses.
fn glow_of(parts: &[(Part, Mesh)]) -> CarLamps {
    let right = |lens: Part| {
        let mesh = parts.iter().find(|(part, _)| *part == lens);
        let places = mesh.and_then(|(_, m)| m.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3());
        let side = places.into_iter().flatten().filter(|p| p[0] > 0.0);
        let extent = side.fold((Vec3::MAX, Vec3::MIN), |(low, high), &p| {
            (low.min(p.into()), high.max(p.into()))
        });
        extent.0.midpoint(extent.1)
    };
    CarLamps {
        head: right(Part::Head),
        tail: right(Part::Tail),
        braking: false,
    }
}

/// Where a car's cabin starts and ends, back from the front of its box, and
/// the top of its roof, as drawn, m.
pub fn cabin(kind: Kind) -> [f64; 3] {
    Style::of(kind).cabin().map(f64::from)
}

/// Pushes the player's car out of every traffic car it overlaps and returns
/// the push each of those cars takes, by id. A touch too light to change a
/// car's speed is left out, so a car merely brushed keeps driving. Cars on
/// another level, over or under the player's, are passed by.
pub(crate) fn contact(player: &mut Player, cars: &[Vehicle]) -> Vec<(u32, DVec3)> {
    let at = player.now.pos;
    let near = cars
        .iter()
        .filter(|v| (v.pos.y - at.y).abs() < LEVEL)
        .filter(|v| {
            let reach = 5.0 + f64::from(v.length) / 2.0;
            v.pos.with_y(0.0).distance(at.with_y(0.0)) < reach
        });
    let (mut hits, mut touched) = (Vec::new(), false);
    for v in near {
        let mut other = OtherBox {
            center: v.pos,
            yaw: v.yaw,
            half_extents: DVec2::new(f64::from(v.width), f64::from(v.length)) / 2.0,
            vel: DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos()) * v.speed,
            mass: v.kind.mass(),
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

/// Takes the traffic level the app's settings ask for, for the next step.
/// Cars come and go to match it out of the player's sight.
fn settings(mut received: MessageReader<Received>, mut traffic: ResMut<Traffic>) {
    for Received(message) in received.read() {
        if let ToGame::Settings(s) = message {
            traffic.level = Some(s.traffic);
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
    (clock, daytime): (Res<WorldClock>, Res<Daytime>),
    (mut player, mut state, switches): (ResMut<Player>, ResMut<PlayerState>, Res<Switches>),
    (looks, kit): (Res<Looks>, Res<CarKit>),
    mut traffic: ResMut<Traffic>,
    mut drawn: ResMut<Drawn>,
    mut cars: Query<&mut Car>,
    mut cues: MessageWriter<SoundCue>,
    (mut auto, roads, world): (ResMut<Autodrive>, Res<Roads>, Res<WorldGround>),
    rescue: Res<Rescue>,
) {
    // Traffic fills in around the car once the ground there has loaded.
    if !WORLD_LOADED.load(Relaxed) {
        return;
    }
    let (dt, t) = (time.delta_secs_f64(), clock.0);
    if let Some(level) = traffic.level.take() {
        traffic.sim.set_level(level);
    }
    traffic.sim.make_room(&player.observe(&switches));
    // A car being put down somewhere else touches nothing on the way.
    let hits = if rescue.busy() {
        Vec::new()
    } else {
        contact(&mut player, traffic.sim.vehicles())
    };
    for (id, impulse) in hits {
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
            traffic.sim.step(dt, t - before, daytime.hour, &me);
        }
    }
    let start = std::time::Instant::now();
    let events = traffic.sim.step(dt, t, daytime.hour, &me).to_vec();
    traffic.took += start.elapsed();
    auto.see(&player, traffic.sim.vehicles(), &world, &roads.0, t);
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
            .or_insert_with(|| (looks.spawn(&mut commands, &kit, v), stamp));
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

/// Lights brake lamps while braking, blinks turn signals, and lights the
/// head lamps after dark and twice at a driver's flash.
fn lamps(
    clock: Res<WorldClock>,
    daytime: Res<Daytime>,
    looks: Res<Looks>,
    mut cars: Query<(&Car, &mut CarLamps)>,
    mut lit: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    for (car, mut glow) in &mut cars {
        let mut on = car.lit(clock.0);
        on[0] |= daytime.lamps() > 0.0;
        if glow.braking != car.braking {
            glow.braking = car.braking;
        }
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

    const HOUR: f32 = 14.0;

    #[test]
    fn every_style_glows_at_its_lenses() {
        for &style in STYLES.iter().chain(&TRUCKS) {
            let parts = body::meshes(style);
            let CarLamps { head, tail, .. } = glow_of(&parts);
            for (lens, glow) in [(Part::Head, head), (Part::Tail, tail)] {
                let (_, mesh) = parts.iter().find(|(part, _)| *part == lens).unwrap();
                let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
                let right = places.as_float3().unwrap().iter().filter(|p| p[0] > 0.0);
                let (low, high) = right.fold((Vec3::MAX, Vec3::MIN), |(low, high), &p| {
                    (low.min(p.into()), high.max(p.into()))
                });
                let inside = glow.cmpge(low).all() && glow.cmple(high).all();
                assert!(inside, "{style:?}: {glow} in {low} to {high}");
            }
            let half = style.kind().size().0 / 2.0;
            assert!((0.4..1.3).contains(&head.y) && (0.4..1.3).contains(&tail.y));
            assert!(head.z < -0.7 * half && tail.z > 0.7 * half, "{style:?}");
        }
    }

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
            wheels: Vec::new(),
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
    fn nothing_waits_for_the_traffic_while_the_world_loads() {
        use bevy::ecs::{message::Messages, system::RunSystemOnce};
        use pitstop_core::ipc::GameSettings;
        let mut world = World::new();
        world.init_resource::<Messages<Received>>();
        world.insert_resource(Traffic {
            sim: LazyLock::new(Box::new(|| panic!("the traffic was waited for"))),
            level: None,
            warm: false,
            took: Default::default(),
        });
        world.write_message(Received(ToGame::Settings(GameSettings {
            traffic: TrafficLevel::Light,
            ..Default::default()
        })));
        world.run_system_once(settings).unwrap();
        let traffic = world.resource::<Traffic>();
        assert!(traffic.cars().is_empty());
        // Kept for the first step.
        assert_eq!(traffic.level, Some(TrafficLevel::Light));
    }

    #[test]
    fn only_cars_on_the_players_level_touch_it() {
        let graph = Arc::new(pitstop_map::fixtures::grid_city(3));
        let mut traffic = Traffic::new(graph, TrafficLevel::default());
        traffic.sim.step(1.0 / 60.0, 0.0, HOUR, &Default::default());
        let other = traffic.sim.vehicles()[0].clone();
        // Half a meter off its middle, over it on a deck and under it.
        for (y, touched) in [(0.0, true), (6.0, false), (-6.0, false)] {
            let from = other.pos + DVec3::new(0.5, y, 0.0);
            let mut player = Player::new(from, other.yaw);
            contact(&mut player, std::slice::from_ref(&other));
            assert_eq!(player.now.pos != from, touched, "{y} m over it");
        }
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
