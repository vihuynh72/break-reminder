//! Draws the traffic simulation's vehicles in the world. The simulation steps
//! in the fixed 60 Hz schedule around the player's car, which shoves the
//! cars it hits; the cars are drawn between its last two steps, pitched with
//! the road, with wheels that roll and steer, brake lamps, turn signals, head
//! lamp flashes and all lamps on after dark. Horns and hits go to the sound as cues.

pub(crate) mod body;
pub(crate) mod finish;

use crate::autodrive::Autodrive;
use crate::car::{Player, PlayerState};
use crate::clock::{Daytime, WorldClock};
use crate::ground::WorldGround;
use crate::input::Switches;
use crate::ipc::{Received, WORLD_LOADED};
use crate::origin::WorldPos;
use crate::race::Racing;
use crate::rescue::Rescue;
use crate::sound::{CueKind, SoundCue};
use crate::step::Step;
use crate::world::{glow::CarLamps, parked::CarKit, Roads};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{DVec2, DVec3},
    mesh::{MeshTag, VertexAttributeValues},
    prelude::*,
};
use body::{mix, Style, Surface, Wheel};
use finish::FinishPlugin;
use pitstop_core::ipc::{ToGame, TrafficLevel};
use pitstop_map::graph::{ConnId, RoadGraph};
use pitstop_traffic::{Blinker, Event, Kind, TrafficConfig, TrafficSim, Vehicle};
use pitstop_vehicle::collide::{self, OtherBox, Touch};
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
            .add_systems(FixedPostUpdate, step.in_set(Step::Traffic))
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
    hazards: bool,
    /// World time until which the head lamps flash.
    flash: f64,
    /// World time the player last struck it, to sound each hit once.
    struck: f64,
    /// Its paint and number, as its meshes' tags have them with all lamps
    /// out, and the tag they wear now.
    tag: u32,
    worn: u32,
    /// Its body near by and further out.
    bodies: [Entity; 2],
    /// Front left, front right, then the rear ones.
    wheels: Vec<Entity>,
    radius: f32,
    speed: f64,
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
        let turn = |side| blink && (self.hazards || self.signal == side);
        let [left, right] = [Blinker::Left, Blinker::Right].map(turn);
        [flash, self.braking, left, right]
    }
}

/// Makes the meshes shared with parked cars.
fn kit(world: &mut World) {
    CarKit::get(world);
}

/// The meshes the cars in traffic are drawn from, beside those they share
/// with parked ones.
#[derive(Resource)]
struct Looks {
    /// Each style's body.
    bodies: Vec<Handle<Mesh>>,
    /// Each style's left and right wheel, where its wheels sit, and the
    /// distance between its axles.
    wheels: Vec<([Handle<Mesh>; 2], Vec<Wheel>, f32)>,
    /// Where each style's lamps glow after dark.
    lamps: Vec<CarLamps>,
}

impl Looks {
    fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
        let bodies = Style::ALL.map(body::mesh);
        let lamps = bodies.iter().map(glow_of).collect();
        let bodies = bodies.map(|mesh| meshes.add(mesh));
        let wheels = Style::ALL.map(|style| {
            let (wheels, base) = body::wheels(style);
            let r = wheels[0].radius;
            let sides = [-1.0, 1.0].map(|side| meshes.add(body::wheel_mesh(r, side)));
            (sides, wheels, base)
        });
        commands.insert_resource(Looks {
            bodies: bodies.into(),
            wheels: wheels.into(),
            lamps,
        });
    }

    fn spawn(&self, commands: &mut Commands, kit: &CarKit, v: &Vehicle) -> Entity {
        // Fixed by its id.
        let style = Style::of(v.kind, mix(v.id.wrapping_add(3)) % 100);
        let paint = body::paint(style, mix(v.id.wrapping_add(7)) % 100);
        let near = VisibilityRange::abrupt(0.0, NEAR);
        let root = commands
            .spawn((
                WorldPos(v.pos),
                Transform::from_rotation(rotation(v.yaw, v.pitch)),
                Visibility::default(),
            ))
            .id();
        let tag = finish::tag(paint, mix(v.id)) | finish::DRIVEN;
        let (finish, tagged) = (MeshMaterial3d(kit.finish.clone()), MeshTag::new(tag));
        let far = commands
            .spawn((
                Mesh3d(kit.far[style as usize].clone()),
                finish.clone(),
                tagged.clone(),
                VisibilityRange::abrupt(NEAR, f32::INFINITY),
                NotShadowCaster,
                ChildOf(root),
            ))
            .id();
        let body = commands
            .spawn((
                Mesh3d(self.bodies[style as usize].clone()),
                finish.clone(),
                tagged.clone(),
                near.clone(),
                ChildOf(root),
            ))
            .id();
        let (meshes, places, base) = &self.wheels[style as usize];
        let wheel = |w: &Wheel| {
            let mesh = meshes[usize::from(w.side > 0.0)].clone();
            commands
                .spawn((
                    Mesh3d(mesh),
                    finish.clone(),
                    tagged.clone(),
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
            hazards: v.hazards,
            flash: f64::NEG_INFINITY,
            struck: f64::NEG_INFINITY,
            tag,
            worn: tag,
            bodies: [body, far],
            wheels,
            radius: places[0].radius,
            speed: v.speed,
            base: *base,
            rolled: 0.0,
            steer: 0.0,
            drawn: None,
        });
        root
    }
}

/// Where the lamps of a body glow: at the middle of the lenses on its right.
fn glow_of(body: &Mesh) -> CarLamps {
    let right = |lens: Surface| {
        let (low, high) = right_lens(body, lens);
        low.midpoint(high)
    };
    CarLamps {
        head: right(Surface::Head),
        tail: right(Surface::Tail),
        braking: false,
    }
}

/// The box round the lenses of a kind on a body's right, clear of a brake
/// lamp in the middle.
fn right_lens(body: &Mesh, lens: Surface) -> (Vec3, Vec3) {
    let places = body.attribute(Mesh::ATTRIBUTE_POSITION);
    let places = places.and_then(VertexAttributeValues::as_float3);
    let Some(VertexAttributeValues::Float32x4(colors)) = body.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        return default();
    };
    let corners = places.into_iter().flatten().zip(colors);
    corners
        .filter(|(p, color)| p[0] > 0.3 && color[3] == lens as u32 as f32)
        .fold((Vec3::MAX, Vec3::MIN), |(low, high), (&p, _)| {
            (low.min(p.into()), high.max(p.into()))
        })
}

/// Where a car's cabin starts and ends, back from the front of its box, and
/// the top of its roof, as drawn, m: room for any of the kind's bodies. It
/// starts some way up the windshield, whose foot is no higher than the hood.
pub fn cabin(kind: Kind) -> [f64; 3] {
    let cabins = Style::ALL
        .into_iter()
        .filter(|s| s.kind() == kind)
        .map(|s| s.cabin().map(f64::from))
        .map(|[from, to, top]| [from + 0.3, to, top]);
    let any = [f64::INFINITY, 0.0, 0.0];
    cabins.fold(any, |a, c| [a[0].min(c[0]), a[1].max(c[1]), a[2].max(c[2])])
}

/// Pushes the player's car out of every traffic car it overlaps and returns
/// how it touched each of them, by id: that car takes the push the other way.
/// A touch too light to change a car's speed is left out, so a car merely
/// brushed keeps driving. Cars on another level, over or under the player's,
/// are passed by.
pub(crate) fn contact(player: &mut Player, cars: &[Vehicle]) -> Vec<(u32, Touch)> {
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
            vel: v.velocity(),
            spin: v.spin(),
            mass: v.kind.mass(),
        };
        if let Some(touch) = collide::resolve_box(&mut player.car, &mut other) {
            touched = true;
            // About 0.1 m/s for a car.
            if touch.impulse.length() > 150.0 {
                hits.push((v.id, touch));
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
    (rescue, racing): (Res<Rescue>, Res<Racing>),
    mut shut: Local<Arc<[ConnId]>>,
) {
    // Traffic fills in around the car once the ground there has loaded.
    if !WORLD_LOADED.load(Relaxed) {
        return;
    }
    let rules = racing.rules();
    traffic.sim.set_density(rules.traffic);
    if *shut != rules.shut {
        traffic.sim.shut(&rules.shut);
        *shut = rules.shut;
    }
    let (dt, t, real_hour) = (time.delta_secs_f64(), clock.0, daytime.hour);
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
    for (id, touch) in hits {
        traffic.sim.bump_at(id, -touch.impulse, touch.middle());
        let car = drawn.cars.get(&id).and_then(|&(e, _)| cars.get_mut(e).ok());
        if let Some(mut car) = car.filter(|c| t - c.struck > 0.5) {
            car.struck = t;
            cues.write(SoundCue {
                at: player.now.pos,
                kind: CueKind::Hit,
                // A hard knock at walking pace is about 3,000 N·s.
                strength: (touch.impulse.length() / 10_000.0).clamp(0.1, 1.0) as f32,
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
            traffic.sim.step(dt, t - before, real_hour, &me);
        }
    }
    let start = std::time::Instant::now();
    let events = traffic.sim.step(dt, t, real_hour, &me).to_vec();
    traffic.sim.stop_at_walls(|p, reach| {
        let walls = world.walls_near(p.x, p.z, reach).into_iter();
        let met = walls.filter(|w| w.meets(p.y));
        met.map(|w| [w.a, w.b]).collect()
    });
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
            (car.braking, car.signal, car.speed) = (v.braking, v.signal, v.speed);
            car.hazards = v.hazards;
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

/// Lights brake lamps while braking, blinks turn signals, flashes the head
/// lamps twice after a driver's flash, and blurs the spokes of fast wheels.
/// The shader lights the head and tail lamps after dark.
fn lamps(
    clock: Res<WorldClock>,
    mut cars: Query<(&mut Car, &mut CarLamps)>,
    mut tags: Query<&mut MeshTag>,
) {
    for (mut car, mut glow) in &mut cars {
        if glow.braking != car.braking {
            glow.braking = car.braking;
        }
        let turning = finish::roll(car.speed / f64::from(car.radius));
        let wanted = car.tag | finish::lit(car.lit(clock.0)) | turning;
        if wanted == car.worn {
            continue;
        }
        car.worn = wanted;
        for &e in car.bodies.iter().chain(&car.wheels) {
            if let Ok(mut tag) = tags.get_mut(e) {
                tag.value = wanted;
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
        for style in Style::ALL {
            let mesh = body::mesh(style);
            let CarLamps { head, tail, .. } = glow_of(&mesh);
            for (lens, glow) in [(Surface::Head, head), (Surface::Tail, tail)] {
                let (low, high) = right_lens(&mesh, lens);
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
            hazards: false,
            flash: f64::NEG_INFINITY,
            struck: f64::NEG_INFINITY,
            tag: 0,
            worn: 0,
            bodies: [Entity::PLACEHOLDER; 2],
            wheels: Vec::new(),
            radius: 0.32,
            speed: 0.0,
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
        // With its hazard lights on both sides blink together.
        car.hazards = true;
        let both = |k: i32| car.lit(f64::from(k) / 600.0);
        assert!((0..6000)
            .zip(&samples)
            .all(|(k, s)| both(k)[2..] == [s[2]; 2]));
        // A flash lights the head lamps twice, then they stay dark.
        car.flash = 10.0 + FLASH;
        let head: Vec<bool> = (0..120)
            .map(|k| car.lit(10.0 + f64::from(k) / 100.0)[0])
            .collect();
        let pulses = head.windows(2).filter(|w| !w[0] && w[1]).count() + usize::from(head[0]);
        assert_eq!(pulses, 2, "{head:?}");
        assert!(!head[(FLASH * 100.0) as usize + 1..].iter().any(|&h| h));
    }

    /// One crash is one blow, whichever way the other car was going: knocked
    /// back or aside, it is not met again as if it still came on.
    #[test]
    fn a_struck_car_is_hit_once() {
        use pitstop_core::ground::FlatGround;
        use std::f64::consts::{FRAC_PI_2, PI};
        const DT: f64 = 1.0 / 60.0;
        for turned in [PI, FRAC_PI_2, 0.0] {
            let graph = Arc::new(pitstop_map::fixtures::grid_city(3));
            let mut sim = TrafficSim::new(graph, TrafficConfig::default());
            let aside = pitstop_traffic::PlayerObs {
                pos: DVec3::new(60.0, 0.0, 60.0),
                ..default()
            };
            (0..300).for_each(|k| _ = sim.step(DT, f64::from(k) * DT, HOUR, &aside));
            let v = sim.vehicles().iter().find(|v| v.speed > 6.0).unwrap();
            let (id, yaw) = (v.id, v.yaw + turned);
            // The player comes at its middle at 40 m/s.
            let way = DVec3::new(-yaw.sin(), 0.0, -yaw.cos());
            let mut player = Player::new(v.pos + v.velocity() * 0.1 - way * 10.0, yaw);
            let middle = player.now.pos + DVec3::Y * player.spec.cg_height;
            let mass = player.spec.mass;
            player.car.apply_impulse(way * 40.0 * mass, middle);
            let mut blows = Vec::new();
            for k in 300..330 {
                let (controls, assists) = (player.controls, player.assists);
                player.car.step(DT, &controls, &assists, &FlatGround(0.0));
                player.now = player.car.telemetry();
                for (id, touch) in contact(&mut player, sim.vehicles()) {
                    blows.push((id, touch.impulse.length()));
                    sim.bump_at(id, -touch.impulse, touch.middle());
                }
                sim.step(DT, f64::from(k) * DT, HOUR, &aside);
            }
            let first = blows.first().expect("never met").1;
            let after: f64 = blows[1..].iter().map(|b| b.1).sum();
            assert!(blows.iter().all(|b| b.0 == id), "{turned}: {blows:?}");
            assert!(after < 0.1 * first, "{turned}: {blows:?}");
            let kept = player.now.vel.dot(way);
            assert!(kept > 8.0, "{turned}: the player keeps {kept:.1} m/s");
        }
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
        let (id, touch) = hits[0];
        assert!(
            id == v.id && touch.impulse.dot(fwd) > 150.0,
            "{}",
            touch.impulse
        );
        assert!(
            (player.now.pos - start).dot(fwd) > 0.0,
            "the player was not pushed on"
        );
        sim.bump_at(id, -touch.impulse, touch.middle());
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
