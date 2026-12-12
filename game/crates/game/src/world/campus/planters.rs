//! Raised planters round the shrubs that stand on the campus's open paving:
//! a low concrete wall round a bed of bark mulch the shrubs grow from, as
//! photographs show them along Paseo de César Chávez. Where they stand is
//! `planted.py`'s.

use super::planted::PLANTERS;
use super::Lot;
use crate::world::landmarks::kit::{dir, rect, Finish};

/// The steps' and low walls' concrete, and bark mulch.
const CONCRETE: Finish = Finish::Paint(0xa9a69f, 0.9, 0.0);
const MULCH: Finish = Finish::Paint(0x4a3526, 0.95, 0.0);
/// The wall's height and thickness, and the mulch's height inside it, m:
/// a seat's height.
const WALL: [f64; 2] = [0.45, 0.25];
const MULCH_TOP: f64 = 0.38;

pub fn build(lot: &mut Lot) {
    for &(middle, [length, width], bearing) in PLANTERS {
        if !lot.owns(middle) {
            continue;
        }
        let [l, w, b] = [length, width, bearing].map(f64::from);
        let [height, thick] = WALL;
        let mut kit = lot.kit(middle);
        let k = &mut kit.body;
        let along = dir(b);
        let across = dir(b + 90.0);
        // Two long walls, and two short ones between them.
        for side in [-1.0, 1.0] {
            let long = (across * side * (w - thick) / 2.0).to_array();
            k.extrude(&rect(long, [l, thick], b), 0.0, height, CONCRETE, CONCRETE);
            let short = (along * side * (l - thick) / 2.0).to_array();
            k.extrude(
                &rect(short, [thick, w - 2.0 * thick], b),
                0.0,
                height,
                CONCRETE,
                CONCRETE,
            );
        }
        let bed = rect([0.0, 0.0], [l - 2.0 * thick, w - 2.0 * thick], b);
        k.extrude(&bed, 0.0, MULCH_TOP, CONCRETE, MULCH);
        kit.solid(&rect([0.0, 0.0], [l, w], b));
        lot.keep(kit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::campus::banks::BANKS;
    use crate::world::campus::plan::{Stroke, Thing};
    use crate::world::campus::{entrances, point, PRECINCTS};
    use bevy::math::DVec2;
    use pitstop_map::tile::inside;

    /// The car's width and a margin, m; between a planter and another
    /// solid, a gap under the first reads as one and the car passes one of
    /// the second, m.
    const CAR_WAY: f64 = 2.4;
    const POCKET: [f64; 2] = [0.5, 3.0];

    fn outline(middle: DVec2, [l, w]: [f64; 2], bearing: f64) -> Vec<DVec2> {
        rect(middle.to_array(), [l, w], bearing)
            .into_iter()
            .map(DVec2::from)
            .collect()
    }

    /// The planters' outlines, then the banks' (`banks.rs`), each whole:
    /// its toe, then its top back.
    fn solids() -> Vec<Vec<DVec2>> {
        let banks = BANKS.iter().map(|bank| {
            let toe = bank.iter().map(|&(toe, _)| point(toe));
            toe.chain(bank.iter().rev().map(|&(_, top)| point(top)))
                .collect()
        });
        PLANTERS
            .iter()
            .map(|&(m, [l, w], b)| outline(point(m), [l, w].map(f64::from), f64::from(b)))
            .chain(banks)
            .collect()
    }

    fn to_segment(p: DVec2, a: DVec2, b: DVec2) -> f64 {
        let d = b - a;
        p.distance(a + d * ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0))
    }

    fn segments(a: DVec2, b: DVec2, c: DVec2, d: DVec2) -> f64 {
        let side = |p: DVec2, q: DVec2, r: DVec2| (q - p).perp_dot(r - p);
        if side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0 {
            return 0.0;
        }
        [
            to_segment(a, c, d),
            to_segment(b, c, d),
            to_segment(c, a, b),
            to_segment(d, a, b),
        ]
        .into_iter()
        .fold(f64::INFINITY, f64::min)
    }

    /// How far the polygon `p` is from the polyline `path`; 0 where they
    /// meet.
    fn from_path(p: &[DVec2], path: &[DVec2]) -> f64 {
        if path.iter().any(|&q| inside(&[p.to_vec()], q)) {
            return 0.0;
        }
        let n = p.len();
        path.windows(2)
            .flat_map(|w| (0..n).map(move |k| segments(p[k], p[(k + 1) % n], w[0], w[1])))
            .fold(f64::INFINITY, f64::min)
    }

    /// How far apart the polygons `p` and `q` are; 0 where they meet.
    fn apart(p: &[DVec2], q: &[DVec2]) -> f64 {
        let mut ring = q.to_vec();
        ring.push(q[0]);
        if q.iter().any(|&v| inside(&[p.to_vec()], v)) {
            return 0.0;
        }
        from_path(p, &ring)
    }

    #[test]
    fn planters_stand_on_the_main_grounds_with_room_inside() {
        let ring: Vec<_> = PRECINCTS[0].outline.iter().map(|&p| point(p)).collect();
        for &(middle, [l, w], _) in PLANTERS {
            assert!(inside(std::slice::from_ref(&ring), point(middle)));
            // Wider than its two walls, and no bigger than a plaza's.
            let inner = 2.0 * WALL[1] as f32;
            assert!(l > inner && w > inner && l < 30.0 && w < 30.0, "{middle:?}");
        }
    }

    /// The car's way along the middle of every mapped walk and mall of
    /// every precinct, through every gate, across every landing and walk to
    /// a door and through every mouth, as wide as the car and a margin,
    /// meets no planter or bank.
    #[test]
    fn the_cars_way_meets_no_planter() {
        let mut bad = Vec::new();
        for (p, plan) in solids()
            .into_iter()
            .flat_map(|p| PRECINCTS.iter().map(move |plan| (p.clone(), plan)))
        {
            let middle = p.iter().sum::<DVec2>() / p.len() as f64;
            for line in plan.lines.iter().filter(|l| l.stroke == Stroke::Path) {
                let path: Vec<DVec2> = line.path.iter().map(|&q| point(q)).collect();
                if from_path(&p, &path) < CAR_WAY / 2.0 {
                    bad.push((middle, "walk"));
                }
            }
            for gate in plan.points.iter().filter(|q| q.thing == Thing::Gate) {
                if from_path(&p, &[point(gate.at); 2]) < CAR_WAY {
                    bad.push((middle, "gate"));
                }
            }
            for &(m, [l, w], b) in plan.landings.iter().chain(plan.aprons).chain(plan.walks) {
                let landing = outline(point(m), [l, w].map(f64::from), f64::from(b));
                if apart(&p, &landing) == 0.0 {
                    bad.push((middle, "landing"));
                }
            }
            for (at, along, width) in entrances::mouths() {
                let inward = crate::world::landmarks::kit::dir(along - 90.0);
                let way = outline(at + inward * 5.0, [14.0, width.max(CAR_WAY)], along - 90.0);
                if apart(&p, &way) == 0.0 {
                    bad.push((middle, "mouth"));
                }
            }
        }
        assert!(bad.is_empty(), "{} in the way: {bad:?}", bad.len());
    }

    /// No landing before a door, or walk out to one, in any precinct runs
    /// through a mapped fence, wall or hedge.
    #[test]
    fn the_landings_cross_no_fence_wall_or_hedge() {
        let mut bad = Vec::new();
        for plan in PRECINCTS {
            let solid = plan
                .lines
                .iter()
                .filter(|l| matches!(l.stroke, Stroke::Fence | Stroke::Wall | Stroke::Hedge));
            for line in solid {
                let path: Vec<DVec2> = line.path.iter().map(|&q| point(q)).collect();
                for &(m, [l, w], b) in plan.landings.iter().chain(plan.aprons).chain(plan.walks) {
                    let landing = outline(point(m), [l, w].map(f64::from), f64::from(b));
                    if from_path(&landing, &path) == 0.0 {
                        bad.push(m);
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    /// Between a planter or bank and another, a low wall or a flight of
    /// steps there is no gap a car could wedge in.
    #[test]
    fn planters_leave_no_gap_a_car_could_wedge_in() {
        let all = solids();
        let mut bad = Vec::new();
        let pocket = |gap: f64| (POCKET[0]..POCKET[1]).contains(&gap);
        for (k, p) in all.iter().enumerate() {
            for q in &all[k + 1..] {
                if pocket(apart(p, q)) {
                    bad.push((p[0], apart(p, q)));
                }
            }
            for line in PRECINCTS.iter().flat_map(|plan| plan.lines) {
                let half = match line.stroke {
                    Stroke::Wall => 0.15,
                    Stroke::Steps => f64::from(line.width) / 2.0,
                    _ => continue,
                };
                let path: Vec<DVec2> = line.path.iter().map(|&q| point(q)).collect();
                let gap = from_path(p, &path) - half;
                if pocket(gap) {
                    bad.push((p[0], gap));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    /// The same against the walls drawn on the map at `PITSTOP_PACK`.
    #[test]
    #[ignore = "needs the downtown pack"]
    fn planters_leave_no_gap_against_the_walls() {
        use crate::world::WorldSource;
        use pitstop_map::tile::tile_of;
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let grounds = super::super::Grounds::new(pack);
        let all = solids();
        let tiles: std::collections::BTreeSet<_> = all
            .iter()
            .flat_map(|p| {
                let (tx, tz) = tile_of(p[0].x, p[0].y);
                (tx - 1..=tx + 1).flat_map(move |x| (tz - 1..=tz + 1).map(move |z| (x, z)))
            })
            .collect();
        let walls: Vec<Vec<DVec2>> = tiles
            .into_iter()
            .filter_map(|(x, z)| grounds.tile(x, z))
            .flat_map(|tile| crate::world::landmarks::solids(&tile).0)
            .collect();
        let mut bad = Vec::new();
        for p in &all {
            for wall in &walls {
                let gap = apart(p, wall);
                if (POCKET[0]..POCKET[1]).contains(&gap) {
                    bad.push((p[0], gap));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }
}
