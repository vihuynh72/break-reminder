//! The road rules on a hand-made town, and a run on the real cache.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use glam::{DVec2, DVec3};
use pitstop_core::{geo::to_latlon, ground::Ground};
use pitstop_map::graph::{Control, LaneKind, Light, RoadClass, RoadGraph, Segment, Turn};
use pitstop_map::street::{CROSSWALK, STOP_GAP};
use pitstop_map::{
    fixtures::grid_city,
    ground::{inside, MapGround},
    pack::Pack,
    tile::Tile,
};

use super::{build_graph, check, lanes, ways};
use crate::sources::{Dem, Member, Osm, OsmNode, OsmRelation, OsmWay, Street};
use crate::terrain::{over_pavement, tile_terrain};
use crate::Raw;

/// Lanes the city's widths give, against the `lanes` tag, on each edge of a
/// tagged way the city also has. A tagged odd count on a two-way road
/// includes the shared turn lane.
pub fn lane_match(raw: &Raw) -> (usize, usize) {
    let city = lanes::CityIndex::new(&raw.streets);
    let selected = ways::select(&raw.osm);
    let dem = &raw.dem;
    let lo = dem.origin - DVec2::splat(dem.spacing / 2.0);
    let hi = lo + DVec2::new(dem.cols as f64, dem.rows as f64) * dem.spacing;
    let (mut hit, mut total) = (0, 0);
    for e in super::topology::edges(&raw.osm, &selected, lo, hi) {
        let way = &selected[e.way];
        let (Some(_), Some((f, b, both))) = (way.tag("lanes"), lanes::tagged(way)) else {
            continue;
        };
        let Some(width) = city.width(&e.points, &ways::name(way.tags()), way.oneway) else {
            continue;
        };
        let (wf, wb, _, middle) = lanes::from_width(width, way.class, way.oneway);
        total += 1;
        hit += usize::from(wf + wb + usize::from(middle) == f + b + both);
    }
    (hit, total)
}

fn tags(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// A town of 500 m by 500 m: two four-lane avenues crossing at a signal at the
/// origin, a three-lane one-way street, a residential street with stop signs
/// where it meets the avenue, and an all-way stop. Roads run past the map edge.
fn town() -> Raw {
    let mut nodes = HashMap::new();
    let mut node = |id: i64, x: f64, z: f64, t: &[(&str, &str)]| {
        nodes.insert(
            id,
            OsmNode {
                pos: DVec2::new(x, z),
                tags: tags(t),
            },
        );
        id
    };
    // Avenue A runs west to east along z = 0, avenue B north to south along x = 0.
    let a = vec![
        node(1, -300.0, 0.0, &[]),
        node(2, -150.0, 0.0, &[]),
        node(3, 0.0, 0.0, &[("highway", "traffic_signals")]),
        node(4, 150.0, 0.0, &[]),
        node(5, 300.0, 0.0, &[]),
    ];
    let b = vec![
        node(10, 0.0, -300.0, &[]),
        node(11, 0.0, -150.0, &[]),
        3,
        node(12, 0.0, 300.0, &[]),
    ];
    // Residential C along z = -150, with stop signs facing the avenue.
    let c = vec![
        node(20, -300.0, -150.0, &[]),
        node(21, -150.0, -150.0, &[]),
        node(
            22,
            -20.0,
            -150.0,
            &[("highway", "stop"), ("direction", "forward")],
        ),
        11,
        node(
            23,
            20.0,
            -150.0,
            &[("highway", "stop"), ("direction", "backward")],
        ),
        node(24, 150.0, -150.0, &[("highway", "stop"), ("stop", "all")]),
        node(25, 300.0, -150.0, &[]),
    ];
    // One-way D southbound along x = -150; residential E between C and A along x = 150.
    let d = vec![
        node(30, -150.0, -300.0, &[]),
        21,
        2,
        node(31, -150.0, 300.0, &[]),
    ];
    let e = vec![24, 4];
    let way = |id: i64, nodes: Vec<i64>, t: &[(&str, &str)]| OsmWay {
        id,
        nodes,
        tags: tags(t),
    };
    let ways = vec![
        way(
            100,
            a,
            &[
                ("highway", "primary"),
                ("lanes", "4"),
                ("name", "Test Avenue"),
            ],
        ),
        way(
            101,
            b,
            &[
                ("highway", "primary"),
                ("lanes", "4"),
                ("name", "Sample Boulevard"),
            ],
        ),
        way(
            102,
            c,
            &[("highway", "residential"), ("name", "Quiet Street")],
        ),
        way(
            103,
            d,
            &[
                ("highway", "secondary"),
                ("lanes", "3"),
                ("oneway", "yes"),
                ("name", "One Way"),
            ],
        ),
        way(
            104,
            e,
            &[("highway", "residential"), ("name", "Short Street")],
        ),
    ];
    let member = |kind: &str, id: i64, role: &str| Member {
        kind: kind.into(),
        id,
        role: role.into(),
    };
    let restrictions = vec![OsmRelation {
        id: 200,
        members: vec![
            member("way", 100, "from"),
            member("node", 3, "via"),
            member("way", 101, "to"),
        ],
        tags: tags(&[("type", "restriction"), ("restriction", "no_right_turn")]),
    }];
    let street = |id: i64, name: &str, from: DVec2, to: DVec2, width_ft: f64| Street {
        id,
        name: name.into(),
        speed_limit: Some(30.0 * 0.44704),
        width: Some(width_ft * 0.3048),
        paths: vec![vec![from, to]],
    };
    let streets = vec![
        street(
            1,
            "Test Ave",
            DVec2::new(-300.0, 0.0),
            DVec2::new(300.0, 0.0),
            68.0,
        ),
        street(
            2,
            "Sample Blvd",
            DVec2::new(0.0, -300.0),
            DVec2::new(0.0, 300.0),
            68.0,
        ),
        street(
            3,
            "Quiet St",
            DVec2::new(-300.0, -150.0),
            DVec2::new(300.0, -150.0),
            40.0,
        ),
        street(
            4,
            "One Way",
            DVec2::new(-150.0, -300.0),
            DVec2::new(-150.0, 300.0),
            50.0,
        ),
    ];
    let dem = Dem {
        origin: DVec2::splat(-249.0),
        spacing: 2.0,
        cols: 250,
        rows: 250,
        heights: vec![20.0; 250 * 250],
    };
    Raw {
        osm: Osm {
            nodes,
            ways,
            restrictions,
        },
        streets,
        signals: vec![],
        lights: vec![],
        trees: vec![],
        buildings: vec![],
        dem,
        cover: vec![],
        land_use: vec![],
        neighborhoods: vec![],
    }
}

#[test]
fn every_lane_leads_somewhere() {
    let g = build_graph(&town());
    assert_eq!(check::stuck_lanes(&g), 0);
    // The map edge closes roads, and two-way roads turn around there.
    let closures: Vec<usize> = (0..g.nodes.len())
        .filter(|&n| g.nodes[n].control == Control::Closure)
        .collect();
    assert_eq!(closures.len(), 8);
    assert!(g
        .connections
        .iter()
        .any(|c| c.turn == Turn::UTurn && closures.contains(&(c.node as usize))));
}

/// The town on ground rising 1 m per 100 m east and 0.5 m per 100 m south.
fn sloped_town() -> Raw {
    let mut raw = town();
    let dem = &mut raw.dem;
    for (k, h) in dem.heights.iter_mut().enumerate() {
        let p = dem.origin + DVec2::new((k % dem.cols) as f64, (k / dem.cols) as f64) * dem.spacing;
        *h = (20.0 + 0.01 * p.x + 0.005 * p.y) as f32;
    }
    raw
}

/// Bakes `raw` into a pack and opens it again: the ground with all four
/// tiles loaded, and what the bake wrote.
fn bake(raw: &Raw, test: &str) -> (MapGround, crate::Baked) {
    let ((n, w), (s, e)) = (
        to_latlon(DVec2::splat(-250.0)),
        to_latlon(DVec2::splat(250.0)),
    );
    let out = std::env::temp_dir().join(format!("pitstop-bake-{test}-{}", std::process::id()));
    let args = crate::Args {
        area: "downtown".into(),
        out: out.clone(),
        bbox: crate::Bbox { s, w, n, e },
        cache: std::path::PathBuf::new(),
        offline: true,
    };
    let baked = crate::write_pack(raw, &args).unwrap();
    let pack = Pack::open(&out).unwrap();
    let mut ground = MapGround::new(pack.graph());
    for (tx, tz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
        ground.add_tile(&pack.tile(tx, tz).unwrap());
    }
    std::fs::remove_dir_all(out).unwrap();
    (ground, baked)
}

#[test]
fn lanes_lie_on_terrain() {
    let (ground, baked) = bake(&sloped_town(), "lanes");
    let points: Vec<_> = baked
        .graph
        .lanes
        .iter()
        .flat_map(|l| l.path.iter().step_by(3))
        .collect();
    assert!(points.len() > 100);
    for p in points {
        let ground = ground.contact(p.x, p.z, p.y).unwrap().height;
        assert!(
            (p.y - ground).abs() < 0.3,
            "lane at {p} is {} m off",
            p.y - ground
        );
    }
}

#[test]
fn bridge_over_a_street_gives_two_levels() {
    // A bridge from (75, -100) to (75, 100), over avenue A at (75, 0).
    let mut raw = sloped_town();
    for (id, z) in [(40, -100.0), (41, 100.0)] {
        let pos = DVec2::new(75.0, z);
        raw.osm.nodes.insert(
            id,
            OsmNode {
                pos,
                tags: BTreeMap::new(),
            },
        );
    }
    raw.osm.ways.push(OsmWay {
        id: 105,
        nodes: vec![40, 41],
        tags: tags(&[
            ("highway", "residential"),
            ("bridge", "yes"),
            ("layer", "1"),
        ]),
    });
    let (ground, baked) = bake(&raw, "bridge");
    let b = baked.bridges;
    assert_eq!((b.crossings, b.raised), (1, 1));

    let road = ground.contact(75.0, 0.0, 20.0).unwrap();
    assert!(
        (road.height - 20.75).abs() < 0.3,
        "avenue at {}",
        road.height
    );
    let deck = ground.contact(75.0, 0.0, road.height + 10.0).unwrap();
    assert!(
        deck.height - road.height >= 5.0 - 1e-6,
        "deck at {}",
        deck.height
    );
    let on_deck = ground.contact(75.0, 0.0, deck.height + 0.2).unwrap();
    assert_eq!(on_deck.height, deck.height);
}

/// A freeway on a bank 6 m high, but for the 16 m its bridge is mapped with over
/// a street 9 m wide.
#[test]
fn a_freeway_bank_keeps_off_the_street_through_it() {
    let freeway = [("highway", "motorway"), ("oneway", "yes"), ("lanes", "3")];
    let bridge = [&freeway[..], &[("bridge", "yes"), ("layer", "1")]].concat();
    let street = [("highway", "residential"), ("parking:both", "no")];
    let mut raw = map(
        &[
            (&freeway, &[(1, -240.0, 0.0), (2, -8.0, 0.0)]),
            (&bridge, &[(2, -8.0, 0.0), (3, 8.0, 0.0)]),
            (&freeway, &[(3, 8.0, 0.0), (4, 240.0, 0.0)]),
            (&street, &[(5, 0.0, -200.0), (6, 0.0, 200.0)]),
        ],
        &[],
    );
    let dem = &mut raw.dem;
    for (k, h) in dem.heights.iter_mut().enumerate() {
        let p = dem.origin + DVec2::new((k % dem.cols) as f64, (k / dem.cols) as f64) * dem.spacing;
        let bank = p.x.abs() > 8.0 && p.y.abs() < 12.0;
        *h = if bank { 26.0 } else { 20.0 };
    }
    let (ground, baked) = bake(&raw, "bank");
    let deck = baked.graph.segments.iter().find(|s| s.bridge).unwrap();
    let half = f64::from(baked.graph.segments[3].width) / 2.0;
    let ends = [deck.centerline[0], *deck.centerline.last().unwrap()];
    assert!(ends.iter().all(|p| p.x.abs() > half + 8.0), "{ends:?}");
    for z in -20..=20 {
        for x in [-half + 0.1, -half / 2.0, 0.0, half / 2.0, half - 0.1] {
            let road = ground.contact(x, f64::from(z), 20.0).unwrap().height;
            let (what, top) = ground.drawn(x, f64::from(z), road).unwrap();
            assert!(top - road < 0.02, "{what:?} {top} over {road} at {x}, {z}");
        }
    }
}

#[test]
fn ramps_carry_the_number_of_their_exit_and_where_they_lead() {
    let freeway = [("highway", "motorway"), ("lanes", "3"), ("ref", "CA 87")];
    let exit = [
        ("highway", "motorway_link"),
        ("destination:ref", "CA 82"),
        ("destination:street", "Park Avenue; San Carlos Street"),
    ];
    let own = [
        ("highway", "motorway_link"),
        ("junction:ref", "7B"),
        ("destination", "Gilroy"),
        ("destination:street", "First Street"),
    ];
    let graph = build_graph(&map(
        &[
            (&freeway, &[(1, -240.0, 0.0), (2, -100.0, 0.0)]),
            (&freeway, &[(2, -100.0, 0.0), (3, 100.0, 0.0)]),
            (&freeway, &[(3, 100.0, 0.0), (4, 240.0, 0.0)]),
            (&exit, &[(2, -100.0, 0.0), (5, 240.0, 90.0)]),
            (&own, &[(3, 100.0, 0.0), (6, 240.0, -50.0)]),
        ],
        &[(2, &[("highway", "motorway_junction"), ("ref", "6A")])],
    ));
    let signs = |way: i64| {
        let s = graph.segments.iter().find(|s| s.way_id == way).unwrap();
        let [toward, places] = [&s.toward, &s.places].map(|v| v.join("+"));
        [s.route.clone(), s.exit.clone(), toward, places]
    };
    assert_eq!(signs(1000), ["CA 87", "", "", ""]);
    assert_eq!(signs(1001), ["CA 87", "", "", ""]);
    let streets = "Park Avenue+San Carlos Street";
    assert_eq!(signs(1003), ["", "6A", "CA 82", streets]);
    assert_eq!(signs(1004), ["", "7B", "", "Gilroy"]);
}

#[test]
fn the_pavement_of_a_fork_reaches_each_road() {
    let freeway = [("highway", "motorway"), ("lanes", "3")];
    let exit = [("highway", "motorway_link"), ("lanes", "2")];
    let graph = build_graph(&map(
        &[
            (&freeway, &[(1, -240.0, 0.0), (2, 0.0, 0.0)]),
            (&exit, &[(2, 0.0, 0.0), (3, 240.0, 70.0)]),
            (&exit, &[(2, 0.0, 0.0), (4, 240.0, -50.0)]),
        ],
        &[],
    ));
    let fork = graph.nodes.iter().find(|n| n.segments.len() == 3).unwrap();
    for &s in &fork.segments {
        let road = &graph.segments[s as usize];
        let line = road.centerline.iter().map(|p| DVec2::new(p.x, p.z));
        let mut line: Vec<DVec2> = line.collect();
        if graph.nodes[road.from as usize] != *fork {
            line.reverse();
        }
        let out = (line[1] - line[0]).normalize();
        for side in [-0.95, -0.5, 0.0, 0.5, 0.95] {
            let p = line[0] - out * 0.02 + out.perp() * side * f64::from(road.width) / 2.0;
            assert!(inside(&fork.outline, p), "{p} of way {}", road.way_id);
        }
    }
}

#[test]
fn a_road_over_a_tunnel_is_a_bridge() {
    let ramp = [("highway", "motorway_link"), ("oneway", "yes")];
    let tunnel = [&ramp[..], &[("tunnel", "yes"), ("layer", "-1")]].concat();
    let graph = build_graph(&map(
        &[
            (&ramp, &[(1, -240.0, 0.0), (2, 240.0, 0.0)]),
            (&ramp, &[(3, 0.0, -240.0), (4, 0.0, -20.0)]),
            (&tunnel, &[(4, 0.0, -20.0), (5, 0.0, 20.0)]),
            (&ramp, &[(5, 0.0, 20.0), (6, 0.0, 240.0)]),
        ],
        &[],
    ));
    // The road nearest the crossing, of those that are bridges and those not.
    let height = |bridge: bool| {
        let roads = graph.segments.iter().filter(|s| s.bridge == bridge);
        let points = roads.flat_map(|s| &s.centerline);
        let far = |p: &DVec3| p.x.hypot(p.z);
        points.min_by(|a, b| far(a).total_cmp(&far(b))).unwrap().y
    };
    let free = height(true) - height(false);
    assert!((5.0..8.0).contains(&free), "{free:.2} m");
    assert_eq!(super::breaches(&graph), Vec::<String>::new());
}

#[test]
fn no_land_lies_over_pavement() {
    // A freeway climbs a bank to a bridge over a street, and its exit falls
    // beside the bank to that street.
    let freeway = [("highway", "motorway"), ("lanes", "3")];
    let bridge = [&freeway[..], &[("bridge", "yes"), ("layer", "1")]].concat();
    let exit = [("highway", "motorway_link"), ("oneway", "yes")];
    let street = [("highway", "residential")];
    let raw = map(
        &[
            (&freeway, &[(1, 0.0, -240.0), (2, 0.0, -200.0)]),
            (&freeway, &[(2, 0.0, -200.0), (3, 0.0, -20.0)]),
            (&bridge, &[(3, 0.0, -20.0), (4, 0.0, 20.0)]),
            (&freeway, &[(4, 0.0, 20.0), (5, 0.0, 240.0)]),
            (&exit, &[(2, 0.0, -200.0), (6, 40.0, -60.0), (7, 60.0, 0.0)]),
            (
                &street,
                &[(8, -240.0, 0.0), (7, 60.0, 0.0), (9, 240.0, 0.0)],
            ),
        ],
        &[],
    );
    let (_, mut baked) = bake(&raw, "over");
    let over = |tiles: &[Tile]| over_pavement(&baked.graph, tiles);
    assert_eq!(over(&baked.tiles), []);
    // Land 6 cm higher shows on the roads.
    for tile in &mut baked.tiles {
        tile.terrain.heights.iter_mut().for_each(|h| *h += 0.06);
    }
    assert!(over(&baked.tiles).len() > 1000);
}

#[test]
fn land_between_two_levels_stays_under_the_lower_road() {
    let dem = Dem {
        origin: DVec2::splat(-300.0),
        spacing: 300.0,
        cols: 3,
        rows: 3,
        heights: vec![30.0; 9],
    };
    let any = grid_city(2).segments.remove(0);
    // A ramp 4 m under a freeway, in a cut: under its edge, and beside it.
    for apart in [9.0, 11.0, 12.5, 14.0] {
        let road = |class: RoadClass, y: f64, z: f64| Segment {
            class,
            centerline: [-200.0, 200.0].map(|x| DVec3::new(x, y, z)).to_vec(),
            width: 12.0,
            ..any.clone()
        };
        let graph = Arc::new(RoadGraph {
            segments: vec![
                road(RoadClass::Motorway, 24.0, 0.3),
                road(RoadClass::Ramp, 20.0, 0.3 + apart),
            ],
            ..Default::default()
        });
        let roads = MapGround::for_land(graph.clone());
        let tiles = [(-1, -1), (-1, 0), (0, -1), (0, 0)].map(|(tx, tz)| Tile {
            tx,
            tz,
            terrain: tile_terrain(&dem, tx, tz, &roads),
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        });
        assert_eq!(over_pavement(&graph, &tiles), [], "{apart} m apart");
        // And no lower than that.
        let lowest = tiles.iter().flat_map(|t| &t.terrain.heights);
        let lowest = lowest.copied().fold(f32::INFINITY, f32::min);
        assert!((lowest - 20.0).abs() < 0.01, "{lowest}, {apart} m apart");
    }
}

#[test]
fn a_short_bridge_over_a_cut_stays_gentle() {
    // Avenue A runs in a cut 6 m deep and 50 m wide; a street crosses it on
    // a bridge mapped only 20 m long, its ends on the slopes of the cut.
    let mut raw = town();
    let dem = &mut raw.dem;
    for (k, h) in dem.heights.iter_mut().enumerate() {
        let z = dem.origin.y + (k / dem.cols) as f64 * dem.spacing;
        *h -= (6.0 * (1.0 - (z.abs() - 15.0).max(0.0) / 10.0)).clamp(0.0, 6.0) as f32;
    }
    for (id, z) in [(40, -200.0), (41, -10.0), (42, 10.0), (43, 200.0)] {
        raw.osm.nodes.insert(
            id,
            OsmNode {
                pos: DVec2::new(75.0, z),
                tags: BTreeMap::new(),
            },
        );
    }
    let street = [("highway", "residential")];
    for (id, nodes, bridge) in [
        (105, vec![40, 41], false),
        (106, vec![41, 42], true),
        (107, vec![42, 43], false),
    ] {
        let mut t = tags(&street);
        if bridge {
            t.insert("bridge".into(), "yes".into());
        }
        raw.osm.ways.push(OsmWay { id, nodes, tags: t });
    }
    let g = build_graph(&raw);
    assert_eq!(check::steep_bridges(&g, 0.10).0, 0);
}

/// The sloped town with 0.6 m bumps every 50 m from west to east, too short
/// for the roads to follow.
fn bumpy_town() -> Raw {
    let mut raw = sloped_town();
    let dem = &mut raw.dem;
    for (k, h) in dem.heights.iter_mut().enumerate() {
        let x = dem.origin.x + (k % dem.cols) as f64 * dem.spacing;
        *h += (0.6 * (x / 8.0).sin()) as f32;
    }
    raw
}

#[test]
fn roads_meet_at_one_height() {
    let g = build_graph(&bumpy_town());
    for (n, node) in g.nodes.iter().enumerate() {
        let ends: Vec<f64> = node
            .segments
            .iter()
            .flat_map(|&s| {
                let s = &g.segments[s as usize];
                let c = &s.centerline;
                [(s.from, c[0].y), (s.to, c[c.len() - 1].y)]
            })
            .filter(|&(end, _)| end as usize == n)
            .map(|(_, y)| y)
            .collect();
        for y in &ends {
            assert!((y - ends[0]).abs() < 1e-6, "ends {ends:?} at node {n}");
        }
    }
}

#[test]
fn terrain_lies_close_under_roads() {
    let (ground, baked) = bake(&bumpy_town(), "under");
    let mut under = 0;
    for tile in &baked.tiles {
        // At the samples and halfway between them.
        for k in 0..256 * 256 {
            let [dx, dz] = [k % 256, k / 256].map(|i| f64::from(i) * crate::terrain::CELL / 2.0);
            let (x, z) = (f64::from(tile.tx) * 512.0, f64::from(tile.tz) * 512.0);
            let h = tile.terrain.sample(dx, dz);
            let c = ground.contact(x + dx, z + dz, h).unwrap();
            if c.surface == pitstop_core::ground::Surface::Asphalt {
                under += 1;
                assert!(
                    // The pack keeps the road to 2 mm.
                    (-3e-3..0.1).contains(&(c.height - h)),
                    "terrain {h} at a road {} high at ({x}, {z}) + ({dx}, {dz})",
                    c.height
                );
            }
        }
    }
    assert!(under > 4000, "{under} points under roads");
}

#[test]
fn road_edge_blends_into_terrain() {
    let (ground, _) = bake(&bumpy_town(), "edge");
    // Walk south off avenue A, along z = 0, at points of the block from x = 0 to 150.
    for x in [40.0, 60.0, 75.0, 90.0, 110.0] {
        let mut last = ground.contact(x, 0.0, 30.0).unwrap().height;
        for k in 1..=300 {
            let z = 0.1 * f64::from(k);
            let h = ground.contact(x, z, last).unwrap().height;
            assert!(
                (h - last).abs() <= 0.1 * 0.1 + 1e-4,
                "{:.3} m step at ({x}, {z})",
                h - last
            );
            last = h;
        }
    }
}

#[test]
fn graph_is_one_component() {
    assert!(check::reachable_share(&build_graph(&town())) >= 0.98);
}

#[test]
fn lane_counts_match_tags() {
    let (hit, total) = lane_match(&town());
    assert!(
        total >= 3 && hit as f64 >= 0.8 * total as f64,
        "{hit} of {total}"
    );
}

#[test]
fn one_ways_have_no_back_lanes() {
    let g = build_graph(&town());
    assert_eq!(check::oneway_back_lanes(&g), 0);
    let d = g.segments.iter().find(|s| s.way_id == 103).unwrap();
    let drive = d
        .lanes_fwd
        .iter()
        .filter(|&&l| g.lanes[l as usize].kind == LaneKind::Drive)
        .count();
    assert_eq!(drive, 3);
}

#[test]
fn signal_phases_never_conflict() {
    let g = build_graph(&town());
    assert_eq!(g.signals.len(), 1);

    // No lane on either avenue only turns left, so lefts go with the rest
    // and give way: one phase for each avenue.
    let signal = &g.signals[0];
    assert_eq!(signal.phases.len(), 2);
    assert!(
        (60.0..=80.0).contains(&signal.cycle()),
        "{}",
        signal.cycle()
    );
    assert_eq!(check::signal_conflicts(&g), vec![]);
    assert_eq!(check::unsafe_timing(&g), vec![]);
}

#[test]
fn every_signal_phase_has_time_to_go() {
    // The divided avenue's junction has more phases than two.
    let g = build_graph(&split_junctions());
    let phases = g.signals.iter().flat_map(|s| &s.phases);
    assert!(phases.clone().count() > 2);
    // Paths at one node closer than a car's width are never green together.
    assert_eq!(check::signal_conflicts(&g), vec![]);
    assert_eq!(check::unsafe_timing(&g), vec![]);
}

/// Two six-lane avenues crossing at a signal; each way has `marks` for its
/// three lanes.
fn wide_crossing(marks: &str) -> Raw {
    let avenue = [
        ("highway", "primary"),
        ("lanes", "6"),
        ("turn:lanes:forward", marks),
        ("turn:lanes:backward", marks),
    ];
    map(
        &[
            (&avenue, &[(1, -240.0, 0.0), (2, 0.0, 0.0), (3, 240.0, 0.0)]),
            (&avenue, &[(4, 0.0, -240.0), (2, 0.0, 0.0), (5, 0.0, 240.0)]),
        ],
        &[(2, &[("highway", "traffic_signals")])],
    )
}

#[test]
fn lanes_into_signals_and_stop_signs_end_short_of_the_crosswalk() {
    let g = build_graph(&town());
    let [full, part, none] = check::stop_lines(&g, CROSSWALK + STOP_GAP);
    assert!(full >= 8 && part == 0 && none == 0, "{full} {part} {none}");
    // The avenue going on past the stop sign on Quiet Street runs to the intersection.
    let lanes_to = |x: f64, z: f64| {
        g.lanes.iter().filter(move |l| {
            let end = l.path[l.path.len() - 1];
            l.kind == LaneKind::Drive && DVec2::new(end.x - x, end.z - z).length() < 20.0
        })
    };
    let reach = |l: &pitstop_map::graph::Lane| {
        let s = &g.segments[l.segment as usize];
        let end = if l.forward {
            s.centerline[s.centerline.len() - 1]
        } else {
            s.centerline[0]
        };
        let p = &l.path;
        let (a, b) = (p[p.len() - 2], p[p.len() - 1]);
        (end - b).dot((b - a).normalize())
    };
    let quiet = |l: &&pitstop_map::graph::Lane| g.segments[l.segment as usize].way_id == 102;
    assert!(lanes_to(0.0, -150.0)
        .filter(|l| !quiet(l))
        .all(|l| reach(l) < 0.5));
    assert!(lanes_to(0.0, -150.0)
        .filter(quiet)
        .all(|l| reach(l) > CROSSWALK + STOP_GAP - 0.1));
    assert_eq!(check::stuck_lanes(&g), 0);
    assert_eq!(check::signal_conflicts(&g), vec![]);
}

#[test]
fn left_turns_get_a_phase_only_where_the_lanes_call_for_one() {
    let lefts_alone = |g: &RoadGraph| {
        let left = |c: &u32| g.connections[*c as usize].turn == Turn::Left;
        let phases = &g.signals[0].phases;
        phases
            .iter()
            .filter(|p| p.connections.iter().all(left))
            .count()
    };
    // One turn lane across two lanes straight on: the left waits for a gap
    // in the same phase as the rest.
    let g = build_graph(&wide_crossing("left|through|through"));
    assert_eq!(g.signals[0].phases.len(), 2);
    assert_eq!(lefts_alone(&g), 0);
    // Two turn lanes: phases for the lefts alone, long enough for a queue
    // of four to clear.
    let g = build_graph(&wide_crossing("left|left|through"));
    assert!(lefts_alone(&g) >= 2);
    let phases = &g.signals[0].phases;
    assert!(phases.iter().all(|p| p.green >= 10.8), "{phases:?}");
    assert_eq!(check::signal_conflicts(&g), vec![]);
    assert_eq!(check::unsafe_timing(&g), vec![]);
}

/// A one-way avenue east along z = 0, crossed every 120 m by two-way
/// streets at signals.
fn avenue_with_signals() -> Raw {
    let avenue = [
        ("highway", "primary"),
        ("oneway", "yes"),
        ("lanes", "2"),
        ("name", "Wave Avenue"),
    ];
    let street = [("highway", "secondary"), ("lanes", "2")];
    let xs = [-180.0, -60.0, 60.0, 180.0];
    let mut points: Vec<(i64, f64, f64)> = vec![(1, -240.0, 0.0)];
    points.extend(xs.iter().enumerate().map(|(i, &x)| (10 + i as i64, x, 0.0)));
    points.push((2, 240.0, 0.0));
    let crossings: Vec<Vec<(i64, f64, f64)>> = xs
        .iter()
        .enumerate()
        .map(|(i, &x)| {
            let id = 20 + 2 * i as i64;
            vec![(id, x, -200.0), (10 + i as i64, x, 0.0), (id + 1, x, 200.0)]
        })
        .collect();
    let mut ways: Vec<Line> = vec![(&avenue, &points)];
    ways.extend(crossings.iter().map(|c| (&street[..], &c[..])));
    let signal = [("highway", "traffic_signals")];
    let marks: Vec<(i64, Pairs)> = (0..xs.len())
        .map(|i| (10 + i as i64, &signal[..]))
        .collect();
    map(&ways, &marks)
}

#[test]
fn a_car_at_the_limit_meets_green_after_green() {
    let g = build_graph(&avenue_with_signals());
    assert_eq!(g.signals.len(), 4);
    assert_eq!(check::signal_conflicts(&g), vec![]);
    assert_eq!(check::unsafe_timing(&g), vec![]);
    // Along the avenue's first lane, straight on at each node.
    let avenue = |l: u32| g.segments[g.lanes[l as usize].segment as usize].way_id == 1000;
    let mut lane = (0..g.lanes.len() as u32)
        .filter(|&l| avenue(l) && g.lanes[l as usize].kind == LaneKind::Drive)
        .min_by(|&a, &b| {
            g.lanes[a as usize].path[0]
                .x
                .total_cmp(&g.lanes[b as usize].path[0].x)
        })
        .unwrap();
    // Each signal's connection and the seconds at the limit from the first
    // signal's line to its line.
    let (mut at, mut signals) = (None, Vec::new());
    loop {
        let l = &g.lanes[lane as usize];
        let v = f64::from(g.segments[l.segment as usize].speed_limit);
        let Some(&c) = l.outgoing.iter().find(|&&c| {
            let c = &g.connections[c as usize];
            c.turn == Turn::Straight && avenue(c.to)
        }) else {
            break;
        };
        let conn = &g.connections[c as usize];
        if let Control::Signal(s) = g.nodes[conn.node as usize].control {
            signals.push((s, c, *at.get_or_insert(0.0)));
        }
        let ahead = f64::from(conn.length + g.lanes[conn.to as usize].length);
        at = at.map(|t| t + ahead / v);
        lane = conn.to;
    }
    assert_eq!(signals.len(), 4);
    // Cars leaving the first signal early, midway and late in its green.
    let (s, c, _) = signals[0];
    let first = &g.signals[s as usize];
    let onset = (0..900)
        .map(|k| f64::from(k) / 10.0)
        .find(|&t| first.light(c, t) == Light::Red && first.light(c, t + 0.1) == Light::Green)
        .unwrap();
    for after in [1.0, 10.0, 20.0] {
        for &(s, c, t) in &signals {
            let light = g.signals[s as usize].light(c, onset + after + t);
            assert_eq!(light, Light::Green, "{after} s into the green, at {t:.1} s");
        }
    }
}

#[test]
fn turn_restrictions_and_stops_hold() {
    let g = build_graph(&town());
    let signal = g.signals[0].node;
    let way_of = |lane: u32| g.segments[g.lanes[lane as usize].segment as usize].way_id;
    assert!(!g.connections.iter().any(|c| c.node == signal
        && way_of(c.from) == 100
        && way_of(c.to) == 101
        && c.turn == Turn::Right));
    let pos = |n: usize| DVec2::new(g.nodes[n].pos.x, g.nodes[n].pos.z);
    let at = |x: f64, z: f64| {
        (0..g.nodes.len())
            .find(|&n| pos(n).distance(DVec2::new(x, z)) < 1.0)
            .unwrap()
    };
    // Quiet Street stops for the avenue; the avenue does not stop.
    let minor = at(0.0, -150.0);
    assert_eq!(g.nodes[minor].control, Control::Stop);
    for c in g.connections.iter().filter(|c| c.node as usize == minor) {
        assert_eq!(c.stop, way_of(c.from) == 102, "{c:?}");
    }
    let all_way = at(150.0, -150.0);
    assert_eq!(g.nodes[all_way].control, Control::AllWayStop);
    assert!(g
        .connections
        .iter()
        .filter(|c| c.node as usize == all_way)
        .all(|c| c.stop));
}

type Pairs<'a> = &'a [(&'a str, &'a str)];
/// A way: its tags, and its points as (node id, x, z).
type Line<'a> = (Pairs<'a>, &'a [(i64, f64, f64)]);

/// A flat 500 m map of `ways`, each tags and points as (node id, x, z), with
/// `marks` tagging some nodes. Ways get ids from 1000 up.
fn map(ways: &[Line], marks: &[(i64, Pairs)]) -> Raw {
    let mut raw = town();
    raw.osm.nodes.clear();
    raw.osm.restrictions.clear();
    raw.streets.clear();
    raw.osm.ways = ways
        .iter()
        .enumerate()
        .map(|(i, (t, points))| {
            for &(id, x, z) in points.iter() {
                let tags = marks.iter().find(|m| m.0 == id).map_or(&[][..], |m| m.1);
                raw.osm.nodes.insert(
                    id,
                    OsmNode {
                        pos: DVec2::new(x, z),
                        tags: self::tags(tags),
                    },
                );
            }
            OsmWay {
                id: 1000 + i as i64,
                nodes: points.iter().map(|p| p.0).collect(),
                tags: tags(t),
            }
        })
        .collect();
    raw
}

/// Nodes within `r` meters of (x, z).
fn nodes_near(g: &RoadGraph, x: f64, z: f64, r: f64) -> Vec<usize> {
    (0..g.nodes.len())
        .filter(|&n| DVec2::new(g.nodes[n].pos.x, g.nodes[n].pos.z).distance(DVec2::new(x, z)) < r)
        .collect()
}

/// A divided avenue, its halves 14 m apart, crossed at signals by a street;
/// side streets meeting a road 12 m apart; and a road whose name changes.
fn split_junctions() -> Raw {
    let avenue = [("highway", "primary"), ("oneway", "yes"), ("lanes", "2")];
    let street = [("highway", "secondary"), ("lanes", "2")];
    let minor = [("highway", "residential")];
    let signal = [("highway", "traffic_signals")];
    map(
        &[
            (
                &avenue,
                &[(1, 300.0, -7.0), (2, 0.0, -7.0), (3, -300.0, -7.0)],
            ),
            (&avenue, &[(4, -300.0, 7.0), (5, 0.0, 7.0), (6, 300.0, 7.0)]),
            (
                &street,
                &[
                    (7, 0.0, -300.0),
                    (2, 0.0, -7.0),
                    (5, 0.0, 7.0),
                    (8, 0.0, 300.0),
                ],
            ),
            (
                &[("highway", "residential"), ("name", "Main Street")],
                &[
                    (10, -300.0, -150.0),
                    (11, -100.0, -150.0),
                    (12, -88.0, -150.0),
                    (13, 100.0, -150.0),
                ],
            ),
            (
                &[("highway", "residential"), ("name", "Main Avenue")],
                &[(13, 100.0, -150.0), (14, 300.0, -150.0)],
            ),
            (&minor, &[(15, -100.0, -300.0), (11, -100.0, -150.0)]),
            (&minor, &[(12, -88.0, -150.0), (16, -88.0, -60.0)]),
        ],
        &[(2, &signal), (5, &signal)],
    )
}

#[test]
fn a_junction_mapped_as_several_nodes_is_one() {
    let g = build_graph(&split_junctions());
    // The street crosses both halves of the avenue at one node with one signal.
    let centre = nodes_near(&g, 0.0, 0.0, 20.0);
    assert_eq!(centre.len(), 1);
    assert_eq!(g.signals.len(), 1);
    assert_eq!(g.nodes[centre[0]].control, Control::Signal(0));
    assert_eq!(check::signal_conflicts(&g), vec![]);
    assert_eq!(check::stuck_lanes(&g), 0);
    assert_eq!(check::short_drive_lanes(&g, 3.0), 0);
    assert_eq!(check::hooks(&g), Vec::<u32>::new());
    assert_eq!(check::bent_straights(&g, 45.0), Vec::<u32>::new());
    // A left off the street goes straight onto the far half: southbound,
    // which runs the way the street is drawn, onto the eastbound half.
    let way_of = |lane: u32| g.segments[g.lanes[lane as usize].segment as usize].way_id;
    let lefts: Vec<_> = g
        .connections
        .iter()
        .filter(|c| c.node as usize == centre[0] && way_of(c.from) == 1002 && c.turn == Turn::Left)
        .collect();
    assert_eq!(lefts.len(), 2);
    for c in lefts {
        let south = g.lanes[c.from as usize].forward;
        assert_eq!(way_of(c.to), if south { 1001 } else { 1000 });
    }
    // Side streets 12 m apart meet the road at one node, and go on across it.
    let side = nodes_near(&g, -94.0, -150.0, 20.0);
    assert_eq!(side.len(), 1);
    assert!(g.connections.iter().any(|c| c.node as usize == side[0]
        && way_of(c.from) == 1005
        && way_of(c.to) == 1006
        && c.turn == Turn::Straight));
    // Where only the name changes, the road runs on without a node.
    assert!(nodes_near(&g, 100.0, -150.0, 2.0).is_empty());
}

#[test]
fn lanes_stay_clear_of_street_trees() {
    // A two-lane one-way street 50 ft curb to curb, as the city has it, with
    // a row of trees 4 m left of its middle where its left parking would be,
    // and a row 9 m right of it, past its curb.
    let mut raw = map(
        &[(
            &[("highway", "secondary"), ("oneway", "yes"), ("lanes", "2")],
            &[(1, -300.0, 0.0), (2, 0.0, 0.0), (3, 300.0, 0.0)],
        )],
        &[],
    );
    raw.streets = vec![Street {
        id: 1,
        name: String::new(),
        speed_limit: None,
        width: Some(50.0 * 0.3048),
        paths: vec![vec![DVec2::new(-300.0, 0.0), DVec2::new(300.0, 0.0)]],
    }];
    raw.trees = (-20..20)
        .flat_map(|i| {
            [
                (f64::from(i) * 10.0, -4.0),
                (f64::from(i) * 10.0 + 5.0, 9.0),
            ]
        })
        .map(|(x, z)| crate::sources::Tree {
            id: 0,
            pos: DVec2::new(x, z),
            species: String::new(),
            height: None,
            spread: None,
        })
        .collect();
    let g = build_graph(&raw);
    let trees: Vec<DVec2> = raw.trees.iter().map(|t| t.pos).collect();
    assert_eq!(check::inside_lanes(&g, &trees, |_| true), (vec![], vec![]));
    // The tag still says how many lanes there are.
    let drive = |s: &pitstop_map::graph::Segment| {
        s.lanes_fwd
            .iter()
            .filter(|&&l| g.lanes[l as usize].kind == LaneKind::Drive)
            .count()
    };
    assert!(!g.segments.is_empty() && g.segments.iter().all(|s| drive(s) == 2));
}

#[test]
fn what_stands_in_the_road_moves_behind_the_curb() {
    let g = build_graph(&town());
    let road = super::Roadway::new(&g);
    let lane = g
        .lanes
        .iter()
        .find(|l| l.kind == LaneKind::Drive && l.length > 60.0)
        .unwrap();
    let mid = lane.path[lane.path.len() / 2];
    let mid = DVec2::new(mid.x, mid.z);
    // Two in one lane almost on top of each other, one in the signalled
    // junction at the origin, and one off the road.
    let points = [
        mid,
        mid + DVec2::new(0.3, 0.2),
        DVec2::new(1.0, 1.0),
        DVec2::new(-80.0, -70.0),
    ];
    assert!(road.contains(points[0]) && road.contains(points[2]));
    assert!(!road.contains(points[3]));
    let (placed, moved) = road.move_off(&points);
    assert_eq!((moved, placed[3]), (3, points[3]));
    for (i, &p) in placed.iter().enumerate() {
        assert!(!road.contains(p), "{p} is still in the road");
        assert!(
            p.distance(points[i]) < 15.0,
            "{p} moved far from {}",
            points[i]
        );
        for &q in &placed[i + 1..] {
            assert!(p.distance(q) >= 1.5, "{p} and {q} stand too close");
        }
    }
    assert_eq!(check::inside_lanes(&g, &placed, |_| true), (vec![], vec![]));
}

#[test]
fn buildings_give_way_to_the_road() {
    let g = build_graph(&map(
        &[(
            &[("highway", "residential"), ("lanes", "2")],
            &[(1, -300.0, 0.0), (2, 0.0, 0.0), (3, 300.0, 0.0)],
        )],
        &[],
    ));
    let road = &g.segments[0];
    let walk = f64::from(road.width) / 2.0 + 1.6;
    let ground = road.centerline[0].y;
    let driven = super::Driven::new(&g);
    // From `x` to `x + 10`, and from `a` to `b` across the road.
    let cut = |a: f64, b: f64, low: f64, top: f64| {
        let ring = [(0.0, a), (10.0, a), (10.0, b), (0.0, b)];
        let ring = ring.map(|(x, z)| DVec2::new(x, z)).to_vec();
        let across = |part: &Vec<DVec2>| {
            let z = part.iter().map(|p| p.y);
            [
                z.clone().fold(f64::MAX, f64::min),
                z.fold(f64::MIN, f64::max),
            ]
        };
        let parts = driven.cut(ring, low, top);
        parts.iter().map(across).collect::<Vec<_>>()
    };
    let close = |found: Vec<[f64; 2]>, want: &[[f64; 2]]| {
        let same = |(a, b): (&[f64; 2], &[f64; 2])| (0..2).all(|i| (a[i] - b[i]).abs() < 0.01);
        assert!(
            found.len() == want.len() && found.iter().zip(want).all(same),
            "{found:?} for {want:?}"
        );
    };
    let (low, top) = (ground, ground + 8.0);
    // Clear of the lanes, over the edge, in the middle, and across the road.
    close(cut(2.7, 20.0, low, top), &[[2.7, 20.0]]);
    close(cut(1.0, 20.0, low, top), &[[walk, 20.0]]);
    close(cut(-4.0, 6.0, low, top), &[]);
    close(cut(-30.0, 40.0, low, top), &[[walk, 40.0], [-30.0, -walk]]);
    // The road goes over its roof.
    close(cut(-4.0, 6.0, low - 9.0, top - 9.0), &[[-4.0, 6.0]]);
}

#[test]
fn every_stop_has_room_before_it() {
    // Streets crossing at an all-way stop 3 m inside the east edge of the map.
    let street = [("highway", "residential")];
    let raw = map(
        &[
            (
                &street,
                &[(1, 247.0, -300.0), (2, 247.0, 0.0), (3, 247.0, 300.0)],
            ),
            (&street, &[(4, 0.0, 0.0), (2, 247.0, 0.0), (5, 300.0, 0.0)]),
        ],
        &[(2, &[("highway", "stop"), ("stop", "all")])],
    );
    let g = build_graph(&raw);
    assert!(g.connections.iter().any(|c| c.stop));
    assert_eq!(check::cramped_stops(&g, 5.0), Vec::<u32>::new());
    assert_eq!(check::stuck_lanes(&g), 0);
}

/// A one-way road going from three lanes to four at x = 0, and a two-way
/// road going from one lane each way to two lanes one way at x = 0.
fn lane_changes() -> Raw {
    let one = |lanes| {
        [
            ("highway", "secondary"),
            ("oneway", "yes"),
            ("lanes", lanes),
        ]
    };
    let two = |lanes| [("highway", "secondary"), ("lanes", lanes)];
    map(
        &[
            (&one("3"), &[(1, -300.0, -100.0), (2, 0.0, -100.0)]),
            (&one("4"), &[(2, 0.0, -100.0), (3, 300.0, -100.0)]),
            (&two("2"), &[(4, -300.0, 100.0), (5, 0.0, 100.0)]),
            (&two("3"), &[(5, 0.0, 100.0), (6, 300.0, 100.0)]),
        ],
        &[],
    )
}

#[test]
fn lanes_stay_in_line_where_their_count_changes() {
    let g = build_graph(&lane_changes());
    assert_eq!(check::lane_jumps(&g), Vec::<u32>::new());
    for z in [-100.0, 100.0] {
        let node = nodes_near(&g, 0.0, z, 1.0)[0] as u32;
        for c in g.connections.iter().filter(|c| c.node == node) {
            let (p, q) = (&g.lanes[c.from as usize], &g.lanes[c.to as usize]);
            let (a, b) = (p.path[p.path.len() - 1], q.path[0]);
            // The lane nearest the middle of the road runs straight on.
            if p.index == 0 && q.index == 0 {
                assert!((a.z - b.z).abs() < 0.05, "{a} to {b}");
            }
            // An added lane opens over at least 20 m, beside the lane before
            // it rather than split off it.
            assert!(c.length >= 20.0, "{} m at {z}", c.length);
            assert_eq!(g.lanes[c.from as usize].outgoing.len(), 1);
        }
    }
}

/// A four-lane eastbound freeway along z = -60 with an off-ramp to a street
/// along z = 30 and a metered on-ramp back from it. The off-ramp's signal
/// stands 12 m up it, where it widens.
fn interchange() -> Raw {
    let freeway = [("highway", "motorway"), ("lanes", "4"), ("ref", "I 0")];
    let ramp = |lanes| [("highway", "motorway_link"), ("lanes", lanes)];
    map(
        &[
            (
                &freeway,
                &[
                    (1, -300.0, -60.0),
                    (2, -120.0, -60.0),
                    (3, 120.0, -60.0),
                    (4, 300.0, -60.0),
                ],
            ),
            (
                &ramp("1"),
                &[(2, -120.0, -60.0), (10, -60.0, -45.0), (11, -5.0, 19.0)],
            ),
            (&ramp("2"), &[(11, -5.0, 19.0), (5, 0.0, 30.0)]),
            (
                &ramp("1"),
                &[
                    (5, 0.0, 30.0),
                    (12, 20.0, -10.0),
                    (13, 60.0, -45.0),
                    (3, 120.0, -60.0),
                ],
            ),
            (
                &[("highway", "secondary"), ("lanes", "4")],
                &[(6, -300.0, 30.0), (5, 0.0, 30.0), (7, 300.0, 30.0)],
            ),
        ],
        &[
            (11, &[("highway", "traffic_signals")]),
            (
                13,
                &[
                    ("highway", "traffic_signals"),
                    ("traffic_signals", "ramp_meter"),
                ],
            ),
        ],
    )
}

#[test]
fn a_ramp_stops_only_at_its_street() {
    let g = build_graph(&interchange());
    let lit: Vec<usize> = (0..g.nodes.len())
        .filter(|&n| matches!(g.nodes[n].control, Control::Signal(_)))
        .collect();
    assert_eq!(lit, nodes_near(&g, 0.0, 30.0, 5.0));
    assert_eq!(g.signals.len(), 1);
}

/// Over a ridge 12 m high with sides of 60%, a freeway and its ramps, and a
/// bridge across them, keep to gentle grades and leave room below the deck.
#[test]
fn freeway_heights_are_gentle_over_rough_ground() {
    let mut raw = interchange();
    let dem = &mut raw.dem;
    for (k, h) in dem.heights.iter_mut().enumerate() {
        let x = dem.origin.x + (k % dem.cols) as f64 * dem.spacing;
        *h = 20.0 + (12.0 - 0.6 * (f64::abs(x) - 60.0).max(0.0)).max(0.0) as f32;
    }
    for (id, z) in [(40, -200.0), (41, -20.0)] {
        let pos = DVec2::new(-200.0, z);
        let tags = BTreeMap::new();
        raw.osm.nodes.insert(id, OsmNode { pos, tags });
    }
    raw.osm.ways.push(OsmWay {
        id: 105,
        nodes: vec![40, 41],
        tags: tags(&[("highway", "residential"), ("bridge", "yes")]),
    });
    let (mut g, stats) = super::build(&raw);
    assert_eq!((stats.crossings, stats.raised), (1, 1));
    assert_eq!(super::breaches(&g), Vec::<String>::new());

    let deck = g.segments.iter_mut().find(|s| s.bridge).unwrap();
    deck.centerline.iter_mut().for_each(|p| p.y -= 1.0);
    let ramp = g.segments.iter_mut().find(|s| s.class == RoadClass::Ramp);
    ramp.unwrap().centerline[2].y += 1.0;
    let found = super::breaches(&g).join("; ");
    for what in ["free between", "climbs", "bends", "apart in height"] {
        assert!(found.contains(what), "{what} not in: {found}");
    }
}

/// A freeway's deck clears the pavement in the middle of a junction, not only
/// the roads that lead into it.
#[test]
fn a_deck_clears_the_junction_below_it() {
    let street = [("highway", "secondary"), ("lanes", "4")];
    let mut deck = tags(&[("highway", "motorway"), ("lanes", "3"), ("bridge", "yes")]);
    deck.insert("layer".into(), "1".into());
    let mut raw = map(
        &[
            (&street, &[(1, -200.0, 0.0), (2, 0.0, 0.0), (3, 200.0, 0.0)]),
            (&street, &[(4, 0.0, -200.0), (2, 0.0, 0.0), (5, 0.0, 200.0)]),
            (
                &[("highway", "motorway"), ("lanes", "3")],
                &[(6, -300.0, -299.0), (7, -200.0, -199.0)],
            ),
            (&[], &[(7, -200.0, -199.0), (8, 200.0, 201.0)]),
            (
                &[("highway", "motorway"), ("lanes", "3")],
                &[(8, 200.0, 201.0), (9, 300.0, 301.0)],
            ),
        ],
        &[],
    );
    raw.osm.ways[3].tags = deck;
    let g = build_graph(&raw);
    let deck = g.segments.iter().find(|s| s.bridge).unwrap();
    let over = deck
        .centerline
        .iter()
        .min_by(|a, b| a.with_y(0.0).length().total_cmp(&b.with_y(0.0).length()))
        .unwrap();
    let node = &g.nodes[nodes_near(&g, 0.0, 0.0, 5.0)[0]];
    assert!(over.y - node.pos.y > 6.0, "{} over {}", over.y, node.pos.y);
}

/// A freeway going from five lanes to three loses them one at a time.
#[test]
fn a_freeway_narrows_by_one_lane_at_a_time() {
    let freeway = |lanes| [("highway", "motorway"), ("lanes", lanes)];
    let g = build_graph(&map(
        &[
            (&freeway("5"), &[(1, -300.0, 0.0), (2, -150.0, 0.0)]),
            (&freeway("3"), &[(2, -150.0, 0.0), (3, 300.0, 0.0)]),
        ],
        &[],
    ));
    let mut pieces: Vec<&Segment> = g.segments.iter().collect();
    pieces.sort_by(|a, b| a.centerline[0].x.total_cmp(&b.centerline[0].x));
    let lanes: Vec<usize> = pieces.iter().map(|s| s.lanes_fwd.len()).collect();
    assert_eq!(lanes, [5, 4, 3]);
    let long = g.lanes[pieces[1].lanes_fwd[0] as usize].length;
    assert!(long > 130.0, "four lanes run on for {long} m");
    for l in 0..g.lanes.len() as u32 {
        let into = g.connections.iter().filter(|c| c.to == l).count();
        assert!(into <= 2, "{into} lanes run into lane {l}");
    }
}

/// Every lane a freeway or ramp opens is reached from the lane beside it.
#[test]
fn lanes_that_open_on_a_freeway_are_reached() {
    let g = build_graph(&interchange());
    let mut reached = vec![false; g.lanes.len()];
    for c in &g.connections {
        reached[c.to as usize] = true;
    }
    for (l, lane) in g.lanes.iter().enumerate() {
        let s = &g.segments[lane.segment as usize];
        let begins = g.nodes[s.from as usize].segments.len() == 1;
        let freeway = matches!(s.class, RoadClass::Motorway | RoadClass::Ramp);
        assert!(
            reached[l] || begins || !freeway,
            "way {} lane {l}",
            s.way_id
        );
    }
}

/// Where a divided street loses a lane and closes to one road, each side keeps
/// to its own half of it up to there.
#[test]
fn the_halves_of_a_street_lie_side_by_side() {
    let half = |lanes| {
        [
            ("highway", "secondary"),
            ("oneway", "yes"),
            ("lanes", lanes),
            ("name", "Snell"),
        ]
    };
    let whole = [("highway", "secondary"), ("lanes", "2"), ("name", "Snell")];
    let g = build_graph(&map(
        &[
            (
                &half("1"),
                &[(2, -100.0, 5.0), (7, -15.0, 5.0), (3, 0.0, 0.0)],
            ),
            (
                &half("1"),
                &[(3, 0.0, 0.0), (8, -15.0, -5.0), (4, -100.0, -5.0)],
            ),
            (&half("2"), &[(1, -300.0, 5.0), (2, -100.0, 5.0)]),
            (&half("2"), &[(4, -100.0, -5.0), (5, -300.0, -5.0)]),
            (&whole, &[(3, 0.0, 0.0), (6, 300.0, 0.0)]),
        ],
        &[],
    ));
    let gap = between(&g, 1000, 1001, -300.0..300.0);
    assert!(gap > 3.2, "lanes of the two sides lie {gap} m apart");
    // East is on the south side.
    let end = |way: i64, last: bool| {
        let s = g.segments.iter().find(|s| s.way_id == way).unwrap();
        let path = &g.lanes[s.lanes_fwd[0] as usize].path;
        path[if last { path.len() - 1 } else { 0 }].z
    };
    let ends = [end(1000, true), end(1001, false)];
    assert!(ends[0] > 1.4 && ends[1] < -1.4, "they end at {ends:?}");
}

/// The least distance between the middles of the lanes of ways `a` and `b`,
/// along `x` of those of `a`.
fn between(g: &RoadGraph, a: i64, b: i64, x: std::ops::Range<f64>) -> f64 {
    let lanes = |way: i64| {
        let own = move |s: &&Segment| s.way_id == way;
        let ids = g.segments.iter().filter(own).flat_map(|s| &s.lanes_fwd);
        ids.map(|&l| {
            g.lanes[l as usize]
                .path
                .iter()
                .map(|p| DVec2::new(p.x, p.z))
        })
    };
    let lines: Vec<Vec<DVec2>> = lanes(b).map(|l| l.collect()).collect();
    let points = lanes(a).flatten().filter(|p| x.contains(&p.x));
    let gaps = points.flat_map(|p| lines.iter().map(move |l| super::geom::project(l, p).1));
    gaps.fold(f64::MAX, f64::min)
}

/// A side street drawn on the lanes of an expressway lies beside them, and a
/// slip road that leaves a street at a slant is soon clear of it. One in a
/// median stays there: on its other side lies the other half.
#[test]
fn smaller_roads_keep_off_the_lanes_of_a_street() {
    let big = |name| {
        [
            ("highway", "primary"),
            ("oneway", "yes"),
            ("lanes", "4"),
            ("name", name),
        ]
    };
    let slip = [("highway", "primary_link"), ("oneway", "yes")];
    let side = [("highway", "residential"), ("name", "Comstock")];
    let along = |id: i64, from: f64, z: f64| [(id, from, z), (id + 1, 0.0, z), (id + 2, -from, z)];
    let g = build_graph(&map(
        &[
            (
                &big("Montague"),
                &[(1, -300.0, 0.0), (2, -200.0, 0.0), (3, 300.0, 0.0)],
            ),
            (
                &slip,
                &[
                    (2, -200.0, 0.0),
                    (4, 0.0, 14.0),
                    (5, 100.0, 60.0),
                    (6, 300.0, 60.0),
                ],
            ),
            (&big("Central"), &along(10, -300.0, -150.0)),
            (&side, &along(20, -300.0, -142.0)),
            (&big("Lawrence"), &along(30, -300.0, 150.0)),
            (&big("Lawrence"), &along(40, 300.0, 136.0)),
            (&slip, &along(50, -300.0, 143.0)),
            (
                &slip,
                &[
                    (2, -200.0, 0.0),
                    (60, -190.0, 0.4),
                    (61, 0.0, -14.0),
                    (62, 100.0, -60.0),
                    (63, 300.0, -60.0),
                ],
            ),
        ],
        &[],
    ));
    // The map has it clear of the lanes at 119 m.
    let gap = between(&g, 1001, 1000, -130.0..300.0);
    assert!(gap > 3.2, "the slip road lies {gap} m from a lane");
    let gap = between(&g, 1003, 1002, -200.0..200.0);
    assert!(gap > 3.2, "the side street lies {gap} m from a lane");
    let median = g.segments.iter().find(|s| s.way_id == 1006).unwrap();
    let lane = &g.lanes[median.lanes_fwd[0] as usize].path;
    assert!(lane.iter().all(|p| (p.z - 143.0).abs() < 0.1), "{lane:?}");
    // Nor does one that leaves on the left, though it starts out on the right.
    let left = g.segments.iter().find(|s| s.way_id == 1007).unwrap();
    let lane = &g.lanes[left.lanes_fwd[0] as usize].path;
    let past = lane.iter().find(|p| p.x > -100.0).unwrap();
    assert!((past.z + 6.4).abs() < 1.0, "it lies at {past}");
}

/// The map draws ramps on a freeway's outer lanes, one that only runs beside
/// it and one that has left it: both lie next to the lanes.
#[test]
fn a_ramp_lies_beside_the_lanes_of_a_freeway() {
    let freeway = [("highway", "motorway"), ("lanes", "4")];
    let ramp = [("highway", "motorway_link"), ("lanes", "1")];
    let g = build_graph(&map(
        &[
            (
                &freeway,
                &[(1, -300.0, 0.0), (2, -200.0, 0.0), (3, 300.0, 0.0)],
            ),
            (&ramp, &[(4, -300.0, 7.0), (5, 0.0, 7.0), (6, 300.0, 7.0)]),
            (
                &ramp,
                &[
                    (2, -200.0, 0.0),
                    (7, -150.0, -4.0),
                    (8, 100.0, -4.0),
                    (9, 300.0, -60.0),
                ],
            ),
        ],
        &[],
    ));
    for way in [1001, 1002] {
        // The ramp starts where the lane it goes on from ends.
        let gap = between(&g, way, 1000, -190.0..300.0);
        assert!(gap > 3.2, "ramp {way} lies {gap} m from a lane");
    }
}

/// Straight off a ramp whose left lanes turn, the right lane keeps right.
#[test]
fn a_slip_road_that_only_leads_back_is_left_out() {
    // Between the halves of an avenue, across from a driveway, then a street.
    let avenue = [("highway", "primary"), ("oneway", "yes")];
    let slip = [("highway", "primary_link"), ("oneway", "yes")];
    let halves: [Line; 3] = [
        (
            &avenue,
            &[(1, 300.0, -10.0), (2, 40.0, -10.0), (3, -300.0, -10.0)],
        ),
        (
            &avenue,
            &[(4, -300.0, 10.0), (5, 0.0, 10.0), (6, 300.0, 10.0)],
        ),
        (&slip, &[(2, 40.0, -10.0), (7, 10.0, 0.0), (5, 0.0, 10.0)]),
    ];
    let slips = |kind: &str| {
        let on = [("highway", kind)];
        let ways = [&halves[..], &[(&on, &[(5, 0.0, 10.0), (8, -20.0, 200.0)])]].concat();
        let raw = map(&ways, &[]);
        let ways = ways::select(&raw.osm);
        ways.iter().filter(|w| w.class == RoadClass::Ramp).count()
    };
    assert_eq!((slips("service"), slips("residential")), (0, 1));
}

#[test]
fn a_slip_road_does_not_lead_back_into_the_street_it_leaves() {
    // A one-way street off an avenue that runs north, and a slip road from it
    // back to the avenue just past their corner, all one junction there.
    let avenue = [("highway", "secondary"), ("oneway", "yes"), ("lanes", "4")];
    let street = [("highway", "residential"), ("oneway", "yes")];
    let slip = [("highway", "secondary_link"), ("oneway", "yes")];
    let g = build_graph(&map(
        &[
            (
                &avenue,
                &[
                    (1, 0.0, 200.0),
                    (2, 0.0, 0.0),
                    (3, 0.0, -17.0),
                    (4, 0.0, -200.0),
                ],
            ),
            (&street, &[(2, 0.0, 0.0), (5, 36.0, -25.0)]),
            (
                &slip,
                &[(5, 36.0, -25.0), (7, 18.0, -11.0), (3, 0.0, -17.0)],
            ),
            (
                &[("highway", "residential")],
                &[(5, 36.0, -25.0), (6, 200.0, -140.0)],
            ),
        ],
        &[],
    ));
    let class = |l: u32| g.segments[g.lanes[l as usize].segment as usize].class;
    let from_slip = || (g.connections.iter()).filter(|c| class(c.from) == RoadClass::Ramp);
    assert!(from_slip().any(|c| class(c.to) == RoadClass::Arterial));
    assert!(from_slip().all(|c| class(c.to) != RoadClass::Residential));
    assert_eq!(check::stuck_lanes(&g), 0);
}

#[test]
fn the_right_lane_of_a_ramp_goes_on_clear_of_those_that_turn() {
    let ramp = [
        ("highway", "motorway_link"),
        ("lanes", "3"),
        ("turn:lanes", "left|left|through"),
    ];
    let street = [("highway", "secondary"), ("lanes", "4")];
    let on = [
        ("highway", "residential"),
        ("oneway", "yes"),
        ("lanes", "2"),
    ];
    let g = build_graph(&map(
        &[
            (&ramp, &[(1, 0.0, 200.0), (2, 0.0, 0.0)]),
            (&street, &[(3, -200.0, 0.0), (2, 0.0, 0.0), (4, 200.0, 0.0)]),
            (&on, &[(2, 0.0, 0.0), (5, 0.0, -200.0)]),
        ],
        &[],
    ));
    let lanes = |way: i64| {
        &g.segments
            .iter()
            .find(|s| s.way_id == way)
            .unwrap()
            .lanes_fwd
    };
    let drive = |l: &&u32| g.lanes[**l as usize].kind == LaneKind::Drive;
    let right = lanes(1000)[2];
    let to: Vec<u32> = (g.connections.iter())
        .filter(|c| c.from == right && lanes(1002).contains(&c.to))
        .map(|c| c.to)
        .collect();
    assert_eq!(to, [*lanes(1002).iter().filter(drive).next_back().unwrap()]);
}

/// The halves of a freeway drawn so close that their lanes overlap move apart
/// to leave a barrier and a meter of shoulder each.
#[test]
fn halves_of_a_freeway_move_apart_where_their_lanes_would_overlap() {
    let freeway = [("highway", "motorway"), ("lanes", "3")];
    let g = build_graph(&map(
        &[
            (
                &freeway,
                &[(1, 300.0, -5.0), (11, 0.0, -5.0), (2, -300.0, -5.0)],
            ),
            (
                &freeway,
                &[(3, -300.0, 5.0), (13, 0.0, 5.0), (4, 300.0, 5.0)],
            ),
        ],
        &[],
    ));
    for way in [1000, 1001] {
        assert!((beside(&g, way)[0] - 1.0).abs() < 0.05);
        let s = g.segments.iter().find(|s| s.way_id == way).unwrap();
        let middle = s.centerline[s.centerline.len() / 2].z.abs();
        let edge = middle - f64::from(s.width) / 2.0;
        assert!((edge - 0.3).abs() < 0.05, "way {way} begins at {edge}");
    }
}

/// The halves of a divided street, side by side with parking at both curbs,
/// their middles `apart` meters apart, on ground that falls away 10% north; and
/// the piece of each between the streets that cross them.
fn divided_street(apart: f64) -> (RoadGraph, [usize; 2]) {
    let half = [
        ("highway", "primary"),
        ("oneway", "yes"),
        ("lanes", "2"),
        ("parking:both", "lane"),
    ];
    let cross = [("highway", "residential")];
    let line = |z: f64, id: i64| [-300.0, -200.0, 200.0, 300.0].map(|x| (id + x as i64, x, z));
    let (south, mut north) = (line(0.0, 1000), line(-apart, 2000));
    north.reverse();
    let mut raw = map(
        &[
            (&half, &south),
            (&half, &north),
            (&cross, &[south[1], north[2]]),
            (&cross, &[south[2], north[1]]),
        ],
        &[],
    );
    let dem = &mut raw.dem;
    for (k, h) in dem.heights.iter_mut().enumerate() {
        *h = (20.0 + 0.1 * (dem.origin.y + (k / dem.cols) as f64 * dem.spacing)) as f32;
    }
    let g = build_graph(&raw);
    let between = [1000, 1001].map(|way| {
        let long = |s: &Segment| s.way_id == way && s.centerline.len() > 20;
        g.segments.iter().position(long).unwrap()
    });
    (g, between)
}

#[test]
fn nobody_parks_on_another_road() {
    let (g, between) = divided_street(9.0);
    for (s, middle) in between.into_iter().zip([0.0, -9.0]) {
        let lanes = (g.segments[s].lanes_fwd.iter()).map(|&l| &g.lanes[l as usize]);
        let at = |kind| {
            let of_kind = lanes.clone().filter(move |l| l.kind == kind);
            let z = of_kind.map(|l| l.path[l.path.len() / 2].z - middle);
            z.collect::<Vec<f64>>()
        };
        // The lanes stay where they were, and so does the parking outside.
        assert!((at(LaneKind::Drive).iter()).all(|z| (z.abs() - 1.65).abs() < 0.01));
        let [parked] = at(LaneKind::Parking)[..] else {
            panic!("parked at {:?}", at(LaneKind::Parking));
        };
        let outside = if middle == 0.0 { 4.5 } else { -4.5 };
        assert!((parked - outside).abs() < 0.01, "{parked}");
    }
}

#[test]
fn streets_whose_pavement_touches_lie_level() {
    let heights = |apart: f64| {
        let (g, between) = divided_street(apart);
        between.map(|s| g.segments[s].centerline[20].y)
    };
    // The ground under one is 0.6 m lower than under the other, or 1.4 m.
    let [a, b] = heights(6.0);
    assert!((a - b).abs() < 0.05, "{a} and {b}");
    let [a, b] = heights(14.0);
    assert!((a - b).abs() > 1.2, "{a} and {b}");
}

/// A ramp that passes under a freeway, loops round and comes to run beside it,
/// on ground that falls away 8% across them, lies level with it there.
#[test]
fn a_ramp_lies_level_with_the_freeway_it_went_under() {
    let freeway = [("highway", "motorway"), ("lanes", "3")];
    let bridge = [freeway[0], freeway[1], ("bridge", "yes")];
    let ramp = [("highway", "motorway_link"), ("lanes", "1")];
    let mut raw = map(
        &[
            (&freeway, &[(1, -300.0, 0.0), (2, -170.0, 0.0)]),
            (&bridge, &[(2, -170.0, 0.0), (3, -130.0, 0.0)]),
            (&freeway, &[(3, -130.0, 0.0), (4, 300.0, 0.0)]),
            (
                &ramp,
                &[(5, -150.0, -200.0), (6, -150.0, 120.0), (7, -90.0, 160.0)],
            ),
            (
                &[ramp[0], ramp[1], ("maxspeed", "25 mph")],
                &[
                    (7, -90.0, 160.0),
                    (8, -40.0, 100.0),
                    (9, 0.0, 6.0),
                    (10, 300.0, 6.0),
                ],
            ),
        ],
        &[],
    );
    let dem = &mut raw.dem;
    for (k, h) in dem.heights.iter_mut().enumerate() {
        *h = (20.0 - 0.08 * (dem.origin.y + (k / dem.cols) as f64 * dem.spacing)) as f32;
    }
    let g = build_graph(&raw);
    let height = |way: i64| {
        let of_way = g.segments.iter().filter(|s| s.way_id == way);
        let mut points = of_way.flat_map(|s| &s.centerline);
        points.find(|p| p.x > 150.0).unwrap().y
    };
    let (a, b) = (height(1002), height(1004));
    assert!((a - b).abs() < 0.06, "{a} and {b}");
}

/// Where a ramp leaves or joins, each lane has a lane straight ahead of it,
/// the ramp's lies against the freeway's outer one, and the lane the ramp
/// adds begins and ends well away from the ramp.
#[test]
fn lanes_run_straight_through_a_joint() {
    let g = build_graph(&interchange());
    let flat = |p: DVec3| DVec2::new(p.x, p.z);
    for x in [-120.0, 120.0] {
        let n = nodes_near(&g, x, -60.0, 5.0)[0];
        let node = &g.nodes[n];
        assert_eq!(node.segments.len(), 3);
        let drive = |l: &&pitstop_map::graph::Lane| l.kind == LaneKind::Drive;
        let into: Vec<_> = (g.lanes.iter().filter(drive))
            .filter(|l| g.segments[l.segment as usize].to as usize == n)
            .collect();
        assert_eq!(into.len(), 5, "at {x}");
        let mut ends: Vec<f64> = Vec::new();
        for lane in into {
            let [a, b] = lane.path[lane.path.len() - 2..] else {
                unreachable!()
            };
            let ahead = (flat(b) - flat(a)).normalize();
            ends.push(b.z);
            assert_eq!(lane.outgoing.len(), 1);
            let to = &g.lanes[g.connections[lane.outgoing[0] as usize].to as usize].path;
            let step = flat(to[0]) - flat(b);
            assert!(step.dot(ahead) > 0.0 && step.perp_dot(ahead).abs() < 0.3);
            let on = (flat(to[1]) - flat(to[0])).normalize();
            assert!(on.dot(ahead) > 0.995, "a lane turns at {x}");
        }
        ends.sort_by(f64::total_cmp);
        assert!(ends.windows(2).all(|w| (w[1] - w[0] - 3.6).abs() < 0.3));
        // Five lanes run between the joint and the taper.
        let wide = node.segments.iter().map(|&s| &g.segments[s as usize]);
        let wide: Vec<_> = wide.filter(|s| s.lanes_fwd.len() == 5).collect();
        assert_eq!(wide.len(), 1);
        let long = g.lanes[wide[0].lanes_fwd[0] as usize].length;
        assert!(long > 30.0, "{long} m at {x}");
    }
}

/// The room left and right of the drive lanes of the segments of way `id`.
fn beside(g: &RoadGraph, id: i64) -> [f64; 2] {
    let s = g.segments.iter().find(|s| s.way_id == id).unwrap();
    let c = &s.centerline;
    let (a, b) = (c[c.len() / 2 - 1], c[c.len() / 2]);
    let right = DVec2::new(a.z - b.z, b.x - a.x).normalize();
    let half = f64::from(s.width) / 2.0;
    let edges = s.lanes_fwd.iter().flat_map(|&l| {
        let lane = &g.lanes[l as usize];
        let p = lane.path[lane.path.len() / 2];
        let x = DVec2::new(p.x - b.x, p.z - b.z).dot(right);
        [-1.0, 1.0].map(|k| x + k * f64::from(lane.width) / 2.0)
    });
    let (lo, hi) = edges.fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
    [lo + half, half - hi]
}

#[test]
fn shoulders_are_full_where_they_fit_and_narrow_where_not() {
    // Carriageways of three lanes 14.8 m apart leave 4 m between their
    // lanes; a wall stands 2 m from the outer lane of the southern one,
    // eastbound, and a ramp runs alone.
    let freeway = [("highway", "motorway"), ("lanes", "3")];
    let mut raw = map(
        &[
            (
                &freeway,
                &[(1, 300.0, -7.4), (11, 0.0, -7.4), (2, -300.0, -7.4)],
            ),
            (
                &freeway,
                &[(3, -300.0, 7.4), (13, 0.0, 7.4), (4, 300.0, 7.4)],
            ),
            (
                &[("highway", "motorway_link"), ("lanes", "1")],
                &[(5, -300.0, 150.0), (15, 0.0, 150.0), (6, 300.0, 150.0)],
            ),
            (
                &[
                    ("highway", "motorway_link"),
                    ("lanes", "1"),
                    ("shoulder", "no"),
                ],
                &[(7, -300.0, -150.0), (17, 0.0, -150.0), (8, 300.0, -150.0)],
            ),
        ],
        &[],
    );
    raw.buildings.push(crate::sources::Building {
        id: 1,
        rings: vec![[(0.0, 14.8), (9.0, 14.8), (9.0, 30.0), (0.0, 30.0)]
            .map(DVec2::from)
            .to_vec()],
        base: None,
        roof: None,
        height: None,
    });
    let g = build_graph(&raw);
    for (way, want) in [
        (1000, [1.7, 3.0]),
        (1001, [1.7, 1.0]),
        (1002, [1.2, 2.4]),
        (1003, [0.0, 0.0]),
    ] {
        let got = beside(&g, way);
        let off = (got[0] - want[0]).abs().max((got[1] - want[1]).abs());
        assert!(off < 0.05, "way {way}: {got:?}, not {want:?}");
    }
}

/// The real downtown sources from the cache in `PITSTOP_CACHE`.
fn real() -> Raw {
    let cache = std::env::var("PITSTOP_CACHE")
        .unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data/cache").into());
    let args = [
        "--area",
        "downtown",
        "--out",
        "unused",
        "--offline",
        "--cache",
        &cache,
    ]
    .map(String::from);
    crate::load(&crate::Args::parse(args.into_iter()).unwrap()).unwrap()
}

/// On the whole real graph no conflicting movements are green together and
/// every phase's yellow, all red and green are long enough. Needs the cache.
#[test]
#[ignore]
fn real_signals_are_safe() {
    let g = build_graph(&real());
    assert!(g.signals.len() > 100);
    assert_eq!(check::signal_conflicts(&g), vec![]);
    assert_eq!(check::unsafe_timing(&g), vec![]);
}

/// Builds the real downtown graph from the cache and reports on it. Set
/// `PITSTOP_CACHE` to the cache folder, `PITSTOP_SVG` to a folder for
/// pictures of `PITSTOP_WINDOWS` ("name:x,z,size;..."), and `PITSTOP_WRITE`
/// to a pack folder to write the graph into. Set `PITSTOP_READ` to a pack
/// folder to report on its graph instead, as one baked before.
#[test]
#[ignore]
fn real_downtown() {
    let raw = real();
    let start = std::time::Instant::now();
    let g = match std::env::var("PITSTOP_READ") {
        Ok(dir) => (*Pack::open(dir).unwrap().graph()).clone(),
        Err(_) => build_graph(&raw),
    };
    let took = start.elapsed();
    report(&raw, &g, took);
    if let (Ok(dir), Ok(windows)) = (
        std::env::var("PITSTOP_SVG"),
        std::env::var("PITSTOP_WINDOWS"),
    ) {
        for w in windows.split(';').filter(|w| !w.is_empty()) {
            let (name, nums) = w.split_once(':').unwrap();
            let v: Vec<f64> = nums.split(',').map(|n| n.parse().unwrap()).collect();
            let trees: Vec<DVec2> = raw.trees.iter().map(|t| t.pos).collect();
            let svg = super::svg::render(&g, &trees, DVec2::new(v[0], v[1]), v[2]);
            std::fs::write(format!("{dir}/{name}.svg"), svg).unwrap();
        }
    }
    if let Ok(dir) = std::env::var("PITSTOP_WRITE") {
        pitstop_map::pack::write_graph(std::path::Path::new(&dir), &g).unwrap();
    }
}

fn report(raw: &Raw, g: &RoadGraph, took: std::time::Duration) {
    let (hit, total) = lane_match(raw);
    let conflicts = check::signal_conflicts(g);
    println!("bake time: {took:.2?}");
    println!(
        "nodes {}, segments {}, lanes {} ({} drive), connections {}, signals {}",
        g.nodes.len(),
        g.segments.len(),
        g.lanes.len(),
        g.lanes.iter().filter(|l| l.kind == LaneKind::Drive).count(),
        g.connections.len(),
        g.signals.len()
    );
    let count = |c: fn(&Control) -> bool| g.nodes.iter().filter(|n| c(&n.control)).count();
    println!(
        "controls: closures {}, stops {}, all-way {}",
        count(|c| *c == Control::Closure),
        count(|c| *c == Control::Stop),
        count(|c| *c == Control::AllWayStop)
    );
    println!(
        "reachable from the origin: {:.1}% ({:.1}% counting one-way roads in from the map edge)",
        100.0 * check::reachable_share(g),
        100.0 * check::reachable_share_all(g)
    );
    println!(
        "lane counts from width matching tags: {hit} of {total} ({:.1}%)",
        100.0 * hit as f64 / total.max(1) as f64
    );
    println!(
        "drive lanes with no way on, not at a closure: {}",
        check::stuck_lanes(g)
    );
    println!(
        "back lanes on one-way roads: {}",
        check::oneway_back_lanes(g)
    );
    println!("conflicting pairs green together: {}", conflicts.len());
    println!(
        "signal phases with too short a yellow, all red or green: {}",
        check::unsafe_timing(g).len()
    );
    let [full, part, none] = check::stop_lines(g, CROSSWALK + STOP_GAP);
    println!("lanes at signals and stop signs: {full} end at a stop line short of the crosswalk, {part} closer, {none} at the intersection");
    println!(
        "connections with a stop: {}",
        g.connections.iter().filter(|c| c.stop).count()
    );
    println!(
        "drive lanes under 3 m: {} (under 1 m: {})",
        check::short_drive_lanes(g, 3.0),
        check::short_drive_lanes(g, 1.0)
    );
    println!(
        "node pairs under 12 m apart joined by a lane: {}",
        check::close_joined_nodes(g, 12.0)
    );
    println!(
        "node pairs with crossing connections: {}",
        check::crossing_node_pairs(g)
    );
    let sample = |v: &[u32]| {
        v.iter()
            .take(4)
            .map(|&c| format!("{c}@{}", g.connections[c as usize].node))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let hooks = check::hooks(g);
    println!(
        "connections that hook back: {} ({})",
        hooks.len(),
        sample(&hooks)
    );
    let bent = check::bent_straights(g, 45.0);
    println!(
        "straight connections turning over 45 degrees: {} ({})",
        bent.len(),
        sample(&bent)
    );
    let jumps = check::lane_jumps(g);
    println!(
        "straight connections jumping sideways: {} ({})",
        jumps.len(),
        sample(&jumps)
    );
    let cramped = check::cramped_stops(g, 5.0);
    println!(
        "stop connections on lanes under 5 m: {} ({})",
        cramped.len(),
        sample(&cramped)
    );
    let trees: Vec<DVec2> = raw.trees.iter().map(|t| t.pos).collect();
    let (drive, parking) = check::inside_lanes(g, &trees, |_| true);
    let first = check::inside_lanes(g, &trees, |s| {
        lanes::normalize(&s.name).ends_with(" 1st st")
    });
    println!(
        "city trees inside drive lanes: {}, inside parking lanes: {}; on 1st Street {} and {}",
        drive.len(),
        parking.len(),
        first.0.len(),
        first.1.len()
    );
    let (steep, steepest) = check::steep_bridges(g, 0.10);
    println!(
        "bridge pieces steeper than 10%: {steep} (steeper than 15%: {}, steepest {:.0}%)",
        check::steep_bridges(g, 0.15).0,
        100.0 * steepest
    );
    let ys = g.lanes.iter().flat_map(|l| l.path.iter().map(|p| p.y));
    let (lo, hi) = ys.fold((f64::MAX, f64::MIN), |(lo, hi), y| (lo.min(y), hi.max(y)));
    let grade = g
        .lanes
        .iter()
        .flat_map(|l| l.path.windows(2))
        .filter(|w| DVec2::new(w[1].x - w[0].x, w[1].z - w[0].z).length() > 2.0)
        .map(|w| (w[1].y - w[0].y).abs() / DVec2::new(w[1].x - w[0].x, w[1].z - w[0].z).length())
        .fold(0.0, f64::max);
    println!(
        "road heights {lo:.1} m to {hi:.1} m, steepest grade {:.1}%",
        grade * 100.0
    );
}
