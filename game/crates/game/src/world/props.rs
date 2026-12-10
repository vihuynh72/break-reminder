//! Street trees and light poles. Every one shares a few meshes and
//! materials, so Bevy draws each kind as one instanced batch.

use super::Palette;
use bevy::prelude::*;
use pitstop_map::tile::Tile;

/// Trees as (base, height, crown width) and poles as (base, height), relative
/// to the tile corner.
#[derive(Default)]
pub struct Props {
    trees: Vec<(Vec3, f32, f32)>,
    poles: Vec<(Vec3, f32)>,
}

impl Props {
    pub fn new(tile: &Tile, corner: bevy::math::DVec3) -> Self {
        Self {
            trees: tile
                .trees
                .iter()
                .map(|t| ((t.pos - corner).as_vec3(), t.height, t.crown))
                .collect(),
            poles: tile
                .lights
                .iter()
                .map(|l| ((l.pos - corner).as_vec3(), l.height))
                .collect(),
        }
    }

    pub fn spawn(self, commands: &mut Commands, root: Entity, palette: &Palette) {
        let mut part =
            |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, at: Vec3, scale: Vec3| {
                commands.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(at).with_scale(scale),
                    ChildOf(root),
                ));
            };
        for (base, height, crown) in self.trees {
            let trunk = height * 0.5;
            part(
                &palette.cylinder,
                &palette.bark,
                base + Vec3::Y * trunk / 2.0,
                Vec3::new(0.3, trunk, 0.3),
            );
            part(
                &palette.sphere,
                &palette.leaves,
                base + Vec3::Y * (height - crown * 0.45),
                Vec3::new(crown, crown * 0.9, crown),
            );
        }
        for (base, height) in self.poles {
            part(
                &palette.cylinder,
                &palette.metal,
                base + Vec3::Y * height / 2.0,
                Vec3::new(0.2, height, 0.2),
            );
            part(
                &palette.sphere,
                &palette.globe,
                base + Vec3::Y * (height + 0.25),
                Vec3::splat(0.6),
            );
        }
    }
}
