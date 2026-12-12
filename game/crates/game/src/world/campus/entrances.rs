//! Where the malls and drives meet the streets: a sparse row of bollards
//! in front of each mall's mouth, its middle left open for a car, and over
//! the street's walk a driveway apron, its edge sloping down to the road
//! as a curb ramp. The gates themselves are `gates.rs`'s; a gated mouth
//! stands on its gate's point, so the opening lines up with the passage
//! between the towers.
//!
//! shortcut: the apron is drawn only; the wheels still feel the walk's
//! curb, a thump at walking pace, until the street's walks leave gaps for
//! driveways.

use super::Lot;
use crate::world::landmarks::kit::{dir, Finish};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::graph::RoadGraph;
use pitstop_map::street::{Walks, LIFT, WALK};

/// Black, as the campus's bollards are in photographs.
const BLACK: Finish = Finish::Paint(0x1c1c1c, 0.5, 0.3);
const APRON: Color = Color::srgb(0.6, 0.6, 0.58);
/// A bollard's radius and height, m.
const BOLLARD: [f64; 2] = [0.1, 0.95];
/// How far in front of a mouth's line, toward the street, its bollards
/// stand, m.
const FRONT: f64 = 2.0;
/// How far into the road a curb ramp reaches, m.
const RAMP: f64 = 0.9;

struct Mouth {
    /// Where a mall or drive leaves the street, at the edge of the grounds.
    at: [f32; 2],
    /// The bearing of the line across it, degrees clockwise from north,
    /// as `gates.rs` gives a gate's: the street lies 90 degrees right of it.
    along: f32,
    /// Its width at the street, m.
    width: f32,
    /// A mall, which a route may end at, rather than a drive.
    mall: bool,
    /// Its bollards, as offsets along its line, m: about 2.8 m apart, as
    /// the photographs show, with the middle left open.
    bollards: &'static [f32],
}

/// Measured on the ground plan and the aerial imagery; gates' points and
/// lines are `gates.rs`'s.
const MOUTHS: &[Mouth] = &[
    // Paseo de San Carlos at 4th Street, through Boccardo Gate.
    Mouth {
        at: [556.2, 210.2],
        along: 149.7,
        width: 4.0,
        mall: true,
        bollards: &[-8.4, -5.6, -2.8, 2.8, 5.6, 8.4],
    },
    // Paseo de San Carlos at 10th Street, through Lucas Gate.
    Mouth {
        at: [1082.4, -101.9],
        along: 329.2,
        width: 4.0,
        mall: true,
        bollards: &[-5.6, -2.8, 2.8, 5.6],
    },
    // The 9th Street Plaza at San Fernando Street, through Boyce Gate.
    Mouth {
        at: [832.0, -351.5],
        along: 238.4,
        width: 4.0,
        mall: true,
        bollards: &[-5.6, -2.8, 2.8],
    },
    // The 9th Street Plaza at San Salvador Street.
    Mouth {
        at: [1101.0, 86.0],
        along: 59.3,
        width: 4.0,
        mall: true,
        bollards: &[-2.8, 2.8],
    },
    // Paseo de San Antonio at 4th Street, between Swenson Gate's pillars.
    Mouth {
        at: [498.0, 124.3],
        along: 148.6,
        width: 4.0,
        mall: true,
        bollards: &[],
    },
    // The drive to the Engineering courtyard from San Fernando Street.
    Mouth {
        at: [698.0, -272.0],
        along: 238.0,
        width: 7.0,
        mall: false,
        bollards: &[],
    },
    // The West Garage's drive from 4th Street.
    Mouth {
        at: [597.0, 309.0],
        along: 135.0,
        width: 6.0,
        mall: false,
        bollards: &[],
    },
    // The South Garage's drive from San Salvador Street.
    Mouth {
        at: [884.0, 229.0],
        along: 238.0,
        width: 6.0,
        mall: false,
        bollards: &[],
    },
];

/// The mouth of the mall nearest `p`.
pub fn nearest(p: DVec2) -> DVec2 {
    MOUTHS
        .iter()
        .filter(|m| m.mall)
        .map(|m| super::point(m.at))
        .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
        .unwrap_or(p)
}

pub fn build(lot: &mut Lot) {
    for mouth in MOUTHS {
        if !lot.owns(mouth.at) {
            continue;
        }
        if !mouth.bollards.is_empty() {
            bollards(lot, mouth);
        }
        if let Some(graph) = lot.graph() {
            apron(lot, graph, mouth);
        }
    }
}

/// The mouth's bollards.
fn bollards(lot: &mut Lot, mouth: &Mouth) {
    let mut kit = lot.kit(mouth.at);
    let [radius, height] = BOLLARD;
    let points = row(mouth);
    for &p in &points {
        kit.fine.cylinder(p, radius, 0.0, height, BLACK, BLACK);
    }
    kit.posts(&points, radius);
    lot.keep(kit);
}

/// Where the bollards stand, in meters from the mouth's point.
fn row(mouth: &Mouth) -> Vec<[f64; 2]> {
    let along = dir(f64::from(mouth.along));
    let out = dir(f64::from(mouth.along) + 90.0) * FRONT;
    mouth
        .bollards
        .iter()
        .map(|&s| (along * f64::from(s) + out).to_array())
        .collect()
}

/// A driveway apron over the walk of the street the mouth leaves.
fn apron(lot: &mut Lot, graph: &RoadGraph, mouth: &Mouth) {
    let at = super::point(mouth.at);
    // The nearest piece of road, and where the mouth meets it.
    let Some((segment, foot, base)) = graph
        .segments
        .iter()
        .filter(|s| !s.bridge)
        .flat_map(|s| s.centerline.windows(2).map(move |w| (s, w)))
        .map(|(s, w)| {
            let (a, b) = (DVec2::new(w[0].x, w[0].z), DVec2::new(w[1].x, w[1].z));
            let d = b - a;
            let t = ((at - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            (s, a + d * t, w[0].y + (w[1].y - w[0].y) * t)
        })
        .min_by(|x, y| x.1.distance(at).total_cmp(&y.1.distance(at)))
    else {
        return;
    };
    let Some((strip, paved)) = Walks::new(graph).of(segment) else {
        return;
    };
    let out = (at - foot).normalize_or_zero();
    let side = out.perp() * f64::from(mouth.width) / 2.0;
    let curb = foot + out * f64::from(segment.width) / 2.0;
    let back = curb + out * (strip + paved);
    // Just over the walk; down to the road over a ramp at its toe, and to
    // the grounds behind it.
    let top = base + WALK + 0.01;
    let at_y = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
    let toe = curb - out * RAMP;
    let behind = back + out * RAMP;
    let rise = |p: DVec2| at_y(p, top);
    let road = |p: DVec2| at_y(p, base + LIFT + 0.005);
    let ground = |p: DVec2, lot: &Lot| at_y(p, lot.ground_at(p) + 0.05);
    let rows = [
        [road(toe - side), road(toe + side)],
        [rise(curb - side), rise(curb + side)],
        [rise(back - side), rise(back + side)],
        [ground(behind - side, lot), ground(behind + side, lot)],
    ];
    for pair in rows.windows(2) {
        let [a, b] = pair[0];
        let [c, d] = pair[1];
        lot.lay_at(&[a, c, d, b], APRON);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::campus::{point, way_in};

    #[test]
    fn bollards_leave_a_car_the_middle_of_every_mouth() {
        for mouth in MOUTHS {
            let along = dir(f64::from(mouth.along));
            for p in row(mouth) {
                let s = DVec2::from(p).dot(along);
                // Clear of the middle by more than half a car's width.
                assert!(s.abs() - BOLLARD[0] > 2.0, "{:?}: {s}", mouth.at);
                // In front of the mouth, toward the street.
                let out = DVec2::from(p).dot(dir(f64::from(mouth.along) + 90.0));
                assert!((out - FRONT).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn routes_to_the_middle_of_the_grounds_end_at_a_mall() {
        let end = way_in(DVec2::new(580.0, 30.0)).expect("Tower Lawn is deep in the grounds");
        assert!(MOUTHS.iter().any(|m| m.mall && point(m.at) == end));
        // Near a street, or off the grounds, the route is the street's.
        assert_eq!(way_in(DVec2::new(380.0, -80.0)), None);
        assert_eq!(way_in(DVec2::new(0.0, 0.0)), None);
    }
}
