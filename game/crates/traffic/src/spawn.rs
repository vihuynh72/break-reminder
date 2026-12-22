//! Keeping the right number of cars around the player. Cars are added and
//! removed only where the player cannot see them.

use crate::idm::{B_COMF, S0};
use crate::net::{flat, flat_dist};
use crate::personality::Personality;
use crate::sim::TrafficSim;
use crate::vehicle::{Edge, Kind};
use crate::PlayerObs;
use glam::DVec3;
use pitstop_core::ipc::TrafficLevel;
use pitstop_map::graph::{LaneId, LaneKind, RoadClass};

/// Traffic through the day, hour by hour, as a share of the usual daytime level.
const RHYTHM: [f64; 24] = [
    0.15, 0.1, 0.08, 0.08, 0.12, 0.3, 0.6, 1.0, 1.2, 0.95, 0.85, 0.9, 0.95, 0.9, 0.9, 1.0, 1.15,
    1.25, 1.0, 0.75, 0.6, 0.5, 0.4, 0.25,
];

/// Cars per lane-kilometer.
pub(crate) fn density(class: RoadClass, hour: f32, level: TrafficLevel) -> f64 {
    let base = match class {
        RoadClass::Motorway => 20.0,
        RoadClass::Ramp => 8.0,
        RoadClass::Arterial => 15.0,
        RoadClass::Collector => 10.0,
        RoadClass::Residential => 5.0,
        RoadClass::Service => 1.0,
    };
    let level = match level {
        TrafficLevel::None => 0.0,
        TrafficLevel::Light => 0.4,
        TrafficLevel::Real => 1.0,
        TrafficLevel::Heavy => 1.8,
    };
    let h = f64::from(hour).rem_euclid(24.0);
    let (i, f) = (h as usize % 24, h.fract());
    base * level * (RHYTHM[i] * (1.0 - f) + RHYTHM[(i + 1) % 24] * f)
}

/// Whether the player could see a point: anything close, or ahead within a few blocks.
pub(crate) fn visible(player: &PlayerObs, p: DVec3) -> bool {
    let rel = flat(p - player.pos);
    let dist = rel.length();
    let ahead = -rel.x * player.yaw.sin() - rel.y * player.yaw.cos();
    dist < 80.0 || (dist < 300.0 && ahead > 0.3 * dist)
}

#[derive(Default)]
pub(crate) struct Spawner {
    /// Cars are only added and removed by hand (tests).
    pub manual: bool,
    /// Lanes near the player, with running totals of the cars they should hold.
    lanes: Vec<(LaneId, f64)>,
    target: f64,
    /// Where the player was, and the hour, when `lanes` was built.
    built: Option<(DVec3, f32)>,
    last_pos: Option<DVec3>,
}

impl TrafficSim {
    /// Changes how busy the roads are. Cars are added and removed to match
    /// only where the player cannot see them.
    pub fn set_level(&mut self, level: TrafficLevel) {
        self.cfg.level = level;
        self.spawn.built = None;
    }

    /// Removes cars that are too far or too many and adds cars where there are too few.
    pub(crate) fn maintain(&mut self, player: &PlayerObs, hour: f32) {
        if self.spawn.manual {
            return;
        }
        // On the first step, or after the player is moved far, fill the area at once.
        let fill = self
            .spawn
            .last_pos
            .is_none_or(|p| p.distance(player.pos) > 100.0);
        self.spawn.last_pos = Some(player.pos);
        let stale = self
            .spawn
            .built
            .is_none_or(|(p, h)| p.distance(player.pos) > 50.0 || (h - hour).abs() > 0.05);
        if stale {
            self.survey(player, hour);
        }
        self.cull(player);
        let target = self.spawn.target as usize;
        let mut tries = if fill { 4 * target } else { 3 };
        while self.vehicles.len() < target && tries > 0 {
            tries -= 1;
            self.try_spawn(player, fill);
        }
    }

    fn survey(&mut self, player: &PlayerObs, hour: f32) {
        let (g, sp) = (&self.net.g, &mut self.spawn);
        sp.lanes.clear();
        let mut total = 0.0;
        for (id, lane) in g.lanes.iter().enumerate() {
            let avoided = self.net.doomed[id] || self.net.pocket[id];
            if lane.kind != LaneKind::Drive || lane.path.len() < 2 || avoided {
                continue;
            }
            let mid = (lane.path[0] + lane.path[lane.path.len() - 1]) / 2.0;
            if flat_dist(mid, player.pos) > self.cfg.radius_m {
                continue;
            }
            let class = g.segments[lane.segment as usize].class;
            total += density(class, hour, self.cfg.level) * f64::from(lane.length) / 1000.0;
            sp.lanes.push((id as LaneId, total));
        }
        sp.target = total.min(self.cfg.max_vehicles as f64);
        sp.built = Some((player.pos, hour));
    }

    fn cull(&mut self, player: &PlayerObs) {
        let mut extra = self.vehicles.len() as f64 > self.spawn.target + 5.0;
        let mut i = 0;
        while i < self.vehicles.len() {
            let (p, d) = (self.vehicles[i].pos, &self.vehicles[i].d);
            let far = flat_dist(p, player.pos) > self.cfg.radius_m + 30.0;
            // A car at a dead end, or queued on its last lane, has nowhere to go.
            let stuck = match d.edge {
                Edge::Lane(l) => {
                    let end = self.net.g.lanes[l as usize].outgoing.is_empty();
                    end && (self.net.len(d.edge) - d.s < 30.0 || self.vehicles[i].speed < 0.5)
                }
                Edge::Conn(_) => false,
            };
            if (far || extra || stuck) && !visible(player, p) {
                extra = false;
                self.remove(i);
            } else {
                i += 1;
            }
        }
    }

    /// Tries one random spot, weighted by how many cars each lane should hold.
    fn try_spawn(&mut self, player: &PlayerObs, fill: bool) {
        let Some(&(_, total)) = self.spawn.lanes.last() else {
            return;
        };
        let r = self.rng.f64() * total;
        let k = self.spawn.lanes.partition_point(|&(_, c)| c < r);
        let lane = self.spawn.lanes[k.min(self.spawn.lanes.len() - 1)].0;
        let kind = match self.rng.u32(0..100) {
            0..35 => Kind::Sedan,
            35..50 => Kind::Hatchback,
            50..80 => Kind::Suv,
            80..92 => Kind::Pickup,
            _ => Kind::Van,
        };
        let length = f64::from(kind.size().0);
        let lane_len = self.net.len(Edge::Lane(lane));
        if lane_len < length + 25.0 {
            return;
        }
        let s = length + 15.0 + self.rng.f64() * (lane_len - length - 25.0);
        // Never inside the stretch where the lane merges with another.
        if s > lane_len - self.net.back[lane as usize] {
            return;
        }
        let p = self.net.at(Edge::Lane(lane), s).0;
        let dist = flat_dist(p, player.pos);
        let hidden = if fill {
            dist > 40.0
        } else {
            !visible(player, p)
        };
        if dist > self.cfg.radius_m || !hidden {
            return;
        }
        let mut room = lane_len - s;
        for v in &self.vehicles {
            if v.d.edge != Edge::Lane(lane) && v.d.from_lane != Some(lane) {
                continue;
            }
            if v.d.s > s {
                room = room.min(v.d.s - f64::from(v.length) - s);
            } else if s - length - v.d.s < S0 + 2.0 + v.speed * (1.0 + v.speed / 6.0) {
                return;
            }
        }
        if room < S0 + 3.0 {
            return;
        }
        let me = Personality::draw(&mut self.rng);
        let wanted = self.net.limit(Edge::Lane(lane), s) * me.speed;
        let speed = wanted.min((2.0 * B_COMF * (room - S0)).sqrt());
        self.add(lane, s, speed, kind, me);
    }
}
