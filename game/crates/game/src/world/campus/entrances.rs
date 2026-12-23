//! Where the malls and drives meet the streets: a sparse row of bollards
//! in front of each mall's mouth, its middle left open for a car, and a
//! driveway on the road graph, so the street's walk leaves a gap there at
//! the road's height and a car rolls in without a curb. Behind the walk
//! the grounds' terrain is raised to meet it, before each garage's car
//! door levelled with its sill, and in a hollow nothing drawn explains
//! raised to the paving round it. The gates themselves are `gates.rs`'s; a
//! gated mouth stands on its gate's point, so the opening lines up with
//! the passage between the towers.

use super::Lot;
use crate::world::landmarks::kit::{dir, Finish};
use bevy::math::{DVec2, DVec3};
use pitstop_core::geo::to_local;
use pitstop_map::graph::{Driveway, RoadGraph};
use pitstop_map::street::LIFT;
use pitstop_map::tile::Tile;

/// The garages' car doors: each garage's latitude and longitude, where its
/// landmark stands on the ground and so its doors' sill is, and each
/// door's middle and the way out of it in meters from there, as
/// `landmarks/west_garage.rs` and `landmarks/south_garage.rs` place them.
const DOORS: &[((f64, f64), [f64; 2], [f64; 2])] = &[
    ((37.332455, -121.883123), [-6.6, 17.0], [-0.860, 0.511]),
    ((37.333138, -121.880736), [58.0, -35.0], [0.867, -0.498]),
    ((37.333138, -121.880736), [42.1, 24.8], [0.519, 0.855]),
];
/// Hollows in the survey's ground on the grounds that nothing drawn there
/// explains, so the paving laid over them would sag into a pit: each a box
/// in world meters, [x0, z0, x1, z1], raised to the height of the open
/// ground round it as the survey reads it, m. Stored rather than read from
/// a tile, so a hollow on a tile's edge is raised alike in both.
/// `hollows.py` in the lane's tools finds them.
const HOLLOWS: &[([f64; 4], f64)] = &[
    // The sunken court between the Student Union's Kump building and its
    // east wing, 4 m deep, opening onto the 9th Street plaza.
    ([872.0, -224.0, 904.0, -194.0], 26.0),
    // On the paving east of 9th Street by San Fernando Street, 1.9 m and
    // 1.7 m deep.
    ([990.0, -254.0, 1022.0, -206.0], 26.65),
    ([958.0, -250.0, 986.0, -210.0], 26.48),
    // On the plaza east of 9th Street north of the Student Union, 1.6 m.
    ([950.0, -202.0, 1002.0, -138.0], 26.32),
    // On the 9th Street plaza along the cogeneration plant's west face,
    // 2.5 m.
    ([1002.0, -110.0, 1042.0, -86.0], 26.81),
    // South of the Event Center, 1.2 m.
    ([1010.0, 118.0, 1046.0, 142.0], 26.98),
    // By Duncan Hall, 1.0 m and 1.5 m.
    ([630.0, 190.0, 662.0, 230.0], 27.14),
    ([630.0, 246.0, 654.0, 258.0], 27.51),
    // Their rims, low beside the ground raised, found by filling again.
    ([970.0, -210.0, 986.0, -202.0], 26.32),
    ([1122.0, -18.0, 1134.0, -2.0], 26.72),
    ([1058.0, 102.0, 1082.0, 114.0], 26.95),
    ([598.0, 206.0, 610.0, 222.0], 26.93),
    ([646.0, 234.0, 666.0, 250.0], 27.91),
];
/// Ground this far from a door, or from a walk's back, takes its height;
/// it blends back to the map's over the next `BLEND` m.
const HOLD: f64 = 3.0;
const BLEND: f64 = 5.0;

/// Shapes `tile`'s ground where the grounds meet the streets: up to the
/// walk's back behind each of `graph`'s driveways, so a car does not drop
/// off it, and level with the sill before each garage door.
pub fn shape(tile: &mut Tile, graph: &RoadGraph) {
    let corner = super::corner((tile.tx, tile.tz));
    for &(hollow, ground) in HOLLOWS {
        level(tile, ground, |p| filled(hollow, p), true);
    }
    for d in &graph.driveways {
        let (a, b) = (DVec2::new(d.from.x, d.from.z), DVec2::new(d.to.x, d.to.z));
        let (along, length) = ((b - a).normalize_or_zero(), a.distance(b));
        // From the road's edge, under the walk's paving, to past the mouth;
        // just under the paving's height, so the paving shows.
        let weight = |p: DVec2| {
            let (t, s) = ((p - a).dot(along), (p - a).dot(along.perp()).abs());
            let fade = |x: f64| (1.0 - x / BLEND).clamp(0.0, 1.0);
            let ahead = if t < 0.0 { 0.0 } else { fade(t - length) };
            ahead * fade(s - d.width / 2.0 - HOLD)
        };
        level(tile, d.from.y + LIFT - 0.01, weight, true);
    }
    for &((lat, lon), on, out) in DOORS {
        let origin = to_local(lat, lon);
        if pitstop_map::tile::tile_of(origin.x, origin.y) != (tile.tx, tile.tz) {
            continue;
        }
        let sill = tile
            .terrain
            .sample(origin.x - corner.x, origin.y - corner.z);
        let (door, out) = (origin + DVec2::from(on), DVec2::from(out));
        let weight = |p: DVec2| {
            let (t, s) = ((p - door).dot(out), (p - door).dot(out.perp()).abs());
            let fade = |x: f64| (1.0 - x / BLEND).clamp(0.0, 1.0);
            fade(t.abs() - HOLD) * fade(s - HOLD - 1.0)
        };
        level(tile, sill, weight, false);
    }
}

/// How much of the way to its level the ground at `p` is raised in the
/// hollow `[x0, z0, x1, z1]`: all of it inside, less over `BLEND` m out.
fn filled([x0, z0, x1, z1]: [f64; 4], p: DVec2) -> f64 {
    let out = (x0 - p.x).max(p.x - x1).max(z0 - p.y).max(p.y - z1);
    (1.0 - out / BLEND).clamp(0.0, 1.0)
}

/// Moves `tile`'s terrain samples toward `height` by `weight` of the way,
/// only upward if `raise`.
fn level(tile: &mut Tile, height: f64, weight: impl Fn(DVec2) -> f64, raise: bool) {
    let corner = super::corner((tile.tx, tile.tz));
    let grid = &mut tile.terrain;
    let (n, cell) = (usize::from(grid.n), f64::from(grid.cell));
    for j in 0..n {
        for i in 0..n {
            let p = DVec2::new(corner.x + i as f64 * cell, corner.z + j as f64 * cell);
            let w = weight(p);
            if w <= 0.0 {
                continue;
            }
            let h = &mut grid.heights[j * n + i];
            let to = f64::from(*h) + (height - f64::from(*h)) * w;
            if !raise || to > f64::from(*h) {
                *h = to as f32;
            }
        }
    }
}

/// Black, as the campus's bollards are in photographs.
const BLACK: Finish = Finish::Paint(0x1c1c1c, 0.5, 0.3);
/// A bollard's radius and height, m.
const BOLLARD: [f64; 2] = [0.1, 0.95];
/// How far in front of a mouth's line, toward the street, its bollards
/// stand, m.
const FRONT: f64 = 2.0;
/// How far past a mouth's point its driveway reaches, m.
const PAST: f64 = 2.0;
/// The farthest a mouth's point lies from the middle of its street, m.
const STREET: f64 = 40.0;

struct Mouth {
    /// Where a mall or drive leaves the street, at the edge of the grounds.
    at: [f32; 2],
    /// The bearing of the line across it, degrees clockwise from north,
    /// as `gates.rs` gives a gate's: the street lies 90 degrees right of it.
    along: f32,
    /// Its width at the street, m.
    width: f32,
    /// A mall, which a route may end at, rather than a drive.
    mall: bool,
    /// Its bollards, as offsets along its line, m: about 2.8 m apart, as
    /// the photographs show, with the middle left open.
    bollards: &'static [f32],
}

/// Measured on the ground plan and the aerial imagery; gates' points and
/// lines are `gates.rs`'s.
const MOUTHS: &[Mouth] = &[
    // Paseo de San Carlos at 4th Street, through Boccardo Gate.
    Mouth {
        at: [556.2, 210.2],
        along: 149.7,
        width: 4.0,
        mall: true,
        bollards: &[-8.4, -5.6, -2.8, 2.8, 5.6, 8.4],
    },
    // Paseo de San Carlos at 10th Street, through Lucas Gate.
    Mouth {
        at: [1082.4, -101.9],
        along: 329.2,
        width: 4.0,
        mall: true,
        bollards: &[-5.6, -2.8, 2.8, 5.6],
    },
    // The 9th Street Plaza at San Fernando Street, through Boyce Gate.
    Mouth {
        at: [832.0, -351.5],
        along: 238.4,
        width: 4.0,
        mall: true,
        bollards: &[-5.6, -2.8, 2.8],
    },
    // The 9th Street Plaza at San Salvador Street.
    Mouth {
        at: [1101.0, 86.0],
        along: 59.3,
        width: 4.0,
        mall: true,
        bollards: &[-2.8, 2.8],
    },
    // Paseo de San Antonio at 4th Street, between Swenson Gate's pillars.
    Mouth {
        at: [498.0, 124.3],
        along: 148.6,
        width: 4.0,
        mall: true,
        bollards: &[],
    },
    // The drive to the Engineering courtyard from San Fernando Street.
    Mouth {
        at: [698.0, -272.0],
        along: 238.0,
        width: 7.0,
        mall: false,
        bollards: &[],
    },
    // The West Garage's drive from 4th Street.
    Mouth {
        at: [597.0, 309.0],
        along: 135.0,
        width: 6.0,
        mall: false,
        bollards: &[],
    },
    // The South Garage's drive from San Salvador Street.
    Mouth {
        at: [884.0, 229.0],
        along: 238.0,
        width: 6.0,
        mall: false,
        bollards: &[],
    },
    // The South Campus's service drives, each at its gate in the golf
    // course's fence: Gate 4 and the gate beside it, and the gate toward
    // the road east of the course.
    Mouth {
        at: [2252.8, 1608.5],
        along: 55.8,
        width: 6.0,
        mall: false,
        bollards: &[],
    },
    Mouth {
        at: [2270.6, 1598.0],
        along: 59.0,
        width: 6.0,
        mall: false,
        bollards: &[],
    },
    Mouth {
        at: [2374.5, 1536.3],
        along: 53.0,
        width: 6.0,
        mall: false,
        bollards: &[],
    },
];

/// Each mouth's point, the bearing of the line across it and its width.
#[cfg(test)]
pub(super) fn mouths() -> impl Iterator<Item = (DVec2, f64, f64)> {
    MOUTHS
        .iter()
        .map(|m| (super::point(m.at), f64::from(m.along), f64::from(m.width)))
}

/// The mouth of the mall nearest `p`.
pub fn nearest(p: DVec2) -> DVec2 {
    MOUTHS
        .iter()
        .filter(|m| m.mall)
        .map(|m| super::point(m.at))
        .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
        .unwrap_or(p)
}

pub fn build(lot: &mut Lot) {
    for mouth in MOUTHS {
        if !lot.owns(mouth.at) {
            continue;
        }
        if !mouth.bollards.is_empty() {
            bollards(lot, mouth);
        }
    }
}

/// The mouth's bollards.
fn bollards(lot: &mut Lot, mouth: &Mouth) {
    let mut kit = lot.kit(mouth.at);
    let [radius, height] = BOLLARD;
    let points = row(mouth);
    for &p in &points {
        kit.fine.cylinder(p, radius, 0.0, height, BLACK, BLACK);
    }
    kit.posts(&points, radius);
    lot.keep(kit);
}

/// Where the bollards stand, in meters from the mouth's point.
fn row(mouth: &Mouth) -> Vec<[f64; 2]> {
    let along = dir(f64::from(mouth.along));
    let out = dir(f64::from(mouth.along) + 90.0) * FRONT;
    mouth
        .bollards
        .iter()
        .map(|&s| (along * f64::from(s) + out).to_array())
        .collect()
}

/// The driveways where the mouths cross the walks of `graph`'s streets:
/// from the edge of the road each leaves to past the mouth's point, as
/// wide as the mouth.
pub fn driveways(graph: &RoadGraph) -> Vec<Driveway> {
    MOUTHS
        .iter()
        .filter_map(|mouth| {
            let at = super::point(mouth.at);
            // The nearest piece of road, and where the mouth meets it.
            let (foot, base, half) = graph
                .segments_near(at - STREET, at + STREET)
                .into_iter()
                .map(|s| &graph.segments[s as usize])
                .filter(|s| !s.bridge)
                .flat_map(|s| s.centerline.windows(2).map(move |w| (w, s.width)))
                .map(|(w, width)| {
                    let (a, b) = (DVec2::new(w[0].x, w[0].z), DVec2::new(w[1].x, w[1].z));
                    let d = b - a;
                    let t = ((at - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                    let base = w[0].y + (w[1].y - w[0].y) * t;
                    (a + d * t, base, f64::from(width) / 2.0)
                })
                .min_by(|x, y| x.0.distance(at).total_cmp(&y.0.distance(at)))
                .filter(|(foot, _, _)| foot.distance(at) < STREET)?;
            let out = (at - foot).normalize_or_zero();
            let (edge, end) = (foot + out * half, at + out * PAST);
            Some(Driveway {
                from: DVec3::new(edge.x, base, edge.y),
                to: DVec3::new(end.x, base, end.y),
                width: f64::from(mouth.width),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::campus::{point, way_in};

    #[test]
    fn bollards_leave_a_car_the_middle_of_every_mouth() {
        for mouth in MOUTHS {
            let along = dir(f64::from(mouth.along));
            for p in row(mouth) {
                let s = DVec2::from(p).dot(along);
                // Clear of the middle by more than half a car's width.
                assert!(s.abs() - BOLLARD[0] > 2.0, "{:?}: {s}", mouth.at);
                // In front of the mouth, toward the street.
                let out = DVec2::from(p).dot(dir(f64::from(mouth.along) + 90.0));
                assert!((out - FRONT).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn a_mall_mouth_crosses_its_street_as_wide_as_its_passage() {
        // 4th Street beside Boccardo Gate, and nothing near the other mouths.
        let mut graph = RoadGraph::default();
        graph.segments.push(pitstop_map::graph::Segment {
            from: 0,
            to: 1,
            name: "South 4th Street".into(),
            class: pitstop_map::graph::RoadClass::Arterial,
            speed_limit: 11.0,
            oneway: false,
            centerline: vec![
                DVec3::new(525.0, 27.0, 170.0),
                DVec3::new(565.0, 27.0, 250.0),
            ],
            width: 12.0,
            lanes_fwd: Vec::new(),
            lanes_back: Vec::new(),
            bridge: false,
            way_id: 0,
            route: String::new(),
            exit: String::new(),
            toward: Vec::new(),
            places: Vec::new(),
        });
        let drives = driveways(&graph);
        assert_eq!(drives.len(), 1);
        let d = &drives[0];
        assert_eq!(d.width, f64::from(MOUTHS[0].width));
        assert_eq!((d.from.y, d.to.y), (27.0, 27.0));
        // From the street's middle to past the gate, into the grounds.
        let flat = |p: DVec3| DVec2::new(p.x, p.z);
        let gate = point(MOUTHS[0].at);
        assert!((flat(d.to).distance(gate) - PAST).abs() < 1e-6);
        assert!((flat(d.to) - flat(d.from)).dot(gate - flat(d.from)) > 0.0);
    }

    /// On the map pack at `PITSTOP_PACK`, how much the ground under a wheel
    /// rises and drops at most between samples 10 cm apart along each
    /// driveway, from the road's edge onto the grounds. Run with `PITSTOP_PACK=<pack>
    /// cargo test -p pitstop-game driveways_on_the_map -- --ignored
    /// --nocapture`.
    #[test]
    #[ignore]
    fn driveways_on_the_map_have_no_curb() {
        use crate::world::WorldSource;
        use pitstop_core::ground::Ground;
        use pitstop_map::{ground::MapGround, tile::tile_of};
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let grounds = super::super::Grounds::new(pack);
        let graph = grounds.graph();
        let mut ground = MapGround::paved(graph.clone());
        let mut loaded = std::collections::HashSet::new();
        for d in &graph.driveways {
            let (tx, tz) = tile_of(d.to.x, d.to.z);
            for id in (tx - 1..=tx + 1).flat_map(|x| (tz - 1..=tz + 1).map(move |z| (x, z))) {
                if loaded.insert(id) {
                    if let Some(tile) = grounds.tile(id.0, id.1) {
                        ground.add_tile(&tile);
                    }
                }
            }
        }
        for d in &graph.driveways {
            let steps = (d.from.distance(d.to) / 0.1) as usize;
            let mut last = None;
            let (mut rise, mut drop): (f64, f64) = (0.0, 0.0);
            for k in 0..=steps {
                let p = d.from.lerp(d.to, k as f64 / steps as f64);
                let h = ground.contact(p.x, p.z, p.y + 0.1).map(|c| c.height);
                if let (Some(a), Some(b)) = (last, h) {
                    (rise, drop) = (rise.max(b - a), drop.max(a - b));
                }
                last = h.or(last);
            }
            println!(
                "driveway at {:.0},{:.0}: rises {rise:.3} m, drops {drop:.3} m at most",
                d.to.x, d.to.z
            );
            // Nothing a driver feels: a curb is 0.15 m.
            assert!(rise < 0.03 && drop < 0.03, "a step at {}", d.to);
        }
    }

    /// The tile holding `p` on ground sloping down to the east, 1 m in 20.
    fn tile_at(p: DVec2) -> Tile {
        let (tx, tz) = pitstop_map::tile::tile_of(p.x, p.y);
        let x0 = f64::from(tx) * pitstop_map::tile::TILE_SIZE;
        Tile {
            tx,
            tz,
            terrain: pitstop_map::tile::HeightGrid {
                n: 129,
                cell: 4.0,
                heights: (0..129 * 129)
                    .map(|k| (60.0 - (x0 + (k % 129) as f64 * 4.0) / 20.0) as f32)
                    .collect(),
            },
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        }
    }

    /// Each terrain sample of `tile` where it lies, and its height.
    fn samples(tile: &Tile) -> Vec<(DVec2, f64)> {
        let corner = super::super::corner((tile.tx, tile.tz));
        let n = usize::from(tile.terrain.n);
        (0..n * n)
            .map(|k| {
                let p = DVec2::new((k % n) as f64, (k / n) as f64) * 4.0;
                (
                    DVec2::new(corner.x, corner.z) + p,
                    f64::from(tile.terrain.heights[k]),
                )
            })
            .collect()
    }

    #[test]
    fn the_ground_before_a_garage_door_is_level_with_its_sill() {
        let ((lat, lon), on, out) = DOORS[0];
        let origin = to_local(lat, lon);
        let mut tile = tile_at(origin);
        let corner = super::super::corner((tile.tx, tile.tz));
        let sill = tile
            .terrain
            .sample(origin.x - corner.x, origin.y - corner.z);
        shape(&mut tile, &RoadGraph::default());
        let (door, out) = (origin + DVec2::from(on), DVec2::from(out));
        let before: Vec<_> = samples(&tile)
            .into_iter()
            .zip(samples(&tile_at(origin)))
            .map(|((p, h), (_, was))| ((p - door).dot(out), (p - door).dot(out.perp()), h, was))
            .collect();
        // Out to `HOLD` m before it, the ground is the sill's height.
        let level: Vec<_> = before
            .iter()
            .filter(|&&(t, s, _, _)| (0.0..=HOLD).contains(&t) && s.abs() < HOLD)
            .collect();
        assert!(!level.is_empty());
        assert!(level.iter().all(|&&(_, _, h, _)| (h - sill).abs() < 1e-4));
        // Far off, the map's ground stays.
        assert!(before
            .iter()
            .filter(|&&(t, s, _, _)| (t.abs() > 20.0 || s.abs() > 20.0) && t.hypot(s) < 40.0)
            .all(|&(_, _, h, was)| h == was));
    }

    /// On the map at `PITSTOP_PACK`, no open ground on the main campus's
    /// grounds (outside the walls drawn, the campus's own solids, such as
    /// the banks beside the ramps, and the mapped drives) lies in a hollow
    /// of 100 m² or more, 0.5 m below the open ground within 8 m of it, but
    /// for the low ground at a ramp's foot that its dock opens onto.
    #[test]
    #[ignore = "needs the downtown pack"]
    fn no_hollow_is_left_in_the_open_grounds() {
        // The low ground at the foot of a ramp: [x0, z0, x1, z1]. The apron
        // before the business center's dock, where the drive down to it
        // (way 1005086861) ends at its east wall.
        const DOCKS: &[[f64; 4]] = &[[1010.0, -174.0, 1030.0, -154.0]];
        use super::super::plan::{Cover, Stroke};
        use crate::world::WorldSource;
        use pitstop_map::tile::inside;
        use std::collections::{HashMap, HashSet};
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let grounds = super::super::Grounds::new(pack);
        let plan = &super::super::PRECINCTS[0];
        let ring = vec![plan.outline.iter().map(|&p| point(p)).collect::<Vec<_>>()];
        let drive = |c: Cover| matches!(c, Cover::Asphalt | Cover::Lot);
        let near_drive = |p: DVec2| {
            let lines = plan
                .lines
                .iter()
                .filter(|l| l.stroke == Stroke::Path && drive(l.cover));
            let on_line = lines.into_iter().any(|l| {
                l.path.windows(2).any(|w| {
                    let (a, d) = (point(w[0]), point(w[1]) - point(w[0]));
                    let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                    p.distance(a + d * t) < f64::from(l.width) / 2.0
                })
            });
            let dock = DOCKS
                .iter()
                .any(|&[x0, z0, x1, z1]| (x0..=x1).contains(&p.x) && (z0..=z1).contains(&p.y));
            on_line
                || dock
                || plan.areas.iter().any(|a| {
                    drive(a.cover) && inside(&[a.outline.iter().map(|&q| point(q)).collect()], p)
                })
        };
        let (lo, hi) = super::super::bounds(ring[0].iter().copied());
        let ((x0, z0), (x1, z1)) = (
            pitstop_map::tile::tile_of(lo.x, lo.y),
            pitstop_map::tile::tile_of(hi.x, hi.y),
        );
        let tiles: Vec<Tile> = (x0..=x1)
            .flat_map(|x| (z0..=z1).map(move |z| (x, z)))
            .filter_map(|(tx, tz)| grounds.tile(tx, tz))
            .collect();
        // A building on a tile's edge is one tile's: read every tile's walls.
        let walls: Vec<Vec<DVec2>> = tiles
            .iter()
            .flat_map(|tile| {
                let campus = super::super::solids(tile).0;
                crate::world::landmarks::solids(tile)
                    .0
                    .into_iter()
                    .chain(campus)
            })
            .collect();
        let mut open: HashMap<[i64; 2], f64> = HashMap::new();
        for tile in &tiles {
            for (p, h) in samples(tile) {
                let walled = walls.iter().any(|w| inside(std::slice::from_ref(w), p));
                if inside(&ring, p) && !walled && !near_drive(p) {
                    open.insert([p.x.round() as i64, p.y.round() as i64], h);
                }
            }
        }
        let low: HashSet<[i64; 2]> = open
            .iter()
            .filter(|&(k, &h)| {
                let mut round: Vec<f64> = (-2..=2)
                    .flat_map(|i| (-2..=2).map(move |j| [k[0] + 4 * i, k[1] + 4 * j]))
                    .filter_map(|q| open.get(&q).copied())
                    .collect();
                round.sort_by(f64::total_cmp);
                round.len() > 5 && h < round[round.len() * 7 / 10] - 0.5
            })
            .map(|(k, _)| *k)
            .collect();
        // Hollows: low samples joined side by side; 100 m² is 7 of them.
        let (mut seen, mut hollows) = (HashSet::new(), Vec::new());
        for &start in &low {
            if !seen.insert(start) {
                continue;
            }
            let (mut todo, mut size) = (vec![start], 0);
            while let Some(k) = todo.pop() {
                size += 1;
                for q in [[4, 0], [-4, 0], [0, 4], [0, -4]].map(|d| [k[0] + d[0], k[1] + d[1]]) {
                    if low.contains(&q) && seen.insert(q) {
                        todo.push(q);
                    }
                }
            }
            if size >= 7 {
                hollows.push((start, size));
            }
        }
        assert!(hollows.is_empty(), "{hollows:?}");
    }

    #[test]
    fn a_hollow_is_filled_level_and_alike_in_every_tile_it_reaches() {
        use pitstop_map::tile::{tile_of, TILE_SIZE};
        use std::collections::{BTreeSet, HashMap};
        for &([x0, z0, x1, z1], ground) in HOLLOWS {
            let reach = [x0 - BLEND, z0 - BLEND, x1 + BLEND, z1 + BLEND];
            let tiles: BTreeSet<_> = [(0, 1), (2, 1), (0, 3), (2, 3)]
                .map(|(i, j)| tile_of(reach[i], reach[j]))
                .into_iter()
                .collect();
            let inside = |p: DVec2| (x0..=x1).contains(&p.x) && (z0..=z1).contains(&p.y);
            let filled_by = |p: DVec2| filled([x0, z0, x1, z1], p) > 0.0;
            let mut heights: HashMap<[i64; 2], f64> = HashMap::new();
            let mut filled = 0;
            for (tx, tz) in tiles {
                let at = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE + 1.0;
                let mut tile = tile_at(at);
                shape(&mut tile, &RoadGraph::default());
                for (&(p, h), &(_, was)) in samples(&tile).iter().zip(&samples(&tile_at(at))) {
                    // Raised, never lowered, to its level inside.
                    if filled_by(p) {
                        assert!(h >= was - 1e-4, "{p}");
                    }
                    if inside(p) {
                        // At least its level; another hollow may overlap it.
                        assert!(h >= ground.max(was) - 1e-4, "{p}: {h} {ground}");
                        filled += 1;
                    }
                    // A sample two tiles share is as high in both.
                    let key = [p.x.round() as i64, p.y.round() as i64];
                    if let Some(&other) = heights.get(&key) {
                        assert!((other - h).abs() < 1e-4, "{p}: {other} and {h}");
                    }
                    heights.insert(key, h);
                }
            }
            assert!(filled > 0);
        }
    }

    #[test]
    fn the_ground_behind_a_walk_rises_to_meet_it() {
        let gate = point(MOUTHS[0].at);
        let mut tile = tile_at(gate);
        let corner = super::super::corner((tile.tx, tile.tz));
        let road = tile.terrain.sample(gate.x - corner.x, gate.y - corner.z) + 0.5;
        let into = DVec2::new(1.0, -0.5).normalize();
        let (from, to) = (gate - into * 12.0, gate + into * PAST);
        let mut graph = RoadGraph::default();
        graph.driveways.push(Driveway {
            from: DVec3::new(from.x, road, from.y),
            to: DVec3::new(to.x, road, to.y),
            width: 4.0,
        });
        shape(&mut tile, &graph);
        let height = road + LIFT - 0.01;
        for ((p, h), (_, was)) in samples(&tile).into_iter().zip(samples(&tile_at(gate))) {
            let (t, s) = ((p - gate).dot(into), (p - gate).dot(into.perp()).abs());
            // From the road's edge, 12 m out, to past the mouth, the walk's
            // height; never lowered; the map's again a few meters on.
            if (-12.0..=PAST).contains(&t) && s < 2.0 + HOLD {
                assert!(
                    (h - height.max(was)).abs() < 1e-4,
                    "{t} {s}: {}",
                    h - height
                );
            }
            let near = t.hypot(s) < 40.0;
            assert!(!near || h >= was);
            if near && (t > PAST + BLEND || t < -12.01 || s > 2.0 + HOLD + BLEND) {
                assert_eq!(h, was, "{t} {s}");
            }
        }
    }

    #[test]
    fn routes_to_the_middle_of_the_grounds_end_at_a_mall() {
        let end = way_in(DVec2::new(580.0, 30.0)).expect("Tower Lawn is deep in the grounds");
        assert!(MOUTHS.iter().any(|m| m.mall && point(m.at) == end));
        // Near a street, or off the grounds, the route is the street's.
        assert_eq!(way_in(DVec2::new(380.0, -80.0)), None);
        assert_eq!(way_in(DVec2::new(0.0, 0.0)), None);
    }
}
