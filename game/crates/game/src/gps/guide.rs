//! Turn-by-turn guidance from a route: the manoeuvres along it, which lanes
//! make each one, and how to say them.

use super::places::undirected;
use crate::route::{self, Leg, Line, Route, WayId, Ways};
use crate::street_names::abbreviate;
use bevy::math::DVec3;
use pitstop_map::graph::{ConnId, LaneId, RoadClass, RoadGraph, Segment, Turn};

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

/// What a manoeuvre takes the car onto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Road {
    Street,
    /// A ramp up to a freeway.
    Ramp,
    /// A ramp off a freeway.
    Exit,
    /// One side of a fork between ramps or freeways.
    Fork,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Maneuver {
    pub act: Move,
    pub road: Road,
    /// The street it turns onto, or the freeway or street a ramp leads to;
    /// empty when it has no name.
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

/// A numbered route as drivers say it: "I 280 North" is "280 North".
fn spoken(route: &str) -> &str {
    let first = route.split(';').next().unwrap_or("");
    first.trim_start_matches(|c: char| !c.is_ascii_digit())
}

/// The way a freeway along `line` is signed: 237 west and east, the others
/// north and south, which 280 is where it runs west and east.
fn signed_way(number: &str, line: &[DVec3]) -> &'static str {
    let (north, south, bearing) = match number {
        "237" => ("West", "East", 270.0_f64),
        "280" => ("North", "South", 300.0),
        _ => ("North", "South", 335.0),
    };
    let to = line[line.len() - 1] - line[0];
    let (sin, cos) = bearing.to_radians().sin_cos();
    // East is x, and north is against z.
    if to.x * sin - to.z * cos > 0.0 {
        north
    } else {
        south
    }
}

/// Where the ramps a route takes from its leg `k` on lead: the freeway and
/// the way it is signed, such as "280 North", or the street.
fn leads(segment: impl Fn(&Leg) -> usize, graph: &RoadGraph, legs: &[Leg]) -> String {
    let of = |l: &Leg| -> &Segment { &graph.segments[segment(l)] };
    let ramps = || {
        legs.iter()
            .map(of)
            .take_while(|s| s.class == RoadClass::Ramp)
    };
    let end = legs.iter().map(of).nth(ramps().count());
    match end {
        Some(s) if s.class == RoadClass::Motorway => {
            let number = spoken(&s.route).split(' ').next().unwrap_or("");
            let signs = ramps().flat_map(|r| &r.toward).map(|t| spoken(t));
            let mut signed = signs.filter(|t| t.split(' ').next() == Some(number));
            match signed.next() {
                _ if number.is_empty() => abbreviate(&s.name),
                Some(way) => way.to_string(),
                None => format!("{number} {}", signed_way(number, &s.centerline)),
            }
        }
        Some(s) if !s.name.is_empty() => abbreviate(&s.name),
        _ => ramps()
            .flat_map(|r| &r.places)
            .next()
            .map_or(String::new(), |p| abbreviate(p)),
    }
}

/// Whether connection `c` leads off to the right of `other`, from the same
/// road: by where the two are a little way on, as a fork begins with none.
fn right_of(graph: &RoadGraph, c: ConnId, other: ConnId) -> bool {
    let conn = |c: ConnId| &graph.connections[c as usize];
    let dir = heading(graph, conn(c).from, true);
    let on = |c: ConnId| route::at(&graph.lanes[conn(c).to as usize].path, 40.0).0;
    (on(c) - on(other)).dot(DVec3::new(-dir.z, 0.0, dir.x)) > 0.0
}

/// The manoeuvres along a route, ending with the arrival. Going straight on
/// along the same street or freeway, or the only way on, needs no word; a
/// ramp does, however gently it leaves. `place` is the point arrived at, for
/// which side it lies on.
pub fn maneuvers(
    graph: &RoadGraph,
    ways: &Ways,
    route: &Route,
    line: &Line,
    place: Option<DVec3>,
) -> Vec<Maneuver> {
    let segment = |w: WayId| &graph.segments[ways.list[w as usize].segment as usize];
    let name = |w: WayId| abbreviate(&segment(w).name);
    let mut out: Vec<Maneuver> = Vec::new();
    // The leg each of them leads into.
    let mut into = Vec::new();
    for k in 1..route.legs.len() {
        let (prev, leg) = (&route.legs[k - 1], &route.legs[k]);
        let Some(c) = leg.via else { continue };
        let act = act(graph, c);
        let (was, onto) = (name(prev.way), name(leg.way));
        let renamed = !was.is_empty() && !onto.is_empty() && undirected(&was) != undirected(&onto);
        let others = ways.out[prev.way as usize]
            .iter()
            .filter(|o| o.0 != leg.way);
        if act == Move::UTurn {
            // The car can turn before the road's end, so there is no need of
            // the turns down roads it comes straight back on.
            let road = |k: usize| ways.list[route.legs[k].way as usize].segment;
            let most = k.min(route.legs.len() - k);
            let back = (0..most).take_while(|j| road(k - 1 - j) == road(k + j));
            let first = k - back.count();
            while into.pop_if(|k| *k > first).is_some() {
                out.pop();
            }
            into.push(k);
            out.push(Maneuver {
                act,
                road: Road::Street,
                onto,
                at: middle(graph, line, c, line.legs[k - 1].1, line.legs[k].0),
                lanes: Vec::new(),
                side: "",
            });
            continue;
        }
        // A bend where every other way is a real turn reads as straight on.
        let bend = matches!(act, Move::SlightLeft | Move::SlightRight)
            && others
                .clone()
                .all(|o| angle(graph, o.1).abs() > 60f64.to_radians());
        let on = act == Move::Straight || bend;
        let road = match (segment(prev.way).class, segment(leg.way).class) {
            (RoadClass::Motorway, RoadClass::Ramp) => Road::Exit,
            (RoadClass::Ramp, RoadClass::Ramp) => Road::Fork,
            (_, RoadClass::Ramp) => Road::Ramp,
            (RoadClass::Motorway, RoadClass::Motorway) => {
                // On past an exit is no fork.
                let forks = |o: &(WayId, ConnId)| segment(o.0).class == RoadClass::Motorway;
                if !others.clone().any(forks) {
                    continue;
                }
                Road::Fork
            }
            _ => Road::Street,
        };
        let Some(&(_, other)) = others.clone().next() else {
            continue;
        };
        if road == Road::Street && on && !renamed {
            continue;
        }
        let (act, onto) = match (road, act) {
            (Road::Street, _) => (if on { Move::Straight } else { act }, onto),
            (_, act) => {
                let of = |l: &Leg| ways.list[l.way as usize].segment as usize;
                let side = if right_of(graph, c, other) {
                    Move::SlightRight
                } else {
                    Move::SlightLeft
                };
                let act = if act == Move::Straight { side } else { act };
                (act, leads(of, graph, &route.legs[k..]))
            }
        };
        into.push(k);
        out.push(Maneuver {
            act,
            road,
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
        road: Road::Street,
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

impl Maneuver {
    /// Which lanes make it, when they are the ones on one side.
    fn lane(&self) -> Option<String> {
        let good = self.lanes.iter().filter(|l| l.1).count();
        let all = |lanes: &[(Move, bool)]| good > 0 && lanes.iter().all(|l| l.1);
        let side = if all(&self.lanes[self.lanes.len() - good..]) {
            "right"
        } else if all(&self.lanes[..good]) {
            "left"
        } else {
            return None;
        };
        Some(match good {
            1 => format!("{side} lane"),
            n => format!("{side} {n} lanes"),
        })
    }

    /// The line under its distance: the street, or for a ramp what to do, and
    /// from which lane where there is room to say so.
    pub fn line(&self, place: &str, room: bool) -> String {
        let said = instruction(self, place);
        match (self.road, self.lane()) {
            (Road::Street, _) if self.onto.is_empty() || self.act == Move::UTurn => said,
            (Road::Street, _) => self.onto.clone(),
            (_, Some(lane)) if room => format!("{said}, {lane}"),
            _ => said,
        }
    }
}

/// The manoeuvre in words, as a navigation voice would say it.
pub fn instruction(m: &Maneuver, place: &str) -> String {
    let named = |verb: &str, to: &str| match m.onto.as_str() {
        "" => verb.to_string(),
        onto => format!("{verb} {to} {onto}"),
    };
    let left = matches!(m.act, Move::SlightLeft | Move::Left | Move::SharpLeft);
    match m.road {
        Road::Street => {}
        Road::Ramp => return named("Take the ramp", "to"),
        Road::Exit => return named("Exit", "onto"),
        Road::Fork if left => return named("Keep left", "for"),
        Road::Fork => return named("Keep right", "for"),
    }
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
        Move::UTurn => "Turn around when you can".to_string(),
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
            road: Road::Street,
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
        assert_eq!(say(Move::UTurn, "N 1st St"), "Turn around when you can");
        assert_eq!(
            instruction(&m(Move::Arrive, "", "right"), "St. James Park"),
            "Arrive at St. James Park, on the right"
        );
        assert_eq!(minutes(20.0), "1 min");
        assert_eq!(minutes(130.0), "3 min");
    }

    #[test]
    fn ramps_are_named_by_where_they_lead_however_straight_they_run() {
        let (mut graph, _) = named_city();
        let find = |graph: &RoadGraph, ends| {
            let on = |s: &Segment| (s.from, s.to) == ends;
            graph.segments.iter().position(on).unwrap()
        };
        // East along Santa Clara: up a ramp at node 5, on a freeway from 6.
        let [street, ramp, freeway] = [(4, 5), (5, 6), (6, 7)].map(|ends| find(&graph, ends));
        graph.segments[ramp].class = RoadClass::Ramp;
        graph.segments[ramp].name = String::new();
        graph.segments[ramp].toward = vec!["I 680 South".into(), "I 280 North".into()];
        graph.segments[freeway].class = RoadClass::Motorway;
        graph.segments[freeway].name = "Sinclair Freeway".into();
        graph.segments[freeway].route = "I 280".into();
        let said = |graph: &RoadGraph, to| {
            let steps = guide(graph, (4, 5), 10.0, to);
            let said = steps.iter().map(|m| instruction(m, "the park"));
            said.collect::<Vec<_>>()
        };
        assert_eq!(
            said(&graph, (6, 7)),
            ["Take the ramp to 280 North", "Arrive at the park"]
        );
        // With no sign, by the way the freeway runs, here east.
        graph.segments[ramp].toward.clear();
        assert_eq!(said(&graph, (6, 7))[0], "Take the ramp to 280 South");
        graph.segments[freeway].route = "CA 237".into();
        assert_eq!(said(&graph, (6, 7))[0], "Take the ramp to 237 East");
        // Off a freeway, down the same ramp to the street at its end.
        graph.segments[street].class = RoadClass::Motorway;
        let down = said(&graph, (6, 2));
        assert_eq!(down[0], "Exit onto S 3rd St");
        assert_eq!(down[1], "Turn left onto S 3rd St");
    }

    #[test]
    fn a_route_that_turns_round_says_so_and_no_turn_before_it() {
        let (mut graph, _) = named_city();
        let lane = |graph: &RoadGraph, (a, b)| {
            let on = |s: &&Segment| (s.from, s.to) == (a, b) || (s.from, s.to) == (b, a);
            let s = graph.segments.iter().find(on).unwrap();
            let lanes = if s.from == a {
                &s.lanes_fwd
            } else {
                &s.lanes_back
            };
            lanes[0]
        };
        // East from node 4 the only way on is to node 6 and back.
        let [first, second, back] = [(4, 5), (5, 6), (6, 5)].map(|ends| lane(&graph, ends));
        let on = |graph: &RoadGraph, from: LaneId, to: LaneId| {
            let mut ways = graph.lanes[from as usize].outgoing.iter().copied();
            ways.find(|&c| graph.connections[c as usize].to == to)
                .unwrap()
        };
        let straight = on(&graph, first, second);
        graph.lanes[first as usize].outgoing = vec![straight];
        let turn = graph.lanes[second as usize].outgoing[0];
        graph.lanes[second as usize].outgoing = vec![turn];
        graph.connections[turn as usize].to = back;
        graph.connections[turn as usize].turn = Turn::UTurn;
        let other = graph.lanes[second as usize].segment;
        graph.segments[other as usize].name = "Bayview Court".into();
        let steps = guide(&graph, (4, 5), 10.0, (4, 8));
        assert_eq!(steps[0].act, Move::UTurn);
        assert_eq!(steps[0].line("", true), "Turn around when you can");
        // After it, the way back is told as ever.
        let acts: Vec<Move> = steps.iter().map(|m| m.act).collect();
        assert!(acts.contains(&Move::Left), "{acts:?}");
        assert_eq!(acts.iter().filter(|a| **a == Move::UTurn).count(), 1);
    }

    #[test]
    fn a_ramps_lane_is_told_where_there_is_room() {
        let lanes = |good: &[bool]| good.iter().map(|&g| (Move::Straight, g)).collect();
        let m = |road, good: &[bool]| Maneuver {
            act: Move::SlightRight,
            road,
            onto: "S 7th St".into(),
            at: 0.0,
            lanes: lanes(good),
            side: "",
        };
        let exit = m(Road::Exit, &[false, false, true]);
        assert_eq!(exit.line("", true), "Exit onto S 7th St, right lane");
        assert_eq!(exit.line("", false), "Exit onto S 7th St");
        let two = m(Road::Fork, &[true, true, false]);
        assert_eq!(two.line("", true), "Keep right for S 7th St, left 2 lanes");
        assert_eq!(m(Road::Exit, &[]).line("", true), "Exit onto S 7th St");
        assert_eq!(m(Road::Street, &[false, true]).line("", true), "S 7th St");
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
