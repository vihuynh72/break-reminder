//! The car's paint. The catalogue gives the colors to choose from; the
//! finish is a rule here that holds for any color, and replaces the model's
//! own.
//!
//! The city's fill light lights the shade from every side at once, and a
//! paint's reflection of it is the same white veil from every angle, which
//! turned the red flat salmon. A base coat this low in reflectance takes
//! almost none of that veil, so its color stays deep in shade, while the sun
//! still leaves a highlight on it. A full clear coat turned the paint pink
//! again with the sky's reflection, so it is a thin, smooth one: a glint of
//! the sky where it lines up, not a sheen over the whole car.

use super::Player;
use bevy::{gltf::GltfMaterialName, prelude::*, world_serialization::WorldInstanceReady};

/// The base coat: reflectance (0.5 is any plain dielectric; under 0.35 the
/// renderer fades the fill light's reflection out) and how rough it is.
const BASE_REFLECTANCE: f32 = 0.15;
const BASE_ROUGHNESS: f32 = 0.3;
/// The clear coat: how much of it, and how rough.
const COAT: f32 = 0.12;
const COAT_ROUGHNESS: f32 = 0.03;

/// Gives a paint material its finish, whatever its color.
pub fn finish(paint: &mut StandardMaterial) {
    paint.reflectance = BASE_REFLECTANCE;
    paint.perceptual_roughness = BASE_ROUGHNESS;
    paint.metallic = 0.0;
    paint.clearcoat = COAT;
    paint.clearcoat_perceptual_roughness = COAT_ROUGHNESS;
}

/// Paints the model in the player's chosen color, which every painted part
/// shares, and finishes it.
pub fn tag(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    surfaces: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    player: Res<Player>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let paint = children
        .iter_descendants(ready.entity)
        .find_map(|e| surfaces.get(e).ok().filter(|(name, _)| name.0 == "paint"));
    if let Some(mut paint) = paint.and_then(|(_, m)| materials.get_mut(&m.0)) {
        let chosen = &player.entry.paints[player.paint].color;
        match Srgba::hex(chosen) {
            Ok(color) => paint.base_color = color.into(),
            Err(err) => error!("the paint {chosen}: {err}"),
        }
        finish(&mut paint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_coat_takes_little_of_the_fill_lights_reflection() {
        // The renderer scales the fill light's reflection by 50 times the
        // reflectance head-on, so a paint below 0.02 there fades it out.
        let head_on = 0.16 * BASE_REFLECTANCE * BASE_REFLECTANCE;
        assert!(head_on * 50.0 < 0.2, "{head_on}");
        assert!(COAT < 0.2 && COAT_ROUGHNESS < BASE_ROUGHNESS);
    }
}
