//! A picture of part of a pack from above: ground cover, rails, roads with
//! their drive and parking lanes, buildings colored by kind, street trees and
//! light poles.

use std::fmt::Write;

use glam::DVec2;
use pitstop_map::graph::LaneKind;
use pitstop_map::pack::Pack;
use pitstop_map::tile::{tile_of, AreaKind, BuildingKind, RailKind, TreeKind};

fn points(p: &[DVec2]) -> String {
    let p = p.iter().map(|q| format!("{:.1},{:.1}", q.x, q.y));
    p.collect::<Vec<_>>().join(" ")
}

fn area_color(kind: AreaKind) -> &'static str {
    match kind {
        AreaKind::Parking => "#b4b2ad",
        AreaKind::Grass => "#bcdc9a",
        AreaKind::Park => "#8fc46f",
        AreaKind::Pitch => "#5fb36a",
        AreaKind::Water => "#5f9fd6",
        AreaKind::Plaza => "#e3a982",
    }
}

const BUILDINGS: [(BuildingKind, &str); 10] = [
    (BuildingKind::House, "#f4a259"),
    (BuildingKind::Apartments, "#d1495b"),
    (BuildingKind::Retail, "#f2d12e"),
    (BuildingKind::Office, "#3d7ab8"),
    (BuildingKind::Tower, "#1b2f5e"),
    (BuildingKind::Industrial, "#8d6e63"),
    (BuildingKind::ParkingGarage, "#5c5f66"),
    (BuildingKind::Civic, "#9b5de5"),
    (BuildingKind::Other, "#c8c6c0"),
    (BuildingKind::Unknown, "#ffffff"),
];

/// The square of `size` meters around `centre` (x, z), north up, with a key.
pub fn render(pack: &Pack, centre: DVec2, size: f64) -> String {
    let lo = centre - size / 2.0;
    let (x0, z0) = tile_of(lo.x, lo.y);
    let (x1, z1) = tile_of(lo.x + size, lo.y + size);
    let tiles: Vec<_> = (z0..=z1)
        .flat_map(|tz| (x0..=x1).map(move |tx| (tx, tz)))
        .filter_map(|(tx, tz)| pack.tile(tx, tz))
        .collect();
    let mut s = String::new();
    let _ = write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {size} {size}" width="2400" height="2400"><rect x="{}" y="{}" width="{size}" height="{size}" fill="#e4dccb"/>"##,
        lo.x, lo.y, lo.x, lo.y
    );
    let mut areas: Vec<_> = tiles.iter().flat_map(|t| &t.areas).collect();
    areas.sort_by_key(|a| a.kind);
    for a in areas {
        let _ = write!(
            s,
            r#"<polygon points="{}" fill="{}"/>"#,
            points(&a.outline),
            area_color(a.kind)
        );
    }
    // Road surface, then its lanes: medians and bus lanes show as the
    // surface between them.
    let graph = pack.graph();
    let flat = |p: &[glam::DVec3]| p.iter().map(|p| DVec2::new(p.x, p.z)).collect::<Vec<_>>();
    let near = |p: DVec2| p.cmpge(lo - 100.0).all() && p.cmple(lo + size + 100.0).all();
    for seg in graph
        .segments
        .iter()
        .filter(|g| near(flat(&g.centerline[..1])[0]))
    {
        let _ = write!(
            s,
            r##"<polyline points="{}" fill="none" stroke="#f4f1ea" stroke-width="{}"/>"##,
            points(&flat(&seg.centerline)),
            seg.width
        );
    }
    for node in graph
        .nodes
        .iter()
        .filter(|n| n.outline.len() > 2 && near(n.outline[0]))
    {
        let _ = write!(
            s,
            r##"<polygon points="{}" fill="#a9a7a2"/>"##,
            points(&node.outline)
        );
    }
    for lane in graph.lanes.iter().filter(|l| near(flat(&l.path[..1])[0])) {
        let color = match lane.kind {
            LaneKind::Drive => "#9b9a96",
            LaneKind::Parking => "#cfcbc2",
            LaneKind::Bike => "#7fb37f",
        };
        let _ = write!(
            s,
            r##"<polyline points="{}" fill="none" stroke="{color}" stroke-width="{:.2}"/>"##,
            points(&flat(&lane.path)),
            lane.width - 0.15
        );
    }
    for r in tiles.iter().flat_map(|t| &t.rails) {
        let (color, dash) = match r.kind {
            RailKind::LightRail => ("#c0392b", ""),
            RailKind::Railway => ("#333333", r#" stroke-dasharray="6 3""#),
        };
        let _ = write!(
            s,
            r#"<polyline points="{}" fill="none" stroke="{color}" stroke-width="2"{dash}/>"#,
            points(&r.path)
        );
    }
    for b in tiles.iter().flat_map(|t| &t.buildings) {
        let color = BUILDINGS
            .iter()
            .find(|k| k.0 == b.kind)
            .map_or("#000", |k| k.1);
        let _ = write!(
            s,
            r##"<polygon points="{}" fill="{color}" stroke="#2a2a2a" stroke-width="0.4"/>"##,
            points(&b.footprint)
        );
    }
    for t in tiles.iter().flat_map(|t| &t.trees) {
        let r = if t.kind == TreeKind::Palm { 2.0 } else { 1.2 };
        let _ = write!(
            s,
            r##"<circle cx="{:.1}" cy="{:.1}" r="{r}" fill="#1e7b34"/>"##,
            t.pos.x, t.pos.z
        );
    }
    for p in tiles.iter().flat_map(|t| &t.lights) {
        let _ = write!(
            s,
            r##"<circle cx="{:.1}" cy="{:.1}" r="0.7" fill="#1d4ed8"/>"##,
            p.pos.x, p.pos.z
        );
    }
    let font = size / 90.0;
    for n in pack.neighborhoods().iter() {
        let ring = &n.rings[0];
        let c = ring.iter().sum::<DVec2>() / ring.len() as f64;
        let _ = write!(
            s,
            r##"<polygon points="{}" fill="none" stroke="#6b4f9e" stroke-width="3" stroke-dasharray="12 6"/><text x="{:.0}" y="{:.0}" font-size="{font:.0}" font-family="Helvetica" fill="#4b2f7e" text-anchor="middle">{}</text>"##,
            points(ring),
            c.x,
            c.y,
            n.name.replace('&', "&amp;")
        );
    }
    let legend = BUILDINGS.iter().map(|(k, c)| (format!("{k:?}"), *c)).chain(
        [
            AreaKind::Parking,
            AreaKind::Grass,
            AreaKind::Park,
            AreaKind::Pitch,
        ]
        .into_iter()
        .chain([AreaKind::Water, AreaKind::Plaza])
        .map(|k| (format!("{k:?}"), area_color(k))),
    );
    for (i, (label, color)) in legend.enumerate() {
        let (x, y) = (lo.x + font, lo.y + font * (1.5 + 1.4 * i as f64));
        let _ = write!(
            s,
            r##"<rect x="{x:.0}" y="{:.0}" width="{font:.0}" height="{font:.0}" fill="{color}" stroke="#222"/><text x="{:.0}" y="{y:.0}" font-size="{font:.0}" font-family="Helvetica">{label}</text>"##,
            y - font * 0.85,
            x + font * 1.5
        );
    }
    s.push_str("</svg>");
    s
}

/// Draws `PITSTOP_AT` ("x,z,size") of the pack at `PITSTOP_PACK` into the
/// file `PITSTOP_SVG`.
#[test]
#[ignore]
fn picture() {
    let pack = Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
    let at: Vec<f64> = std::env::var("PITSTOP_AT")
        .unwrap()
        .split(',')
        .map(|v| v.parse().unwrap())
        .collect();
    let svg = render(&pack, DVec2::new(at[0], at[1]), at[2]);
    std::fs::write(std::env::var("PITSTOP_SVG").unwrap(), svg).unwrap();
}
