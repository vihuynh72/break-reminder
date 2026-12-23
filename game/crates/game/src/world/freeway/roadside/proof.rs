//! The edges of a small freeway and the land beside it.

use super::*;
use crate::world::freeway::rail::tests::bridges;
use pitstop_map::tile::{Building, HeightGrid};

/// Level ground north of z = 0, with homes in a row to the west along some of
/// it.
fn tile(tx: i32) -> Tile {
    let home = |k: i32| {
        let (x, z) = (-40.0, -300.0 + 15.0 * f64::from(k));
        Building {
            footprint: [(0.0, 0.0), (9.0, 0.0), (9.0, 10.0), (0.0, 10.0)]
                .map(|(a, b)| DVec2::new(x + a, z + b))
                .to_vec(),
            base_y: 0.0,
            height: 6.0,
            kind: BuildingKind::House,
            name: None,
        }
    };
    Tile {
        tx,
        tz: -1,
        terrain: HeightGrid {
            n: 129,
            cell: 4.0,
            heights: vec![0.0; 129 * 129],
        },
        buildings: (0..12).filter(|_| tx < 0).map(home).collect(),
        trees: Vec::new(),
        lights: Vec::new(),
        areas: Vec::new(),
        rails: Vec::new(),
    }
}

#[test]
fn the_edges_run_on_over_the_joints_and_close_on_the_bridges() {
    let graph = bridges(14.0);
    let edges = Edges::new(&graph);
    let runs = edges.runs(&graph, DVec2::splat(-600.0), DVec2::splat(600.0));
    // The two edges of each side, 7 m and 17 m from the middle, 380 m long.
    assert_eq!(runs.len(), 4);
    for run in &runs {
        assert_eq!(run.len(), 76);
        let step = |w: &[Place]| w[0].at.distance(w[1].at);
        assert!(run.windows(2).all(|w| (step(w) - 5.0).abs() < 1e-6));
        for place in run {
            let (x, out) = (place.at.x, place.out.x);
            let far = if place.inner { 7.0 } else { 17.0 };
            assert!((x.abs() - far).abs() < 1e-6 && (x * out > 0.0) != place.inner);
            // The joints before and after a bridge are 10 m long.
            let bridge = (-280.5..-199.5).contains(&place.at.z);
            assert!(place.open || bridge, "closed at {}", place.at);
            assert!(!place.open || !(-270.0..-210.0).contains(&place.at.z));
        }
    }
}

#[test]
fn the_land_tells_what_comes_first_past_an_edge() {
    let graph = bridges(14.0);
    let edges = Edges::new(&graph);
    let land = Land::new(&graph, &tile(-1));
    let runs = edges.runs(&graph, DVec2::new(-20.0, -200.0), DVec2::new(0.0, -150.0));
    for place in runs.iter().flatten() {
        let past = land.past(place);
        if place.inner {
            // The other side, across the 14 m between.
            assert!(matches!(past.road, Some((What::Fast, x, _)) if (x - 14.0).abs() < 0.5));
        } else {
            assert!(past.road.is_none());
            // Homes 14 m off, with 5 m between them.
            let home = (past.free - 14.0).abs() < 0.5;
            assert!(home || past.free == FAR, "{} m", past.free);
        }
    }
    assert_eq!(runs.len(), 2);
}
