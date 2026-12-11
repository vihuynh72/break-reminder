//! Lane changes: a driver moves to the next lane over when that lets it go
//! faster, the gaps there are safe, and the car it pulls in front of need not
//! brake hard. Polite drivers weigh that car's braking more.

use crate::idm::{self, S0};
use crate::net::{flat_dist, pick_next};
use crate::sim::TrafficSim;
use crate::vehicle::Edge;
use crate::PlayerObs;
use glam::DVec3;
use pitstop_map::graph::{LaneId, LaneKind};

/// The hardest a lane change may make the new follower brake, m/s².
const B_SAFE: f64 = 3.0;
/// How much more acceleration the next lane must offer, m/s².
const GAIN: f64 = 0.3;
/// Drivers lean toward the right lane by this much, m/s².
const KEEP_RIGHT: f64 = 0.1;

impl TrafficSim {
    /// The drive lanes beside `lane` going the same way: left, then right.
    fn beside(&self, lane: LaneId) -> [Option<LaneId>; 2] {
        let g = &self.net.g;
        let l = &g.lanes[lane as usize];
        let seg = &g.segments[l.segment as usize];
        let lanes = if l.forward {
            &seg.lanes_fwd
        } else {
            &seg.lanes_back
        };
        let k = lanes.iter().position(|&x| x == lane).unwrap_or(0);
        let drive = |x: Option<&LaneId>| {
            x.copied()
                .filter(|&x| g.lanes[x as usize].kind == LaneKind::Drive)
        };
        [
            drive(k.checked_sub(1).and_then(|k| lanes.get(k))),
            drive(lanes.get(k + 1)),
        ]
    }

    /// Moves car `i` to the next lane over when that pays, given its
    /// acceleration behind the car ahead in its own lane. Returns its
    /// acceleration and room in the new lane.
    pub(crate) fn change_lane(
        &mut self,
        i: usize,
        follow_acc: f64,
        p: &PlayerObs,
    ) -> Option<(f64, f64)> {
        let v = &self.vehicles[i];
        let Edge::Lane(lane) = v.d.edge else {
            return None;
        };
        let (speed, s, len, me) = (v.speed, v.d.s, f64::from(v.length), v.d.me);
        let lane_len = self.net.len(v.d.edge);
        let settled = v.d.offset.length() < 0.3 && v.d.held.is_empty() && v.d.bumped.is_none();
        if !settled || speed < 5.0 || lane_len - s < 50.0 || s < len + 10.0 {
            return None;
        }
        // The car behind must have room while this one still straddles the lanes.
        let k = self.slot[i];
        let behind = self.index.get(k + 1).filter(|e| e.key == self.index[k].key);
        if behind.is_some_and(|e| s - len - e.s < 5.0) {
            return None;
        }
        let v0 = self.desired(v);
        let mut best: Option<(f64, LaneId, f64, f64, f64)> = None;
        for (side, target) in self.beside(lane).into_iter().enumerate() {
            let Some(target) = target else { continue };
            let s_t = s * self.net.len(Edge::Lane(target)) / lane_len;
            let cars = self.range(Edge::Lane(target));
            let n = cars.partition_point(|e| e.s > s_t);
            let (mut gap, mut v_lead) = (f64::INFINITY, 0.0);
            if let Some(e) = n.checked_sub(1).map(|n| &cars[n]) {
                gap = e.s - f64::from(self.car(e).length) - s_t;
                v_lead = self.car(e).speed;
            }
            let mut braked = 0.0;
            if let Some(e) = cars.get(n) {
                let f = self.car(e);
                let back = s_t - len - e.s;
                braked = idm::accel(f.speed, self.desired(f), f.d.me.time_gap, back, speed);
                if back < S0 + 1.0 {
                    continue;
                }
            }
            let near_player = flat_dist(self.net.at(Edge::Lane(target), s_t).0, p.pos) < 12.0;
            if gap < S0 + 1.0 || braked < -B_SAFE || near_player {
                continue;
            }
            let acc = idm::accel(speed, v0, me.time_gap, gap, v_lead);
            let lean = if side == 1 { KEEP_RIGHT } else { -KEEP_RIGHT };
            let gain = acc - follow_acc - me.politeness * (-braked).max(0.0) + lean;
            if gain > GAIN && best.is_none_or(|b| gain > b.0) {
                best = Some((gain, target, s_t, acc, gap));
            }
        }
        let (_, target, s_t, acc, gap) = best?;
        let Self {
            vehicles, net, rng, ..
        } = self;
        let v = &mut vehicles[i];
        let was = v.pos;
        let d = &mut v.d;
        d.edge = Edge::Lane(target);
        d.s = s_t;
        d.trail = [None; 4];
        d.from_lane = Some(lane);
        d.stopped_at = None;
        d.route.clear();
        d.route.extend(pick_next(net, rng, target));
        d.offset = DVec3::ZERO;
        net.pose(v);
        // Start where the car was and ease over.
        v.d.offset = was - v.pos;
        v.pos = was;
        Some((acc, gap))
    }
}
