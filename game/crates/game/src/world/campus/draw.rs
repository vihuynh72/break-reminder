//! Draws what stands on the campus many times over, one mesh a kind, and
//! the chain link of its fences.

use crate::world::materials::add_mips;
use crate::world::props::{Band, CampusObject};
use crate::world::{sky::Graphics, IntoMesh, Palette, Part};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use pitstop_landmarks::campus::objects::{model, Model, Placed, MODELS};

/// How far from the camera it shows, as the street's props of its size.
fn band(model: Model) -> Band {
    match model {
        Model::Lantern | Model::BlueLantern | Model::Globe => Band::Pole,
        // Tall and bright enough to be missed from across a lawn.
        Model::Phone | Model::Pylon | Model::Patio | Model::SeatWall => Band::Large,
        _ => Band::Small,
    }
}

/// Spawns `placed` under the tile's `root` once its meshes exist.
pub fn spawn(placed: Vec<Placed>, commands: &mut Commands, root: Entity, palette: &Palette) {
    if placed.is_empty() {
        return;
    }
    let material = palette.material(Part::Detail);
    commands.queue(move |world: &mut World| {
        let meshes = Meshes::get(world);
        let q = world.resource::<Graphics>().0;
        let parts: Vec<_> = placed
            .into_iter()
            .map(|p| {
                let k = MODELS.iter().position(|&m| m == p.model).unwrap_or(0);
                let band = band(p.model);
                (
                    Mesh3d(meshes.0[k].clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(p.at)
                        .with_rotation(Quat::from_rotation_y(-(p.facing.to_radians() as f32))),
                    (band, band.range(q), CampusObject),
                    ChildOf(root),
                )
            })
            .collect();
        world.spawn_batch(parts);
    });
}

/// For `firsts`: an object on each stand, drawn as they all are, every
/// model's mesh being made the same way.
pub fn sample(world: &mut World, stands: [Entity; 2]) -> bool {
    let material = world.resource::<Palette>().material(Part::Detail);
    let mesh = Meshes::get(world).0[0].clone();
    let band = band(MODELS[0]);
    let range = band.range(world.resource::<Graphics>().0);
    for stand in stands {
        let object = (Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()));
        world.spawn((object, range.clone(), ChildOf(stand)));
    }
    true
}

/// One mesh per model, in the order of [`MODELS`].
#[derive(Resource, Clone)]
struct Meshes(Vec<Handle<Mesh>>);

impl Meshes {
    fn get(world: &mut World) -> Meshes {
        if let Some(meshes) = world.get_resource::<Meshes>() {
            return meshes.clone();
        }
        let mut assets = world.resource_mut::<Assets<Mesh>>();
        let meshes = Meshes(
            MODELS
                .iter()
                .map(|&m| assets.add(model(m).into_mesh().expect("every model has triangles")))
                .collect(),
        );
        world.insert_resource(meshes.clone());
        meshes
    }
}

/// The chain link's picture: one diamond of galvanized wire on nothing,
/// its smaller levels fading to the wire's share of a diamond, so from
/// afar the fence is a light grey haze.
pub fn chain_link() -> Image {
    const SIZE: usize = 32;
    let mut data = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (u, v) = (
                (x as f32 + 0.5) / SIZE as f32,
                (y as f32 + 0.5) / SIZE as f32,
            );
            // Two wires across the cell's diagonals.
            let d = (u + v - 1.0).abs().min((u - v).abs()) * SIZE as f32;
            let wire = (1.5 - d).clamp(0.0, 1.0);
            data.extend([150, 154, 156, (wire * 230.0) as u8]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: SIZE as u32,
            height: SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    add_mips(&mut image);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: 8,
        ..ImageSamplerDescriptor::linear()
    });
    image
}
