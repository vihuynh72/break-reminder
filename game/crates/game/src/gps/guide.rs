//! Turn-by-turn guidance from a route: the manoeuvres along it, which lanes
//! make each one, and how to say them.

use super::places::undirected;
use crate::route::{self, Line, Route, WayId, Ways};
use crate::street_names::abbreviate;
use bevy::math::DVec3;
use pitstop_map::graph::{ConnId, LaneId, RoadGraph, Turn};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Move {
    Straight,
    SlightLeft,
    Left,
    SharpLeft,
    SlightRight,
    Right,
    SharpRight,
    UTurn,
    Arrive,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Maneuver {
    pub act: Move,
    /// The street it turns onto; empty when it has no name.
    pub onto: String,
    /// Meters along the route's line where it happens.
    pub at: f64,
    /// The lanes coming up to it, left to right: what each does and whether
    /// it makes this move. Empty unless some lanes do and some do not.
    pub lanes: Vec<(Move, bool)>,
    /// For arriving: "left" or "right" when the place lies to that side.
    pub side: &'static str,
}

/// The direction of a lane's path at its start or end, on the ground.
fn heading(graph: &RoadGraph, lane: LaneId, end: bool) -> DVec3 {
    let l = &graph.lanes[lane as usize];
    let s = if end { f64::from(l.length) - 0.5 } else { 0.5 };
    route::at(&l.path, s).1.with_y(0.0).normalize_or_zero()
}

/// The angle a connection turns through, rad; positive turns left.
fn angle(graph: &RoadGraph, c: ConnId) -> f64 {
    let conn = &graph.connections[c as usize];
    let (a, b) = (
        heading(graph, conn.from, true),
        heading(graph, conn.to, false),
    );
    // East to north is a left turn and has a negative cross: z points south.
    (-(a.x * b.z - a.z * b.x)).atan2(a.dot(b))
}

/// The move a connection makes, from the angle it turns through.
pub fn act(graph: &RoadGraph, c: ConnId) -> Move {
    if graph.connections[c as usize].turn == Turn::UTurn {
        return Move::UTurn;
    }
    let a = angle(graph, c);
    let [slight, turn, sharp] = if a > 0.0 {
        [Move::SlightLeft, Move::Left, Move::SharpLeft]
    } else {
        [Move::SlightRight, Move::Right, Move::SharpRight]
    };
    match a.abs().to_degrees() {
        d if d < 25.0 => Move::Straight,
        d if d < 60.0 => slight,
        d if d < 140.0 => turn,
        d if d < 165.0 => sharp,
        _ => Move::UTurn,
    }
}

/// The manoeuvres along a route, ending with the arrival. Going straight on
/// along the same street, or the only way on, needs no word. `place` is the
/// point arrived at, for which side it lies on.
pub fn maneuvers(
    graph: &RoadGraph,
    ways: &Ways,
    route: &Route,
    line: &Line,
    place: Option<DVec3>,
) -> Vec<Maneuver> {
    let name = |w: WayId| abbreviate(&graph.segments[ways.list[w as usize].segment as usize].name);
    let mut out = Vec::new();
    for k in 1..route.legs.len() {
        let (prev, leg) = (&route.legs[k - 1], &route.legs[k]);
        let Some(c) = leg.via else { continue };
        let act = act(graph, c);
        let (was, onto) = (name(prev.way), name(leg.way));
        let renamed = !was.is_empty() && !onto.is_empty() && undirected(&was) != undirected(&onto);
        let others = ways.out[prev.way as usize]
            .iter()
            .filter(|o| o.0 != leg.way);
        // A bend where every other way is a real turn reads as straight on.
        let bend = matches!(act, Move::SlightLeft | Move::SlightRight)
            && others
                .clone()
                .all(|o| angle(graph, o.1).abs() > 60f64.to_radians());
        let on = act == Move::Straight || bend;
        if (on && !renamed) || others.count() == 0 {
            continue;
        }
        out.push(Maneuver {
            act: if on { Move::Straight } else { act },
            onto,
            at: middle(graph, line, c, line.legs[k - 1].1, line.legs[k].0),
            lanes: lanes(graph, ways, prev.way, leg.way, act),
            side: "",
        });
    }
    let side = place.and_then(|p| {
        let n = line.points.len();
        let (end, before) = (line.points[n - 1], line.points[n.saturating_sub(2)]);
        let dir = (end - before).with_y(0.0).normalize_or_zero();
        let off = (p - end).with_y(0.0).dot(DVec3::new(-dir.z, 0.0, dir.x));
        (off.abs() > 4.0).then_some(if off > 0.0 { "right" } else { "left" })
    });
    out.push(Maneuver {
        act: Move::Arrive,
        onto: String::new(),
        at: line.length(),
        lanes: Vec::new(),
        side: side.unwrap_or(""),
    });
    out
}

/// Meters along the line, between `from` and `to`, where it passes nearest
/// the middle of the intersection of connection `c`: where a driver counts
/// to, and where the mini-map counts to its cross street.
fn middle(graph: &RoadGraph, line: &Line, c: ConnId, from: f64, to: f64) -> f64 {
    let node = graph.nodes[graph.connections[c as usize].node as usize].pos;
    line.locate(node, from, to)
        .map_or((from + to) / 2.0, |(s, _)| s)
}

/// The lanes of `from`, left to right at its end: what each does, and
/// whether it leads onto `to` with `act`.
fn lanes(
    graph: &RoadGraph,
    ways: &Ways,
    from: WayId,
    to: WayId,
    wanted: Move,
) -> Vec<(Move, bool)> {
    let lanes = &ways.list[from as usize].lanes;
    let Some(&first) = lanes.first() else {
        return Vec::new();
    };
    let end = |l: LaneId| *graph.lanes[l as usize].path.last().unwrap();
    let dir = heading(graph, first, true);
    let right = DVec3::new(-dir.z, 0.0, dir.x);
    let mut order: Vec<LaneId> = lanes.clone();
    order.sort_by(|&a, &b| {
        (end(a) - end(first))
            .dot(right)
            .total_cmp(&(end(b) - end(first)).dot(right))
    });
    let hint: Vec<(Move, bool)> = order
        .iter()
        .map(|&l| {
            let out = &graph.lanes[l as usize].outgoing;
            let goes = |c: &ConnId| ways.of_lane[graph.connections[*c as usize].to as usize];
            if out.iter().any(|c| goes(c) == Some(to)) {
                return (wanted, true);
            }
            let own = out
                .iter()
                .filter(|c| goes(c).is_some())
                .min_by(|&&a, &&b| angle(graph, a).abs().total_cmp(&angle(graph, b).abs()))
                .map_or(Move::Straight, |&c| act(graph, c));
            (own, false)
        })
        .collect();
    let makes = hint.iter().filter(|h| h.1).count();
    if makes == 0 || makes == hint.len() {
        return Vec::new();
    }
    hint
}

/// The manoeuvre in words, as a navigation voice would say it.
pub fn instruction(m: &Maneuver, place: &str) -> String {
    let onto = |verb: &str| {
        if m.onto.is_empty() {
            verb.to_string()
        } else {
            format!("{verb} onto {}", m.onto)
        }
    };
    match m.act {
        Move::Straight => onto("Continue"),
        Move::SlightLeft => onto("Bear left"),
        Move::SlightRight => onto("Bear right"),
        Move::Left => onto("Turn left"),
        Move::Right => onto("Turn right"),
        Move::SharpLeft => onto("Sharp left"),
        Move::SharpRight => onto("Sharp right"),
        Move::UTurn => "Make a U-turn".to_string(),
        Move::Arrive if m.side.is_empty() => format!("Arrive at {place}"),
        Move::Arrive => format!("Arrive at {place}, on the {}", m.side),
    }
}

/// Time to go as a driver reads it: whole minutes, at least one.
pub fn minutes(seconds: f64) -> String {
    format!("{} min", (seconds / 60.0).ceil().max(1.0))
}

#[cfg(test)]
mod tests {
    use super::super::places::tests::named_city;
    use super::*;
    use crate::route::{plan, Ways};

    /// A route on the named grid from `along` meters into the way from node
    /// `a` to `b` to 50 m into the way from `c` to `d`, and its manoeuvres.
    fn guide(
        graph: &RoadGraph,
        (a, b): (u32, u32),
        along: f64,
        (c, d): (u32, u32),
    ) -> Vec<Maneuver> {
        let ways = Ways::new(graph);
        let way = |a: u32, b: u32| {
            ways.list
                .iter()
                .position(|w| {
                    let s = &graph.segments[w.segment as usize];
                    (s.from, s.to) == if w.forward { (a, b) } else { (b, a) }
                })
                .unwrap() as WayId
        };
        let start = ways.list[way(a, b) as usize].lanes[0];
        let route = plan(graph, &ways, (start, along), &[(way(c, d), 50.0)]).unwrap();
        let line = Line::new(graph, &route);
        maneuvers(graph, &ways, &route, &line, None)
    }

    #[test]
    fn says_each_turn_and_nothing_between() {
        let (graph, _) = named_city();
        // East along Santa Clara (row 1) from node 4, then left up 3rd St
        // (column 2) from node 6 to node 2.
        let steps = guide(&graph, (4, 5), 10.0, (6, 2));
        let said: Vec<String> = steps.iter().map(|m| instruction(m, "the museum")).collect();
        assert_eq!(said, ["Turn left onto S 3rd St", "Arrive at the museum"]);
        // The turn counts to the middle of the intersection after the second
        // way: about 94 + 16 + 104 + 8 m on.
        assert!((steps[0].at - 222.0).abs() < 2.0, "{}", steps[0].at);
        assert!(steps[0].lanes.is_empty());

        // Right, then left: east on San Fernando (row 2) to 2nd St, south
        // to San Carlos, east again.
        let steps = guide(&graph, (8, 9), 10.0, (13, 14));
        let acts: Vec<Move> = steps.iter().map(|m| m.act).collect();
        assert_eq!(acts[acts.len() - 1], Move::Arrive);
        assert!(
            acts.contains(&Move::Right) && acts.contains(&Move::Left),
            "{acts:?}"
        );
    }

    #[test]
    fn words_for_every_move() {
        let m = |act, onto: &str, side| Maneuver {
            act,
            onto: onto.into(),
            at: 0.0,
            lanes: Vec::new(),
            side,
        };
        let say = |act, onto| instruction(&m(act, onto, ""), "");
        assert_eq!(
            say(Move::Left, "W Santa Clara St"),
            "Turn left onto W Santa Clara St"
        );
        assert_eq!(say(Move::Right, ""), "Turn right");
        assert_eq!(
            say(Move::SlightRight, "The Alameda"),
            "Bear right onto The Alameda"
        );
        assert_eq!(say(Move::SharpLeft, "N 1st St"), "Sharp left onto N 1st St");
        assert_eq!(say(Move::Straight, "Park Ave"), "Continue onto Park Ave");
        assert_eq!(say(Move::UTurn, "N 1st St"), "Make a U-turn");
        assert_eq!(
            instruction(&m(Move::Arrive, "", "right"), "St. James Park"),
            "Arrive at St. James Park, on the right"
        );
        assert_eq!(minutes(20.0), "1 min");
        assert_eq!(minutes(130.0), "3 min");
    }

    #[test]
    fn hints_the_lanes_that_make_the_turn() {
        let (mut graph, _) = named_city();
        // A second eastbound lane into node 5 on its curb side that only
        // turns right.
        let s = graph
            .segments
            .iter()
            .position(|s| (s.from, s.to) == (4, 5))
            .unwrap();
        let inner = graph.segments[s].lanes_fwd[0];
        let mut outer = graph.lanes[inner as usize].clone();
        outer.path.iter_mut().for_each(|p| p.z += 3.3);
        outer.index = 1;
        let id = graph.lanes.len() as LaneId;
        let right = outer
            .outgoing
            .iter()
            .copied()
            .find(|&c| graph.connections[c as usize].turn == Turn::Right)
            .unwrap();
        let mut conn = graph.connections[right as usize].clone();
        conn.from = id;
        outer.outgoing = vec![graph.connections.len() as ConnId];
        graph.connections.push(conn);
        graph.lanes.push(outer);
        graph.segments[s].lanes_fwd.push(id);
        // Left at node 5 onto 1st St northbound: only the inner lane can.
        let steps = guide(&graph, (4, 5), 10.0, (5, 1));
        assert_eq!(steps[0].act, Move::Left);
        assert_eq!(steps[0].lanes, [(Move::Left, true), (Move::Right, false)]);
    }
}
