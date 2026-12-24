//! The trees and shrubs along freeways and ramps: oleander in the medians,
//! trees behind the walls, clumps of eucalyptus, oak or redwood on the banks
//! and in the loops of ramps, and round shrubs between. The rest is the grass
//! of the open ground. The tile holds them with its own, so they are drawn
//! and met by the car as those are.

use super::edges::Place;
use super::walls::{End, Panel};
use super::{flat, off, Verge, What, SEE};
use crate::world::landcover::noise;
use crate::world::roads::hash;
use bevy::math::{DVec2, DVec3};
use pitstop_map::tile::{tile_of, Tree, TreeKind, TILE_SIZE};

/// A trunk is at least this far from the pavement, from other things and from
/// a wall; and a clump of trees from the pavement, which a car that leaves the road should not meet, m.
const TRUNK: f64 = 5.0;
const ROOM: f64 = 2.0;
const WALL: f64 = 1.2;
const CLUMP: f64 = 9.0;
/// How far from a wall the trunk of a tree of the map's must be, m.
const TRUNKS: f64 = 0.8;
/// How far from anything but a freeway a clump keeps, m.
const APART: f64 = 5.0;
/// A clump stands no lower than the road beside it by more than this for each
/// meter off: a car that came down on a trunk could not back up again.
const FALL: f64 = 0.1;
/// The side of the squares that land has one plant in at most, m.
const SQUARE: f64 = 8.0;
/// How wide a median with oleanders is, m: a narrower one has a barrier.
const MEDIAN: std::ops::Range<f64> = 10.0..30.0;
const OLEANDER: (TreeKind, f32, f32) = (TreeKind::FloweringShrub, 2.6, 2.9);

/// What a clump around `p` is of, with the height and the crown of its trees.
fn clump(p: DVec3) -> (TreeKind, f32, f32) {
    match (noise(p + DVec3::splat(170.0), 130.0) * 9.0) as u32 {
        // Eucalyptus, redwood, and coast live oak, wider than it is high.
        0..=3 => (TreeKind::Broadleaf, 21.0, 9.5),
        4 | 5 => (TreeKind::Conifer, 20.0, 10.0),
        _ => (TreeKind::Broadleaf, 9.5, 11.5),
    }
}

/// A number from 0 to 1 for a place, another for each `salt`.
fn odds(p: DVec2, salt: u64) -> f64 {
    let at = (p * 8.0).as_i64vec2();
    hash(at.x as u64 ^ (at.y as u64) << 24 ^ salt << 56)
}

/// The trees and shrubs in the verge's tile, clear of its `panels`.
pub fn plants(verge: &Verge, ends: &[End], panels: &[Panel]) -> Vec<Tree> {
    let mut found: Vec<Tree> = Vec::new();
    // One about so high and wide, if there is room and it hides nothing.
    let mut plant = |p: DVec2, (kind, height, crown): (TreeKind, f32, f32)| {
        if tile_of(p.x, p.y) != verge.id() {
            return;
        }
        let half = f64::from(crown) / 2.0;
        let shrub = matches!(kind, TreeKind::Shrub | TreeKind::FloweringShrub);
        let (road, by) = match kind {
            _ if shrub => (half + 1.2, half),
            // Nearer a building its boughs are cut to its trunk.
            TreeKind::Conifer => (TRUNK, 1.2 * half),
            _ => (TRUNK, ROOM),
        };
        let room = verge.land.room(p);
        // A shrub may lean on a wall.
        let far = |w: &Panel| off(flat(w.a), flat(w.b), p).0;
        let clear = room.fast > road
            && room.others() > by
            && verge.post(p) > by
            && (shrub || panels.iter().all(|w| far(w) > WALL));
        let size = 0.8 + 0.4 * odds(p, 1) as f32;
        let tree = Tree {
            pos: DVec3::new(p.x, verge.ground(p), p.y),
            height: height * size,
            crown: crown * size,
            kind,
        };
        let half = f64::from(tree.crown) / 2.0 + 0.3;
        let hides = |eye, to| {
            let (far, t) = off(eye, to, p);
            (far < half).then_some(t)
        };
        let top = tree.pos.y + f64::from(tree.height);
        if clear && !verge.hides(top, hides) {
            found.push(tree);
        }
    };

    for (run, end) in verge.runs.iter().zip(ends) {
        let at =
            |place: &Place, off: f64, on: f64| flat(place.at) + place.out * off + place.way * on;
        // From one of the two sides of a median, in long rows.
        let ours = |p: &&Place| p.inner && p.open && p.out.x + p.out.y > 0.0;
        for place in run.iter().filter(ours) {
            let Some((What::Fast, wide, _)) = verge.land.past(place).road else {
                continue;
            };
            if MEDIAN.contains(&wide) && noise(place.at, 220.0) > 0.35 {
                for on in [0.0, 2.5] {
                    plant(at(place, wide / 2.0, on), OLEANDER);
                }
            }
        }
        // Behind the walls, over whose top they show, and creeper up them.
        for (k, place) in run.iter().enumerate().filter(|(k, _)| end.homes[*k]) {
            let Some(far) = end.far[k] else { continue };
            let odd = odds(flat(place.at), 2);
            if noise(place.at, 60.0) > 0.42 && odd > 0.45 {
                let tree = clump(place.at);
                let behind = far + f64::from(tree.2) / 2.0 + 2.0 * odd;
                plant(at(place, behind, 3.0 * odd), tree);
            }
            if noise(place.at, 47.0) > 0.62 {
                for (on, high) in [(0.0, 1.8 + 1.6 * odd), (2.4, 3.2 - 1.6 * odd)] {
                    let creeper = (TreeKind::Shrub, high as f32, 2.8);
                    plant(at(place, far - 0.4, on), creeper);
                }
            }
        }
    }

    let lo = DVec2::new(f64::from(verge.tile.tx), f64::from(verge.tile.tz)) * TILE_SIZE;
    let squares = (TILE_SIZE / SQUARE) as u32;
    for (i, j) in (0..squares).flat_map(|i| (0..squares).map(move |j| (i, j))) {
        let square = lo + DVec2::new(f64::from(i), f64::from(j)) * SQUARE;
        if !verge.land.fast_near(square) {
            continue;
        }
        let [x, y, odd, high] = [3, 4, 5, 6].map(|salt| odds(square, salt));
        let p = square + 1.0 + DVec2::new(x, y) * (SQUARE - 2.0);
        let room = verge.land.room(p);
        if room.fast >= SEE || room.others() < APART {
            continue;
        }
        let at = DVec3::new(p.x, 0.0, p.y);
        if noise(at, 50.0) > 0.6 && room.fast > CLUMP {
            let (far, road) = verge.land.road(p);
            if odd < 0.7 && verge.ground(p) > road - FALL * far {
                plant(p, clump(at));
            }
        } else if odd < 0.1 {
            let high = 0.8 + 1.3 * high as f32;
            plant(p, (TreeKind::Shrub, high, high * 1.5));
        }
    }
    found
}

/// Leaves out those of the map's `trees` that a wall would stand on, and cuts
/// back the crowns that would come through one.
pub fn prune(trees: &mut Vec<Tree>, panels: &[Panel]) {
    trees.retain_mut(|tree| {
        let p = flat(tree.pos);
        let walls = panels.iter().filter(|w| w.top.is_some());
        let far = walls.map(|w| off(flat(w.a), flat(w.b), p).0);
        let far = far.fold(f64::INFINITY, f64::min);
        tree.crown = tree.crown.min(2.0 * far as f32);
        far > TRUNKS
    });
}
