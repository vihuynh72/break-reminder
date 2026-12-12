//! Street furniture a driver notices. On busy streets: a parking meter at
//! every bay, hydrants where the curb is kept clear for them, bus shelters
//! at the stops, bins, benches, bike racks and news racks along the walks,
//! and a signal cabinet at a corner of each signalized junction. Where
//! people live: wooden utility poles strung with wires along one side of
//! the street, and hedges and picket fences at the back of the walk.
//! Everything is placed by a hash of where it stands, so it stays put, and
//! the sturdy pieces are solid to the car.

use super::parked::{bays, Bay};
use super::props::{shown, Part};
use super::roads::hash;
use super::trees::paint_mesh;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use pitstop_map::graph::{Control, LaneKind, NodeId, RoadClass, RoadGraph, SegId};
use pitstop_map::street::{self, Walks, WALK};
use pitstop_map::tile::{inside, Tile};

/// Small pieces are drawn this far from the camera, poles and shelters
/// further; both fade over the last part.
const SMALL: f32 = 140.0;
const LARGE: f32 = 320.0;
const FADE: f32 = 30.0;
/// Nothing stands within this of a segment's ends, where walks turn the
/// corner and crosswalks meet them.
const ENDS: f64 = 9.0;
/// Utility poles stand this far apart.
const SPAN: f64 = 38.0;

/// The kinds of furniture, each one shared mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Meter,
    Hydrant,
    Shelter,
    Bin,
    Bench,
    BikeRack,
    NewsRacks,
    Cabinet,
    UtilityPole,
    /// The wires from one pole to the next, a meter long, stretched.
    Wires,
    /// A meter of hedge, stretched.
    Hedge,
    /// A section of picket fence.
    Fence,
}

const ITEMS: [Item; 12] = [
    Item::Meter,
    Item::Hydrant,
    Item::Shelter,
    Item::Bin,
    Item::Bench,
    Item::BikeRack,
    Item::NewsRacks,
    Item::Cabinet,
    Item::UtilityPole,
    Item::Wires,
    Item::Hedge,
    Item::Fence,
];

/// Length of a fence section, m.
const FENCE: f64 = 2.4;

impl Item {
    /// Posts the car hits, as (across, along, radius) in the item's frame,
    /// x along the curb and z toward the road.
    fn posts(self) -> &'static [(f64, f64, f32)] {
        match self {
            Item::Meter => &[(0.0, 0.0, 0.07)],
            Item::Hydrant => &[(0.0, 0.0, 0.18)],
            Item::Shelter => &[
                (-1.95, -0.4, 0.3),
                (-1.95, 0.4, 0.3),
                (1.95, -0.4, 0.3),
                (1.95, 0.4, 0.3),
                (-1.2, 0.75, 0.3),
                (0.0, 0.75, 0.3),
                (1.2, 0.75, 0.3),
                (2.5, -0.75, 0.05),
            ],
            Item::Bin => &[(0.0, 0.0, 0.3)],
            Item::Bench => &[(-0.6, 0.0, 0.25), (0.6, 0.0, 0.25)],
            Item::NewsRacks => &[(-0.55, 0.0, 0.3), (0.0, 0.0, 0.3), (0.55, 0.0, 0.3)],
            Item::Cabinet => &[(-0.25, 0.0, 0.35), (0.25, 0.0, 0.35)],
            Item::UtilityPole => &[(0.0, 0.0, 0.15)],
            _ => &[],
        }
    }

    fn range(self) -> f32 {
        match self {
            Item::Shelter | Item::UtilityPole | Item::Wires | Item::Hedge | Item::Fence => LARGE,
            _ => SMALL,
        }
    }
}

/// One piece of furniture: where its foot is, which way its front faces
/// (yaw, 0 facing −Z) and how long it is stretched along its x.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub item: Item,
    pub at: DVec3,
    pub yaw: f64,
    pub length: f64,
}

/// A number in `[0, 1)` fixed by a place on the ground and `salt`.
fn roll(p: DVec3, salt: u64) -> f64 {
    let key = (p.x * 4.0) as i64 as u64 ^ ((p.z * 4.0) as i64 as u64).rotate_left(31);
    hash(key ^ salt.wrapping_mul(0x2545_f491_4f6c_dd1d))
}

/// The yaw that turns an item's −Z to face `dir` on the ground.
fn facing(dir: DVec3) -> f64 {
    (-dir.x).atan2(-dir.z)
}

/// The furniture along `segments` and at the corners of `nodes`, clear of
/// the tile's trees, poles and buildings.
pub fn place(tile: &Tile, graph: &RoadGraph, segments: &[SegId], nodes: &[NodeId]) -> Vec<Placed> {
    let mut out = Vec::new();
    curbs(graph, segments, &mut out);
    walks(graph, segments, &mut out);
    cabinets(graph, nodes, &mut out);
    let flat = |p: DVec3| DVec2::new(p.x, p.z);
    let stems: Vec<DVec2> = tile
        .trees
        .iter()
        .map(|t| flat(t.pos))
        .chain(tile.lights.iter().map(|l| flat(l.pos)))
        .collect();
    out.retain(|p| {
        let at = flat(p.at);
        let reach = if matches!(p.item, Item::Hedge | Item::Fence | Item::Wires) {
            0.0
        } else {
            1.0
        };
        stems.iter().all(|s| s.distance(at) > reach)
            && !tile.buildings.iter().any(|b| {
                b.footprint.first().is_some_and(|q| q.distance(at) < 200.0)
                    && inside(std::slice::from_ref(&b.footprint), at)
            })
    });
    out
}

/// Meters at the bays of downtown parking lanes, hydrants and bus stops at
/// theirs, all on the walk just behind the curb.
fn curbs(graph: &RoadGraph, segments: &[SegId], out: &mut Vec<Placed>) {
    let rule = Walks::new(graph);
    for &id in segments {
        let segment = &graph.segments[id as usize];
        let Some((strip, _)) = rule.of(segment) else {
            continue;
        };
        // Busy streets paved to the curb; side streets downtown are paved
        // too, but nobody meters them.
        let downtown = strip == 0.0 && segment.class != RoadClass::Residential;
        let middle = segment.centerline[segment.centerline.len() / 2];
        for &l in segment.lanes_fwd.iter().chain(&segment.lanes_back) {
            let lane = &graph.lanes[l as usize];
            if lane.kind != LaneKind::Parking {
                continue;
            }
            for (s, bay) in bays(lane, segment.class) {
                let (p, dir) = crate::route::at(&lane.path, s);
                let right = DVec3::new(-dir.z, 0.0, dir.x);
                // The curb is on the side of the lane away from the middle.
                let toward = if (p - middle).dot(right) > 0.0 {
                    right
                } else {
                    -right
                };
                let curb = p + toward * f64::from(lane.width / 2.0) + DVec3::Y * WALK;
                let back = facing(-toward);
                let mut put = |item, along: f64, behind: f64| {
                    out.push(Placed {
                        item,
                        at: curb + dir * along + toward * behind,
                        yaw: back,
                        length: 1.0,
                    })
                };
                match bay {
                    Bay::Car | Bay::Empty if downtown => put(Item::Meter, -3.1, 0.5),
                    Bay::Hydrant => put(Item::Hydrant, 0.0, 0.55),
                    Bay::Bus => put(Item::Shelter, 2.0, 1.6 + strip),
                    _ => {}
                }
            }
        }
    }
}

/// Along each walk: downtown, bins near the corners and benches, bike racks
/// and news racks between; where people live, utility poles and wires on
/// one side, and hedges and fences at the back of the walk.
fn walks(graph: &RoadGraph, segments: &[SegId], out: &mut Vec<Placed>) {
    let rule = Walks::new(graph);
    let walked: Vec<SegId> = segments
        .iter()
        .copied()
        .filter(|&s| {
            let segment = &graph.segments[s as usize];
            rule.of(segment).is_some() && street::stations(&segment.centerline).is_some()
        })
        .collect();
    let up = DVec3::Y * WALK;
    // Two walks per segment, left side first.
    for (k, walk) in street::walks(graph, &walked, &[]).iter().enumerate() {
        let segment = &graph.segments[walked[k / 2] as usize];
        let Some((strip, paved)) = rule.of(segment) else {
            continue;
        };
        let mut put = |item, at: DVec3, yaw: f64, length: f64| {
            out.push(Placed {
                item,
                at: at + up,
                yaw,
                length,
            })
        };
        if strip == 0.0 && segment.class != RoadClass::Residential {
            let spots = spots(walk, 11.0);
            let last = spots.len().saturating_sub(1);
            for (n, &(curb, _, away)) in spots.iter().enumerate() {
                let r = roll(curb, 3);
                let (item, behind) = match r {
                    _ if (n == 0 || n == last) && r < 0.6 => (Item::Bin, 0.7),
                    r if r < 0.12 => (Item::Bench, 1.5),
                    r if r < 0.2 => (Item::BikeRack, 0.9),
                    r if r < 0.27 && paved >= 3.0 => (Item::NewsRacks, 0.8),
                    r if r < 0.32 => (Item::Bin, 0.7),
                    _ => continue,
                };
                put(item, curb + away * behind, facing(-away), 1.0);
            }
            continue;
        }
        // Utility poles down one side of a residential street.
        let poles_here = (hash(segment.way_id as u64 ^ 0xb01e) < 0.5) == (walk.side > 0.0);
        if poles_here && segment.class == RoadClass::Residential {
            let feet: Vec<DVec3> = spots(walk, SPAN)
                .iter()
                .map(|&(curb, _, away)| curb + away * (strip / 2.0).max(0.45))
                .collect();
            for (n, &foot) in feet.iter().enumerate() {
                let next = feet
                    .get(n + 1)
                    .or(n.checked_sub(1).and_then(|m| feet.get(m)));
                let ahead = next.map_or(DVec3::X, |&q| (q - foot).with_y(0.0).normalize());
                // Crossarms square to the wires.
                put(Item::UtilityPole, foot, facing(ahead), 1.0);
                if let Some(&q) = feet.get(n + 1) {
                    let d = q - foot;
                    put(Item::Wires, foot, (-d.z).atan2(d.x), d.with_y(0.0).length());
                }
            }
        }
        // Hedges and fences in runs at the back of the walk, each run
        // ending in a gap for a driveway or a path.
        let back = strip + paved + 0.45;
        for (n, &(curb, _, away)) in spots(walk, FENCE).iter().enumerate() {
            let run = (k * 1000 + n / 6) as u64 ^ segment.way_id as u64;
            let item = match hash(run.wrapping_mul(131)) {
                r if r < 0.4 => Item::Hedge,
                r if r < 0.6 => Item::Fence,
                _ => continue,
            };
            if n % 6 != 5 {
                put(item, curb + away * back, facing(-away), FENCE);
            }
        }
    }
}

/// Points every `step` meters along a walk where it is kept, from `ENDS` in
/// from either end: the curb there, the way along and the way out from
/// the road.
fn spots(walk: &street::Walk, step: f64) -> Vec<(DVec3, DVec3, DVec3)> {
    let lengths: Vec<f64> = walk
        .stations
        .windows(2)
        .map(|w| (w[1].0 - w[0].0).with_y(0.0).length())
        .collect();
    let total: f64 = lengths.iter().sum();
    let mut spots = Vec::new();
    let (mut gone, mut next) = (0.0, ENDS);
    for (j, &len) in lengths.iter().enumerate() {
        while next <= gone + len && next <= total - ENDS {
            let t = (next - gone) / len.max(1e-9);
            next += step;
            if !walk.kept(j) {
                continue;
            }
            let ((a, ra), (b, rb)) = (walk.stations[j], walk.stations[j + 1]);
            let right = ra.lerp(rb, t) * walk.side;
            let across = walk.across[j][0] + (walk.across[j + 1][0] - walk.across[j][0]) * t;
            let curb = a.lerp(b, t) + right * across;
            spots.push((curb, (b - a).with_y(0.0).normalize(), right.normalize()));
        }
        gone += len;
    }
    spots
}

/// A signal cabinet at one corner of each signalized junction.
fn cabinets(graph: &RoadGraph, nodes: &[NodeId], out: &mut Vec<Placed>) {
    let rule = Walks::new(graph);
    for &id in nodes {
        if !matches!(graph.nodes[id as usize].control, Control::Signal(_)) {
            continue;
        }
        let Some((line, width)) = street::corners(graph, id, &rule).into_iter().next() else {
            continue;
        };
        let Some(stations) = street::stations(&line) else {
            continue;
        };
        let (p, r) = stations[stations.len() / 2];
        let out_dir = r.normalize();
        out.push(Placed {
            item: Item::Cabinet,
            at: p + out_dir * (width - 0.6).max(0.8) + DVec3::Y * WALK,
            yaw: facing(-out_dir),
            length: 1.0,
        });
    }
}

/// Where the sturdy pieces stand, as posts for the player's car.
pub fn posts(placed: &[Placed]) -> Vec<(DVec2, f32)> {
    placed
        .iter()
        .flat_map(|p| {
            let turn = bevy::math::DQuat::from_rotation_y(p.yaw);
            p.item.posts().iter().map(move |&(x, z, r)| {
                let q = p.at + turn * DVec3::new(x, 0.0, z);
                (DVec2::new(q.x, q.z), r)
            })
        })
        .collect()
}

/// One mesh per item, colored by vertex, sharing one material.
#[derive(Resource, Clone)]
pub struct FurnitureKit {
    meshes: Vec<Handle<Mesh>>,
    painted: Handle<StandardMaterial>,
}

impl FurnitureKit {
    pub fn get(world: &mut World) -> FurnitureKit {
        if let Some(kit) = world.get_resource::<FurnitureKit>() {
            return kit.clone();
        }
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let meshes = ITEMS.iter().map(|&item| meshes.add(model(item))).collect();
        let painted = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: Color::WHITE,
                perceptual_roughness: 0.65,
                reflectance: 0.35,
                ..default()
            });
        let kit = FurnitureKit { meshes, painted };
        world.insert_resource(kit.clone());
        kit
    }

    /// The piece, its position relative to `corner`, under `root`.
    pub fn part(&self, p: &Placed, corner: DVec3, root: Entity) -> Part {
        let stretch = if matches!(p.item, Item::Hedge | Item::Wires) {
            p.length as f32
        } else {
            1.0
        };
        let index = ITEMS
            .iter()
            .position(|&i| i == p.item)
            .expect("every item has a model");
        (
            Mesh3d(self.meshes[index].clone()),
            MeshMaterial3d(self.painted.clone()),
            Transform::from_translation((p.at - corner).as_vec3())
                .with_rotation(Quat::from_rotation_y(p.yaw as f32))
                .with_scale(Vec3::new(stretch, 1.0, 1.0)),
            shown(p.item.range(), FADE),
            ChildOf(root),
        )
    }
}

type Rgb = [f32; 3];
const DARK: Rgb = [0.13, 0.13, 0.14];
const STEEL: Rgb = [0.42, 0.44, 0.47];
const WOOD: Rgb = [0.34, 0.27, 0.2];
const YELLOW: Rgb = [0.86, 0.64, 0.08];
const GLASS: Rgb = [0.15, 0.19, 0.21];
/// A shelter's panes, pale with the sky they reflect.
const PANE: Rgb = [0.42, 0.5, 0.54];

/// A box of `size` centered on `at`.
pub(super) fn block(size: Vec3, at: Vec3, rgb: Rgb) -> Mesh {
    let mesh = Cuboid::from_size(size).mesh().build().translated_by(at);
    paint_mesh(mesh, |_| Color::srgb(rgb[0], rgb[1], rgb[2]))
}

/// An upright round post of radius `r` and height `h` standing on `at`.
fn post(r: f32, h: f32, at: Vec3, rgb: Rgb) -> Mesh {
    let mesh = Cylinder::new(r, h)
        .mesh()
        .resolution(8)
        .build()
        .translated_by(at + Vec3::Y * h / 2.0);
    paint_mesh(mesh, |_| Color::srgb(rgb[0], rgb[1], rgb[2]))
}

pub(super) fn join(parts: Vec<Mesh>) -> Mesh {
    let mut parts = parts.into_iter();
    let mut mesh = parts.next().expect("a model has parts");
    for part in parts {
        mesh.merge(&part).expect("parts share attributes");
    }
    mesh
}

/// An item's model, its foot at the origin, its front toward −Z and its
/// length along x.
fn model(item: Item) -> Mesh {
    let v = Vec3::new;
    match item {
        Item::Meter => join(vec![
            post(0.035, 1.05, Vec3::ZERO, DARK),
            block(v(0.2, 0.3, 0.16), v(0.0, 1.2, 0.0), [0.4, 0.43, 0.48]),
            block(
                v(0.13, 0.08, 0.01),
                v(0.0, 1.27, -0.085),
                [0.05, 0.08, 0.07],
            ),
            block(v(0.22, 0.05, 0.18), v(0.0, 1.37, 0.0), [0.28, 0.3, 0.34]),
        ]),
        Item::Hydrant => join(vec![
            post(0.17, 0.06, Vec3::ZERO, DARK),
            post(0.12, 0.62, v(0.0, 0.06, 0.0), YELLOW),
            post(0.135, 0.08, v(0.0, 0.62, 0.0), YELLOW),
            post(0.08, 0.1, v(0.0, 0.7, 0.0), YELLOW),
            post(0.035, 0.06, v(0.0, 0.8, 0.0), YELLOW),
            block(v(0.42, 0.09, 0.09), v(0.0, 0.45, 0.0), YELLOW),
            block(v(0.13, 0.13, 0.22), v(0.0, 0.42, -0.13), YELLOW),
        ]),
        Item::Shelter => {
            let mut parts = vec![
                block(v(4.3, 0.12, 1.9), v(0.0, 2.52, 0.0), [0.55, 0.57, 0.6]),
                block(v(4.0, 1.9, 0.03), v(0.0, 1.35, 0.85), PANE),
                block(v(1.3, 1.9, 0.18), v(1.4, 1.38, 0.76), [0.88, 0.87, 0.82]),
                block(v(2.0, 0.06, 0.42), v(-0.6, 0.46, 0.55), [0.35, 0.36, 0.38]),
                post(0.04, 2.9, v(2.5, 0.0, -0.75), DARK),
                block(v(0.03, 0.5, 0.42), v(2.5, 2.6, -0.75), [0.1, 0.28, 0.6]),
                block(v(0.035, 0.1, 0.43), v(2.5, 2.42, -0.75), [0.92, 0.92, 0.9]),
            ];
            for x in [-2.05f32, 2.05] {
                parts.push(block(v(0.03, 1.9, 1.4), v(x, 1.35, 0.15), PANE));
                for z in [-0.85f32, 0.85] {
                    parts.push(post(0.045, 2.46, v(x, 0.0, z), DARK));
                }
            }
            join(parts)
        }
        Item::Bin => join(vec![
            post(0.28, 0.9, Vec3::ZERO, [0.12, 0.15, 0.13]),
            post(0.29, 0.05, v(0.0, 0.62, 0.0), [0.25, 0.28, 0.26]),
            post(0.3, 0.08, v(0.0, 0.9, 0.0), [0.18, 0.21, 0.19]),
            post(0.17, 0.1, v(0.0, 0.98, 0.0), DARK),
        ]),
        Item::Bench => {
            let wood = [0.42, 0.29, 0.17];
            let mut parts = vec![
                block(v(1.8, 0.06, 0.45), v(0.0, 0.45, 0.0), wood),
                block(v(1.8, 0.38, 0.05), v(0.0, 0.76, 0.24), wood),
            ];
            for x in [-0.8f32, 0.8] {
                parts.push(block(v(0.06, 0.45, 0.42), v(x, 0.225, 0.0), DARK));
                parts.push(block(v(0.06, 0.06, 0.45), v(x, 0.66, 0.0), DARK));
                parts.push(block(v(0.05, 0.5, 0.05), v(x, 0.7, 0.25), DARK));
            }
            join(parts)
        }
        Item::BikeRack => {
            let mut parts = Vec::new();
            for x in [-0.4f32, 0.4] {
                for z in [-0.33f32, 0.33] {
                    parts.push(post(0.03, 0.85, v(x, 0.0, z), STEEL));
                }
                parts.push(block(v(0.06, 0.06, 0.72), v(x, 0.85, 0.0), STEEL));
            }
            join(parts)
        }
        Item::NewsRacks => {
            let colors = [[0.15, 0.3, 0.6], [0.72, 0.12, 0.1], [0.88, 0.74, 0.16]];
            let mut parts = Vec::new();
            for (k, rgb) in colors.into_iter().enumerate() {
                let x = (k as f32 - 1.0) * 0.55;
                parts.push(block(v(0.38, 0.18, 0.34), v(x, 0.09, 0.0), DARK));
                parts.push(block(v(0.5, 0.9, 0.44), v(x, 0.63, 0.0), rgb));
                parts.push(block(v(0.36, 0.3, 0.01), v(x, 0.85, -0.225), GLASS));
            }
            join(parts)
        }
        Item::Cabinet => join(vec![
            block(v(1.2, 0.1, 0.8), v(0.0, 0.05, 0.0), [0.6, 0.6, 0.58]),
            block(v(0.95, 1.45, 0.6), v(0.0, 0.825, 0.0), [0.56, 0.58, 0.55]),
            block(v(1.0, 0.05, 0.65), v(0.0, 1.57, 0.0), [0.48, 0.5, 0.48]),
        ]),
        Item::UtilityPole => {
            let mut parts = vec![
                post(0.14, 10.6, Vec3::ZERO, WOOD),
                block(v(2.4, 0.1, 0.1), v(0.0, 9.7, 0.0), [0.4, 0.33, 0.25]),
                block(v(1.6, 0.09, 0.09), v(0.0, 8.6, 0.0), [0.4, 0.33, 0.25]),
            ];
            for x in [-1.05f32, 0.0, 1.05] {
                parts.push(post(0.04, 0.16, v(x, 9.75, 0.0), [0.75, 0.75, 0.72]));
            }
            join(parts)
        }
        Item::Wires => wires(),
        Item::Hedge => join(vec![
            block(v(1.02, 1.0, 0.75), v(0.0, 0.5, 0.0), [0.15, 0.25, 0.11]),
            block(v(0.98, 0.14, 0.62), v(0.0, 1.06, 0.0), [0.18, 0.3, 0.12]),
        ]),
        Item::Fence => {
            let white = [0.88, 0.87, 0.84];
            let half = FENCE as f32 / 2.0;
            let mut parts = vec![
                block(v(FENCE as f32, 0.07, 0.03), v(0.0, 0.3, 0.02), white),
                block(v(FENCE as f32, 0.07, 0.03), v(0.0, 0.75, 0.02), white),
            ];
            for x in [-half, half] {
                parts.push(block(v(0.09, 1.1, 0.09), v(x, 0.55, 0.0), white));
            }
            // Pickets as their front and back only: their edges are too thin
            // to see, and a box's six faces would triple the fence's cost.
            let pickets = (FENCE / 0.15) as usize;
            let quads: Vec<([Vec3; 4], Vec3)> = (0..pickets)
                .flat_map(|k| {
                    let x = -half + 0.075 + k as f32 * 0.15;
                    let (l, r) = (x - 0.04, x + 0.04);
                    [(-0.02, -Vec3::Z), (0.0, Vec3::Z)].map(|(z, out)| {
                        let at = |x: f32, y: f32| v(x, y, z);
                        let corners = if out.z < 0.0 {
                            [at(r, 0.0), at(l, 0.0), at(l, 0.95), at(r, 0.95)]
                        } else {
                            [at(l, 0.0), at(r, 0.0), at(r, 0.95), at(l, 0.95)]
                        };
                        (corners, out)
                    })
                })
                .collect();
            parts.push(faces(&quads, white));
            join(parts)
        }
    }
}

/// Flat quads, each from its corners counter-clockwise as seen from the
/// side its normal faces, colored `rgb`.
fn faces(quads: &[([Vec3; 4], Vec3)], rgb: Rgb) -> Mesh {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    for (corners, out) in quads {
        let k = positions.len() as u32;
        positions.extend(corners.map(|c| c.to_array()));
        normals.extend([out.to_array(); 4]);
        indices.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
    }
    flat_colored(positions, normals, indices, rgb)
}

/// The attributes every furniture model carries, from positions, normals
/// and triangles, colored `rgb`.
fn flat_colored(
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
    rgb: Rgb,
) -> Mesh {
    let n = positions.len();
    let color = Color::srgb(rgb[0], rgb[1], rgb[2])
        .to_linear()
        .to_f32_array();
    Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; n])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![color; n])
    .with_inserted_indices(bevy::mesh::Indices::U32(indices))
}

/// Wires a meter long along x, sagging between the insulators of two
/// poles: stretched to the span, they sag the same for every span. Each is
/// a thin three-sided tube, its rings shared between its pieces.
fn wires() -> Mesh {
    const PIECES: u32 = 8;
    const SAG: f32 = 0.55;
    const R: f32 = 0.014;
    let (mut positions, mut normals, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for (y, z) in [
        (9.85, -1.05f32),
        (9.85, 0.0),
        (9.85, 1.05),
        (8.68, -0.7),
        (8.68, 0.7),
    ] {
        let first = positions.len() as u32;
        for k in 0..=PIECES {
            let t = k as f32 / PIECES as f32;
            let at = Vec3::new(t, y - SAG * 4.0 * t * (1.0 - t), z);
            for j in 0..3 {
                let a = j as f32 * std::f32::consts::TAU / 3.0;
                let out = Vec3::new(0.0, a.cos(), a.sin());
                positions.push((at + out * R).to_array());
                normals.push(out.to_array());
            }
        }
        for k in 0..PIECES {
            for j in 0..3 {
                let (a, b) = (first + 3 * k + j, first + 3 * k + (j + 1) % 3);
                indices.extend([a, b, b + 3, a, b + 3, a + 3]);
            }
        }
    }
    flat_colored(positions, normals, indices, [0.06, 0.06, 0.06])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_stand_on_the_ground_facing_the_road() {
        for item in ITEMS {
            let mesh = model(item);
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("{item:?} has positions");
            };
            let low = p.iter().map(|q| q[1]).fold(f32::INFINITY, f32::min);
            let high = p.iter().map(|q| q[1]).fold(f32::NEG_INFINITY, f32::max);
            assert!(
                low.abs() < 0.01 || item == Item::Wires,
                "{item:?} starts at {low}"
            );
            assert!(high < 11.0 && high > 0.3, "{item:?} reaches {high}");
        }
    }

    #[test]
    fn posts_turn_with_the_piece() {
        let shelter = Placed {
            item: Item::Shelter,
            at: DVec3::new(10.0, 0.0, 20.0),
            yaw: std::f64::consts::FRAC_PI_2,
            length: 1.0,
        };
        // Turned a quarter left, its length runs north and south.
        let posts = posts(&[shelter]);
        assert!(posts.iter().all(|(p, _)| (p.x - 10.0).abs() < 1.0));
        let reach = posts.iter().map(|(p, _)| (p.y - 20.0).abs());
        assert!(reach.fold(0.0, f64::max) > 2.0);
    }
}
