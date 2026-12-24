// The player's car and people: the standard material, with what the car's
// smooth surfaces give back (shine.wesl), and the streetlights' light on it
// from the map that lamps.rs paints.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_functions::{get_tag, get_world_from_local},
    mesh_view_bindings::lights,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
};
import pitstop_game::traffic_view::shine::{
    BASE_REFLECTANCE, BASE_ROUGHNESS, FLAKE, MATTE, aloft, fill, lamp, shine, street, under_coat,
};
import pitstop_game::world::lamplight::{evening, place, shed};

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
// The bit in the tag that says a mesh is on the outside of the player's car,
// as in paint.rs; below it is how high the part's own origin is over the
// car's, mm.
const OUTSIDE: u32 = 1u << 16u;
// The light on the player's car after dark even between two lamps, beside the
// 1.8 right under one, so that it is never lost.
const KEY: f32 = 0.25;
// How bright red, green and blue look.
const LUMA: vec3<f32> = vec3(0.2126, 0.7152, 0.0722);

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
    let car = get_world_from_local(in.instance_index);
    let tag = get_tag(in.instance_index);
    let outside = (tag & OUTSIDE) != 0u;
    let high = max(drawn.y - car[3].y + 0.001 * f32(tag & (OUTSIDE - 1u)), 0.1);
    let r = reflect(-pbr.V, pbr.N);
    // Derivatives only in uniform control flow, so here.
    let soft = length(fwidth(r));
@if(BINDLESS) {
    let own = lamps[mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu];
    let first = textureLoad(bindless_textures_2d[own.map], vec2(0), 0);
    let here = textureSampleLevel(bindless_textures_2d[own.map], bindless_samplers_filtering[own.tiled], place(first, drawn), 0.0);
    let over = textureSampleLevel(bindless_textures_2d[own.map], bindless_samplers_filtering[own.tiled], place(first, aloft(drawn, high, r)), 0.0).r;
}
@else {
    let first = textureLoad(lamp_map, vec2(0), 0);
    let here = textureSampleLevel(lamp_map, lamp_sampler, place(first, drawn), 0.0);
    let over = textureSampleLevel(lamp_map, lamp_sampler, place(first, aloft(drawn, high, r)), 0.0).r;
}
    // Only paint has a coat, and its metal is its share of flake (see paint.rs).
    let paint = pbr.material.clearcoat > 0.0;
    if paint {
        pbr.material.perceptual_roughness = BASE_ROUGHNESS;
        pbr.material.reflectance = vec3(BASE_REFLECTANCE);
        let color = under_coat(pbr.material.base_color.rgb, pbr.material.metallic);
        pbr.material.base_color = vec4(color, 1.0);
        pbr.material.metallic *= FLAKE;
        // Ambient occlusion would be grain on it; its own shade is baked in.
        pbr.diffuse_occlusion = vec3(fill(pbr.N.y, high));
    }
    // From above, so roofs and shoulders take the most of it, sides some,
    // and what faces down only what the road throws back.
    let takes = mix(0.12, 1.0, smoothstep(-0.6, 1.0, pbr.N.y));
    var light = takes * shed(here, drawn.y, REACH, drawn);
    let dark = evening(first);
    if outside {
        // The player's car keeps its own color under every lamp: white light
        // falls on it, as much as theirs, which shows in what it gives back.
        light = vec3(dot(light, LUMA) + KEY * takes * dark);
        let city = lights.ambient_color.rgb;
        pbr.diffuse_occlusion *= mix(vec3(1.0), dot(city, LUMA) / max(city, vec3(1e-3)), dark);
    }
    // Bare metal shows the lamps in what it gives back, and little of their
    // light beside: lit like paint, wheels would be white at night.
    let dull = select(1.0 - 0.65 * pbr.material.metallic, 1.0, paint);
    pbr.material.emissive += vec4(pbr.material.base_color.rgb * light * dull, 0.0);

    let rough = pbr.material.perceptual_roughness;
    var given = vec3(0.0);
    // The roof keeps the street and its lamps from the cabin.
    if outside && (paint || rough < MATTE.y) {
        // The shade baked into the vertices, which bare metal's own color has.
        var bare = 1.0;
@if(VERTEX_COLORS)
        bare = select(mix(in.color.g, 1.0, pbr.material.metallic), in.color.g, paint);
        let wide = max(soft, select(rough * rough, 0.0, paint));
        var seen = street(drawn.xz, high, r, normalize(car[0].xz), wide, dark);
        seen.light += lamp(over, r, dark);
        given = shine(&pbr, seen, bare);
    }
    let lit = apply_pbr_lighting(pbr);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, vec4(lit.rgb + given, lit.a));
    return out;
}
