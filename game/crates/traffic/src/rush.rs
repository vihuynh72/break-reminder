//! The evening rush: stretches of the big freeways where the traffic is dense
//! and slow and stops nearly in waves that run back against it, with free road
//! between them.

use crate::net::flat;
use pitstop_map::graph::{path_length, LaneId, RoadClass, RoadGraph, SegId};
use std::collections::BTreeMap;

/// The freeways that have them.
const ROUTES: [&str; 4] = ["US 101", "I 280", "I 880", "CA 87"];
/// How long one is, m, so that a player is through in little over a minute.
const LONG: f64 = 900.0;
/// How far apart they are at least, m: for those who drive home from work,
/// south and east, and for the others.
const HOME: f64 = 4000.0;
const AWAY: f64 = 10_000.0;
/// The speeds at a wave's crest and in its trough, m/s, how much narrower the
/// trough is, how long a wave is, m, and how fast it runs back, m/s.
const CREST: f64 = 20.0;
const TROUGH: f64 = 5.0;
const NARROW: i32 = 4;
const WAVE: f64 = 600.0;
const BACK: f64 = 4.5;
/// How hard drivers slow for the end of the queue, m/s².
const EASE: f64 = 1.5;
/// How many times as many cars there are in one.
pub(crate) const PACKED: f64 = 1.5;

pub(crate) struct Rush {
    /// How far the start of each lane is from the head of the next slow
    /// stretch, m.
    head: Vec<f64>,
}

/// How much of a rush there is at `hour`, from 0 to 1.
pub(crate) fn busy(hour: f32) -> f64 {
    let h = f64::from(hour);
    (h - 15.5).min(19.5 - h).clamp(0.0, 1.0)
}

impl Rush {
    /// `ends` says of each lane how far from its end it is gone: slow stretches
    /// lead up to where one is.
    pub fn new(g: &RoadGraph, barred: &[bool], ends: &[f64]) -> Self {
        let routes = |s: SegId| {
            let s = &g.segments[s as usize];
            let own = s.route.split(';').map(str::trim);
            let own = own.filter(|r| s.class == RoadClass::Motorway && ROUTES.contains(r));
            own.collect::<Vec<_>>()
        };
        let seg = |l: LaneId| g.lanes[l as usize].segment;
        let mut next: BTreeMap<SegId, Vec<SegId>> = (0..g.segments.len() as SegId)
            .filter(|&s| !routes(s).is_empty())
            .map(|s| (s, Vec::new()))
            .collect();
        let mut starts: Vec<SegId> = next.keys().copied().collect();
        for (c, _) in g
            .connections
            .iter()
            .zip(barred)
            .filter(|(_, barred)| !**barred)
        {
            let (a, b) = (seg(c.from), seg(c.to));
            if a != b && routes(a).iter().any(|r| routes(b).contains(r)) {
                next.get_mut(&a).unwrap().push(b);
                starts.retain(|&s| s != b);
            }
        }
        let mut head = vec![f64::INFINITY; g.lanes.len()];
        for start in starts {
            // The freeway from here on, with how far along each piece ends.
            let mut run: Vec<(SegId, f64)> = Vec::new();
            let (mut at, mut far) = (Some(start), 0.0);
            while let Some(s) = at {
                far += f64::from(path_length(&g.segments[s as usize].centerline));
                run.push((s, far));
                let ways = next[&s].iter().copied();
                at = ways.filter(|n| run.iter().all(|r| r.0 != *n)).next();
            }
            let (mut last, mut k) = (0.0, 0);
            for i in 0..run.len() {
                let (s, end) = run[i];
                let s = &g.segments[s as usize];
                let (a, b) = (s.centerline[0], s.centerline[s.centerline.len() - 1]);
                let apart = if flat(b - a).element_sum() > 0.0 {
                    HOME
                } else {
                    AWAY
                };
                let narrows = s.lanes_fwd.iter().any(|&l| ends[l as usize] == 0.0);
                if end - last < apart || !narrows && end - last < 1.5 * apart {
                    continue;
                }
                last = end;
                for &(s, till) in &run[k..=i] {
                    for &l in &g.segments[s as usize].lanes_fwd {
                        let long = f64::from(g.lanes[l as usize].length);
                        head[l as usize] = head[l as usize].min(end - till + long);
                    }
                }
                k = i + 1;
            }
        }
        Self { head }
    }

    /// Whether the traffic is slow `s` meters along `lane`.
    pub fn slow(&self, lane: LaneId, s: f64, busy: f64) -> bool {
        self.head[lane as usize] - s < LONG * busy
    }

    /// How fast the traffic goes there at time `t`, or before it, where drivers
    /// slow for it.
    pub fn pace(&self, lane: LaneId, s: f64, t: f64, busy: f64) -> f64 {
        let (left, long) = (self.head[lane as usize] - s, LONG * busy);
        if busy <= 0.0 || left > long + 300.0 {
            return f64::INFINITY;
        }
        let wave = std::f64::consts::TAU * (left.min(long) - BACK * t) / WAVE;
        let v = CREST - (CREST - TROUGH) * ((1.0 + wave.sin()) / 2.0).powi(NARROW);
        (v * v + 2.0 * EASE * (left - long).max(0.0)).sqrt()
    }
}
