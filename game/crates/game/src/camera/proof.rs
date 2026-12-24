//! The map at `PITSTOP_PACK`, downtown and along two freeways: how much of
//! the time the chase view loses the car or the road ahead, and behind what,
//! from afar and close by and as wide as at 170 mph. It drives the streets in traffic,
//! stands at the curbs, on the walks under the trees and backed up against
//! walls, and looks from the camera at the car's body through every leaf
//! card, trunk, post, car and wall there is, as they are drawn.

use super::*;
use crate::autodrive::Autodrive;
use crate::ground::TileGround;
use crate::rescue::spot::fits;
use crate::session::Spot;
use crate::street_names::signs;
use crate::world::{
    foliage, home, lamps::LampMap, parked, posts, prune, source, thin, trees, TileIndex,
    WorldSource,
};
use bevy::math::Affine3A;
use pitstop_core::ipc::Quality;
use pitstop_map::{
    graph::{LaneKind, RoadClass, RoadGraph},
    ground::TilePlanner,
    index::LaneIndex,
    tile::{tile_of, Tile, TILE_SIZE},
};
use pitstop_traffic::{TrafficConfig, TrafficSim};
use std::collections::HashMap;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex,
};

const DT: f64 = 1.0 / 60.0;
/// The window's width over its height.
const ASPECT: f64 = 1512.0 / 982.0;
/// The middle of downtown, and how far from it drives and stops begin, m.
const MIDDLE: DVec2 = DVec2::new(350.0, 50.0);
const REACH: f64 = 900.0;
/// How long each drive is, s, and the steps between looks at the car.
const DRIVE: f64 = 40.0;
const LOOK: usize = 6;
/// A chase view: how far in it hangs, and the speed, m/s, it is told if not
/// the car's own.
struct How {
    name: &'static str,
    near: f64,
    speed: Option<f64>,
}

/// What each of `VIEWS` saw.
type Seen = [Tally; 4];

const fn how(name: &'static str, near: f64, speed: Option<f64>) -> How {
    How { name, near, speed }
}

/// From afar and close by, and each as it is at 170 mph, at its widest and
/// nearest.
const VIEWS: [How; 4] = [
    how("from afar", 0.0, None),
    how("close by", 1.0, None),
    how("from afar at 170 mph", 0.0, Some(76.0)),
    how("close by at 170 mph", 1.0, Some(76.0)),
];
/// What is nearer the camera than this covers the view, m.
const CLOSE: f64 = 4.0;
/// How far from the camera signs and poles may still fill the view, m, and
/// the share of it that is too much.
const BIG: f64 = 9.0;
const MUCH: f64 = 0.1;
/// How far in front of the car the road is looked at, m.
const ROAD: [f64; 6] = [10.0, 13.0, 16.0, 19.0, 22.0, 25.0];
/// Trees are filed by squares this wide, m.
const CELL: f64 = 16.0;

/// What hides the car: first what thins out.
const COVERS: [&str; 8] = [
    "leaves",
    "trunks",
    "poles",
    "signs",
    "walls",
    "parked cars",
    "traffic",
    "out of view",
];
const WALL: usize = 4;
const PARKED: usize = 5;
const TRAFFIC: usize = 6;
const FRAME: usize = 7;

/// A mesh trees share: its triangles, with where each corner is on the leaf
/// picture, and a ball round them.
struct Part {
    triangles: Vec<([Vec3; 3], [Vec2; 3])>,
    leafy: bool,
    thin: trees::Thin,
    middle: Vec3,
    radius: f32,
}

/// A street-name sign: its middle, and from there to its end and its top.
#[derive(Clone, Copy)]
struct Blade {
    middle: DVec3,
    along: DVec3,
    up: f64,
}

/// A part of a tree where it stands: which, how to get into its frame, and
/// a ball round it.
struct Placed {
    part: usize,
    into: Affine3A,
    middle: DVec3,
    radius: f64,
}

struct City {
    graph: Arc<RoadGraph>,
    lanes: LaneIndex,
    world: WorldGround,
    parts: Vec<Part>,
    /// How opaque the leaf picture is, row by row.
    leaf: Vec<u8>,
    trees: Vec<Placed>,
    trunks: Vec<DVec3>,
    parked: Vec<Solid>,
    signs: Vec<Blade>,
    /// How poles and street furniture, and signs, thin out.
    post: trees::Thin,
    sign: trees::Thin,
    /// Trees and parked cars by the square their middle is in.
    cells: HashMap<(i32, i32), (Vec<usize>, Vec<usize>)>,
}

/// Calls `work` with 0 to `n` on every core, and gathers what it returns in
/// order.
fn each<T: Send>(n: usize, work: impl Fn(usize) -> Option<T> + Sync) -> Vec<T> {
    let (next, found) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                if let Some(t) = work(i) {
                    found.lock().unwrap().push((i, t));
                }
            });
        }
    });
    let mut found = found.into_inner().unwrap();
    found.sort_by_key(|(i, _)| *i);
    found.into_iter().map(|(_, t)| t).collect()
}

fn cell(p: DVec2) -> (i32, i32) {
    let c = (p / CELL).floor();
    (c.x as i32, c.y as i32)
}

impl City {
    /// The tiles up to `reach` from the one `middle` is in.
    fn load(source: &Arc<dyn WorldSource>, middle: DVec2, reach: i32) -> City {
        let graph = source.graph();
        let index = TileIndex::new(&graph);
        let planner = TilePlanner::new(graph.clone());
        let (x, z) = tile_of(middle.x, middle.y);
        let ids: Vec<_> = (x - reach..=x + reach)
            .flat_map(|x| (z - reach..=z + reach).map(move |z| (x, z)))
            .collect();
        let tiles: Vec<(Tile, TileGround)> = each(ids.len(), |i| {
            let mut tile = source.tile(ids[i].0, ids[i].1)?;
            let beside = index.roadside(&graph, &mut tile).solids();
            let posts = posts(&tile, &graph, &index);
            let part = TileGround::build(planner.part(&tile), &graph, &tile, posts, beside);
            Some((tile, part))
        });
        let mut world = WorldGround::new(graph.clone());
        let (mut plants, mut parked, mut blades) = (Vec::new(), Vec::new(), Vec::new());
        for (tile, part) in tiles {
            let corner = DVec3::new(f64::from(tile.tx), 0.0, f64::from(tile.tz)) * TILE_SIZE;
            let (list, _) = signs::of_tile(&graph, (tile.tx, tile.tz));
            blades.extend(list.iter().map(|sign| {
                let (wide, high) = signs::size(sign);
                Blade {
                    middle: corner + sign.center.as_dvec3(),
                    along: sign.right.as_dvec3() * f64::from(wide) / 2.0,
                    up: f64::from(high) / 2.0,
                }
            }));
            let mut own = trees::plants(&tile, DVec3::ZERO);
            prune::over_lanes(&mut own, &graph, DVec3::ZERO);
            plants.extend(own);
            let own = |s: &u32| home(&graph.segments[*s as usize]) == (tile.tx, tile.tz);
            let own: Vec<u32> = (0..graph.segments.len() as u32).filter(own).collect();
            let cars = parked::cars(&tile, &graph, &own).into_iter();
            parked.extend(cars.flat_map(|c| shape(c.style.kind(), c.pos, c.yaw)));
            world.file(part);
        }
        // The very meshes the trees are drawn with.
        let mut kit = World::new();
        kit.init_resource::<Assets<Image>>();
        kit.init_resource::<Assets<Mesh>>();
        kit.init_resource::<Assets<trees::TreeMaterial>>();
        kit.init_resource::<LampMap>();
        let trees = trees::TreeKit::get(&mut kit);
        let (meshes, materials) = (
            kit.resource::<Assets<Mesh>>(),
            kit.resource::<Assets<trees::TreeMaterial>>(),
        );
        let mut city = City {
            lanes: LaneIndex::new(&graph),
            graph,
            world,
            parts: Vec::new(),
            leaf: foliage::textures().atlas.data.unwrap(),
            trees: Vec::new(),
            trunks: plants.iter().map(|p| p.base.as_dvec3()).collect(),
            parked,
            signs: blades,
            post: thin::by_the_road(thin::POST, None),
            sign: thin::by_the_road(thin::SIGN, None),
            cells: HashMap::new(),
        };
        let mut known = HashMap::new();
        for plant in &plants {
            for (mesh, material, at) in plant.near(&trees, Quality::Medium) {
                let part = *known.entry(mesh.id()).or_insert_with(|| {
                    let material = materials.get(&material).unwrap();
                    city.parts
                        .push(Part::new(meshes.get(&mesh).unwrap(), material));
                    city.parts.len() - 1
                });
                let own = &city.parts[part];
                let middle = at.transform_point(own.middle).as_dvec3();
                let radius = f64::from(own.radius * at.scale.max_element());
                let into = at.compute_affine().inverse();
                let list = city.cells.entry(cell(flat(middle))).or_default();
                list.0.push(city.trees.len());
                city.trees.push(Placed {
                    part,
                    into,
                    middle,
                    radius,
                });
            }
        }
        for (i, car) in city.parked.iter().enumerate() {
            let list = city.cells.entry(cell(flat(car.center))).or_default();
            list.1.push(i);
        }
        city
    }

    /// The trees and parked cars that reach within `reach` of `p`.
    fn near(&self, p: DVec3, reach: f64) -> (Vec<&Placed>, Vec<Solid>) {
        let (lo, hi) = (cell(flat(p) - 50.0), cell(flat(p) + 50.0));
        let (mut trees, mut cars) = (Vec::new(), Vec::new());
        for key in (lo.0..=hi.0).flat_map(|x| (lo.1..=hi.1).map(move |z| (x, z))) {
            let Some((t, c)) = self.cells.get(&key) else {
                continue;
            };
            let t = t.iter().map(|&i| &self.trees[i]);
            trees.extend(t.filter(|t| t.middle.distance(p) < reach + t.radius));
            let c = c.iter().map(|&i| self.parked[i]);
            cars.extend(c.filter(|c| c.center.distance(p) < reach + c.half.length()));
        }
        (trees, cars)
    }
}

impl Part {
    fn new(mesh: &Mesh, material: &trees::TreeMaterial) -> Part {
        use bevy::mesh::VertexAttributeValues::Float32x2;
        let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let at = at.as_float3().unwrap();
        let Some(Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
            panic!("a tree's mesh has no picture");
        };
        let index: Vec<usize> = mesh.indices().unwrap().iter().collect();
        let (lo, hi) = at.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &p| {
            (lo.min(p.into()), hi.max(p.into()))
        });
        Part {
            triangles: index
                .chunks(3)
                .map(|t| {
                    let of = |k: usize| (Vec3::from(at[t[k]]), Vec2::from(uv[t[k]]));
                    let [a, b, c] = [of(0), of(1), of(2)];
                    ([a.0, b.0, c.0], [a.1, b.1, c.1])
                })
                .collect(),
            leafy: matches!(material.base.alpha_mode, AlphaMode::Mask(_)),
            thin: material.extension.clone(),
            middle: (lo + hi) / 2.0,
            radius: (hi - lo).length() / 2.0,
        }
    }

    /// Where the way from `a` to `a + d` goes through it, 0 to 1 along it.
    fn hits(&self, leaf: &[u8], a: Vec3, d: Vec3, mut hit: impl FnMut(f32)) {
        for (p, uv) in &self.triangles {
            let (e, f) = (p[1] - p[0], p[2] - p[0]);
            let h = d.cross(f);
            let k = e.dot(h);
            if k.abs() < 1e-12 {
                continue;
            }
            let s = a - p[0];
            let u = s.dot(h) / k;
            let q = s.cross(e);
            let v = d.dot(q) / k;
            let t = f.dot(q) / k;
            if u < 0.0 || v < 0.0 || u + v > 1.0 || !(0.0..=1.0).contains(&t) {
                continue;
            }
            if self.leafy {
                let at = (uv[0] * (1.0 - u - v) + uv[1] * u + uv[2] * v) * 512.0;
                let (x, y) = (at.x.clamp(0.0, 511.0) as usize, at.y.clamp(0.0, 511.0));
                if leaf[(y as usize * 512 + x) * 4 + 3] < 128 {
                    continue;
                }
            }
            hit(t);
        }
    }
}

/// A traffic or parked car as what it hides: its body and its cabin.
fn shape(kind: pitstop_traffic::Kind, pos: DVec3, yaw: f64) -> [Solid; 2] {
    let (length, width) = kind.size();
    let (length, width) = (f64::from(length), f64::from(width));
    let [from, to, height] = cabin(kind);
    let fwd = DVec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let solid = |from: f64, to: f64, across: f64, height: f64| Solid {
        center: pos + fwd * (length / 2.0 - (from + to) / 2.0),
        yaw,
        half: DVec2::new(width * across, to - from) / 2.0,
        height,
    };
    [
        solid(0.0, length, 1.0, 0.62 * height.min(1.9)),
        solid(from, to, 0.8, height),
    ]
}

impl How {
    fn rig(&self) -> Rig {
        Rig {
            near: Spring::at(self.near),
            ..default()
        }
    }
}

/// What stands between the camera and the car at one moment.
struct Scene<'a> {
    city: &'a City,
    trees: Vec<&'a Placed>,
    parked: Vec<Solid>,
    traffic: Vec<Solid>,
    walls: Vec<Wall>,
    posts: Vec<pitstop_vehicle::collide::Post>,
    signs: Vec<Blade>,
}

impl<'a> Scene<'a> {
    fn at(city: &'a City, m: &Motion, traffic: &[Vehicle]) -> Self {
        const R: f64 = 14.0;
        let p = m.pos;
        // Trees as far ahead as the road is looked at too.
        let ahead = m.rot * DVec3::NEG_Z * 10.0;
        let (trees, mut parked) = city.near(p + ahead, 30.0);
        parked.retain(|c| c.center.distance(p) < R + c.half.length());
        let cars = traffic.iter().filter(|v| v.pos.distance(p) < R + 9.0);
        let trunk = |q: &DVec2| city.trunks_at(*q);
        let mut posts = city.world.posts_near(p.x, p.z, R);
        // Trunks are seen as they are drawn, and parked cars as cars.
        posts.retain(|q| q.radius < super::PARKED && !trunk(&q.at));
        Scene {
            city,
            trees,
            parked,
            traffic: cars.flat_map(|v| shape(v.kind, v.pos, v.yaw)).collect(),
            walls: city.world.walls_near(p.x, p.z, R),
            posts,
            signs: (city.signs.iter().copied())
                .filter(|s| s.middle.distance(p) < R + 5.0)
                .collect(),
        }
    }

    /// How much of what is at `b` gets through to a view at `a`, 0 to 1, and
    /// what stops most of the rest.
    fn passes(&self, shot: &Shot, b: DVec3) -> (f64, usize) {
        let a = shot.at;
        // Not grown, as they are for the camera to keep clear of.
        let behind = |cars: &[Solid]| {
            let own = |c: &Solid| Solid {
                height: c.height - ABOVE,
                ..*c
            };
            cars.iter().any(|c| meets(a, b - a, &own(c), 0.0).is_some())
        };
        if behind(&self.traffic) {
            return (0.0, TRAFFIC);
        }
        if behind(&self.parked) {
            return (0.0, PARKED);
        }
        let (from, way) = (flat(a), flat(b - a));
        let wall = |w: &Wall| {
            let side = w.b - w.a;
            let across = way.perp_dot(side);
            let d = w.a - from;
            let (s, u) = (d.perp_dot(side) / across, d.perp_dot(way) / across);
            let y = a.y + (b.y - a.y) * s;
            (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&u) && (w.base..w.top).contains(&y)
        };
        if self.walls.iter().any(wall) {
            return (0.0, WALL);
        }
        let roadside = self.roadside(shot, b);
        let (left, lost) = self.trees(shot, b);
        let lost = [lost[0], lost[1], left * roadside[0], left * roadside[1]];
        let most = (0..4).max_by(|&a, &b| lost[a].total_cmp(&lost[b])).unwrap();
        (left * (1.0 - roadside[0]) * (1.0 - roadside[1]), most)
    }

    /// How much of what is at `b` poles stop, and signs.
    fn roadside(&self, shot: &Shot, b: DVec3) -> [f64; 2] {
        let a = shot.at;
        let (from, way) = (flat(a), flat(b - a));
        let mut left = [1.0; 2];
        for p in &self.posts {
            let s = ((p.at - from).dot(way) / way.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let at = a + (b - a) * s;
            if flat(at).distance(p.at) < p.radius && (p.base..p.top).contains(&at.y) {
                // Bridges' and buildings' columns are thicker, and stay.
                let thin = p.radius < 0.4;
                left[0] *= 1.0
                    - if thin {
                        drawn(&self.city.post, shot, at)
                    } else {
                        1.0
                    };
            }
        }
        for sign in &self.signs {
            let normal = sign.along.cross(DVec3::Y);
            let s = (sign.middle - a).dot(normal) / (b - a).dot(normal);
            let at = a + (b - a) * s;
            let across = (at - sign.middle).dot(sign.along) / sign.along.length_squared();
            let high = (at.y - sign.middle.y).abs() < sign.up;
            if (0.0..=1.0).contains(&s) && across.abs() < 1.0 && high {
                left[1] *= 1.0 - drawn(&self.city.sign, shot, at);
            }
        }
        left.map(|left| 1.0 - left)
    }

    /// How much of what is at `b` gets through the trees, and how much their
    /// leaves and their trunks stop.
    fn trees(&self, shot: &Shot, b: DVec3) -> (f64, [f64; 2]) {
        let a = shot.at;
        let (mut left, mut lost) = (1.0, [0.0; 2]);
        for tree in &self.trees {
            // Past the ball round it?
            let t = ((tree.middle - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
            if (a + (b - a) * t).distance(tree.middle) > tree.radius {
                continue;
            }
            let part = &self.city.parts[tree.part];
            let start = tree.into.transform_point3(a.as_vec3());
            let end = tree.into.transform_point3(b.as_vec3());
            part.hits(&self.city.leaf, start, end - start, |t| {
                let seen = drawn(&part.thin, shot, a + (b - a) * f64::from(t));
                lost[usize::from(!part.leafy)] += left * seen;
                left *= 1.0 - seen;
            });
        }
        (left, lost)
    }

    /// Whether the camera is inside a car or a truck.
    fn inside(&self, shot: &Shot) -> bool {
        self.traffic.iter().any(|c| {
            let q = DQuat::from_rotation_y(-c.yaw) * (shot.at - c.center);
            q.x.abs() < c.half.x && q.z.abs() < c.half.y && (0.0..c.height).contains(&q.y)
        })
    }
}

impl City {
    fn trunks_at(&self, p: DVec2) -> bool {
        let list = |key| self.cells.get(&key).map_or(&[][..], |(t, _)| &t[..]);
        let (x, z) = cell(p);
        (-1..=1)
            .flat_map(|i| (-1..=1).map(move |j| (x + i, z + j)))
            .flat_map(list)
            .any(|&i| {
                let tree = &self.trees[i];
                !self.parts[tree.part].leafy && flat(tree.middle).distance(p) < 1.0
            })
    }
}

/// How much of what thins out as `thin` is drawn at `p`, 0 to 1, as
/// `foliage.wesl` has it.
fn drawn(thin: &trees::Thin, shot: &Shot, p: DVec3) -> f64 {
    let (thin, car) = (thin.off.as_dvec4(), thin.car.as_dvec4());
    let p = shot.rot.as_dquat().inverse() * (p - shot.at);
    let (off, slope) = (-p.z, DVec2::new(p.x, p.y) / -p.z);
    let smooth = |a: f64, b: f64, x: f64| super::smooth((x - a) / (b - a));
    let aside = smooth(0.7, 1.0, slope.distance(car.truncate().truncate()) / car.z);
    smooth(thin.y, thin.z, off) * aside.max(smooth(thin.w - 1.0, thin.w, off))
}

/// What the camera saw over some time.
#[derive(Clone, Default)]
struct Tally {
    looks: usize,
    /// How much of the car was in sight, 0 to 1 a look.
    seen: f64,
    /// Looks at which half or more of the car was hidden, by what hid most
    /// of it, and those at which a quarter was.
    hidden: [usize; 8],
    partly: usize,
    /// Looks at which a quarter of the view or more was covered from close by.
    covered: usize,
    /// Looks at which signs and poles fill more than `MUCH` of the view, the
    /// most they do and where, with the car's yaw.
    filled: usize,
    fullest: (f64, DVec3, f64),
    /// Looks at the road ahead, those at which trees hide half of it or more,
    /// and how much of it and where they hide the most.
    roads: usize,
    lost: usize,
    worst: (f64, DVec3, f64),
    /// Looks from inside a car or a truck, and where, and those with a truck
    /// close by.
    inside: (usize, DVec3),
    trucks: usize,
    /// The longest the car stayed hidden, in looks, and where.
    longest: (usize, DVec3, usize),
    run: usize,
    /// The camera's quickest move against the car, m/s, where, and the
    /// moves quicker than `SNAP`.
    quickest: (f64, DVec3),
    snaps: usize,
    steps: usize,
    last: Option<DVec3>,
}

/// A camera moving faster than this against the car jumps, m/s.
const SNAP: f64 = 12.0;

impl Tally {
    fn look(&mut self, m: &Motion, shot: &Shot, scene: &Scene) {
        self.looks += 1;
        let half = f64::to_radians(shot.fov / 2.0).tan();
        let into = shot.rot.as_dquat().inverse();
        let mut lost = [0.0; 8];
        // Points on the tail, the rear window and the roof.
        const X: [f64; 5] = [-0.75, -0.4, 0.0, 0.4, 0.75];
        const YZ: [(f64, f64); 4] = [(0.55, 2.25), (0.85, 2.1), (1.1, 1.3), (1.28, 0.4)];
        for (y, z) in YZ {
            for x in X {
                let p = m.pos + m.rot * DVec3::new(x, y, z);
                let v = into * (p - shot.at);
                let (w, h) = (v.x / -v.z, v.y / -v.z);
                if v.z > -0.1 || h.abs() > half || w.abs() > half * ASPECT {
                    lost[FRAME] += 1.0;
                } else {
                    // Short of the body itself.
                    let (left, what) = scene.passes(shot, shot.at.lerp(p, 0.98));
                    lost[what] += 1.0 - left;
                }
            }
        }
        let share = lost.iter().sum::<f64>() / 20.0;
        let most = (0..8).max_by(|&a, &b| lost[a].total_cmp(&lost[b])).unwrap();
        self.seen += 1.0 - share;
        self.partly += usize::from(share >= 0.25);
        if share >= 0.5 {
            self.hidden[most] += 1;
            self.run += 1;
            if self.run > self.longest.0 {
                self.longest = (self.run, m.pos, most);
            }
        } else {
            self.run = 0;
        }
        let (mut close, mut big, mut all) = (0.0, 0.0, 0.0);
        for i in 0..12 {
            for j in 0..8 {
                let x = (f64::from(i) + 0.5) / 6.0 - 1.0;
                let y = (f64::from(j) + 0.5) / 4.0 - 1.0;
                let way = DVec3::new(x * half * ASPECT, y * half, -1.0).normalize();
                let to = shot.at + shot.rot.as_dquat() * way * CLOSE;
                close += 1.0 - scene.passes(shot, to).0;
                let [poles, signs] = scene.roadside(shot, shot.at + (to - shot.at) * BIG / CLOSE);
                big += 1.0 - (1.0 - poles) * (1.0 - signs);
                all += 1.0;
            }
        }
        self.covered += usize::from(close / all >= 0.25);
        self.filled += usize::from(big / all > MUCH);
        if big / all > self.fullest.0 {
            self.fullest = (big / all, m.pos, m.heading());
        }
        if scene.inside(shot) {
            self.inside = (self.inside.0 + 1, m.pos);
        }
        let truck = |c: &Solid| c.height > 2.5 && c.center.distance(m.pos) < 14.0;
        self.trucks += usize::from(scene.traffic.iter().any(truck));
        self.road(m, shot, scene);
    }

    /// Looks at the lane ahead of the car, where there is one straight on.
    fn road(&mut self, m: &Motion, shot: &Shot, scene: &Scene) {
        let city = scene.city;
        let points = ROAD.iter().filter_map(|&far| {
            let p = m.pos + m.rot * DVec3::NEG_Z * far;
            let (lane, along) = city.lanes.nearest(p, m.heading())?;
            let (q, _) = route::at(&city.graph.lanes[lane as usize].path, f64::from(along));
            (flat(q).distance(flat(p)) < 2.5).then_some(q + DVec3::Y * 0.3)
        });
        let hidden: Vec<f64> = points.map(|q| 1.0 - scene.trees(shot, q).0).collect();
        // A joint has no lanes of its own.
        if hidden.len() < ROAD.len() / 2 {
            return;
        }
        let hidden = hidden.iter().sum::<f64>() / hidden.len() as f64;
        self.roads += 1;
        self.lost += usize::from(hidden >= 0.5);
        if hidden > self.worst.0 {
            self.worst = (hidden, m.pos, m.heading());
        }
    }

    fn step(&mut self, m: &Motion, shot: &Shot) {
        let at = m.rot.inverse() * (shot.at - m.pos);
        if let Some(last) = self.last.replace(at) {
            let speed = at.distance(last) / DT;
            self.steps += 1;
            self.snaps += usize::from(speed > SNAP);
            if speed > self.quickest.0 {
                self.quickest = (speed, m.pos);
            }
        }
    }

    fn add(mut self, o: &Tally) -> Tally {
        self.looks += o.looks;
        self.seen += o.seen;
        (0..8).for_each(|k| self.hidden[k] += o.hidden[k]);
        self.partly += o.partly;
        self.covered += o.covered;
        self.filled += o.filled;
        self.roads += o.roads;
        self.lost += o.lost;
        self.trucks += o.trucks;
        if o.fullest.0 > self.fullest.0 {
            self.fullest = o.fullest;
        }
        if o.worst.0 > self.worst.0 {
            self.worst = o.worst;
        }
        if o.inside.0 > 0 {
            self.inside = (self.inside.0 + o.inside.0, o.inside.1);
        }
        self.snaps += o.snaps;
        self.steps += o.steps;
        if o.longest.0 > self.longest.0 {
            self.longest = o.longest;
        }
        if o.quickest.0 > self.quickest.0 {
            self.quickest = o.quickest;
        }
        self
    }

    fn hidden(&self) -> f64 {
        self.hidden.iter().sum::<usize>() as f64 / self.looks as f64
    }

    fn print(&self, name: &str) {
        let share = |n: usize| 100.0 * n as f64 / self.looks as f64;
        println!(
            "{name}: {} looks, {:.1}% of the car in sight; the car hidden {:.1}%, a quarter of it {:.1}%, view covered {:.1}%",
            self.looks,
            100.0 * self.seen / self.looks as f64,
            100.0 * self.hidden(),
            share(self.partly),
            share(self.covered)
        );
        for (k, what) in COVERS
            .iter()
            .enumerate()
            .filter(|(k, _)| self.hidden[*k] > 0)
        {
            println!("    {:>5.1}% by {what}", share(self.hidden[k]));
        }
        let at = |(most, at, yaw): (f64, DVec3, f64)| {
            format!("{:.0}% at {at:.1}, yaw {yaw:.2}", 100.0 * most)
        };
        println!(
            "    signs and poles fill a tenth of the view {:.1}%, most {}",
            share(self.filled),
            at(self.fullest)
        );
        println!(
            "    trees hide the road ahead {:.2}% of {} looks, most {}",
            100.0 * self.lost as f64 / self.roads.max(1) as f64,
            self.roads,
            at(self.worst)
        );
        if self.steps > 0 {
            println!(
                "    inside a car or truck {} looks, last at {:.0}; a truck close by {} looks",
                self.inside.0, self.inside.1, self.trucks
            );
            let (n, at, what) = self.longest;
            println!(
                "    longest {:.1} s by {} at {at:.0}; {} jumps in {:.0} s, quickest {:.0} m/s at {:.0}",
                (n * LOOK) as f64 * DT,
                COVERS[what],
                self.snaps,
                self.steps as f64 * DT,
                self.quickest.0,
                self.quickest.1
            );
        }
    }
}

impl City {
    /// The chase view of a car at `m`.
    fn chase(&self, rig: &mut Rig, m: &Motion, traffic: &[Vehicle], view: &How) -> Shot {
        let speed = view.speed.unwrap_or(m.speed);
        let m = &Motion { speed, ..*m };
        rig.feel(m, DT);
        let walls = self.world.walls_near(m.pos.x, m.pos.z, ARM + MARGIN);
        let posts = self.world.posts_near(m.pos.x, m.pos.z, ARM);
        let cars = solids(m.pos, traffic, &posts);
        rig.chase(m, (0.0, 0.0), &self.world.ground, &walls, &cars, DT)
    }

    /// Down the lanes from `pos` for `DRIVE` s in traffic, seen in each view.
    fn drive(&self, (pos, yaw): (DVec3, f64)) -> Seen {
        let (mut player, mut auto) = (Player::new(pos, yaw), Autodrive::new(true));
        player.arrived = true;
        // The game's own traffic.
        let mut sim = TrafficSim::new(
            self.graph.clone(),
            TrafficConfig {
                radius_m: 400.0,
                max_vehicles: 250,
                ..default()
            },
        );
        let mut eyes = VIEWS.map(|view| (view.rig(), Tally::default()));
        let switches = crate::input::Switches::default();
        for k in 0..900 {
            sim.step(DT, f64::from(k) * DT, 14.0, &player.observe(&switches));
        }
        for k in 0..(DRIVE / DT) as usize {
            let t = 15.0 + k as f64 * DT;
            let controls = auto.drive(&player, &self.graph, &self.lanes);
            player.step(DT, controls, &self.world, &self.lanes, &self.graph);
            if player.stray {
                break;
            }
            sim.step(DT, t, 14.0, &player.observe(&switches));
            auto.see(&player, sim.vehicles(), &self.world, &self.graph, t);
            let m = Motion::of(&player, 1.0, DT);
            // The game pushes cars that touch apart; here they drive on through
            // the player's, which is nothing to look at.
            let own = |v: &Vehicle| {
                let apart = m.rot.inverse() * (v.pos - m.pos);
                apart.x.abs() < 1.8 && apart.z.abs() < 2.3 + f64::from(v.length) / 2.0
            };
            let touching = sim.vehicles().iter().any(own);
            let look = !touching && k % LOOK == 0;
            let scene = look.then(|| Scene::at(self, &m, sim.vehicles()));
            for (view, (rig, tally)) in VIEWS.iter().zip(&mut eyes) {
                let shot = self.chase(rig, &m, sim.vehicles(), view);
                if touching {
                    (tally.last, tally.run) = (None, 0);
                    continue;
                }
                tally.step(&m, &shot);
                if let Some(scene) = &scene {
                    tally.look(&m, &shot, scene);
                }
            }
        }
        eyes.map(|(_, tally)| tally)
    }

    /// Standing at `spot` once each view has settled.
    fn stand(&self, spot: Spot) -> Seen {
        let m = Motion {
            pos: self.world.settle(spot.pos),
            rot: DQuat::from_rotation_y(spot.yaw),
            ..default()
        };
        let scene = Scene::at(self, &m, &[]);
        VIEWS.map(|view| {
            let (mut rig, mut tally) = (view.rig(), Tally::default());
            let shot = (0..240).map(|_| self.chase(&mut rig, &m, &[], &view));
            tally.look(&m, &shot.last().unwrap(), &scene);
            tally
        })
    }
}

fn pack() -> Arc<dyn WorldSource> {
    source(Some(std::env::var("PITSTOP_PACK").unwrap().as_ref())).unwrap()
}

/// About `n` of `list`, evenly spread.
fn spread(list: Vec<(DVec3, f64)>, n: usize) -> Vec<(DVec3, f64)> {
    let step = (list.len() / n).max(1);
    list.into_iter().step_by(step).collect()
}

/// Prints what each view saw in all of `runs` together.
fn sum(name: &str, runs: &[Seen]) -> Seen {
    std::array::from_fn(|k| {
        let all = runs.iter().fold(Tally::default(), |all, t| all.add(&t[k]));
        all.print(&format!("{name}, {}", VIEWS[k].name));
        all
    })
}

#[test]
#[ignore = "needs the downtown pack"]
fn the_chase_view_keeps_the_car_in_sight() {
    let city = City::load(&pack(), MIDDLE, 4);
    let started = std::time::Instant::now();
    let spec = Player::new(DVec3::ZERO, 0.0).real.spec;
    let near = |p: DVec3| flat(p).distance(MIDDLE) < REACH;
    // From the middle of every lane, streets and freeways apart.
    let lanes = |freeway: bool| -> Vec<(DVec3, f64)> {
        let lanes = city.graph.lanes.iter();
        lanes
            .filter(|l| {
                let class = city.graph.segments[l.segment as usize].class;
                let fast = matches!(class, RoadClass::Motorway | RoadClass::Ramp);
                l.kind == LaneKind::Drive && fast == freeway && l.length > 30.0
            })
            .map(|l| route::at(&l.path, f64::from(l.length) / 2.0))
            .map(|(p, d)| (p, route::yaw_of(d)))
            .filter(|(p, _)| near(*p))
            .collect()
    };
    // Where the game parks, all along the streets.
    let curbs = city.graph.lanes.iter().enumerate().filter(|(_, l)| {
        let class = city.graph.segments[l.segment as usize].class;
        l.kind == LaneKind::Drive && !matches!(class, RoadClass::Motorway | RoadClass::Ramp)
    });
    let curbs = curbs.filter(|(_, l)| near(l.path[0])).flat_map(|(id, l)| {
        let along = (0..).map(|k| 10.0 + 25.0 * f64::from(k));
        let along = along.take_while(move |s| *s < f64::from(l.length));
        along.map(move |s| (id as u32, s))
    });
    let curbs = curbs.map(|(l, s)| route::curb_spot(&city.graph, l, s, 0.0, spec.half_extents.x));
    let curbs = spread(curbs.collect(), 1500);
    // Stopped a little past a tree, on the walk or beside it.
    let walks = city.trunks.iter().enumerate().filter_map(|(i, &p)| {
        let (lane, along) = city.lanes.nearest(p, 0.0)?;
        let (q, d) = route::at(&city.graph.lanes[lane as usize].path, f64::from(along));
        let d = d.with_y(0.0).normalize();
        let off = flat(q).distance(flat(p));
        let ahead = 3.0 + (i % 6) as f64;
        let aside = DVec3::new(-d.z, 0.0, d.x) * ((i % 5) as f64 - 2.0) * 0.5;
        let yaw = route::yaw_of(d) + ((i % 7) as f64 - 3.0) * 0.1;
        (near(p) && off < 10.0).then_some((p + d * ahead + aside, yaw))
    });
    let walks = spread(walks.collect(), 1500);
    // Backed up to a wall, 40 cm off it.
    let mut backed = Vec::new();
    for x in 0..60 {
        for z in 0..60 {
            let p = MIDDLE - REACH * 0.7 + DVec2::new(f64::from(x), f64::from(z)) * 21.0;
            let walls = city.world.walls_near(p.x, p.y, 12.0);
            let long = |w: &&Wall| w.a.distance(w.b) > 6.0 && w.top - w.base > 5.0;
            if let Some(w) = walls.iter().find(long) {
                let out = (w.b - w.a).perp().normalize();
                let out = if (p - w.a).dot(out) > 0.0 { out } else { -out };
                let at = (w.a + w.b) / 2.0 + out * (spec.half_extents.y + spec.box_offset + 0.4);
                let y = city.world.ground.contact(at.x, at.y, 40.0);
                if let Some(c) = y {
                    let out = DVec3::new(out.x, 0.0, out.y);
                    backed.push((DVec3::new(at.x, c.height, at.y), route::yaw_of(out)));
                }
            }
        }
    }
    // At the red light on East Reed Street, where a willow stands by the lane.
    let light = [(DVec3::new(754.5, 30.2, 750.4), 2.096)];

    let drive = |name: &str, starts: Vec<(DVec3, f64)>| {
        sum(name, &each(starts.len(), |i| Some(city.drive(starts[i]))))
    };
    let stand = |name: &str, spots: &[(DVec3, f64)]| {
        let runs = each(spots.len(), |i| {
            let (pos, yaw) = spots[i];
            let pos = city.world.settle(pos);
            let spot = Spot { pos, yaw };
            fits(&city.world, &spec, spot, false).then(|| (spot, city.stand(spot)))
        });
        let mut worst = [[0; 8]; 4];
        for (spot, seen) in &runs {
            for (v, k) in (0..4).flat_map(|v| (0..8).map(move |k| (v, k))) {
                if seen[v].hidden[k] > 0 && worst[v][k] < 3 {
                    worst[v][k] += 1;
                    println!(
                        "  {}: behind {} at {:.1}, yaw {:.3}",
                        VIEWS[v].name, COVERS[k], spot.pos, spot.yaw
                    );
                }
            }
        }
        let runs: Vec<Seen> = runs.into_iter().map(|(_, seen)| seen).collect();
        sum(name, &runs)
    };
    let streets = drive("streets", spread(lanes(false), 90));
    let freeways = drive("freeways", spread(lanes(true), 20));
    let curb = stand("at the curb", &curbs);
    let walk = stand("on the walk under trees", &walks);
    let light = stand("at a red light by a willow", &light);
    let wall = stand("backed up to a wall", &backed);
    println!("in {:.0?}", started.elapsed());
    for (k, How { name, .. }) in VIEWS.iter().enumerate() {
        // On the move, at the curb and under the trees the car is in sight, and
        // the camera never jumps nor is in another car.
        for tally in [&streets[k], &freeways[k]] {
            assert!(tally.hidden() < 0.002, "{name}");
            assert!(tally.quickest.0 < 20.0, "{name}: {:?}", tally.quickest);
            assert_eq!(tally.inside.0, 0, "{name}");
        }
        assert!(curb[k].hidden() < 0.01 && walk[k].hidden() < 0.02, "{name}");
        // And from the lanes and the curbs the road ahead is.
        assert!(light[k].worst.0 < 0.2, "{name}: {:?}", light[k].worst);
        for tally in [&streets[k], &curb[k]] {
            assert!((tally.lost as f64) < 0.002 * tally.roads as f64, "{name}");
        }
        // That near a wall the car's tail is below the picture, but nothing
        // stands before the rest.
        assert!(wall[k].seen > 0.45 * wall[k].looks as f64, "{name}");
        assert_eq!(wall[k].hidden[..FRAME], [0; FRAME], "{name}");
    }
}

#[test]
#[ignore = "needs the map pack"]
fn the_chase_view_stays_clear_on_the_freeways() {
    let source = pack();
    let graph = source.graph();
    for route in ["US 101", "I 280"] {
        let lanes = graph.lanes.iter().filter(|l| {
            let segment = &graph.segments[l.segment as usize];
            let own = segment.class == RoadClass::Motorway && segment.route == route;
            own && l.kind == LaneKind::Drive && l.length > 30.0
        });
        let starts = lanes.map(|l| route::at(&l.path, f64::from(l.length) / 2.0));
        let mut starts: Vec<_> = starts.map(|(p, d)| (p, route::yaw_of(d))).collect();
        starts.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
        assert!(!starts.is_empty(), "no {route}");
        let mut all = Vec::new();
        for (place, _) in spread(starts.clone(), 6) {
            let city = City::load(&source, flat(place), 3);
            let near = |s: &&(DVec3, f64)| s.0.distance(place) < 500.0;
            let from = spread(starts.iter().filter(near).copied().collect(), 6);
            all.extend(each(from.len(), |i| Some(city.drive(from[i]))));
        }
        for (all, How { name, .. }) in sum(route, &all).iter().zip(&VIEWS) {
            assert_eq!(all.inside.0, 0, "{route} {name}");
            assert!(all.hidden() < 0.005, "{route} {name}");
            assert!(all.quickest.0 < 20.0, "{route} {name}: {:?}", all.quickest);
        }
    }
}
