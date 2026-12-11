//! A picture of part of a graph, to look at what the rules made.

use std::fmt::Write;

use glam::{DVec2, DVec3};
use pitstop_map::graph::{Control, LaneKind, RoadGraph, Turn};

fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

fn points(p: impl IntoIterator<Item = DVec2>) -> String {
    p.into_iter()
        .map(|q| format!("{:.2},{:.2}", q.x, q.y))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The square of `size` meters around `centre` (x, z), north up, with
/// `trees` as green dots.
pub fn render(g: &RoadGraph, trees: &[DVec2], centre: DVec2, size: f64) -> String {
    let lo = centre - DVec2::splat(size / 2.0);
    let near = |p: DVec2| p.cmpge(lo - 50.0).all() && p.cmple(lo + size + 50.0).all();
    let mut s = String::new();
    let _ = write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {size} {size}" width="1600" height="1600"><rect x="{}" y="{}" width="{size}" height="{size}" fill="#e9efe2"/>"##,
        lo.x, lo.y, lo.x, lo.y
    );
    for node in g
        .nodes
        .iter()
        .filter(|n| near(flat(n.pos)) && !n.outline.is_empty())
    {
        let _ = write!(
            s,
            r##"<polygon points="{}" fill="#c9b8a6" stroke="#8a6d52" stroke-width="0.3"/>"##,
            points(node.outline.iter().copied())
        );
    }
    for lane in g
        .lanes
        .iter()
        .filter(|l| l.path.iter().any(|&p| near(flat(p))))
    {
        let colour = if lane.kind == LaneKind::Drive {
            "#8b9096"
        } else {
            "#b5b0a2"
        };
        let _ = write!(
            s,
            r##"<polyline points="{}" fill="none" stroke="{colour}" stroke-width="{:.2}" stroke-opacity="0.9"/>"##,
            points(lane.path.iter().map(|&p| flat(p))),
            lane.width - 0.25
        );
        if lane.kind == LaneKind::Drive {
            let _ = write!(
                s,
                r##"<polyline points="{}" fill="none" stroke="#ffffff" stroke-width="0.15"/>"##,
                points(lane.path.iter().map(|&p| flat(p)))
            );
            // An arrow two thirds along, pointing the way traffic goes.
            let path: Vec<DVec2> = lane.path.iter().map(|&p| flat(p)).collect();
            let (tip, d) = super::geom::at(&path, super::geom::length(&path) * 0.66);
            let r = DVec2::new(-d.y, d.x);
            let arrow = [
                tip + d * 1.2,
                tip - d * 0.8 + r * 0.9,
                tip - d * 0.8 - r * 0.9,
            ];
            let _ = write!(
                s,
                r##"<polygon points="{}" fill="#ffffff"/>"##,
                points(arrow)
            );
        }
    }
    for c in g.connections.iter().filter(|c| near(flat(c.path[0]))) {
        let colour = match c.turn {
            Turn::Straight => "#2d6cdf",
            Turn::Left => "#d23c3c",
            Turn::Right => "#2e9b4f",
            Turn::UTurn => "#8a3fd1",
        };
        let _ = write!(
            s,
            r##"<polyline points="{}" fill="none" stroke="{colour}" stroke-width="0.25" stroke-opacity="0.85"/>"##,
            points(c.path.iter().map(|&p| flat(p)))
        );
        if c.stop {
            let p = flat(c.path[0]);
            let _ = write!(
                s,
                r##"<circle cx="{:.2}" cy="{:.2}" r="0.7" fill="#c0102a"/>"##,
                p.x, p.y
            );
        }
    }
    for node in g.nodes.iter().filter(|n| near(flat(n.pos))) {
        let p = flat(node.pos);
        let mark = match node.control {
            Control::Signal(_) => {
                r##"<circle cx="X" cy="Y" r="2.2" fill="#1d9e46" stroke="#0b3d1b" stroke-width="0.4"/>"##
            }
            Control::AllWayStop => {
                r##"<rect x="X" y="Y" width="3" height="3" transform="translate(-1.5 -1.5)" fill="#c0102a"/>"##
            }
            Control::Stop => {
                r##"<circle cx="X" cy="Y" r="1.2" fill="none" stroke="#c0102a" stroke-width="0.5"/>"##
            }
            Control::Closure => {
                r##"<path d="M X Y m -2 -2 l 4 4 m 0 -4 l -4 4" stroke="#111111" stroke-width="0.8"/>"##
            }
            Control::Yield | Control::None => r##"<circle cx="X" cy="Y" r="0.5" fill="#555555"/>"##,
        };
        s.push_str(
            &mark
                .replace("X", &format!("{:.2}", p.x))
                .replace("Y", &format!("{:.2}", p.y)),
        );
    }
    for t in trees.iter().filter(|&&t| near(t)) {
        let _ = write!(
            s,
            r##"<circle cx="{:.2}" cy="{:.2}" r="0.8" fill="#2f7d32" stroke="#103d12" stroke-width="0.2"/>"##,
            t.x, t.y
        );
    }
    s.push_str("</svg>\n");
    s
}
