//! Stop lines: signals, stop signs and closures, and the reservations that
//! keep cars on paths that touch out of an intersection at the same time.

use crate::idm::S0;
use crate::net::{curvature, flat};
use crate::sim::TrafficSim;
use crate::vehicle::Edge;
use glam::{DVec2, DVec3};
use pitstop_map::graph::{ConnId, Connection, Control, LaneId, Light, RoadGraph};

/// The widest car's width plus a margin: paths closer than this conflict.
const WIDTHS: f64 = 2.3;
/// The longest car plus a margin.
const LONGEST: f64 = 6.0;

/// Connections from the same lane as one connection, each with how far along
/// it a car's rear must be before it is clear of that one.
pub(crate) type Siblings = Vec<(ConnId, f64)>;

/// For each connection, the connections at its node whose cars could touch
/// its cars, and the connections from the same lane with how far along them a
/// car's rear must be before it is clear of this one.
pub(crate) fn conflicts(g: &RoadGraph) -> (Vec<Vec<ConnId>>, Vec<Siblings>) {
    // A car leaving a connection still covers the start of the next lane.
    let shape = |c: &Connection| {
        let mut pts: Vec<DVec2> = c.path.iter().map(|&p| flat(p)).collect();
        let mut left = LONGEST;
        for w in g.lanes[c.to as usize].path.windows(2) {
            let seg = w[0].distance(w[1]);
            if seg >= left {
                pts.push(flat(w[0].lerp(w[1], left / seg)));
                break;
            }
            pts.push(flat(w[1]));
            left -= seg;
        }
        pts
    };
    let shapes: Vec<Vec<DVec2>> = g.connections.iter().map(shape).collect();
    // How far the middle of a car's box sits inside a curve.
    let sag: Vec<f64> = g
        .connections
        .iter()
        .map(|c| LONGEST * LONGEST * curvature(&c.path) / 8.0)
        .collect();
    let mut at_node = vec![Vec::new(); g.nodes.len()];
    for (c, conn) in g.connections.iter().enumerate() {
        at_node[conn.node as usize].push(c);
    }
    let n = g.connections.len();
    let (mut conflicts, mut siblings) = (vec![Vec::new(); n], vec![Vec::new(); n]);
    for conns in &at_node {
        for &a in conns {
            for &b in conns {
                let clear = WIDTHS + sag[a] + sag[b];
                if a == b {
                    continue;
                } else if g.connections[a].from == g.connections[b].from {
                    let shared = shared(&g.connections[a].path, &shapes[b], clear);
                    siblings[b].push((a as ConnId, shared));
                } else if poly_dist(&shapes[a], &shapes[b]) < clear {
                    conflicts[a].push(b as ConnId);
                }
            }
        }
    }
    (conflicts, siblings)
}

/// How far along `path` a car's rear must be before it is clear of `other`.
fn shared(path: &[DVec3], other: &[DVec2], clear: f64) -> f64 {
    let (mut s, mut last) = (0.0, 0.0);
    for w in path.windows(2) {
        let seg = w[0].distance(w[1]);
        let n = (seg / 0.5).ceil().max(1.0);
        for k in 0..=n as u32 {
            let f = f64::from(k) / n;
            let p = flat(w[0].lerp(w[1], f));
            if other.windows(2).any(|o| pt_seg(p, o[0], o[1]) < clear) {
                last = s + seg * f;
            }
        }
        s += seg;
    }
    last + 0.5
}

fn pt_seg(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

fn seg_dist(a0: DVec2, a1: DVec2, b0: DVec2, b1: DVec2) -> f64 {
    let (da, db) = (a1 - a0, b1 - b0);
    let crosses = da.perp_dot(b0 - a0) * da.perp_dot(b1 - a0) < 0.0
        && db.perp_dot(a0 - b0) * db.perp_dot(a1 - b0) < 0.0;
    if crosses {
        return 0.0;
    }
    pt_seg(a0, b0, b1)
        .min(pt_seg(a1, b0, b1))
        .min(pt_seg(b0, a0, a1))
        .min(pt_seg(b1, a0, a1))
}

fn poly_dist(a: &[DVec2], b: &[DVec2]) -> f64 {
    a.windows(2)
        .flat_map(|x| b.windows(2).map(move |y| seg_dist(x[0], x[1], y[0], y[1])))
        .fold(f64::INFINITY, f64::min)
}

impl TrafficSim {
    /// Whether car `i` may go on past the end of its lane. A car at the front
    /// of its lane and close enough to commit reserves its connection, which
    /// holds cars on conflicting paths at their lines.
    pub(crate) fn gate(&mut self, i: usize, t: f64) -> bool {
        let v = &self.vehicles[i];
        let (Edge::Lane(lane), Some(c)) = (v.d.edge, v.d.next()) else {
            return false;
        };
        let (speed, held) = (v.speed, v.d.held == Some(c));
        let to_end = self.net.len(Edge::Lane(lane)) - v.d.s;
        let g = &self.net.g;
        let control = match g.nodes[g.connections[c as usize].node as usize].control {
            Control::Signal(id) => {
                let signal = &g.signals[id as usize];
                match signal.light(c, t) {
                    Light::Green => true,
                    // Go on yellow only when stopping would be too hard and
                    // the light is still yellow at the line.
                    Light::Yellow => {
                        let eta = to_end / speed.max(1.0);
                        to_end - 1.0 < speed * speed / 7.0 && signal.light(c, t + eta) != Light::Red
                    }
                    Light::Red => false,
                }
            }
            Control::Stop | Control::AllWayStop => v.d.stopped_at.is_some(),
            Control::Yield | Control::None => true,
            Control::Closure => false,
        };
        let open = control
            && self.exit_clear(i, c)
            && (held
                || (self.net.conflicts[c as usize]
                    .iter()
                    .all(|&k| self.holders[k as usize] == 0)
                    && self.may_go(i, c, t)));
        if !open {
            if held {
                self.unreserve(i);
            }
            return false;
        }
        if held || to_end > speed * speed / 5.0 + 4.0 {
            return true;
        }
        // Close to the line, the first car in the lane goes only with the
        // connection reserved, and only once clear of the last intersection.
        let k = self.slot[i];
        if k > 0 && self.index[k - 1].key == self.index[k].key {
            return true;
        }
        if self.vehicles[i].d.held.is_some() {
            return false;
        }
        self.reserve(i, c);
        true
    }

    /// Whether the lane after `c` has room for car `i`, so it never stops
    /// inside the intersection.
    pub(crate) fn exit_clear(&self, i: usize, c: ConnId) -> bool {
        let v = &self.vehicles[i];
        let to = self.net.g.connections[c as usize].to;
        let len = self.net.len(Edge::Lane(to));
        let tail = match self.range(Edge::Lane(to)).last() {
            Some(e) => e.s - f64::from(self.car(e).length),
            None => len,
        };
        let need = f64::from(v.length) + S0;
        let mine = if v.d.held == Some(c) { need } else { 0.0 };
        tail - (self.committed[to as usize] - mine) >= need.min(len)
    }

    fn reserve(&mut self, i: usize, c: ConnId) {
        let v = &mut self.vehicles[i];
        v.d.held = Some(c);
        self.holders[c as usize] += 1;
        let to = self.net.g.connections[c as usize].to;
        self.committed[to as usize] += f64::from(v.length) + S0;
        self.touched.push(to);
    }

    /// Gives up the reservation of a car still before its line.
    fn unreserve(&mut self, i: usize) {
        let v = &mut self.vehicles[i];
        if let Some(c) = v.d.held.take() {
            self.holders[c as usize] -= 1;
            let to: LaneId = self.net.g.connections[c as usize].to;
            self.committed[to as usize] -= f64::from(v.length) + S0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::fixtures::grid_city;
    use pitstop_map::graph::Turn;

    #[test]
    fn crossing_paths_conflict_and_parallel_ones_do_not() {
        let g = grid_city(2);
        let (conflicts, _) = conflicts(&g);
        let center = 4;
        let conns: Vec<usize> = (0..g.connections.len())
            .filter(|&c| g.connections[c].node == center)
            .collect();
        for &a in &conns {
            for &b in &conns {
                let (ca, cb) = (&g.connections[a], &g.connections[b]);
                let dir = |c: &Connection| flat(c.path[c.path.len() - 1] - c.path[0]).normalize();
                let straight = ca.turn == Turn::Straight && cb.turn == Turn::Straight;
                if straight && dir(ca).dot(dir(cb)) < -0.9 {
                    assert!(!conflicts[a].contains(&(b as ConnId)));
                }
                if ca.to == cb.to && ca.from != cb.from {
                    assert!(conflicts[a].contains(&(b as ConnId)));
                }
            }
            for &k in &conflicts[a] {
                assert!(conflicts[k as usize].contains(&(a as ConnId)));
            }
        }
    }
}
