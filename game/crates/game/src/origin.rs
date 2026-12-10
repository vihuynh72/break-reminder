//! World positions are 64-bit. Drawing uses 32-bit transforms relative to a
//! render origin that follows the camera's tile, so precision never degrades
//! far from the world origin.

use bevy::{math::DVec3, prelude::*};
use pitstop_map::tile::{tile_of, TILE_SIZE};

/// The 64-bit world position of a root entity. Its `Transform` translation
/// is kept at this minus the render origin.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldPos(pub DVec3);

/// The entity whose tile the render origin follows.
#[derive(Component)]
pub struct OriginFocus;

/// The world position drawn at zero: the north-west corner of the focus's tile.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct RenderOrigin(pub DVec3);

pub struct OriginPlugin;

impl Plugin for OriginPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RenderOrigin>().add_systems(
            PostUpdate,
            (snap, place)
                .chain()
                .before(bevy::transform::TransformSystems::Propagate),
        );
    }
}

fn snap(focus: Query<&WorldPos, With<OriginFocus>>, mut origin: ResMut<RenderOrigin>) {
    if let Ok(pos) = focus.single() {
        let (tx, tz) = tile_of(pos.0.x, pos.0.z);
        let corner = DVec3::new(f64::from(tx), 0.0, f64::from(tz)) * TILE_SIZE;
        origin.set_if_neq(RenderOrigin(corner));
    }
}

fn place(origin: Res<RenderOrigin>, mut query: Query<(Ref<WorldPos>, &mut Transform)>) {
    for (pos, mut transform) in &mut query {
        if origin.is_changed() || pos.is_changed() {
            transform.translation = (pos.0 - origin.0).as_vec3();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_shift_keeps_relative_positions() {
        let mut app = App::new();
        app.add_plugins(OriginPlugin);
        let far = DVec3::new(100_000.3, 26.0, -70_000.7);
        let offset = DVec3::new(3.217, -1.1, 7.643);
        let camera = app
            .world_mut()
            .spawn((WorldPos(far), Transform::default(), OriginFocus))
            .id();
        let car = app
            .world_mut()
            .spawn((WorldPos(far + offset), Transform::default()))
            .id();
        let error = |app: &App| {
            let at = |e| app.world().get::<Transform>(e).unwrap().translation;
            ((at(car) - at(camera)).as_dvec3() - offset).length()
        };

        app.update();
        let before = *app.world().resource::<RenderOrigin>();
        assert!(error(&app) < 1e-3);

        // Both move 700 m east, into the next tile.
        for (entity, pos) in [(camera, far), (car, far + offset)] {
            app.world_mut().get_mut::<WorldPos>(entity).unwrap().0 = pos + DVec3::X * 700.0;
        }
        app.update();
        assert_ne!(*app.world().resource::<RenderOrigin>(), before);
        assert!(error(&app) < 1e-3);
    }
}
