//! When each signal shows green: one cycle for each area of signals linked
//! along streets, splits by Webster's rule above each phase's least green,
//! and offsets that send a car at the speed limit through a run of greens.
//!
//! Open data has no counts or timing sheets, so flows are assumed by road
//! class. Clearance follows the ITE kinematic formulas, crosswalk times the
//! MUTCD walking speed.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap};

use glam::DVec2;
use pitstop_map::graph::{
    ConnId, Control, LaneId, LaneKind, NodeId, Phase, RoadClass, RoadGraph, Signal, Turn,
};

use super::lanes::normalize;
use super::ways;

/// Oncoming traffic this fast (45 mph) leaves too few safe gaps to turn left across.
pub(super) const FAST: f32 = 20.0;
/// Webster's flow ratio for a lane that only turns.
pub(super) const TURN_LOAD: f32 = 0.06;
/// The cycles an area runs: at least long enough for a car to cross on
/// foot, at most short enough that waits stay short; a junction that needs
/// longer runs alone rather than lengthen every wait around it.
const SHORTEST: f32 = 60.0;
const LONGEST: f32 = 80.0;
/// The longest cycle a junction running alone gets.
const MOST: f32 = 150.0;
/// The share of a phase's capacity its flow may use.
const SATURATION: f32 = 0.9;
/// Signals closer than this along a street are one area, on one cycle.
const BLOCKS: f64 = 400.0;
/// A car's place in the green is kept over this many signals ahead, and no
/// further than this.
const HOPS: f64 = 3.0;
const LINK: f64 = 800.0;
/// What a two-way street's other direction counts against the one it favors.
const OTHER_WAY: f64 = 0.1;

/// One phase before timing.
pub(super) struct Draft {
    pub connections: Vec<ConnId>,
    pub yellow: f32,
    pub all_red: f32,
    pub min_green: f32,
    /// Webster's flow ratio for its busiest lane.
    pub load: f32,
}

/// The phases nodes close together share.
pub(super) struct Plan {
    pub members: Vec<NodeId>,
    pub phases: Vec<Draft>,
    pub centre: DVec2,
}

/// Yellow by the ITE kinematic formula: a second to react, then braking at
/// 3.05 m/s² (10 ft/s²); at least the MUTCD's 3 s.
pub(super) fn yellow(speed: f32) -> f32 {
    (1.0 + speed / (2.0 * 3.05)).max(3.0)
}

/// All red long enough for a car at `speed` to clear a path `across` meters
/// long and its own length.
pub(super) fn all_red(across: f32, speed: f32) -> f32 {
    ((across + 6.0) / speed.max(1.0)).clamp(1.0, 3.0)
}

/// Green beside a crosswalk `crossing` meters long: 7 s of walk, then
/// flashing don't-walk at 1.07 m/s (3.5 ft/s); yellow and all red make the
/// buffer after it.
pub(super) fn walk(crossing: f32) -> f32 {
    7.0 + crossing / 1.07
}

/// Green for the queue in a lane `storage` meters long to clear: 2 s to
/// start, then a car every 2.2 s, for the three or four cars an afternoon
/// cycle brings.
pub(super) fn queue_clears(storage: f32) -> f32 {
    2.0 + 2.2 * (storage / 7.5).clamp(3.0, 4.0)
}

/// Webster's flow ratio for a road's busiest lane in the afternoon: flow
/// per lane over a saturation flow of 1800 cars an hour; a ramp carries
/// about half an arterial's.
pub(super) fn load(class: RoadClass) -> f32 {
    match class {
        RoadClass::Motorway | RoadClass::Arterial => 0.2,
        RoadClass::Collector => 0.15,
        RoadClass::Ramp => 0.1,
        RoadClass::Residential | RoadClass::Service => 0.08,
    }
}

/// A street's name without its leading direction, so its north and south
/// halves are one street.
pub(super) fn street(name: &str) -> String {
    let n = normalize(name);
    match n.split_once(' ') {
        Some(("n" | "s" | "e" | "w", rest)) => rest.to_string(),
        _ => n,
    }
}

/// The green each phase needs in `cycle`: its least, and enough to serve
/// its flow at a degree of saturation of `SATURATION`, as the HCM checks.
fn base(plan: &Plan, cycle: f32) -> impl Iterator<Item = f32> + '_ {
    plan.phases
        .iter()
        .map(move |p| p.min_green.max(p.load * cycle / SATURATION))
}

/// The shortest cycle, in whole seconds up to `MOST`, a plan works in:
/// every phase's green as `base` needs it, and its clearance. Webster's
/// optimum, (1.5 L + 5) / (1 - Y), with the assumed flows comes out inside
/// this, at 35 to 90 s.
fn need(plan: &Plan) -> f32 {
    let clear: f32 = plan.phases.iter().map(|p| p.yellow + p.all_red).sum();
    let fits = |c: f32| base(plan, c).sum::<f32>() + clear <= c;
    (1..=MOST as u32)
        .map(|c| c as f32)
        .find(|&c| fits(c))
        .unwrap_or(MOST)
}

/// Green per phase in `cycle`: what `base` needs, and the time to spare
/// shared by flow ratio, as Webster splits it.
fn greens(plan: &Plan, cycle: f32) -> Vec<f32> {
    let clear: f32 = plan.phases.iter().map(|p| p.yellow + p.all_red).sum();
    let spare = (cycle - clear - base(plan, cycle).sum::<f32>()).max(0.0);
    let total = plan.phases.iter().map(|p| p.load).sum::<f32>().max(1e-6);
    base(plan, cycle)
        .zip(&plan.phases)
        .map(|(g, p)| g + spare * p.load / total)
        .collect()
}

/// Traffic going straight on along one street from one plan's line to a
/// later one's.
struct Link {
    from: usize,
    to: usize,
    /// The phase it goes in at each end.
    phase: [usize; 2],
    /// Seconds at the speed limit from line to line, and meters.
    secs: f64,
    meters: f64,
    street: String,
    /// Bigger roads, more lanes and nearer signals count more.
    weight: f64,
}

/// Links between plans along named streets, found by following each
/// straight-on movement back along its street to the signals before.
fn links(g: &RoadGraph, plans: &[Plan], alone: &[bool]) -> Vec<Link> {
    let mut at: HashMap<ConnId, usize> = HashMap::new();
    let mut plan_of: HashMap<NodeId, usize> = HashMap::new();
    for (k, plan) in plans.iter().enumerate() {
        plan_of.extend(plan.members.iter().map(|&n| (n, k)));
        for (p, d) in plan.phases.iter().enumerate() {
            at.extend(d.connections.iter().map(|&c| (c, p)));
        }
    }
    let mut into: Vec<Vec<ConnId>> = vec![Vec::new(); g.lanes.len()];
    for (c, conn) in g.connections.iter().enumerate() {
        into[conn.to as usize].push(c as ConnId);
    }
    let seg = |l: LaneId| &g.segments[g.lanes[l as usize].segment as usize];
    let lanes = |l: LaneId| {
        let side = match g.lanes[l as usize].forward {
            true => &seg(l).lanes_fwd,
            false => &seg(l).lanes_back,
        };
        let drive = side
            .iter()
            .filter(|&&k| g.lanes[k as usize].kind == LaneKind::Drive);
        drive.count() as f64
    };
    let mut out: BTreeMap<(usize, usize, usize, usize), Link> = BTreeMap::new();
    for (to, plan) in plans.iter().enumerate() {
        if alone[to] {
            continue;
        }
        for (p, d) in plan.phases.iter().enumerate() {
            for &c in &d.connections {
                let conn = &g.connections[c as usize];
                let name = street(&seg(conn.from).name);
                if conn.turn != Turn::Straight || name.is_empty() {
                    continue;
                }
                let weight = f64::from(ways::rank(seg(conn.from).class)) * lanes(conn.from);
                let (mut lane, mut secs, mut meters, mut hops) = (conn.from, 0.0, 0.0, 1.0);
                loop {
                    let l = &g.lanes[lane as usize];
                    secs += f64::from(l.length / seg(lane).speed_limit);
                    meters += f64::from(l.length);
                    let Some(k) = into[lane as usize].iter().copied().find(|&k| {
                        let kc = &g.connections[k as usize];
                        kc.turn == Turn::Straight && street(&seg(kc.from).name) == name
                    }) else {
                        break;
                    };
                    let kc = &g.connections[k as usize];
                    secs += f64::from(kc.length / seg(kc.from).speed_limit);
                    meters += f64::from(kc.length);
                    if meters > LINK {
                        break;
                    }
                    match plan_of.get(&kc.node) {
                        Some(&from) if from != to && !alone[from] => {
                            out.entry((from, at[&k], to, p)).or_insert(Link {
                                from,
                                to,
                                phase: [at[&k], p],
                                secs,
                                meters,
                                street: name.clone(),
                                weight: weight / hops,
                            });
                            hops += 1.0;
                            if hops > HOPS {
                                break;
                            }
                        }
                        Some(_) => break,
                        None => {}
                    }
                    lane = kc.from;
                }
            }
        }
    }
    out.into_values().collect()
}

/// Offsets for the linked plans: each link wants the green it goes in to
/// start where the green it left in started, `secs` later, so a car keeps
/// its place in the green all along the street. One-way streets get their
/// wave; a two-way street favors one way, the one that fits the crossing
/// streets best.
fn offsets(
    plans: &[Plan],
    links: &[Link],
    cycle: &[f64],
    starts: &[Vec<f64>],
    greens: &[Vec<f32>],
) -> Vec<Option<f64>> {
    let want: Vec<f64> = links
        .iter()
        .map(|l| starts[l.to][l.phase[1]] - starts[l.from][l.phase[0]] - l.secs)
        .collect();
    let pairs: BTreeSet<(usize, usize, &str)> = links
        .iter()
        .map(|l| (l.from, l.to, l.street.as_str()))
        .collect();
    let both: Vec<bool> = links
        .iter()
        .map(|l| pairs.contains(&(l.to, l.from, l.street.as_str())))
        .collect();
    // Which way along its street each link runs, against the street's mean
    // direction taken over doubled angles, so opposite links add up.
    let mut headings: BTreeMap<&str, DVec2> = BTreeMap::new();
    let span = |l: &Link| plans[l.to].centre - plans[l.from].centre;
    for l in links {
        let a = 2.0 * span(l).to_angle();
        *headings.entry(&l.street).or_default() += DVec2::from_angle(a) * span(l).length();
    }
    let forward: Vec<bool> = links
        .iter()
        .map(|l| {
            let axis = DVec2::from_angle(headings[l.street.as_str()].to_angle() / 2.0);
            span(l).dot(axis) >= 0.0
        })
        .collect();
    let mut adjacent = vec![Vec::new(); plans.len()];
    for (k, l) in links.iter().enumerate() {
        adjacent[l.from].push(k);
        adjacent[l.to].push(k);
    }
    let names: Vec<&str> = links
        .iter()
        .map(|l| l.street.as_str())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let street_of: Vec<usize> = links
        .iter()
        .map(|l| names.binary_search(&l.street.as_str()).unwrap())
        .collect();
    let weight = |k: usize, favor: &[bool]| {
        let against = both[k] && forward[k] != favor[street_of[k]];
        links[k].weight * if against { OTHER_WAY } else { 1.0 }
    };
    // The share of cars passing one end in its green that meet green at
    // the other, with plan `p` at offset `t`.
    let passes = |theta: &[Option<f64>], k: usize, p: usize, t: f64| {
        let l = &links[k];
        let at = |q: usize| if q == p { Some(t) } else { theta[q] };
        let a = (at(l.to)? - at(l.from)? - want[k]).rem_euclid(cycle[l.to]);
        let (from, to) = (greens[l.from][l.phase[0]], greens[l.to][l.phase[1]]);
        let (from, to) = (f64::from(from), f64::from(to));
        let overlap = |b: f64| ((a + from).min(b + to) - a.max(b)).max(0.0);
        Some((overlap(0.0) + overlap(cycle[l.to])) / from)
    };
    // A street is worth the square root of its links' weight times the
    // weight of cars that pass, so no street is given up for the rest.
    let worth = |total: f64, got: f64| (total * got.max(0.0)).sqrt();
    let sums = |theta: &[Option<f64>], w: &[f64]| {
        let (mut total, mut got) = (vec![0.0; names.len()], vec![0.0; names.len()]);
        for k in 0..links.len() {
            total[street_of[k]] += w[k];
            got[street_of[k]] += w[k] * passes(theta, k, usize::MAX, 0.0).unwrap_or(0.0);
        }
        (total, got)
    };
    let score = |theta: &[Option<f64>]| -> f64 {
        let w: Vec<f64> = links.iter().map(|l| l.weight).collect();
        let (total, got) = sums(theta, &w);
        total.iter().zip(&got).map(|(&t, &g)| worth(t, g)).sum()
    };
    // Each plan in turn to the whole second of offset worth most.
    let settle = |theta: &mut Vec<Option<f64>>, favor: &[bool], sweeps: usize| {
        let w: Vec<f64> = (0..links.len()).map(|k| weight(k, favor)).collect();
        let (total, mut got) = sums(theta, &w);
        for _ in 0..sweeps {
            let mut moved = false;
            for p in 0..plans.len() {
                let Some(now) = theta[p] else { continue };
                let before: Vec<Option<f64>> = adjacent[p]
                    .iter()
                    .map(|&k| passes(theta, k, p, now))
                    .collect();
                // What moving to `t` gains, and adds to each street.
                let change = |t: f64| {
                    let mut by: Vec<(usize, f64)> = Vec::new();
                    for (&k, old) in adjacent[p].iter().zip(&before) {
                        let (Some(new), Some(old)) = (passes(theta, k, p, t), old) else {
                            continue;
                        };
                        let x = w[k] * (new - old);
                        match by.iter_mut().find(|e| e.0 == street_of[k]) {
                            Some(e) => e.1 += x,
                            None => by.push((street_of[k], x)),
                        }
                    }
                    let gain: f64 = by
                        .iter()
                        .map(|&(s, x)| worth(total[s], got[s] + x) - worth(total[s], got[s]))
                        .sum();
                    (gain, by)
                };
                let best = (1..cycle[p] as usize)
                    .map(|s| (now + s as f64, change(now + s as f64)))
                    .max_by(|a, b| a.1 .0.total_cmp(&b.1 .0));
                if let Some((t, (_, by))) = best.filter(|b| b.1 .0 > 1e-9) {
                    theta[p] = Some(t.rem_euclid(cycle[p]));
                    for (s, x) in by {
                        got[s] += x;
                    }
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
    };
    // Streets through more signals, on bigger roads, are laid out first.
    let mut on: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); names.len()];
    let mut biggest = vec![0.0f64; names.len()];
    for (k, l) in links.iter().enumerate() {
        on[street_of[k]].extend([l.from, l.to]);
        biggest[street_of[k]] = biggest[street_of[k]].max(l.weight);
    }
    let rank: Vec<u64> = (0..names.len())
        .map(|s| (on[s].len() as f64 * biggest[s]) as u64)
        .collect();
    let solve = |favor: &[bool]| -> (Vec<Option<f64>>, f64) {
        // Each street along the way it favors, the first ones whole, the
        // rest from where they meet those, then settled.
        let key = |k: usize| (rank[street_of[k]] << 32) + (weight(k, favor) * 1000.0) as u64;
        let mut theta: Vec<Option<f64>> = vec![None; plans.len()];
        let mut roots: Vec<usize> = (0..plans.len())
            .filter(|&p| !adjacent[p].is_empty())
            .collect();
        let top = |p: usize| adjacent[p].iter().map(|&k| key(k)).max().unwrap_or(0);
        roots.sort_by(|&a, &b| top(b).cmp(&top(a)).then(a.cmp(&b)));
        for root in roots {
            if theta[root].is_some() {
                continue;
            }
            theta[root] = Some(0.0);
            let mut heap: BinaryHeap<(u64, Reverse<usize>)> = BinaryHeap::new();
            heap.extend(adjacent[root].iter().map(|&k| (key(k), Reverse(k))));
            while let Some((_, Reverse(k))) = heap.pop() {
                let l = &links[k];
                let (p, t) = match (theta[l.from], theta[l.to]) {
                    (Some(a), None) => (l.to, a + want[k]),
                    (None, Some(b)) => (l.from, b - want[k]),
                    _ => continue,
                };
                theta[p] = Some(t);
                heap.extend(adjacent[p].iter().map(|&k| (key(k), Reverse(k))));
            }
        }
        settle(&mut theta, favor, 30);
        let s = score(&theta);
        (theta, s)
    };
    // Each two-way street in turn tries favoring its other way.
    let mut favor = vec![true; names.len()];
    let mut best = solve(&favor);
    let two_way: BTreeSet<usize> = (0..links.len())
        .filter(|&k| both[k])
        .map(|k| street_of[k])
        .collect();
    for s in two_way {
        favor[s] = !favor[s];
        let mut theta = best.0.clone();
        settle(&mut theta, &favor, 5);
        let next = score(&theta);
        if next > best.1 + 1e-6 {
            best = (theta, next);
        } else {
            favor[s] = !favor[s];
        }
    }
    best.0
}

pub(super) fn time(graph: &mut RoadGraph, plans: Vec<Plan>) {
    let need: Vec<f32> = plans.iter().map(need).collect();
    let alone: Vec<bool> = need.iter().map(|&n| n > LONGEST).collect();
    let mut links = links(graph, &plans, &alone);
    // Plans a few blocks apart along streets are one area with one cycle:
    // the one its busiest plan needs, in whole 5 s.
    let mut area: Vec<usize> = (0..plans.len()).collect();
    fn root(a: &mut [usize], i: usize) -> usize {
        if a[i] != i {
            a[i] = root(a, a[i]);
        }
        a[i]
    }
    for l in links.iter().filter(|l| l.meters < BLOCKS) {
        let (a, b) = (root(&mut area, l.from), root(&mut area, l.to));
        area[a] = b;
    }
    let mut most = vec![0.0f32; plans.len()];
    for (p, &n) in need.iter().enumerate() {
        let r = root(&mut area, p);
        most[r] = most[r].max(n);
    }
    let cycle: Vec<f64> = (0..plans.len())
        .map(|p| f64::from(((most[root(&mut area, p)] / 5.0).ceil() * 5.0).max(SHORTEST)))
        .collect();
    // Signals on different cycles cannot hold a wave between them.
    links.retain(|l| cycle[l.from] == cycle[l.to]);
    let greens: Vec<Vec<f32>> = plans
        .iter()
        .zip(&cycle)
        .map(|(p, &c)| greens(p, c as f32))
        .collect();
    let starts: Vec<Vec<f64>> = plans
        .iter()
        .zip(&greens)
        .map(|(plan, gs)| {
            let mut at = 0.0;
            let span = |(d, g): (&Draft, &f32)| f64::from(g + d.yellow + d.all_red);
            plan.phases
                .iter()
                .zip(gs)
                .map(|x| {
                    at += span(x);
                    at - span(x)
                })
                .collect()
        })
        .collect();
    let theta = offsets(&plans, &links, &cycle, &starts, &greens);
    for (k, plan) in plans.iter().enumerate() {
        let c = plan.centre;
        // Signals timed alone start anywhere in their cycle.
        let scatter = ((c.x * 12.9898 + c.y * 78.233).sin() * 43758.5453).rem_euclid(1.0);
        let offset = theta[k].unwrap_or(scatter * cycle[k]).rem_euclid(cycle[k]) as f32;
        for &n in &plan.members {
            let phases = plan
                .phases
                .iter()
                .zip(&greens[k])
                .map(|(d, &green)| Phase {
                    green,
                    yellow: d.yellow,
                    all_red: d.all_red,
                    connections: d
                        .connections
                        .iter()
                        .copied()
                        .filter(|&c| graph.connections[c as usize].node == n)
                        .collect(),
                })
                .collect();
            graph.signals.push(Signal {
                node: n,
                phases,
                offset,
            });
            graph.nodes[n as usize].control = Control::Signal((graph.signals.len() - 1) as u32);
        }
    }
}
