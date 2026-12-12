//! Duncan Hall, the science building of San José State University south
//! of Paseo de San Carlos: a white nine-storey slab and a six-storey wing
//! side by side, joined by a nine-storey tower and a low block, every face
//! a close grid of white precast fins and floor bands over dark glass.
//!
//! Sources: the outline and the heights of its parts are OpenStreetMap's
//! (way 25774763 and parts 962992410, 34.2 m and nine floors; 962992412,
//! 8.4 m; 962992416, 26.4 m and six floors; © OpenStreetMap contributors,
//! ODbL); the north slab, which has no part of its own, is taken at the
//! tower's nine floors. The grid and the color are by eye from photographs
//! of the Interdisciplinary Science Building that show Duncan Hall behind
//! it, for shape and color only.

use super::kit::{bearing, rect, stations, Finish, Kit};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const DUNCAN_HALL: Landmark = Landmark {
    name: "Duncan Hall",
    // In the tower between the wings.
    at: (37.332554, -121.882048),
    // With a small outline between it and the science building that the
    // map has from before the lawn there.
    replaces: &[
        Replace::Containing(37.332554, -121.882048),
        Replace::Containing(37.333056, -121.882204),
    ],
    bounds: [[-68.0, -1.5, -52.0], [45.0, 35.0, 58.0]],
    build,
};

/// The white precast of the fins and floor bands.
const WHITE: Finish = Finish::Paint(0xE6E6E0, 0.75, 0.0);
/// The dark glass between them.
const GLASS: Finish = Finish::Paint(0x2E3740, 0.1, 0.5);
const ROOF: Finish = Finish::Deck(0);

/// The ground floor's top.
const GROUND: f64 = 4.6;

fn build(kit: &mut Kit) {
    // The north slab and the tower, nine floors to 34.2 m; the south wing,
    // six floors to 26.4 m; the low block between them.
    block(kit, &NORTH, 8, 34.2);
    block(kit, &TOWER, 8, 34.2);
    block(kit, &SOUTH, 5, 26.4);
    kit.body.extrude(&LINK, 0.0, 8.4, GLASS, ROOF);
    kit.body.extrude(&LINK, 8.0, 8.4, WHITE, ROOF);
    for outline in [&NORTH[..], &TOWER, &SOUTH, &LINK] {
        kit.solid(outline);
    }
}

/// A block over `outline` to `top` m: dark glass with `floors` floors over
/// the ground floor, a white band at each floor and the parapet, and
/// white fins every 1.5 m round it.
fn block(kit: &mut Kit, outline: &[[f64; 2]; 4], floors: u32, top: f64) {
    let b = &mut kit.body;
    b.extrude(outline, 0.0, top, GLASS, ROOF);
    let floor = (top - 1.0 - GROUND) / f64::from(floors);
    let ring = super::kit::inset(outline, -0.3);
    for k in 0..=floors {
        let y = GROUND + floor * f64::from(k);
        let band = if k == floors { top - y } else { 0.6 };
        b.extrude(&ring, y, y + band, WHITE, ROOF);
    }
    let middle = outline.iter().map(|&p| DVec2::from(p)).sum::<DVec2>() / 4.0;
    for k in 0..4 {
        let (a, c) = (DVec2::from(outline[k]), DVec2::from(outline[(k + 1) % 4]));
        let mut out = (c - a).normalize().perp();
        if out.dot((a + c) / 2.0 - middle) < 0.0 {
            out = -out;
        }
        let facing = bearing([0.0, 0.0], out.to_array());
        for p in stations(&[a.to_array(), c.to_array()], 1.5)
            .into_iter()
            .skip(1)
        {
            let q = (DVec2::from(p) + out * 0.25).to_array();
            kit.fine.extrude(
                &rect(q, [0.5, 0.45], facing),
                GROUND,
                top - 1.0,
                WHITE,
                WHITE,
            );
        }
    }
}

// Outlines in meters from the landmark's point, from way 25774763 and its
// parts.

/// The north slab.
const NORTH: [[f64; 2]; 4] = [[-66.6, -7.4], [5.7, -50.9], [18.6, -29.3], [-53.8, 14.1]];
/// Part 962992410, the tower between the wings.
const TOWER: [[f64; 2]; 4] = [[-0.7, 12.0], [9.0, 6.4], [-3.9, -15.9], [-13.6, -10.2]];
/// Part 962992412, the low block east of the tower.
const LINK: [[f64; 2]; 4] = [[13.0, -25.9], [26.1, -3.9], [10.2, 5.7], [-2.9, -16.2]];
/// The south wing, part 962992416 less its light wells.
const SOUTH: [[f64; 2]; 4] = [[-40.6, 36.1], [31.6, -7.1], [43.6, 13.1], [-28.5, 56.4]];
