//! Places on lanes: where to put the car, where to park, which way to go on.

use bevy::math::DVec3;
use pitstop_map::graph::{Connection, Lane, LaneId, LaneKind, RoadGraph, Turn};

/// Parking keeps this far from either end of a lane, m.
const CLEAR: f64 = 10.0;
/// A parked car's side stays this far from the curb, m.
const CURB_GAP: f64 = 0.3;

/// The point `s` meters along `path` and the direction of travel there,
/// clamped to the ends.
pub fn at(path: &[DVec3], s: f64) -> (DVec3, DVec3) {
    let mut left = s.max(0.0);
    let mut end = (path[0], DVec3::NEG_Z);
    for w in path.windows(2) {
        let piece = w[0].distance(w[1]);
        if piece == 0.0 {
            continue;
        }
        let dir = (w[1] - w[0]) / piece;
        if left <= piece {
            return (w[0] + dir * left, dir);
        }
        left -= piece;
        end = (w[1], dir);
    }
    end
}

/// Yaw of a direction: 0 faces −Z, positive turns left.
pub fn yaw_of(dir: DVec3) -> f64 {
    (-dir.x).atan2(-dir.z)
}

/// The way on at the end of `lane`, by direction: `pick` 0 is straight on,
/// then right, then left, round again. A U-turn only when nothing else goes.
pub fn next(graph: &RoadGraph, lane: LaneId, pick: usize) -> Option<&Connection> {
    let conns = || {
        let outgoing = &graph.lanes[lane as usize].outgoing;
        outgoing.iter().map(|&c| &graph.connections[c as usize])
    };
    let ways: Vec<&Connection> = [Turn::Straight, Turn::Right, Turn::Left]
        .into_iter()
        .filter_map(|turn| conns().find(|c| c.turn == turn))
        .collect();
    match ways.len() {
        0 => conns().next(),
        n => Some(ways[pick % n]),
    }
}

/// A place to park about `ahead` meters down the road from `along` on `lane`,
/// going straight on at junctions: the ground point and yaw for a car
/// `half_width` wide at the right-hand curb, clear of the intersections.
pub fn curb_spot(
    graph: &RoadGraph,
    mut lane: LaneId,
    along: f64,
    ahead: f64,
    half_width: f64,
) -> (DVec3, f64) {
    let mut s = along + ahead;
    for _ in 0..20 {
        let length = f64::from(graph.lanes[lane as usize].length);
        match next(graph, lane, 0) {
            Some(conn) if s > length - CLEAR => {
                s = (s - length).max(CLEAR);
                lane = conn.to;
            }
            _ => break,
        }
    }
    let l = &graph.lanes[lane as usize];
    let segment = &graph.segments[l.segment as usize];
    let side = if l.forward {
        &segment.lanes_fwd
    } else {
        &segment.lanes_back
    };
    let length = f64::from(l.length);
    let s = s.clamp(CLEAR.min(length / 2.0), (length - CLEAR).max(length / 2.0));
    // The rightmost lane going this way. One-way streets have lanes, such
    // as parking, on both sides of the centerline, so the order says nothing.
    let along = |o: &Lane| at(&o.path, s * f64::from(o.length) / length.max(1e-9));
    let (here, ahead) = at(&l.path, s);
    let right_of_here = |o: &&Lane| (along(o).0 - here).dot(DVec3::new(-ahead.z, 0.0, ahead.x));
    let outer = side
        .iter()
        .map(|&k| &graph.lanes[k as usize])
        .max_by(|a, b| right_of_here(a).total_cmp(&right_of_here(b)))
        .unwrap_or(l);
    let (p, dir) = along(outer);
    let right = DVec3::new(-dir.z, 0.0, dir.x);
    let shift = match outer.kind {
        LaneKind::Parking => 0.0,
        _ => (f64::from(outer.width) / 2.0 - half_width - CURB_GAP).max(0.0),
    };
    (p + right * shift, yaw_of(dir))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::fixtures::grid_city;
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn walks_paths_and_finds_curbs() {
        let path = [
            DVec3::ZERO,
            DVec3::new(0.0, 0.0, -10.0),
            DVec3::new(-5.0, 0.0, -10.0),
        ];
        assert_eq!(at(&path, 4.0), (DVec3::new(0.0, 0.0, -4.0), DVec3::NEG_Z));
        assert_eq!(
            at(&path, 12.0),
            (DVec3::new(-2.0, 0.0, -10.0), DVec3::NEG_X)
        );
        assert_eq!(at(&path, 99.0).0, path[2]);
        assert_eq!(yaw_of(DVec3::NEG_Z), 0.0);
        assert!((yaw_of(DVec3::NEG_X) - FRAC_PI_2).abs() < 1e-12);

        // The first street runs east with one 3.3 m lane each way, 104 m long.
        let graph = grid_city(3);
        let lane = graph.segments[0].lanes_fwd[0];
        let path = &graph.lanes[lane as usize].path;
        let (spot, yaw) = curb_spot(&graph, lane, 10.0, 60.0, 0.9);
        assert!((yaw + FRAC_PI_2).abs() < 1e-9, "{yaw}");
        assert!((spot.x - (path[0].x + 70.0)).abs() < 1e-9, "{spot}");
        // Half a meter right of the lane's middle: 0.3 m from the curb.
        assert!((spot.z - (path[0].z + 0.45)).abs() < 1e-6, "{spot}");

        // Past the end it carries on along the next street, clear of the junction.
        let (spot, _) = curb_spot(&graph, lane, 90.0, 60.0, 0.9);
        let after = &graph.lanes[next(&graph, lane, 0).unwrap().to as usize].path;
        assert!(spot.x > after[0].x + 9.0 && (spot.z - after[0].z - 0.45).abs() < 1e-6);

        // Ways on vary by direction: east into node 5, where four streets meet.
        let into = graph.segments.iter().find(|s| (s.from, s.to) == (4, 5));
        let east = into.unwrap().lanes_fwd[0];
        let turn = |pick| next(&graph, east, pick).unwrap().turn;
        assert_eq!(
            [turn(0), turn(1), turn(2), turn(3)],
            [Turn::Straight, Turn::Right, Turn::Left, Turn::Straight]
        );

        // A parking lane listed last but lying left of the drive lane, as on
        // one-way streets, is not the curb.
        let mut graph = grid_city(1);
        let mut left = graph.lanes[lane as usize].clone();
        left.kind = LaneKind::Parking;
        left.path.iter_mut().for_each(|p| p.z -= 2.85);
        graph.lanes.push(left);
        let id = graph.lanes.len() as LaneId - 1;
        graph.segments[0].lanes_fwd.push(id);
        let (spot, _) = curb_spot(&graph, lane, 10.0, 60.0, 0.9);
        let path = &graph.lanes[lane as usize].path;
        assert!((spot.z - (path[0].z + 0.45)).abs() < 1e-6, "{spot}");
    }
}
