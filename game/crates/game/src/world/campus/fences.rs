//! The grounds' fences: galvanized posts and rails round the fields and
//! along the precinct's edges, solid to the car, open wherever a mapped
//! gate stands on them or a path or drive crosses them.

use super::plan::{Stroke, Thing};
use super::{point, Lot, Precinct};
use crate::world::landmarks::kit::{bearing, rect, Finish};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    math::DVec2,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const STEEL: Finish = Finish::Paint(0x6c7073, 0.55, 0.5);
/// A post's height and thickness, the most room between posts, and the
/// rails' heights and thickness, m.
const POST: [f64; 2] = [2.4, 0.06];
const SPAN: f64 = 3.0;
const RAILS: [f64; 3] = [0.1, 1.2, 2.35];
const RAIL: f64 = 0.04;
/// A gate's opening where no path runs through it, and the room left
/// either side of a path or drive that crosses a fence, m.
const GATE: f64 = 1.5;
const CLEAR: f64 = 0.5;
/// A gate this near a fence stands on it, m.
const ON: f64 = 2.0;

pub fn build(lot: &mut Lot) {
    let plan = lot.precinct();
    for line in plan.lines.iter().filter(|l| l.stroke == Stroke::Fence) {
        let path: Vec<DVec2> = line.path.iter().map(|&p| point(p)).collect();
        let open = openings(&path, plan);
        gates(lot, &path, &open);
        let runs = runs(&path, &open);
        // A post and the rails to the next are made by the lot that owns
        // the post, so a fence across tiles is made once.
        let owned: Vec<(DVec2, Option<DVec2>)> = runs
            .iter()
            .flat_map(|run| {
                let next = run.iter().skip(1).map(|&p| Some(p)).chain([None]);
                run.iter().copied().zip(next)
            })
            .filter(|&(p, _)| lot.owns([p.x as f32, p.y as f32]))
            .collect();
        let Some(&(first, _)) = owned.first() else {
            continue;
        };
        let mut kit = lot.kit([first.x as f32, first.y as f32]);
        let o = kit.origin();
        let at = |p: DVec2, y: f64| [p.x - o.x, lot.ground_at(p) - o.y + y, p.y - o.z];
        let mut links = Vec::new();
        for &(p, next) in &owned {
            let foot = at(p, 0.0);
            let post = rect([foot[0], foot[2]], [POST[1]; 2], 0.0);
            kit.fine
                .extrude(&post, foot[1], foot[1] + POST[0], STEEL, STEEL);
            if let Some(q) = next {
                for y in RAILS {
                    kit.fine.bar(at(p, y), at(q, y), RAIL, STEEL);
                }
                links.push((p, q));
                let (a, b) = ([p.x - o.x, p.y - o.z], [q.x - o.x, q.y - o.z]);
                let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
                kit.solid(&rect(middle, [p.distance(q), 0.2], bearing(a, b)));
            }
        }
        lot.keep(kit);
        // The chain link between each pair of posts, rail to rail.
        for (p, q) in links {
            let (a, b) = (lot.ground_at(p), lot.ground_at(q));
            let (lo, hi) = (RAILS[0], RAILS[2]);
            let span = [(p, a + lo), (q, b + lo), (q, b + hi), (p, a + hi)];
            lot.net(span, Color::WHITE);
        }
    }
}

/// The chain link's picture: one diamond of galvanized wire on nothing,
/// its smaller levels fading to the wire's share of a diamond, so from
/// afar the fence is a light grey haze.
pub fn chain_link() -> Image {
    const SIZE: usize = 32;
    let mut data = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (u, v) = (
                (x as f32 + 0.5) / SIZE as f32,
                (y as f32 + 0.5) / SIZE as f32,
            );
            // Two wires across the cell's diagonals.
            let d = (u + v - 1.0).abs().min((u - v).abs()) * SIZE as f32;
            let wire = (1.5 - d).clamp(0.0, 1.0);
            data.extend([150, 154, 156, (wire * 230.0) as u8]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: SIZE as u32,
            height: SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    crate::world::materials::add_mips(&mut image);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: 8,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// The gates the plan maps on the fence along `path`: in each opening
/// round one, two leaves of chain link on a steel frame, hinged on posts at
/// its sides and swung open into the grounds.
fn gates(lot: &mut Lot, path: &[DVec2], open: &[[f64; 2]]) {
    let plan = lot.precinct();
    let inner = plan.outline.iter().map(|&p| point(p)).sum::<DVec2>() / plan.outline.len() as f64;
    for gate in plan.points.iter().filter(|p| p.thing == Thing::Gate) {
        let (off, s) = along(path, point(gate.at));
        let Some(&[a, b]) = open.iter().find(|o| (o[0]..=o[1]).contains(&s)) else {
            continue;
        };
        if off >= ON || !lot.owns(gate.at) {
            continue;
        }
        let (h1, h2) = (point_at(path, a), point_at(path, b));
        let mut swing = (h2 - h1).perp().normalize_or_zero();
        if (inner - point(gate.at)).dot(swing) < 0.0 {
            swing = -swing;
        }
        let leaf = (b - a) / 2.0;
        let mut kit = lot.kit(gate.at);
        let o = kit.origin();
        let at = |p: DVec2, y: f64| [p.x - o.x, lot.ground_at(p) - o.y + y, p.y - o.z];
        let mut leaves = Vec::new();
        for hinge in [h1, h2] {
            let foot = at(hinge, 0.0);
            let post = rect([foot[0], foot[2]], [0.1; 2], 0.0);
            kit.fine
                .extrude(&post, foot[1], foot[1] + POST[0], STEEL, STEEL);
            let end = hinge + swing * leaf;
            for y in [0.1, 2.1] {
                kit.fine.bar(at(hinge, y), at(end, y), RAIL, STEEL);
            }
            kit.fine.bar(at(end, 0.1), at(end, 2.1), RAIL, STEEL);
            let (p, q) = ([hinge.x - o.x, hinge.y - o.z], [end.x - o.x, end.y - o.z]);
            let middle = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
            kit.solid(&rect(middle, [leaf, 0.1], bearing(p, q)));
            leaves.push((hinge, end));
        }
        lot.keep(kit);
        for (hinge, end) in leaves {
            let (y0, y1) = (lot.ground_at(hinge), lot.ground_at(end));
            let panel = [
                (hinge, y0 + 0.1),
                (end, y1 + 0.1),
                (end, y1 + 2.1),
                (hinge, y0 + 2.1),
            ];
            lot.net(panel, Color::WHITE);
        }
    }
}

/// The point `s` m along `path`.
fn point_at(path: &[DVec2], s: f64) -> DVec2 {
    let mut left = s;
    for w in path.windows(2) {
        let length = w[0].distance(w[1]);
        if left <= length {
            return w[0].lerp(w[1], left / length.max(1e-9));
        }
        left -= length;
    }
    path[path.len() - 1]
}

/// The stretches of `path`, as meters along it, left open: where a gate
/// of the precinct stands on it, and where a path or drive crosses it.
fn openings(path: &[DVec2], plan: &Precinct) -> Vec<[f64; 2]> {
    let mut open = Vec::new();
    let crossings = plan
        .lines
        .iter()
        .filter(|l| l.stroke == Stroke::Path)
        .flat_map(|l| {
            let way: Vec<DVec2> = l.path.iter().map(|&p| point(p)).collect();
            let half = f64::from(l.width) / 2.0 + CLEAR;
            crossings(path, &way)
                .into_iter()
                .map(move |s| [s - half, s + half])
        });
    open.extend(crossings);
    for gate in plan.points.iter().filter(|p| p.thing == Thing::Gate) {
        let (off, s) = along(path, point(gate.at));
        if off < ON && !open.iter().any(|&[a, b]| (a..=b).contains(&s)) {
            open.push([s - GATE / 2.0, s + GATE / 2.0]);
        }
    }
    open.sort_by(|a, b| a[0].total_cmp(&b[0]));
    open
}

/// Meters along `path` at which `way` crosses it.
fn crossings(path: &[DVec2], way: &[DVec2]) -> Vec<f64> {
    let mut found = Vec::new();
    let mut start = 0.0;
    for w in path.windows(2) {
        let (a, r) = (w[0], w[1] - w[0]);
        for v in way.windows(2) {
            let (c, s) = (v[0], v[1] - v[0]);
            let den = r.perp_dot(s);
            if den.abs() < 1e-9 {
                continue;
            }
            let (t, u) = ((c - a).perp_dot(s) / den, (c - a).perp_dot(r) / den);
            if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                found.push(start + t * r.length());
            }
        }
        start += r.length();
    }
    found
}

/// How far `p` is from `path`, and how far along it its nearest point is.
fn along(path: &[DVec2], p: DVec2) -> (f64, f64) {
    let mut best = (f64::INFINITY, 0.0);
    let mut start = 0.0;
    for w in path.windows(2) {
        let d = w[1] - w[0];
        let t = ((p - w[0]).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
        let off = p.distance(w[0] + d * t);
        if off < best.0 {
            best = (off, start + t * d.length());
        }
        start += d.length();
    }
    best
}

/// The posts of each closed stretch of `path`, `open` left out: at its
/// ends, at its bends, and no more than [`SPAN`] apart between.
fn runs(path: &[DVec2], open: &[[f64; 2]]) -> Vec<Vec<DVec2>> {
    let mut lengths = vec![0.0];
    for w in path.windows(2) {
        lengths.push(lengths[lengths.len() - 1] + w[0].distance(w[1]));
    }
    let total = lengths[lengths.len() - 1];
    let at = |s: f64| {
        let k = lengths
            .partition_point(|&l| l <= s)
            .clamp(1, path.len() - 1);
        let t = (s - lengths[k - 1]) / (lengths[k] - lengths[k - 1]).max(1e-9);
        path[k - 1].lerp(path[k], t.clamp(0.0, 1.0))
    };
    // The closed stretches between the openings.
    let mut closed = Vec::new();
    let mut from = 0.0;
    for &[a, b] in open {
        if a > from {
            closed.push([from, a.min(total)]);
        }
        from = from.max(b);
    }
    if from < total {
        closed.push([from, total]);
    }
    closed
        .into_iter()
        .filter(|[a, b]| b - a > 0.1)
        .map(|[a, b]| {
            let mut stops: Vec<f64> = [a]
                .into_iter()
                .chain(lengths.iter().copied().filter(|&l| l > a && l < b))
                .chain([b])
                .collect();
            stops.dedup_by(|x, y| (*x - *y).abs() < 0.05);
            let mut posts = vec![at(stops[0])];
            for w in stops.windows(2) {
                let n = ((w[1] - w[0]) / SPAN).ceil().max(1.0) as usize;
                posts.extend((1..=n).map(|k| at(w[0] + (w[1] - w[0]) * k as f64 / n as f64)));
            }
            posts
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fence_opens_where_a_drive_crosses_it_and_keeps_its_posts_close() {
        // A fence 30 m east along z = 0, a drive 5 m wide crossing it at x = 12.
        let fence = [DVec2::ZERO, DVec2::new(30.0, 0.0)];
        let drive = [DVec2::new(12.0, -10.0), DVec2::new(12.0, 10.0)];
        let s = crossings(&fence, &drive);
        assert_eq!(s, vec![12.0]);
        let half = 2.5 + CLEAR;
        let runs = runs(&fence, &[[12.0 - half, 12.0 + half]]);
        assert_eq!(runs.len(), 2);
        assert!((runs[0].last().unwrap().x - (12.0 - half)).abs() < 1e-9);
        assert!((runs[1][0].x - (12.0 + half)).abs() < 1e-9);
        for run in &runs {
            for w in run.windows(2) {
                assert!(w[0].distance(w[1]) <= SPAN + 1e-9);
            }
        }
        // Nothing of the fence stands in the drive.
        assert!(runs
            .iter()
            .flatten()
            .all(|p| (p.x - 12.0).abs() >= half - 1e-9));
    }

    #[test]
    fn a_fence_keeps_a_post_at_each_bend() {
        let fence = [DVec2::ZERO, DVec2::new(10.0, 0.0), DVec2::new(10.0, 10.0)];
        let runs = runs(&fence, &[]);
        assert_eq!(runs.len(), 1);
        assert!(runs[0].contains(&DVec2::new(10.0, 0.0)));
        assert_eq!(runs[0].last(), Some(&DVec2::new(10.0, 10.0)));
    }
}
