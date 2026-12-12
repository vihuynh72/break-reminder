//! What stands on Paseo de César Chávez that OpenStreetMap does not map,
//! placed by hand from photographs on Wikimedia Commons: at the west end
//! of the Student Union West planter, where the walk along the wing's
//! curved face leaves the paseo, two steel bins in front of the concrete
//! seat walls round the planter's grasses ("Student Union on el paseo de
//! chavez.jpg", "El paseo de chavez (50017847917).jpg", and one of the bins
//! by the wing's corner in "El paseo de chavez (50017589496).jpg").
//!
//! Each is measured from the plan: the seat walls along the planting's
//! edges at its west tip, (741.2, -103.5), one along the walk and two
//! across the tip facing the paseo, and the bins 0.75 m out from the first
//! of those. Where they stand to the meter is read off the photographs by
//! eye.

use super::objects::Model;

/// Each thing: its kind, where it stands, world meters `[x, z]`, and the
/// bearing its front faces, degrees clockwise from north.
pub const PLACED: &[(Model, [f64; 2], f64)] = &[
    // Along the walk, its face to it.
    (Model::SeatWall, [742.95, -104.3], 326.6),
    // Across the tip, their faces to the paseo.
    (Model::SeatWall, [742.07, -102.63], 239.0),
    (Model::SeatWall, [743.25, -100.66], 239.0),
    (Model::SteelBin, [741.27, -102.5], 239.0),
    (Model::SteelBin, [741.58, -101.99], 239.0),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::campus::plan::{Stroke, Thing};
    use crate::world::campus::{entrances, planted::LANDINGS, point, PRECINCTS};
    use crate::world::landmarks::kit::{dir, rect};
    use bevy::math::DVec2;
    use pitstop_map::tile::inside;

    /// The car's width and a margin, m, as the planters keep it clear.
    const CAR_WAY: f64 = 2.4;

    fn outline(middle: DVec2, [l, w]: [f64; 2], bearing: f64) -> Vec<DVec2> {
        rect(middle.to_array(), [l, w], bearing)
            .into_iter()
            .map(DVec2::from)
            .collect()
    }

    /// How far `p` lies from the polygon `poly`; 0 inside it.
    fn from_polygon(p: DVec2, poly: &[DVec2]) -> f64 {
        if inside(&[poly.to_vec()], p) {
            return 0.0;
        }
        (0..poly.len())
            .map(|k| {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                p.distance(a + (b - a) * t)
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// How near the line through `path` comes to `poly`, looked at every
    /// 10 cm along it.
    fn from_path(poly: &[DVec2], path: &[DVec2]) -> f64 {
        let mut near = f64::INFINITY;
        for w in path.windows(2) {
            let n = (w[0].distance(w[1]) / 0.1).ceil().max(1.0) as usize;
            for k in 0..=n {
                let p = w[0].lerp(w[1], k as f64 / n as f64);
                near = near.min(from_polygon(p, poly));
            }
        }
        near
    }

    /// Whether the polygons `a` and `b` meet.
    fn overlap(a: &[DVec2], b: &[DVec2]) -> bool {
        let ring = |p: &[DVec2]| [p, &p[..1]].concat();
        from_path(a, &ring(b)) == 0.0 || from_path(b, &ring(a)) == 0.0
    }

    /// The car's way along the middle of every mapped walk and mall, round
    /// every gate, across every landing and walk to a door and through
    /// every mouth meets nothing placed here, as for the planters.
    #[test]
    fn the_cars_way_meets_nothing_placed_on_the_paseo() {
        let main = &PRECINCTS[0];
        let mut bad = Vec::new();
        for &(model, at, facing) in PLACED {
            let size = match model {
                Model::SeatWall => [2.2, 0.5],
                _ => [0.5, 0.5],
            };
            let p = outline(DVec2::from(at), size, facing + 90.0);
            for line in main.lines.iter().filter(|l| l.stroke == Stroke::Path) {
                let path: Vec<DVec2> = line.path.iter().map(|&q| point(q)).collect();
                if from_path(&p, &path) < CAR_WAY / 2.0 {
                    bad.push((at, "walk"));
                }
            }
            for gate in main.points.iter().filter(|q| q.thing == Thing::Gate) {
                if from_polygon(point(gate.at), &p) < CAR_WAY {
                    bad.push((at, "gate"));
                }
            }
            for &(m, [l, w], b) in LANDINGS {
                let landing = outline(point(m), [l, w].map(f64::from), f64::from(b));
                if overlap(&p, &landing) {
                    bad.push((at, "landing"));
                }
            }
            for (mouth, along, width) in entrances::mouths() {
                let inward = dir(along - 90.0);
                let way = outline(
                    mouth + inward * 5.0,
                    [14.0, width.max(CAR_WAY)],
                    along - 90.0,
                );
                if overlap(&p, &way) {
                    bad.push((at, "mouth"));
                }
            }
        }
        assert!(bad.is_empty(), "{} in the way: {bad:?}", bad.len());
    }
}
