//! Ground cover and rails from OpenStreetMap, cut into tiles.

use std::collections::BTreeMap;

use glam::DVec2;
use pitstop_map::tile::{tile_of, Area, AreaKind, Rail, RailKind, Tile, TILE_SIZE};

use crate::sources::{OsmShape, Tags};

/// Areas thinner than this many square meters after cutting are dropped.
const MIN_AREA: f64 = 1.0;

/// Every area and rail in `shapes`, whole. Lines of rivers, creeks and
/// pedestrian streets become strips as wide as they are.
pub fn cover(shapes: &[OsmShape]) -> (Vec<Area>, Vec<Rail>) {
    let (mut areas, mut rails) = (Vec::new(), Vec::new());
    for s in shapes {
        let t = &s.tags;
        let underground = t.get("tunnel").is_some_and(|v| v != "no");
        let name = t.get("name").cloned();
        let area = |kind, outline| Area {
            kind,
            outline,
            name: name.clone(),
        };
        if let Some(kind) = rail_kind(t) {
            // shortcut: tracks on bridges are dropped rather than raised;
            // give them a deck when rails are drawn in 3D.
            if !underground && t.get("bridge").is_none_or(|v| v == "no") {
                let paths = s.parts.iter().filter(|p| p.len() > 1);
                rails.extend(paths.map(|p| Rail {
                    kind,
                    path: p.clone(),
                }));
            }
        } else if let Some((kind, width)) = strip_kind(t, s.id < 0) {
            if !underground {
                areas.extend(
                    s.parts
                        .iter()
                        .filter_map(|p| strip(p, width))
                        .map(|o| area(kind, o)),
                );
            }
        } else if let Some(kind) = area_kind(t) {
            let rings = s
                .parts
                .iter()
                .filter(|p| p.len() > 3 && p.first() == p.last());
            areas.extend(rings.map(|r| area(kind, r[..r.len() - 1].to_vec())));
        }
    }
    (areas, rails)
}

fn is(tags: &Tags, key: &str, values: &[&str]) -> bool {
    tags.get(key).is_some_and(|v| values.contains(&v.as_str()))
}

pub fn rail_kind(t: &Tags) -> Option<RailKind> {
    match t.get("railway")?.as_str() {
        "light_rail" | "tram" => Some(RailKind::LightRail),
        "rail" => Some(RailKind::Railway),
        _ => None,
    }
}

/// Lines drawn as strips, and their width: the `width` tag, else a typical one.
fn strip_kind(t: &Tags, relation: bool) -> Option<(AreaKind, f64)> {
    let (kind, width) = match t.get("waterway").map(String::as_str) {
        Some("river") => (AreaKind::Water, 12.0),
        Some("canal") => (AreaKind::Water, 8.0),
        Some("stream") => (AreaKind::Water, 4.0),
        _ if is(t, "highway", &["pedestrian"])
            && !relation
            && !is(t, "area", &["yes"])
            && !is(t, "place", &["square"]) =>
        {
            (AreaKind::Plaza, 8.0)
        }
        _ => return None,
    };
    let tagged = t
        .get("width")
        .and_then(|w| w.trim_end_matches(" m").parse().ok());
    Some((kind, tagged.filter(|w: &f64| *w > 0.5).unwrap_or(width)))
}

pub fn area_kind(t: &Tags) -> Option<AreaKind> {
    use AreaKind::*;
    if t.contains_key("building") {
        return None;
    }
    if is(t, "amenity", &["parking"]) {
        let not_a_lot = [
            "multi-storey",
            "underground",
            "rooftop",
            "street_side",
            "lane",
        ];
        return (!is(t, "parking", &not_a_lot)).then_some(Parking);
    }
    if is(t, "natural", &["water"])
        || is(t, "waterway", &["riverbank"])
        || is(t, "landuse", &["reservoir", "basin"])
    {
        Some(Water)
    } else if is(t, "leisure", &["pitch", "track"]) {
        Some(Pitch)
    } else if is(t, "leisure", &["park", "dog_park", "playground"])
        || is(t, "natural", &["wood"])
        || is(t, "landuse", &["forest"])
    {
        Some(Park)
    } else if is(t, "leisure", &["garden", "golf_course"])
        || is(t, "natural", &["scrub", "shrubbery", "grassland"])
        || is(
            t,
            "landuse",
            &[
                "grass",
                "meadow",
                "recreation_ground",
                "village_green",
                "cemetery",
            ],
        )
    {
        Some(Grass)
    } else if is(t, "place", &["square"])
        || is(t, "area:highway", &["pedestrian"])
        || is(t, "highway", &["pedestrian"])
    {
        Some(Plaza)
    } else {
        None
    }
}

/// A strip `width` wide along `line`: up one side and back down the other,
/// mitred at the corners. `None` for a line with no length.
fn strip(line: &[DVec2], width: f64) -> Option<Vec<DVec2>> {
    let mut line = line.to_vec();
    line.dedup();
    if line.len() < 2 {
        return None;
    }
    let n = line.len();
    let across = |i: usize| (line[i + 1] - line[i]).normalize().perp();
    let offsets: Vec<DVec2> = (0..n)
        .map(|i| {
            let (a, b) = (across(i.saturating_sub(1)), across(i.min(n - 2)));
            let mitre = (a + b).normalize_or_zero();
            // Sharp corners would mitre far out; cap them at twice the half width.
            mitre * width / 2.0 / mitre.dot(a).max(0.5)
        })
        .collect();
    let side = |s: f64| line.iter().zip(&offsets).map(move |(p, o)| *p + *o * s);
    Some(side(1.0).chain(side(-1.0).rev()).collect())
}

/// Cuts every area and rail into the tiles it crosses. `tiles` is keyed by
/// `(tz, tx)`; parts outside every tile are dropped.
pub fn add_to_tiles(areas: &[Area], rails: &[Rail], tiles: &mut BTreeMap<(i32, i32), Tile>) {
    for area in areas {
        for (tile, lo, hi) in tiles_under(&area.outline, tiles) {
            let outline = clip_polygon(&area.outline, lo, hi);
            if outline.len() >= 3 && twice_area(&outline).abs() / 2.0 >= MIN_AREA {
                tile.areas.push(Area {
                    outline,
                    ..area.clone()
                });
            }
        }
    }
    for rail in rails {
        for (tile, lo, hi) in tiles_under(&rail.path, tiles) {
            let runs = clip_line(&rail.path, lo, hi).into_iter();
            tile.rails.extend(runs.map(|path| Rail {
                path,
                ..rail.clone()
            }));
        }
    }
}

/// The tiles that the bounding box of `points` touches, with their corners.
fn tiles_under<'a>(
    points: &[DVec2],
    tiles: &'a mut BTreeMap<(i32, i32), Tile>,
) -> impl Iterator<Item = (&'a mut Tile, DVec2, DVec2)> {
    let lo = points.iter().fold(DVec2::INFINITY, |a, p| a.min(*p));
    let hi = points.iter().fold(DVec2::NEG_INFINITY, |a, p| a.max(*p));
    let ((x0, z0), (x1, z1)) = (tile_of(lo.x, lo.y), tile_of(hi.x, hi.y));
    tiles
        .range_mut((z0, x0)..=(z1, x1))
        .filter_map(move |(&(tz, tx), tile)| {
            let corner = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE;
            (x0..=x1)
                .contains(&tx)
                .then_some((tile, corner, corner + TILE_SIZE))
        })
}

fn twice_area(points: &[DVec2]) -> f64 {
    let o = points[0];
    (1..points.len())
        .map(|i| (points[i] - o).perp_dot(points[(i + 1) % points.len()] - o))
        .sum()
}

/// The part of a polygon inside the box from `lo` to `hi` (Sutherland–Hodgman).
fn clip_polygon(points: &[DVec2], lo: DVec2, hi: DVec2) -> Vec<DVec2> {
    let mut out = points.to_vec();
    for (axis, bound, above) in [
        (0, lo.x, true),
        (0, hi.x, false),
        (1, lo.y, true),
        (1, hi.y, false),
    ] {
        let input = std::mem::take(&mut out);
        let inside = |p: DVec2| (p[axis] >= bound) == above || p[axis] == bound;
        for (i, &a) in input.iter().enumerate() {
            let b = input[(i + 1) % input.len()];
            if inside(a) {
                out.push(a);
            }
            if inside(a) != inside(b) {
                out.push(a + (b - a) * ((bound - a[axis]) / (b[axis] - a[axis])));
            }
        }
    }
    out.dedup();
    if out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    out
}

/// The runs of a line inside the box from `lo` to `hi` (Liang–Barsky on
/// each segment).
fn clip_line(points: &[DVec2], lo: DVec2, hi: DVec2) -> Vec<Vec<DVec2>> {
    let mut runs: Vec<Vec<DVec2>> = Vec::new();
    let mut joined = false;
    for w in points.windows(2) {
        let (a, d) = (w[0], w[1] - w[0]);
        let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
        for (p, q) in [
            (-d.x, a.x - lo.x),
            (d.x, hi.x - a.x),
            (-d.y, a.y - lo.y),
            (d.y, hi.y - a.y),
        ] {
            if p == 0.0 && q < 0.0 {
                t0 = 2.0;
            } else if p < 0.0 {
                t0 = t0.max(q / p);
            } else if p > 0.0 {
                t1 = t1.min(q / p);
            }
        }
        if t0 >= t1 {
            joined = false;
            continue;
        }
        let end = a + d * t1;
        match runs.last_mut() {
            Some(run) if joined && t0 == 0.0 => run.push(end),
            _ => runs.push(vec![a + d * t0, end]),
        }
        joined = t1 == 1.0;
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::tile::HeightGrid;

    fn tags(pairs: &[(&str, &str)]) -> Tags {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    fn shape(id: i64, pairs: &[(&str, &str)], points: &[(f64, f64)]) -> OsmShape {
        OsmShape {
            id,
            tags: tags(pairs),
            parts: vec![points.iter().map(|&(x, z)| DVec2::new(x, z)).collect()],
        }
    }

    const SQUARE: [(f64, f64); 5] = [
        (0.0, 0.0),
        (10.0, 0.0),
        (10.0, 10.0),
        (0.0, 10.0),
        (0.0, 0.0),
    ];
    const LINE: [(f64, f64); 3] = [(0.0, 0.0), (100.0, 0.0), (100.0, 50.0)];

    #[test]
    fn tags_pick_the_cover() {
        let one = |id, pairs: &[(&str, &str)], points: &[(f64, f64)]| {
            let (areas, rails) = cover(&[shape(id, pairs, points)]);
            (
                areas
                    .iter()
                    .map(|a| (a.kind, a.outline.len()))
                    .collect::<Vec<_>>(),
                rails.iter().map(|r| r.kind).collect::<Vec<_>>(),
            )
        };
        let lot = [("amenity", "parking"), ("parking", "surface")];
        assert_eq!(one(1, &lot, &SQUARE).0, [(AreaKind::Parking, 4)]);
        let garage = [("amenity", "parking"), ("parking", "multi-storey")];
        assert_eq!(one(1, &garage, &SQUARE).0, []);
        assert_eq!(
            one(1, &[("leisure", "park"), ("building", "yes")], &SQUARE).0,
            []
        );
        assert_eq!(
            one(1, &[("leisure", "pitch")], &SQUARE).0,
            [(AreaKind::Pitch, 4)]
        );
        let plaza = [("highway", "pedestrian"), ("area", "yes")];
        assert_eq!(one(1, &plaza, &SQUARE).0, [(AreaKind::Plaza, 4)]);
        // Lines become strips: up one side and back down the other.
        let street = [("highway", "pedestrian")];
        assert_eq!(one(1, &street, &LINE).0, [(AreaKind::Plaza, 6)]);
        assert_eq!(
            one(1, &[("waterway", "river")], &LINE).0,
            [(AreaKind::Water, 6)]
        );
        let culvert = [("waterway", "stream"), ("tunnel", "culvert")];
        assert_eq!(one(1, &culvert, &LINE), (vec![], vec![]));
        assert_eq!(
            one(1, &[("railway", "tram")], &LINE).1,
            [RailKind::LightRail]
        );
        assert_eq!(one(1, &[("railway", "rail")], &LINE).1, [RailKind::Railway]);
        let bridge = [("railway", "rail"), ("bridge", "yes")];
        assert_eq!(one(1, &bridge, &LINE), (vec![], vec![]));
        assert_eq!(one(1, &[("railway", "abandoned")], &LINE), (vec![], vec![]));
    }

    #[test]
    fn strip_is_as_wide_as_the_line() {
        let line: Vec<DVec2> = LINE.iter().map(|&(x, z)| DVec2::new(x, z)).collect();
        let outline = strip(&line, 12.0).unwrap();
        assert_eq!(outline[0], DVec2::new(0.0, 6.0));
        // The mitres at the right-angle corner sit half a width out on both legs.
        assert!((outline[1] - DVec2::new(94.0, 6.0)).length() < 1e-9);
        assert!((outline[4] - DVec2::new(106.0, -6.0)).length() < 1e-9);
        assert!((twice_area(&outline).abs() / 2.0 - 12.0 * 150.0).abs() < 1e-6);
        let tagged = shape(1, &[("waterway", "stream"), ("width", "3")], &LINE);
        assert_eq!(
            strip_kind(&tagged.tags, false),
            Some((AreaKind::Water, 3.0))
        );
        assert_eq!(strip(&[DVec2::ONE, DVec2::ONE], 4.0), None);
    }

    fn empty_tiles(range: std::ops::RangeInclusive<i32>) -> BTreeMap<(i32, i32), Tile> {
        let mut tiles = BTreeMap::new();
        for tz in range.clone() {
            for tx in range.clone() {
                let terrain = HeightGrid {
                    n: 2,
                    cell: 512.0,
                    heights: vec![0.0; 4],
                };
                let (buildings, trees, lights) = (Vec::new(), Vec::new(), Vec::new());
                let (areas, rails) = (Vec::new(), Vec::new());
                let tile = Tile {
                    tx,
                    tz,
                    terrain,
                    buildings,
                    trees,
                    lights,
                    areas,
                    rails,
                };
                tiles.insert((tz, tx), tile);
            }
        }
        tiles
    }

    #[test]
    fn areas_and_rails_are_cut_at_tile_edges() {
        let mut tiles = empty_tiles(-1..=0);
        // A 100 m square on the origin, a sliver too thin to keep, and a
        // diamond around the corner where the tiles meet.
        let square = |c: DVec2, w: f64, h: f64| {
            vec![
                c + DVec2::new(-w, -h),
                c + DVec2::new(w, -h),
                c + DVec2::new(w, h),
                c + DVec2::new(-w, h),
            ]
        };
        let diamond = vec![
            DVec2::new(0.0, -20.0),
            DVec2::new(20.0, 0.0),
            DVec2::new(0.0, 20.0),
            DVec2::new(-20.0, 0.0),
        ];
        let area = |outline| Area {
            kind: AreaKind::Park,
            outline,
            name: Some("Green".into()),
        };
        let areas = [
            area(square(DVec2::ZERO, 50.0, 50.0)),
            area(square(DVec2::new(100.0, 0.001), 50.0, 0.002)),
            area(diamond),
        ];
        // A track crossing from the west tile into the east one and back.
        let path = vec![
            DVec2::new(-30.0, 10.0),
            DVec2::new(30.0, 10.0),
            DVec2::new(30.0, 20.0),
            DVec2::new(-30.0, 20.0),
        ];
        let rail = Rail {
            kind: RailKind::Railway,
            path,
        };
        add_to_tiles(&areas, &[rail], &mut tiles);

        let pieces: Vec<&Area> = tiles.values().flat_map(|t| &t.areas).collect();
        assert_eq!(
            pieces.len(),
            8,
            "the square and the diamond in four tiles each"
        );
        let total: f64 = pieces
            .iter()
            .map(|a| twice_area(&a.outline).abs() / 2.0)
            .sum();
        assert!((total - 100.0 * 100.0 - 800.0).abs() < 1e-6, "{total}");
        assert!(pieces.iter().all(|a| a.name.as_deref() == Some("Green")));
        let east = &tiles[&(0, 0)];
        let runs: Vec<&Vec<DVec2>> = east.rails.iter().map(|r| &r.path).collect();
        assert_eq!(
            runs,
            [&vec![
                DVec2::new(0.0, 10.0),
                DVec2::new(30.0, 10.0),
                DVec2::new(30.0, 20.0),
                DVec2::new(0.0, 20.0)
            ]]
        );
        let west = &tiles[&(0, -1)];
        assert_eq!(west.rails.len(), 2);
        assert_eq!(
            west.rails[1].path,
            [DVec2::new(0.0, 20.0), DVec2::new(-30.0, 20.0)]
        );
        assert!(tiles[&(-1, 0)].rails.is_empty());
    }
}
