//! The marks sliding tires leave on pavement: a strip behind each wheel, laid
//! from where it was drawn step by step, as wide as what drags and as dark as
//! it slips and is loaded. They are kept by the stretch, a mesh each, so only
//! the newest are sent to the renderer again. They stay as long as a race
//! may take; the oldest stretch fades before that once there are too many.

use super::{mesh, smoothstep, Corner, Effect, Kind, Quad, Tire, JUMP};
use crate::origin::WorldPos;
use crate::world::sky::Graphics;
use bevy::{light::NotShadowCaster, math::DVec3, mesh::MeshTag, prelude::*};
use pitstop_core::ipc::Quality;
use std::collections::{HashMap, VecDeque};

/// How long a mark lasts, and how much of that it fades over, s; the shader
/// has both.
const LIFE: f64 = 900.0;
const FADE: f64 = 10.0;
/// The renderer's clock starts over after this long, s.
const CLOCK: f64 = 3600.0;
/// Quads in a stretch.
const STRETCH: usize = 256;
/// From this slip on, as a share of what grips the most, rubber stays on the
/// road, and as much as can from there on, so braking as hard as the tires
/// can leaves a light strip; and the same for how fast the tread goes over
/// it, m/s.
const SLIP: [f32; 2] = [0.85, 1.9];
const SLIDE: [f32; 2] = [0.3, 1.5];
/// A tire that goes faster than the first of these, m/s, leaves half as much
/// on each meter as one no faster than the second.
const FAST: [f32; 2] = [30.0, 10.0];
/// A strip runs straight for this long at most, m, and turns by this much at
/// a time, as the cosine of it, or changes by this much of its rubber.
const STEP: f32 = 1.2;
const BEND: f32 = 0.998;
const CHANGE: f32 = 0.15;
/// A tire's tread is this wide, and its patch on the road this long, m.
const TREAD: f32 = 0.24;
const PATCH: f32 = 0.16;
/// How far over the ground a mark lies, m: over the lane paint.
const LIFT: f32 = 0.014;
/// How much later marks are drawn than all else that is seen through, m.
const AFTER: f32 = 10_000.0;

/// Stretches kept, each some 150 m of one wheel's marks.
fn most(quality: Quality) -> usize {
    match quality {
        Quality::Low => 24,
        Quality::Medium => 64,
        Quality::High => 96,
    }
}

/// How much rubber a tire leaves where it is, 0 to 1.
fn rubber(tire: &Tire) -> f32 {
    if !tire.paved() {
        return 0.0;
    }
    let slips = ((tire.slip - SLIP[0]) / (SLIP[1] - SLIP[0])).clamp(0.0, 1.0);
    let slides = smoothstep(SLIDE[0], SLIDE[1], tire.slide.length());
    let slow = 1.0 + smoothstep(FAST[0], FAST[1], tire.vel.length());
    // Braking or spinning lays twice what a corner taken as hard does.
    let straight = 1.0 + tire.slide.normalize_or_zero().dot(tire.ahead).abs();
    let much = (slips * slides * tire.load.sqrt() * slow * straight).min(1.0);
    // Too little to see is none, or a car driven hard would lay strips all
    // along the road.
    if much > 0.1 {
        much
    } else {
        0.0
    }
}

/// A line across a mark.
#[derive(Clone, Copy, Debug)]
struct Rib {
    at: DVec3,
    /// From its middle to its right edge.
    half: Vec3,
    /// Meters from where the mark began.
    along: f32,
    rubber: f32,
    /// How far the wheel slid the way it points, 0 to 1: its tread shows.
    straight: f32,
}

impl Rib {
    /// Under `tire`, on from `last`.
    fn of(tire: &Tire, last: Option<&Rib>) -> Self {
        let way = if tire.vel.length_squared() > 0.25 {
            tire.vel.normalize()
        } else {
            tire.ahead
        };
        let straight = way.dot(tire.ahead).abs().min(1.0);
        let wide = TREAD * straight + PATCH * (1.0 - straight * straight).sqrt();
        let half = way.cross(tire.up).normalize_or_zero() * wide / 2.0;
        // Going back on itself, a strip keeps its sides.
        let turned = last.is_some_and(|last| last.half.dot(half) < 0.0);
        Self {
            at: tire.at + (tire.up * LIFT).as_dvec3(),
            half: if turned { -half } else { half },
            along: last.map_or(0.0, |l| l.along + l.at.distance(tire.at) as f32),
            rubber: rubber(tire),
            straight: straight * straight,
        }
    }
}

/// A wheel that has just been heard of.
struct Trail {
    /// It after the last two steps: it is drawn on its way between them.
    steps: [Tire; 2],
    /// Where its strip is fixed to the road, and the quad from there to the
    /// wheel, by stretch and place in it.
    fixed: Option<(Rib, (usize, usize))>,
    heard: f64,
}

struct Stretch {
    /// What its quads are measured from.
    corner: DVec3,
    quads: Vec<Quad>,
    /// Whether the renderer has not been sent the quads as they are.
    changed: bool,
    drawn: Option<(Entity, Handle<Mesh>)>,
    /// When its last quad was begun, and when it is gone if there are too
    /// many, s.
    last: f64,
    gone: Option<f64>,
}

#[derive(Resource)]
pub struct Marks {
    material: Handle<Effect>,
    trails: HashMap<(u32, u8), Trail>,
    /// Oldest first; the last one takes the new quads.
    stretches: VecDeque<Stretch>,
    /// How many stretches have been taken up, so each keeps its number.
    taken: usize,
}

impl FromWorld for Marks {
    fn from_world(world: &mut World) -> Self {
        Self::new(super::effect(world, AFTER))
    }
}

impl Marks {
    fn new(material: Handle<Effect>) -> Self {
        Self {
            material,
            trails: HashMap::new(),
            stretches: VecDeque::new(),
            taken: 0,
        }
    }

    /// Takes a wheel after a step on from where it was after the last one.
    fn step(&mut self, tire: &Tire, now: f64) {
        let new = || Trail {
            steps: [*tire; 2],
            fixed: None,
            heard: now,
        };
        let trail = self.trails.entry(tire.of).or_insert_with(new);
        let was = trail.steps[1];
        if was.at.distance(tire.at) > JUMP {
            *trail = new();
            return;
        }
        (trail.steps, trail.heard) = ([was, *tire], now);
        let slides = rubber(&was) > 0.0 || rubber(tire) > 0.0;
        let fixed = match trail.fixed {
            None if slides => Some(Rib::of(&was, None)),
            None => None,
            Some((last, quad)) => {
                let rib = Rib::of(&was, Some(&last));
                let far = rib.along - last.along;
                let turn = rib
                    .half
                    .normalize_or_zero()
                    .dot(last.half.normalize_or_zero());
                let differs = turn < BEND || (rib.rubber - last.rubber).abs() > CHANGE;
                if slides && far < STEP && !(differs && far > 0.05) {
                    return;
                }
                self.reach(quad, &last, &rib);
                slides.then_some(rib)
            }
        };
        let quad = fixed.map(|rib| (rib, self.begin(&rib, now)));
        if let Some(trail) = self.trails.get_mut(&tire.of) {
            trail.fixed = quad;
        }
    }

    /// Begins a quad at `rib` and says which it is.
    fn begin(&mut self, rib: &Rib, now: f64) -> (usize, usize) {
        let full = |s: &Stretch| s.quads.len() == STRETCH || s.gone.is_some();
        if self.stretches.back().is_none_or(full) {
            self.stretches.push_back(Stretch {
                corner: rib.at,
                quads: Vec::with_capacity(STRETCH),
                changed: false,
                drawn: None,
                last: now,
                gone: None,
            });
        }
        let number = self.taken + self.stretches.len() - 1;
        let stretch = &mut self.stretches[number - self.taken];
        let born = now.rem_euclid(CLOCK) as f32;
        stretch.quads.push([Corner::default(); 4].map(|c| Corner {
            look: Vec4::Y * born,
            ..c
        }));
        stretch.last = now;
        let quad = (number, stretch.quads.len() - 1);
        self.reach(quad, rib, rib);
        quad
    }

    /// Lays a quad from one rib to another.
    fn reach(&mut self, (number, quad): (usize, usize), from: &Rib, to: &Rib) {
        let stretch = number.checked_sub(self.taken);
        let Some(stretch) = stretch.and_then(|k| self.stretches.get_mut(k)) else {
            return;
        };
        let born = stretch.quads[quad][0].look.y;
        let corner = |rib: &Rib, side: f32| Corner {
            at: (rib.at - stretch.corner).as_vec3() + rib.half * side,
            size: Vec3::ZERO,
            uv: Vec2::new(side, rib.along),
            look: Vec4::new(Kind::Mark as u32 as f32, born, rib.straight, rib.rubber),
        };
        stretch.quads[quad] = [
            corner(from, -1.0),
            corner(from, 1.0),
            corner(to, 1.0),
            corner(to, -1.0),
        ];
        stretch.changed = true;
    }

    /// Lays the strips on to the wheels where they are drawn, a share `a` of
    /// the way through the last step, and forgets those not heard of lately.
    fn follow(&mut self, a: f32, now: f64) {
        self.trails.retain(|_, trail| now - trail.heard < 0.5);
        let ends: Vec<_> = self
            .trails
            .values()
            .filter_map(|trail| {
                let (last, quad) = trail.fixed?;
                let [was, is] = &trail.steps;
                let drawn = Tire {
                    at: was.at.lerp(is.at, f64::from(a)),
                    ..if a < 0.5 { *was } else { *is }
                };
                Some((quad, last, Rib::of(&drawn, Some(&last))))
            })
            .collect();
        for (quad, last, rib) in ends {
            self.reach(quad, &last, &rib);
        }
    }

    /// Lets the oldest stretches go, and gives back what drew them.
    fn tidy(&mut self, now: f64, most: usize) -> Vec<Entity> {
        let over = self.stretches.len().saturating_sub(most);
        for stretch in self.stretches.iter_mut().take(over) {
            stretch.gone.get_or_insert(now + FADE);
        }
        let mut entities = Vec::new();
        let done = |s: &mut Stretch| now > s.gone.unwrap_or(f64::MAX).min(s.last + LIFE);
        while let Some(stretch) = self.stretches.pop_front_if(done) {
            self.taken += 1;
            entities.extend(stretch.drawn.map(|(entity, _)| entity));
        }
        entities
    }
}

/// Lays the marks of the last steps, and draws the stretches that changed.
pub fn lay(
    mut commands: Commands,
    mut marks: ResMut<Marks>,
    mut tires: MessageReader<Tire>,
    (time, fixed): (Res<Time>, Res<Time<Fixed>>),
    graphics: Res<Graphics>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let marks = &mut *marks;
    let now = time.elapsed_secs_f64();
    for tire in tires.read() {
        marks.step(tire, now);
    }
    marks.follow(fixed.overstep_fraction(), now);
    for entity in marks.tidy(now, most(graphics.0)) {
        commands.entity(entity).despawn();
    }
    for stretch in marks.stretches.iter_mut().filter(|s| s.changed) {
        stretch.changed = false;
        let mesh = mesh(&stretch.quads);
        if let Some((_, drawn)) = &stretch.drawn {
            let _ = meshes.insert(drawn, mesh);
            continue;
        }
        let mesh = meshes.add(mesh);
        let entity = commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(marks.material.clone()),
            MeshTag::default(),
            WorldPos(stretch.corner),
            Transform::default(),
            NotShadowCaster,
        ));
        stretch.drawn = Some((entity.id(), mesh));
    }
    // The shader fades by its tag a stretch that goes early: by when it is
    // gone, in sixteenths of a second, and one, as none is zero.
    for stretch in &marks.stretches {
        if let (Some(gone), Some((entity, _))) = (stretch.gone, &stretch.drawn) {
            let tag = (gone.rem_euclid(CLOCK) * 16.0) as u32 + 1;
            commands.entity(*entity).insert(MeshTag::new(tag));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_core::ground::Surface;

    /// A wheel locked at `z`, going north at 15 m/s.
    fn locked(z: f64) -> Tire {
        Tire {
            of: (0, 2),
            at: DVec3::new(3.0, 26.0, z),
            up: Vec3::Y,
            ahead: Vec3::NEG_Z,
            vel: Vec3::NEG_Z * 15.0,
            slide: Vec3::NEG_Z * 15.0,
            slip: 10.0,
            load: 0.9,
            on: Some(Surface::Asphalt),
        }
    }

    const STEP_S: f64 = 1.0 / 60.0;

    /// Marks after a wheel rolls, slides over `on` from step 10 to 40, and
    /// rolls on.
    fn slid(on: Surface) -> Marks {
        let mut marks = Marks::new(default());
        for k in 0..60 {
            let mut tire = locked(-0.25 * f64::from(k));
            tire.on = Some(on);
            if !(10..40).contains(&k) {
                (tire.slip, tire.slide) = (0.1, Vec3::ZERO);
            }
            marks.step(&tire, f64::from(k) * STEP_S);
            marks.follow(0.4, f64::from(k) * STEP_S);
        }
        marks
    }

    #[test]
    fn a_slide_leaves_one_strip_as_wide_as_the_tire() {
        let marks = slid(Surface::Asphalt);
        assert_eq!(marks.stretches.len(), 1);
        let quads = &marks.stretches[0].quads;
        // 7.5 m of it, tapered at both ends, and without a gap.
        let [first, .., last] = &quads[..] else {
            panic!("{} quads", quads.len());
        };
        assert!(first[0].look.w == 0.0 && last[2].look.w == 0.0);
        let dark = quads.iter().map(|q| q[1].look.w).fold(0.0, f32::max);
        assert!(dark > 0.9, "{dark}");
        let length = first[0].at.distance(last[3].at);
        assert!((7.4..8.1).contains(&length), "{length} m");
        for pair in quads.windows(2) {
            assert!(pair[0][2].at.distance(pair[1][1].at) < 1e-4);
            assert!(pair[0][3].at.distance(pair[1][0].at) < 1e-4);
        }
        for q in quads {
            assert!((q[0].at.distance(q[1].at) - TREAD).abs() < 1e-4);
        }
        assert!(slid(Surface::Grass).stretches.is_empty());
    }

    #[test]
    fn a_wheel_put_down_elsewhere_draws_no_line_there() {
        let mut marks = Marks::new(default());
        for (k, z) in [0.0, -0.25, -0.5, 300.0, 299.75, 299.5]
            .into_iter()
            .enumerate()
        {
            marks.step(&locked(z), k as f64 * STEP_S);
            marks.follow(1.0, k as f64 * STEP_S);
        }
        let quads = marks.stretches.iter().flat_map(|s| &s.quads);
        let longest = quads.map(|q| q[0].at.distance(q[3].at)).fold(0.0, f32::max);
        assert!(longest < 1.0, "{longest} m");
    }

    #[test]
    fn the_oldest_go_when_there_are_too_many_and_all_in_the_end() {
        let mut marks = Marks::new(default());
        // Round and round, so that every step lays a quad.
        let mut now = 0.0;
        for k in 0..5 * STRETCH {
            now = k as f64 * STEP_S;
            let turn = k as f32 * 0.2;
            let mut tire = locked(0.0);
            tire.vel = Vec3::new(turn.sin(), 0.0, turn.cos()) * 15.0;
            tire.at.x += f64::from(turn.sin()) * 0.7;
            tire.at.z += f64::from(turn.cos()) * 0.7;
            marks.step(&tire, now);
        }
        assert_eq!(marks.stretches.len(), 5);
        marks.tidy(now, 3);
        let going = marks.stretches.iter().map(|s| s.gone.is_some());
        assert!(going.eq([true, true, false, false, false]));
        marks.tidy(now + FADE + 0.1, 3);
        assert_eq!((marks.stretches.len(), marks.taken), (3, 2));
        marks.tidy(now + LIFE + 0.1, 3);
        assert!(marks.stretches.is_empty());
        // And the next slide begins afresh.
        for k in 0..3 {
            marks.step(&locked(-0.25 * f64::from(k)), 2.0 * LIFE);
        }
        assert_eq!(marks.stretches.len(), 1);
    }
}
