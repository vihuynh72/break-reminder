//! Green guide signs in the gores of freeway exits, where the ramp leaves. An
//! exit the map does not know the way of has none. `signs` says where they
//! all stand, for drawing them and for the car to meet.

mod face;
pub mod letters;

use crate::world::shape::{length, station};
use crate::world::{Geometry, TileId};
use bevy::{math::DVec3, prelude::*};
use face::Face;
use letters::{On, LETTERS};
use pitstop_map::{
    graph::{NodeId, RoadClass, RoadGraph, SegId, Segment},
    tile::tile_of,
};
use pitstop_vehicle::collide::Post;
use std::collections::HashMap;
use std::f64::consts::TAU;

/// From the ground to the lower edge of a sign, m.
const LOW: f64 = 2.1;
/// A gore this wide has room for its sign, m, and that sign's unit.
const NOSE: f64 = 3.0;
const EXIT: f32 = 0.45;
/// Radius of a sign's legs, m.
const LEG: f64 = 0.05;
const METAL: Color = Color::srgb(0.55, 0.56, 0.57);

/// The sign in the gore of an exit, for the drivers of the freeway.
pub struct Sign {
    /// The middle of its foot, at the road's height.
    pub foot: DVec3,
    /// To the right of the drivers it faces.
    right: DVec3,
    /// The exit's number.
    number: String,
    /// The way the ramp goes: `1` to the right, `-1` to the left.
    side: f32,
}

impl Sign {
    /// The foot, the radius and the height of each of its legs, m. They stand
    /// right behind it.
    fn legs(&self) -> [(DVec3, f64, f64); 2] {
        let (foot, ahead) = (self.foot, DVec3::Y.cross(self.right));
        [-0.6, 0.6].map(|out| (foot + self.right * out + ahead * 0.08, LEG, LOW + 1.5))
    }

    /// What the car meets.
    pub fn posts(&self) -> impl Iterator<Item = Post> {
        let legs = self.legs().into_iter();
        legs.map(|(foot, radius, height)| Post::standing(foot, radius, height))
    }
}

/// Every sign, by the tile it stands in.
pub fn signs(graph: &RoadGraph) -> HashMap<TileId, Vec<Sign>> {
    let mut tiles: HashMap<TileId, Vec<Sign>> = HashMap::new();
    for sign in gores(graph) {
        let tile = tile_of(sign.foot.x, sign.foot.z);
        tiles.entry(tile).or_default().push(sign);
    }
    tiles
}

/// The roads of a kind that leave `node`, or with `out` false come to it.
fn roads(
    graph: &RoadGraph,
    node: NodeId,
    class: RoadClass,
    out: bool,
) -> impl Iterator<Item = SegId> + '_ {
    let all = graph.nodes[node as usize].segments.iter().copied();
    all.filter(move |&s| {
        let segment = &graph.segments[s as usize];
        segment.class == class && node == if out { segment.from } else { segment.to }
    })
}

/// The freeway that leaves `node`, or comes to it: of several, the widest.
fn freeway(graph: &RoadGraph, node: NodeId, out: bool) -> Option<SegId> {
    roads(graph, node, RoadClass::Motorway, out)
        .max_by_key(|&s| graph.segments[s as usize].lanes_fwd.len())
}

/// The ramps that leave the freeway at `node`.
fn ramps(graph: &RoadGraph, node: NodeId) -> Vec<SegId> {
    let on = freeway(graph, node, false);
    let ramps = on.map(|_| roads(graph, node, RoadClass::Ramp, true));
    ramps.into_iter().flatten().collect()
}

/// A stretch of freeway on the way down the road from a node.
struct Piece {
    segment: SegId,
    /// Meters from the node to where it begins.
    from: f64,
}

fn pieces(graph: &RoadGraph, node: NodeId, far: f64) -> impl Iterator<Item = Piece> + '_ {
    let (mut node, mut run) = (node, 0.0);
    std::iter::from_fn(move || {
        let id = freeway(graph, node, true).filter(|_| run < far)?;
        let segment = &graph.segments[id as usize];
        let line = &segment.centerline;
        let gap = |n: NodeId, p: DVec3| (graph.nodes[n as usize].pos - p).with_y(0.0).length();
        let from = run + gap(node, line[0]);
        run = from + length(line) + gap(segment.to, line[line.len() - 1]);
        node = segment.to;
        Some(Piece { segment: id, from })
    })
}

/// Where the road is `far` meters along `pieces`: the piece, the middle of
/// its pavement and the right of its drivers. `None` within a joint.
fn at(graph: &RoadGraph, pieces: &[Piece], far: f64) -> Option<(SegId, DVec3, DVec3)> {
    pieces.iter().find_map(|piece| {
        let line = &graph.segments[piece.segment as usize].centerline;
        let s = far - piece.from;
        let (p, right) = station(line, s);
        (0.0..=length(line))
            .contains(&s)
            .then_some((piece.segment, p, right))
    })
}

/// The number on an exit's signs: "1D-2" for a ramp that the map has as both
/// 1D and 2.
fn number(ramp: &Segment) -> String {
    ramp.exit.replace(';', "-")
}

/// How far right of the freeway's middle its lanes to `ramp` end at `node`.
fn lanes_to(graph: &RoadGraph, node: NodeId, ramp: SegId) -> Option<f64> {
    let segment = &graph.segments[freeway(graph, node, false)? as usize];
    let line = &segment.centerline;
    let (end, right) = station(line, length(line));
    let lanes = segment.lanes_fwd.iter().map(|&l| &graph.lanes[l as usize]);
    let to = |&c: &u32| graph.lanes[graph.connections[c as usize].to as usize].segment;
    let lanes = lanes.filter(|lane| lane.outgoing.iter().map(to).any(|to| to == ramp));
    let offsets: Vec<f64> = lanes
        .map(|lane| (lane.path[lane.path.len() - 1] - end).dot(right))
        .collect();
    let n = offsets.len();
    (n > 0).then(|| offsets.iter().sum::<f64>() / n as f64)
}

/// The sign between the freeway and each ramp that leaves it, where the two
/// have parted.
fn gores(graph: &RoadGraph) -> impl Iterator<Item = Sign> + '_ {
    let nodes = 0..graph.nodes.len() as NodeId;
    let exits = nodes.flat_map(move |n| ramps(graph, n).into_iter().map(move |ramp| (n, ramp)));
    exits.filter_map(move |(node, id)| {
        let ramp = &graph.segments[id as usize];
        if ramp.places.is_empty() {
            return None;
        }
        let middle = lanes_to(graph, node, id)?;
        let pieces: Vec<Piece> = pieces(graph, node, 400.0).collect();
        let len = length(&ramp.centerline);
        (0..=(len / 2.0) as u32).find_map(|k| {
            let far = 2.0 * f64::from(k);
            let (p, right) = station(&ramp.centerline, far);
            let (s, q, main) = at(graph, &pieces, far)?;
            let main = main * middle.signum();
            let road = &graph.segments[s as usize];
            let edge = q + main * f64::from(road.width) / 2.0;
            let gap = (p - edge).dot(main) - f64::from(ramp.width) / 2.0;
            (gap > NOSE && !ramp.bridge && !road.bridge).then(|| Sign {
                foot: (edge + main * gap / 2.0).with_y((p.y + q.y) / 2.0),
                right,
                number: number(ramp),
                side: middle.signum() as f32,
            })
        })
    })
}

/// Draws one tile's signs with their legs. `ground` is how high the land lies
/// at a place.
pub fn build(geometry: &mut Geometry, signs: &[Sign], ground: impl Fn(f64, f64) -> f64) {
    for sign in signs {
        for (foot, radius, high) in sign.legs() {
            let low = ground(foot.x, foot.z).min(foot.y) - 0.5;
            tube(
                geometry,
                foot.with_y(low),
                foot + DVec3::Y * high,
                radius,
                8,
            );
        }
        let mut face = Face {
            geometry,
            foot: sign.foot + DVec3::Y * LOW,
            right: sign.right,
            scale: EXIT,
        };
        let number = sign.number.as_str();
        let size = Vec2::new(5.0, if number.is_empty() { 4.2 } else { 5.6 });
        face.board(size.with_x(0.0) / 2.0, size);
        for (text, y) in [("EXIT", size.y - 1.5), (number, 2.6)] {
            let wide = LETTERS.width(On::Green, text);
            face.text(text, [0.0, y], wide, 1.0, On::Green);
        }
        face.arrow(Vec2::new(0.0, 1.35), 1.9, sign.side);
    }
}

/// A round bar from `a` to `b`.
fn tube(geometry: &mut Geometry, a: DVec3, b: DVec3, radius: f64, sides: u32) {
    let along = (b - a).normalize();
    let across = along.any_orthonormal_vector();
    let up = along.cross(across);
    let first = geometry.vertex_count();
    for k in 0..sides {
        let (sin, cos) = (TAU * f64::from(k) / f64::from(sides)).sin_cos();
        let out = across * cos + up * sin;
        for end in [a, b] {
            geometry.vertex(end + out * radius, out.as_vec3(), LETTERS.plain, METAL);
        }
    }
    for k in 0..sides {
        let (i, j) = (first + 2 * k, first + 2 * ((k + 1) % sides));
        geometry.quad([i, j, j + 1, i + 1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::markings::freeway::tests::exit;

    #[test]
    fn the_exit_is_named_in_its_gore() {
        let mut graph = exit();
        assert_eq!(gores(&graph).count(), 0, "it is not known where it leads");
        graph.segments[2].exit = "5B".to_string();
        graph.segments[2].places = vec!["Santa Cruz".to_string()];
        let gore: Vec<Sign> = gores(&graph).collect();
        let [sign] = &gore[..] else {
            panic!("{} signs", gore.len())
        };
        assert_eq!((sign.number.as_str(), sign.side), ("5B", 1.0));
        // Between the freeway's edge at 3.0 and the ramp's left one.
        let foot = sign.foot;
        let ramp = 1.8 + (-foot.z - 510.0) / 10.0 - 3.6;
        assert!(foot.x > 3.0 && foot.x < ramp, "{foot}, ramp at {ramp}");
    }
}
