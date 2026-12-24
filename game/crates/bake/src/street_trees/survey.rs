//! The real trees: what the lidar shows, and palms known one by one.

use std::collections::HashSet;

use glam::DVec2;
use pitstop_map::tile::TreeKind;
use serde::Deserialize;

use super::site::{beside, Site, APART, CLOSE, TALL};

/// What `lidar_trees.py` found: the squares of `REACH` m it read, and each
/// tree's x and z, height, crown and kind.
#[derive(Default, Deserialize)]
pub(super) struct Survey {
    pub(super) squares: HashSet<(i32, i32)>,
    pub(super) trees: Vec<(f64, f64, f64, f64, TreeKind)>,
}

/// The trees the lidar shows, the widest first, `CLOSE` by the streets and
/// `APART` behind them, where one sees a wall of leaves over the roofs.
pub(super) fn stand(site: &mut Site, survey: &Survey) {
    let mut trees: Vec<_> = survey.trees.iter().collect();
    trees.sort_by(|a, b| b.3.total_cmp(&a.3).then(b.2.total_cmp(&a.2)));
    for &(x, z, height, crown, kind) in trees {
        let p = DVec2::new(x, z);
        let space = if !beside(&site.rows, p).is_empty() {
            CLOSE
        } else if height >= TALL {
            APART
        } else {
            continue;
        };
        if let Some(q) = site.settle(p, space) {
            site.stand(q, height, crown, kind);
        }
    }
    // Where it read the ground and shows none, there is none.
    site.listed.extend(&survey.squares);
}
