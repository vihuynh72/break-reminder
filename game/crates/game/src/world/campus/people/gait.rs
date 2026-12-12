//! How a body is posed walking, standing and sitting: where each bone is
//! and how it is turned, in the body's own meters, for someone `TALL`
//! standing at the origin and facing -z, left toward -x.
//!
//! A walking foot is planted at the heel, rolls flat and pushes off from
//! the toe while the body passes over it at exactly the pace it walks, so
//! whatever turns about is fixed on the ground; the legs reach it by
//! bending at the knee, and the hips ride as high as both legs allow.

use bevy::math::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

pub const PELVIS: usize = 0;
pub const CHEST: usize = 1;
pub const HEAD: usize = 2;
/// Each of these is the left one, then the right.
pub const UPPER_ARM: [usize; 2] = [3, 5];
pub const FOREARM: [usize; 2] = [4, 6];
pub const THIGH: [usize; 2] = [7, 10];
pub const SHIN: [usize; 2] = [8, 11];
pub const FOOT: [usize; 2] = [9, 12];
pub const JOINTS: usize = 13;

/// The height bodies are built for, m.
pub const TALL: f32 = 1.7;
/// Joints over the ground, standing straight, m.
pub const ANKLE: f32 = 0.08;
pub const KNEE: f32 = 0.51;
pub const HIP: f32 = 0.94;
pub const WAIST: f32 = 1.1;
pub const SHOULDER: f32 = 1.42;
pub const NECK: f32 = 1.47;
/// The pelvis turns about a point this far over the hip joints, m.
pub(super) const PELVIS_UP: f32 = 0.03;
pub(super) const THIGH_LEN: f32 = HIP - KNEE;
pub(super) const SHIN_LEN: f32 = KNEE - ANKLE;
/// Shoulder to elbow, and elbow to the middle of a gripping hand, m.
pub const UPPER: f32 = 0.28;
pub const GRIP: f32 = 0.32;
/// From the ankle forward to the tip of the shoe, and back to the heel, m.
pub const TOE: f32 = 0.17;
pub const HEEL: f32 = 0.06;
/// The share of a walk cycle each foot is on the ground.
const STANCE: f32 = 0.6;

/// Half the width between the hip joints and between the shoulders, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub hips: f32,
    pub shoulders: f32,
}

impl Frame {
    /// Where each joint is standing straight with the arms down: the pose
    /// the skin is made in.
    pub fn rest(&self) -> [Vec3; JOINTS] {
        let mut j = [Vec3::ZERO; JOINTS];
        j[PELVIS] = Vec3::new(0.0, HIP + PELVIS_UP, 0.0);
        j[CHEST] = Vec3::new(0.0, WAIST, 0.0);
        j[HEAD] = Vec3::new(0.0, NECK, 0.0);
        for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
            let (arm, leg) = (side * self.shoulders, side * self.hips);
            j[UPPER_ARM[k]] = Vec3::new(arm, SHOULDER, 0.0);
            j[FOREARM[k]] = Vec3::new(arm, SHOULDER - UPPER, 0.0);
            j[THIGH[k]] = Vec3::new(leg, HIP, 0.0);
            j[SHIN[k]] = Vec3::new(leg, KNEE, 0.0);
            j[FOOT[k]] = Vec3::new(leg, ANKLE, 0.0);
        }
        j
    }
}

/// Where a bone's joint is and how the bone is turned from its rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bone {
    pub rot: Quat,
    pub pos: Vec3,
}

/// What the body is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// On foot: `phase` cycles of two steps, `stride` body meters a cycle,
    /// and `amount` from 0 standing still to 1 walking.
    Walk {
        phase: f32,
        stride: f32,
        amount: f32,
    },
    /// Seated this many body meters over the ground.
    Sit { height: f32 },
}

/// What a person does with their head and hands as they go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mind {
    /// How far the head is turned to the left, rad.
    pub look: f32,
    /// Seconds into their idling.
    pub t: f32,
    /// 0 to 1, for their own ways.
    pub quirk: f32,
    /// Reading a phone in the right hand.
    pub phone: bool,
}

/// The pose of a body doing `act`.
pub fn pose(frame: &Frame, act: Act, mind: Mind) -> [Bone; JOINTS] {
    match act {
        Act::Walk {
            phase,
            stride,
            amount,
        } => walk(frame, phase, stride, amount.clamp(0.0, 1.0), mind),
        Act::Sit { height } => sit(frame, height, mind),
    }
}

fn walk(f: &Frame, phase: f32, stride: f32, w: f32, m: Mind) -> [Bone; JOINTS] {
    let (t, quirk) = (m.t, m.quirk);
    let rest = f.rest();
    let cycle = TAU * phase;
    // Standing, the weight drifts from foot to foot.
    let idle = (t * (0.4 + 0.3 * quirk) + 9.0 * quirk).sin() * (1.0 - w);
    let sway = -0.025 * cycle.sin() * w + 0.02 * idle;
    let feet = [0, 1].map(|k| {
        let side = if k == 0 { -1.0 } else { 1.0 };
        let (ahead, up, pitch) = foot((phase + 0.5 * k as f32).rem_euclid(1.0), stride);
        let stance = 0.12 * (quirk - 0.5) * side;
        let ahead = lerp(stance, ahead, w);
        let at = Vec3::new(
            side * (f.hips + 0.02 - 0.03 * w),
            lerp(ANKLE, up, w),
            -ahead,
        );
        (at, pitch * w)
    });
    let turn = -0.07 * cycle.cos() * w;
    let pelvis_rot = Quat::from_rotation_y(turn) * Quat::from_rotation_z(0.03 * idle);
    // The hips as high as both feet can be reached, knees soft walking.
    let reach = (THIGH_LEN + SHIN_LEN) * 0.995;
    let mut hip = HIP - 0.004 - 0.008 * w;
    for (k, (at, _)) in feet.iter().enumerate() {
        let joint = rest[THIGH[k]] - rest[PELVIS];
        let across = (Vec3::new(sway, 0.0, 0.0) + pelvis_rot * joint - *at).with_y(0.0);
        hip = hip.min(at.y + (reach * reach - across.length_squared()).max(0.0).sqrt());
    }
    let mut b = [Bone {
        rot: Quat::IDENTITY,
        pos: Vec3::ZERO,
    }; JOINTS];
    b[PELVIS] = Bone {
        rot: pelvis_rot,
        pos: Vec3::new(sway, hip + PELVIS_UP, 0.0),
    };
    for (k, (at, pitch)) in feet.into_iter().enumerate() {
        legs(&mut b, &rest, k, at, Vec3::NEG_Z, pitch);
    }
    let chest = Quat::from_rotation_y(0.05 * cycle.cos() * w) * Quat::from_rotation_x(-0.04 * w);
    upper(&mut b, &rest, chest, m, 1.0 - w);
    // Arms swing against the legs, further for longer strides.
    let swing = 0.32 * w * (stride / 1.45).clamp(0.5, 1.4);
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let forward = side * swing * cycle.cos();
        let hang = 0.04 * idle * side;
        let bend = 0.15 + 0.1 * (1.0 - w) + 0.3 * w * (forward / swing.max(1e-3)).max(0.0);
        arm(&mut b, &rest, k, chest, forward + hang, 0.09, bend);
    }
    if m.phone {
        arm(&mut b, &rest, 1, chest, 0.3, 0.1, 1.5);
    }
    b
}

fn sit(f: &Frame, height: f32, m: Mind) -> [Bone; JOINTS] {
    let quirk = m.quirk;
    let rest = f.rest();
    let grass = height < 0.2;
    let lean = if grass { 0.25 } else { -0.08 };
    let mut b = [Bone {
        rot: Quat::IDENTITY,
        pos: Vec3::ZERO,
    }; JOINTS];
    let pelvis_rot = Quat::from_rotation_x(lean * 0.5);
    let hip = height.max(0.0) + 0.1;
    b[PELVIS] = Bone {
        rot: pelvis_rot,
        pos: Vec3::new(0.0, hip + PELVIS_UP, 0.07),
    };
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (ahead, bend) = if grass {
            (0.5 + 0.06 * quirk, Vec3::Y)
        } else {
            (THIGH_LEN + 0.06, Vec3::new(0.0, 1.0, -1.0))
        };
        let at = Vec3::new(side * (f.hips + 0.04), ANKLE, 0.07 - ahead);
        legs(&mut b, &rest, k, at, bend, 0.0);
    }
    let chest = Quat::from_rotation_x(lean);
    upper(&mut b, &rest, chest, m, 1.0);
    for k in 0..2 {
        // On the grass, leaning back on the hands or hugging the knees; on
        // a seat, hands in the lap.
        let (forward, out, bend) = match (grass, quirk < 0.5) {
            (true, true) => (-0.55, 0.25, 0.05),
            (true, false) => (0.95, 0.15, 1.0),
            (false, _) => (0.4, 0.12, 1.0),
        };
        arm(&mut b, &rest, k, chest, forward, out, bend);
    }
    if m.phone {
        arm(&mut b, &rest, 1, chest, 0.5, 0.1, 1.3);
    }
    b
}

/// The thigh, shin and foot of leg `k` reaching from its hip to an ankle
/// at `at`, the knee bending toward `bend`, the toes down `pitch`.
pub(super) fn legs(
    b: &mut [Bone; JOINTS],
    rest: &[Vec3; JOINTS],
    k: usize,
    at: Vec3,
    bend: Vec3,
    pitch: f32,
) {
    let pelvis = b[PELVIS];
    let hip = pelvis.pos + pelvis.rot * (rest[THIGH[k]] - rest[PELVIS]);
    let to = at - hip;
    let d = to.length().clamp(0.05, (THIGH_LEN + SHIN_LEN) * 0.9999);
    let along = to.normalize_or(Vec3::NEG_Y);
    let out = (bend - along * bend.dot(along)).normalize_or(Vec3::NEG_Z);
    let cos = (THIGH_LEN * THIGH_LEN + d * d - SHIN_LEN * SHIN_LEN) / (2.0 * THIGH_LEN * d);
    let a = cos.clamp(-1.0, 1.0).acos();
    let knee = hip + (along * a.cos() + out * a.sin()) * THIGH_LEN;
    let ankle = hip + along * d;
    b[THIGH[k]] = Bone {
        rot: Quat::from_rotation_arc(Vec3::NEG_Y, (knee - hip) / THIGH_LEN),
        pos: hip,
    };
    b[SHIN[k]] = Bone {
        rot: Quat::from_rotation_arc(Vec3::NEG_Y, (ankle - knee).normalize()),
        pos: knee,
    };
    b[FOOT[k]] = Bone {
        rot: Quat::from_rotation_x(-pitch),
        pos: ankle,
    };
}

/// The chest turned `chest` over the pelvis, and the head on it turned
/// as the mind has it, wandering `idle` (0 to 1) as they talk or wait, or
/// bowed over a phone unless something has their eye.
pub(super) fn upper(
    b: &mut [Bone; JOINTS],
    rest: &[Vec3; JOINTS],
    chest: Quat,
    m: Mind,
    idle: f32,
) {
    let pelvis = b[PELVIS];
    let at = pelvis.pos + pelvis.rot * (rest[CHEST] - rest[PELVIS]);
    b[CHEST] = Bone {
        rot: chest,
        pos: at,
    };
    let wander = 0.3 * idle * (0.23 * m.t + 7.0 * m.quirk).sin();
    let bow = if m.phone && m.look.abs() < 0.05 {
        0.45
    } else {
        0.0
    };
    b[HEAD] = Bone {
        rot: Quat::from_rotation_y((m.look + wander).clamp(-1.2, 1.2))
            * Quat::from_rotation_x(-bow),
        pos: at + chest * (rest[HEAD] - rest[CHEST]),
    };
}

/// Arm `k` swung `forward` and `out` from hanging, radians, the elbow
/// bent `bend`.
pub(super) fn arm(
    b: &mut [Bone; JOINTS],
    rest: &[Vec3; JOINTS],
    k: usize,
    chest: Quat,
    forward: f32,
    out: f32,
    bend: f32,
) {
    let side = if k == 0 { -1.0 } else { 1.0 };
    let shoulder = b[CHEST].pos + chest * (rest[UPPER_ARM[k]] - rest[CHEST]);
    let rot = chest * Quat::from_rotation_x(forward) * Quat::from_rotation_z(side * out);
    b[UPPER_ARM[k]] = Bone { rot, pos: shoulder };
    b[FOREARM[k]] = Bone {
        rot: rot * Quat::from_rotation_x(bend),
        pos: shoulder + rot * Vec3::new(0.0, -UPPER, 0.0),
    };
}

/// Arm `k` reaching from its shoulder to hold `hand`, as on a handlebar,
/// the elbow bending toward `out`.
pub(super) fn reach(
    b: &mut [Bone; JOINTS],
    rest: &[Vec3; JOINTS],
    k: usize,
    chest: Quat,
    hand: Vec3,
    out: Vec3,
) {
    let shoulder = b[CHEST].pos + chest * (rest[UPPER_ARM[k]] - rest[CHEST]);
    let to = hand - shoulder;
    let d = to.length().clamp(0.05, (UPPER + GRIP) * 0.999);
    let along = to.normalize_or(Vec3::NEG_Y);
    let bend = (out - along * out.dot(along)).normalize_or(Vec3::Z);
    let cos = (UPPER * UPPER + d * d - GRIP * GRIP) / (2.0 * UPPER * d);
    let a = cos.clamp(-1.0, 1.0).acos();
    let elbow = shoulder + (along * a.cos() + bend * a.sin()) * UPPER;
    b[UPPER_ARM[k]] = Bone {
        rot: Quat::from_rotation_arc(Vec3::NEG_Y, (elbow - shoulder) / UPPER),
        pos: shoulder,
    };
    b[FOREARM[k]] = Bone {
        rot: Quat::from_rotation_arc(Vec3::NEG_Y, (shoulder + along * d - elbow).normalize()),
        pos: elbow,
    };
}

/// An ankle `u` of the way through its cycle: meters ahead of the hips,
/// over the ground, and how far the toes point down, rad.
fn foot(u: f32, stride: f32) -> (f32, f32, f32) {
    if u < STANCE {
        return planted(u, stride);
    }
    let s = (u - STANCE) / (1.0 - STANCE);
    let (from, to) = (planted(STANCE, stride), planted(0.0, stride));
    let ease = 0.5 - 0.5 * (PI * s).cos();
    let lift = (0.05 + 0.03 * stride) * (PI * s).sin();
    (
        lerp(from.0, to.0, ease),
        lerp(from.1, to.1, s) + lift,
        lerp(from.2, to.2, smooth(0.0, 0.7, s)),
    )
}

/// A foot on the ground: it lands on the heel, rolls flat and rises onto
/// the toe, and the point it turns about moves back under the body at the
/// pace the body walks.
fn planted(u: f32, stride: f32) -> (f32, f32, f32) {
    // Where the ankle would be with the foot flat.
    let ground = stride * (STANCE / 2.0 - u);
    let s = u / STANCE;
    let heel = -0.25 * (1.0 - smooth(0.0, 0.2, s));
    let toe = 0.5 * smooth(0.55, 1.0, s);
    if heel < 0.0 {
        let (c, n) = (heel.cos(), heel.sin());
        (
            ground - HEEL + HEEL * c + ANKLE * n,
            ANKLE * c - HEEL * n,
            heel,
        )
    } else {
        let (c, n) = (toe.cos(), toe.sin());
        (ground + TOE - TOE * c + ANKLE * n, ANKLE * c + TOE * n, toe)
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub(super) fn smooth(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Frame = Frame {
        hips: 0.09,
        shoulders: 0.19,
    };
    const MIND: Mind = Mind {
        look: 0.4,
        t: 3.0,
        quirk: 0.5,
        phone: true,
    };

    /// Where a point of foot `k`'s shoe at rest is in the pose.
    fn on_shoe(b: &[Bone; JOINTS], k: usize, at_rest: Vec3) -> Vec3 {
        let rest = FRAME.rest()[FOOT[k]];
        b[FOOT[k]].pos + b[FOOT[k]].rot * (at_rest - rest)
    }

    #[test]
    fn a_planted_foot_does_not_slide() {
        // Walking north, the body carried on by the distance the cycle covers.
        let stride = 1.45;
        let rest = FRAME.rest()[FOOT[0]];
        let heel = rest + Vec3::new(0.0, -ANKLE, HEEL);
        let toe = rest + Vec3::new(0.0, -ANKLE, -TOE);
        let mut first: [Option<Vec3>; 2] = [None, None];
        for n in 0..=600 {
            let u = STANCE * n as f32 / 600.0;
            let walked = Vec3::new(0.0, 0.0, -stride * u);
            let act = Act::Walk {
                phase: u,
                stride,
                amount: 1.0,
            };
            let b = pose(&FRAME, act, MIND);
            let s = u / STANCE;
            // The heel holds until the foot is flat; the toe from then on.
            for (k, point, holds) in [(0, heel, s <= 0.55), (1, toe, s >= 0.2)] {
                if !holds {
                    continue;
                }
                let at = on_shoe(&b, 0, point) + walked;
                assert!(at.y.abs() < 0.004, "{k} at {s}: {at}");
                let from = *first[k].get_or_insert(at);
                assert!(
                    at.distance(from) < 0.006,
                    "{k} slid to {at} from {from} at {s}"
                );
            }
        }
    }

    #[test]
    fn the_swinging_foot_clears_the_ground_and_lands_where_the_next_step_starts() {
        let stride = 1.45;
        let mut lowest = f32::MAX;
        for n in 1..100 {
            let u = STANCE + (1.0 - STANCE) * n as f32 / 100.0;
            let (_, up, pitch) = foot(u, stride);
            // The tip and the heel of the shoe, turned with the foot.
            let (c, s) = (pitch.cos(), pitch.sin());
            lowest = lowest
                .min(up - ANKLE * c - TOE * s)
                .min(up - ANKLE * c + HEEL * s);
        }
        assert!(lowest > -1e-4, "{lowest}");
        let (a, b) = (foot(0.9999, stride), foot(0.0, stride));
        assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3);
    }

    #[test]
    fn standing_and_sitting_keep_the_feet_on_the_ground_and_bones_whole() {
        let still = Act::Walk {
            phase: 0.3,
            stride: 0.5,
            amount: 0.0,
        };
        for act in [still, Act::Sit { height: 0.45 }, Act::Sit { height: 0.0 }] {
            for quirk in [0.1, 0.9] {
                let b = pose(&FRAME, act, Mind { quirk, ..MIND });
                for k in 0..2 {
                    let rest = FRAME.rest();
                    let sole = on_shoe(&b, k, rest[FOOT[k]] - Vec3::Y * ANKLE);
                    assert!(sole.y.abs() < 0.01, "{act:?} {sole}");
                    // Each shin reaches from its knee to its ankle.
                    let knee = b[SHIN[k]].pos + b[SHIN[k]].rot * Vec3::NEG_Y * SHIN_LEN;
                    assert!(knee.distance(b[FOOT[k]].pos) < 0.005, "{act:?}");
                }
                let seat = b[PELVIS].pos.y - PELVIS_UP;
                match act {
                    Act::Sit { height } => assert!((seat - height - 0.1).abs() < 0.02),
                    _ => assert!(seat > HIP - 0.03, "{seat}"),
                }
            }
        }
    }
}
