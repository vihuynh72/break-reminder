//! Street trees and light poles, and the ground colors of a tile. Every
//! tree and pole shares a few meshes and materials, so Bevy draws each kind
//! as one instanced batch. Further than a few hundred meters away they are
//! too small to matter and are not drawn.

use super::landcover::{on_ground, Cover};
use super::{terrain, Palette};
use bevy::{camera::visibility::VisibilityRange, prelude::*};
use pitstop_map::tile::Tile;

/// The city's records list a few trees far taller than any street tree,
/// up to 585 m; they are drawn at this height, with crowns in proportion.
const TALLEST_TREE: f32 = 30.0;
const CROWN_PER_HEIGHT: f32 = 0.6;
/// How far from the camera trees and poles are drawn.
const TREES_SHOWN: f32 = 400.0;
const POLES_SHOWN: f32 = 250.0;

/// Trees as (base, height, crown width) and poles as (base, height), relative
/// to the tile corner, and the ground's vertex colors for the near and far
/// terrain meshes.
pub struct Props {
    trees: Vec<(Vec3, f32, f32)>,
    poles: Vec<(Vec3, f32)>,
    ground: [Vec<[f32; 4]>; 2],
}

impl Props {
    pub fn new(tile: &Tile, corner: bevy::math::DVec3) -> Self {
        let cover = Cover::new(tile, corner);
        let ground = [1, terrain::FAR_STEP].map(|step| {
            terrain::colors(&tile.terrain, corner, step, |p| on_ground(cover.color(p)))
        });
        Self {
            ground,
            trees: tile
                .trees
                .iter()
                .map(|t| {
                    let height = t.height.min(TALLEST_TREE);
                    let crown = t.crown.min(height * CROWN_PER_HEIGHT);
                    ((t.pos - corner).as_vec3(), height, crown)
                })
                .collect(),
            poles: tile
                .lights
                .iter()
                .map(|l| ((l.pos - corner).as_vec3(), l.height))
                .collect(),
        }
    }

    pub fn spawn(self, commands: &mut Commands, root: Entity, palette: &Palette) {
        let (terrain, ground) = (palette.terrain.clone(), self.ground);
        // After this frame's earlier commands, which spawn the terrain.
        commands.queue(move |world: &mut World| paint(world, root, &terrain, &ground));
        let mut part = |mesh: &Handle<Mesh>,
                        material: &Handle<StandardMaterial>,
                        at: Vec3,
                        scale: Vec3,
                        shown: f32| {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(at).with_scale(scale),
                VisibilityRange::abrupt(0.0, shown),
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
                TREES_SHOWN,
            );
            part(
                &palette.sphere,
                &palette.leaves,
                base + Vec3::Y * (height - crown * 0.45),
                Vec3::new(crown, crown * 0.9, crown),
                TREES_SHOWN,
            );
        }
        for (base, height) in self.poles {
            part(
                &palette.cylinder,
                &palette.metal,
                base + Vec3::Y * height / 2.0,
                Vec3::new(0.2, height, 0.2),
                POLES_SHOWN,
            );
            part(
                &palette.sphere,
                &palette.globe,
                base + Vec3::Y * (height + 0.25),
                Vec3::splat(0.6),
                POLES_SHOWN,
            );
        }
    }
}

/// Gives the terrain meshes under `root` the ground's colors, matching
/// each mesh by its vertex count.
// shortcut: the world module builds terrain before it reads the tile's
// buildings and ground cover, so the colors arrive here; pass the tile to
// `terrain::build` and paint them there instead.
fn paint(
    world: &mut World,
    root: Entity,
    terrain: &Handle<StandardMaterial>,
    ground: &[Vec<[f32; 4]>],
) {
    let Some(children) = world.get::<Children>(root) else {
        return;
    };
    let meshes: Vec<Handle<Mesh>> = children
        .iter()
        .filter(|&c| {
            world
                .get::<MeshMaterial3d<StandardMaterial>>(c)
                .is_some_and(|m| m.0 == *terrain)
        })
        .filter_map(|c| world.get::<Mesh3d>(c).map(|m| m.0.clone()))
        .collect();
    let mut assets = world.resource_mut::<Assets<Mesh>>();
    for handle in meshes {
        let Some(mut mesh) = assets.get_mut(&handle) else {
            continue;
        };
        let count = mesh.count_vertices();
        if let Some(colors) = ground.iter().find(|c| c.len() == count) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::DVec3;
    use pitstop_map::tile::{HeightGrid, Tree};

    #[test]
    fn implausible_trees_are_drawn_at_street_tree_size() {
        let tree = |height, crown| Tree {
            pos: DVec3::new(10.0, 20.0, 30.0),
            height,
            crown,
            kind: Default::default(),
        };
        let tile = Tile {
            tx: 0,
            tz: 0,
            terrain: HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![0.0; 4],
            },
            buildings: Vec::new(),
            trees: vec![tree(585.2, 351.1), tree(8.0, 4.8)],
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        };
        let props = Props::new(&tile, DVec3::ZERO);
        for (&(_, height, crown), (h, c)) in props.trees.iter().zip([(30.0, 18.0), (8.0, 4.8)]) {
            assert!((height - h).abs() < 1e-4 && (crown - c).abs() < 1e-4);
        }
    }
}
