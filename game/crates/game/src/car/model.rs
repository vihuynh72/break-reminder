//! A stand-in for the car's model until it exists: a body, a cabin and four
//! wheels, placed from the telemetry. From the driver's seat only the hood
//! shows, since the cabin's faces all point away from the eye.

use super::Player;
use crate::origin::WorldPos;
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

#[derive(Component)]
pub struct Body;

#[derive(Component)]
pub struct Wheel(usize);

/// Body sides from this high to the hood, m.
const SILL: f32 = 0.2;
const HOOD: f32 = 0.7;
const ROOF: f32 = 1.3;

pub fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    player: Res<Player>,
) {
    let spec = &player.spec;
    let paint = materials.add(StandardMaterial {
        base_color: Color::srgb(0.7, 0.08, 0.06),
        perceptual_roughness: 0.35,
        ..default()
    });
    let glass = materials.add(Color::srgb(0.06, 0.08, 0.1));
    let rubber = materials.add(Color::srgb(0.04, 0.04, 0.04));
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    // Narrower than the collision box, so the wheels show.
    let (w, l) = (
        2.0 * spec.half_extents.x as f32 - 0.24,
        2.0 * spec.half_extents.y as f32,
    );
    let z = spec.box_offset as f32;
    commands
        .spawn((
            Body,
            WorldPos(player.now.pos),
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|car| {
            car.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(paint),
                Transform::from_xyz(0.0, (SILL + HOOD) / 2.0, z).with_scale(Vec3::new(
                    w,
                    HOOD - SILL,
                    l,
                )),
            ));
            car.spawn((
                Mesh3d(cube),
                MeshMaterial3d(glass),
                Transform::from_xyz(0.0, (HOOD + ROOF) / 2.0, z + 0.35).with_scale(Vec3::new(
                    w - 0.2,
                    ROOF - HOOD,
                    2.1,
                )),
            ));
        });
    for i in 0..4 {
        let radius = if i < 2 {
            spec.front.tire.radius
        } else {
            spec.rear.tire.radius
        } as f32;
        commands.spawn((
            Wheel(i),
            Mesh3d(meshes.add(Cylinder::new(radius, 0.24).mesh().resolution(16))),
            MeshMaterial3d(rubber.clone()),
            WorldPos(player.now.wheels[i].center),
            Transform::default(),
        ));
    }
}

/// Places the model between the last two steps.
pub fn place(
    player: Res<Player>,
    time: Res<Time<Fixed>>,
    mut body: Single<(&mut WorldPos, &mut Transform), With<Body>>,
    mut wheels: Query<(&Wheel, &mut WorldPos, &mut Transform), Without<Body>>,
) {
    let a = time.overstep_fraction_f64();
    let (pos, rot) = player.pose(a);
    let rot = rot.as_quat();
    body.0 .0 = pos;
    body.1.rotation = rot;
    for (wheel, mut at, mut transform) in &mut wheels {
        let (before, now) = (&player.before.wheels[wheel.0], &player.now.wheels[wheel.0]);
        at.0 = before.center.lerp(now.center, a);
        // The cylinder's axis turned from up to across the car.
        transform.rotation =
            rot * Quat::from_rotation_y(now.steer as f32) * Quat::from_rotation_z(FRAC_PI_2);
    }
}
