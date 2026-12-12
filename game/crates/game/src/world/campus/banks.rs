//! Banks where the ground falls to a service drive running down to a
//! loading dock, or to a walk at the foot of a building with a semi-
//! basement: a concrete retaining wall along the low ground, a planted
//! slope up behind it and a low concrete wall along its top, the whole of
//! it solid, so the drop reads as built and a car stays on the level it is
//! on. The terrain is surveyed every 4 m, too coarse to hold a drop of two
//! or three meters as a step, so the bank stands over the slope the survey
//! makes of it rather than the ground being cut.

use super::{point, Lot, Paving};
use crate::world::landmarks::kit::Finish;
use bevy::math::DVec2;

/// The steps' and low walls' concrete.
const CONCRETE: Finish = Finish::Paint(0xa9a69f, 0.9, 0.0);
/// The retaining wall's and the top wall's thickness, and how high each
/// stands over the ground behind it, m: a seat's height.
const WALL: f64 = 0.3;
const CURB: f64 = 0.25;
const OVER: f64 = 0.45;
/// Over the paving, the paths and the landings laid on the grounds.
const LIFT: f64 = 0.09;

/// Each bank, as pairs of a point on its toe, along the low ground, and
/// the point across from it on its top, along the high, world m, read off
/// the survey's terrain where the ground beside a mapped drive or walk
/// drops half a meter or more: its top 1.3 m off a walk above it, or its
/// toe 0.3 m inside the edge of a drive below it, so their car's ways stay
/// clear, its other edge where the ground levels out, and 3 m or more from
/// a wall drawn or run on to it. `banks.py` in the lane's tools finds them.
#[rustfmt::skip]
pub(super) const BANKS: &[&[([f32; 2], [f32; 2])]] = &[
    // North of the drive down past the recreation center (way 749674493),
    // under the pavers walk along its wall (way 731942621).
    // On round the forecourt at its foot, under the walk above it (way
    // 731942620), run on to Joe West Hall where there is no room to pass;
    // and down from the path along the hall's north-east side (way
    // 25774798) to the walk at the foot of its semi-basement.
    &[([986.4, 73.2], [984.6, 70.4]), ([988.8, 71.5], [987.2, 68.9]), ([991.7, 70.4], [989.8, 67.3]), ([994.3, 69.0], [992.4, 65.8]), ([996.9, 67.5], [994.9, 64.2]), ([999.5, 66.1], [997.5, 62.7]), ([1002.2, 64.6], [1000.1, 61.1]), ([1004.8, 63.1], [1002.6, 59.6]), ([1007.4, 61.7], [1005.2, 58.0]), ([1008.3, 61.2], [1006.1, 57.5]), ([1009.2, 60.7], [1006.9, 57.0]), ([1011.8, 59.2], [1009.4, 55.4]), ([1014.4, 57.8], [1012.0, 53.9]), ([1016.8, 55.9], [1014.5, 52.3]), ([1019.9, 55.2], [1017.1, 50.7]), ([1022.8, 54.2], [1019.6, 49.1]), ([1024.6, 51.4], [1022.2, 47.5]), ([1025.7, 47.5], [1024.7, 46.0]), ([1028.9, 47.0], [1027.3, 44.4]), ([1031.5, 45.4], [1029.9, 42.8]), ([1034.0, 43.8], [1032.4, 41.2]), ([1035.2, 40.1], [1035.0, 39.7]), ([1040.6, 43.0], [1037.5, 38.1]), ([1042.5, 40.4], [1040.1, 36.5]), ([1043.2, 39.6], [1040.9, 36.0]), ([1044.4, 39.3], [1048.0, 37.1]), ([1046.2, 41.8], [1049.6, 39.6]), ([1046.9, 44.8], [1051.2, 42.2]), ([1049.8, 46.6], [1052.8, 44.8]), ([1052.2, 48.6], [1054.3, 47.3]), ([1054.4, 50.8], [1055.9, 49.9]), ([1056.0, 53.3], [1057.5, 52.4]), ([1056.7, 56.4], [1059.1, 55.0]), ([1058.1, 59.1], [1060.6, 57.5]), ([1059.6, 61.7], [1062.2, 60.1]), ([1061.2, 64.2], [1063.8, 62.6]), ([1062.8, 66.8], [1065.3, 65.2]), ([1064.4, 69.3], [1066.9, 67.7]), ([1067.6, 70.8], [1068.5, 70.3])],
    &[([1072.5, 78.4], [1073.1, 78.0]), ([1072.5, 81.9], [1074.6, 80.6]), ([1074.3, 84.3], [1076.2, 83.2]), ([1076.1, 86.7], [1077.7, 85.7]), ([1077.9, 89.1], [1079.3, 88.3])],
    // South of the drive down to the business center's dock (way
    // 1005086861) and on across the apron at its foot, to the end of the drop.
    &[([1038.7, -168.6], [1039.5, -167.2]), ([1036.1, -167.1], [1037.3, -165.1]), ([1033.5, -165.5], [1035.1, -162.9]), ([1030.9, -164.0], [1032.6, -161.2]), ([1028.3, -162.5], [1029.8, -160.1]), ([1025.8, -161.0], [1027.4, -158.1]), ([1023.2, -159.5], [1024.8, -156.6]), ([1020.6, -158.0], [1021.7, -156.0]), ([1018.0, -156.5], [1019.0, -154.7])],
];

pub fn build(lot: &mut Lot) {
    for bank in BANKS {
        let pairs: Vec<(DVec2, DVec2)> = bank.iter().map(|&(a, b)| (point(a), point(b))).collect();
        for k in 0..pairs.len().saturating_sub(1) {
            bay(lot, pairs[k], pairs[k + 1]);
        }
    }
}

/// One bay of a bank between two pairs of toe and top: its walls, solid,
/// and its planting between them, if it is wide enough for any.
fn bay(lot: &mut Lot, (toe0, top0): (DVec2, DVec2), (toe1, top1): (DVec2, DVec2)) {
    // How far in from each end's toe and top its two walls reach.
    let reach = |toe: DVec2, top: DVec2| {
        let width = toe.distance(top);
        let (wall, curb) = if width > WALL + CURB + 0.4 {
            (WALL, CURB)
        } else {
            (width / 2.0, width / 2.0)
        };
        let inward = (top - toe) / width.max(1e-9);
        (toe + inward * wall, top - inward * curb)
    };
    let (back0, front0) = reach(toe0, top0);
    let (back1, front1) = reach(toe1, top1);
    if back0.distance(front0) > 0.01 && back1.distance(front1) > 0.01 {
        let planting = super::Finish {
            paving: Paving::Bank,
            bearing: 0.0,
            origin: back0,
            size: [0.0; 2],
        };
        lot.lay(&[back0, back1, front1, front0], LIFT, planting);
    }
    let at = toe0.to_array().map(|c| c as f32);
    if !lot.owns(at) {
        return;
    }
    let mut kit = lot.kit(at);
    let o = kit.origin();
    let local = |p: DVec2| [p.x - o.x, p.y - o.z];
    let up = |p: DVec2| lot.ground_at(p) - o.y;
    // Down past the low ground before the toe, and the top ground's.
    let foot = [toe0, toe1, top0, top1]
        .iter()
        .map(|&p| up(p))
        .fold(f64::INFINITY, f64::min)
        - 0.4;
    let pieces = [
        ([toe0, toe1, back1, back0], [up(back0), up(back1)]),
        ([front0, front1, top1, top0], [up(top0), up(top1)]),
    ];
    for (outline, [h0, h1]) in pieces {
        let along = outline[1] - outline[0];
        let bearing = along.x.atan2(-along.y).to_degrees();
        let (low, high, bearing) = if h1 >= h0 {
            (h0, h1, bearing)
        } else {
            (h1, h0, bearing + 180.0)
        };
        let plan: Vec<[f64; 2]> = outline.iter().map(|&p| local(p)).collect();
        kit.body.sloped(
            &plan,
            foot,
            [low + OVER, high + OVER],
            bearing,
            CONCRETE,
            CONCRETE,
        );
    }
    kit.solid(&[toe0, toe1, top1, top0].map(local));
    lot.keep(kit);
}
