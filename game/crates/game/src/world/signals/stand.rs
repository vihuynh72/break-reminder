//! Where the signals of a junction stand and what hangs on them: for each
//! approach one pole past its line, an arm reaching left over its lanes, and
//! a head for each light its lanes have, with one more on the pole itself.

use crate::ground::SIGNAL_POLE;
use crate::world::decks::Decks;
use bevy::math::{DVec2, DVec3};
use pitstop_map::graph::{
    ConnId, Control, LaneId, NodeId, RoadGraph, SegId, Segment, SignalId, Turn,
};
use pitstop_map::ground::inside;
use pitstop_map::street;

/// The middles of the heads, up from the foot of the pole: over the lanes,
/// and on the pole.
pub const HEAD: f64 = 5.6;
pub const LOW_HEAD: f64 = 4.05;
/// The height of a pole under a bridge too low for a whole one, with heads
/// on the pole alone, and where those hang, m.
pub const SHORT: f64 = 3.9;
const SHORT_HEAD: f64 = 3.05;
/// How far from the pole's middle the head on it hangs, m.
const ON_POLE: f64 = 0.5;
/// A pole stands the first of these behind the curb, or further back where
/// cars come too near to that, m: at least `TURNING` clear of the middle of
/// their paths.
const BEHIND_CURB: [f64; 3] = [0.6, 1.2, 1.8];
const TURNING: f64 = 2.5;
/// Where no walk turns the corner it stands beside the road, up to this far
/// from its edge to keep out of the lanes of another, m.
const FARTHER: u32 = 12;
/// The roads of a divided street cross another one after the other: a
/// stretch between two signals no longer than this is inside one crossing, m.
const INSIDE: f32 = 30.0;
/// The masts of its lines stand this far apart, m.
const CLEAR: f64 = 3.0;
/// How far past the curb an arm may end: over the walk, short of what is
/// built behind it, m.
const PAST_CURB: f64 = 1.5;
/// How far beyond their line the drivers at it see a head well, m: nearer it
/// is over the windscreen or off to the side. What a meter short of that, one
/// past it and one of arm that is missing count against a place for the pole,
/// and a place that is no corner, or on the drivers' left.
const SEEN: [f64; 2] = [10.0, 45.0];
const TOO_NEAR: f64 = 20.0;
const TOO_FAR: f64 = 4.0;
const SHORT_ARM: f64 = 8.0;
const NO_CORNER: f64 = 15.0;
const ON_LEFT: f64 = 15.0;
/// Heads hang no closer than this to each other or the pole, m.
const APART: f64 = 1.3;

/// Where a signalized approach's mast arm stands: its pole past the
/// intersection on the arriving drivers' right, its arm reaching left over
/// their lanes.
pub struct Mast {
    /// The foot of the pole.
    pub pole: DVec3,
    /// The way arriving drivers face, level, and their right.
    pub ahead: DVec3,
    pub right: DVec3,
    /// From the pole to over the lane nearest the centerline, m, or to where
    /// the pavement under it ends.
    pub reach: f64,
    /// That lane.
    pub lane: LaneId,
    /// What hangs on it, those over the lanes first, from the arm's end in.
    pub faces: Vec<Face>,
    /// How much of the arm, from the pole out, is free for a sign, m.
    pub free: f64,
    /// Of the pole, m.
    pub height: f64,
}

impl Mast {
    /// Whether it would stand up through one of `decks`.
    pub fn pierces(&self, decks: &Decks) -> bool {
        decks.pierced(self.pole, self.height)
    }
}

/// A head of an approach: one light, and the drivers' lanes it is for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    /// From the pole out along the arm, and up from its foot, m.
    pub out: f64,
    pub up: f64,
    /// A way through the junction that goes by this light.
    pub conn: ConnId,
    /// The one turn all go that go by it, shown as an arrow, where other
    /// lanes there have a light of their own.
    pub arrow: Option<Turn>,
}

impl Face {
    /// Whether it hangs from the arm.
    pub fn over(&self) -> bool {
        self.up == HEAD
    }
}

/// The heads on `mast`: over the lanes one for each light they go by, each
/// over the first of its lanes from the middle of the road, and again the
/// one of the way straight on, on the pole, so that nothing before one head
/// hides them all.
fn faces(graph: &RoadGraph, signal: SignalId, mast: &Mast) -> Vec<Face> {
    let signal = &graph.signals[signal as usize];
    // The phases a way is open in, a bit for each: its light.
    let open = |c: ConnId| {
        let phases = signal.phases.iter().enumerate();
        let phases = phases.filter(|(_, p)| p.connections.contains(&c));
        phases.fold(0u32, |bits, (k, _)| bits | 1 << k)
    };
    let first = &graph.lanes[mast.lane as usize];
    let segment = &graph.segments[first.segment as usize];
    let lanes = if first.forward {
        &segment.lanes_fwd
    } else {
        &segment.lanes_back
    };
    let end = |l: LaneId| graph.lanes[l as usize].path[graph.lanes[l as usize].path.len() - 1];
    // The lights there are, from the middle of the road out.
    let mut lights: Vec<(u32, LaneId, ConnId, Option<Turn>)> = Vec::new();
    for &l in lanes {
        for &c in &graph.lanes[l as usize].outgoing {
            let conn = &graph.connections[c as usize];
            let turn = match conn.turn {
                Turn::UTurn => Turn::Left,
                turn => turn,
            };
            match lights.iter_mut().find(|k| k.0 == open(c)) {
                Some(light) if turn == Turn::Straight => (light.2, light.3) = (c, None),
                Some(light) => light.3 = light.3.filter(|&t| t == turn),
                None => {
                    let only = Some(turn).filter(|&t| t != Turn::Straight);
                    lights.push((open(c), l, c, only));
                }
            }
        }
    }
    let alone = lights.len() == 1;
    let face = |light: &(u32, LaneId, ConnId, Option<Turn>), out: f64, up: f64| Face {
        out,
        up,
        conn: light.2,
        arrow: light.3.filter(|_| !alone),
    };
    let mut faces: Vec<Face> = Vec::new();
    for light in &lights {
        let over = (mast.pole - end(light.1)).dot(mast.right).min(mast.reach);
        let over = faces.last().map_or(over, |f| over.min(f.out - APART));
        if mast.height > SHORT && over > ON_POLE + APART {
            faces.push(face(light, over, HEAD));
        }
    }
    let on = lights.iter().rev().find(|l| l.3.is_none());
    let on = on.or(lights.last());
    let up = if mast.height > SHORT {
        LOW_HEAD
    } else {
        SHORT_HEAD
    };
    faces.extend(on.map(|light| face(light, ON_POLE, up)));
    // What found no room over the lanes hangs on the pole's other side.
    let left_out = lights
        .iter()
        .filter(|l| faces.iter().all(|f| open(f.conn) != l.0));
    let left_out: Vec<Face> = left_out.map(|l| face(l, -ON_POLE, up)).take(1).collect();
    faces.extend(left_out);
    faces
}

/// The mast arm for traffic arriving at `node` on `segment`, if it has a
/// lane that goes on. It keeps out of the lanes `decks` knows.
pub fn mast(graph: &RoadGraph, node: NodeId, segment: SegId, decks: &Decks) -> Option<Mast> {
    place(graph, node, segment, decks, 2)
}

/// The same, clear of the masts of up to `more` lines further into the same
/// crossing.
fn place(
    graph: &RoadGraph,
    node: NodeId,
    segment: SegId,
    decks: &Decks,
    more: u32,
) -> Option<Mast> {
    let id = node;
    let node = &graph.nodes[id as usize];
    let segment = &graph.segments[segment as usize];
    let (arriving, end) = if segment.to == id {
        (
            &segment.lanes_fwd,
            segment.centerline[segment.centerline.len() - 1],
        )
    } else {
        (&segment.lanes_back, segment.centerline[0])
    };
    let lane = *arriving.first()?;
    let path = &graph.lanes[lane as usize].path;
    if graph.lanes[lane as usize].outgoing.is_empty() {
        return None;
    }
    let (last, before) = (path[path.len() - 1], path[path.len() - 2]);
    let ahead = (last - before).with_y(0.0).normalize();
    let right = DVec3::new(-ahead.z, 0.0, ahead.x);
    let (nodes, inner) = crossing(graph, id, lane);
    let next = inner.filter(|_| more > 0);
    let next = next.and_then(|s| place(graph, nodes[1], s, decks, more - 1));
    let roads: Vec<&Segment> = nodes
        .iter()
        .flat_map(|&n| &graph.nodes[n as usize].segments)
        .map(|&s| &graph.segments[s as usize])
        .collect();
    let near = |p: DVec2, line: &[DVec3]| {
        line.windows(2)
            .map(|w| from_line(p, flat(w[0]), flat(w[1])))
            .fold(f64::INFINITY, f64::min)
    };
    let turns: Vec<&[DVec3]> = (roads.iter())
        .flat_map(|s| s.lanes_fwd.iter().chain(&s.lanes_back))
        .flat_map(|&l| &graph.lanes[l as usize].outgoing)
        .map(|&c| &graph.connections[c as usize])
        .filter(|c| nodes.contains(&c.node))
        .map(|c| c.path.as_slice())
        .collect();
    let off_road = |p: DVec2, by: f64| {
        let mut roads = roads.iter();
        roads.all(|s| near(p, &s.centerline) > f64::from(s.width) / 2.0 + by)
    };
    let outlines = || {
        nodes
            .iter()
            .map(|&n| graph.nodes[n as usize].outline.as_slice())
    };
    // Clear of the paving there and of the cars turning, in no lane at all.
    let open = |foot: DVec3| {
        let p = flat(foot);
        off_road(p, BEHIND_CURB[0] / 2.0)
            && !outlines().any(|line| inside(line, p))
            && turns.iter().all(|path| near(p, path) > TURNING)
            && !decks.in_lane(foot, SIGNAL_POLE.0, SIGNAL_POLE.1)
    };
    let over_paving = |p: DVec2| {
        !off_road(p, PAST_CURB)
            || outlines().any(|line| {
                let edge = |k: usize| from_line(p, line[k], line[(k + 1) % line.len()]);
                inside(line, p) || (0..line.len()).any(|k| edge(k) < PAST_CURB)
            })
    };
    // The arm that reaches over the first lane, or as far as there is paving
    // under it: past that stand the houses across the way.
    let arm = |foot: DVec3| {
        let whole = (foot - last).dot(right).max(0.0);
        let paved = |m: f64| over_paving(flat(foot - right * m));
        let steps = (0..=whole as u32).map(f64::from).chain([whole]);
        (whole, steps.take_while(|&m| paved(m)).last().unwrap_or(0.0))
    };
    // On the walk round the corner past the intersection on the drivers'
    // right, as the street rule lays the curbs, a little behind the curb.
    let mut places: Vec<(DVec3, f64)> = Vec::new();
    for (curb, width) in (nodes.iter()).flat_map(|&n| street::corners(graph, n, &graph.walks())) {
        for (p, out) in street::stations(&curb).unwrap_or_default() {
            let back = BEHIND_CURB.iter().filter(|&&b| b < width.max(1.5) - 0.5);
            let back = back.map(|&b| (p + out * b, b));
            places.extend(back.filter(|(p, _)| (p - end).dot(right) > 0.0));
        }
    }
    // Or beside the road, where no walk turns that corner; and where there is
    // no ground on the right, on the left, as in the middle of a wide street.
    // The nearest of these is best, unlike with the corners.
    let edge = f64::from(segment.width) / 2.0 + 1.0;
    for (m, k) in
        (0..=FARTHER).flat_map(|m| (0..8).map(move |k| (f64::from(m), 4.0 * f64::from(k))))
    {
        let along = end + ahead * (SEEN[0] + k);
        let against = NO_CORNER + k + 2.0 * m;
        places.push((along + right * (edge + m), against));
        places.push((along - right * (edge + m), against + ON_LEFT));
    }
    let corner = ahead + right;
    let mut best: Option<(f64, DVec3, f64)> = None;
    for (foot, against) in places {
        let past = foot - end;
        let taken = next.as_ref().is_some_and(|m| m.pole.distance(foot) < CLEAR);
        if taken || past.dot(ahead) <= 0.0 {
            continue;
        }
        // As far to the right and ahead as there is a place, but where the
        // drivers at the line see its heads.
        let far = past.dot(ahead);
        let near = TOO_NEAR * (SEEN[0] - far).max(0.0);
        let score = past.dot(corner) - against - near - TOO_FAR * (far - SEEN[1]).max(0.0);
        if best.is_some_and(|b| score <= b.0) {
            continue;
        }
        let (whole, reach) = arm(foot);
        let score = score - SHORT_ARM * (whole - reach);
        if best.is_none_or(|b| score > b.0) && open(foot) {
            best = Some((score, foot, reach));
        }
    }
    let (_, pole, reach) = best.unwrap_or_else(|| {
        let pole = end + right * edge + ahead * SEEN[0];
        (0.0, pole, (pole - last).dot(right))
    });
    let mut mast = Mast {
        pole,
        ahead,
        right,
        reach,
        lane,
        faces: Vec::new(),
        free: reach,
        height: SIGNAL_POLE.1,
    };
    if mast.pierces(decks) {
        mast.height = SHORT;
    }
    if let Control::Signal(signal) = node.control {
        mast.faces = faces(graph, signal, &mast);
        let over = mast.faces.iter().filter(|f| f.over());
        // None is free where there is no arm.
        mast.free = over.map(|f| f.out).reduce(f64::min).unwrap_or(0.0);
    }
    Some(mast)
}

/// The junctions of one crossing that the way straight on from `lane` leads
/// over, from `node` on, and the road from the first to the second.
fn crossing(graph: &RoadGraph, node: NodeId, mut lane: LaneId) -> (Vec<NodeId>, Option<SegId>) {
    let (mut nodes, mut inner) = (vec![node], None);
    while nodes.len() < 3 {
        let ways = graph.lanes[lane as usize].outgoing.iter();
        let mut ways = ways.map(|&c| &graph.connections[c as usize]);
        let Some(on) = ways.find(|c| c.turn == Turn::Straight) else {
            break;
        };
        let next = &graph.lanes[on.to as usize];
        let segment = &graph.segments[next.segment as usize];
        let there = if next.forward {
            segment.to
        } else {
            segment.from
        };
        let signal = matches!(graph.nodes[there as usize].control, Control::Signal(_));
        if next.length > INSIDE || !signal || nodes.contains(&there) {
            break;
        }
        nodes.push(there);
        inner = inner.or(Some(next.segment));
        lane = on.to;
    }
    (nodes, inner)
}

fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

/// From `p` to the line from `a` to `b`.
fn from_line(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
    p.distance(a + (b - a) * t)
}
