//! What the drivers waiting at the signals of a whole map see of them.

use super::*;
use crate::world::TileId;
use bevy::math::DVec2;
use bevy::platform::collections::HashMap;
use pitstop_map::ground::inside;
use pitstop_map::pack::Pack;
use pitstop_map::tile::{tile_of, Building};

/// A driver's eye: this far behind the line and above the road, m. They see
/// so far to each side and up without looking round, as slopes, and make out
/// a light so far off, m.
const EYE: (f64, f64) = (3.0, 1.2);
const ASIDE: f64 = 0.84;
const UP: f64 = 0.4;
const FAR: f64 = 80.0;

/// Whether a building stands between `eye` and `at`, or round `at`.
fn behind(buildings: &[Building], eye: DVec3, at: DVec3) -> bool {
    let (a, b) = (DVec2::new(eye.x, eye.z), DVec2::new(at.x, at.z));
    buildings.iter().any(|building| {
        let outline = &building.footprint;
        let top = f64::from(building.base_y + building.height);
        let crosses = |k: usize| {
            let (c, d) = (outline[k], outline[(k + 1) % outline.len()]);
            let (ray, wall) = (b - a, d - c);
            let turn = ray.perp_dot(wall);
            let (t, u) = ((c - a).perp_dot(wall) / turn, (c - a).perp_dot(ray) / turn);
            let meet = (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u);
            meet && eye.y + (at.y - eye.y) * t < top
        };
        inside(outline, b) && at.y < top || (0..outline.len()).any(crosses)
    })
}

/// On the map pack at `PITSTOP_PACK` a driver waiting at a signal sees a head
/// with their light, but for the few with a building in the way:
/// `PITSTOP_PACK=<pack> cargo test -p pitstop-game drivers_at_signals --
/// --ignored --nocapture` lists those.
#[test]
#[ignore = "needs a map pack"]
fn drivers_at_signals_on_the_map_see_their_light() {
    let pack = Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
    let graph = (*pack.graph()).clone().file();
    let mut tiles: HashMap<TileId, Vec<Building>> = HashMap::default();
    let (mut lines, mut blind) = (0, 0);
    for (id, node) in graph.nodes.iter().enumerate() {
        let (id, Control::Signal(_)) = (id as NodeId, node.control) else {
            continue;
        };
        let decks = Decks::around(&graph, &[id]);
        let (tx, tz) = tile_of(node.pos.x, node.pos.z);
        for &s in &node.segments {
            let Some(mast) = mast(&graph, id, s, &decks) else {
                continue;
            };
            lines += 1;
            let line = *graph.lanes[mast.lane as usize].path.last().unwrap();
            let eye = line - mast.ahead * EYE.0 + DVec3::Y * EYE.1;
            let seen = |face: &Face| {
                let at = mast.pole + DVec3::Y * face.up - mast.right * face.out;
                let to = at - eye;
                let ahead = to.dot(mast.ahead);
                ahead > 0.0
                    && to.dot(mast.right).abs() < ASIDE * ahead
                    && to.y < UP * ahead
                    && to.length() < FAR
                    && (tx - 1..=tx + 1)
                        .flat_map(|x| (tz - 1..=tz + 1).map(move |z| (x, z)))
                        .all(|t| {
                            let near = tiles.entry(t).or_insert_with(|| {
                                pack.tile(t.0, t.1).map_or(Vec::new(), |t| t.buildings)
                            });
                            !behind(near, eye, at)
                        })
            };
            if mast.pierces(&decks) || !mast.faces.iter().any(seen) {
                blind += 1;
                let street = &graph.segments[s as usize].name;
                println!("{:.0} {:.0} from {street}", node.pos.x, node.pos.z);
            }
        }
    }
    println!("{blind} of {lines} lines have no light their drivers see");
    assert!(blind * 100 < lines);
}
