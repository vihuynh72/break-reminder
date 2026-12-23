//! Paths through each node from incoming lanes to the lanes they may take.

use std::collections::HashMap;

use glam::{DVec2, DVec3};
use pitstop_map::graph::{
    path_length, ConnId, Connection, LaneId, LaneKind, NodeId, RoadGraph, SegId, Turn,
};
use pitstop_map::ground::{inside, Patch};

use super::joints::Joint;
use super::shoulders::freeway;
use super::{ends_at, geom, Context};
use crate::sources::Osm;

/// The lengths a way that would leave the pavement of its junction runs
/// straight out of its lane, and into the next, to stay on it, m.
const STRAIGHT: [f64; 7] = [0.0, 3.0, 6.0, 9.0, 12.0, 16.0, 20.0];
/// Less than this of a way off the pavement is its edge, m.
const OFF: f64 = 0.75;
/// On a bridge it keeps this far from the wall at the edge, half a car and some
/// room, m.
const WALL: f64 = 1.2;

/// One segment end at a node, with its drive lanes left to right as a driver sees them.
pub(crate) struct Approach {
    pub seg: SegId,
    pub at_to: bool,
    pub way: i64,
    pub lanes_in: Vec<LaneId>,
    pub lanes_out: Vec<LaneId>,
    /// Direction of travel arriving at the node, and leaving it.
    pub dir_in: DVec2,
    pub dir_out: DVec2,
    /// Where the road ends at the node.
    pub end: DVec2,
}

fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

pub(crate) fn approaches(graph: &RoadGraph, ctx: &Context, n: NodeId) -> Vec<Approach> {
    let node = &graph.nodes[n as usize];
    ends_at(&graph.segments, n, &node.segments)
        .into_iter()
        .map(|(s, at_to)| {
            let seg = &graph.segments[s as usize];
            let drive = |ids: &[LaneId]| -> Vec<LaneId> {
                ids.iter()
                    .copied()
                    .filter(|&l| graph.lanes[l as usize].kind == LaneKind::Drive)
                    .collect()
            };
            let (lanes_in, lanes_out) = if at_to {
                (drive(&seg.lanes_fwd), drive(&seg.lanes_back))
            } else {
                (drive(&seg.lanes_back), drive(&seg.lanes_fwd))
            };
            // From the node out, and the way in over its last meters, so a
            // kink right at the end does not turn it.
            let mut line: Vec<DVec2> = seg.centerline.iter().map(|&p| flat(p)).collect();
            if at_to {
                line.reverse();
            }
            let dir_in = (line[0] - geom::at(&line, 5.0).0).normalize_or(DVec2::X);
            Approach {
                seg: s,
                at_to,
                way: ctx.end_ways[s as usize][usize::from(at_to)],
                lanes_in,
                lanes_out,
                dir_in,
                dir_out: -dir_in,
                end: line[0],
            }
        })
        .collect()
}

/// Positive when `to` bends right of `from`.
fn bend(from: DVec2, to: DVec2) -> f64 {
    from.perp_dot(to).atan2(from.dot(to))
}

/// A turn sharper than this goes back, rad.
pub const BACK: f64 = 2.6;

fn turn_of(angle: f64) -> Turn {
    match angle {
        a if a.abs() > BACK => Turn::UTurn,
        a if a.abs() < 0.6 => Turn::Straight,
        a if a > 0.0 => Turn::Right,
        _ => Turn::Left,
    }
}

/// `turn:lanes` values allow a movement: "slight" turns also count as straight on.
fn allows(values: &[&str], turn: Turn) -> bool {
    values.iter().any(|v| match (*v, turn) {
        ("through" | "none" | "" | "merge_to_left" | "merge_to_right", Turn::Straight) => true,
        ("left" | "sharp_left", Turn::Left) | ("right" | "sharp_right", Turn::Right) => true,
        ("slight_left", Turn::Left | Turn::Straight)
        | ("slight_right", Turn::Right | Turn::Straight) => true,
        ("reverse", Turn::UTurn) => true,
        _ => false,
    })
}

/// A turn restriction from one way at a node: "only" or "no", onto which
/// way, and which turn it names, if one.
struct Rule {
    only: bool,
    to: i64,
    turn: Option<Turn>,
}

/// Turn restrictions by (from way, via node).
fn restrictions(osm: &Osm) -> HashMap<(i64, i64), Vec<Rule>> {
    let mut out: HashMap<(i64, i64), Vec<Rule>> = HashMap::new();
    for r in &osm.restrictions {
        let Some(kind) = r
            .tags
            .get("restriction")
            .or_else(|| r.tags.get("restriction:motorcar"))
        else {
            continue;
        };
        let role = |role: &str, kind: &str| {
            r.members
                .iter()
                .find(|m| m.role == role && m.kind == kind)
                .map(|m| m.id)
        };
        if let (Some(from), Some(via), Some(to)) =
            (role("from", "way"), role("via", "node"), role("to", "way"))
        {
            let turn = match kind.split_once('_').map(|k| k.1) {
                Some("left_turn") => Some(Turn::Left),
                Some("right_turn") => Some(Turn::Right),
                Some("straight_on") => Some(Turn::Straight),
                Some("u_turn") => Some(Turn::UTurn),
                _ => None,
            };
            out.entry((from, via)).or_default().push(Rule {
                only: kind.starts_with("only_"),
                to,
                turn,
            });
        }
    }
    out
}

pub fn connect(graph: &mut RoadGraph, ctx: &Context, osm: &Osm) {
    let rules = restrictions(osm);
    for n in 0..graph.nodes.len() as NodeId {
        let apps = approaches(graph, ctx, n);
        let first = graph.connections.len() as ConnId;
        let patch = Patch::new(graph, n);
        let joint = ctx.joints[n as usize].is_some();
        let arms: Vec<(Vec<DVec2>, f64)> = (graph.nodes[n as usize].segments.iter())
            .map(|&s| &graph.segments[s as usize])
            .map(|s| {
                let line = s.centerline.iter().map(|&p| flat(p)).collect();
                let room = if s.bridge { WALL } else { 0.0 };
                (line, f64::from(s.width) / 2.0 - room)
            })
            .collect();
        for a in &apps {
            for (from, to, turn) in movements(graph, ctx, &rules, n, a, &apps) {
                let conn = graph.connections.len() as ConnId;
                let outline = &graph.nodes[n as usize].outline;
                let paved = |p: DVec2| {
                    let on = |(line, half): &(Vec<DVec2>, f64)| geom::project(line, p).1 < *half;
                    inside(outline, p) || arms.iter().any(on)
                };
                let mut path = curve(graph, from, to, turn == Turn::UTurn, &paved);
                // On the pavement, which is not one plane; short of it, a street's
                // lanes still go by the street.
                if let [_, inner @ .., _] = &mut path[..] {
                    for p in inner {
                        if joint || inside(outline, flat(*p)) {
                            p.y = patch.height(flat(*p));
                        }
                    }
                }
                graph.lanes[from as usize].outgoing.push(conn);
                graph.connections.push(Connection {
                    from,
                    to,
                    node: n,
                    turn,
                    length: path_length(&path),
                    path,
                    yields_to: Vec::new(),
                    stop: false,
                });
            }
        }
        // Left turns give way to oncoming traffic going straight on or right.
        let last = graph.connections.len() as ConnId;
        let dirs: Vec<DVec2> = (first..last)
            .map(|c| {
                let p = &graph.lanes[graph.connections[c as usize].from as usize].path;
                flat(p[p.len() - 1] - p[p.len() - 2]).normalize_or_zero()
            })
            .collect();
        let dir_in = |c: ConnId| dirs[(c - first) as usize];
        for c in first..last {
            if graph.connections[c as usize].turn != Turn::Left {
                continue;
            }
            let yields: Vec<ConnId> = (first..last)
                .filter(|&o| {
                    matches!(
                        graph.connections[o as usize].turn,
                        Turn::Straight | Turn::Right
                    ) && dir_in(o).dot(dir_in(c)) < -0.5
                })
                .collect();
            graph.connections[c as usize].yields_to = yields;
        }
    }
}

/// Lane pairs from approach `a` into the other approaches at node `n`.
fn movements(
    graph: &RoadGraph,
    ctx: &Context,
    rules: &HashMap<(i64, i64), Vec<Rule>>,
    n: NodeId,
    a: &Approach,
    apps: &[Approach],
) -> Vec<(LaneId, LaneId, Turn)> {
    let k = a.lanes_in.len();
    if k == 0 {
        return Vec::new();
    }
    if let Some(joint) = ctx.joints[n as usize] {
        return straight_on(graph, joint, a, apps);
    }
    let dead_end = apps.len() == 1;
    let rule: Vec<&Rule> = ctx.node_keys[n as usize]
        .iter()
        .filter_map(|&k| rules.get(&(a.way, k)))
        .flatten()
        .collect();
    let every: Vec<(&Approach, Turn)> = apps
        .iter()
        .filter(|b| !b.lanes_out.is_empty())
        .filter(|b| dead_end || !(b.seg == a.seg && b.at_to == a.at_to))
        .map(|b| (b, turn_of(bend(a.dir_in, b.dir_out))))
        .collect();
    let mut allowed: Vec<(&Approach, Turn)> = every
        .iter()
        .copied()
        .filter(|&(b, t)| {
            if rule.is_empty() {
                return true;
            }
            // Onto a way with one leg here the way says it all; a way that runs
            // through the node needs the named turn to tell its legs apart.
            let legs = |way: i64| {
                apps.iter()
                    .filter(|x| x.way == way && !x.lanes_out.is_empty())
                    .count()
            };
            let hits =
                |r: &Rule| r.to == b.way && (legs(r.to) <= 1 || r.turn.is_none_or(|k| k == t));
            if rule.iter().any(|r| r.only) {
                rule.iter().any(|r| r.only && hits(r))
            } else {
                !rule.iter().any(|r| hits(r))
            }
        })
        .collect();
    // A restriction that leaves no way on at all does not fit our roads, as
    // when it names a way we left out; ignore it rather than strand the lanes.
    if allowed.is_empty() {
        allowed = every;
    }
    // Sharp turns back are left out, unless they are the only way on, as at
    // the end of a crossover between the halves of a divided road; so is
    // going straight on to a road that starts behind, as between parallel
    // roads at a merged node, and turning to one that crosses this road
    // behind, as from a slip road back into the street it cuts the corner of.
    let behind = |b: &Approach| {
        let (across, to) = (a.dir_in.perp_dot(b.dir_out), b.end - a.end);
        let before = to.perp_dot(b.dir_out) / across;
        let after = a.dir_in.perp_dot(to) / across;
        before.max(after) < -2.0
    };
    let mut moves: Vec<(&Approach, Turn)> = allowed
        .iter()
        .copied()
        .filter(|&(b, t)| match t {
            Turn::UTurn => dead_end,
            Turn::Straight => (b.end - a.end).dot(a.dir_in) > -2.0,
            Turn::Left | Turn::Right => !behind(b),
        })
        .collect();
    if moves.is_empty() {
        moves = allowed;
    }
    // A two-way road that leads nowhere else, such as where a dropped service
    // road went on, turns around.
    if moves.is_empty() && !a.lanes_out.is_empty() {
        moves.push((a, Turn::UTurn));
    }
    // Furthest left first, so leftmost lanes pair with left turns.
    moves.sort_by(|x, y| bend(a.dir_in, x.0.dir_out).total_cmp(&bend(a.dir_in, y.0.dir_out)));

    let way = ctx.ways.get(&a.way);
    let key = match (graph.segments[a.seg as usize].oneway, a.at_to) {
        (true, _) => "turn:lanes",
        (false, true) => "turn:lanes:forward",
        (false, false) => "turn:lanes:backward",
    };
    let marks: Option<Vec<Vec<&str>>> = way
        .and_then(|w| w.tag(key))
        .map(|v| {
            v.split('|')
                .map(|l| l.split(';').map(str::trim).collect())
                .collect()
        })
        .filter(|m: &Vec<Vec<&str>>| m.len() == k);

    let unmarked = |turn: Turn| match turn {
        _ if k == 1 => vec![0],
        Turn::Left | Turn::UTurn => vec![0],
        Turn::Right => vec![k - 1],
        Turn::Straight => (0..k).collect(),
    };
    // At a merged node a turn no mark names may have used a slip road
    // dropped inside it; the lane on its side takes it.
    let merged = ctx.node_keys[n as usize].len() > 1;
    let mut pairs = Vec::new();
    for (b, turn) in &moves {
        let cands: Vec<usize> = match &marks {
            Some(m) => (0..k).filter(|&i| allows(&m[i], *turn)).collect(),
            None => unmarked(*turn),
        };
        let cands = if cands.is_empty() && merged {
            unmarked(*turn)
        } else {
            cands
        };
        let m = b.lanes_out.len();
        let c = cands.len();
        // Straight off a ramp whose left lanes all turn, the others keep right,
        // clear of them.
        let keep_right = freeway(graph.segments[a.seg as usize].class)
            && cands.first().is_some_and(|&i| i > 0)
            && cands.last() == Some(&(k - 1));
        for (j, &i) in cands.iter().enumerate() {
            let out = match turn {
                Turn::Right => (m + j).saturating_sub(c).min(m - 1),
                Turn::Straight if keep_right => (m + j).saturating_sub(c).min(m - 1),
                _ => j.min(m - 1),
            };
            pairs.push((a.lanes_in[i], b.lanes_out[out], *turn));
        }
        // Lanes that open on the right are reached from the rightmost lane,
        // at a junction; along a road they open beside it over a taper, and
        // cars change into them there rather than split off it.
        if *turn == Turn::Straight && c > 0 && c < m && apps.len() > 2 && !keep_right {
            pairs.extend((c..m).map(|o| (a.lanes_in[cands[c - 1]], b.lanes_out[o], *turn)));
        }
    }
    // A lane the rules above leave stranded takes the nearest movement on its side.
    for i in 0..k {
        if pairs.iter().any(|p| p.0 == a.lanes_in[i]) || moves.is_empty() {
            continue;
        }
        let pick = moves
            .iter()
            .find(|m| m.1 == Turn::Straight)
            .unwrap_or(if 2 * i < k {
                &moves[0]
            } else {
                &moves[moves.len() - 1]
            });
        let out = &pick.0.lanes_out;
        pairs.push((a.lanes_in[i], out[i.min(out.len() - 1)], pick.1));
    }
    pairs.sort_unstable_by_key(|p| (p.0, p.1));
    pairs.dedup_by_key(|p| (p.0, p.1));
    pairs
}

/// The lanes `a`'s lanes run on into at a joint of freeways and ramps.
fn straight_on(
    graph: &RoadGraph,
    joint: Joint,
    a: &Approach,
    apps: &[Approach],
) -> Vec<(LaneId, LaneId, Turn)> {
    let on: Vec<LaneId> = apps.iter().flat_map(|b| b.lanes_out.clone()).collect();
    let end = |l: LaneId| {
        let p = &graph.lanes[l as usize].path;
        (flat(p[p.len() - 1]), flat(p[0]))
    };
    let starts = |l: LaneId| {
        let p = &graph.lanes[l as usize].path;
        (flat(p[1]) - flat(p[0])).normalize_or_zero()
    };
    let (k, m) = (a.lanes_in.len(), on.len());
    let mut pairs: Vec<(LaneId, LaneId, Turn)> = (a.lanes_in.iter().enumerate())
        .filter_map(|(i, &from)| {
            let to = match joint {
                Joint::Change(false) => *on.get(i.min(m - 1))?,
                Joint::Change(true) => *on.get((i + m).saturating_sub(k))?,
                // To the side only, as some start further on than others, and
                // half round where the road bends.
                Joint::Meet => *on.iter().min_by(|&&x, &&y| {
                    let far = |l| {
                        let ahead = (a.dir_in + starts(l)).normalize_or_zero();
                        (end(l).1 - end(from).0).perp_dot(ahead).abs()
                    };
                    far(x).total_cmp(&far(y))
                })?,
            };
            Some((from, to, Turn::Straight))
        })
        .collect();
    // Lanes that open are reached from the lane beside them.
    if m > k {
        let (from, open) = match joint {
            Joint::Change(false) => (a.lanes_in[k - 1], k..m),
            Joint::Change(true) => (a.lanes_in[0], 0..m - k),
            Joint::Meet => return pairs,
        };
        pairs.extend(open.map(|o| (from, on[o], Turn::Straight)));
    }
    pairs
}

/// A smooth path from the end of lane `from` to the start of lane `to`, on
/// what is `paved` where there is one.
fn curve(
    graph: &RoadGraph,
    from: LaneId,
    to: LaneId,
    uturn: bool,
    paved: &dyn Fn(DVec2) -> bool,
) -> Vec<DVec3> {
    let p = &graph.lanes[from as usize].path;
    let q = &graph.lanes[to as usize].path;
    let (a, b) = (p[p.len() - 1], q[0]);
    // Headings over the lanes' last and first meters, so a kink right at the
    // end does not bend the path.
    let p2: Vec<DVec2> = p.iter().rev().map(|&v| flat(v)).collect();
    let q2: Vec<DVec2> = q.iter().map(|&v| flat(v)).collect();
    let da = (flat(a) - geom::at(&p2, 3.0).0).normalize_or_zero();
    let db = (geom::at(&q2, 3.0).0 - flat(b)).normalize_or_zero();
    let chord = flat(b - a).length();
    let theta = da.angle_to(db).abs();
    let l = if theta < 0.05 {
        chord / 3.0
    } else {
        4.0 / 3.0 * (theta / 4.0).tan() * chord / (2.0 * (theta / 2.0).sin())
    };
    // Handles no longer than the way ahead at each end, so the path never
    // heads back against either lane.
    let ahead = |d: DVec2| flat(b - a).dot(d).max(0.0);
    let (l1, l2) = if uturn {
        (l.max(4.0), l.max(4.0))
    } else {
        (l.min(chord).min(ahead(da)), l.min(chord).min(ahead(db)))
    };
    let bezier = |l1: f64, l2: f64, steps: f64| -> Vec<DVec3> {
        let (c1, c2) = (flat(a) + da * l1, flat(b) - db * l2);
        (0..=steps as usize)
            .map(|i| {
                let t = i as f64 / steps;
                let u = 1.0 - t;
                let xz = flat(a) * u * u * u
                    + c1 * 3.0 * u * u * t
                    + c2 * 3.0 * u * t * t
                    + flat(b) * t * t * t;
                DVec3::new(xz.x, a.y + (b.y - a.y) * t, xz.y)
            })
            .collect()
    };
    let path = bezier(l1, l2, ((chord + l) / 2.0).ceil().clamp(4.0, 16.0));
    // How much of a path is not paved.
    let off = |path: &[DVec3]| -> f64 {
        let line: Vec<DVec2> = path.iter().map(|&p| flat(p)).collect();
        let line = geom::resample(&line, 0.5);
        let pieces = line.windows(2).filter(|w| !paved(w[0]));
        pieces.map(|w| w[0].distance(w[1])).sum()
    };
    let mut best = (off(&path), path);
    if uturn || best.0 < OFF {
        return best.1;
    }
    // Round the end of a median, or a corner: straight on for longer first.
    let mut longer: Vec<(f64, f64)> = (STRAIGHT.iter())
        .flat_map(|&l1| STRAIGHT.map(|l2| (l1, l2)))
        .collect();
    longer.sort_by(|p, q| (p.0 + p.1).total_cmp(&(q.0 + q.1)));
    for (l1, l2) in longer {
        let path = bezier(l1, l2, 16.0);
        let off = off(&path);
        if off < best.0 - OFF / 3.0 {
            best = (off, path);
        }
        if best.0 < OFF / 3.0 {
            break;
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::graph::Lane;
    use std::f64::consts::FRAC_PI_6;

    fn lane(path: [(f64, f64); 2]) -> Lane {
        Lane {
            segment: 0,
            forward: true,
            index: 0,
            kind: LaneKind::Drive,
            width: 3.3,
            path: path.iter().map(|&(x, z)| DVec3::new(x, 0.0, z)).collect(),
            length: 10.0,
            outgoing: Vec::new(),
        }
    }

    #[test]
    fn a_lane_at_a_fork_goes_on_in_the_one_it_lies_behind() {
        let graph = RoadGraph {
            lanes: vec![
                // Two that part: the exit's begins further on than the freeway's.
                lane([(0.0, 0.0), (100.0, 0.0)]),
                lane([(0.0, 3.6), (100.0, 3.6)]),
                lane([(102.0, 0.0), (200.0, 0.0)]),
                lane([(104.5, 3.9), (200.0, 20.0)]),
                // One that joins from the right, still turning.
                lane([(13.4, 50.0), (100.0, 0.0)]),
                lane([(104.4, -3.0), (200.0, -3.0)]),
                lane([(103.6, 0.3), (200.0, 0.3)]),
            ],
            ..RoadGraph::default()
        };
        let on = |from: &[LaneId], to: &[LaneId], dir_in: DVec2| -> Vec<_> {
            let road = |lanes_in: &[LaneId], lanes_out: &[LaneId]| Approach {
                seg: 0,
                at_to: true,
                way: 0,
                lanes_in: lanes_in.to_vec(),
                lanes_out: lanes_out.to_vec(),
                dir_in,
                dir_out: DVec2::X,
                end: DVec2::ZERO,
            };
            let pairs = straight_on(&graph, Joint::Meet, &road(from, &[]), &[road(&[], to)]);
            pairs.iter().map(|p| (p.0, p.1)).collect()
        };
        assert_eq!(on(&[0, 1], &[2, 3], DVec2::X), [(0, 2), (1, 3)]);
        let turning = DVec2::from_angle(-FRAC_PI_6);
        assert_eq!(on(&[4], &[5, 6], turning), [(4, 6)]);
    }

    #[test]
    fn a_path_to_a_lane_far_to_the_side_never_heads_back() {
        // Straight on, but 10 m sideways and only 2 m ahead.
        let mut g = RoadGraph::default();
        g.lanes.push(lane([(-10.0, 0.0), (0.0, 0.0)]));
        g.lanes.push(lane([(2.0, 10.0), (12.0, 10.0)]));
        let path = curve(&g, 0, 1, false, &|_| true);
        for w in path.windows(2) {
            assert!(w[1].x - w[0].x >= -1e-9, "{} to {}", w[0], w[1]);
        }
    }

    #[test]
    fn a_path_goes_round_the_end_of_a_median() {
        // Left from a lane going east onto one going north 20 m further on,
        // where a median 1 m to the left reaches 4 m past the lane's end.
        let mut g = RoadGraph::default();
        g.lanes.push(lane([(-10.0, 0.0), (0.0, 0.0)]));
        g.lanes.push(lane([(-1.0, -20.0), (-1.0, -30.0)]));
        let paved = |p: DVec2| p.x > 4.0 || p.y > -1.0 || p.y < -12.0;
        let off = |path: &[DVec3]| path.iter().filter(|&&p| !paved(flat(p))).count();
        assert!(off(&curve(&g, 0, 1, false, &|_| true)) > 2);
        let path = curve(&g, 0, 1, false, &paved);
        assert_eq!(off(&path), 0, "{path:.1?}");
        let ends = [path[0], path[path.len() - 1]];
        assert_eq!(ends, [g.lanes[0].path[1], g.lanes[1].path[0]]);
    }
}
