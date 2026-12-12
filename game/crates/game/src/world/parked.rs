//! Cars parked along the curbs where the map lets cars park, and in rows
//! in the car parks: the traffic's bodies standing still, in a mix of
//! shapes and paints. A curb is cut into bays; some stand empty, and the
//! curb is kept clear at hydrants, at bus stops and round the corners of
//! junctions. Where the car is sent to park there is always a free bay
//! (see [`room`]). Each car is solid to the player's car, as a row of posts.

use super::props::{shown, Part};
use super::roads::hash;
use super::trees::paint_mesh;
use crate::traffic_view::body::{self, Part as Piece, Style};
use bevy::camera::visibility::VisibilityRange;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use pitstop_map::graph::{Lane, LaneKind, RoadClass, RoadGraph, SegId};
use pitstop_map::tile::{inside, AreaKind, Tile};

/// A marked stall along a curb is 20 to 22 ft.
const BAY: f64 = 6.4;
/// No bay within this of either end of a lane: crosswalks and corners.
const CORNER: f64 = 6.0;
/// Bays a bus stop keeps clear from the start of its lane, past the junction.
const BUS_BAYS: usize = 3;
/// Car park stalls: across, deep, and the aisle between rows, m.
const STALL: f64 = 2.6;
const DEPTH: f64 = 5.4;
const AISLE: f64 = 7.0;
/// Parked cars are drawn this far from the camera, fading over the last
/// part, and in full detail only within `DETAIL`, beyond which a few
/// boxes stand in.
const SHOWN: f32 = 170.0;
const FADE: f32 = 40.0;
const DETAIL: f32 = 55.0;
const SWAP: f32 = 10.0;

/// What a bay along a curb holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bay {
    Car,
    Empty,
    /// Red curb either side of a hydrant on the walk.
    Hydrant,
    /// The first bay of a bus stop, with the shelter on the walk.
    Bus,
}

/// A number in `[0, 1)` fixed by where a lane starts and `salt`.
fn roll(lane: &Lane, salt: u64) -> f64 {
    let p = lane.path[0];
    let key = (p.x * 10.0) as i64 as u64 ^ ((p.z * 10.0) as i64 as u64).rotate_left(29);
    hash(key ^ salt.wrapping_mul(0x9e37_79b9))
}

/// The bays along a parking lane: how far along its middle is and what it
/// holds. Busy streets fill more of their bays than quiet ones; some
/// arterial and collector lanes start with a bus stop; and at least one bay
/// is always free.
pub fn bays(lane: &Lane, class: RoadClass) -> Vec<(f64, Bay)> {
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
    let mut bays: Vec<(f64, Bay)> = (0..n)
        .map(|k| {
            let r = roll(lane, 100 + k as u64);
            let bay = match k {
                0 if bus => Bay::Bus,
                k if bus && k < BUS_BAYS => Bay::Empty,
                _ if r < 0.05 => Bay::Hydrant,
                _ if r < 0.05 + 0.95 * (1.0 - full) => Bay::Empty,
                _ => Bay::Car,
            };
            (first + k as f64 * BAY, bay)
        })
        .collect();
    if n > 0 && !bays.iter().any(|b| b.1 == Bay::Empty) {
        bays[n / 2].1 = Bay::Empty;
    }
    bays
}

/// How far along a parking lane to park near `s`: the middle of the free
/// bay nearest it, or `s` itself on a lane too short for bays.
pub fn room(graph: &RoadGraph, lane: &Lane, s: f64) -> f64 {
    let class = graph.segments[lane.segment as usize].class;
    bays(lane, class)
        .into_iter()
        .filter(|b| b.1 == Bay::Empty)
        .map(|b| b.0)
        .min_by(|a, b| (a - s).abs().total_cmp(&(b - s).abs()))
        .unwrap_or(s)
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
            for (k, (s, bay)) in bays(lane, segment.class).into_iter().enumerate() {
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
    for area in tile.areas.iter().filter(|a| a.kind == AreaKind::Parking) {
        lot(tile, graph, &area.outline, &mut cars);
    }
    cars
}

/// Fills a car park's outline with rows of stalls, back to back between
/// aisles, along its longest side, and cars in about half of them: none
/// on a road through it, in a building or against a tree.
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
    let u = (outline[(longest + 1) % n] - outline[longest]).normalize();
    let v = u.perp();
    let (lo, hi) = outline
        .iter()
        .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(*p), hi.max(*p))
        });
    let (ulo, uhi, vlo, vhi) = outline.iter().fold(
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
    let mut row = vlo + 1.0 + DEPTH / 2.0;
    let mut k = 0u64;
    while row < vhi - DEPTH / 2.0 {
        for (offset, facing) in [(0.0, 1.0), (DEPTH, -1.0)] {
            let along_v = row + offset;
            let mut along_u = ulo + 1.0 + STALL / 2.0;
            while along_u < uhi - STALL / 2.0 {
                k += 1;
                let middle = u * along_u + v * along_v;
                along_u += STALL;
                let seed =
                    (middle.x * 10.0) as i64 as u64 ^ ((middle.y * 10.0) as i64 as u64) << 21;
                if hash(seed) > 0.5 {
                    continue;
                }
                let ends = [middle + v * DEPTH * 0.45, middle - v * DEPTH * 0.45];
                let clear = ends.iter().chain([&middle]).all(|&p| inside(&rings, p))
                    && !on_road(middle)
                    && !in_building(middle)
                    && !near_tree(middle);
                if !clear {
                    continue;
                }
                let ahead = v * facing;
                let local = middle - corner;
                let ground = tile.terrain.sample(local.x, local.y);
                let yaw = (-ahead.x).atan2(-ahead.y) + (hash(seed ^ 3) - 0.5) * 0.06;
                let pos = DVec3::new(middle.x, ground, middle.y);
                cars.push(Parked::new(pos, yaw, seed ^ k, false));
            }
        }
        row += module;
    }
}

/// Each body's meshes for parked cars: the paint, the rest (glass, trim,
/// lamps and wheels) in one mesh colored by vertex, and the boxes that
/// stand in for both further out.
#[derive(Resource, Clone)]
pub struct CarKit {
    bodies: Vec<[Handle<Mesh>; 3]>,
    paints: Vec<Handle<StandardMaterial>>,
    rest: Handle<StandardMaterial>,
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
                let [paint, rest] = style_meshes(style);
                [
                    meshes.add(paint),
                    meshes.add(rest),
                    meshes.add(far_model(style)),
                ]
            })
            .collect();
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let paints = body::PAINTS
            .iter()
            .map(|&(_, rgb, metal, rough)| {
                materials.add(StandardMaterial {
                    base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
                    metallic: metal,
                    perceptual_roughness: rough,
                    ..default()
                })
            })
            .collect();
        let rest = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.25,
            reflectance: 0.6,
            ..default()
        });
        let kit = CarKit {
            bodies,
            paints,
            rest,
        };
        world.insert_resource(kit.clone());
        kit
    }

    /// A parked car at `transform` under `root`: its paint and the rest
    /// near the camera, crossfading to its boxes further out.
    pub fn parts(&self, car: &Parked, transform: Transform, root: Entity, parts: &mut Vec<Part>) {
        let [paint, rest, far] = &self.bodies[car.style as usize];
        let color = &self.paints[car.paint];
        let near = shown(DETAIL, SWAP);
        let beyond = VisibilityRange {
            start_margin: DETAIL - SWAP..DETAIL,
            ..shown(SHOWN, FADE)
        };
        for (mesh, material, range) in [
            (paint, color, near.clone()),
            (rest, &self.rest, near),
            (far, color, beyond),
        ] {
            parts.push((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                transform,
                range,
                ChildOf(root),
            ));
        }
    }
}

/// A body's paint, and its other parts and wheels in one mesh, each part
/// colored as the traffic's materials color it, lamps unlit.
fn style_meshes(style: Style) -> [Mesh; 2] {
    let mut paint = None;
    let mut rest: Option<Mesh> = None;
    let mut add = |mesh: Mesh| match &mut rest {
        Some(r) => r.merge(&mesh).expect("parts share attributes"),
        None => rest = Some(mesh),
    };
    for (piece, mesh) in body::meshes(style) {
        let rgb = match piece {
            Piece::Paint => {
                paint = Some(mesh);
                continue;
            }
            Piece::Glass => [0.04, 0.05, 0.06],
            Piece::Trim => [0.03, 0.03, 0.03],
            Piece::Plate => [0.85, 0.85, 0.8],
            Piece::Head => [0.7, 0.7, 0.68],
            Piece::Tail => [0.28, 0.02, 0.02],
            Piece::Left | Piece::Right => [0.45, 0.2, 0.02],
        };
        add(paint_mesh(mesh, |_| Color::srgb(rgb[0], rgb[1], rgb[2])));
    }
    let (wheels, _) = body::wheels(style);
    for w in wheels {
        add(body::wheel_mesh(w.radius, w.side).translated_by(w.at));
    }
    [
        paint.expect("a body has paint"),
        rest.expect("a body has glass and wheels"),
    ]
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
        let bays = bays(lane, RoadClass::Arterial);
        assert_eq!(
            bays.len(),
            ((f64::from(lane.length) - 2.0 * CORNER) / BAY) as usize
        );
        assert!(bays[0].0 - BAY / 2.0 >= CORNER - 1e-9);
        assert!(bays[bays.len() - 1].0 + BAY / 2.0 <= f64::from(lane.length) - CORNER + 1e-9);
        assert!(bays.iter().any(|b| b.1 == Bay::Car));
        // Parking anywhere along it is sent to the middle of a free bay.
        for s in [0.0, 30.0, 60.0, 200.0] {
            let at = room(&graph, lane, s);
            assert!(bays
                .iter()
                .any(|b| b.1 == Bay::Empty && (b.0 - at).abs() < 1e-9));
        }
        // Even a short lane full of cars keeps one bay free.
        let mut short = lane.clone();
        short.length = 2.0 * CORNER as f32 + 2.5 * BAY as f32;
        for seed in 0..40 {
            short.path[0].x += f64::from(seed);
            assert!(super::bays(&short, RoadClass::Arterial)
                .iter()
                .any(|b| b.1 == Bay::Empty));
        }
    }

    #[test]
    fn far_cars_are_a_few_boxes_the_length_of_the_body() {
        for style in body::STYLES {
            let far = far_model(style);
            let [paint, rest] = style_meshes(style);
            assert!(10 * far.count_vertices() < paint.count_vertices() + rest.count_vertices());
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
        let bays = bays(lane, RoadClass::Arterial);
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

    #[test]
    fn parked_cars_stand_in_the_parking_lane_and_are_solid() {
        let (graph, id) = city();
        let tile = Tile {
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
        };
        let cars = cars(&tile, &graph, &[0]);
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
        // About half of some 50 stalls in two double rows.
        assert!((15..45).contains(&cars.len()), "{}", cars.len());
        for car in &cars {
            assert_eq!(car.pos.y, 3.0);
            for (p, r) in car.posts() {
                assert!(inside(&[square.clone()], p) && r > 0.8);
            }
        }
    }
}
