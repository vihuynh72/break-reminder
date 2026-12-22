//! The middle of the map at `PITSTOP_PACK`: how much of the time the chase
//! view loses the car, and behind what. It stands at the curbs and
//! on the walks under the trees, and looks from the camera at the car's body
//! through every leaf card and trunk there is, as they are drawn.

use super::*;
use crate::ground::TileGround;
use crate::rescue::spot::fits;
use crate::session::Spot;
use crate::world::{foliage, posts, source, trees, TileIndex};
use bevy::math::Affine3A;
use pitstop_core::ipc::Quality;
use pitstop_map::{
    graph::{LaneKind, RoadClass, RoadGraph},
    ground::TilePlanner,
    index::LaneIndex,
    tile::Tile,
};
use std::collections::HashMap;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex,
};

const DT: f64 = 1.0 / 60.0;
/// The window's width over its height.
const ASPECT: f64 = 1512.0 / 982.0;
/// The middle of downtown, and how far from it the stops are, m.
const MIDDLE: DVec2 = DVec2::new(350.0, 50.0);
const REACH: f64 = 900.0;
/// What is nearer the camera than this covers the view, m.
const CLOSE: f64 = 4.0;
/// Trees are filed by squares this wide, m.
const CELL: f64 = 16.0;

/// What hides the car.
const COVERS: [&str; 3] = ["leaves", "trunks", "out of view"];
const LEAVES: usize = 0;
const TRUNK: usize = 1;
const FRAME: usize = 2;

/// A mesh trees share: its triangles, with where each corner is on the leaf
/// picture, and a ball round them.
struct Part {
    triangles: Vec<([Vec3; 3], [Vec2; 3])>,
    leafy: bool,
    middle: Vec3,
    radius: f32,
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
    /// Trees by the square their middle is in.
    cells: HashMap<(i32, i32), Vec<usize>>,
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
    fn load() -> City {
        let pack = std::env::var("PITSTOP_PACK").unwrap();
        let source = source(Some(pack.as_ref())).unwrap();
        let graph = source.graph();
        let index = TileIndex::new(&graph);
        let planner = TilePlanner::new(graph.clone());
        let ids: Vec<_> = (-3..5).flat_map(|x| (-4..4).map(move |z| (x, z))).collect();
        let tiles: Vec<(Tile, TileGround)> = each(ids.len(), |i| {
            let tile = source.tile(ids[i].0, ids[i].1)?;
            let posts = posts(&tile, &graph, &index);
            let part = TileGround::build(planner.part(&tile), &graph, &tile, posts);
            Some((tile, part))
        });
        let mut world = WorldGround::new(graph.clone());
        let mut plants = Vec::new();
        for (tile, part) in tiles {
            plants.extend(trees::plants(&tile, DVec3::ZERO));
            world.file(part);
        }
        // The very meshes the trees are drawn with.
        let mut kit = World::new();
        kit.init_resource::<Assets<Image>>();
        kit.init_resource::<Assets<Mesh>>();
        kit.init_resource::<Assets<trees::TreeMaterial>>();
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
            cells: HashMap::new(),
        };
        let mut known = HashMap::new();
        for plant in &plants {
            for (mesh, material, at) in plant.near(&trees, Quality::Medium) {
                let part = *known.entry(mesh.id()).or_insert_with(|| {
                    let mask = materials.get(&material).unwrap().base.alpha_mode;
                    let leafy = matches!(mask, AlphaMode::Mask(_));
                    city.parts
                        .push(Part::new(meshes.get(&mesh).unwrap(), leafy));
                    city.parts.len() - 1
                });
                let own = &city.parts[part];
                let middle = at.transform_point(own.middle).as_dvec3();
                let radius = f64::from(own.radius * at.scale.max_element());
                let into = at.compute_affine().inverse();
                let list = city.cells.entry(cell(flat(middle))).or_default();
                list.push(city.trees.len());
                city.trees.push(Placed {
                    part,
                    into,
                    middle,
                    radius,
                });
            }
        }
        city
    }

    /// The trees that reach within `reach` of `p`.
    fn near(&self, p: DVec3, reach: f64) -> Vec<&Placed> {
        let (lo, hi) = (cell(flat(p) - 30.0), cell(flat(p) + 30.0));
        let keys = (lo.0..=hi.0).flat_map(|x| (lo.1..=hi.1).map(move |z| (x, z)));
        let trees = keys.filter_map(|key| self.cells.get(&key)).flatten();
        let trees = trees.map(|&i| &self.trees[i]);
        trees
            .filter(|t| t.middle.distance(p) < reach + t.radius)
            .collect()
    }
}

impl Part {
    fn new(mesh: &Mesh, leafy: bool) -> Part {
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
            leafy,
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

/// What stands between the camera and the car at one moment.
struct Scene<'a> {
    city: &'a City,
    trees: Vec<&'a Placed>,
}

impl<'a> Scene<'a> {
    fn at(city: &'a City, p: DVec3) -> Self {
        Scene {
            city,
            trees: city.near(p, 14.0),
        }
    }

    /// How much of what is at `b` gets through to a view at `a`, 0 to 1, and
    /// what stops most of the rest.
    fn passes(&self, shot: &Shot, b: DVec3) -> (f64, usize) {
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
                let seen = drawn(shot, a + (b - a) * f64::from(t));
                lost[usize::from(!part.leafy)] += left * seen;
                left *= 1.0 - seen;
            });
        }
        (left, if lost[0] >= lost[1] { LEAVES } else { TRUNK })
    }
}

/// How much of a tree is drawn at `p`, 0 to 1, as `foliage.wesl` has it.
fn drawn(shot: &Shot, p: DVec3) -> f64 {
    let (thin, car) = (trees::THIN.off.as_dvec4(), trees::THIN.car.as_dvec4());
    let p = shot.rot.as_dquat().inverse() * (p - shot.at);
    let (off, slope) = (-p.z, DVec2::new(p.x, p.y) / -p.z);
    if off > thin.w {
        return 1.0;
    }
    let smooth = |a: f64, b: f64, x: f64| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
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
    hidden: [usize; 3],
    partly: usize,
    /// Looks at which a quarter of the view or more was covered from close by.
    covered: usize,
}

impl Tally {
    fn look(&mut self, m: &Motion, shot: &Shot, scene: &Scene) {
        self.looks += 1;
        let half = f64::to_radians(shot.fov / 2.0).tan();
        let into = shot.rot.as_dquat().inverse();
        let mut lost = [0.0; 3];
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
        let most = (0..3).max_by(|&a, &b| lost[a].total_cmp(&lost[b])).unwrap();
        self.seen += 1.0 - share;
        self.partly += usize::from(share >= 0.25);
        if share >= 0.5 {
            self.hidden[most] += 1;
        }
        let (mut close, mut all) = (0.0, 0.0);
        for i in 0..12 {
            for j in 0..8 {
                let x = (f64::from(i) + 0.5) / 6.0 - 1.0;
                let y = (f64::from(j) + 0.5) / 4.0 - 1.0;
                let way = DVec3::new(x * half * ASPECT, y * half, -1.0).normalize();
                let to = shot.at + shot.rot.as_dquat() * way * CLOSE;
                close += 1.0 - scene.passes(shot, to).0;
                all += 1.0;
            }
        }
        self.covered += usize::from(close / all >= 0.25);
    }

    fn add(mut self, o: &Tally) -> Tally {
        self.looks += o.looks;
        self.seen += o.seen;
        (0..3).for_each(|k| self.hidden[k] += o.hidden[k]);
        self.partly += o.partly;
        self.covered += o.covered;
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
    }
}

impl City {
    /// The chase view of a car at `m`.
    fn chase(&self, rig: &mut Rig, m: &Motion) -> Shot {
        rig.feel(m, DT);
        let walls = self.world.walls_near(m.pos.x, m.pos.z, ARM + MARGIN);
        let posts = self.world.posts_near(m.pos.x, m.pos.z, ARM);
        let cars = solids(m.pos, &[], &posts);
        rig.chase(m, (0.0, 0.0), &self.world.ground, &walls, &cars, DT)
    }

    /// Standing at `spot` once the view has settled.
    fn stand(&self, spot: Spot) -> Tally {
        let m = Motion {
            pos: self.world.settle(spot.pos),
            rot: DQuat::from_rotation_y(spot.yaw),
            ..default()
        };
        let (mut rig, mut tally) = (Rig::default(), Tally::default());
        let shot = (0..240).map(|_| self.chase(&mut rig, &m)).last();
        tally.look(&m, &shot.unwrap(), &Scene::at(self, m.pos));
        tally
    }
}

/// Prints all of `tallies` together.
fn sum(name: &str, tallies: &[Tally]) -> Tally {
    let all = tallies.iter().fold(Tally::default(), |all, t| all.add(t));
    all.print(name);
    all
}

#[test]
#[ignore = "needs the downtown pack"]
fn the_chase_view_keeps_the_car_in_sight() {
    let city = City::load();
    let started = std::time::Instant::now();
    let spec = Player::new(DVec3::ZERO, 0.0).spec;
    let near = |p: DVec3| flat(p).distance(MIDDLE) < REACH;
    let spread = |list: Vec<(DVec3, f64)>, n: usize| -> Vec<(DVec3, f64)> {
        let step = (list.len() / n).max(1);
        list.into_iter().step_by(step).collect()
    };
    let stand = |name: &str, spots: Vec<(DVec3, f64)>| {
        let tallies = each(spots.len(), |i| {
            let (pos, yaw) = spots[i];
            let pos = city.world.settle(pos);
            let spot = Spot { pos, yaw };
            fits(&city.world, &spec, spot, false).then(|| (spot, city.stand(spot)))
        });
        let mut worst = [0; 3];
        for (spot, t) in &tallies {
            for k in 0..3 {
                if t.hidden[k] > 0 && worst[k] < 3 {
                    worst[k] += 1;
                    println!(
                        "  behind {} at {:.1}, yaw {:.3}",
                        COVERS[k], spot.pos, spot.yaw
                    );
                }
            }
        }
        let tallies: Vec<Tally> = tallies.into_iter().map(|(_, t)| t).collect();
        sum(name, &tallies)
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
    let curb = stand("at the curb", spread(curbs.collect(), 1500));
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
    let walk = stand("on the walk under trees", spread(walks.collect(), 1500));
    println!("in {:.0?}", started.elapsed());
    // At the curb and under the trees the car is in sight.
    assert!(curb.hidden() < 0.01 && walk.hidden() < 0.02);
}
