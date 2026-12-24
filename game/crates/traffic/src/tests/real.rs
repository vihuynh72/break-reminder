//! Ten minutes of traffic on the baked downtown road graph, as a report.
//! Not run in CI, since it needs the pack:
//!
//! `PITSTOP_ROADS=<osm/roads.bin> cargo test --release -p pitstop-traffic downtown -- --ignored --nocapture`

use super::*;
use crate::net::{flat, yaw_of};
use crate::signals::{pt_seg, Way};
use crate::vehicle::{Cause, Edge};
use pitstop_map::pack::{write_manifest, Manifest, Pack, PACK_VERSION};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The downtown road graph, or `None` when it has not been baked here.
pub(super) fn downtown() -> Option<Arc<RoadGraph>> {
    let roads = std::env::var("PITSTOP_ROADS")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../data/packs/downtown/osm/roads.bin")
        });
    let Ok(roads) = roads.canonicalize() else {
        eprintln!("no road graph at {}", roads.display());
        return None;
    };
    let pack = roads.parent()?.parent()?;
    if let Ok(pack) = Pack::open(pack) {
        return Some(filed(&pack));
    }
    // A pack without a manifest yet: open it through a scratch one that links to it.
    let dir = std::env::temp_dir().join(format!("pitstop-traffic-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("osm")).ok()?;
    let link = dir.join("osm/roads.bin");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(&roads, &link).ok()?;
    let manifest = Manifest {
        version: PACK_VERSION,
        area: "downtown".into(),
    };
    write_manifest(&dir, &manifest).ok()?;
    Pack::open(&dir).ok().map(|p| filed(&p))
}

/// Its roads as the game has them, filed by where they lie.
fn filed(pack: &Pack) -> Arc<RoadGraph> {
    Arc::new((*pack.graph()).clone().file())
}

/// The player parked at the curb of an arterial about `far` meters from the origin.
fn parked_on_arterial(g: &RoadGraph, far: f64) -> PlayerObs {
    let curb = g.lanes.iter().find(|l| {
        let mid = l.path[l.path.len() / 2];
        let class = g.segments[l.segment as usize].class;
        let near = (mid.x.hypot(mid.z) - far).abs() < 100.0;
        class == RoadClass::Arterial && l.kind == LaneKind::Parking && l.length > 30.0 && near
    });
    let lane = curb.expect("an arterial with a parking lane");
    let (a, b) = (lane.path[0], lane.path[lane.path.len() - 1]);
    PlayerObs {
        yaw: yaw_of(b - a),
        ..player_at((a.x + b.x) / 2.0, (a.z + b.z) / 2.0)
    }
}

/// Why car `i`, at the head of a queue, waits at the line before `c`.
fn why(sim: &TrafficSim, i: usize, c: ConnId, t: f64) -> String {
    let v = &sim.vehicles[i];
    let control = sim.net.g.nodes[sim.net.g.connections[c as usize].node as usize].control;
    let k = v.d.route.iter().position(|&x| x == c).unwrap_or(0);
    let busy = sim.net.busy[c as usize];
    if !sim.allowed(i, c, v.d.room, t) {
        return match control {
            Control::Signal(_) => "a red light",
            Control::Closure => "a closure",
            _ => "its stop",
        }
        .into();
    }
    if busy && !sim.clear_beyond(i, c, k, v.d.room, t, &mut |_, _| {}) {
        return "room beyond the intersection".into();
    }
    match sim.free(i, c, t) {
        Way::Crossed => "crossing traffic",
        Way::Yield => "a gap in traffic with right of way",
        Way::Free => "nothing (it is about to go)",
    }
    .into()
}

/// Where the queue car `i` waits in comes from, and why it waits there.
pub(super) fn root(sim: &TrafficSim, i: usize, t: f64) -> (String, String) {
    let cars = sim.vehicles();
    let by_id: HashMap<u32, usize> = cars.iter().enumerate().map(|(k, v)| (v.id, k)).collect();
    let mut seen = vec![i];
    let mut at = i;
    loop {
        match cars[at].d.cause {
            Cause::Car(id) => match by_id.get(&id) {
                Some(&next) if seen.contains(&next) => {
                    let p = cars[next].pos;
                    return (
                        format!("ring of cars at ({:.0}, {:.0})", p.x, p.z),
                        "each other".into(),
                    );
                }
                Some(&next) => {
                    seen.push(next);
                    at = next;
                }
                None => return ("a car just removed".into(), "-".into()),
            },
            Cause::Line(c) => {
                let node = sim.net.g.connections[c as usize].node;
                let p = sim.net.g.nodes[node as usize].pos;
                let spot = format!("node {node} at ({:.0}, {:.0})", p.x, p.z);
                return (spot, why(sim, at, c, t));
            }
            Cause::End => return ("a dead end".into(), "out of sight".into()),
            Cause::Player => return ("the player's car".into(), "it to move".into()),
            Cause::Nothing => return ("a queue now moving off".into(), "-".into()),
        }
    }
}

/// Runs ten minutes at level Real from `hour`, prints what happened and
/// returns how often cars overlapped.
fn report(g: &Arc<RoadGraph>, player: &PlayerObs, label: &str, hour: f32) -> usize {
    // `PITSTOP_SEED` draws other traffic, to tell a change from chance.
    let seed = std::env::var("PITSTOP_SEED").map_or(1, |s| s.parse().unwrap());
    let cfg = TrafficConfig {
        seed,
        ..config(TrafficLevel::Real)
    };
    let mut sim = TrafficSim::new(g.clone(), cfg);
    // `PITSTOP_PLAN` keeps the lights to their plan.
    sim.lights.fixed = std::env::var("PITSTOP_PLAN").is_ok();
    let (mut overlaps, mut stopped, mut seen, mut took) = (0, 0, 0, Duration::ZERO);
    let mut long = 0;
    let mut since: HashMap<u32, f64> = HashMap::new();
    // Per spot: the cars that waited there over 120 s, the longest wait, and why.
    let mut spots: BTreeMap<String, (HashSet<u32>, f64, String)> = BTreeMap::new();
    let steps = 600 * 60;
    for k in 0..steps {
        let t = f64::from(k) * DT;
        let start = Instant::now();
        sim.step(DT, t, hour, player);
        took += start.elapsed();
        let cars = sim.vehicles();
        if k % 30 == 0 {
            if let Some((a, b)) = overlapping(cars) {
                overlaps += 1;
                if std::env::var("SHOW").is_ok() {
                    for v in cars.iter().filter(|v| v.id == a || v.id == b) {
                        println!("   t={t:.1} car {} {:?} s={:.2} len={} v={:.2} pos=({:.2},{:.2}) yaw={:.2} held={:?} trail={:?} route={:?} from={:?} off={:.2} bumped={}", v.id, v.d.edge, v.d.s, v.length, v.speed, v.pos.x, v.pos.z, v.yaw, v.d.held.iter().map(|h| h.conn).collect::<Vec<_>>(), v.d.trail, v.d.route.iter().take(3).collect::<Vec<_>>(), v.d.from_lane, v.d.offset.length(), v.d.bumped.is_some());
                        if let Edge::Conn(c) = v.d.edge {
                            let cc = &sim.net.g.connections[c as usize];
                            println!("     conn {c}: from {} to {} node {} {:?} len {:.1} conflicts {:?} siblings {:?} inner {}", cc.from, cc.to, cc.node, cc.turn, cc.length, sim.net.conflicts[c as usize], sim.net.siblings[c as usize], sim.net.inner[c as usize]);
                        }
                        if let Edge::Lane(l) = v.d.edge {
                            println!(
                                "     lane {l} len {:.1} into {:?} node_end {}",
                                sim.net.len(v.d.edge),
                                sim.net.into[l as usize],
                                {
                                    let ln = &sim.net.g.lanes[l as usize];
                                    let sg = &sim.net.g.segments[ln.segment as usize];
                                    if ln.forward {
                                        sg.to
                                    } else {
                                        sg.from
                                    }
                                }
                            );
                        }
                    }
                }
            }
            stopped += cars.iter().filter(|v| v.speed < 0.1).count();
            seen += cars.len();
            long += cars
                .iter()
                .filter(|v| since.get(&v.id).is_some_and(|&s| t - s > 60.0))
                .count();
        }
        for v in cars {
            if v.speed > 0.1 {
                since.insert(v.id, t);
            }
        }
        if k % 60 != 0 {
            continue;
        }
        for (i, v) in cars.iter().enumerate() {
            let waited = t - *since.entry(v.id).or_insert(t);
            if waited > 120.0 {
                let (spot, reason) = root(&sim, i, t);
                let entry = spots.entry(spot).or_default();
                entry.0.insert(v.id);
                (entry.1, entry.2) = (entry.1.max(waited), reason);
            }
        }
    }
    let samples = f64::from(steps / 30);
    println!(
        "{label}: {} cars now, {:.0} on average, {overlaps} overlaps, {:.0}% stopped, {:.0}% waiting over 60 s, {:?} per step",
        sim.vehicles().len(),
        seen as f64 / samples,
        100.0 * stopped as f64 / seen.max(1) as f64,
        100.0 * long as f64 / seen.max(1) as f64,
        took / steps,
    );
    let mut worst: Vec<_> = spots.into_iter().collect();
    worst.sort_by_key(|(_, (cars, _, _))| std::cmp::Reverse(cars.len()));
    for (spot, (cars, longest, reason)) in worst.iter().take(12) {
        let n = cars.len();
        println!("  {spot}: {n} cars waited over 120 s, longest {longest:.0} s, for {reason}");
    }
    overlaps
}

/// Both reports from `hour`: the player at the origin and out on an arterial.
fn downtown_at(hour: f32) {
    let Some(g) = downtown() else { return };
    let overlaps = report(&g, &player_at(0.0, 0.0), "parked at the origin", hour)
        + report(
            &g,
            &parked_on_arterial(&g, 1500.0),
            "parked on an arterial 1.5 km out",
            hour,
        );
    assert_eq!(overlaps, 0, "cars overlapped");
}

#[test]
#[ignore]
fn downtown_ten_minutes() {
    downtown_at(HOUR);
}

/// The same at 14:00, in the afternoon lull.
#[test]
#[ignore]
fn downtown_afternoon() {
    downtown_at(14.0);
}

/// Ramps that end at one light, for ten minutes of evening traffic each, seen
/// by a player parked beside them: how long cars stand on them, and for whom.
#[test]
#[ignore]
fn ramps_at_one_light() {
    let Some(g) = downtown() else { return };
    let mut slow = 0;
    for (ways, x, z) in [
        ([8_924_062, 393_896_052], 1130.0, 879.0),
        ([393_896_051, 26_378_951], 1206.0, 938.0),
    ] {
        // Off the lanes and off the ways through the junctions between them.
        let clear = |p: DVec2| {
            let lanes = g.lanes.iter().map(|l| &l.path);
            let mut paths = lanes.chain(g.connections.iter().map(|c| &c.path));
            paths.all(|path| {
                let mut parts = path.windows(2);
                parts.all(|w| pt_seg(p, flat(w[0]), flat(w[1])) > 8.0)
            })
        };
        let around = (1..40).flat_map(|r| (0..16).map(move |k| (f64::from(r), f64::from(k))));
        let spot = around
            .map(|(r, k)| DVec2::new(x, z) + DVec2::from_angle(k * 0.3927) * r * 5.0)
            .find(|&p| clear(p))
            .unwrap();
        let mut player = player_at(spot.x, spot.y);
        player.pos.y = 30.0;
        let (mut waits, mut most) = (Vec::new(), 0);
        let mut why: BTreeMap<String, u32> = BTreeMap::new();
        for seed in 1..=3 {
            let cfg = TrafficConfig {
                // As the game sets it.
                radius_m: 400.0,
                max_vehicles: 250,
                seed,
                ..config(TrafficLevel::Real)
            };
            let mut sim = TrafficSim::new(g.clone(), cfg);
            let mut stood: HashMap<u32, f64> = HashMap::new();
            for k in 0..600 * 60 {
                let t = f64::from(k) * DT;
                sim.step(DT, t, 17.0, &player);
                if k % 15 != 0 {
                    continue;
                }
                let cars = sim.vehicles();
                let mut stopped = 0;
                for (i, v) in cars.iter().enumerate() {
                    let Edge::Lane(l) = v.d.edge else { continue };
                    let way = g.segments[g.lanes[l as usize].segment as usize].way_id;
                    if !ways.contains(&way) {
                        continue;
                    }
                    let waited = stood.entry(v.id).or_default();
                    if v.speed < 0.3 {
                        *waited += 0.25;
                        stopped += 1;
                        let (spot, what) = root(&sim, i, t);
                        *why.entry(format!("{what} at {spot}")).or_default() += 1;
                    }
                }
                most = most.max(stopped);
            }
            waits.extend(stood.into_values());
        }
        waits.sort_by(f64::total_cmp);
        let at = |q: f64| waits[((waits.len() - 1) as f64 * q) as usize];
        println!(
            "ways {ways:?}: {} cars, at most {most} stopped at once, waits {:.0} s in the middle, {:.0} s for one in ten, {:.0} s at worst",
            waits.len(), at(0.5), at(0.9), at(1.0),
        );
        let mut why: Vec<_> = why.into_iter().collect();
        why.sort_by_key(|x| std::cmp::Reverse(x.1));
        for (what, n) in why.iter().take(6) {
            println!("    {:.1} car-minutes for {what}", f64::from(*n) / 240.0);
        }
        slow += usize::from(at(0.9) > 160.0);
    }
    assert_eq!(
        slow, 0,
        "ramps where one in ten waits two turns of the light"
    );
}
