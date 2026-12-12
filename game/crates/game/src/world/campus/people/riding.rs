//! How a rider's body is posed: pedalling a bike, the feet on the pedals as
//! the cranks turn, or pushing a skateboard or a kick scooter along, the
//! pushing foot planted on the ground while it pushes, as a walker's is,
//! and back on the deck between pushes.

use super::gait::{
    arm, legs, smooth, upper, Bone, Frame, Mind, ANKLE, HIP, JOINTS, PELVIS, PELVIS_UP, SHIN_LEN,
    THIGH, THIGH_LEN,
};
use super::rides::{deck, CRANK, CRANK_ARM, PEDAL, SADDLE};
use bevy::math::{Quat, Vec3};
use pitstop_crowd::Ride;
use std::f32::consts::{PI, TAU};

/// How far ahead of the hips a pushing foot comes down, and where it lifts
/// off behind them, m.
const PUSH: [f32; 2] = [0.25, -0.45];

/// The pose of a body riding `ride`, `phase` cycles of `cycle` body
/// meters on, and `amount` from 0 stopped to 1 under way.
pub fn pose(f: &Frame, ride: Ride, phase: f32, cycle: f32, amount: f32, m: Mind) -> [Bone; JOINTS] {
    let mut b = [Bone {
        rot: Quat::IDENTITY,
        pos: Vec3::ZERO,
    }; JOINTS];
    let rest = f.rest();
    if ride == Ride::Bike {
        let lean = Quat::from_rotation_x(-0.3);
        b[PELVIS] = Bone {
            rot: lean,
            pos: SADDLE + Vec3::Y * (0.07 + PELVIS_UP),
        };
        for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
            let at = pedal(side, phase) + Vec3::new(0.0, 0.07, 0.05);
            legs(&mut b, &rest, k, at, Vec3::new(0.0, 0.6, -1.0), 0.2);
        }
        let chest = Quat::from_rotation_x(-0.6);
        upper(&mut b, &rest, chest, m, 0.0);
        for k in 0..2 {
            arm(&mut b, &rest, k, chest, 1.4, 0.1, 0.25);
        }
        return b;
    }
    let board = ride == Ride::Board;
    let on = deck(ride) + ANKLE;
    let front = Vec3::new(-0.04, on, if board { -0.12 } else { -0.05 });
    let tail = Vec3::new(0.05, on, if board { 0.28 } else { 0.22 });
    let back = tail.lerp(push(phase, cycle, tail), amount.clamp(0.0, 1.0));
    // A skater stands turned a little toward the board's side.
    let turn = Quat::from_rotation_y(if board { -0.35 } else { 0.0 });
    let reach = (THIGH_LEN + SHIN_LEN) * 0.995;
    let mut hip = HIP + on - ANKLE - 0.04;
    for (k, at) in [front, back].into_iter().enumerate() {
        let across = (turn * (rest[THIGH[k]] - rest[PELVIS]) - at).with_y(0.0);
        hip = hip.min(at.y + (reach * reach - across.length_squared()).max(0.0).sqrt());
    }
    b[PELVIS] = Bone {
        rot: turn,
        pos: Vec3::Y * (hip + PELVIS_UP),
    };
    legs(&mut b, &rest, 0, front, Vec3::NEG_Z, 0.0);
    legs(&mut b, &rest, 1, back, Vec3::NEG_Z, 0.0);
    let chest = turn * Quat::from_rotation_x(if board { -0.12 } else { -0.15 });
    upper(&mut b, &rest, chest, m, 0.0);
    for k in 0..2 {
        if board {
            // Arms a little out, for balance.
            arm(&mut b, &rest, k, chest, 0.15, 0.35, 0.4);
        } else {
            arm(&mut b, &rest, k, chest, 0.75, 0.1, 0.35);
        }
    }
    b
}

/// Where the pedal on `side` (-1 left, 1 right) is, `phase` turns of the
/// cranks on: the cranks turn forward, as the wheels do.
pub fn pedal(side: f32, phase: f32) -> Vec3 {
    CRANK + Quat::from_rotation_x(-TAU * phase) * Vec3::new(side * PEDAL, -side * CRANK_ARM, 0.0)
}

/// The pushing foot's ankle `phase` cycles of `cycle` meters on: planted
/// beside the deck and going back under the body at the pace ridden, then
/// up onto the deck's `tail`, and forward to push again.
fn push(phase: f32, cycle: f32, tail: Vec3) -> Vec3 {
    let u = phase.rem_euclid(1.0);
    let down = (PUSH[0] - PUSH[1]) / cycle;
    let ground = |ahead: f32| Vec3::new(0.18, ANKLE, -ahead);
    if u < down {
        ground(PUSH[0] - u * cycle)
    } else if u < down + 0.15 {
        let s = smooth(0.0, 1.0, (u - down) / 0.15);
        ground(PUSH[1]).lerp(tail, s) + Vec3::Y * 0.08 * (PI * s).sin()
    } else if u < 0.85 {
        tail
    } else {
        let s = smooth(0.0, 1.0, (u - 0.85) / 0.15);
        tail.lerp(ground(PUSH[0]), s) + Vec3::Y * 0.1 * (PI * s).sin()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::campus::people::gait::FOOT;

    const FRAME: Frame = Frame {
        hips: 0.09,
        shoulders: 0.19,
    };
    const MIND: Mind = Mind {
        look: 0.0,
        t: 0.0,
        quirk: 0.5,
        phone: false,
    };

    #[test]
    fn the_pushing_foot_stays_put_on_the_ground_while_it_pushes() {
        for ride in [Ride::Board, Ride::Scooter] {
            let cycle = ride.cycle() as f32;
            let down = (PUSH[0] - PUSH[1]) / cycle;
            let mut first = None;
            for n in 0..=100 {
                let u = down * n as f32 / 100.0;
                let b = pose(&FRAME, ride, u, cycle, 1.0, MIND);
                // The body has gone on north by the distance ridden.
                let at = b[FOOT[1]].pos + Vec3::new(0.0, 0.0, -cycle * u);
                assert!((at.y - ANKLE).abs() < 0.005, "{ride:?} {at}");
                let from = *first.get_or_insert(at);
                assert!(
                    at.distance(from) < 0.005,
                    "{ride:?} slid to {at} from {from}"
                );
            }
        }
    }

    #[test]
    fn a_cyclists_feet_stay_on_the_pedals_round_the_whole_turn() {
        for n in 0..=40 {
            let phase = n as f32 / 40.0;
            let b = pose(&FRAME, Ride::Bike, phase, 4.2, 1.0, MIND);
            for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
                let want = pedal(side, phase) + Vec3::new(0.0, 0.07, 0.05);
                assert!(b[FOOT[k]].pos.distance(want) < 0.005, "{phase} {k}");
            }
        }
    }
}
