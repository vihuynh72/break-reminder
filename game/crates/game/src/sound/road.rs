//! What the car drives on and beside, as it is heard: the surface under its
//! wheels, the lane dots and rumble strips they run over, the joints of the
//! bridges it crosses, the walls beside it, the bridge overhead and a
//! freeway some way off. All of it is read off the road graph and the ground
//! the car already drives on, after each step.

use super::rolling::{Road, OPEN};
use super::synth::Cue;
use super::watch;
use crate::ground::WorldGround;
use crate::route;
use bevy::math::{DVec2, DVec3};
use pitstop_core::ground::{Ground, Surface};
use pitstop_map::graph::{LaneKind, RoadClass, RoadGraph, SegId};
use pitstop_map::index::LaneIndex;
use pitstop_vehicle::{CarSpec, Telemetry};

/// A tire this near the middle of a freeway's lane line runs over its dots,
/// and one between these distances past its edge line over the strip cut
/// into the shoulder, m.
const DOTS: f64 = 0.17;
const STRIP: [f64; 2] = [0.17, 0.75];
/// A long bridge has a joint about this often, and no two joints are closer
/// than `APART`, m.
const SPAN: f64 = 32.0;
const APART: f64 = 8.0;
/// A joint thumps from this speed on, and as hard as it can from the second, m/s.
const THUMP: [f64; 2] = [3.0, 32.0];
/// Meters between the points a freeway is looked for at, how far off it is
/// heard, and how often it is looked for again, s.
const POINTS: f64 = 60.0;
const FAR: f64 = 1_500.0;
const AGAIN: f64 = 0.5;
/// A wall this much higher than the road sends back all it can, m.
const TALL: f64 = 3.0;
/// The heights of a chain-link fence, which sends back nothing, m.
const FENCE: std::ops::Range<f64> = 1.3..2.4;

pub struct Roadside {
    /// Points along the freeways.
    freeways: Vec<DVec2>,
    /// The way to the nearest one, m, and how long until it is looked for again, s.
    freeway: Option<DVec3>,
    wait: f64,
    /// The bridge the car was on after the last step and which of its spans,
    /// and how far it has gone since its last joint, m.
    span: Option<(SegId, u32)>,
    since: f64,
    /// How far off the last walls to its left and right and the last bridge
    /// overhead were, m.
    away: [f32; 3],
}

fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

/// The share of the car's noise a wall so `high` over the road, m, sends
/// back.
fn sends(high: f64) -> f64 {
    // shortcut: a fence is known by its height alone, so a wall that low is
    // silent too; let `Wall` say what it is once there are such walls.
    if FENCE.contains(&high) {
        return 0.0;
    }
    // The tires are near the ground, so even a barrier counts.
    (high / TALL).clamp(0.0, 1.0).sqrt()
}

impl Roadside {
    pub fn new(graph: &RoadGraph) -> Self {
        let freeways = graph
            .segments
            .iter()
            .filter(|s| s.class == RoadClass::Motorway)
            .flat_map(|s| s.centerline.windows(2))
            .flat_map(|w| {
                let (a, b) = (flat(w[0]), flat(w[1]));
                let n = (a.distance(b) / POINTS).ceil().max(1.0) as u32;
                (0..n).map(move |k| a.lerp(b, f64::from(k) / f64::from(n)))
            })
            .collect();
        Self {
            freeways,
            freeway: None,
            wait: 0.0,
            span: None,
            since: 0.0,
            away: [OPEN; 3],
        }
    }

    /// What the car hears of the road after a step of `dt` that left it at
    /// `now`, and the joint it crossed in it, if any.
    pub fn read(
        &mut self,
        (spec, now, dt): (&CarSpec, &Telemetry, f64),
        world: &WorldGround,
        lanes: &LaneIndex,
        graph: &RoadGraph,
    ) -> (Road, Option<Cue>) {
        let (p, fwd) = (now.pos, now.rot * DVec3::NEG_Z);
        let mut road = Road::default();
        let lane = lanes.nearest(p, route::yaw_of(fwd)).and_then(|(l, along)| {
            let lane = &graph.lanes[l as usize];
            let segment = &graph.segments[lane.segment as usize];
            let (q, dir) = route::at(&lane.path, f64::from(along));
            (q.distance(p) < f64::from(segment.width) / 2.0)
                .then_some((lane, segment, along, q, dir))
        });
        let bridge = lane.is_some_and(|(_, segment, ..)| segment.bridge);
        for (i, w) in now.wheels.iter().enumerate().filter(|(_, w)| w.contact) {
            let c = w.center;
            match world.ground.contact(c.x, c.z, p.y).map(|c| c.surface) {
                Some(Surface::Grass) => road.grass[i / 2] += 0.5,
                Some(Surface::Sidewalk) => road.concrete += 0.25,
                Some(Surface::Asphalt) if bridge => road.concrete += 0.25,
                _ => {}
            }
        }

        let mut span = None;
        if let Some((lane, segment, along, q, dir)) = lane {
            let right = dir.cross(DVec3::Y).normalize_or_zero();
            if matches!(segment.class, RoadClass::Motorway | RoadClass::Ramp) {
                // The lanes beside this one, by where they start.
                let ids = if lane.forward {
                    &segment.lanes_fwd
                } else {
                    &segment.lanes_back
                };
                let beside = |side: f64| {
                    ids.iter().map(|&l| &graph.lanes[l as usize]).any(|l| {
                        l.kind == LaneKind::Drive
                            && (l.path[0] - lane.path[0]).dot(right) * side > 1.0
                    })
                };
                let half = f64::from(lane.width) / 2.0;
                let inner = [beside(-1.0), beside(1.0)];
                for (i, w) in now.wheels.iter().enumerate().filter(|(_, w)| w.contact) {
                    let x = (w.center - q).dot(right);
                    let past = x.abs() - half;
                    let what = if inner[usize::from(x > 0.0)] {
                        (past.abs() < DOTS).then_some(&mut road.dots)
                    } else {
                        (STRIP[0]..STRIP[1])
                            .contains(&past)
                            .then_some(&mut road.strip)
                    };
                    if let Some(sides) = what {
                        sides[i % 2] += 0.5;
                    }
                }
            }
            if segment.bridge {
                let spans = (f64::from(lane.length) / SPAN).round().max(1.0);
                let k = f64::from(along) / f64::from(lane.length).max(1.0) * spans;
                span = Some((lane.segment, k.min(spans - 1.0) as u32));
            }
        }
        self.since += now.speed * dt;
        let mut joint = None;
        if span != self.span {
            self.span = span;
            let grounded = now.wheels.iter().any(|w| w.contact);
            if self.since > APART && now.speed > THUMP[0] && grounded {
                let hard = (now.speed - THUMP[0]) / (THUMP[1] - THUMP[0]);
                joint = Some(Cue::Joint {
                    strength: hard.min(1.0) as f32,
                    gap: (spec.steering.wheelbase / now.speed) as f32,
                });
            }
            self.since = 0.0;
        }

        let right = flat(fwd.cross(DVec3::Y)).normalize_or_zero();
        let here = flat(p);
        let near = |d: f64| (1.0 - d as f32 / OPEN).max(0.0);
        let near_by = world.walls_near(here.x, here.y, f64::from(OPEN));
        road.drags = watch::drags(spec, now, &near_by);
        for wall in near_by {
            let to = wall.nearest(here) - here;
            // Beside the car, not ahead of it or behind.
            if wall.meets(p.y) && to.dot(right).abs() > 0.7 * to.length() {
                let side = usize::from(to.dot(right) > 0.0);
                let much = near(to.length()) * sends(wall.top - p.y) as f32;
                if much > road.wall[side] {
                    (road.wall[side], self.away[side]) = (much, to.length() as f32);
                }
            }
        }
        if let Some(clear) = world.ground.overhead(p.x, p.z, p.y) {
            (road.roof, self.away[2]) = (near(clear), clear as f32);
        }
        road.away = self.away;

        self.wait -= dt;
        if self.wait <= 0.0 {
            self.wait = AGAIN;
            let on = lane.is_some_and(|(_, segment, ..)| segment.class == RoadClass::Motorway);
            let near = self.freeways.iter().map(|q| *q - here);
            self.freeway = near
                .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
                .filter(|to| !on && to.length() < FAR)
                .map(|to| DVec3::new(to.x, 0.0, to.y));
        }
        (road, joint)
    }

    /// How loud the freeway some way off is, 0 to 1, and the way to it: none
    /// for a car on one, among its traffic.
    pub fn freeway(&self) -> Option<(f32, DVec3)> {
        let to = self.freeway?;
        let d = to.length();
        // A line of cars fades with the distance's root, and the ground and
        // houses between take the rest.
        let level = ((1.0 - d / FAR) / (1.0 + d / 150.0)).sqrt();
        Some((level as f32, to.normalize_or_zero()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::car::Player;
    use pitstop_map::fixtures::grid_city;
    use pitstop_map::tile::{HeightGrid, Tile};
    use std::sync::Arc;

    /// The grid city with its street along z = -60 a one-way freeway bridge
    /// 7 m up, two lanes and shoulders 11 m wide, over flat ground.
    fn freeway() -> (Arc<RoadGraph>, LaneIndex, WorldGround) {
        let mut graph = grid_city(1);
        let deck = &mut graph.segments[0];
        (deck.class, deck.bridge, deck.oneway, deck.width) =
            (RoadClass::Motorway, true, true, 11.0);
        deck.centerline.iter_mut().for_each(|p| p.y = 7.0);
        let back = std::mem::take(&mut deck.lanes_back);
        for &l in deck.lanes_fwd.iter().chain(&back) {
            let lane = &mut graph.lanes[l as usize];
            lane.path.iter_mut().for_each(|p| p.y = 7.0);
            if !lane.forward {
                lane.forward = true;
                lane.path.reverse();
            }
        }
        graph.segments[0].lanes_fwd.extend(back);
        let graph = Arc::new(graph);
        let mut world = WorldGround::new(graph.clone());
        for (tx, tz) in [(-1, -1), (0, -1)] {
            world.add(&Tile {
                tx,
                tz,
                terrain: HeightGrid {
                    n: 2,
                    cell: 512.0,
                    heights: vec![0.0; 4],
                },
                buildings: Vec::new(),
                trees: Vec::new(),
                lights: Vec::new(),
                areas: Vec::new(),
                rails: Vec::new(),
            });
        }
        (graph.clone(), LaneIndex::new(&graph), world)
    }

    /// What is heard of the road going east at 30 m/s with the car's middle
    /// `z` meters south of the middle of the freeway, and the joints crossed.
    fn drive(z: f64) -> (Vec<Road>, usize) {
        let (graph, lanes, world) = freeway();
        let mut roadside = Roadside::new(&graph);
        let start = DVec3::new(-50.0, 7.0, -60.0 + z);
        let player = Player::new(start, route::yaw_of(DVec3::X));
        let mut now = player.now;
        now.speed = 30.0;
        let mut joints = 0;
        let heard = (0..190)
            .map(|_| {
                for p in [&mut now.pos]
                    .into_iter()
                    .chain(now.wheels.iter_mut().map(|w| {
                        w.contact = true;
                        &mut w.center
                    }))
                {
                    p.x += 0.5;
                }
                let step = (&player.spec, &now, 1.0 / 60.0);
                let (road, joint) = roadside.read(step, &world, &lanes, &graph);
                joints += usize::from(joint.is_some());
                road
            })
            .collect();
        (heard, joints)
    }

    #[test]
    fn hears_the_lane_line_the_shoulder_the_deck_and_its_wall() {
        let half = Player::new(DVec3::ZERO, 0.0).spec.front.half_track;
        let mid = |heard: &[Road]| heard[60];
        // In the right lane: concrete, no lines, the deck's right wall nearer.
        let (heard, joints) = drive(1.65);
        let road = mid(&heard);
        assert_eq!((road.dots, road.strip), ([0.0; 2], [0.0; 2]));
        assert!(road.concrete > 0.9 && road.grass == [0.0; 2]);
        assert!(road.wall[1] > road.wall[0] && (road.away[1] - 4.0).abs() < 0.5);
        // Its three spans have two joints between them.
        assert_eq!(joints, 2);
        // The left wheels on the line between the lanes, then the right ones
        // past the edge line.
        assert_eq!(mid(&drive(half).0).dots, [1.0, 0.0]);
        assert_eq!(mid(&drive(3.3 + 0.4 - half).0).strip, [0.0, 1.0]);
    }

    #[test]
    fn a_wall_sends_noise_back_and_a_fence_does_not() {
        assert!(sends(1.0) > 0.5 && sends(1.8) == 0.0 && sends(3.6) == 1.0);
    }

    #[test]
    fn hears_a_freeway_off_to_the_side_but_not_from_on_it() {
        let (graph, lanes, world) = freeway();
        let mut roadside = Roadside::new(&graph);
        let player = Player::new(DVec3::new(0.0, 0.0, 40.0), 0.0);
        let step = (&player.spec, &player.now, 1.0);
        roadside.read(step, &world, &lanes, &graph);
        let (level, to) = roadside.freeway().unwrap();
        assert!((0.5..0.9).contains(&level) && to.z < -0.8, "{level} {to}");
        let player = Player::new(DVec3::new(0.0, 7.0, -58.35), route::yaw_of(DVec3::X));
        let step = (&player.spec, &player.now, 1.0);
        roadside.read(step, &world, &lanes, &graph);
        assert_eq!(roadside.freeway(), None);
    }
}
