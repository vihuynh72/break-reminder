// Cars, people and street furniture: the standard material, and the streetlights' light on it
// from the map that lamps.rs paints.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
};
import pitstop_game::world::lamplight::{place, shed};

@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

@if(BINDLESS)
import bevy_pbr::render::mesh_bindings::mesh;
@if(BINDLESS)
import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d};

@if(BINDLESS) {
struct Lamps {
    map: u32,
    tiled: u32,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage> lamps: array<Lamps>;
}
@else {
@group(constants::MATERIAL_BIND_GROUP) @binding(50) var lamp_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(51) var lamp_sampler: sampler;
}

// How high above a lamp's foot its light still falls on them, m.
const REACH: f32 = 8.0;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr = pbr_input_from_standard_material(in, is_front);
    pbr.material.base_color = alpha_discard(
        pbr.material.flags,
        pbr.material.alpha_cutoff,
        pbr.material.base_color,
    );
    // Where a pass before this one drew the scene's normals the engine takes
    // those: coarse ones, behind glass those of what is seen through it, and
    // none for the clear coat, which then veils the car in the sky's light.
    pbr.N = normalize(pbr.world_normal);
    pbr.clearcoat_N = pbr.N;
    let drawn = in.world_position.xyz;
@if(BINDLESS) {
    let own = lamps[mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu];
    let at = place(textureLoad(bindless_textures_2d[own.map], vec2(0), 0), drawn);
    let here = textureSampleLevel(bindless_textures_2d[own.map], bindless_samplers_filtering[own.tiled], at, 0.0);
}
@else {
    let at = place(textureLoad(lamp_map, vec2(0), 0), drawn);
    let here = textureSampleLevel(lamp_map, lamp_sampler, at, 0.0);
}
    // From above, so roofs and shoulders take the most of it, sides some,
    // and what faces down only what the road throws back.
    let takes = mix(0.12, 1.0, smoothstep(-0.6, 1.0, pbr.N.y));
    let light = takes * shed(here, drawn.y, REACH, drawn);
    pbr.material.emissive += vec4(pbr.material.base_color.rgb * light, 0.0);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
