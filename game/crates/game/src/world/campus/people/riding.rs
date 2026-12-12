//! How a rider's body is posed: pedalling a bike, the feet on the pedals as
//! the cranks turn, or pushing a skateboard or a kick scooter along, the
//! pushing foot planted on the ground while it pushes, as a walker's is,
//! and back on the deck between pushes.

use super::gait::{
    arm, legs, reach, smooth, upper, Bone, Frame, Mind, ANKLE, FOOT, HIP, JOINTS, PELVIS,
    PELVIS_UP, SHIN_LEN, THIGH, THIGH_LEN,
};
use super::rides::{deck, CRANK, CRANK_ARM, PEDAL, SADDLE};
use bevy::math::{Quat, Vec3};
use pitstop_crowd::Ride;
use std::f32::consts::{PI, TAU};

/// How far ahead of the hips a pushing foot comes down, and where it lifts
/// off behind them, m.
const PUSH: [f32; 2] = [0.25, -0.45];
/// The right-hand grip of a bike's bar and of a scooter's, m.
const BIKE_GRIP: Vec3 = Vec3::new(0.2, 0.98, -0.46);
const SCOOTER_GRIP: Vec3 = Vec3::new(0.18, 0.98, -0.3);
/// A skater's feet turned across the board, rad.
const ACROSS: f32 = -1.4;

/// The pose of a body riding `ride`, `phase` cycles of `cycle` body
/// meters on, and `amount` from 0 stopped to 1 under way.
pub fn pose(f: &Frame, ride: Ride, phase: f32, cycle: f32, amount: f32, m: Mind) -> [Bone; JOINTS] {
    let mut b = [Bone {
        rot: Quat::IDENTITY,
        pos: Vec3::ZERO,
    }; JOINTS];
    let rest = f.rest();
    let (w, grips) = (amount.clamp(0.0, 1.0), |grip: Vec3, k: usize| {
        let side = if k == 0 { -1.0 } else { 1.0 };
        (grip * Vec3::new(side, 1.0, 1.0), Vec3::new(side, -0.3, 0.6))
    });
    let stop = 1.0 - w;
    if ride == Ride::Bike {
        // Stopped, a cyclist slides forward off the saddle and puts the left
        // foot down.
        let lean = Quat::from_rotation_x(-0.3);
        let off = Vec3::new(0.0, 0.07 + PELVIS_UP - 0.1 * stop, -0.12 * stop);
        b[PELVIS] = Bone {
            rot: lean,
            pos: SADDLE + off,
        };
        for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
            let on = pedal(side, phase) + Vec3::new(0.0, 0.07, 0.05);
            let at = if k == 0 {
                on.lerp(Vec3::new(-0.3, ANKLE, -0.1), stop)
            } else {
                on
            };
            legs(&mut b, &rest, k, at, Vec3::new(0.0, 0.6, -1.0), 0.2 * w);
        }
        let chest = Quat::from_rotation_x(-0.6 + 0.2 * stop);
        upper(&mut b, &rest, chest, m, 0.0);
        for k in 0..2 {
            let (hand, out) = grips(BIKE_GRIP, k);
            reach(&mut b, &rest, k, chest, hand, out);
        }
        return b;
    }
    let board = ride == Ride::Board;
    let on = deck(ride) + ANKLE;
    // A skater faces ahead to push and turns side on to ride, the feet
    // across the board, the head still looking ahead.
    let u = phase.rem_euclid(1.0);
    let down = (PUSH[0] - PUSH[1]) / cycle;
    let side_on = if board {
        w * smooth(down + 0.05, down + 0.25, u) * (1.0 - smooth(0.78, 0.92, u))
    } else {
        0.0
    };
    let (front, tail) = if board {
        let front = Vec3::new(-0.04, on, -0.12).lerp(Vec3::new(0.0, on, -0.22), side_on);
        (front, Vec3::new(0.0, on, 0.2))
    } else {
        (Vec3::new(-0.04, on, -0.05), Vec3::new(0.05, on, 0.22))
    };
    // Stopped, the back foot is down on the ground beside the deck.
    let back = Vec3::new(0.2, ANKLE, 0.05).lerp(push(phase, cycle, tail), w);
    let turn = Quat::from_rotation_y(if board { -0.3 - side_on } else { 0.0 });
    let reach_leg = (THIGH_LEN + SHIN_LEN) * 0.995;
    let mut hip = HIP + on - ANKLE - 0.06;
    for (k, at) in [front, back].into_iter().enumerate() {
        let across = (turn * (rest[THIGH[k]] - rest[PELVIS]) - at).with_y(0.0);
        hip = hip.min(
            at.y + (reach_leg * reach_leg - across.length_squared())
                .max(0.0)
                .sqrt(),
        );
    }
    b[PELVIS] = Bone {
        rot: turn,
        pos: Vec3::Y * (hip + PELVIS_UP),
    };
    legs(&mut b, &rest, 0, front, Vec3::NEG_Z, 0.0);
    legs(&mut b, &rest, 1, back, Vec3::NEG_Z, 0.0);
    if board {
        let feet = ACROSS * side_on - 0.25 * (1.0 - side_on);
        for k in 0..2 {
            b[FOOT[k]].rot = Quat::from_rotation_y(feet);
        }
    }
    let chest = Quat::from_rotation_y(if board { 0.6 * (-0.3 - side_on) } else { 0.0 })
        * Quat::from_rotation_x(if board { -0.12 } else { -0.15 });
    upper(&mut b, &rest, chest, m, 0.0);
    for k in 0..2 {
        if board {
            // Arms a little out, for balance.
            arm(&mut b, &rest, k, chest, 0.15, 0.35, 0.4);
        } else {
            let (hand, out) = grips(SCOOTER_GRIP, k);
            reach(&mut b, &rest, k, chest, hand, out);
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
    use crate::world::campus::people::gait::{FOREARM, GRIP};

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

    #[test]
    fn hands_hold_the_grips_and_a_stopped_rider_puts_a_foot_down() {
        for (ride, grip) in [(Ride::Bike, BIKE_GRIP), (Ride::Scooter, SCOOTER_GRIP)] {
            for amount in [0.0, 1.0] {
                let b = pose(&FRAME, ride, 0.3, ride.cycle() as f32, amount, MIND);
                for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
                    let forearm = b[FOREARM[k]];
                    let hand = forearm.pos + forearm.rot * Vec3::NEG_Y * GRIP;
                    let want = grip * Vec3::new(side, 1.0, 1.0);
                    assert!(
                        hand.distance(want) < 0.01,
                        "{ride:?} {amount} {hand} {want}"
                    );
                }
            }
        }
        for ride in [Ride::Bike, Ride::Board, Ride::Scooter] {
            let b = pose(&FRAME, ride, 0.5, ride.cycle() as f32, 0.0, MIND);
            let low = b[FOOT[0]].pos.y.min(b[FOOT[1]].pos.y);
            assert!((low - ANKLE).abs() < 0.01, "{ride:?} stands at {low}");
        }
    }
}
