//! What stands on the ground under a bridge and would reach up through its
//! deck: it is left out, neither drawn nor hit.

use super::TileId;
use bevy::math::{DVec2, DVec3};
use pitstop_map::graph::{NodeId, RoadGraph};
use pitstop_map::ground::{inside, Patch};
use pitstop_map::street::DECK;
use pitstop_map::tile::TILE_SIZE;

/// Farther than the middle of a wide deck or joint lies from its edge, m.
const AROUND: f64 = 60.0;
/// What stands on a deck may be this much lower than its road there, m.
const ON_IT: f64 = 0.5;

/// The bridge decks over some ground: the pieces of bridges, with half their
/// width, and the joints between them.
pub struct Decks<'a> {
    pieces: Vec<(DVec3, DVec3, f64)>,
    joints: Vec<(DVec2, Patch, &'a [DVec2])>,
}

impl<'a> Decks<'a> {
    pub fn over(graph: &'a RoadGraph, tile: TileId) -> Self {
        let lo = DVec2::new(f64::from(tile.0), f64::from(tile.1)) * TILE_SIZE;
        Self::between(graph, lo, lo + TILE_SIZE)
    }

    /// Those over the ground from `lo` to `hi`.
    pub fn between(graph: &'a RoadGraph, lo: DVec2, hi: DVec2) -> Self {
        let (lo, hi) = (lo - AROUND, hi + AROUND);
        let near = |a: DVec2, b: DVec2| a.min(b).cmplt(hi).all() && a.max(b).cmpgt(lo).all();
        let bridges = graph.segments.iter().filter(|s| s.bridge);
        let pieces = bridges.flat_map(|s| {
            let pieces = s.centerline.windows(2);
            pieces.map(|w| (w[0], w[1], f64::from(s.width) / 2.0))
        });
        let joints = (graph.nodes.iter().enumerate())
            .filter(|(_, n)| near(flat(n.pos), flat(n.pos)))
            .filter(|(_, n)| (n.segments.iter()).any(|&s| graph.segments[s as usize].bridge))
            .map(|(id, n)| (flat(n.pos), Patch::new(graph, id as NodeId), &n.outline[..]));
        Self {
            pieces: pieces
                .filter(|(a, b, _)| near(flat(*a), flat(*b)))
                .collect(),
            joints: joints.filter(|(_, patch, _)| patch.elevated).collect(),
        }
    }

    /// Whether what stands `height` tall at `foot` is under a deck there and
    /// reaches it.
    pub fn pierced(&self, foot: DVec3, height: f64) -> bool {
        let p = flat(foot);
        let reached = |deck: f64| foot.y < deck - ON_IT && foot.y + height > deck - DECK;
        self.pieces.iter().any(|&(a, b, half)| {
            let (from, along) = (flat(a), flat(b - a));
            let t = (p - from).dot(along) / along.length_squared().max(1e-9);
            let t = t.clamp(0.0, 1.0);
            p.distance(from + along * t) < half && reached(a.y + (b.y - a.y) * t)
        }) || (self.joints.iter())
            .filter(|(middle, ..)| middle.distance_squared(p) < AROUND * AROUND)
            .any(|(_, patch, outline)| inside(outline, p) && reached(patch.height(p)))
    }
}

fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::street_names::signs;
    use crate::world::campus::Grounds;
    use crate::world::furniture::{self, Item, Placed};
    use crate::world::{corner, parked, props, signals, TileIndex, WorldSource};
    use pitstop_map::fixtures::{grid_city, shaped_city};
    use pitstop_map::graph::Segment;
    use pitstop_map::pack::Pack;
    use pitstop_map::tile::{tile_of, HeightGrid, LightPole, Tile, Tree, TreeKind};
    use std::collections::BTreeSet;
    use std::sync::Arc;

    /// One block with a deck 40 m wide and 8 m up along its first street,
    /// from x = -50 to 50 at z = -60, on flat ground.
    fn under_a_deck() -> RoadGraph {
        let mut graph = grid_city(1);
        let deck = Segment {
            bridge: true,
            width: 40.0,
            centerline: vec![DVec3::new(-50.0, 8.0, -60.0), DVec3::new(50.0, 8.0, -60.0)],
            ..graph.segments[0].clone()
        };
        graph.segments.push(deck);
        graph
    }

    struct Lit(Arc<RoadGraph>);

    impl WorldSource for Lit {
        fn graph(&self) -> Arc<RoadGraph> {
            self.0.clone()
        }

        /// Flat, with a pole 9 m tall under the deck, one 6 m tall there, one
        /// beside it and one up on it, and a tree 9 m tall under it.
        fn tile(&self, tx: i32, tz: i32) -> Option<Tile> {
            let light = |x: f64, y: f64, z: f64, height: f32| LightPole {
                pos: DVec3::new(x, y, z),
                height,
            };
            Some(Tile {
                tx,
                tz,
                terrain: HeightGrid {
                    n: 2,
                    cell: 512.0,
                    heights: vec![0.0; 4],
                },
                buildings: Vec::new(),
                trees: vec![Tree {
                    pos: DVec3::new(-30.0, 0.0, -70.0),
                    height: 9.0,
                    crown: 5.0,
                    kind: TreeKind::Broadleaf,
                }],
                lights: vec![
                    light(-20.0, 0.0, -66.0, 9.0),
                    light(-21.0, 0.0, -66.0, 6.0),
                    light(-20.0, 0.0, -85.0, 9.0),
                    light(-22.0, 7.8, -66.0, 9.0),
                ],
                areas: Vec::new(),
                rails: Vec::new(),
            })
        }
    }

    #[test]
    fn what_would_reach_up_through_a_deck_is_left_out() {
        let grounds = Grounds::new(Lit(Arc::new(under_a_deck())));
        let tile = grounds.tile(-1, -1).unwrap();
        let lights: Vec<f64> = tile.lights.iter().map(|l| l.pos.x).collect();
        assert_eq!(lights, [-21.0, -20.0, -22.0]);
        assert!(tile.trees.is_empty());

        // The street's utility poles go too, for the car as for the eye.
        let graph = grounds.graph();
        let poles = |placed: &[Placed]| {
            let poles = placed.iter().filter(|p| p.item == Item::UtilityPole);
            poles.count()
        };
        let all = furniture::place(&tile, &graph, &[0], &[]);
        assert!(poles(&all) > 0, "{all:?}");
        let props = props::Props::new(&tile, &graph, &[0], &[], corner((-1, -1)));
        assert!(props.posts().iter().all(|p| p.top < 8.0));
        let open = grid_city(1);
        let props = props::Props::new(&tile, &open, &[0], &[], corner((-1, -1)));
        let tall = props.posts().iter().filter(|p| p.top > 8.0).count();
        assert_eq!(tall, poles(&all));
    }

    #[test]
    fn signals_and_signs_are_left_out_under_a_low_deck() {
        let mut graph = shaped_city(2);
        let nodes: Vec<NodeId> = (0..graph.nodes.len() as NodeId).collect();
        let count = |graph: &RoadGraph| {
            let tiles = signs::place(graph);
            [
                signals::heads(graph, &nodes, DVec3::ZERO).len(),
                tiles.values().map(|(signs, _)| signs.len()).sum(),
                tiles.values().map(|(_, posts)| posts.len()).sum(),
            ]
        };
        assert!(count(&graph).iter().all(|&n| n > 0), "{:?}", count(&graph));
        let deck = Segment {
            bridge: true,
            width: 600.0,
            centerline: vec![DVec3::new(-300.0, 4.0, 0.0), DVec3::new(300.0, 4.0, 0.0)],
            ..graph.segments[0].clone()
        };
        graph.segments.push(deck);
        assert_eq!(count(&graph), [0; 3]);
    }

    #[test]
    fn a_joint_between_decks_is_a_deck() {
        let mut graph = grid_city(2);
        graph.segments.iter_mut().for_each(|s| {
            s.bridge = true;
            s.centerline.iter_mut().for_each(|p| p.y = 8.0);
        });
        let n = graph.nodes.len() / 2;
        let foot = graph.nodes[n].pos;
        let decks = Decks::over(&graph, tile_of(foot.x, foot.z));
        assert!(decks.pierced(foot, 9.0) && !decks.pierced(foot, 6.0));
    }

    /// On the map pack at `PITSTOP_PACK` nothing the car can hit stands up
    /// through a deck. Prints how many things were left out for that:
    /// `PITSTOP_PACK=<pack> cargo test -p pitstop-game
    /// decks_on_the_map -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs a map pack"]
    fn decks_on_the_map_have_nothing_through_them() {
        let open = || Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let (pack, grounds) = (open(), Grounds::new(open()));
        let graph = grounds.graph();
        let index = TileIndex::new(&graph);
        let points = graph.segments.iter().flat_map(|s| &s.centerline);
        let tiles: BTreeSet<TileId> = points.map(|p| tile_of(p.x, p.z)).collect();
        let mut out = [0; 5];
        for id in tiles {
            let Some((raw, tile)) = pack.tile(id.0, id.1).zip(grounds.tile(id.0, id.1)) else {
                continue;
            };
            let decks = Decks::over(&graph, id);
            // A post is met from 1 m below its foot.
            let posts = props::posts(&tile);
            for p in (posts.into_iter()).chain(crate::world::posts(&tile, &graph, &index)) {
                let foot = DVec3::new(p.at.x, p.base + 1.0, p.at.y);
                assert!(!decks.pierced(foot, p.top - foot.y), "{p:?}");
            }

            let mut count = |k: usize, what: &str, foot: DVec3, height: f64| {
                if decks.pierced(foot, height) {
                    out[k] += 1;
                    println!("{what} {:.1} {:.1} {:.1}", foot.x, foot.y, foot.z);
                }
            };
            for t in &raw.trees {
                count(0, "tree", t.pos, f64::from(t.height));
            }
            for l in &raw.lights {
                count(1, "light", l.pos, f64::from(l.height));
            }
            let (segments, nodes) = index.0.get(&id).cloned().unwrap_or_default();
            for p in furniture::place(&tile, &graph, &segments, &nodes) {
                let k = if p.item == Item::UtilityPole { 2 } else { 3 };
                let mut feet = p.feet();
                let foot = feet.find(|&f| decks.pierced(f, p.item.height()));
                count(
                    k,
                    &format!("{:?}", p.item),
                    foot.unwrap_or(p.at),
                    p.item.height(),
                );
            }
            for c in parked::cars(&tile, &graph, &segments) {
                let mut ends = (c.posts().into_iter()).map(|(p, _)| DVec3::new(p.x, c.pos.y, p.y));
                let end = ends.find(|&p| decks.pierced(p, props::PARKED));
                count(4, "parked car", end.unwrap_or(c.pos), props::PARKED);
            }
        }
        println!("left out: {out:?} trees, lights, utility poles, other furniture, parked cars");
    }
}
