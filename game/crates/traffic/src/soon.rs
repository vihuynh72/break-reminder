//! Where the racers go next: the lanes their cars will be on in the coming
//! seconds, and the crossings they will rush, if they keep their road and their
//! speed. Drivers look for them along the road and by time, so they see
//! somebody very fast from far away.

use crate::net::{apart, flat};
use crate::sim::TrafficSim;
use crate::vehicle::Edge;
use crate::PlayerObs;
use pitstop_map::graph::{ConnId, LaneId, LaneKind, Turn};

/// How many seconds ahead that is.
const SOON: f64 = 8.0;
/// A racer's lane and the ones beside it have their middles this near its own,
/// m.
const BESIDE: f64 = 5.5;
/// In a junction, where no lane is, the next ones are looked for this much
/// further on at a time, m.
const STRIDE: f64 = 12.0;
/// Faster than any street allows, m/s: too fast to slow down for a car on a
/// crossing.
const RUSH: f64 = 22.0;

/// Something a racer will be on soon.
pub(crate) struct Soon<T> {
    pub on: T,
    /// How far ahead of the racer it starts, m.
    pub far: f64,
    /// How fast that one comes, m/s.
    pub speed: f64,
}

impl TrafficSim {
    /// Finds what the racers will be on soon.
    pub(crate) fn look_ahead(&mut self) {
        self.soon.clear();
        self.rush.clear();
        for k in 0..self.racers.len() {
            self.ahead_of(self.racers[k].car);
        }
    }

    fn ahead_of(&mut self, p: PlayerObs) {
        let net = &self.net;
        let speed = flat(p.vel).length();
        if speed < 1.0 {
            return;
        }
        let near = |ahead: f64| -> Vec<(LaneId, f64)> {
            let at = p.pos + p.vel * (ahead / speed);
            let on = |l: LaneId| {
                let s = net.project(Edge::Lane(l), at);
                let (q, dir) = net.at(Edge::Lane(l), s);
                let drive = net.g.lanes[l as usize].kind == LaneKind::Drive;
                let with = p.vel.dot(dir) > 0.7 * speed && apart(q, at) < BESIDE;
                (drive && with).then_some((l, ahead - s))
            };
            let lanes = net.g.lanes_near(flat(at) - BESIDE, flat(at) + BESIDE);
            lanes.into_iter().filter_map(on).collect()
        };
        let mut found = (0..4).map(|k| near(STRIDE * f64::from(k)));
        let mut todo = found.find(|l| !l.is_empty()).unwrap_or_default();
        while let Some((on, far)) = todo.pop() {
            self.soon.push(Soon { on, far, speed });
            let end = far + net.len(Edge::Lane(on));
            if end > speed * SOON {
                continue;
            }
            // So fast it goes straight on wherever it can.
            let ways = &net.g.lanes[on as usize].outgoing;
            let ahead = |c: &ConnId| net.g.connections[*c as usize].turn == Turn::Straight;
            let bend = !ways.iter().any(ahead);
            for &c in ways.iter().filter(|c| bend || ahead(c)) {
                if speed > RUSH {
                    let (on, far) = (c, end);
                    self.rush.push(Soon { on, far, speed });
                }
                todo.push((net.to(c), end + net.len(Edge::Conn(c))));
            }
        }
    }
}
