//! Trees over the road: a city keeps branches well clear of the trucks that
//! drive under them, so a crown that reaches over a driving lane is cut up to
//! there, or, on a tree too low for that, back off the lane.

use super::trees::{Plant, Shape, WIDEST_CROWN};
use bevy::math::{DVec2, DVec3, Vec3Swizzles};
use pitstop_map::graph::{LaneKind, RoadGraph};

/// The lowest a twig hangs over a lane, m.
const CLEAR: f32 = 4.5;
/// The furthest a crown's twigs reach from its trunk, for each meter of its
/// width: the tests of its shapes in `trees` hold it to that.
const REACH: f32 = 0.8;
/// A crown cut up is at least this tall for each meter of its width.
const FLAT: f32 = 0.35;
/// The narrowest a crown is cut back to, m.
const NARROW: f32 = 1.5;

/// Prunes `plants`, which stand relative to `corner`, over the lanes of
/// `graph` and the ways through its joints. Meant for a tile's worker thread.
pub fn over_lanes(plants: &mut [Plant], graph: &RoadGraph, corner: DVec3) {
    let at = |p: &Plant| corner.xz() + (p.base.xz() + p.shift).as_dvec2();
    let Some((lo, hi)) = bounds(plants.iter().map(at)) else {
        return;
    };
    let far = f64::from(WIDEST_CROWN);
    let (lo, hi) = (lo - far, hi + far);
    let lanes = graph.lanes_near(lo, hi).into_iter();
    let lanes = lanes.map(|id| &graph.lanes[id as usize]);
    let lanes = lanes.filter(|l| l.kind == LaneKind::Drive);
    let ways = graph.connections_near(lo, hi).into_iter().map(|id| {
        let way = &graph.connections[id as usize];
        (&way.path, graph.lanes[way.from as usize].width)
    });
    let roads: Vec<_> = lanes
        .map(|l| (&l.path, l.width))
        .chain(ways)
        .filter_map(|(path, width)| {
            let (lo, hi) = bounds(path.iter().map(|p| p.xz()))?;
            Some((path, f64::from(width) / 2.0, lo, hi))
        })
        .collect();
    for plant in plants {
        let (p, reach) = (at(plant), f64::from(plant.crown * REACH));
        let mut room = f64::INFINITY;
        for (path, half, lo, hi) in &roads {
            if p.cmplt(*lo - half - reach).any() || p.cmpgt(*hi + half + reach).any() {
                continue;
            }
            for w in path.windows(2) {
                let (a, b) = (w[0].xz(), w[1].xz());
                let t = (p - a).dot(b - a) / (b - a).length_squared().max(1e-9);
                room = room.min(p.distance(a.lerp(b, t.clamp(0.0, 1.0))) - half);
            }
        }
        if room < reach {
            prune(plant, room as f32);
        }
    }
}

fn bounds(points: impl Iterator<Item = DVec2>) -> Option<(DVec2, DVec2)> {
    points
        .map(|p| (p, p))
        .reduce(|(lo, hi), (p, _)| (lo.min(p), hi.max(p)))
}

/// Cuts the crown of a tree whose trunk stands `room` m from a lane.
fn prune(plant: &mut Plant, room: f32) {
    let back = (room / REACH).max(NARROW);
    // The most a crown hangs below its box, as a share of its height, by the
    // same tests.
    let hangs = match plant.shape {
        Shape::Round | Shape::Upright | Shape::Spreading => 0.2,
        Shape::Weeping => 0.4,
        Shape::Conifer | Shape::Column => {
            plant.crown = plant.crown.min(back);
            return;
        }
        // Shrubs stand by walls, and palms hold their fronds high.
        _ => return,
    };
    // A tree leans a little, which brings one edge of its crown down.
    let lean = 0.05 * REACH * plant.crown;
    let tall = (plant.height - CLEAR - lean) / (1.0 + hangs);
    if tall / FLAT > back {
        plant.crown = plant.crown.min(tall / FLAT);
        plant.tallest = tall;
    } else {
        plant.crown = plant.crown.min(back);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{lamps::LampMap, trees};
    use super::*;
    use bevy::prelude::*;
    use pitstop_core::ipc::Quality;
    use pitstop_map::graph::Lane;
    use pitstop_map::tile::{Tree, TreeKind};

    #[test]
    fn no_twig_hangs_low_over_a_lane() {
        let mut world = World::new();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<trees::TreeMaterial>>();
        world.init_resource::<LampMap>();
        let kit = trees::TreeKit::get(&mut world);
        let meshes = world.resource::<Assets<Mesh>>();
        // A lane 3.4 m wide along z, its near edge 3 m from the trunks.
        let graph = RoadGraph {
            lanes: vec![Lane {
                segment: 0,
                forward: true,
                index: 0,
                kind: LaneKind::Drive,
                width: 3.4,
                path: vec![DVec3::new(4.7, 0.0, -900.0), DVec3::new(4.7, 0.0, 900.0)],
                length: 1800.0,
                outgoing: Vec::new(),
            }],
            ..default()
        };
        let kinds = [TreeKind::Weeping, TreeKind::Broadleaf, TreeKind::Conifer];
        let mut plants: Vec<Plant> = kinds
            .into_iter()
            .flat_map(|kind| (0..40).map(move |k| (kind, f64::from(k))))
            .map(|(kind, k)| Tree {
                pos: DVec3::new(0.0, 0.0, 20.0 * k),
                height: 5.0 + 0.3 * k as f32,
                crown: 11.0,
                kind,
            })
            .map(|tree| Plant::new(&tree, DVec3::ZERO))
            .collect();
        let whole = plants.clone();
        over_lanes(&mut plants, &graph, DVec3::ZERO);
        for (plant, whole) in plants.iter().zip(&whole) {
            for q in [Quality::Low, Quality::High] {
                for (mesh, _, to) in plant.near(&kit, q) {
                    let mesh = meshes.get(&mesh).unwrap();
                    let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
                    let low = points.as_float3().unwrap().iter();
                    let low = low.map(|&p| to.transform_point(p.into()));
                    let low = low.filter(|p| (3.3..6.1).contains(&p.x));
                    let low = low.map(|p| p.y).fold(f32::INFINITY, f32::min);
                    assert!(low > CLEAR - 0.1, "{low} m: {plant:?}");
                }
            }
            // Tall ones keep a wide crown; none is left without one.
            assert!(plant.crown >= NARROW.min(whole.crown));
            if plant.height > 12.0 && plant.shape != Shape::Conifer {
                assert!(plant.crown > 0.9 * whole.crown, "{plant:?}");
            }
        }
        // One whose crown ends short of the lane is left as it is.
        let small = Tree {
            pos: DVec3::ZERO,
            height: 9.0,
            crown: 3.0,
            kind: TreeKind::Weeping,
        };
        let mut small = [Plant::new(&small, DVec3::ZERO)];
        over_lanes(&mut small, &graph, DVec3::ZERO);
        assert_eq!(small[0].tallest, f32::INFINITY);
    }
}
