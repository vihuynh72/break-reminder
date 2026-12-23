//! Tracks across the lanes: no car stands on them, and cars wait before them
//! while a train comes.

use crate::idm::{B_COMF, S0};
use crate::signals::{room_for, STAND};
use crate::sim::TrafficSim;
use crate::vehicle::Edge;
use pitstop_map::graph::{ConnId, LaneId};
use std::collections::HashMap;

/// A car that would have to brake harder than this for a train goes on, m/s².
const B_TRAIN: f64 = 4.5;

#[derive(Default)]
pub(crate) struct Tracks {
    /// Lanes with a track or a stop, so that the others cost no more than a
    /// look here.
    marked: Vec<bool>,
    /// Where tracks cross lanes with room to wait past them, from and to so
    /// far along them.
    across: HashMap<LaneId, Vec<[f64; 2]>>,
    /// Lanes that cars stop on now, and how far along them.
    stops: Vec<(LaneId, f64)>,
}

impl Tracks {
    pub fn new(lanes: usize) -> Self {
        Self {
            marked: vec![false; lanes],
            ..Self::default()
        }
    }

    /// The tracks across a lane, nearest its start first.
    pub fn over(&self, lane: LaneId) -> &[[f64; 2]] {
        match self.marked[lane as usize] {
            true => self.across.get(&lane).map_or(&[], |t| t),
            false => &[],
        }
    }

    /// Whether a car with its front at `s` and `length` meters long stands on
    /// a track across `lane`, or within `by` meters of one.
    pub fn under(&self, lane: LaneId, s: f64, length: f64, by: f64) -> bool {
        let on = |t: &[f64; 2]| s > t[0] - by && s - length < t[1] + by;
        self.over(lane).iter().any(on)
    }

    /// Whether cars stop now between `from` and `to` on `lane`.
    pub fn shut(&self, lane: LaneId, from: f64, to: f64) -> bool {
        self.marked[lane as usize] && self.stops_on(lane).any(|s| (from..=to).contains(&s))
    }

    fn stops_on(&self, lane: LaneId) -> impl Iterator<Item = f64> + '_ {
        let here = self.stops.iter().filter(move |s| s.0 == lane);
        here.map(|s| s.1)
    }
}

impl TrafficSim {
    /// Where tracks cross connections and lanes, from and to how far along
    /// these: no car ever stops with a part of it there, and none appears
    /// there. It waits before `from` until there is room for all of it past
    /// `to`; where the lane's end is too near for that, its line is at `from`.
    pub fn keep_clear(&mut self, conns: &[ConnId], lanes: &[(LaneId, [f32; 2])]) {
        for &c in conns {
            self.net.busy[c as usize] = true;
        }
        for &(lane, [from, to]) in lanes {
            let (from, to) = (f64::from(from), f64::from(to));
            let len = self.net.len(Edge::Lane(lane));
            if len - to < STAND + S0 {
                let back = &mut self.net.back[lane as usize];
                *back = back.max(len - from);
                for &c in &self.net.g.lanes[lane as usize].outgoing {
                    self.net.busy[c as usize] = true;
                }
                continue;
            }
            self.tracks.marked[lane as usize] = true;
            let across = self.tracks.across.entry(lane).or_default();
            across.push([from, to]);
            across.sort_by(|a, b| a[0].total_cmp(&b[0]));
        }
    }

    /// Cars stop on these lanes, so far along them, as before a red light,
    /// until the next call. One that is too near to stop goes on.
    pub fn stop_at(&mut self, stops: &[(LaneId, f32)]) {
        let tracks = &mut self.tracks;
        for (lane, _) in tracks.stops.drain(..) {
            tracks.marked[lane as usize] = tracks.across.contains_key(&lane);
        }
        for &(lane, s) in stops {
            tracks.marked[lane as usize] = true;
            tracks.stops.push((lane, f64::from(s)));
        }
    }

    /// How far car `i` may go for the tracks across `lane` and the stops on
    /// it. The lane starts `before` meters ahead of the car's front.
    pub(crate) fn track_ahead(&self, i: usize, lane: LaneId, before: f64) -> Option<f64> {
        if !self.tracks.marked[lane as usize] {
            return None;
        }
        let v = &self.vehicles[i];
        let full = |&&[from, to]: &&[f64; 2]| {
            let cars = self.range(Edge::Lane(lane)).iter().rev();
            let next = cars.filter(|e| e.car() != i).find(|e| e.s > from);
            next.is_some_and(|e| {
                // As far on as it will be once it has stopped.
                let car = self.car(e);
                let stops_in = car.speed * car.speed / (2.0 * B_COMF);
                e.s - f64::from(car.length) + stops_in - to < room_for(v.length)
            })
        };
        let brakes = v.speed * v.speed / (2.0 * B_TRAIN);
        let full = self.tracks.over(lane).iter().filter(full).map(|t| t[0]);
        full.chain(self.tracks.stops_on(lane))
            .map(|s| before + s)
            .filter(|&left| left > -0.3 && left + 0.3 >= brakes)
            .reduce(f64::min)
            .map(|left| left.max(0.0))
    }
}
