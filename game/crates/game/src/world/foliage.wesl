// The trees' shader: the standard material, but from behind the car a tree
// that hangs before the camera or stands between it and the car thins out,
// through a screen of dots, so that both the car and the road stay in sight.
// Shadows, mirrors and every other view have the tree whole. After dark the
// crowns take the light of the streetlights that stand among them.

import bevy_pbr::render::mesh_view_bindings::view;

@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

@if(!PREPASS_PIPELINE)
import pitstop_game::world::lamplight::{place, shed};

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io as prepass_io,
    render::pbr_prepass_functions::prepass_sample_color_and_alpha_discard,
};
@else
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
};

// See trees.rs.
struct Thin {
    off: vec4<f32>,
    car: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> thin: Thin;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var lamp_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var lamp_sampler: sampler;

// Whether the tree is left out at the fragment at `at` (camera/proof.rs
// works out the same).
fn thinned(at: vec4<f32>) -> bool {
    let lens = view.clip_from_view;
    let off = lens[3][2] / at.z;
    // A sun's view has no perspective.
    if lens[3][3] != 0.0 || abs(lens[3][2] - thin.off.x) > 0.001 || off > thin.off.w {
        return false;
    }
    let across = (at.xy - view.viewport.xy) / view.viewport.zw * 2.0 - 1.0;
    let slope = vec2(across.x, -across.y) / vec2(lens[0][0], lens[1][1]);
    let aside = smoothstep(0.7, 1.0, distance(slope, thin.car.xy) / thin.car.z);
    let past = smoothstep(thin.off.w - 1.0, thin.off.w, off);
    let left = smoothstep(thin.off.y, thin.off.z, off) * max(aside, past);
    return left <= fract(52.9829189 * fract(dot(floor(at.xy), vec2(0.06711056, 0.00583715))));
}

@if(PREPASS_PIPELINE && PREPASS_FRAGMENT)
@fragment
fn fragment(in: prepass_io::VertexOutput) -> prepass_io::FragmentOutput {
    if thinned(in.position) {
        discard;
    }
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    prepass_sample_color_and_alpha_discard(in);
    var out: prepass_io::FragmentOutput;
@if(NORMAL_PREPASS)
    out.normal = vec4(in.world_normal * 0.5 + 0.5, 1.0);
    return out;
}

@if(PREPASS_PIPELINE && !PREPASS_FRAGMENT)
@fragment
fn fragment(in: prepass_io::VertexOutput) {
    if thinned(in.position) {
        discard;
    }
    prepass_sample_color_and_alpha_discard(in);
}

@if(!PREPASS_PIPELINE)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    if thinned(in.position) {
        discard;
    }
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr = pbr_input_from_standard_material(in, is_front);
    pbr.material.base_color = alpha_discard(
        pbr.material.flags,
        pbr.material.alpha_cutoff,
        pbr.material.base_color,
    );
    // Leaves let through some of what falls on them, whichever way they face.
    let drawn = in.world_position.xyz;
    let at = place(textureLoad(lamp_map, vec2(0), 0), drawn);
    let light = 0.25 * shed(textureSampleLevel(lamp_map, lamp_sampler, at, 0.0), drawn.y, 15.0, drawn);
    pbr.material.emissive += vec4(pbr.material.base_color.rgb * light, 0.0);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
