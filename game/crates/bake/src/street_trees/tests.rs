//! A small bare town, planted.

use std::sync::Arc;

use glam::{DVec2, DVec3};
use pitstop_core::geo::to_latlon;
use pitstop_core::ground::{Ground, Surface};
use pitstop_map::fixtures::shaped_city;
use pitstop_map::graph::{Connection, Control};
use pitstop_map::ground::MapGround;
use pitstop_map::tile::{inside, Area, AreaKind, Building, BuildingKind, HeightGrid};

use super::cover::parse_classes;
use super::rule::{NOSES, ROWS};
use super::site::{SIGNAL_CLEAR, SPACE, WELL};
use super::*;

fn square(x: f64, z: f64, side: f64) -> Vec<DVec2> {
    [(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)]
        .map(|(dx, dz)| DVec2::new(x + dx, z + dz))
        .to_vec()
}

/// Four tiles 7 m up round the origin, where `shaped_city(6)` stands,
/// with houses along its blocks but for a car park south-east of the
/// origin and a playing field south-west of it, and a tree of the city's
/// far to the north-west.
fn town() -> Vec<Tile> {
    let mut tiles: Vec<Tile> = [(-1, -1), (0, -1), (-1, 0), (0, 0)]
        .map(|(tx, tz)| Tile {
            tx,
            tz,
            terrain: HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![7.0; 4],
            },
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        })
        .into();
    let mut put = |p: DVec2, add: &dyn Fn(&mut Tile)| {
        let at = tile_of(p.x, p.y);
        add(tiles.iter_mut().find(|t| (t.tx, t.tz) == at).unwrap());
    };
    for (i, j) in (-3..3).flat_map(|i| (-3..3).map(move |j| (i, j))) {
        let (x, z) = (f64::from(i) * 120.0, f64::from(j) * 120.0);
        let area = |kind, outline| Area {
            kind,
            outline,
            name: None,
        };
        let corner = DVec2::new(x + 30.0, z + 30.0);
        match (i, j) {
            (0, 0) => put(corner, &|t| {
                t.areas
                    .push(area(AreaKind::Parking, square(20.0, 20.0, 80.0)))
            }),
            (-1, 0) => put(corner, &|t| {
                t.areas
                    .push(area(AreaKind::Pitch, square(-90.0, 30.0, 60.0)))
            }),
            _ => {
                for (dx, dz) in [18.0, 42.0, 66.0, 90.0]
                    .into_iter()
                    .flat_map(|dx| [18.0, 90.0].map(|dz| (dx, dz)))
                {
                    put(corner, &|t| {
                        t.buildings.push(Building {
                            footprint: square(x + dx, z + dz, 12.0),
                            base_y: 7.0,
                            height: 5.0,
                            kind: BuildingKind::Unknown,
                            name: None,
                        })
                    });
                }
            }
        }
    }
    put(LISTED, &|t| {
        t.trees.push(Tree {
            pos: DVec3::new(LISTED.x, 7.0, LISTED.y),
            height: 8.0,
            crown: 5.0,
            kind: Broadleaf,
        })
    });
    tiles
}

/// `shaped_city(6)` with two signals only, 120 m either side of the
/// origin: with more its walks would be paved to the curb, as downtown.
fn city() -> RoadGraph {
    let mut graph = shaped_city(6);
    for node in &mut graph.nodes {
        let kept = node.pos.z == 0.0 && node.pos.x.abs() == 120.0;
        if matches!(node.control, Control::Signal(_)) && !kept {
            node.control = Control::AllWayStop;
        }
    }
    graph.file()
}

const LISTED: DVec2 = DVec2::new(-300.0, -300.0);

/// Land of houses all over, but for what `mapped` has.
fn wild(mapped: Vec<(Vec<DVec2>, Tags)>) -> Wild {
    let (north, west) = to_latlon(DVec2::splat(-600.0));
    let (cols, classes) = (60, vec![22; 60 * 60]);
    let cover = Cover {
        north,
        west,
        cols,
        classes,
    };
    Wild {
        mapped,
        survey: Survey::default(),
        cover,
        missing: std::env::temp_dir().join("pitstop-tree-squares.txt"),
    }
}

#[test]
fn a_bare_town_is_planted_clear_of_all_there_is() {
    let graph = city();
    let roads = Roadway::new(&graph);
    let bare = town();
    let tiles = plant(&bare, &graph, &roads, &wild(Vec::new())).unwrap();
    let again = plant(&bare, &graph, &roads, &wild(Vec::new())).unwrap();
    assert_eq!(tiles, again, "the same place gets the same trees");
    let within = |(at, trees): (&(i32, i32), &Vec<Tree>)| {
        let mut places = trees.iter().map(|t| tile_of(t.pos.x, t.pos.z));
        places.all(|t| t == *at)
    };
    assert!(tiles.len() == 4 && tiles.iter().all(within));

    let mut ground = MapGround::new(Arc::new(graph.clone()));
    bare.iter().for_each(|t| ground.add_tile(t));
    let trees: Vec<&Tree> = tiles.values().flatten().collect();
    let new: Vec<DVec2> = trees.iter().map(|t| flat(t.pos)).collect();
    let areas: Vec<&Area> = bare.iter().flat_map(|t| &t.areas).collect();
    for (k, &p) in new.iter().enumerate() {
        let on = ground.contact(p.x, p.y, 7.0).unwrap().surface;
        assert_eq!(on, Surface::Grass, "{p}");
        for b in bare.iter().flat_map(|t| &t.buildings) {
            assert!(!inside(std::slice::from_ref(&b.footprint), p), "{p}");
        }
        assert!(new[..k].iter().all(|q| q.distance(p) >= SPACE), "{p}");
        assert!(
            p.distance(LISTED) > REACH,
            "{p} where the city lists its own"
        );
        let field = |a: &&&Area| a.kind == AreaKind::Pitch;
        let field = areas.iter().find(field).unwrap();
        assert!(!inside(std::slice::from_ref(&field.outline), p), "{p}");
    }
    assert!(trees.iter().all(|t| (t.pos.y - 7.0).abs() < 1e-6));

    // As thick by the streets as San José's 5 in 100 m, less the sides
    // it leaves bare.
    let by = |p: &&DVec2| {
        let near = |x: f64| (x - (x / 120.0).round() * 120.0).abs();
        near(p.x).min(near(p.y)) < 8.0
    };
    let sides = graph.segments.len() as f64 * 2.0 * 104.0;
    let thick = new.iter().filter(by).count() as f64 / sides * 100.0;
    assert!(
        (2.8..6.0).contains(&thick),
        "{thick} trees in 100 m of curb"
    );
    let lot = square(20.0, 20.0, 80.0);
    let lot: Vec<_> = (new.iter())
        .filter(|p| inside(std::slice::from_ref(&lot), **p))
        .collect();
    assert!(lot.len() > 6, "{} in the car park", lot.len());
    for p in lot {
        // Between cars nose to nose, whichever side its rows go by.
        let noses = |x: f64| ((x - 20.0 - NOSES) / ROWS).fract().abs() % 1.0;
        let off = [p.x, p.y, 120.0 - p.x, 120.0 - p.y].map(noses);
        assert!(off.iter().any(|&f| !(1e-6..1.0 - 1e-6).contains(&f)), "{p}");
    }
}

#[test]
fn a_driver_sees_the_signal_past_the_trees() {
    let graph = city();
    let roads = Roadway::new(&graph);
    let trees = all(&town(), &graph, &roads, &wild(Vec::new())).0;
    for lane in &graph.lanes {
        let segment = &graph.segments[lane.segment as usize];
        let to = if lane.forward {
            segment.to
        } else {
            segment.from
        };
        if !matches!(graph.nodes[to as usize].control, Control::Signal(_)) {
            continue;
        }
        let (a, b) = (flat(lane.path[0]), flat(lane.path[1]));
        let d = (b - a).normalize();
        for p in trees.iter().map(|t| flat(t.pos)) {
            let (left, off) = ((b - p).dot(d), (p - b).dot(d.perp()));
            let hides = (0.0..SIGNAL_CLEAR - 0.1).contains(&left) && (0.0..5.0).contains(&off);
            assert!(!hides, "{p} stands {left:.0} m before a signal");
        }
    }
}

#[test]
fn surveyed_trees_stand_where_they_are_or_just_off_the_road() {
    let graph = city();
    let roads = Roadway::new(&graph);
    // The street from the origin east, its south curb at 3.3 m, then its
    // strip to 4.5 m and its walk to 6 m.
    let survey = Survey {
        squares: (0..6).flat_map(|x| (0..3).map(move |z| (x, z))).collect(),
        trees: vec![
            (60.0, 3.9, 12.0, 8.0, Broadleaf),   // in the strip
            (45.0, 1.5, 11.0, 7.5, Broadleaf),   // over the lane beside it
            (75.0, 5.2, 10.0, 6.0, Broadleaf),   // over the walk
            (100.0, 3.9, 9.0, 5.5, Broadleaf),   // hides the signal at 120
            (139.0, 24.0, 9.0, 5.0, Broadleaf),  // in the wall of a house
            (180.0, 50.0, 14.0, 4.5, Palm),      // in the open
            (186.0, 50.0, 13.0, 4.0, Broadleaf), // beside that one
            (200.0, 50.0, 4.0, 3.0, Broadleaf),  // a bush out of sight
        ],
    };
    let mut wild = wild(Vec::new());
    wild.survey = survey;
    let (trees, missing) = all(&town(), &graph, &roads, &wild);
    let read = &wild.survey.squares;
    assert!(!missing.is_empty() && missing.iter().all(|m| !read.contains(m)));
    let mut here: Vec<(f32, DVec2)> = (trees.iter())
        .filter(|t| read.contains(&cell(flat(t.pos), REACH)))
        .map(|t| (t.crown, (flat(t.pos) * 100.0).round() / 100.0))
        .collect();
    here.sort_by(|a, b| b.0.total_cmp(&a.0));
    let p = DVec2::new;
    let there = [
        (8.0, p(60.0, 3.9)),
        (7.5, p(45.0, 3.9)),
        (6.0, p(75.0, 3.9)),
        (5.5, p(100.0, 6.9)),
        (5.0, p(137.0, 24.0)),
        (4.5, p(180.0, 50.0)),
    ];
    assert_eq!(here, there);
}

#[test]
fn no_tree_stands_in_the_way_of_a_turn() {
    // Junctions whose outlines do not reach round the turns through them.
    let mut graph = city();
    graph.nodes.iter_mut().for_each(|n| n.outline.clear());
    let graph = graph.file();
    let roads = Roadway::new(&graph);
    let way = |c: &Connection| c.path.iter().map(|&p| flat(p)).collect::<Vec<_>>();
    let mut wild = wild(Vec::new());
    wild.survey.trees = (graph.connections.iter())
        .map(|c| (way(c)[2].x, way(c)[2].y, 9.0, 6.0, Broadleaf))
        .collect();
    let mut planted = 0;
    for tree in all(&town(), &graph, &roads, &wild).0 {
        let p = flat(tree.pos);
        planted += usize::from(p.length() < 400.0);
        for line in graph.connections.iter().map(way) {
            let off = every(&line, 0.1)
                .iter()
                .map(|q| q.distance(p))
                .fold(9.0, f64::min);
            assert!(off > 1.2, "{p} stands {off:.2} m from the middle of a turn");
        }
    }
    assert!(planted > 100, "{planted}");
}

#[test]
fn a_tree_under_a_bridge_blocks_no_lane() {
    let ways = Ways::new(&city());
    // The street from the origin east: its south lane is 3.3 m wide.
    let at = |y: f64, z: f64| ways.blocked(DVec3::new(60.0, y, z));
    assert!(at(0.0, 0.5) && at(1.0, 3.2));
    assert!(!at(0.0, 3.4) && !at(-6.0, 0.5));
}

#[test]
fn a_tree_before_shops_stands_in_a_well_by_the_curb() {
    // Downtown's walks, paved from the curb at 3.3 m to the shops at 6.3 m.
    let graph = shaped_city(6).file();
    let roads = Roadway::new(&graph);
    let mut tiles = town();
    let shops = Building {
        footprint: vec![
            DVec2::new(40.0, 6.4),
            DVec2::new(80.0, 6.4),
            DVec2::new(80.0, 16.0),
            DVec2::new(40.0, 16.0),
        ],
        base_y: 7.0,
        height: 5.0,
        kind: BuildingKind::Retail,
        name: None,
    };
    tiles.iter_mut().for_each(|t| {
        if (t.tx, t.tz) == (0, 0) {
            t.buildings.push(shops.clone());
        }
    });
    let mut wild = wild(Vec::new());
    wild.survey.trees = vec![(60.0, 5.0, 9.0, 6.0, Broadleaf)];
    let (trees, _) = all(&tiles, &graph, &roads, &wild);
    let at = trees.iter().map(|t| flat(t.pos));
    let near = at.min_by(|a, b| {
        let off = |p: &DVec2| p.distance(DVec2::new(60.0, 5.0));
        off(a).total_cmp(&off(b))
    });
    assert!(near.unwrap().distance(DVec2::new(60.0, 3.3 + WELL)) < 1e-6);
}

#[test]
fn mapped_trees_come_first_and_keep_their_kind() {
    let graph = city();
    let roads = Roadway::new(&graph);
    let json = br#"{"elements": [
        {"type": "node", "id": 1, "lat": 37.3352, "lon": -121.8893,
         "tags": {"natural": "tree", "genus": "Washingtonia"}},
        {"type": "way", "id": 2, "nodes": [3, 4], "tags": {"leaf_type": "needleleaved"},
         "geometry": [{"lat": 37.3345, "lon": -121.8893}, {"lat": 37.3345, "lon": -121.8889}]}
    ]}"#;
    let mapped = parse_trees(json).unwrap();
    let ends = mapped[1].0.clone();
    let there = (
        mapped[0].0[0],
        (ends[0].distance(ends[1]) / ROW) as usize + 1,
    );
    let trees = all(&town(), &graph, &roads, &wild(mapped)).0;
    // The known palms are all far off.
    let trees: Vec<&Tree> = trees.iter().filter(|t| t.pos.length() < 1e3).collect();
    assert_eq!((flat(trees[0].pos), trees[0].kind), (there.0, Palm));
    let row = &trees[1..=there.1];
    assert!(row.iter().all(|t| t.kind == Conifer), "{row:?}");
    assert!(there.1 >= 4 && trees.len() > 100);

    let remark = br#"{"elements": [], "remark": "runtime error: Query timed out"}"#;
    assert!(parse_trees(remark).unwrap_err().contains("timed out"));
}

#[test]
fn reads_the_classes_of_a_picture_with_a_color_table() {
    let classes = [11, 21, 22, 42, 52, 95];
    // As the server sends it: big-endian, its numbers meant as colors.
    let start = 8 + 2 + 9 * 12 + 4;
    let tags: [(u16, u16); 9] = [
        (256, 3),
        (257, 2),
        (258, 8),
        (259, 1),
        (262, 3),
        (273, start),
        (277, 1),
        (278, 2),
        (279, 6),
    ];
    let mut bytes = b"MM\0\x2a\0\0\0\x08\0\x09".to_vec();
    for (tag, value) in tags {
        bytes.extend(tag.to_be_bytes());
        bytes.extend([0, 3, 0, 0, 0, 1]);
        bytes.extend(value.to_be_bytes());
        bytes.extend([0, 0]);
    }
    bytes.extend([0; 4]);
    bytes.extend(classes);
    assert_eq!(parse_classes(&bytes, 3, 2).unwrap(), classes);
    let turned = parse_classes(&bytes, 2, 3).unwrap_err();
    assert!(turned.contains("expected"), "{turned}");
}
