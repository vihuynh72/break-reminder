//! Navigation: places to drive to, routes there and guidance along them.

mod guide;
pub mod places;

use crate::route::{self, Line, Route, WayId, Ways};
use bevy::math::{DVec2, DVec3};
use guide::Maneuver;
use pitstop_map::{graph::RoadGraph, index::LaneIndex};
use places::Target;
use std::collections::HashSet;

/// Off the route this far, m, for this long, s, plans a new one.
const OFF_ROUTE: f64 = 12.0;
const OFF_FOR: f64 = 0.6;
/// Without a route, how often to try again, s.
const RETRY: f64 = 2.0;
/// This close to the end of the route counts as there, m.
const ARRIVE: f64 = 20.0;

pub struct Trip {
    pub name: String,
    goals: Vec<(WayId, f64)>,
    /// Where the beam and the map's pin stand: where the route ends, on
    /// the street, rather than inside a building or the middle of a park.
    pub point: DVec3,
    /// The place itself when it lies off the road, to say which side.
    beside: Option<DVec3>,
    pub plan: Option<Plan>,
    /// When the car left the route, and when the route was last planned.
    off: Option<f64>,
    planned: f64,
}

/// A route, drawn out and told as manoeuvres, and how far along it the car is.
pub struct Plan {
    pub route: Route,
    pub line: Line,
    pub steps: Vec<Maneuver>,
    pub done: f64,
}

impl Plan {
    /// Meters and seconds still to go.
    pub fn left(&self) -> (f64, f64) {
        let meters = (self.line.length() - self.done).max(0.0);
        (
            meters,
            self.route.time * meters / self.line.length().max(1.0),
        )
    }
}

/// Where the car is on its route.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Follow {
    On,
    /// Off the route long enough to plan another.
    Lost,
    Arrived,
}

impl Trip {
    pub fn new(graph: &RoadGraph, ways: &Ways, name: &str, target: &Target, now: f64) -> Self {
        let (goals, point) = goals(graph, ways, target);
        Trip {
            name: name.to_string(),
            goals,
            point,
            beside: matches!(target, Target::Point(_)).then_some(point),
            plan: None,
            off: None,
            planned: now,
        }
    }

    /// Follows the car at `pos` moving at `vel`, on `way` when it is on a
    /// lane: how far along the route it has come, or whether it left it or
    /// arrived. Near the route, or on a road it takes a few lanes over, is
    /// on it, unless heading back down it.
    pub fn follow(&mut self, pos: DVec3, vel: DVec3, way: Option<WayId>, now: f64) -> Follow {
        let Some(plan) = &mut self.plan else {
            return if now - self.planned > RETRY {
                Follow::Lost
            } else {
                Follow::On
            };
        };
        let along = plan.line.locate(pos, plan.done - 30.0, plan.done + 200.0);
        let leg = plan.line.legs.iter().position(|l| l.1 >= plan.done);
        let leg = leg.unwrap_or(plan.line.legs.len() - 1);
        let legs = &plan.route.legs[leg.saturating_sub(1)..(leg + 2).min(plan.route.legs.len())];
        let on = along.filter(|&(s, d)| {
            let dir = plan.line.at(s + 2.0) - plan.line.at(s - 2.0);
            let back = dir.dot(vel) < 0.0 && vel.length() > 2.0;
            let beside = d < 2.0 * OFF_ROUTE && legs.iter().any(|l| Some(l.way) == way);
            (d < OFF_ROUTE || beside) && !back
        });
        match on {
            Some((s, _)) => {
                plan.done = s;
                self.off = None;
            }
            None if now - *self.off.get_or_insert(now) > OFF_FOR => return Follow::Lost,
            None => {}
        }
        if plan.line.length() - plan.done < ARRIVE {
            return Follow::Arrived;
        }
        Follow::On
    }

    /// Plans from `pos` facing `yaw`.
    pub fn replan(
        &mut self,
        graph: &RoadGraph,
        ways: &Ways,
        lanes: &LaneIndex,
        (pos, yaw): (DVec3, f64),
        now: f64,
    ) {
        self.planned = now;
        self.off = None;
        let start = lanes.nearest(pos, yaw);
        let route = start.and_then(|(lane, along)| {
            route::plan(graph, ways, (lane, f64::from(along)), &self.goals)
        });
        self.plan = route.map(|route| {
            let line = Line::new(graph, &route);
            let steps = guide::maneuvers(graph, ways, &route, &line, self.beside);
            self.point = *line.points.last().unwrap();
            Plan {
                route,
                line,
                steps,
                done: 0.0,
            }
        });
    }
}

/// Where routes to a target may end, as ways and meters along them, and the
/// ground point the target stands for.
fn goals(graph: &RoadGraph, ways: &Ways, target: &Target) -> (Vec<(WayId, f64)>, DVec3) {
    let all = ways.list.iter().enumerate().map(|(k, w)| (k as WayId, w));
    match target {
        // Onto the street, a little way in.
        Target::Street(segments) => {
            let on: HashSet<_> = segments.iter().collect();
            let goals: Vec<_> = all
                .filter(|(_, w)| on.contains(&w.segment))
                .map(|(k, w)| (k, (w.length / 2.0).min(30.0)))
                .collect();
            let point = goals.first().map_or(DVec3::ZERO, |&(k, a)| {
                route::at(
                    &graph.lanes[ways.list[k as usize].lanes[0] as usize].path,
                    a,
                )
                .0
            });
            (goals, point)
        }
        // Up to the intersection from any side.
        Target::Node(node) => {
            let into = |w: &route::Way| {
                let s = &graph.segments[w.segment as usize];
                (if w.forward { s.to } else { s.from }) == *node
            };
            let goals = all
                .filter(|(_, w)| into(w))
                .map(|(k, w)| (k, w.length))
                .collect();
            (goals, graph.nodes[*node as usize].pos)
        }
        // The nearest stretches of road, any of which will do.
        Target::Point(p) => {
            let near: Vec<(WayId, f64, f64, f64)> = all
                .map(|(k, w)| {
                    let (along, d, y) = closest(&graph.lanes[w.lanes[0] as usize].path, *p);
                    (k, along, d, y)
                })
                .collect();
            let best = near.iter().map(|n| n.2).fold(f64::INFINITY, f64::min);
            let y = near.iter().find(|n| n.2 == best).map_or(0.0, |n| n.3);
            let goals = near
                .into_iter()
                .filter(|n| n.2 < best + 40.0)
                .map(|n| (n.0, n.1))
                .collect();
            (goals, DVec3::new(p.x, y, p.y))
        }
    }
}

/// The point of `path` nearest `p` on the ground: meters along, meters
/// away, and its height.
fn closest(path: &[DVec3], p: DVec2) -> (f64, f64, f64) {
    let mut best = (0.0, f64::INFINITY, 0.0);
    let mut s = 0.0;
    for w in path.windows(2) {
        let (a, b) = (DVec2::new(w[0].x, w[0].z), DVec2::new(w[1].x, w[1].z));
        let len = a.distance(b);
        let t = ((p - a).dot(b - a) / (len * len).max(1e-9)).clamp(0.0, 1.0);
        let d = p.distance(a.lerp(b, t));
        if d < best.1 {
            best = (s + t * len, d, w[0].y + (w[1].y - w[0].y) * t);
        }
        s += len;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::places::tests::named_city;
    use super::*;
    use std::f64::consts::{FRAC_PI_2, PI};

    /// Walks the car along the route in steps of `step` meters, `dt`
    /// seconds apart, from `from` meters on, until it is no longer on it.
    fn drive(trip: &mut Trip, from: f64, step: f64, t: &mut f64) -> Follow {
        let mut s = from;
        loop {
            let line = &trip.plan.as_ref().unwrap().line;
            let (p, q) = (line.at(s), line.at(s + 1.0));
            *t += 0.5;
            match trip.follow(p, (q - p) * 10.0, None, *t) {
                Follow::On => s += step,
                other => return other,
            }
        }
    }

    #[test]
    fn follows_the_car_plans_again_when_it_leaves_and_arrives() {
        let (graph, _) = named_city();
        let (ways, lanes) = (Ways::new(&graph), LaneIndex::new(&graph));
        // From the top street, heading east, to the far corner, node 15.
        let mut trip = Trip::new(&graph, &ways, "There", &Target::Node(15), 0.0);
        let start = DVec3::new(-150.0, 0.0, -180.0 + 1.65);
        trip.replan(&graph, &ways, &lanes, (start, -FRAC_PI_2), 0.0);
        let mut t = 0.0;
        let plan = trip.plan.as_ref().unwrap();
        assert_eq!(plan.steps.last().unwrap().act, guide::Move::Arrive);

        // Along the line it stays on the route, however long it takes.
        let ahead = plan.line.at(50.0);
        let east = DVec3::X * 10.0;
        assert_eq!(trip.follow(ahead, east, None, 1.0), Follow::On);
        assert_eq!(trip.follow(ahead, east, None, 9.0), Follow::On);
        assert!((trip.plan.as_ref().unwrap().done - 50.0).abs() < 0.5);

        // Turned off down a side street: lost once off it long enough.
        let away = ahead + DVec3::new(0.0, 0.0, 40.0);
        let south = DVec3::Z * 10.0;
        assert_eq!(trip.follow(away, south, None, 10.0), Follow::On);
        assert_eq!(trip.follow(away, south, None, 10.7), Follow::Lost);
        // Planned again from there, heading south: the new route starts on
        // the street the car is on, takes only connections the map has, and
        // still ends at node 15.
        trip.replan(&graph, &ways, &lanes, (away, PI), 10.7);
        let plan = trip.plan.as_ref().unwrap();
        let (lane, _) = lanes.nearest(away, PI).unwrap();
        assert_eq!(plan.route.legs[0].way, ways.of_lane[lane as usize].unwrap());
        for pair in plan.route.legs.windows(2) {
            let c = &graph.connections[pair[1].via.unwrap() as usize];
            assert!(ways.list[pair[0].way as usize].lanes.contains(&c.from));
            assert!(ways.list[pair[1].way as usize].lanes.contains(&c.to));
        }
        let end = *plan.line.points.last().unwrap();
        assert!(
            end.with_y(0.0).distance(graph.nodes[15].pos) < 12.0,
            "{end}"
        );

        // Heading back down the route is leaving it too.
        let (on, behind) = (plan.line.at(30.0), plan.line.at(20.0));
        assert_eq!(trip.follow(on, behind - on, None, 11.0), Follow::On);
        assert_eq!(trip.follow(on, behind - on, None, 11.7), Follow::Lost);

        // Driven to the end, it arrives.
        trip.replan(&graph, &ways, &lanes, (start, -FRAC_PI_2), 12.0);
        assert_eq!(drive(&mut trip, 0.0, 10.0, &mut t), Follow::Arrived);
    }
}
