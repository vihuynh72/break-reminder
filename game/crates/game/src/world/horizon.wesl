// The hills on the horizon (see horizon.rs): dry grass and dark woods where
// they really grow, lit by the sun and sky like all else, in a haze that lies
// in the valley and leaves the ridges standing out of it. The sky's own blue
// over the miles is laid on top by the engine.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{fog, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_fog, apply_pbr_lighting, main_pass_post_lighting_processing},
};

// Red and green: the slope east and south; blue: the share of the ground
// under trees and brush (assets/horizon/build.py).
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var relief: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var relief_sampler: sampler;

// The picture's side, m, and its north-west corner in the world.
const SIDE: f32 = 92160.0;
const CORNER: vec2<f32> = vec2(-48780.0, -46080.0);

const GRASS: vec3<f32> = vec3(0.23, 0.18, 0.085);
const OAK: vec3<f32> = vec3(0.045, 0.055, 0.028);
const CONIFER: vec3<f32> = vec3(0.022, 0.036, 0.022);
// The plain ground beyond the loaded streets, as sky.rs has it.
const TOWN: vec3<f32> = vec3(0.147, 0.147, 0.119);

// The haze lies on the valley floor, up to this height, and thins to a third
// over each HAZE above it, m.
const FLOOR: f32 = 40.0;
const HAZE: f32 = 35.0;

fn rnd(i: vec2<i32>) -> f32 {
    let s = ((bitcast<u32>(i.x) * 73856093u) ^ (bitcast<u32>(i.y) * 19349663u)) * 747796405u + 2891336453u;
    let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return f32(((w >> 22u) ^ w) >> 8u) / 16777216.0;
}

// Smooth noise in [0, 1] over cells `size` meters across, gone to its middle
// where a pixel, `pix` meters across, is as large as a cell.
fn noise(p: vec2<f32>, size: f32, pix: f32) -> f32 {
    let i = vec2<i32>(floor(p / size));
    let f = fract(p / size);
    let u = f * f * (3.0 - 2.0 * f);
    let n = mix(
        mix(rnd(i), rnd(i + vec2(1, 0)), u.x),
        mix(rnd(i + vec2(0, 1)), rnd(i + vec2(1, 1)), u.x),
        u.y,
    );
    return mix(n, 0.5, smoothstep(0.3, 1.0, pix / size));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, front);
    let p = in.uv * SIDE;
    let pix = max(length(dpdx(p)), length(dpdy(p)));
    let land = textureSample(relief, relief_sampler, in.uv);
    // What stands on a summit has its own color; the land's holds none.
    if in.color.a == 0.0 {
        let slope = (land.rg - 128.0 / 255.0) * (255.0 / 127.0);
        pbr.N = normalize(vec3(-slope.x, 1.0, -slope.y));
        // Trees stand in clumps, closer where more of the ground is theirs.
        let clumps = 0.4 * noise(p, 160.0, pix) + 0.35 * noise(p, 70.0, pix) + 0.25 * noise(p, 31.0, pix);
        let woods = mix(land.b, saturate((land.b - clumps) * 5.0 + 0.5), 1.0 - smoothstep(20.0, 120.0, pix));
        // Redwood and fir over the valley's south-west side, oak elsewhere.
        let at = p + CORNER;
        let tree = mix(OAK, CONIFER, smoothstep(5000.0, 12000.0, dot(at, vec2(-0.7, 0.7))));
        let dry = GRASS * (0.8 + 0.4 * noise(p, 900.0, pix));
        let town = smoothstep(160.0, 90.0, in.world_position.y) * smoothstep(0.2, 0.08, length(slope));
        pbr.material.base_color = vec4(mix(mix(dry, tree, woods), TOWN, town), 1.0);
    }
    pbr.diffuse_occlusion = vec3(1.0);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    // Of the way to a ridge only the part in the haze counts, so the foot of
    // a hill goes into it just as the plain ground there does.
    let way = in.world_position.xyz - view.world_position.xyz;
    let ends = max(vec2(view.world_position.y, in.world_position.y) - FLOOR, vec2(0.0)) / HAZE;
    let thin = exp(-ends);
    let rise = ends.y - ends.x;
    let thick = select((thin.x - thin.y) / rise, thin.x, abs(rise) < 0.01);
    out.color = apply_fog(fog, out.color, view.world_position.xyz + way * thick, view.world_position.xyz, in.position.xy);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
