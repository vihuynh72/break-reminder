//! What is in the air: the smoke of tires that burn and the dust they raise
//! off the road, as soft sheets that turn to the eye (see `cloud`), and
//! scraps of grass and sparks, as streaks. Every frame they fly on, and what
//! the main camera sees of them goes into one mesh.

use super::cloud::{self, Eye};
use super::{mesh, smoothstep, Corner, Dice, Effect, Kind, Quad, Scrape, Tire, CORNERS, JUMP};
use crate::car::Player;
use crate::clock::Daytime;
use crate::input::Switches;
use crate::origin::{OriginFocus, WorldPos};
use crate::world::sky::Graphics;
use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster, math::DVec3, prelude::*};
use pitstop_core::{ground::Surface, ipc::Quality};
use std::collections::HashMap;

/// Slip, as a share of what grips the most, from which a tire's work turns to
/// heat, and all of it does.
const LOOSE: [f32; 2] = [1.05, 2.2];
/// Heat is its load times how far the tread has slid, m, and goes in so long,
/// s. A tire smokes from the first of these on, and as it can from the second:
/// a chirp does not get there.
const COOLS: f32 = 0.7;
const HOT: [f32; 2] = [0.9, 5.0];
/// Puffs a tire makes a second, standing and for each m/s, and at most.
const PUFFS: [f32; 3] = [8.0, 1.7, 42.0];
/// It leaves with these shares of its tread's speed and of the wheel's.
const THROWN: [f32; 2] = [0.2, 0.08];
/// A puff lasts so long, s, and the thickest so much longer.
const LASTS: [f32; 2] = [1.8, 2.6];
/// A sheet's half width when it is born, m, how much that grows in its first
/// second, slower after, and how deep smoke is then: light goes through it as
/// e to minus that.
const PUFF: f32 = 0.24;
const SPREADS: f32 = 0.78;
const DEEP: f32 = 1.7;
/// How fast it takes on the air's speed, 1/s, and the air's, m/s, with how
/// fast warm smoke rises.
const DRAG: f32 = 2.4;
const WIND: Vec3 = Vec3::new(0.35, 0.0, 0.2);
const RISES: f32 = 0.55;
/// A streak is as long as it flies in this time, s, but at least this, m.
const SHUTTER: f32 = 0.02;
const SHORT: f32 = 0.025;
/// How much later all this is drawn than all else that is seen through, and
/// than marks, m.
const AFTER: f32 = 20_000.0;

/// What a quality level shows: how many sheets and streaks at most, how many
/// times over the sheets may cover the picture, and how many there are and
/// how large beside Medium's.
struct Level {
    sheets: usize,
    streaks: usize,
    covers: f32,
    made: f32,
    large: f32,
}

impl Level {
    fn of(quality: Quality) -> Self {
        let (sheets, streaks, covers, made, large) = match quality {
            Quality::Low => (120, 70, 0.9, 0.6, 0.8),
            Quality::Medium => (400, 200, 3.0, 1.0, 1.0),
            Quality::High => (600, 200, 5.0, 1.4, 1.0),
        };
        Self {
            sheets,
            streaks,
            covers,
            made,
            large,
        }
    }
}

/// One puff, scrap or spark.
#[derive(Clone, Copy, Debug)]
pub struct Bit {
    kind: Kind,
    pub at: DVec3,
    vel: Vec3,
    /// The ground under where it was born: its height, m, and its normal.
    pub floor: f64,
    pub up: Vec3,
    /// Seconds since it was born, and until it is gone.
    pub age: f32,
    pub life: f32,
    /// Half its width when it was born, m.
    size: f32,
    /// How deep a sheet is when it is born, or how much there is of a streak.
    deep: f32,
    /// A number of its own.
    pub seed: f32,
}

impl Bit {
    /// One that `tire` throws up from `at`, `strength` of what a tire can do
    /// and so `large` beside Medium's.
    fn thrown(
        kind: Kind,
        at: DVec3,
        strength: f32,
        large: f32,
        tire: &Tire,
        dice: &mut Dice,
    ) -> Self {
        // It goes the way the tread throws it, some of it with the wheel.
        let thrown = THROWN[0] * tire.slide + THROWN[1] * tire.vel;
        let (vel, size, deep, life) = if kind == Kind::Scrap {
            let vel = 2.5 * thrown + dice.about(1.2) + Vec3::Y * dice.between(1.5, 4.0);
            let size = dice.between(0.004, 0.012);
            let life = dice.between(0.5, 1.1);
            (vel.clamp_length_max(14.0), size, 1.0, life)
        } else {
            let vel = thrown.clamp_length_max(5.0) + dice.about(0.7);
            let life = LASTS[0] + LASTS[1] * strength * dice.between(0.6, 1.4);
            let deep = strength * if kind == Kind::Smoke { DEEP } else { 0.9 };
            let size = PUFF * large * dice.between(0.8, 1.3);
            (vel + Vec3::Y * dice.between(0.3, 1.0), size, deep, life)
        };
        Self {
            kind,
            at: at + (tire.up * 0.1 + dice.about(0.08)).as_dvec3(),
            vel,
            floor: at.y,
            up: tire.up,
            age: 0.0,
            life,
            size,
            deep,
            seed: dice.roll(),
        }
    }

    /// What the shader takes for its kind and its number.
    pub fn look(&self) -> f32 {
        self.kind as u32 as f32 + 0.99 * self.seed
    }

    /// Whether it is a soft one, that turns to the eye.
    pub fn sheet(&self) -> bool {
        matches!(self.kind, Kind::Smoke | Kind::Dust)
    }

    /// Half a sheet's width now, m.
    pub fn radius(&self) -> f32 {
        self.size + self.size / PUFF * SPREADS * self.age.sqrt()
    }

    /// How deep a sheet is now: what there is of it spreads thin.
    pub fn depth(&self) -> f32 {
        let old = self.age / self.life;
        let spread = (self.size / self.radius()).powf(1.25);
        self.deep * spread * (self.age / 0.05).min(1.0) * (1.0 - old * old)
    }

    fn fly(&mut self, dt: f32) {
        self.age += dt;
        let sheet = self.sheet();
        if sheet {
            // Each is carried by an eddy of its own.
            let turn = self.seed * 40.0 + self.age * 1.7;
            let eddy = Vec3::new(turn.sin(), 0.0, (0.8 * turn).cos()) * 0.35;
            let rises = if self.kind == Kind::Smoke { RISES } else { 0.1 };
            let air = WIND + eddy + Vec3::Y * rises;
            self.vel = air + (self.vel - air) * (-DRAG * dt).exp();
        } else {
            self.vel.y -= 9.81 * dt;
        }
        self.at += (self.vel * dt).as_dvec3();
        let low = self.floor + f64::from(if sheet { 0.3 * self.radius() } else { 0.01 });
        if self.at.y < low {
            self.at.y = low;
            self.vel.y = self.vel.y.abs() * if sheet { 0.0 } else { 0.4 };
            if !sheet {
                self.vel *= Vec3::new(0.6, 1.0, 0.6);
            }
        }
    }
}

/// What a wheel has done to its tire, and is about to give off.
struct Wheel {
    /// Where it was after the last two steps: it is drawn on its way between
    /// them, so what it gives off comes from the way to the first.
    path: [DVec3; 2],
    heat: f32,
    /// Shares of a puff of smoke, one of dust and a scrap still to come.
    owed: [f32; 3],
    /// Seconds since it was last heard of.
    quiet: f32,
}

#[derive(Resource)]
pub struct Air {
    material: Handle<Effect>,
    bits: Vec<Bit>,
    wheels: HashMap<(u32, u8), Wheel>,
    dice: Dice,
}

impl FromWorld for Air {
    fn from_world(world: &mut World) -> Self {
        Self::new(super::effect(world, AFTER))
    }
}

impl Air {
    fn new(material: Handle<Effect>) -> Self {
        Self {
            material,
            bits: Vec::new(),
            wheels: HashMap::new(),
            dice: Dice::default(),
        }
    }

    /// What a wheel gives off in a step of `dt` s.
    fn roll(&mut self, tire: &Tire, level: &Level, dt: f32) {
        let new = || Wheel {
            path: [tire.at; 2],
            heat: 0.0,
            owed: [0.0; 3],
            quiet: 0.0,
        };
        let (wheels, bits, dice) = (&mut self.wheels, &mut self.bits, &mut self.dice);
        let wheel = wheels.entry(tire.of).or_insert_with(new);
        let [from, to] = wheel.path;
        if to.distance(tire.at) > JUMP {
            *wheel = new();
            return;
        }
        (wheel.path, wheel.quiet) = ([to, tire.at], 0.0);
        let (speed, slide) = (tire.vel.length(), tire.slide.length());
        let work = if tire.paved() {
            tire.load * slide * smoothstep(LOOSE[0], LOOSE[1], tire.slip)
        } else {
            0.0
        };
        wheel.heat += (work - wheel.heat / COOLS) * dt;
        let burns = smoothstep(HOT[0], HOT[1], wheel.heat) * (work / 3.0).min(1.0);
        let load = tire.load.min(1.5);
        let [drives, digs] = if tire.on == Some(Surface::Grass) {
            [smoothstep(4.0, 22.0, speed), smoothstep(1.0, 9.0, slide)].map(|v| v * load)
        } else {
            [0.0; 2]
        };
        let puffs = (PUFFS[0] + PUFFS[1] * speed).min(PUFFS[2]);
        let dust = (0.3 * drives + digs).min(1.0);
        let gives = [
            (Kind::Smoke, puffs * burns.sqrt(), burns),
            (Kind::Dust, 0.8 * puffs * dust.sqrt(), dust),
            (Kind::Scrap, 40.0 * digs + 4.0 * drives, 1.0),
        ];
        for (owed, (kind, rate, strength)) in wheel.owed.iter_mut().zip(gives) {
            *owed += rate * level.made * dt;
            while *owed >= 1.0 {
                *owed -= 1.0;
                let at = from.lerp(to, f64::from(dice.roll()));
                bits.push(Bit::thrown(kind, at, strength, level.large, tire, dice));
            }
        }
    }

    /// The sparks of a body's touch over a step of `dt` s.
    fn scrape(&mut self, scrape: &Scrape, level: &Level, dt: f32) {
        let speed = scrape.along.length();
        let many = 10.0 * (speed - 2.0).max(0.0) * dt + 8.0 * scrape.knock;
        let many = many * level.made + self.dice.roll();
        for _ in 0..many as usize {
            let dice = &mut self.dice;
            let vel = scrape.along * dice.between(0.3, 0.95)
                + scrape.off * dice.between(0.3, 1.5 + 0.12 * speed + 0.5 * scrape.knock)
                + Vec3::Y * dice.between(-0.5, 2.5)
                + dice.about(0.6);
            let [from, to] = scrape.at;
            self.bits.push(Bit {
                kind: Kind::Spark,
                at: from.lerp(to, f64::from(dice.roll())) + dice.about(0.05).as_dvec3(),
                vel,
                floor: scrape.floor,
                up: Vec3::Y,
                age: 0.0,
                life: dice.between(0.2, 0.75),
                size: dice.between(0.002, 0.005),
                deep: 1.0,
                seed: dice.roll(),
            });
        }
    }

    /// Everything flies on for `dt` s. The nearer there are too many sheets,
    /// the faster they age, so none has to go at once.
    fn fly(&mut self, level: &Level, dt: f32) {
        let count = |bits: &[Bit]| {
            let sheets = bits.iter().filter(|b| b.sheet()).count();
            [sheets, bits.len() - sheets]
        };
        let full = count(&self.bits)[0] as f32 / level.sheets as f32;
        let hurry = 3.0 * smoothstep(0.7, 1.0, full);
        for bit in &mut self.bits {
            bit.fly(dt);
            if bit.sheet() {
                bit.age += hurry * dt;
            }
        }
        self.bits.retain(|b| b.age < b.life);
        self.wheels.retain(|_, wheel| {
            wheel.quiet += dt;
            wheel.quiet < 1.0
        });
        // Past the most, the oldest go: they are first.
        let [sheets, streaks] = count(&self.bits);
        let mut over = [
            sheets.saturating_sub(level.sheets),
            streaks.saturating_sub(level.streaks),
        ];
        self.bits.retain(|b| {
            let over = &mut over[usize::from(!b.sheet())];
            let goes = *over > 0;
            *over -= usize::from(goes);
            !goes
        });
    }
}

/// The quads of the scraps and sparks among `bits`, measured from `eye`.
fn streaks(bits: &[Bit], eye: DVec3) -> impl Iterator<Item = Quad> + '_ {
    let streaks = bits.iter().filter(|b| !b.sheet());
    streaks.map(move |bit| {
        let long = (bit.vel.length() * SHUTTER / 2.0).max(SHORT / 2.0);
        CORNERS.map(|uv| Corner {
            at: (bit.at - eye).as_vec3(),
            size: bit.vel.normalize_or(Vec3::Y) * long,
            uv,
            look: Vec4::new(bit.look(), bit.age / bit.life, bit.size, bit.deep),
        })
    })
}

/// The one thing all that is in the air is drawn by.
#[derive(Component)]
pub struct Aloft(Handle<Mesh>);

pub fn setup(mut commands: Commands, air: Res<Air>, mut meshes: ResMut<Assets<Mesh>>) {
    let mesh = meshes.add(mesh(&[[Corner::default(); 4]]));
    commands.spawn((
        Aloft(mesh.clone()),
        Mesh3d(mesh),
        MeshMaterial3d(air.material.clone()),
        WorldPos::default(),
        Transform::default(),
        Visibility::Hidden,
        NotShadowCaster,
        NoFrustumCulling,
    ));
}

/// Flies everything on and draws it as the main camera sees it.
#[allow(clippy::too_many_arguments)]
pub fn show(
    mut air: ResMut<Air>,
    (mut tires, mut scrapes): (MessageReader<Tire>, MessageReader<Scrape>),
    (time, fixed): (Res<Time>, Res<Time<Fixed>>),
    (graphics, daytime): (Res<Graphics>, Res<Daytime>),
    (player, switches): (Res<Player>, Res<Switches>),
    camera: Option<Single<(&WorldPos, &Transform, &Projection), With<OriginFocus>>>,
    mut aloft: Single<(&Aloft, &mut WorldPos, &mut Visibility), Without<OriginFocus>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Effect>>,
) {
    let level = Level::of(graphics.0);
    let step = fixed.timestep().as_secs_f32();
    for tire in tires.read() {
        air.roll(tire, &level, step);
    }
    for scrape in scrapes.read() {
        air.scrape(scrape, &level, step);
    }
    air.fly(&level, time.delta_secs());
    let (aloft, at, visibility) = &mut *aloft;
    let shown = camera.filter(|_| !air.bits.is_empty()).and_then(|camera| {
        let (at, transform, Projection::Perspective(lens)) = *camera else {
            return None;
        };
        let high = (lens.fov / 2.0).tan();
        let eye = Eye {
            at: at.0,
            turned: transform.rotation,
            sees: Vec2::new(high * lens.aspect_ratio, high),
        };
        let mut quads = cloud::quads(&air.bits, &eye, daytime.sun, level.covers);
        quads.extend(streaks(&air.bits, eye.at));
        (!quads.is_empty()).then_some((eye, quads))
    });
    let Some((eye, quads)) = shown else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    at.0 = eye.at;
    let _ = meshes.insert(&aloft.0, mesh(&quads));
    if let Some(mut effect) = materials.get_mut(&air.material) {
        let (pos, rot) = player.pose(fixed.overstep_fraction_f64());
        let half = player.spec.half_extents;
        let middle = pos + rot * DVec3::Z * player.spec.box_offset;
        let back = rot.inverse().as_quat();
        effect.car = Mat4::from_quat(back) * Mat4::from_translation((eye.at - middle).as_vec3());
        let lamps = match (player.controls.brake > 0.05, switches.headlights) {
            (true, _) => 1.0,
            (_, true) => 0.25,
            _ => 0.0,
        };
        effect.body = Vec4::new(half.x as f32, 1.25, half.y as f32, lamps);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn tire(vel: Vec3, slide: Vec3, slip: f32, on: Surface) -> Tire {
        Tire {
            of: (0, 2),
            at: DVec3::new(0.0, 26.0, 0.0),
            up: Vec3::Y,
            ahead: Vec3::NEG_Z,
            vel,
            slide,
            slip,
            load: 1.0,
            on: Some(on),
        }
    }

    /// What is in the air after a tire has spun at 15 m/s for `seconds` where
    /// it stands on `on`.
    pub fn spun(seconds: f32, on: Surface) -> Vec<Bit> {
        let (mut air, level) = (Air::new(default()), Level::of(Quality::Medium));
        for _ in 0..(seconds / DT) as usize {
            air.roll(&tire(Vec3::ZERO, Vec3::Z * 15.0, 9.0, on), &level, DT);
            air.fly(&level, DT);
        }
        air.bits
    }

    /// How much there is of one kind.
    fn there(bits: &[Bit], kind: Kind) -> f32 {
        let bits = bits.iter().filter(|b| b.kind == kind);
        bits.map(|b| b.deep).sum()
    }

    #[test]
    fn a_chirp_hardly_smokes_and_a_burnout_makes_a_cloud() {
        let asphalt = |seconds| there(&spun(seconds, Surface::Asphalt), Kind::Smoke);
        let (chirp, burnout) = (asphalt(0.1), asphalt(2.0));
        assert!(chirp < 0.02 * burnout, "{chirp} {burnout}");
        assert!(burnout > 10.0, "{burnout}");
        // One that rolls does not at all, nor one at the edge of its grip.
        let (mut air, level) = (Air::new(default()), Level::of(Quality::Medium));
        for slip in [0.3, 1.0] {
            for _ in 0..120 {
                let fast = Vec3::NEG_Z * 40.0;
                let tire = tire(fast, fast * 0.08, slip, Surface::Asphalt);
                air.roll(&tire, &level, DT);
            }
        }
        assert!(air.bits.is_empty());
    }

    #[test]
    fn off_the_road_a_tire_digs_and_does_not_burn() {
        let bits = spun(1.0, Surface::Grass);
        let [smoke, dust, scraps] = [Kind::Smoke, Kind::Dust, Kind::Scrap].map(|k| there(&bits, k));
        assert!(
            smoke == 0.0 && dust > 2.0 && scraps > 10.0,
            "{smoke} {dust} {scraps}"
        );
        assert!(bits.iter().all(|b| b.at.y >= 26.0), "under the ground");
    }

    #[test]
    fn there_are_never_more_than_a_level_keeps() {
        let level = Level::of(Quality::Low);
        let mut air = Air::new(default());
        for _ in 0..4 {
            air.bits.extend(spun(4.0, Surface::Asphalt));
            air.bits.extend(spun(1.0, Surface::Grass));
        }
        air.fly(&level, DT);
        let sheets = air.bits.iter().filter(|b| b.sheet()).count();
        assert_eq!(sheets, level.sheets);
        assert_eq!(air.bits.len() - sheets, level.streaks);
    }

    #[test]
    fn each_lower_level_shows_less() {
        let [low, medium, high] = [Quality::Low, Quality::Medium, Quality::High].map(Level::of);
        for (a, b) in [(&low, &medium), (&medium, &high)] {
            assert!(a.sheets < b.sheets && a.streaks <= b.streaks);
            assert!(a.covers < b.covers && a.made < b.made && a.large <= b.large);
        }
    }

    #[test]
    fn sparks_fly_on_from_where_a_body_scrapes() {
        let (mut air, level) = (Air::new(default()), Level::of(Quality::Medium));
        let scrape = |along: Vec3| Scrape {
            at: [DVec3::new(0.9, 26.5, -2.0); 2],
            floor: 26.0,
            off: Vec3::NEG_X,
            along,
            knock: 0.0,
        };
        for _ in 0..60 {
            air.scrape(&scrape(Vec3::NEG_Z * 20.0), &level, DT);
            air.fly(&level, DT);
        }
        let sparks: Vec<&Bit> = air.bits.iter().collect();
        assert!((40..=200).contains(&sparks.len()), "{}", sparks.len());
        assert!(sparks
            .iter()
            .all(|s| s.kind == Kind::Spark && s.at.y >= 26.0));
        let mean = sparks.iter().map(|s| s.at.z).sum::<f64>() / sparks.len() as f64;
        assert!(mean < -3.0, "{mean}");
        // Creeping along a wall makes none.
        let mut air = Air::new(default());
        for _ in 0..60 {
            air.scrape(&scrape(Vec3::NEG_Z * 1.5), &level, DT);
        }
        assert!(air.bits.is_empty());
    }
}
