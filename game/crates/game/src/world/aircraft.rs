//! Jets coming in to land at San José's airport, over downtown and Highway
//! 87: one in the air at a time, every four minutes or so. Where one is
//! depends on nothing but the time, so nothing is kept or saved.
//!
//! They come down the real path: runway 30L's, 3 degrees steep and 318.93
//! degrees from north, over a threshold displaced 770 m from the pavement's
//! end (the airport's published layout plan of 2020 and instrument
//! approach). One grows out of the haze past the map's edge, lands, brakes,
//! turns off toward the terminals and stands there until nobody looks. The
//! airframes and their paint are invented.
//!
//! A [`Plane`]'s [`WorldPos`] is where it is, for whoever gives it a sound.

mod airframe;

use super::{roads::hash, IntoMesh};
use crate::clock::{Daytime, WorldClock};
use crate::firsts::{nothing_to_hide, AddSample, Sample};
use crate::origin::{OriginFocus, WorldPos};
use airframe::{airframe, lamps, Glow, Lamp, AIRFRAMES};
use bevy::{light::NotShadowCaster, math::DVec3, prelude::*};
use std::f32::consts::PI;
use std::time::{SystemTime, UNIX_EPOCH};

/// Runway 30L's landing threshold, world meters, and the way it runs,
/// degrees from north; it falls this much a meter.
const THRESHOLD: DVec3 = DVec3::new(-2901.1, 17.4, -2361.6);
const HEADING: f64 = 318.93;
const FALL: f64 = 0.002_75;
/// How far before the threshold a plane appears, m: where the haze hides it
/// from everywhere on the map.
const START: f64 = 13_500.0;
/// Its height over the threshold, m, and the path's slope of 3 degrees.
const CROSSING: f64 = 15.0;
const SLOPE: f64 = 0.0524;
/// It lifts its nose from here, m past the threshold, and touches down
/// there.
const FLARE: f64 = 100.0;
const TOUCH: f64 = FLARE + 2.0 * (CROSSING - SLOPE * FLARE) / SLOPE;
/// In the air and on the ground, m/s, and how hard it brakes between, m/s².
const SPEED: f64 = 72.0;
const TAXI: f64 = 9.0;
const BRAKE: f64 = 2.0;
/// Where it turns right off the runway, how wide, and how far it goes on.
const EXIT: f64 = 1_900.0;
const TURN: f64 = 60.0;
const ACROSS: f64 = 330.0;
const END: f64 = EXIT + TURN * std::f64::consts::FRAC_PI_2 + ACROSS;

/// Seconds between arrivals, and how much later than that one may be.
const SLOT: f64 = 240.0;
const LATE: f64 = 40.0;

pub struct AircraftPlugin;

impl Plugin for AircraftPlugin {
    fn build(&self, app: &mut App) {
        let began = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64());
        app.insert_resource(Began(began))
            .add_systems(Startup, setup)
            .add_systems(Update, (fly, shine).chain())
            .add_sample(Sample {
                show: sample,
                hide: nothing_to_hide,
            });
    }
}

/// When the game started, seconds since 1970.
#[derive(Resource)]
struct Began(f64);

/// The time arrivals run by, so that no two breaks meet the same ones.
// shortcut: the machine's date and the seconds since the start; read the
// world's own time of day here once it has one.
fn now(began: &Began, clock: &WorldClock, fixed: &Time<Fixed>) -> f64 {
    began.0 + clock.0 + fixed.overstep_fraction_f64() * fixed.timestep().as_secs_f64()
}

/// When the plane of a slot appears, and which of `kinds` it is.
fn arrival(slot: u64, kinds: usize) -> (f64, usize) {
    let late = hash(slot * 2) * LATE;
    let kind = hash(slot * 2 + 1) * kinds as f64;
    (slot as f64 * SLOT + late, kind as usize)
}

/// How far past the threshold a plane is `t` seconds after it appears, m
/// along its way.
fn gone(t: f64) -> f64 {
    let landed = t - (START + TOUCH) / SPEED;
    if landed < 0.0 {
        return SPEED * t - START;
    }
    let braking = landed.min((SPEED - TAXI) / BRAKE);
    let rolled = SPEED * braking - BRAKE * braking * braking / 2.0;
    (TOUCH + rolled + TAXI * (landed - braking)).min(END)
}

/// Where a plane's wheels are `s` m along, and how far it is turned right
/// of the runway and its nose is up, radians.
fn pose(s: f64) -> (DVec3, f64, f64) {
    let ahead = HEADING.to_radians();
    let ahead = DVec3::new(ahead.sin(), 0.0, -ahead.cos());
    let right = DVec3::new(-ahead.z, 0.0, ahead.x);
    let turn = ((s - EXIT) / TURN).clamp(0.0, std::f64::consts::FRAC_PI_2);
    let along = s.min(EXIT) + TURN * turn.sin();
    let across = TURN * (1.0 - turn.cos()) + (s - EXIT - TURN * turn).max(0.0);
    let up = if s < FLARE {
        CROSSING - SLOPE * s
    } else {
        // A curve that leaves the path at the flare and meets the runway
        // level.
        let left = (TOUCH - s).max(0.0) / (TOUCH - FLARE);
        (CROSSING - SLOPE * FLARE) * left * left
    };
    let flare = ((s - FLARE) / (TOUCH - FLARE)).clamp(0.0, 1.0);
    let settled = ((s - TOUCH) / 250.0).clamp(0.0, 1.0);
    let nose = (2.5 + 2.0 * flare) * (1.0 - settled);
    let ground = DVec3::Y * (up - FALL * s.max(0.0));
    let at = THRESHOLD + ahead * along + right * across + ground;
    (at, turn, nose.to_radians())
}

/// One of the two planes, which take the slots in turn, so that the last to
/// land still stands there while the next comes in.
#[derive(Component)]
pub struct Plane {
    turn: u64,
    /// The slot whose plane has gone from where it stood.
    gone: Option<u64>,
}

/// A lamp on a plane, of a place in each airframe's list.
#[derive(Component, Clone, Copy)]
struct Light(usize);

#[derive(Resource)]
struct Hangar {
    bodies: Vec<(Handle<Mesh>, Vec<Lamp>)>,
    paint: Handle<StandardMaterial>,
    lens: Handle<Mesh>,
    ball: Handle<Mesh>,
    glows: [Handle<StandardMaterial>; 3],
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut glow = |r, g, b| {
        materials.add(StandardMaterial {
            base_color: Color::BLACK,
            emissive: LinearRgba::rgb(r, g, b),
            perceptual_roughness: 1.0,
            // Lamps carry through haze that hides the plane.
            fog_enabled: false,
            ..default()
        })
    };
    let glows = [
        glow(6.0, 5.8, 5.2),
        glow(1.6, 0.02, 0.01),
        glow(0.02, 1.2, 0.25),
    ];
    let hangar = Hangar {
        bodies: AIRFRAMES
            .iter()
            .map(|frame| {
                let mesh = airframe(frame).into_mesh().expect("a plane has triangles");
                (meshes.add(mesh), lamps(frame))
            })
            .collect(),
        paint: materials.add(StandardMaterial {
            perceptual_roughness: 0.4,
            ..default()
        }),
        // Facing the way the plane does: seen from ahead of it only.
        lens: meshes.add(
            Circle::new(1.0)
                .mesh()
                .resolution(10)
                .build()
                .rotated_by(Quat::from_rotation_y(PI)),
        ),
        ball: meshes.add(Sphere::new(1.0).mesh().ico(1).expect("a small sphere")),
        glows,
    };
    for turn in 0..2 {
        let look = (Transform::default(), Visibility::Hidden, NotShadowCaster);
        let (mesh, lights) = &hangar.bodies[0];
        let mut plane = commands.spawn((
            Plane { turn, gone: None },
            WorldPos::default(),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(hangar.paint.clone()),
            look,
        ));
        plane.with_children(|plane| {
            for (k, lamp) in lights.iter().enumerate() {
                plane.spawn((Light(k), lamp_look(lamp, &hangar)));
            }
        });
    }
    commands.insert_resource(hangar);
}

fn lamp_look(lamp: &Lamp, hangar: &Hangar) -> impl Bundle {
    let shape = match lamp.kind {
        Glow::Landing => &hangar.lens,
        _ => &hangar.ball,
    };
    let glow = match lamp.kind {
        Glow::Landing | Glow::Strobe | Glow::Tail => 0,
        Glow::Port | Glow::Beacon => 1,
        Glow::Starboard => 2,
    };
    (
        Mesh3d(shape.clone()),
        MeshMaterial3d(hangar.glows[glow].clone()),
        Transform::from_translation(lamp.at),
        NotShadowCaster,
    )
}

/// Puts each plane where its slot has it.
fn fly(
    (began, clock, fixed): (Res<Began>, Res<WorldClock>, Res<Time<Fixed>>),
    hangar: Res<Hangar>,
    eye: Query<(&WorldPos, &Transform), (With<OriginFocus>, Without<Plane>)>,
    mut planes: Query<(
        &mut Plane,
        &mut WorldPos,
        &mut Transform,
        &mut Visibility,
        &mut Mesh3d,
    )>,
) {
    let now = now(&began, &clock, &fixed);
    for (mut plane, mut pos, mut transform, mut shown, mut mesh) in &mut planes {
        let mut slot = (now / SLOT) as u64;
        while slot % 2 != plane.turn || arrival(slot, 1).0 > now {
            slot -= 1;
        }
        let (start, kind) = arrival(slot, hangar.bodies.len());
        let s = gone(now - start);
        let (at, turn, nose) = pose(s);
        if s == END
            && eye
                .single()
                .is_ok_and(|(eye, look)| unseen(at - eye.0, look))
        {
            plane.gone = Some(slot);
        }
        shown.set_if_neq(if plane.gone == Some(slot) {
            Visibility::Hidden
        } else {
            Visibility::Visible
        });
        let body = &hangar.bodies[kind].0;
        if mesh.0 != *body {
            mesh.0 = body.clone();
        }
        pos.set_if_neq(WorldPos(at));
        // It grows from nothing over its first kilometer, far off in the
        // haze.
        let size = ((s + START) / 1_000.0).clamp(0.01, 1.0);
        transform.scale = Vec3::splat(size as f32);
        transform.rotation = Quat::from_rotation_y(-(HEADING.to_radians() + turn) as f32)
            * Quat::from_rotation_x(nose as f32);
    }
}

/// Whether something `away` from the eye can be neither in view nor in a
/// mirror.
fn unseen(away: DVec3, look: &Transform) -> bool {
    let far = away.length();
    let ahead = away.dot(look.forward().as_dvec3());
    far > 5_000.0 || (far > 400.0 && ahead < 0.3 * far)
}

/// Sizes each lamp so that by night it never drops under a dot on the screen,
/// and flashes the strobes and the beacons. By day far lamps are lost in the
/// light of the sky, but for a spark of the landing lamp.
fn shine(
    (clock, daytime, hangar): (Res<WorldClock>, Res<Daytime>, Res<Hangar>),
    eye: Query<&WorldPos, (With<OriginFocus>, Without<Plane>)>,
    planes: Query<(&WorldPos, &Mesh3d, &Children), With<Plane>>,
    mut lights: Query<(&Light, &mut Transform)>,
) {
    let Ok(eye) = eye.single() else { return };
    for (pos, body, children) in &planes {
        let Some((_, lamps)) = hangar.bodies.iter().find(|(mesh, _)| *mesh == body.0) else {
            continue;
        };
        let far = pos.0.distance(eye.0) as f32;
        for &child in children {
            let Ok((light, mut transform)) = lights.get_mut(child) else {
                continue;
            };
            let lamp = &lamps[light.0];
            // Meters across, and thousandths of the way off.
            let (real, seen) = match lamp.kind {
                Glow::Landing => (0.3, 1.9),
                Glow::Strobe => (0.15, 1.6),
                Glow::Beacon => (0.12, 1.3),
                Glow::Port | Glow::Starboard | Glow::Tail => (0.1, 0.9),
            };
            let beat = clock.0.fract();
            let lit = match lamp.kind {
                Glow::Strobe => beat < 0.05 || (0.12..0.17).contains(&beat),
                Glow::Beacon => (0.5..0.62).contains(&beat),
                _ => true,
            };
            let by_day = f32::from(matches!(lamp.kind, Glow::Landing)) * 0.3;
            let seen = seen * daytime.lamps().max(by_day);
            let size = if lit {
                (seen * 1e-3 * far).max(real)
            } else {
                1e-3
            };
            transform.translation = lamp.at;
            transform.scale = Vec3::splat(size);
        }
    }
}

/// For `firsts`: every airframe and every lamp, as a plane coming in shows
/// them.
fn sample(world: &mut World, stands: [Entity; 2]) -> bool {
    world.resource_scope(|world, hangar: Mut<Hangar>| {
        for stand in stands {
            for (mesh, lamps) in &hangar.bodies {
                world.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(hangar.paint.clone()),
                    NotShadowCaster,
                    ChildOf(stand),
                ));
                for lamp in lamps {
                    world.spawn((lamp_look(lamp, &hangar), ChildOf(stand)));
                }
            }
        }
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::tile::TILE_SIZE;

    #[test]
    fn planes_come_down_the_real_path_and_stay_out_of_the_ground() {
        // 3 km out, west of downtown, and over the threshold.
        assert!((pose(-3_000.0).0.y - 17.4 - 172.2).abs() < 0.5);
        assert!((pose(0.0).0.y - 17.4 - 15.0).abs() < 0.1);
        let step = 1.0 / 60.0;
        let mut was = pose(gone(0.0));
        for k in 1..60 * 300 {
            let now = pose(gone(f64::from(k) * step));
            // Never faster than it flies, nor a jerk in height or heading.
            assert!(now.0.distance(was.0) < SPEED * step * 1.01, "{now:?}");
            assert!((now.1 - was.1).abs() < 0.01 && (now.2 - was.2).abs() < 0.002);
            let ground = 17.4 - FALL * gone(f64::from(k) * step).max(0.0);
            assert!(now.0.y >= ground - 1e-6, "{now:?}");
            was = now;
        }
        assert_eq!(gone(300.0), END);
    }

    #[test]
    fn one_plane_is_in_the_air_at_a_time() {
        let airborne = (START + TOUCH) / SPEED;
        for slot in 0..2_000 {
            let (start, kind) = arrival(slot, 3);
            assert!(start + airborne < arrival(slot + 1, 3).0);
            assert!(kind < 3);
        }
    }

    /// The haze leaves a hundredth of what is 4 km off.
    #[test]
    fn a_plane_appears_in_the_haze_wherever_the_eye_is() {
        // The downtown map's tiles.
        let ([x0, x1], [z0, z1]) = ([-10.0, 8.0], [-9.0, 7.0]);
        let at = pose(gone(0.0)).0;
        let near = DVec3::new(
            at.x.clamp(x0 * TILE_SIZE, x1 * TILE_SIZE),
            at.y,
            at.z.clamp(z0 * TILE_SIZE, z1 * TILE_SIZE),
        );
        assert!(near.distance(at) > 4_000.0, "{}", near.distance(at));
    }
}
