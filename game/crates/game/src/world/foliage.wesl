// The shader of the trees and of what stands by the road (see thin.rs): the
// standard material, but from behind the car what hangs before the camera
// or stands between it and the car thins out, through a screen of dots, so
// that both the car and the road stay in sight. Shadows, mirrors and every
// other view have it whole. After dark it takes the light of the streetlights
// that stand near it.

import bevy_pbr::render::mesh_view_bindings::view;

@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

@if(!PREPASS_PIPELINE)
import pitstop_game::world::lamplight::{evening, place, shed};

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

// Whether it is left out at the fragment at `at` (camera/proof.rs works out
// the same).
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
    let first = textureLoad(lamp_map, vec2(0), 0);
    // How much of the lamps' light it takes: a pole or a sign as cars do
    // (see lamplit.wesl).
    var takes = mix(0.12, 1.0, smoothstep(-0.6, 1.0, pbr.N.y));
    var reach = 8.0;
    if thin.car.w == 0.0 {
        // By lamps and headlights the eye sees little color, and leaves by day
        // are drawn as light as the sun through them has them.
        let dark = evening(first);
        let gray = dot(pbr.material.base_color.rgb, vec3(0.3, 0.6, 0.1)) * vec3(1.05, 1.0, 0.8);
        // Bark lets no light through, and is by day as light as its walls.
        let left = select(0.13, 0.4, pbr.material.diffuse_transmission > 0.0);
        let leaf = mix(pbr.material.base_color.rgb, left * mix(pbr.material.base_color.rgb, gray, 0.6), dark);
        pbr.material.base_color = vec4(leaf, pbr.material.base_color.a);
        // Leaves let through some of what falls on them, whichever way they face.
        takes = 0.6;
        reach = 15.0;
    }
    let drawn = in.world_position.xyz;
    let at = place(first, drawn);
    let light = takes * shed(textureSampleLevel(lamp_map, lamp_sampler, at, 0.0), drawn.y, reach, drawn);
    pbr.material.emissive += vec4(pbr.material.base_color.rgb * light, 0.0);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
