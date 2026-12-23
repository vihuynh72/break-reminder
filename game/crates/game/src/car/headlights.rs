//! What the headlights throw on the world after dark: two lights, the only
//! real ones in the night beside the moon. They cast no shadows, which
//! would take a pass and pipelines of their own.

use super::{
    lights::Lamp,
    model::{Body, Loading},
    Player,
};
use crate::clock::Daytime;
use crate::input::Switches;
use crate::world::lamps::Takes;
use bevy::{gltf::GltfMaterialName, prelude::*};
use std::f32::consts::PI;

/// One of the two lights of the headlights: 0 spreads over the road right
/// before the car, 1 reaches down it.
#[derive(Component)]
pub struct Beam(usize);

/// A light's aim below level and its half width, degrees, how strong it is
/// in its middle, candela, and its reach, m.
struct Aim {
    down: f32,
    wide: f32,
    candela: f32,
    range: f32,
}

// The camera is set for the day, so these are some thousand times what a
// headlamp gives.
/// The road right before the car, the same in both beams: so wide and weak
/// that it fades in from the bumper on, and into the light beyond it.
const NEAR: Aim = Aim {
    down: 8.0,
    wide: 60.0,
    candela: 5.0e6,
    range: 60.0,
};
/// The low beam lies on the road and falls off by 60 m; the high beam looks
/// down the road, and into the trees.
const LOW: [Aim; 2] = [
    NEAR,
    Aim {
        down: 5.5,
        wide: 22.0,
        candela: 6.5e7,
        range: 200.0,
    },
];
const HIGH: [Aim; 2] = [
    NEAR,
    Aim {
        down: 2.0,
        wide: 18.0,
        candela: 2.0e8,
        range: 300.0,
    },
];

/// How high the lights hang, m: well over the lamps, or they would only
/// graze the road and light all that stands on it far more than the road.
const RAISED: f32 = 5.0;

/// Hangs the lights on each new model of the car as it is shown, and has the
/// streetlights shine on it: on all but its own lamps.
pub fn mount(
    mut commands: Commands,
    player: Res<Player>,
    mut loaded: RemovedComponents<Loading>,
    bodies: Query<Entity, With<Body>>,
    children: Query<&Children>,
    surfaces: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>), Without<Lamp>>,
    plain: Res<Assets<StandardMaterial>>,
    mut takes: ResMut<Takes>,
) {
    let nose = player.spec.half_extents.y as f32;
    for body in bodies.iter_many(loaded.read()).flatten() {
        for surface in children.iter_descendants(body) {
            let Ok((name, material)) = surfaces.get(surface) else {
                continue;
            };
            // Under the roof none of it falls but on the dashboard.
            let inside = ["interior", "seat", "headliner"].map(|n| name.0.starts_with(n));
            let solid = |m: &StandardMaterial| m.alpha_mode == AlphaMode::Opaque && !m.unlit;
            if (!inside.contains(&true) || name.0 == "interior_dash")
                && plain.get(&material.0).is_some_and(solid)
            {
                takes.renew(&material.0);
                let mut surface = commands.entity(surface);
                surface.remove::<MeshMaterial3d<StandardMaterial>>();
                surface.insert(material.clone());
            }
        }
        for beam in 0..2 {
            commands.spawn((
                Beam(beam),
                SpotLight {
                    color: Color::srgb(1.0, 0.95, 0.86),
                    ..default()
                },
                Transform::from_xyz(0.0, RAISED, -nose - 0.3),
                Visibility::Hidden,
                ChildOf(body),
            ));
        }
    }
}

/// Aims the lights as the driver's switches say. By day they are lost in the
/// sun and are not drawn.
pub fn shine(
    switches: Res<Switches>,
    daytime: Res<Daytime>,
    mut beams: Query<(&Beam, &mut SpotLight, &mut Transform, &mut Visibility)>,
) {
    let dark = daytime.lamps();
    let on = switches.headlights && dark > 0.0;
    let aims = if switches.high_beams { &HIGH } else { &LOW };
    for (beam, mut light, mut at, mut visibility) in &mut beams {
        visibility.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !on {
            continue;
        }
        let aim = &aims[beam.0];
        light.intensity = aim.candela * dark * 4.0 * PI;
        light.range = aim.range;
        (light.inner_angle, light.outer_angle) = (0.0, aim.wide.to_radians());
        at.rotation = Quat::from_rotation_x(-aim.down.to_radians());
    }
}

/// Switches the headlights on as it gets dark and off as it gets light, as
/// cars do; in between the driver has the switch.
pub fn dusk(daytime: Res<Daytime>, mut switches: ResMut<Switches>, mut was: Local<bool>) {
    let dark = daytime.lamps() > 0.2;
    if dark != *was {
        *was = dark;
        switches.headlights = dark;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headlights_come_on_with_the_dusk_and_are_the_drivers_after() {
        let at = |height| Daytime {
            hour: 17.0,
            sun: Vec3::Y,
            height,
        };
        let mut app = App::new();
        app.init_resource::<Switches>()
            .insert_resource(at(20.0))
            .add_systems(Update, (dusk, shine).chain());
        let beam = app
            .world_mut()
            .spawn((Beam(1), SpotLight::default(), Visibility::Hidden))
            .id();
        let shines = |app: &mut App, height: f32| {
            app.insert_resource(at(height));
            app.update();
            *app.world().get::<Visibility>(beam).unwrap() != Visibility::Hidden
        };
        assert!(!shines(&mut app, 20.0));
        assert!(shines(&mut app, -6.0));
        let low = app.world().get::<SpotLight>(beam).unwrap().range;
        app.world_mut().resource_mut::<Switches>().high_beams = true;
        assert!(shines(&mut app, -20.0));
        assert!(app.world().get::<SpotLight>(beam).unwrap().range > low);
        // Switched off in the dark, they stay off until the next dusk.
        app.world_mut().resource_mut::<Switches>().headlights = false;
        assert!(!shines(&mut app, -20.0));
        assert!(!shines(&mut app, 20.0));
        assert!(shines(&mut app, -6.0));
    }
}
