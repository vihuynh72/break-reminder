//! A small bare town, planted.

use glam::{DVec2, DVec3};
use pitstop_map::fixtures::shaped_city;
use pitstop_map::graph::Control;
use pitstop_map::tile::{Area, AreaKind, Building, BuildingKind, HeightGrid};

use super::site::WELL;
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

/// Land nothing is known of, but for what `mapped` has.
fn wild(mapped: Vec<(Vec<DVec2>, Tags)>) -> Wild {
    Wild {
        mapped,
        survey: Survey::default(),
        missing: std::env::temp_dir().join("pitstop-tree-squares.txt"),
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
    assert!(there.1 >= 4 && trees.len() == there.1 + 1);

    let remark = br#"{"elements": [], "remark": "runtime error: Query timed out"}"#;
    assert!(parse_trees(remark).unwrap_err().contains("timed out"));
}
