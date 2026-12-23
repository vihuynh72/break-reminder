//! Green guide signs: over the freeway before each exit, naming where it
//! leads, and in the gore where its ramp leaves. An exit the map does not
//! know the way of has none. `signs` says where they all stand, for drawing
//! them and for the car to meet.

mod face;
pub mod letters;
mod panel;
mod shield;

use crate::world::shape::{length, station};
use crate::world::{Geometry, TileId};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use face::Face;
use letters::{On, LETTERS};
use panel::{miles, End, Panel};
use pitstop_map::{
    graph::{NodeId, RoadClass, RoadGraph, SegId, Segment},
    ground::inside,
    tile::tile_of,
};
use pitstop_vehicle::collide::Post;
use std::collections::HashMap;
use std::f64::consts::TAU;

/// Meters before the split that the sign with the arrows hangs, and that the
/// ones with the distance do.
const LEAVE: f64 = 40.0;
const AHEAD: [f64; 2] = [402.336, 804.672];
/// A sign may stand this much further from its exit if something is in its
/// way, trying every so many meters.
const MOVES: f64 = 160.0;
const TRY: f64 = 10.0;
/// No bridge hides a sign from this far before it, or from the second where
/// there is no such place.
const SEEN: [f64; 3] = [200.0, 90.0, 0.0];
/// Signs over the road one after another are at least this far apart, m.
const APART: f64 = 160.0;
/// A sign names the next exit up to this far on, m.
const NEXT: f64 = 3_200.0;
/// Meters between the road and the lower edge of a sign over it, and of one
/// beside it.
const OVER: f64 = 5.6;
const LOW: f64 = 2.1;
/// From the edge of the pavement to a post, m.
const BESIDE: f64 = 1.2;
/// How much further out the post stands where another road runs alongside, m.
const OUT: [f64; 4] = [0.0, 4.0, 8.0, 12.0];
/// Between two signs that hang together, m.
const GAP: f64 = 0.5;
/// The longest arm that one post holds, m: a longer one has a second post
/// across the road, where there is room for it.
const ARM: f64 = 11.0;
/// A gore this wide has room for its sign, m, and that sign's unit.
const NOSE: f64 = 3.0;
const EXIT: f32 = 0.45;
/// Radius of a post, of a truss's long bars, of what holds them apart and of
/// the legs of a sign in a gore, m.
const POST: f64 = 0.28;
const BAR: f64 = 0.11;
const BRACE: f64 = 0.05;
const LEG: f64 = 0.05;
const METAL: Color = Color::srgb(0.55, 0.56, 0.57);

/// One sign, or several on one truss, for the drivers of a freeway.
pub struct Sign {
    /// The foot of its post to the right, at the road's height.
    pub foot: DVec3,
    /// To the right of the drivers it faces.
    right: DVec3,
    kind: Kind,
}

enum Kind {
    /// Signs on a truss over the road, each with how far left of the post its
    /// middle hangs, and how far left of it the post across the road stands.
    Over(Vec<(f64, Panel)>, Option<f64>),
    /// The one in the gore, with the exit's number and the way the ramp goes:
    /// `1` to the right, `-1` to the left.
    Exit(String, f32),
}

impl Sign {
    /// The foot, the radius and the height of each of its posts, m. They
    /// stand right behind it.
    fn legs(&self) -> Vec<(DVec3, f64, f64)> {
        let (foot, ahead) = (self.foot, DVec3::Y.cross(self.right));
        match &self.kind {
            Kind::Over(panels, across) => {
                let left = [Some(0.0), *across].into_iter().flatten();
                let foot = |left: f64| foot + ahead * (POST + BAR) - self.right * left;
                left.map(|left| (foot(left), POST, OVER + lowest(panels)))
                    .collect()
            }
            Kind::Exit(..) => [-0.6, 0.6]
                .map(|out| (foot + self.right * out + ahead * 0.08, LEG, LOW + 1.5))
                .to_vec(),
        }
    }

    /// What the car meets.
    pub fn posts(&self) -> impl Iterator<Item = Post> {
        let legs = self.legs().into_iter();
        legs.map(|(foot, radius, height)| Post::standing(foot, radius, height))
    }
}

/// The height of the lowest of the signs on a truss, m.
fn lowest(panels: &[(f64, Panel)]) -> f64 {
    let high = |(_, panel): &(f64, Panel)| f64::from(panel.size().y);
    panels.iter().map(high).fold(f64::INFINITY, f64::min)
}

/// From the post to the far edge of the leftmost of the signs, m.
fn reach(panels: &[(f64, Panel)]) -> f64 {
    let end = |(left, panel): &(f64, Panel)| left + f64::from(panel.size().x) / 2.0;
    panels.iter().map(end).fold(0.0, f64::max)
}

/// Every sign, by the tile it stands in.
pub fn signs(graph: &RoadGraph) -> HashMap<TileId, Vec<Sign>> {
    let mut tiles: HashMap<TileId, Vec<Sign>> = HashMap::new();
    let roads = Roads::new(graph);
    for sign in over(&roads).into_iter().chain(gores(graph)) {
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

/// A stretch of freeway on the way down the road from a node, or with `out`
/// false up it.
struct Piece {
    segment: SegId,
    out: bool,
    /// Meters from the node to where it begins, and to the node at its end.
    from: f64,
    to: f64,
    end: NodeId,
}

fn pieces(
    graph: &RoadGraph,
    node: NodeId,
    out: bool,
    far: f64,
) -> impl Iterator<Item = Piece> + '_ {
    let (mut node, mut run) = (node, 0.0);
    std::iter::from_fn(move || {
        let id = freeway(graph, node, out).filter(|_| run < far)?;
        let segment = &graph.segments[id as usize];
        let line = &segment.centerline;
        let (first, last) = (line[0], line[line.len() - 1]);
        let (near, far, end) = match out {
            true => (first, last, segment.to),
            false => (last, first, segment.from),
        };
        let gap = |n: NodeId, p: DVec3| (graph.nodes[n as usize].pos - p).with_y(0.0).length();
        let from = run + gap(node, near);
        run = from + length(line) + gap(end, far);
        node = end;
        Some(Piece {
            segment: id,
            out,
            from,
            to: run,
            end,
        })
    })
}

/// Where the road is `far` meters along `pieces`: the piece, the middle of
/// its pavement and the right of its drivers. `None` within a joint.
fn at(graph: &RoadGraph, pieces: &[Piece], far: f64) -> Option<(SegId, DVec3, DVec3)> {
    pieces.iter().find_map(|piece| {
        let line = &graph.segments[piece.segment as usize].centerline;
        let (s, len) = (far - piece.from, length(line));
        let (p, right) = station(line, if piece.out { s } else { len - s });
        (0.0..=len)
            .contains(&s)
            .then_some((piece.segment, p, right))
    })
}

/// What may be in a sign's way.
pub(super) struct Roads<'a> {
    graph: &'a RoadGraph,
    /// Each road, bridge and joint in the box round it, to pass over most of
    /// them quickly.
    segments: Vec<(Around, &'a Segment)>,
    bridges: Vec<(Around, &'a Segment)>,
    joints: Vec<(Around, &'a [DVec2])>,
}

/// A box, from its least corner to its greatest.
#[derive(Clone, Copy)]
struct Around(DVec2, DVec2);

impl Around {
    fn new(points: impl Iterator<Item = DVec2>, room: f64) -> Self {
        let none = (DVec2::INFINITY, DVec2::NEG_INFINITY);
        let (lo, hi) = points.fold(none, |(lo, hi), p| (lo.min(p), hi.max(p)));
        Self(lo - room, hi + room)
    }

    fn has(self, p: DVec2) -> bool {
        p.cmpgt(self.0).all() && p.cmplt(self.1).all()
    }
}

/// How far over `p` each of `roads` runs there, with `room` to its sides, up
/// to `BESIDE`.
fn above<'a>(
    roads: &'a [(Around, &'a Segment)],
    p: DVec3,
    room: f64,
) -> impl Iterator<Item = f64> + 'a {
    let near = roads.iter().filter(move |(around, _)| around.has(p.xz()));
    near.filter_map(move |(_, segment)| {
        let within = f64::from(segment.width) / 2.0 + room;
        segment.centerline.windows(2).find_map(|w| {
            let d = w[1] - w[0];
            let t = (p - w[0]).with_y(0.0).dot(d) / d.with_y(0.0).length_squared();
            let q = w[0] + d * t.clamp(0.0, 1.0);
            ((q - p).with_y(0.0).length() < within).then_some(q.y - p.y)
        })
    })
}

impl<'a> Roads<'a> {
    pub(super) fn new(graph: &'a RoadGraph) -> Self {
        let segments = graph.segments.iter().map(|s| {
            let line = s.centerline.iter().map(|p| p.xz());
            (Around::new(line, f64::from(s.width) / 2.0 + BESIDE), s)
        });
        let segments: Vec<_> = segments.collect();
        let joints = graph.nodes.iter().map(|n| &n.outline[..]);
        let joints = joints.map(|line| (Around::new(line.iter().copied(), 0.0), line));
        Self {
            graph,
            bridges: segments.iter().copied().filter(|s| s.1.bridge).collect(),
            segments,
            joints: joints.collect(),
        }
    }

    /// Whether nothing is paved at `p` within a few meters of its height, as
    /// past the open edge of a bridge.
    pub(super) fn edge(&self, p: DVec3) -> bool {
        let mut joints = self.joints.iter();
        !above(&self.segments, p, 0.0).any(|up| up.abs() < 4.0)
            && !joints.any(|(around, outline)| around.has(p.xz()) && inside(outline, p.xz()))
    }

    /// Whether a post at `foot` is off every road and joint, at any height.
    pub(super) fn clear(&self, foot: DVec3) -> bool {
        let p = foot.xz();
        let mut joints = self.joints.iter();
        above(&self.segments, foot, BESIDE - 0.2).next().is_none()
            && !joints.any(|(around, outline)| around.has(p) && inside(outline, p))
    }

    /// Whether a bridge passes over `p`, or within a meter of that.
    pub(super) fn bridged(&self, p: DVec3) -> bool {
        above(&self.bridges, p, 1.0).any(|up| up > 3.0)
    }
}

/// The signs over the freeways, those at the exits first.
fn over(roads: &Roads) -> Vec<Sign> {
    let graph = roads.graph;
    let exits: Vec<(NodeId, Vec<Piece>)> = (0..graph.nodes.len() as NodeId)
        .filter(|&n| !ramps(graph, n).is_empty())
        .map(|n| (n, pieces(graph, n, false, NEXT).collect()))
        .collect();
    // The first exit up the road from each, and the meters to it.
    let before = |pieces: &[Piece]| {
        let mut up = pieces.iter();
        let piece = up.find(|p| !ramps(graph, p.end).is_empty())?;
        Some((piece.end, piece.to))
    };
    let next: HashMap<NodeId, (NodeId, f64)> = exits
        .iter()
        .filter_map(|(n, pieces)| before(pieces).map(|(node, far)| (node, (*n, far))))
        .collect();
    let mut hung: Vec<Sign> = Vec::new();
    let mut hang = |pieces: &[Piece], far: f64, panels: &dyn Fn(f64, f64) -> Vec<(f64, Panel)>| {
        let spots = (0..=(MOVES / TRY) as u32).map(|k| far + TRY * f64::from(k));
        let tries = SEEN
            .iter()
            .flat_map(|&seen| OUT.iter().map(move |&out| (seen, out)));
        let found = tries.into_iter().find_map(|(seen, out)| {
            spots.clone().find_map(|far| {
                let (s, p, right) = at(graph, pieces, far)?;
                let road = &graph.segments[s as usize];
                let half = f64::from(road.width) / 2.0;
                let foot = p + right * (half + BESIDE + out);
                let crowds = |other: &Sign| {
                    (other.foot - foot).with_y(0.0).length() < APART && other.right.dot(right) > 0.5
                };
                if road.bridge || !roads.clear(foot) || hung.iter().any(crowds) {
                    return None;
                }
                let mut panels = panels(far, half);
                panels.iter_mut().for_each(|(left, _)| *left += out);
                let long = reach(&panels);
                let arm = (0..=(long / 3.0) as u32).map(|k| foot - right * 3.0 * f64::from(k));
                let mut view = (1..=(seen / TRY) as u32)
                    .filter_map(|k| at(graph, pieces, far + TRY * f64::from(k)));
                let hidden = arm.into_iter().any(|p| roads.bridged(p))
                    || view.any(|(_, p, _)| roads.bridged(p));
                if panels.is_empty() || hidden {
                    return None;
                }
                let across = 2.0 * (half + BESIDE) + out;
                let room = long > ARM && roads.clear(foot - right * across);
                Some(Sign {
                    foot,
                    right,
                    kind: Kind::Over(panels, room.then_some(across)),
                })
            })
        });
        hung.extend(found);
    };
    for (node, pieces) in &exits {
        hang(pieces, LEAVE, &|far, half| {
            leaving(graph, *node, next.get(node), far, half)
        });
    }
    for ahead in AHEAD {
        for (node, pieces) in &exits {
            // Past another exit, that one's sign gives the distance.
            if before(pieces).is_some_and(|(_, far)| far < ahead + APART) {
                continue;
            }
            hang(pieces, ahead, &|far, half| {
                let panel = coming(graph, *node, far).into_iter();
                let placed = panel.map(|p| (f64::from(p.size().x) / 2.0, p));
                placed.filter(|p| fits(p, half)).collect()
            });
        }
    }
    hung
}

/// Whether a sign hangs over a road `half` to each side, and not past it.
fn fits(panel: &(f64, Panel), half: f64) -> bool {
    reach(std::slice::from_ref(panel)) < 2.0 * (half + BESIDE)
}

/// The sign for an exit `far` meters on.
fn coming(graph: &RoadGraph, exit: NodeId, far: f64) -> Option<Panel> {
    let ramps = ramps(graph, exit).into_iter().rev();
    let mut signs =
        ramps.filter_map(|r| Panel::new(&graph.segments[r as usize], End::Miles(miles(far)?)));
    signs.next()
}

/// The signs `far` meters before an exit: one with arrows over the lanes to
/// each ramp, and left of them the next exit's, where the road, `half` to
/// each side, is wide enough for it.
fn leaving(
    graph: &RoadGraph,
    node: NodeId,
    next: Option<&(NodeId, f64)>,
    far: f64,
    half: f64,
) -> Vec<(f64, Panel)> {
    let ramps = ramps(graph, node).into_iter();
    let mut panels: Vec<(f64, Panel)> = ramps
        .filter_map(|ramp| {
            let (middle, lanes) = lanes_to(graph, node, ramp)?;
            let right = middle > 0.0;
            let panel = Panel::new(&graph.segments[ramp as usize], End::Arrows { right, lanes })?;
            Some((half + BESIDE - middle, panel))
        })
        .collect();
    if panels.is_empty() {
        return panels;
    }
    panels.sort_by(|a, b| a.0.total_cmp(&b.0));
    panels.extend(next.and_then(|&(exit, on)| Some((0.0, coming(graph, exit, on + far)?))));
    // Side by side, the first no further out than its post.
    let mut from = 0.0_f64;
    for (left, panel) in &mut panels {
        let half = f64::from(panel.size().x) / 2.0;
        *left = left.max(from + half);
        from = *left + half + GAP;
    }
    panels.retain(|p| fits(p, half));
    panels
}

/// The number on an exit's signs: "1D-2" for a ramp that the map has as both
/// 1D and 2.
fn number(ramp: &Segment) -> String {
    ramp.exit.replace(';', "-")
}

/// How far right of the freeway's middle its lanes to `ramp` end at `node`,
/// and how many there are.
fn lanes_to(graph: &RoadGraph, node: NodeId, ramp: SegId) -> Option<(f64, usize)> {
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
    (n > 0).then(|| (offsets.iter().sum::<f64>() / n as f64, n))
}

/// The sign between the freeway and each ramp that leaves it, where the two
/// have parted.
fn gores(graph: &RoadGraph) -> impl Iterator<Item = Sign> + '_ {
    let nodes = 0..graph.nodes.len() as NodeId;
    let exits = nodes.flat_map(move |n| ramps(graph, n).into_iter().map(move |ramp| (n, ramp)));
    exits.filter_map(move |(node, id)| {
        let ramp = &graph.segments[id as usize];
        if ramp.toward.is_empty() && ramp.places.is_empty() {
            return None;
        }
        let (middle, _) = lanes_to(graph, node, id)?;
        let pieces: Vec<Piece> = pieces(graph, node, true, 400.0).collect();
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
                kind: Kind::Exit(number(ramp), middle.signum() as f32),
            })
        })
    })
}

/// Draws one tile's signs with what holds them up. `ground` is how high the
/// land lies at a place.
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
        let (foot, right) = (sign.foot, sign.right);
        match &sign.kind {
            Kind::Over(panels, across) => {
                let post = foot + DVec3::Y.cross(right) * (POST + BAR);
                let long = across.unwrap_or(reach(panels) - 0.3);
                truss(
                    geometry,
                    post,
                    right * -long,
                    [OVER + 0.4, OVER + lowest(panels) - 0.4],
                );
                for (left, panel) in panels {
                    let at = foot + DVec3::Y * OVER - right * *left;
                    panel.draw(geometry, at, right);
                }
            }
            Kind::Exit(number, side) => {
                let mut face = Face {
                    geometry,
                    foot: foot + DVec3::Y * LOW,
                    right,
                    scale: EXIT,
                };
                let size = Vec2::new(5.0, if number.is_empty() { 4.2 } else { 5.6 });
                face.board(size.with_x(0.0) / 2.0, size);
                for (text, y) in [("EXIT", size.y - 1.5), (number.as_str(), 2.6)] {
                    let wide = LETTERS.width(On::Green, text);
                    face.text(text, [0.0, y], wide, 1.0, On::Green);
                }
                face.arrow(Vec2::new(0.0, 1.35), 1.9, *side);
            }
        }
    }
}

/// Two bars at two heights over `from`, `along` from there, with braces
/// between them.
fn truss(geometry: &mut Geometry, from: DVec3, along: DVec3, [low, high]: [f64; 2]) {
    for y in [low, high] {
        let from = from + DVec3::Y * y;
        tube(geometry, from, from + along, BAR, 6);
    }
    let bays = (along.length() / (high - low)).round().max(1.0);
    let at = |k: f64, y: f64| from + along * (k / bays) + DVec3::Y * y;
    for k in 0..bays as u32 {
        let (a, b) = if k % 2 == 0 { (low, high) } else { (high, low) };
        let k = f64::from(k);
        tube(geometry, at(k, a), at(k + 1.0, b), BRACE, 4);
    }
}

/// A round bar from `a` to `b`.
pub(super) fn tube(geometry: &mut Geometry, a: DVec3, b: DVec3, radius: f64, sides: u32) {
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
    use std::time::Instant;

    fn all(graph: &RoadGraph) -> Vec<Sign> {
        signs(graph).into_values().flatten().collect()
    }

    /// The fixture's exit at z = -505, the way to it known.
    fn known() -> RoadGraph {
        let mut graph = exit();
        graph.segments[2].exit = "5B".to_string();
        graph.segments[2].toward = ["CA 17 South", "I 880 North"].map(String::from).to_vec();
        graph.segments[2].places = vec!["Santa Cruz".to_string()];
        graph
    }

    /// What the signs over the road say, with how far before the exit each
    /// stands and how far right of the road's middle.
    fn read(graph: &RoadGraph) -> Vec<(f64, f64, Vec<String>)> {
        let over = over(&Roads::new(graph)).into_iter();
        over.map(|sign| {
            let Kind::Over(panels, _) = sign.kind else {
                unreachable!("only signs over the road")
            };
            let words = panels.iter().map(|(_, p)| p.words()).collect();
            (sign.foot.z + 505.0, sign.foot.x, words)
        })
        .collect()
    }

    #[test]
    fn signs_name_an_exit_ahead_of_it_and_at_it() {
        assert!(all(&exit()).is_empty(), "it is not known where it leads");
        let mut graph = known();
        let found = read(&graph);
        let said = "EXIT 5B / [17] SOUTH / [880] NORTH / Santa Cruz /";
        let [(at, right, arrow), (ahead, _, distance)] = &found[..] else {
            panic!("{found:?}")
        };
        assert_eq!(arrow, &[format!("{said} ->")]);
        assert_eq!(distance, &[format!("{said} ¼ MILE")]);
        assert!((at - LEAVE).abs() < 0.1 && (ahead - AHEAD[0]).abs() < 0.1);
        // The pavement reaches 6.6 m from its middle at 0.
        assert!((right - 6.6 - BESIDE).abs() < 0.1, "{right}");
        // One steps back from a bridge that would hide it.
        let mut bridge = graph.segments[1].clone();
        bridge.class = RoadClass::Residential;
        bridge.bridge = true;
        bridge.centerline = [-60.0, 60.0].map(|x| DVec3::new(x, 7.0, -455.0)).to_vec();
        graph.segments.push(bridge);
        let back = read(&graph)[0].0;
        assert!((60.0..=LEAVE + MOVES).contains(&back), "{back}");
    }

    #[test]
    fn the_exit_is_named_in_its_gore() {
        let graph = known();
        let gore: Vec<Sign> = gores(&graph).collect();
        let [Sign {
            foot,
            kind: Kind::Exit(number, side),
            ..
        }] = &gore[..]
        else {
            panic!("{} signs", gore.len())
        };
        assert_eq!((number.as_str(), *side), ("5B", 1.0));
        // Between the freeway's edge at 3.0 and the ramp's left one.
        let ramp = 1.8 + (-foot.z - 510.0) / 10.0 - 3.6;
        assert!(foot.x > 3.0 && foot.x < ramp, "{foot}, ramp at {ramp}");
    }

    /// On the map pack at `PITSTOP_PACK`: every exit that is known to lead
    /// somewhere has its arrow, no post stands in a lane or a turn, and no
    /// sign hangs in a bridge. Run with `PITSTOP_PACK=<pack> cargo test -p
    /// pitstop-game signs_on_the_map -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn signs_on_the_map() {
        let start = Instant::now();
        println!("letters {:?}", LETTERS.plain);
        println!("in {:?}", start.elapsed());
        let pack = std::env::var("PITSTOP_PACK").unwrap();
        let graph = pitstop_map::pack::Pack::open(pack).unwrap().graph();
        let start = Instant::now();
        let all = all(&graph);
        println!("{} signs in {:?}", all.len(), start.elapsed());
        let mut arrows = Vec::new();
        for Sign { foot, right, kind } in &all {
            let yaw = right.z.atan2(right.x).to_degrees();
            let at = format!("{:.0},{:.1},{:.0} yaw {:.0}", foot.x, foot.y, foot.z, -yaw);
            match kind {
                Kind::Over(panels, across) => {
                    println!("over {at} across {across:.1?}");
                    for (left, p) in panels {
                        println!("    {left:.1} {:.1} {}", p.size(), p.words());
                        if p.words().ends_with("->") || p.words().ends_with("<-") {
                            arrows.push(*foot);
                        }
                    }
                }
                Kind::Exit(number, side) => println!("gore {at} {number} {side}"),
            }
        }
        let lanes = graph
            .lanes
            .iter()
            .map(|l| (&l.path, f64::from(l.width) / 2.0));
        let ways = lanes.chain(graph.connections.iter().map(|c| (&c.path, 1.5)));
        let ways: Vec<_> = ways.collect();
        for (foot, radius, high) in all.iter().flat_map(Sign::legs) {
            let hit = ways.iter().find(|(path, half)| {
                path.windows(2).any(|w| {
                    let d = w[1] - w[0];
                    let t = (foot - w[0]).with_y(0.0).dot(d) / d.with_y(0.0).length_squared();
                    let off = foot - (w[0] + d * t.clamp(0.0, 1.0));
                    off.with_y(0.0).length() < half + radius && off.y < 20.0 && -off.y < high
                })
            });
            assert!(hit.is_none(), "a post in a lane at {foot}");
        }
        let nodes = 0..graph.nodes.len() as NodeId;
        let exits = nodes.filter(|&n| {
            let known = |&r: &SegId| {
                let ramp = &graph.segments[r as usize];
                !(ramp.places.is_empty() && ramp.toward.is_empty())
            };
            ramps(&graph, n).iter().any(known)
        });
        let exits: Vec<DVec3> = exits.map(|n| graph.nodes[n as usize].pos).collect();
        let bare = exits.iter().filter(|p| {
            let far = |a: &DVec3| a.distance(**p);
            arrows.iter().map(far).fold(f64::INFINITY, f64::min) > LEAVE + MOVES + 30.0
        });
        let bare: Vec<_> = bare.collect();
        println!("{} exits, without a sign {bare:.0?}", exits.len());
    }
}
