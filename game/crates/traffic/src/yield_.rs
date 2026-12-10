//! Who goes first: arrival order at all-way stops, and gaps in priority
//! traffic everywhere else.

use crate::sim::TrafficSim;
use crate::vehicle::Edge;
use pitstop_map::graph::{ConnId, Control, Light};

/// Cars further than this from their line are not about to cross it.
const NEAR: f64 = 80.0;

impl TrafficSim {
    /// Whether other drivers' right of way lets car `i` take connection `c` now.
    pub(crate) fn may_go(&self, i: usize, c: ConnId, t: f64) -> bool {
        let conn = &self.net.g.connections[c as usize];
        let control = self.net.g.nodes[conn.node as usize].control;
        if control == Control::AllWayStop {
            return self.first_to_stop(i, c);
        }
        let accept = self.vehicles[i].d.me.gap_accept;
        conn.yields_to
            .iter()
            .all(|&p| self.gap_in(p, control, t, accept))
    }

    /// At an all-way stop, a car that stopped earlier and is free to go goes
    /// first when its path crosses this one.
    fn first_to_stop(&self, i: usize, c: ConnId) -> bool {
        let me = &self.vehicles[i];
        let Some(mine) = me.d.stopped_at else {
            return false;
        };
        let node = self.net.g.connections[c as usize].node;
        self.net.node_in[node as usize].iter().all(|&lane| {
            let Some(e) = self.range(Edge::Lane(lane)).first() else {
                return true;
            };
            let other = self.car(e);
            let (Some(theirs), Some(k)) = (other.d.stopped_at, other.d.next) else {
                return true;
            };
            let earlier = (theirs, other.id) < (mine, me.id);
            !earlier
                || !self.net.conflicts[c as usize].contains(&k)
                || self.jammed(e.idx as usize, k)
        })
    }

    /// Whether the lane after `c` is full of stopped cars, so car `i` cannot
    /// take `c` any time soon.
    fn jammed(&self, i: usize, c: ConnId) -> bool {
        let to = Edge::Lane(self.net.g.connections[c as usize].to);
        let moving = self
            .range(to)
            .last()
            .is_some_and(|e| self.car(e).speed > 1.0);
        !self.exit_clear(i, c) && !moving
    }

    /// Whether no car will come through priority connection `p` within
    /// `accept` seconds.
    fn gap_in(&self, p: ConnId, control: Control, t: f64, accept: f64) -> bool {
        if self.holders[p as usize] > 0 {
            return false;
        }
        let from = Edge::Lane(self.net.g.connections[p as usize].from);
        let len = self.net.len(from);
        let signal = match control {
            Control::Signal(id) => Some(&self.net.g.signals[id as usize]),
            _ => None,
        };
        self.range(from)
            .iter()
            .take_while(|e| len - e.s < NEAR)
            .all(|e| {
                let other = self.car(e);
                let eta = (len - e.s) / other.speed.max(2.0);
                let red = signal.is_some_and(|s| s.light(p, t + eta) == Light::Red);
                other.d.next != Some(p) || red || eta > accept
            })
    }
}
