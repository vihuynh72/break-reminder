//! Cars parked along the curbs where the map lets cars park, and in rows
//! in the car parks: the traffic's bodies standing still, in a mix of
//! shapes and paints. A curb is cut into bays; some stand empty, and the
//! curb is kept clear at hydrants, at bus stops and round the corners of
//! junctions. Where the car is sent to park there is always a free bay
//! (see [`room`]). Each car is solid to the player's car, as a row of posts.

use super::props::{Band, Part};
use super::roads::hash;
use crate::traffic_view::body::{self, Part as Piece, Style};
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use pitstop_map::graph::{Driveway, Lane, LaneKind, RoadClass, RoadGraph, SegId, Segment};
use pitstop_map::street;
use pitstop_map::tile::{inside, tile_of, AreaKind, Tile};

/// A marked stall along a curb is 20 to 22 ft.
const BAY: f64 = 6.4;
/// No bay within this of either end of a lane: crosswalks and corners.
const CORNER: f64 = 6.0;
/// Bays a bus stop keeps clear from the start of its lane, past the junction.
const BUS_BAYS: usize = 3;
/// Car park stalls: across, deep, and the aisle between rows, m, as the
/// ground's shader paints them, from the start of the car park's longest
/// side.
const STALL: f64 = 2.75;
const DEPTH: f64 = 5.5;
const AISLE: f64 = 7.3;

/// What a bay along a curb holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bay {
    Car,
    Empty,
    /// Red curb either side of a hydrant on the walk.
    Hydrant,
    /// The first bay of a bus stop, with the shelter on the walk.
    Bus,
    /// Kept clear across a driveway's or mall's mouth, a crosswalk where
    /// the lane runs on past its street's end, or the rest of a bus stop.
    Clear,
}

/// Room kept clear either side of a driveway's or mall's mouth, m: its
/// flared curb.
const FLARE: f64 = 1.0;
/// How far into the road from a driveway's start a bay across it lies, m:
/// the parking lane on its own side of the street.
const NEAR_SIDE: f64 = 4.5;

/// Whether ground point `p` lies within `side` m of driveway `d`'s edges,
/// from `back` m behind where it leaves the road to its end.
pub fn in_mouth(d: &Driveway, p: DVec2, back: f64, side: f64) -> bool {
    let (a, b) = (DVec2::new(d.from.x, d.from.z), DVec2::new(d.to.x, d.to.z));
    let u = (b - a).normalize_or_zero();
    let t = (p - a).dot(u);
    (-back..=a.distance(b)).contains(&t) && (p - a).perp_dot(u).abs() < d.width / 2.0 + side
}

/// Whether ground point `p` lies within `r` m of the road where `segment`
/// meets a junction: on the crosswalk over its last meters at either end,
/// or in the junction past it.
pub fn on_crosswalk(segment: &Segment, p: DVec2, r: f64) -> bool {
    let line = &segment.centerline;
    let n = line.len();
    let flat = |q: DVec3| DVec2::new(q.x, q.z);
    let half = f64::from(segment.width) / 2.0;
    [(line[0], line[1]), (line[n - 1], line[n - 2])]
        .iter()
        .any(|&(end, next)| {
            let into = (flat(next) - flat(end)).normalize_or_zero();
            let (t, side) = ((p - flat(end)).dot(into), (p - flat(end)).perp_dot(into));
            (-15.0..street::CROSSWALK + r).contains(&t) && side.abs() < half + r
        })
}

/// A number in `[0, 1)` fixed by where a lane starts and `salt`.
fn roll(lane: &Lane, salt: u64) -> f64 {
    let p = lane.path[0];
    let key = (p.x * 10.0) as i64 as u64 ^ ((p.z * 10.0) as i64 as u64).rotate_left(29);
    hash(key ^ salt.wrapping_mul(0x9e37_79b9))
}

/// The bays along a parking lane of `graph`: how far along its middle is
/// and what it holds. Busy streets fill more of their bays than quiet
/// ones; some arterial and collector lanes start with a bus stop; bays
/// across a driveway or a crosswalk are kept clear; and at least one bay is
/// free when any can be.
pub fn bays(lane: &Lane, graph: &RoadGraph) -> Vec<(f64, Bay)> {
    let segment = &graph.segments[lane.segment as usize];
    let (class, driveways) = (segment.class, &graph.driveways);
    let length = f64::from(lane.length);
    let n = ((length - 2.0 * CORNER) / BAY).floor().max(0.0) as usize;
    let first = (length - n as f64 * BAY) / 2.0 + BAY / 2.0;
    let (full, bus) = match class {
        RoadClass::Arterial => (0.72, 0.35),
        RoadClass::Collector => (0.7, 0.25),
        RoadClass::Residential => (0.6, 0.0),
        _ => (0.45, 0.0),
    };
    let bus = n >= 8 && roll(lane, 1) < bus;
    let (lo, hi) = lane
        .path
        .iter()
        .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(DVec2::new(p.x, p.z)), hi.max(DVec2::new(p.x, p.z)))
        });
    let near: Vec<&Driveway> = driveways
        .iter()
        .filter(|d| {
            let a = DVec2::new(d.from.x, d.from.z);
            a.cmpge(lo - 20.0).all() && a.cmple(hi + 20.0).all()
        })
        .collect();
    let mut bays: Vec<(f64, Bay)> = (0..n)
        .map(|k| {
            let r = roll(lane, 100 + k as u64);
            let s = first + k as f64 * BAY;
            let bay = match k {
                _ if across(lane, segment, &near, s) => Bay::Clear,
                0 if bus => Bay::Bus,
                k if bus && k < BUS_BAYS => Bay::Clear,
                _ if r < 0.05 => Bay::Hydrant,
                _ if r < 0.05 + 0.95 * (1.0 - full) => Bay::Empty,
                _ => Bay::Car,
            };
            (s, bay)
        })
        .collect();
    if !bays.iter().any(|b| b.1 == Bay::Empty) {
        let middle = (0..n)
            .filter(|&k| bays[k].1 == Bay::Car)
            .min_by_key(|&k| k.abs_diff(n / 2));
        if let Some(k) = middle {
            bays[k].1 = Bay::Empty;
        }
    }
    // A car in the bay ahead would box in whoever parks in a free one: the
    // bay after each bay laid out free holds no car either.
    let boxed: Vec<usize> = (1..n)
        .filter(|&k| bays[k - 1].1 == Bay::Empty && bays[k].1 == Bay::Car)
        .collect();
    for k in boxed {
        bays[k].1 = Bay::Empty;
    }
    bays
}

/// Whether a car a bay long with its middle `s` m along `lane` of
/// `segment` would stand across a mouth among `driveways` or on a
/// crosswalk, looked at every half meter along it.
fn across(lane: &Lane, segment: &Segment, driveways: &[&Driveway], s: f64) -> bool {
    (0..=(BAY / 0.5) as usize).any(|k| {
        let (p, _) = crate::route::at(&lane.path, s - BAY / 2.0 + 0.5 * k as f64);
        let p = DVec2::new(p.x, p.z);
        driveways.iter().any(|d| in_mouth(d, p, NEAR_SIDE, FLARE)) || on_crosswalk(segment, p, 0.5)
    })
}

/// Whether the curb a bay's length round `s` m along `lane` of `graph` is
/// kept clear, as the bays are: across a driveway's or mall's mouth, or on
/// a crosswalk.
pub fn kept_clear(graph: &RoadGraph, lane: &Lane, s: f64) -> bool {
    let driveways: Vec<&Driveway> = graph.driveways.iter().collect();
    across(lane, &graph.segments[lane.segment as usize], &driveways, s)
}

/// How far along a parking lane to park near `s`: the middle of the free
/// bay nearest it with no car in the bay ahead, if it has one, so the way
/// out of it is clear.
pub fn room(graph: &RoadGraph, lane: &Lane, s: f64) -> Option<f64> {
    let bays = bays(lane, graph);
    (0..bays.len())
        .filter(|&k| bays[k].1 == Bay::Empty && bays.get(k + 1).map_or(true, |b| b.1 != Bay::Car))
        .map(|k| bays[k].0)
        .min_by(|a, b| (a - s).abs().total_cmp(&(b - s).abs()))
}

/// One parked car: the ground point under its middle, the way it faces,
/// its body and paint.
#[derive(Clone, Copy, Debug)]
pub struct Parked {
    pub pos: DVec3,
    pub yaw: f64,
    pub style: Style,
    pub paint: usize,
}

impl Parked {
    fn new(pos: DVec3, yaw: f64, seed: u64, residential: bool) -> Self {
        let r = hash(seed ^ 0x5a1e);
        // Pickups and vans are commoner where people live.
        let style = match (r, residential) {
            (r, _) if r < 0.33 => Style::Sedan,
            (r, _) if r < 0.48 => Style::Hatchback,
            (r, _) if r < 0.74 => Style::Suv,
            (_, true) if r < 0.9 => Style::Pickup,
            (r, false) if r < 0.85 => Style::Pickup,
            _ => Style::Van,
        };
        Self {
            pos,
            yaw,
            style,
            paint: body::paint(style, (hash(seed ^ 0xc010) * 100.0) as u32),
        }
    }

    /// Posts down the car's length, as wide as it is, for the player's car
    /// to hit: four, so its sides are nearly straight.
    pub fn posts(&self) -> [(DVec2, f32); 4] {
        let (length, width) = kind(self.style).size();
        let r = f64::from(width) / 2.0;
        let reach = f64::from(length) / 2.0 - r;
        let ahead = DVec2::new(-self.yaw.sin(), -self.yaw.cos());
        let middle = DVec2::new(self.pos.x, self.pos.z);
        [-1.0, -1.0 / 3.0, 1.0 / 3.0, 1.0].map(|t| (middle + ahead * reach * t, r as f32))
    }
}

fn kind(style: Style) -> pitstop_traffic::Kind {
    use pitstop_traffic::Kind;
    match style {
        Style::Sedan => Kind::Sedan,
        Style::Hatchback => Kind::Hatchback,
        Style::Suv => Kind::Suv,
        Style::Pickup => Kind::Pickup,
        Style::Van => Kind::Van,
    }
}

/// Every car parked along the curbs of `segments` and in the car parks of
/// `tile`.
pub fn cars(tile: &Tile, graph: &RoadGraph, segments: &[SegId]) -> Vec<Parked> {
    let mut cars = Vec::new();
    for &id in segments {
        let segment = &graph.segments[id as usize];
        let residential = segment.class == RoadClass::Residential;
        for &l in segment.lanes_fwd.iter().chain(&segment.lanes_back) {
            let lane = &graph.lanes[l as usize];
            if lane.kind != LaneKind::Parking {
                continue;
            }
            for (k, (s, bay)) in bays(lane, graph).into_iter().enumerate() {
                if bay != Bay::Car {
                    continue;
                }
                let r = |salt: u64| roll(lane, salt + 31 * k as u64);
                let (p, dir) = crate::route::at(&lane.path, s + (r(7) - 0.5) * 0.8);
                let right = DVec3::new(-dir.z, 0.0, dir.x);
                let yaw = crate::route::yaw_of(dir) + (r(8) - 0.5) * 0.04;
                let seed = (r(9) * u64::MAX as f64) as u64;
                cars.push(Parked::new(
                    p + right * (r(10) - 0.5) * 0.2,
                    yaw,
                    seed,
                    residential,
                ));
            }
        }
    }
    // The campus paints its own car parks' stalls over the map's: cars stand
    // in those, and in the map's car parks elsewhere.
    let campus = super::campus::lots();
    let overlap = |a: &[DVec2], b: &[DVec2]| {
        a.iter().any(|&p| inside(&[b.to_vec()], p)) || b.iter().any(|&p| inside(&[a.to_vec()], p))
    };
    let map = tile.areas.iter().filter(|a| a.kind == AreaKind::Parking);
    let outlines = map
        .map(|a| &a.outline)
        .filter(|a| !campus.iter().any(|c| overlap(a, c)))
        .chain(&campus);
    for outline in outlines {
        lot(tile, graph, outline, &mut cars);
    }
    cars
}

/// Fills a car park's outline with rows of stalls, back to back between
/// aisles, along its longest side, and cars in about half of them: none
/// on a road or drive through it, in a building or against a tree.
fn lot(tile: &Tile, graph: &RoadGraph, outline: &[DVec2], cars: &mut Vec<Parked>) {
    let n = outline.len();
    if n < 3 {
        return;
    }
    let longest = (0..n)
        .max_by(|&a, &b| {
            let len = |k: usize| outline[k].distance(outline[(k + 1) % n]);
            len(a).total_cmp(&len(b))
        })
        .expect("an outline has sides");
    let start = outline[longest];
    let u = (outline[(longest + 1) % n] - start).normalize();
    let v = u.perp();
    let (lo, hi) = outline
        .iter()
        .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(*p), hi.max(*p))
        });
    let (ulo, uhi, vlo, vhi) = outline.iter().map(|&p| p - start).fold(
        (
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ),
        |(a, b, c, d), p| {
            (
                a.min(p.dot(u)),
                b.max(p.dot(u)),
                c.min(p.dot(v)),
                d.max(p.dot(v)),
            )
        },
    );
    let rings = vec![outline.to_vec()];
    let pad = DVec2::splat(8.0);
    let roads: Vec<&[DVec3]> = graph
        .segments
        .iter()
        .filter(|s| {
            s.centerline.iter().any(|p| {
                let q = DVec2::new(p.x, p.z);
                q.cmpge(lo - pad).all() && q.cmple(hi + pad).all()
            })
        })
        .map(|s| s.centerline.as_slice())
        .collect();
    let on_road = |p: DVec2| {
        roads.iter().any(|line| {
            line.windows(2).any(|w| {
                let (a, b) = (DVec2::new(w[0].x, w[0].z), DVec2::new(w[1].x, w[1].z));
                let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
                p.distance(a + (b - a) * t) < 5.5
            })
        })
    };
    let buildings: Vec<Vec<DVec2>> = tile
        .buildings
        .iter()
        .map(|b| &b.footprint)
        .filter(|f| {
            f.iter()
                .any(|p| p.cmpge(lo - pad).all() && p.cmple(hi + pad).all())
        })
        .cloned()
        .collect();
    let in_building = |p: DVec2| buildings.iter().any(|f| inside(std::slice::from_ref(f), p));
    let near_tree = |p: DVec2| {
        tile.trees
            .iter()
            .any(|t| DVec2::new(t.pos.x, t.pos.z).distance(p) < 2.6)
    };
    let corner = DVec2::new(f64::from(tile.tx), f64::from(tile.tz)) * pitstop_map::tile::TILE_SIZE;
    let module = 2.0 * DEPTH + AISLE;
    let mut k = 0u64;
    // Stalls either side of the longest side, in back-to-back rows whose
    // cars face the line between them.
    let rows = [(1.0, vhi), (-1.0, -vlo)]
        .into_iter()
        .flat_map(|(side, reach)| {
            let pairs = (reach / module).ceil().max(0.0) as usize;
            (0..pairs).flat_map(move |m| {
                let row = m as f64 * module;
                [(0.5, 1.0), (1.5, -1.0)]
                    .map(|(at, facing)| (side * (row + at * DEPTH), side * facing))
            })
        });
    for (along_v, facing) in rows {
        let mut stall = (ulo / STALL).floor();
        while stall * STALL < uhi {
            k += 1;
            let middle = start + u * (stall + 0.5) * STALL + v * along_v;
            stall += 1.0;
            let seed = (middle.x * 10.0) as i64 as u64 ^ ((middle.y * 10.0) as i64 as u64) << 21;
            if hash(seed) > 0.5 {
                continue;
            }
            let ends = [middle + v * DEPTH * 0.45, middle - v * DEPTH * 0.45];
            let body = || ends.iter().chain([&middle]);
            let clear = tile_of(middle.x, middle.y) == (tile.tx, tile.tz)
                && body().all(|&p| inside(&rings, p))
                && !body().any(|&p| graph.driveways.iter().any(|d| in_mouth(d, p, 0.0, FLARE)))
                && !on_road(middle)
                && !in_building(middle)
                && !near_tree(middle);
            if !clear {
                continue;
            }
            let ahead = v * facing;
            let local = middle - corner;
            let ground = tile.terrain.sample(local.x, local.y);
            // Square to the stall, give or take a degree.
            let yaw = (-ahead.x).atan2(-ahead.y) + (hash(seed ^ 3) - 0.5) * 0.03;
            let pos = DVec3::new(middle.x, ground, middle.y);
            cars.push(Parked::new(pos, yaw, seed ^ k, false));
        }
    }
}

/// Each body's meshes for parked cars: the paint; the glass and bright
/// trim; the black trim, plates, lamps and wheels; and the boxes that stand
/// in for them all further out.
#[derive(Resource, Clone)]
pub struct CarKit {
    bodies: Vec<[Handle<Mesh>; 4]>,
    paints: Vec<Handle<StandardMaterial>>,
    gloss: Handle<StandardMaterial>,
    matte: Handle<StandardMaterial>,
}

impl CarKit {
    pub fn get(world: &mut World) -> CarKit {
        if let Some(kit) = world.get_resource::<CarKit>() {
            return kit.clone();
        }
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let bodies = body::STYLES
            .iter()
            .map(|&style| {
                let [paint, gloss, matte] = style_meshes(style);
                [paint, gloss, matte, far_model(style)].map(|mesh| meshes.add(mesh))
            })
            .collect();
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let paints = (0..body::PAINTS.len())
            .map(|k| materials.add(body::paint_material(k)))
            .collect();
        let kit = CarKit {
            bodies,
            paints,
            gloss: materials.add(body::gloss_material()),
            matte: materials.add(body::matte_material()),
        };
        world.insert_resource(kit.clone());
        kit
    }

    /// A parked car at `transform`: its paint, glass and trim near the
    /// camera, crossfading to its boxes further out.
    pub fn parts(&self, car: &Parked, transform: Transform, parts: &mut Vec<Part>) {
        let [paint, gloss, matte, far] = &self.bodies[car.style as usize];
        let color = &self.paints[car.paint];
        for (mesh, material, band) in [
            (paint, color, Band::CarNear),
            (gloss, &self.gloss, Band::CarNear),
            (matte, &self.matte, Band::CarNear),
            (far, color, Band::CarFar),
        ] {
            parts.push((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                transform,
                band,
            ));
        }
    }
}

/// A body's paint, and its other parts and wheels in one mesh, each part
/// A body's paint; its glass and bright trim; and its black trim, plates,
/// unlit lamps and wheels: each a mesh, the last two colored by vertex.
fn style_meshes(style: Style) -> [Mesh; 3] {
    let mut sets: [Option<Mesh>; 3] = [None, None, None];
    let mut add = |k: usize, mesh: Mesh| match &mut sets[k] {
        Some(set) => set.merge(&mesh).expect("parts share attributes"),
        set => *set = Some(mesh),
    };
    for (piece, mesh) in body::meshes(style) {
        let k = match piece {
            Piece::Paint => 0,
            Piece::Gloss => 1,
            _ => 2,
        };
        add(k, mesh);
    }
    let (wheels, _) = body::wheels(style);
    for w in wheels {
        add(2, body::wheel_mesh(w.radius, w.side).translated_by(w.at));
    }
    sets.map(|set| set.expect("a body has every part"))
}

/// A body seen from further than its details tell: a box for the body
/// and one for the cabin, painted, the cabin's sides dark as glass, on
/// dark wheels, in a tenth of the vertices.
fn far_model(style: Style) -> Mesh {
    let (length, width) = kind(style).size();
    // The deck and roof heights, and where the cabin starts and ends as
    // shares of the length from the front.
    let (deck, roof, from, to) = match style {
        Style::Sedan => (0.95, 1.42, 0.3, 0.76),
        Style::Hatchback => (0.95, 1.48, 0.34, 0.95),
        Style::Suv => (1.05, 1.75, 0.28, 0.96),
        Style::Pickup => (1.05, 1.85, 0.3, 0.56),
        Style::Van => (1.1, 1.95, 0.14, 0.99),
    };
    // Colored by which way each face looks: up, or to the side.
    let block = |lo: Vec3, hi: Vec3, side: f32, top: f32| {
        let mut mesh = Cuboid::from_size(hi - lo)
            .mesh()
            .build()
            .translated_by((lo + hi) / 2.0);
        if let Some(bevy::mesh::VertexAttributeValues::Float32x3(normals)) =
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        {
            let colors: Vec<[f32; 4]> = normals
                .iter()
                .map(|n| {
                    let v = if n[1] > 0.5 { top } else { side };
                    [v, v, v, 1.0]
                })
                .collect();
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        }
        mesh
    };
    let front = -length / 2.0;
    let mut mesh = block(
        Vec3::new(-width / 2.0, 0.3, front),
        Vec3::new(width / 2.0, deck, -front),
        1.0,
        1.0,
    );
    let cabin = block(
        Vec3::new(-0.43 * width, deck, front + from * length),
        Vec3::new(0.43 * width, roof, front + to * length),
        0.06,
        1.0,
    );
    mesh.merge(&cabin).expect("boxes share attributes");
    for w in body::wheels(style).0 {
        let size = Vec3::new(0.22, 2.0 * w.radius, 2.0 * w.radius);
        let wheel = block(w.at - size / 2.0, w.at + size / 2.0, 0.03, 0.03);
        mesh.merge(&wheel).expect("boxes share attributes");
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::fixtures::grid_city;

    /// A city whose first street has a parking lane along its right curb.
    fn city() -> (RoadGraph, u32) {
        let mut graph = grid_city(2);
        let drive = graph.segments[0].lanes_fwd[0];
        let mut parking = graph.lanes[drive as usize].clone();
        parking.kind = LaneKind::Parking;
        parking.path.iter_mut().for_each(|p| p.z += 2.85);
        graph.lanes.push(parking);
        let id = graph.lanes.len() as u32 - 1;
        graph.segments[0].lanes_fwd.push(id);
        graph.segments[0].class = RoadClass::Arterial;
        (graph, id)
    }

    #[test]
    fn bays_fill_the_curb_clear_of_corners_and_always_leave_room() {
        let (graph, id) = city();
        let lane = &graph.lanes[id as usize];
        let bays = bays(lane, &graph);
        assert_eq!(
            bays.len(),
            ((f64::from(lane.length) - 2.0 * CORNER) / BAY) as usize
        );
        assert!(bays[0].0 - BAY / 2.0 >= CORNER - 1e-9);
        assert!(bays[bays.len() - 1].0 + BAY / 2.0 <= f64::from(lane.length) - CORNER + 1e-9);
        assert!(bays.iter().any(|b| b.1 == Bay::Car));
        // Parking anywhere along it is sent to the middle of a free bay.
        for s in [0.0, 30.0, 60.0, 200.0] {
            let at = room(&graph, lane, s).unwrap();
            assert!(bays
                .iter()
                .any(|b| b.1 == Bay::Empty && (b.0 - at).abs() < 1e-9));
        }
        // Even a short lane full of cars keeps one bay free.
        let mut short = lane.clone();
        short.length = 2.0 * CORNER as f32 + 2.5 * BAY as f32;
        for seed in 0..40 {
            short.path[0].x += f64::from(seed);
            assert!(super::bays(&short, &graph)
                .iter()
                .any(|b| b.1 == Bay::Empty));
        }
        // A bus stop keeps the bays behind its first clear, and the car is
        // never sent into one.
        let mut lane = lane.clone();
        let stop = (0..100)
            .find_map(|_| {
                lane.path[0].x += 0.1;
                Some(super::bays(&lane, &graph)).filter(|b| b[0].1 == Bay::Bus)
            })
            .expect("a bus stop");
        assert!(stop[1..BUS_BAYS].iter().all(|b| b.1 == Bay::Clear));
        for s in [0.0, 10.0, 20.0] {
            assert!(room(&graph, &lane, s).unwrap() > stop[BUS_BAYS - 1].0);
        }
    }

    /// Wherever the car is sent to park, the bay ahead of it holds no car.
    #[test]
    fn the_bay_ahead_of_a_parking_place_holds_no_car() {
        let (graph, id) = city();
        let mut lane = graph.lanes[id as usize].clone();
        for seed in 0..40 {
            lane.path[0].x += 0.1;
            let bays = bays(&lane, &graph);
            for s in [0.0, 30.0, 60.0, 200.0] {
                let at = room(&graph, &lane, s).unwrap();
                let k = bays.iter().position(|b| (b.0 - at).abs() < 1e-9).unwrap();
                assert_eq!(bays[k].1, Bay::Empty, "seed {seed}");
                assert!(
                    bays.get(k + 1).map_or(true, |b| b.1 != Bay::Car),
                    "seed {seed}, bay {k}"
                );
            }
        }
    }

    /// A drive 4 m wide leaving the street south across its parking lane:
    /// the bays across it and its flared curb hold no car, and the player's
    /// car is never sent to park there.
    #[test]
    fn the_curb_is_kept_clear_across_a_drive() {
        let (mut graph, id) = city();
        let lane = graph.lanes[id as usize].clone();
        let x = lane.path[0].x + 40.0;
        graph.driveways.push(Driveway {
            from: DVec3::new(x, 0.0, -116.7),
            to: DVec3::new(x, 0.0, -106.7),
            width: 4.0,
        });
        let bays = bays(&lane, &graph);
        for &(s, bay) in &bays {
            let off = (lane.path[0].x + s - x).abs();
            let reach = BAY / 2.0 + 2.0 + FLARE;
            if off < reach - 0.5 {
                assert_eq!(bay, Bay::Clear, "{s}");
            } else if off > reach + 0.5 {
                assert_ne!(bay, Bay::Clear, "{s}");
            }
        }
        let d = &graph.driveways[0];
        for car in cars(&empty_tile(), &graph, &[0]) {
            let posts = car.posts();
            assert!(posts
                .iter()
                .all(|&(p, r)| !in_mouth(d, p, NEAR_SIDE, f64::from(r))));
        }
        for s in (0..30).map(|k| f64::from(k) * 5.0) {
            let at = room(&graph, &lane, s).unwrap();
            assert!((lane.path[0].x + at - x).abs() > 5.0, "sent to {at}");
        }
    }

    /// On the map pack at `PITSTOP_PACK`, with the campus's driveways, no
    /// car parked along a curb or in a car park by a mouth stands in a
    /// driveway's or mall's mouth, and none along a curb on a crosswalk.
    /// Run with `PITSTOP_PACK=<pack> cargo test -p pitstop-game
    /// parked_cars_on_the_map -- --ignored --nocapture`.
    /// Every car in the campus's car parks stands in a stall the ground
    /// paints there, square to it, none in an aisle, and there are cars.
    #[test]
    fn campus_cars_stand_in_their_painted_stalls() {
        let lots = super::super::campus::lots();
        let tiles: std::collections::BTreeSet<_> =
            lots.iter().flatten().map(|p| tile_of(p.x, p.y)).collect();
        let mut n = 0;
        for (tx, tz) in tiles {
            let tile = Tile {
                tx,
                tz,
                ..empty_tile()
            };
            for car in cars(&tile, &RoadGraph::default(), &[]) {
                let p = DVec2::new(car.pos.x, car.pos.z);
                let outline = lots
                    .iter()
                    .find(|l| inside(&[l.to_vec()], p))
                    .expect("in a car park");
                let k = (0..outline.len())
                    .max_by(|&a, &b| {
                        let len = |k: usize| outline[k].distance(outline[(k + 1) % outline.len()]);
                        len(a).total_cmp(&len(b))
                    })
                    .unwrap();
                let start = outline[k];
                let u = (outline[(k + 1) % outline.len()] - start).normalize();
                let (along, out) = ((p - start).dot(u), (p - start).perp_dot(u).abs());
                let row = out % (2.0 * DEPTH + AISLE);
                assert!(((along / STALL).fract().abs() - 0.5).abs() < 1e-6, "{p}");
                assert!(
                    [0.5, 1.5].iter().any(|&r| (row - r * DEPTH).abs() < 1e-6),
                    "{p}"
                );
                let ahead = DVec2::new(-car.yaw.sin(), -car.yaw.cos());
                assert!(ahead.dot(u).abs() < 0.02, "{p} askew");
                n += 1;
            }
        }
        assert!(n > 50, "{n}");
    }

    #[test]
    #[ignore = "needs the downtown pack"]
    fn parked_cars_on_the_map_keep_out_of_mouths_and_crosswalks() {
        use crate::world::WorldSource;
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let grounds = crate::world::campus::Grounds::new(pack);
        let graph = grounds.graph();
        let mut bare = (*graph).clone();
        bare.driveways.clear();
        let blocks = |cars: &[Parked], back: f64| {
            cars.iter().any(|car| {
                let posts = car.posts();
                let mut hits = graph.driveways.iter().flat_map(|d| posts.map(|p| (d, p)));
                hits.any(|(d, (p, r))| in_mouth(d, p, back, f64::from(r)))
            })
        };
        let (mut curb, mut curb_before, mut crossing) = (0, 0, 0);
        for (s, segment) in graph.segments.iter().enumerate() {
            let mut lanes = segment.lanes_fwd.iter().chain(&segment.lanes_back);
            if !lanes.any(|&l| graph.lanes[l as usize].kind == LaneKind::Parking) {
                continue;
            }
            let here = cars(&empty_tile(), &graph, &[s as SegId]);
            assert!(
                !blocks(&here, NEAR_SIDE),
                "a car across a mouth on {}",
                segment.name
            );
            let posts = here.iter().flat_map(Parked::posts);
            crossing += posts
                .filter(|&(p, r)| on_crosswalk(segment, p, f64::from(r)))
                .count();
            curb += here.len();
            curb_before += cars(&empty_tile(), &bare, &[s as SegId]).len();
        }
        let (mut lots, mut lots_before) = (0, 0);
        let tiles: std::collections::BTreeSet<_> = graph
            .driveways
            .iter()
            .map(|d| pitstop_map::tile::tile_of(d.to.x, d.to.z))
            .collect();
        for (tx, tz) in tiles {
            let Some(tile) = grounds.tile(tx, tz) else {
                continue;
            };
            let here = cars(&tile, &graph, &[]);
            assert!(!blocks(&here, 0.0), "a car across a mouth in a car park");
            lots += here.len();
            lots_before += cars(&tile, &bare, &[]).len();
        }
        println!(
            "{curb} cars along the curbs ({curb_before} before), {lots} in the car parks by \
             the mouths ({lots_before} before); {crossing} posts on a crosswalk"
        );
        assert_eq!(crossing, 0);
    }

    #[test]
    fn far_cars_are_a_few_boxes_the_length_of_the_body() {
        for style in body::STYLES {
            let far = far_model(style);
            let near: usize = style_meshes(style).iter().map(Mesh::count_vertices).sum();
            assert!(10 * far.count_vertices() < near);
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) =
                far.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("a model has positions");
            };
            let span = p.iter().map(|q| q[2]).fold(f32::MIN, f32::max)
                - p.iter().map(|q| q[2]).fold(f32::MAX, f32::min);
            assert!(
                (span - kind(style).size().0).abs() < 0.01,
                "{style:?} {span}"
            );
        }
    }

    #[test]
    fn the_car_is_sent_to_park_in_a_free_bay() {
        let (graph, id) = city();
        let drive = graph.segments[0].lanes_fwd[0];
        let lane = &graph.lanes[id as usize];
        let bays = bays(lane, &graph);
        for ahead in [20.0, 45.0, 70.0] {
            let (spot, _) = crate::route::curb_spot(&graph, drive, 0.0, ahead, 0.9);
            // The lane runs east: how far along it the spot is.
            let s = spot.x - lane.path[0].x;
            assert!((spot.z - lane.path[0].z).abs() < 1e-6, "{spot}");
            assert!(
                bays.iter()
                    .any(|b| b.1 == Bay::Empty && (b.0 - s).abs() < 1e-6),
                "{s} is not a free bay"
            );
        }
    }

    fn empty_tile() -> Tile {
        Tile {
            tx: 0,
            tz: 0,
            terrain: pitstop_map::tile::HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![0.0; 4],
            },
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        }
    }

    #[test]
    fn parked_cars_stand_in_the_parking_lane_and_are_solid() {
        let (graph, id) = city();
        let cars = cars(&empty_tile(), &graph, &[0]);
        assert!(!cars.is_empty());
        let lane = &graph.lanes[id as usize].path;
        for car in &cars {
            // In the lane, facing along it, and solid down its length.
            assert!((car.pos.z - lane[0].z).abs() < 0.15, "{}", car.pos);
            assert!((car.yaw - crate::route::yaw_of(lane[1] - lane[0])).abs() < 0.05);
            let posts = car.posts();
            let (length, width) = kind(car.style).size();
            let span = posts[0].0.distance(posts[3].0) + 2.0 * f64::from(posts[0].1);
            assert!((span - f64::from(length)).abs() < 1e-6 && posts[0].1 == width / 2.0);
        }
    }

    #[test]
    fn car_parks_fill_their_outline_in_rows() {
        let graph = RoadGraph::default();
        let square = [(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (0.0, 40.0)]
            .map(|(x, z)| DVec2::new(x + 100.0, z + 100.0))
            .to_vec();
        let tile = Tile {
            tx: 0,
            tz: 0,
            terrain: pitstop_map::tile::HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![3.0; 4],
            },
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
            areas: vec![pitstop_map::tile::Area {
                kind: AreaKind::Parking,
                outline: square.clone(),
                name: None,
            }],
            rails: Vec::new(),
        };
        let cars = cars(&tile, &graph, &[]);
        // About half of some 80 stalls in two double rows.
        assert!((25..60).contains(&cars.len()), "{}", cars.len());
        for car in &cars {
            assert_eq!(car.pos.y, 3.0);
            for (p, r) in car.posts() {
                assert!(inside(&[square.clone()], p) && r > 0.8);
            }
            // In a painted stall, square to it: the stalls run west from
            // the east end of the square's last long side, (160, 140).
            let (along, out) = (160.0 - car.pos.x, 140.0 - car.pos.z);
            let middle = (along / STALL).fract() - 0.5;
            let row = out % (2.0 * DEPTH + AISLE);
            assert!(middle.abs() < 1e-6, "{} off its stall", car.pos);
            assert!(
                [0.5, 1.5].iter().any(|&r| (row - r * DEPTH).abs() < 1e-6),
                "{} in an aisle",
                car.pos
            );
            assert!(car.yaw.sin().abs() < 0.02, "{} at {}", car.pos, car.yaw);
        }
    }
}
