//! Tracks across the lanes, and trains on them.

use super::*;
use crate::vehicle::Edge;
use pitstop_map::fixtures::grid_city;
use std::collections::HashMap;

/// A car told to stop does, right there, and goes on when it may. One that
/// would have to brake too hard for it goes on at once.
#[test]
fn cars_stop_where_they_are_told_to() {
    let stop = |speed: f64, before: f64| {
        let mut sim = manual(chain_to_red(1, 400.0));
        place(&mut sim, 0, 200.0 - before, speed, calm(), None);
        sim.stop_at(&[(0, 200.0)]);
        run(&mut sim, 0.0, 15.0, &player_far(), |_, _| {});
        let at = car(&sim, 0).d.s;
        sim.stop_at(&[]);
        run(&mut sim, 15.0, 10.0, &player_far(), |_, _| {});
        (at, car(&sim, 0).d.s)
    };
    let (at, then) = stop(12.0, 40.0);
    assert!((197.0..=200.0).contains(&at) && then > 220.0, "{at:.1} m");
    let (at, _) = stop(12.0, 10.0);
    assert!(at > 250.0, "{at:.1} m");
}

/// Five minutes of the evening in a town with tracks across its streets, in
/// the middle of some and right before the crossing on others, and a train
/// every minute: no car stands on a track or appears on one, all are off it
/// ten seconds after the train is announced, and they get across between.
#[test]
fn no_car_stands_on_a_track() {
    let g = Arc::new(grid_city(6));
    let long = |l: &LaneId| {
        let l = &g.lanes[*l as usize];
        l.kind == LaneKind::Drive && l.length > 60.0 && !l.outgoing.is_empty()
    };
    let lanes = (0..g.lanes.len() as LaneId).filter(long).step_by(3);
    let tracks: Vec<(LaneId, [f32; 2])> = lanes
        .enumerate()
        .map(|(k, l)| {
            let from = match k % 3 {
                0 => 30.0,
                1 => g.lanes[l as usize].length - 26.0,
                _ => g.lanes[l as usize].length - 11.0,
            };
            (l, [from, from + 7.0])
        })
        .collect();
    assert!(tracks.len() > 30);
    let mut sim = TrafficSim::new(g.clone(), config(TrafficLevel::Real));
    sim.keep_clear(&[], &tracks);
    let stops: Vec<(LaneId, f32)> = tracks.iter().map(|&(l, [from, _])| (l, from)).collect();
    let (mut stood, mut over): (HashMap<u32, f64>, _) = (HashMap::new(), 0);
    let mut known = 0;
    for k in 0..300 * 60 {
        let t = f64::from(k) * DT;
        let train = t % 60.0 > 30.0;
        if k % 6 == 0 {
            sim.stop_at(if train { &stops } else { &[] });
        }
        sim.step(DT, t, HOUR, &player_at(0.0, 0.0));
        for v in sim.vehicles() {
            let Edge::Lane(l) = v.d.edge else { continue };
            let on = |&&(on, [from, to]): &&(LaneId, [f32; 2])| {
                let (from, to) = (f64::from(from), f64::from(to));
                on == l && v.d.s > from + 0.1 && v.d.s - f64::from(v.length) < to
            };
            if !tracks.iter().any(|track| on(&track)) {
                stood.remove(&v.id);
                continue;
            }
            over += 1;
            assert!(v.id < known || k == 0, "car {} came on a track", v.id);
            let since = *stood.entry(v.id).or_insert(t);
            assert!(
                t - since < 10.0,
                "car {} on lane {l} at {t:.0} s: {:?}",
                v.id,
                v.d
            );
            assert!(t % 60.0 < 40.0, "car {} before the train at {t:.0} s", v.id);
        }
        known = sim
            .vehicles()
            .iter()
            .map(|v| v.id + 1)
            .max()
            .unwrap_or(0)
            .max(known);
    }
    assert!(over > 1000, "{over}");
}
