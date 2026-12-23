//! The campus ground: paving over the whole of a precinct's grounds where
//! it is paved, and on it the lawns, beds, fields, courts, water and paths
//! of its ground plan, and a well round each tree that stands in paving,
//! each in the ground shader's photographed surfaces.

use super::plan::{Cover, Stroke};
use super::plants::Kind;
use super::{point, Finish, Lot, Paving, Precinct, PRECINCTS};
use crate::world::landmarks::kit::inset;
use bevy::math::{DVec2, DVec3};
use pitstop_map::tile::inside;
use std::f64::consts::TAU;
use std::sync::OnceLock;

/// Heights over the ground, so each surface covers those laid before it.
const BASE: f64 = 0.02;
const PLANTED: f64 = 0.03;
const PAVED: f64 = 0.04;
const PATH: f64 = 0.05;

/// The lift of the `k`th layer of planting seen from the air: over the
/// grounds' paving, under the plan's own areas.
fn seen_lift(k: usize) -> f64 {
    BASE + 0.002 * (k + 1) as f64
}

fn lift(cover: Cover) -> f64 {
    match cover {
        Cover::Turf | Cover::Surround | Cover::Beach => GROUNDS,
        Cover::Lawn
        | Cover::Bed
        | Cover::Field
        | Cover::Soccer
        | Cover::Football
        | Cover::Baseball
        | Cover::Softball => PLANTED,
        _ => PAVED,
    }
}

/// A sports complex's grounds lie under its courts and pitches.
const GROUNDS: f64 = 0.025;
/// The width of the header band behind the street's walks, m.
const HEADER: f64 = 0.3;

/// The backs of the street walks on the paved grounds' side: each piece's
/// two ends and the way away from the street, read with the streets.
static WALK_BACKS: OnceLock<Vec<(DVec2, DVec2, DVec2)>> = OnceLock::new();

/// Reads from `graph` the backs of the street walks that face the main
/// campus's paved grounds, for the header band behind them.
pub fn read_walks(graph: &pitstop_map::graph::RoadGraph) {
    WALK_BACKS.get_or_init(|| {
        let plan = &PRECINCTS[0];
        let ring = vec![plan.outline.iter().map(|&p| point(p)).collect::<Vec<_>>()];
        let flat = |p: DVec3| DVec2::new(p.x, p.z);
        let (lo, hi) = super::bounds(ring[0].iter().copied());
        let streets = graph.segments_near(lo - 40.0, hi + 40.0).into_iter();
        let streets: Vec<u32> = streets
            .filter(|&k| {
                let line = &graph.segments[k as usize].centerline;
                line.iter().any(|&p| {
                    let p = flat(p);
                    p.cmpge(lo - 40.0).all() && p.cmple(hi + 40.0).all()
                })
            })
            .collect();
        let mut backs = Vec::new();
        for walk in pitstop_map::street::walks(graph, &streets, &[]) {
            let back = |j: usize| {
                let (p, r) = walk.stations[j];
                (
                    flat(p + r * walk.side * walk.across[j][2]),
                    flat(r * walk.side).normalize_or_zero(),
                )
            };
            for k in 0..walk.stations.len().saturating_sub(1) {
                let ((a, out), (b, _)) = (back(k), back(k + 1));
                if walk.kept(k) && inside(&ring, a + out) && inside(&ring, b + out) {
                    backs.push((a, b, out));
                }
            }
        }
        backs
    });
}

/// Paved areas placed by hand, measured on the aerial imagery or from a
/// landmark's drawing: what OpenStreetMap does not map. Middle, [length
/// along, width across], bearing.
const PAVED_BY_HAND: &[(Cover, [f32; 2], [f32; 2], f32)] = &[
    // The brick forecourt of Boccardo Gate, at the west end of Paseo de
    // San Carlos.
    (Cover::Brick, [551.0, 213.0], [12.0, 16.0], 58.6),
    // Under the porch of the stadium center toward Seventh Street, from its
    // doors out under the roof to the drive before it (way 500522677), as
    // wide as the roof (landmarks/south_campus.rs, `porch`).
    (Cover::Concrete, [1787.3, 1634.2], [6.6, 11.2], 59.3),
];

/// Paseo de César Chávez between its palm rows beside the Student Union,
/// from the walk across its north end to the pavers' crossing, its slabs
/// scored on the diagonal as photographs of it there show (Wikimedia
/// Commons, "El paseo de chavez (50017589496)" and "(50017847917)"):
/// middle, [length along, width across], bearing.
const SCORED: ([f32; 2], [f32; 2], f32) = ([743.1, -80.3], [88.7, 13.5], 150.0);

pub fn build(lot: &mut Lot) {
    let plan = lot.precinct();
    let precinct: Vec<DVec2> = plan.outline.iter().map(|&p| point(p)).collect();
    let paving = finish(
        plan.base.unwrap_or(Cover::Concrete),
        bearing(&precinct),
        precinct[0],
        None,
    );
    if plan.base.is_some() {
        lot.lay(&precinct, BASE, paving);
        // A header band behind the street's walk where the grounds' paving
        // meets it, a tooled joint either side, so the two concretes meet
        // at a line.
        for &(a, b, out) in WALK_BACKS.get().map_or(&[][..], Vec::as_slice) {
            let band = [a, b, b + out * HEADER, a + out * HEADER];
            let along = (b - a).x.atan2(-(b - a).y).to_degrees();
            lot.lay(
                &band,
                BASE + 0.001,
                finish(Cover::Concrete, along, a, Some(HEADER)),
            );
        }
    }
    // Planted ground seen from the air, between the grounds' paving and
    // the plan's own areas; the grounds' paving where it shows through.
    for (k, layer) in plan.seen.iter().enumerate() {
        for area in layer.iter() {
            let outline: Vec<DVec2> = area.outline.iter().map(|&p| point(p)).collect();
            match area.cover {
                Cover::Grounds => lot.lay(&outline, seen_lift(k), paving),
                Cover::Bed => bed(lot, &outline, seen_lift(k)),
                cover => lawn(lot, &outline, seen_lift(k), laid(cover, &outline)),
            }
        }
    }
    // Planted areas first, so paved ones over them show.
    let mut areas: Vec<_> = plan.areas.iter().collect();
    areas.sort_by(|a, b| lift(a.cover).total_cmp(&lift(b.cover)));
    for area in areas {
        let outline: Vec<DVec2> = area.outline.iter().map(|&p| point(p)).collect();
        match area.cover {
            Cover::Fountain => fountain(lot, &outline),
            Cover::Pool => pool(lot, &outline),
            Cover::Bed => bed(lot, &outline, lift(Cover::Bed)),
            cover => lawn(lot, &outline, lift(cover), laid(cover, &outline)),
        }
    }
    for line in plan.lines.iter().filter(|l| l.stroke == Stroke::Path) {
        let path: Vec<DVec2> = line.path.iter().map(|&p| point(p)).collect();
        let width = f64::from(line.width);
        // Walks are scored across their width; malls into squares.
        let across = (width < 3.0).then_some(width);
        for (piece, along, origin) in band(&path, width) {
            // A concrete walk across concrete is that concrete; laid again
            // it would lie on it like a plate.
            let middle = piece.iter().sum::<DVec2>() / piece.len() as f64;
            let flush = line.cover == Cover::Concrete
                && piece.iter().chain([&middle]).all(|&p| {
                    let cover = on(plan, p).or(plan.base.filter(|_| holds(plan.outline, p)));
                    matches!(cover, Some(Cover::Concrete | Cover::Grounds))
                });
            if !flush {
                lot.lay(&piece, PATH, finish(line.cover, along, origin, across));
            }
        }
    }
    let ours = |p: DVec2| inside(std::slice::from_ref(&precinct), p);
    let (middle, size, along) = SCORED;
    if ours(point(middle)) {
        let along = f64::from(along);
        let outline = rectangle(point(middle), size.map(f64::from), along);
        let finish = finish(Cover::Concrete, along + 45.0, outline[0], None);
        lot.lay(&outline, PATH + 0.01, finish);
    }
    // Paving by hand, under a landing of pavers before each door, squared
    // to its wall, with a walk of them out to the nearest paving where
    // planting lies before it; and plain concrete laid as they are, scored
    // across its width, just under them.
    let hand = PAVED_BY_HAND
        .iter()
        .map(|&(cover, middle, size, along)| (cover, middle, size, along, 0.005, None));
    let landings = plan
        .landings
        .iter()
        .map(|&(middle, size, along)| (Cover::Pavers, middle, size, along, 0.01, None));
    let aprons = plan
        .aprons
        .iter()
        .chain(plan.walks)
        .map(|&(middle, size, along)| {
            let across = Some(f64::from(size[1]));
            (Cover::Concrete, middle, size, along, 0.008, across)
        });
    for (cover, middle, [length, width], along, lift, across) in hand.chain(landings).chain(aprons)
    {
        if !ours(point(middle)) {
            continue;
        }
        let along = f64::from(along);
        let outline = rectangle(point(middle), [f64::from(length), f64::from(width)], along);
        lot.lay(
            &outline,
            PATH + lift,
            finish(cover, along, outline[0], across),
        );
    }
    for &(trunk, along, paving, side) in wells().iter().filter(|w| ours(w.0)) {
        let finish = Finish {
            paving,
            bearing: along,
            origin: trunk,
            size: [side; 2],
        };
        lot.lay(&rectangle(trunk, [side; 2], along), PATH + 0.02, finish);
    }
}

/// The corners of a rectangle round `middle`, its length along `bearing`
/// (degrees clockwise from north) and its width across.
fn rectangle(middle: DVec2, [length, width]: [f64; 2], bearing: f64) -> [DVec2; 4] {
    let b = bearing.to_radians();
    let (l, w) = (
        DVec2::new(b.sin(), -b.cos()) * length / 2.0,
        DVec2::new(b.cos(), b.sin()) * width / 2.0,
    );
    [
        middle - l - w,
        middle + l - w,
        middle + l + w,
        middle - l + w,
    ]
}

/// The trunks of each precinct's planting that stand in its paving, each
/// with the bearing its well is squared to, what fills it and its side, m,
/// in a concrete curb: a palm's decomposed granite raked flush, as round
/// the palms of Paseo de César Chávez; a broadleaf tree's iron grate four
/// feet square on a mall; bark mulch elsewhere.
fn wells() -> &'static [(DVec2, f64, Paving, f64)] {
    static WELLS: OnceLock<Vec<(DVec2, f64, Paving, f64)>> = OnceLock::new();
    // Not on the pavers of a landing or a walk to one, or plain concrete.
    let landed = |plan: &Precinct, p: DVec2| {
        let laid = plan.landings.iter().chain(plan.aprons).chain(plan.walks);
        laid.into_iter().any(|&(middle, [l, w], along)| {
            let r = rectangle(point(middle), [l, w].map(f64::from), f64::from(along));
            inside(&[r.to_vec()], p)
        })
    };
    WELLS.get_or_init(|| {
        PRECINCTS
            .iter()
            .flat_map(|plan| {
                plan.trees.iter().filter_map(move |tree| {
                    let p = point(tree.1);
                    if landed(plan, p) {
                        return None;
                    }
                    let (along, mall) = paved(plan, p)?;
                    let (paving, side) = match tree.0 {
                        Kind::FanPalm | Kind::DatePalm | Kind::Clump => (Paving::Granite, 1.5),
                        _ if mall => (Paving::Grate, 1.22),
                        _ => (Paving::Well, 1.5),
                    };
                    Some((p, along, paving, side))
                })
            })
            .collect()
    })
}

/// Whether `p` lies on `plan`'s paving: on a paved path (its bearing, and
/// whether it is a mall), or within the grounds where the topmost area
/// is paving, or none is and the grounds are paved (the grounds' bearing).
fn paved(plan: &Precinct, p: DVec2) -> Option<(f64, bool)> {
    let outline: Vec<DVec2> = plan.outline.iter().map(|&q| point(q)).collect();
    if !inside(std::slice::from_ref(&outline), p) {
        return None;
    }
    let hard = |cover| matches!(cover, Cover::Concrete | Cover::Pavers | Cover::Brick);
    for line in plan
        .lines
        .iter()
        .filter(|l| l.stroke == Stroke::Path && hard(l.cover))
    {
        let half = f64::from(line.width) / 2.0;
        for w in line.path.windows(2) {
            let (a, d) = (point(w[0]), point(w[1]) - point(w[0]));
            let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            if p.distance(a + d * t) < half {
                return Some((d.x.atan2(-d.y).to_degrees(), line.width >= 5.0));
            }
        }
    }
    let hard = |cover| hard(cover) || cover == Cover::Grounds;
    on(plan, p)
        .or(plan.base)
        .filter(|&cover| hard(cover))
        .map(|_| (bearing(&outline), false))
}

/// The cover of the topmost of `plan`'s areas at `p`, the planting seen
/// from the air under the plan's own, if any lies there.
fn on(plan: &Precinct, p: DVec2) -> Option<Cover> {
    let seen = plan
        .seen
        .iter()
        .enumerate()
        .flat_map(|(k, layer)| layer.iter().map(move |a| (a, seen_lift(k))));
    let mapped = plan.areas.iter().map(|a| (a, lift(a.cover)));
    seen.chain(mapped)
        .filter(|(a, _)| holds(a.outline, p))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(a, _)| a.cover)
}

/// Whether the polygon `outline` holds `p`, quickly where it is far.
fn holds(outline: &[[f32; 2]], p: DVec2) -> bool {
    let (x, z) = (p.x as f32, p.y as f32);
    let (lo, hi) = outline
        .iter()
        .fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), q| {
            (
                [lo[0].min(q[0]), lo[1].min(q[1])],
                [hi[0].max(q[0]), hi[1].max(q[1])],
            )
        });
    if x < lo[0] || x > hi[0] || z < lo[1] || z > hi[1] {
        return false;
    }
    let mut odd = false;
    for k in 0..outline.len() {
        let (a, b) = (outline[k], outline[(k + 1) % outline.len()]);
        if (a[1] > z) != (b[1] > z) && x < a[0] + (z - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            odd = !odd;
        }
    }
    odd
}

/// How each cover is finished, laid along `bearing` from `origin`: concrete
/// scored into squares, as the malls are, or across a walk `across` m wide.
fn finish(cover: Cover, bearing: f64, origin: DVec2, across: Option<f64>) -> Finish {
    let (paving, size) = match cover {
        Cover::Concrete => (Paving::Concrete, [1.5, across.unwrap_or(1.5)]),
        // Unit pavers 8 inches long.
        Cover::Pavers => (Paving::Pavers, [0.2, 0.0]),
        // Courses 4 inches wide, as bricks laid flat.
        Cover::Brick | Cover::Gatepost => (Paving::Brick, [0.14, 0.0]),
        Cover::Asphalt => (Paving::Asphalt, [0.0; 2]),
        Cover::Lawn | Cover::Field => (Paving::Lawn, [0.0; 2]),
        Cover::Bed => (Paving::Bed, [0.0; 2]),
        Cover::Sand => (Paving::Sand, [0.0; 2]),
        Cover::Court => (Paving::Court, [0.0; 2]),
        Cover::Tennis => (Paving::Tennis, [0.0; 2]),
        Cover::Basketball => (Paving::Basketball, [0.0; 2]),
        Cover::Soccer => (Paving::Soccer, [0.0; 2]),
        Cover::Football => (Paving::Football, [0.0; 2]),
        Cover::Lot => (Paving::Lot, [0.0; 2]),
        Cover::Grounds => (Paving::Concrete, [1.5, 1.5]),
        Cover::Turf => (Paving::Lawn, [0.0; 2]),
        Cover::Surround => (Paving::Surround, [0.0; 2]),
        Cover::Beach => (Paving::Sand, [0.0; 2]),
        // The base paths: 90 ft, and 60 ft.
        Cover::Baseball => (Paving::Baseball, [27.43, 0.0]),
        Cover::Softball => (Paving::Softball, [18.29, 0.0]),
        Cover::Pool => (Paving::Water, [0.0; 2]),
        Cover::Fountain => (Paving::Rings, [0.6, 0.3]),
    };
    Finish {
        paving,
        bearing,
        origin,
        size,
    }
}

/// How an area of `cover` is finished, laid along its longest side: a
/// court or pitch from its middle, its slabs' size half its length and
/// width, for the lines the shader paints on it; anything else from that
/// side, along which a car park's stalls run.
pub(super) fn laid(cover: Cover, outline: &[DVec2]) -> Finish {
    if matches!(cover, Cover::Baseball | Cover::Softball) {
        let (home, out) = home_plate(outline);
        return finish(cover, out.x.atan2(-out.y).to_degrees(), home, None);
    }
    let (from, along) = longest(outline);
    let bearing = along.x.atan2(-along.y).to_degrees();
    if !matches!(
        cover,
        Cover::Tennis | Cover::Basketball | Cover::Soccer | Cover::Football
    ) {
        return finish(cover, bearing, from, None);
    }
    let across = along.perp();
    let (lo, hi) = outline.iter().fold(
        (DVec2::splat(f64::MAX), DVec2::splat(f64::MIN)),
        |(lo, hi), &p| {
            let q = DVec2::new((p - from).dot(along), (p - from).dot(across));
            (lo.min(q), hi.max(q))
        },
    );
    let middle = from + along * (lo.x + hi.x) / 2.0 + across * (lo.y + hi.y) / 2.0;
    let half = (hi - lo) / 2.0;
    Finish {
        size: [half.x, half.y],
        ..finish(cover, bearing, middle, None)
    }
}

/// A ball diamond's home plate, the corner of its fan from which every
/// other corner lies in the narrowest wedge, and the way to center field,
/// the middle of that wedge.
fn home_plate(outline: &[DVec2]) -> (DVec2, DVec2) {
    outline
        .iter()
        .map(|&home| {
            let angles: Vec<f64> = outline
                .iter()
                .filter(|&&p| p.distance(home) > 1.0)
                .map(|&p| (p - home).to_angle())
                .collect();
            // The wedge's middle, and how far the corners spread from it.
            let middle = angles.iter().map(|&a| DVec2::from_angle(a)).sum::<DVec2>();
            let mid = middle.to_angle();
            let spread = angles
                .iter()
                .map(|&a| (DVec2::from_angle(a).angle_to(DVec2::from_angle(mid))).abs())
                .fold(0.0, f64::max);
            (spread, home, DVec2::from_angle(mid))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, home, out)| (home, out))
        .unwrap_or((outline[0], DVec2::Y))
}

/// Where an outline's longest side starts, and which way it runs.
fn longest(outline: &[DVec2]) -> (DVec2, DVec2) {
    let n = outline.len();
    let (a, b) = (0..n)
        .map(|k| (outline[k], outline[(k + 1) % n]))
        .max_by(|(a, b), (c, d)| a.distance(*b).total_cmp(&c.distance(*d)))
        .unwrap_or((DVec2::ZERO, DVec2::Y));
    (a, (b - a).normalize_or(DVec2::Y))
}

/// The bearing of an outline's longest side, in degrees clockwise from north.
fn bearing(outline: &[DVec2]) -> f64 {
    let d = longest(outline).1;
    d.x.atan2(-d.y).to_degrees()
}

/// The middle and mean radius of a roughly round outline.
fn round(outline: &[DVec2]) -> (DVec2, f64) {
    let middle = outline.iter().sum::<DVec2>() / outline.len() as f64;
    let radius = outline.iter().map(|p| p.distance(middle)).sum::<f64>() / outline.len() as f64;
    (middle, radius)
}

/// Whether `p` lies in one of the campus's fountain plazas, which are dry
/// paving: the water is in the bowls and jets that stand on them.
pub fn in_fountain(p: DVec2) -> bool {
    PRECINCTS
        .iter()
        .flat_map(|precinct| precinct.areas)
        .filter(|a| a.cover == Cover::Fountain)
        .any(|a| {
            let outline: Vec<DVec2> = a.outline.iter().map(|&q| point(q)).collect();
            let (middle, radius) = round(&outline);
            p.distance(middle) < radius
        })
}

/// A round fountain plaza flush with the ground: rings of pavers out to
/// the path that rings it, over the malls and paths that meet there.
fn fountain(lot: &mut Lot, outline: &[DVec2]) {
    const TO_PATH: f64 = 1.2;
    let (middle, radius) = round(outline);
    let sides = 48;
    let circle: Vec<DVec2> = (0..sides)
        .map(|k| middle + DVec2::from_angle(k as f64 * TAU / sides as f64) * (radius + TO_PATH))
        .collect();
    let finish = finish(Cover::Fountain, 0.0, middle, None);
    lot.lay(&circle, PATH + 0.01, finish);
}

/// A planting bed: low leafy groundcover inside a narrow margin of mulch,
/// which the shader draws from the edges its corners carry (`margin.rs`).
fn bed(lot: &mut Lot, outline: &[DVec2], lift: f64) {
    lot.lay(outline, lift, laid(Cover::Bed, outline));
}

/// Lays a surface in `finish`; a lawn with a mow curb along the edges where
/// it meets paving, and none where planting lies beyond.
fn lawn(lot: &mut Lot, outline: &[DVec2], lift: f64, finish: Finish) {
    if finish.paving != Paving::Lawn {
        return lot.lay(outline, lift, finish);
    }
    let plan = lot.precinct();
    lot.lay_edged(outline, lift, finish, || curbed(plan, outline));
}

/// Which edges of the lawn `outline` meet paving: those with most of the
/// ground just beyond them not planted.
fn curbed(plan: &Precinct, outline: &[DVec2]) -> Vec<bool> {
    let n = outline.len();
    let turn: f64 = (0..n)
        .map(|k| outline[k].perp_dot(outline[(k + 1) % n]))
        .sum();
    (0..n)
        .map(|k| {
            let (a, b) = (outline[k], outline[(k + 1) % n]);
            let out = -(b - a).perp().normalize_or_zero() * turn.signum() * 0.3;
            let bare = [0.25, 0.5, 0.75].iter().filter(|&&t| {
                !matches!(
                    on(plan, a.lerp(b, t) + out),
                    Some(
                        Cover::Lawn
                            | Cover::Bed
                            | Cover::Field
                            | Cover::Turf
                            | Cover::Soccer
                            | Cover::Football
                            | Cover::Baseball
                            | Cover::Softball
                    )
                )
            });
            bare.count() >= 2
        })
        .collect()
}

/// A pool: water inside a concrete coping half a meter wide.
fn pool(lot: &mut Lot, outline: &[DVec2]) {
    let coping = Finish {
        size: [0.0; 2],
        ..finish(Cover::Concrete, bearing(outline), outline[0], None)
    };
    lot.lay(outline, PAVED, coping);
    let plan: Vec<[f64; 2]> = outline.iter().map(|p| [p.x, p.y]).collect();
    let water: Vec<DVec2> = inset(&plan, 0.5)
        .iter()
        .map(|&[x, z]| DVec2::new(x, z))
        .collect();
    let finish = finish(Cover::Pool, 0.0, outline[0], None);
    lot.lay(&water, PAVED + 0.005, finish);
}

/// A path `width` wide along `path`: a rectangle along each piece, with its
/// bearing and the corner its slabs are counted from, and at each bend a
/// wedge rounding the gap the rectangles leave on its outside, paved on
/// from the piece before it.
fn band(path: &[DVec2], width: f64) -> Vec<(Vec<DVec2>, f64, DVec2)> {
    let half = width / 2.0;
    let mut pieces = Vec::new();
    let mut sides = Vec::new();
    for w in path.windows(2) {
        let along = (w[1] - w[0]).normalize_or_zero();
        if along != DVec2::ZERO {
            let side = along.perp() * half;
            let rectangle = vec![w[0] - side, w[1] - side, w[1] + side, w[0] + side];
            let bearing = along.x.atan2(-along.y).to_degrees();
            pieces.push((rectangle, bearing, w[0] - side));
            sides.push((w[1], side, bearing, w[0] - side));
        }
    }
    for pair in sides.windows(2) {
        let ((p, a, bearing, origin), (_, b, _, _)) = (pair[0], pair[1]);
        let turn = a.perp_dot(b);
        if turn.abs() < 1e-9 {
            continue;
        }
        // The outside of the bend is where the two sides part.
        let (a, b) = if turn > 0.0 { (-a, -b) } else { (a, b) };
        let middle = (a + b).normalize_or_zero() * half;
        pieces.push((vec![p, p + a, p + middle, p + b], bearing, origin));
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::shape::triangulate;

    #[test]
    fn every_area_of_the_plan_is_covered_whole() {
        let area = |p: &[DVec2]| {
            (0..p.len())
                .map(|k| p[k].perp_dot(p[(k + 1) % p.len()]))
                .sum::<f64>()
                .abs()
                / 2.0
        };
        let mut bad = Vec::new();
        let areas = PRECINCTS.iter().flat_map(|precinct| precinct.areas);
        for (k, a) in areas.enumerate() {
            let outline: Vec<DVec2> = a.outline.iter().map(|&p| point(p)).collect();
            let laid: f64 = triangulate(&outline)
                .iter()
                .map(|t| area(&t.map(|i| outline[i])))
                .sum();
            if (laid - area(&outline)).abs() > 0.01 * area(&outline) + 0.1 {
                bad.push((k, a.cover, laid, area(&outline)));
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn planting_seen_from_the_air_keeps_off_paths_gates_and_doors() {
        use super::super::plan::Thing;
        let mut bad = Vec::new();
        for plan in PRECINCTS {
            // Each landing before a door and walk out to one, its middle
            // and a little in from its corners.
            let mut clear: Vec<DVec2> = plan
                .landings
                .iter()
                .chain(plan.aprons)
                .chain(plan.walks)
                .flat_map(|&(middle, [l, w], along)| {
                    let m = point(middle);
                    let inner = rectangle(
                        m,
                        [f64::from(l) - 0.2, f64::from(w) - 0.2],
                        f64::from(along),
                    );
                    std::iter::once(m).chain(inner)
                })
                .collect();
            let gates = plan.points.iter().filter(|p| p.thing == Thing::Gate);
            clear.extend(gates.map(|p| point(p.at)));
            for line in plan.lines {
                if matches!(line.stroke, Stroke::Path | Stroke::Steps) {
                    for w in line.path.windows(2) {
                        let (a, b) = (point(w[0]), point(w[1]));
                        clear.extend([a, (a + b) / 2.0]);
                    }
                }
            }
            let planted = |p: DVec2| {
                let top = plan.seen.iter().rev().find_map(|layer| {
                    layer.iter().find(|a| {
                        let ring: Vec<DVec2> = a.outline.iter().map(|&q| point(q)).collect();
                        inside(&[ring], p)
                    })
                });
                top.is_some_and(|a| matches!(a.cover, Cover::Lawn | Cover::Bed))
            };
            bad.extend(clear.into_iter().filter(|&p| planted(p)));
        }
        assert!(
            bad.is_empty(),
            "{} planted: {:?}",
            bad.len(),
            &bad[..bad.len().min(5)]
        );
    }

    /// On the map at `PITSTOP_PACK`, from every service door's apron the
    /// ground straight out across its width, to the first mapped paving or
    /// drive within 15 m and before any wall drawn, is paving: no planted
    /// ground lies there that a walk of concrete does not cover.
    #[test]
    #[ignore = "needs the downtown pack"]
    fn a_service_door_is_paved_out_to_the_nearest_paving() {
        use crate::world::WorldSource;
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let grounds = super::super::Grounds::new(pack);
        let tiles: std::collections::BTreeSet<_> = PRECINCTS
            .iter()
            .flat_map(|plan| plan.aprons)
            .map(|&(m, ..)| pitstop_map::tile::tile_of(f64::from(m[0]), f64::from(m[1])))
            .flat_map(|(x, z)| {
                (x - 1..=x + 1).flat_map(move |x| (z - 1..=z + 1).map(move |z| (x, z)))
            })
            .collect();
        let walls: Vec<Vec<DVec2>> = tiles
            .into_iter()
            .filter_map(|(x, z)| grounds.tile(x, z))
            .flat_map(|tile| crate::world::landmarks::solids(&tile).0)
            .collect();
        let walled = |p: DVec2| walls.iter().any(|w| inside(std::slice::from_ref(w), p));
        let mut bad = Vec::new();
        for plan in PRECINCTS {
            let covered = |p: DVec2| {
                plan.walks.iter().chain(plan.aprons).any(|&(m, [l, w], b)| {
                    let size = [f64::from(l) + 0.2, f64::from(w) + 0.2];
                    inside(&[rectangle(point(m), size, f64::from(b)).to_vec()], p)
                })
            };
            let mapped_paving = |p: DVec2| {
                let on_path = plan
                    .lines
                    .iter()
                    .filter(|l| l.stroke == Stroke::Path)
                    .any(|l| {
                        l.path.windows(2).any(|w| {
                            let (a, d) = (point(w[0]), point(w[1]) - point(w[0]));
                            let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                            p.distance(a + d * t) < f64::from(l.width) / 2.0
                        })
                    });
                on_path
                    || plan.areas.iter().any(|a| {
                        let paving = matches!(
                            a.cover,
                            Cover::Concrete
                                | Cover::Pavers
                                | Cover::Brick
                                | Cover::Asphalt
                                | Cover::Lot
                        );
                        paving && holds(a.outline, p)
                    })
            };
            let planted = |p: DVec2| {
                matches!(
                    on(plan, p),
                    Some(Cover::Lawn | Cover::Bed | Cover::Field | Cover::Turf)
                )
            };
            for &(m, [length, depth], b) in plan.aprons {
                let (m, facing) = (point(m), f64::from(b) - 90.0);
                let out = DVec2::new(facing.to_radians().sin(), -facing.to_radians().cos());
                let across: Vec<DVec2> = [-0.4, 0.0, 0.4]
                    .iter()
                    .map(|&t| out.perp() * t * f64::from(length))
                    .collect();
                let mut crossed = false;
                for k in 1..=60 {
                    let s = f64::from(depth) / 2.0 + 0.25 * f64::from(k);
                    let row: Vec<DVec2> = across.iter().map(|&t| m + out * s + t).collect();
                    if row.iter().any(|&p| walled(p)) {
                        break;
                    }
                    // Up to the first mapped paving, which may cross at a
                    // slant; with none within reach, the door opens onto
                    // whatever the grounds are.
                    if row.iter().any(|&p| mapped_paving(p)) {
                        if crossed {
                            bad.push(m);
                        }
                        break;
                    }
                    crossed |= row.iter().any(|&p| planted(p) && !covered(p));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn every_tree_well_lies_under_a_planted_tree_on_paving() {
        let wells = wells();
        let count = |kind| wells.iter().filter(|w| w.2 == kind).count();
        let [granite, grates] = [Paving::Granite, Paving::Grate].map(count);
        println!(
            "{} tree wells: {granite} of decomposed granite, {grates} grates",
            wells.len()
        );
        assert!(wells.len() > 20 && granite > 0);
        let ring = |o: &[[f32; 2]]| vec![o.iter().map(|&q| point(q)).collect::<Vec<_>>()];
        for &(p, ..) in wells {
            let plan = PRECINCTS
                .iter()
                .find(|plan| plan.trees.iter().any(|t| point(t.1) == p))
                .expect("a well with no tree");
            assert!(inside(&ring(plan.outline), p), "{p}");
            let on_path = plan.lines.iter().any(|l| {
                l.stroke == Stroke::Path
                    && l.path.windows(2).any(|w| {
                        let (a, d) = (point(w[0]), point(w[1]) - point(w[0]));
                        let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                        p.distance(a + d * t) < f64::from(l.width) / 2.0
                    })
            });
            let under = |covers: &[Cover]| {
                plan.areas
                    .iter()
                    .any(|a| covers.contains(&a.cover) && inside(&ring(a.outline), p))
            };
            // A lawn or bed may lie under a terrace or plaza paved over it.
            let planted = under(&[Cover::Lawn, Cover::Bed, Cover::Pool, Cover::Fountain]);
            let paved = under(&[Cover::Concrete, Cover::Pavers, Cover::Brick]);
            assert!(
                on_path || paved || !planted,
                "a well in a lawn or bed at {p}"
            );
        }
    }

    #[test]
    fn the_south_campus_keeps_off_the_stadium() {
        // The football field's middle and its axis (landmarks/stadium.rs):
        // its turf and the west stands reach about 62 m along it and 75 m
        // west, the athletics center's lawn 45 m east (its building, beyond,
        // is skirted by a drive), and the end stands 90 m along and 27 m
        // either side.
        let field = pitstop_core::geo::to_local(37.319721, -121.868275);
        let b = 149.3_f64.to_radians();
        let along = DVec2::new(b.sin(), -b.cos());
        let in_stadium = |p: DVec2| {
            let (a, west) = ((p - field).dot(along), (p - field).dot(along.perp()));
            (a.abs() < 62.0 && (-45.0..75.0).contains(&west))
                || (a.abs() < 90.0 && west.abs() < 27.0)
        };
        let south = &PRECINCTS[1];
        let shapes = south.areas.iter().map(|a| a.outline);
        let lines = south.lines.iter().map(|l| l.path);
        let inside: Vec<_> = shapes
            .chain(lines)
            .flatten()
            .map(|&p| point(p))
            .filter(|&p| in_stadium(p))
            .collect();
        assert!(inside.is_empty(), "{inside:?}");
        assert!(south.base.is_none());
    }

    /// On the map at `PITSTOP_PACK`, the header band runs behind the walks
    /// of the streets round the main campus, on the grounds' side of them.
    #[test]
    #[ignore = "needs the downtown pack"]
    fn the_header_runs_behind_the_walks_round_the_grounds() {
        use crate::world::WorldSource;
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        super::super::Grounds::new(pack).graph();
        let backs = WALK_BACKS.get().expect("read with the streets");
        let length: f64 = backs.iter().map(|(a, b, _)| a.distance(*b)).sum();
        println!("{} pieces of header, {length:.0} m", backs.len());
        // Most of the 2.4 km round the grounds, less the mouths and corners.
        assert!(length > 1500.0, "{length}");
        let ring = vec![PRECINCTS[0]
            .outline
            .iter()
            .map(|&p| point(p))
            .collect::<Vec<_>>()];
        assert!(backs.iter().all(|&(a, _, out)| inside(&ring, a + out)));
    }

    #[test]
    fn a_band_covers_its_path_and_bends() {
        let path = [DVec2::ZERO, DVec2::new(10.0, 0.0), DVec2::new(10.0, 10.0)];
        let pieces = band(&path, 3.0);
        assert_eq!(pieces.len(), 3);
        // Along east, then south.
        assert_eq!(pieces[0].1, 90.0);
        assert_eq!(pieces[1].1, 180.0);
        // The bend paved on from the piece before it.
        assert_eq!((pieces[2].1, pieces[2].2), (pieces[0].1, pieces[0].2));
        let covered = |p: DVec2| {
            pieces
                .iter()
                .any(|(piece, _, _)| pitstop_map::tile::inside(std::slice::from_ref(piece), p))
        };
        for p in [
            (5.0, 1.4),
            (5.0, -1.4),
            (11.4, 5.0),
            (10.9, -0.9),
            (0.1, 0.0),
        ] {
            assert!(covered(DVec2::new(p.0, p.1)), "{p:?}");
        }
        assert!(!covered(DVec2::new(5.0, 1.6)));
    }
}
