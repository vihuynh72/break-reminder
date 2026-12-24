//! Turning round where a road ends: to and fro at walking pace with the wheel
//! hard over, as far each way as the paving, the walls and other cars leave
//! room, until the car faces back.

use super::DT;
use crate::car::Player;
use crate::ground::WorldGround;
use crate::rescue::spot::fits;
use crate::session::Spot;
use bevy::math::{DQuat, DVec3};
use pitstop_traffic::Vehicle;
use pitstop_vehicle::Controls;
use std::f64::consts::{PI, TAU};

/// Walking pace, m/s.
const PACE: f64 = 1.3;
/// It stands between two moves while the wheel goes over, s.
const PAUSE: f64 = 0.7;
/// How far on it looks for room, m: what it takes to stop, and a little.
const LOOK: [f64; 2] = [0.35, 0.7];
/// Facing back to within this, rad, it drives on.
const FACING: f64 = 0.6;
/// A move shorter than this got it nowhere, m, and two such after one another
/// are no way round, as is so long in all, s.
const SHORT: f64 = 0.4;
const MOST: f64 = 90.0;
/// It waits this long for a car in its way, s, before it tries the other way.
const WAITS: f64 = 6.0;

pub(super) struct Turning {
    /// The yaw to face in the end.
    to: f64,
    /// Whether it goes back now, how far it has, and what it still pauses, s.
    back: bool,
    moved: f64,
    pause: f64,
    /// Moves that got nowhere, and whether the wheels may leave the paving, as
    /// they do where it is too narrow.
    stuck: u32,
    over: bool,
    /// Seconds waited for a car, seconds in all, and more throttle where it
    /// does not get off.
    waited: f64,
    time: f64,
    push: f64,
}

impl Turning {
    /// Round from `yaw`.
    pub fn new(yaw: f64) -> Self {
        Self {
            to: yaw + PI,
            back: false,
            moved: 0.0,
            pause: PAUSE,
            stuck: 0,
            over: false,
            waited: 0.0,
            time: 0.0,
            push: 0.0,
        }
    }

    /// Looks where to go now. Once it is over it says so: whether the car faces
    /// back, or there is no way round.
    pub fn look(&mut self, player: &Player, cars: &[Vehicle], world: &WorldGround) -> Option<bool> {
        self.time += DT;
        self.moved += player.now.speed * DT;
        let left = (self.to - player.yaw()).rem_euclid(TAU);
        if left.min(TAU - left) < FACING {
            return Some(true);
        }
        if self.time > MOST {
            return Some(false);
        }
        self.pause -= DT;
        if self.pause > 0.0 {
            return None;
        }
        let ways = LOOK.map(|on| self.on(player, on));
        let settled = |s: Spot| Spot {
            pos: world.settle(s.pos),
            ..s
        };
        let mut room = ways.iter();
        if room.all(|&s| fits(world, &player.spec, settled(s), !self.over)) {
            let car = ways
                .iter()
                .any(|s| cars.iter().any(|v| touches(player, *s, v)));
            self.waited = if car { self.waited + DT } else { 0.0 };
            if self.waited < WAITS {
                return None;
            }
        }
        self.stuck = if self.moved < SHORT {
            self.stuck + 1
        } else {
            0
        };
        if self.stuck > 1 {
            if self.over {
                return Some(false);
            }
            (self.over, self.stuck) = (true, 0);
        }
        self.back = !self.back;
        (self.moved, self.pause, self.waited, self.push) = (0.0, PAUSE, 0.0, 0.0);
        None
    }

    /// Where the car is once it has gone `on` meters further, the wheel hard
    /// over: to the left ahead and to the right back, which both turn it left.
    fn on(&self, player: &Player, on: f64) -> Spot {
        let (spec, yaw) = (&player.spec, player.yaw());
        let turned = on * spec.steering.max_angle.tan() / spec.steering.wheelbase;
        let fwd = |yaw: f64| DVec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let axle = player.now.pos - fwd(yaw) * spec.rear.z;
        let on = if self.back { -on } else { on };
        let axle = axle + fwd(yaw + turned / 2.0) * on;
        let yaw = yaw + turned;
        Spot {
            pos: axle + fwd(yaw) * spec.rear.z,
            yaw,
        }
    }

    /// The controls for it, at `speed` m/s ahead in `gear`.
    pub fn controls(&mut self, speed: f64, gear: i8) -> Controls {
        let along = if self.back { -speed } else { speed };
        let want = if self.back { -1 } else { 1 };
        let mut c = Controls {
            steer: if self.back { -1.0 } else { 1.0 },
            ..Controls::default()
        };
        if self.pause > 0.0 || self.waited > 0.0 || along < -0.2 {
            c.brake = 1.0;
        } else {
            // Harder where it does not get off, as up a slope or a curb.
            self.push += if along < PACE / 3.0 { 0.25 * DT } else { -DT };
            self.push = self.push.clamp(0.0, 0.6);
            c.throttle = (0.15 + 0.4 * (PACE - along) + self.push).clamp(0.0, 0.9);
            c.brake = (along - PACE - 0.4).clamp(0.0, 1.0);
        }
        if speed.abs() < 0.5 && gear.signum() != want {
            c.gear = Some(want);
        }
        c
    }
}

/// Whether the player's car at `spot` comes up against `v`: each as three
/// discs in a row.
fn touches(player: &Player, spot: Spot, v: &Vehicle) -> bool {
    if (v.pos.y - spot.pos.y).abs() > 2.5 || v.pos.distance(spot.pos) > 14.0 {
        return false;
    }
    let row = |middle: DVec3, yaw: f64, half: f64| {
        let fwd = DQuat::from_rotation_y(yaw) * DVec3::NEG_Z;
        [-1.0, 0.0, 1.0].map(|k| (middle + fwd * k * half).with_y(0.0))
    };
    let (own, half) = (player.spec.half_extents, f64::from(v.length) / 2.0);
    let near = own.x + f64::from(v.width) / 2.0 + 0.2;
    let other = row(v.pos, v.yaw, half - 1.0);
    let mut discs = row(spot.pos, spot.yaw, own.y - 1.0).into_iter();
    discs.any(|p| other.iter().any(|q| p.distance(*q) < near))
}

#[cfg(test)]
mod tests {
    use super::super::Autodrive;
    use super::*;
    use pitstop_map::{
        graph::{Connection, Control, LaneId, RoadGraph, Turn},
        index::LaneIndex,
    };
    use std::sync::Arc;

    /// A road `wide` from west to east, 100 m long, with a lane each way and an
    /// end at both, where it turns back on the spot.
    fn court(wide: f32) -> RoadGraph {
        let mut graph = pitstop_map::fixtures::grid_city(1);
        let (lane, mut road) = (graph.lanes[0].clone(), graph.segments[0].clone());
        let (a, b) = (DVec3::X * -50.0, DVec3::X * 50.0);
        let lanes = [(a, b, 1.65), (b, a, -1.65)].map(|(from, to, side)| {
            let mut lane = lane.clone();
            let side = DVec3::Z * side;
            (lane.segment, lane.length, lane.index) = (0, 100.0, 0);
            lane.path = vec![from + side, to + side];
            lane
        });
        graph.lanes = lanes.to_vec();
        graph.lanes[1].forward = !graph.lanes[0].forward;
        (road.from, road.to, road.oneway, road.width) = (0, 1, false, wide);
        (road.lanes_fwd, road.lanes_back) = (vec![0], vec![1]);
        (road.centerline, road.bridge) = (vec![a, b], false);
        graph.segments = vec![road];
        let mut node = graph.nodes[0].clone();
        (node.control, node.segments) = (Control::None, vec![0]);
        node.outline.clear();
        graph.nodes = [a, b]
            .map(|pos| pitstop_map::graph::Node {
                pos,
                ..node.clone()
            })
            .to_vec();
        graph.connections = [(0, 1), (1, 0)]
            .map(|(from, to): (LaneId, LaneId)| {
                let end = |l: LaneId, k: usize| graph.lanes[l as usize].path[k];
                Connection {
                    from,
                    to,
                    node: 1 - from,
                    turn: Turn::UTurn,
                    path: vec![end(from, 1), end(to, 0)],
                    length: 3.3,
                    yields_to: vec![],
                    stop: false,
                }
            })
            .to_vec();
        for (k, lane) in graph.lanes.iter_mut().enumerate() {
            lane.outgoing = vec![k as u32];
        }
        graph
    }

    /// Lets the car drive itself into the court for `seconds`: how far east it
    /// got, where it is then, its driver, and the furthest a wheel was from the
    /// middle of the road.
    fn into_a_court(wide: f32, seconds: f64) -> (f64, Player, Autodrive, f64) {
        let graph = Arc::new(court(wide));
        let lanes = LaneIndex::new(&graph);
        let world = WorldGround::level(graph.clone());
        let mut player = Player::new(DVec3::new(-20.0, 0.0, 1.65), -PI / 2.0);
        (player.arrived, player.assists.auto_shift) = (true, true);
        let mut auto = Autodrive::for_map(true, &graph);
        let (mut east, mut aside) = (f64::MIN, 0.0_f64);
        for k in 0..(seconds / DT) as u32 {
            if !auto.on {
                break;
            }
            let mut controls = auto.drive(&player, &graph, &lanes);
            (controls.shift_up, controls.shift_down) = (false, false);
            player.step(DT, controls, &world, &lanes, &graph);
            auto.see(&player, &[], &world, &graph, f64::from(k) * DT);
            east = east.max(player.now.pos.x);
            for wheel in &player.now.wheels {
                aside = aside.max(wheel.center.z.abs());
            }
            if player.now.pos.x < 0.0 && east > 30.0 {
                break;
            }
        }
        (east, player, auto, aside)
    }

    #[test]
    fn turns_round_where_the_road_ends_and_drives_out() {
        // As wide as most courts, with room for no turn in one go.
        let (east, player, auto, aside) = into_a_court(6.6, 70.0);
        assert!(east > 38.0, "it came to the end: {east}");
        assert!(auto.on && player.now.pos.x < 0.0, "{}", player.now.pos);
        assert!(
            (player.yaw() - PI / 2.0).cos() > 0.9,
            "yaw {}",
            player.yaw()
        );
        assert!(aside < 3.4, "a wheel {aside} m from the middle");
    }

    #[test]
    fn stops_at_its_routes_end_rather_than_turn_round() {
        let graph = Arc::new(court(6.6));
        let lanes = LaneIndex::new(&graph);
        let world = WorldGround::level(graph.clone());
        let mut player = Player::new(DVec3::new(-20.0, 0.0, 1.65), -PI / 2.0);
        (player.arrived, player.assists.auto_shift) = (true, true);
        let mut auto = Autodrive::for_map(true, &graph);
        // Its route ends 2 m before the road does.
        auto.follow(vec![vec![0]], Some(98.0));
        for k in 0..60 * 40 {
            if !auto.on {
                break;
            }
            let mut controls = auto.drive(&player, &graph, &lanes);
            (controls.shift_up, controls.shift_down) = (false, false);
            player.step(DT, controls, &world, &lanes, &graph);
            auto.see(&player, &[], &world, &graph, f64::from(k) * DT);
        }
        assert!(!auto.on && !auto.gave_up, "at {}", player.now.pos);
        assert!(
            (35.0..46.0).contains(&player.now.pos.x),
            "{}",
            player.now.pos
        );
        assert!((player.yaw() + PI / 2.0).cos() > 0.99);
    }

    #[test]
    fn hands_over_where_there_is_no_way_back() {
        let mut graph = court(6.6);
        (graph.segments[0].lanes_back, graph.lanes[1].kind) =
            (vec![], pitstop_map::graph::LaneKind::Bike);
        graph.lanes[0].outgoing.clear();
        let graph = Arc::new(graph);
        let lanes = LaneIndex::new(&graph);
        let world = WorldGround::level(graph.clone());
        let mut player = Player::new(DVec3::new(20.0, 0.0, 1.65), -PI / 2.0);
        player.arrived = true;
        let mut auto = Autodrive::for_map(true, &graph);
        for k in 0..60 * 30 {
            // Handed over, the game holds it on the brake.
            let held = Controls {
                brake: 1.0,
                ..Controls::default()
            };
            let controls = if auto.on {
                auto.drive(&player, &graph, &lanes)
            } else {
                held
            };
            player.step(DT, controls, &world, &lanes, &graph);
            auto.see(&player, &[], &world, &graph, f64::from(k) * DT);
        }
        assert!(!auto.on && auto.gave_up && player.at_rest());
    }
}
