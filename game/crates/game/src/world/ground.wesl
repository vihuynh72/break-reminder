// The ground shader: the terrain (see ground.rs for what its vertices
// carry). Photographed surfaces are laid in world meters and sampled twice,
// turned and scaled apart, so they never show a repeat. Lines thinner than
// a pixel fade to their share of it, so the distance stays calm.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@if(SCREEN_SPACE_AMBIENT_OCCLUSION)
import bevy_pbr::render::mesh_view_bindings::{view, screen_space_ambient_occlusion_texture};
@if(SCREEN_SPACE_AMBIENT_OCCLUSION)
import bevy_pbr::render::pbr_lighting::perceptualRoughnessToRoughness;
@if(SCREEN_SPACE_AMBIENT_OCCLUSION)
import bevy_pbr::ssao::utils::ssao_multibounce;

// x, z: the render origin wrapped to PERIOD; y: the mesh (0 terrain, 1 road,
// 2 paint); w: 1 for the second sample that hides tiling.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> settings: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var color_tex: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var tex_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var surface_tex: texture_2d_array<f32>;

// Every pattern repeats after this many meters (ground.rs).
const PERIOD: f32 = 4096.0;

// Layers of the texture arrays, and the meters each covers on the ground;
// each size divides PERIOD, so the textures keep their place too.
const ASPHALT: i32 = 0;
const CONCRETE: i32 = 1;
const PAVERS: i32 = 2;
const GRASS: i32 = 3;
const SOIL: i32 = 4;
const GRAVEL: i32 = 5;
const ASPHALT_M: f32 = 1.6;
const CONCRETE_M: f32 = 2.0;
const PAVERS_M: f32 = 2.0;
const GRASS_M: f32 = 1.6;
const SOIL_M: f32 = 1.28;
const GRAVEL_M: f32 = 1.6;


struct Look {
    albedo: vec3<f32>,
    // The normal's tilt in the texture's frame: x along u, y toward the
    // top of the image (OpenGL), as normal maps give it.
    n: vec2<f32>,
    rough: f32,
    metal: f32,
}

fn blend(a: Look, b: Look, t: f32) -> Look {
    return Look(mix(a.albedo, b.albedo, t), mix(a.n, b.n, t), mix(a.rough, b.rough, t), mix(a.metal, b.metal, t));
}

fn pcg(x: u32) -> u32 {
    let s = x * 747796405u + 2891336453u;
    let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return (w >> 22u) ^ w;
}

// A number in [0, 1) from a seed.
fn rnd(seed: u32) -> f32 {
    return f32(pcg(seed) >> 8u) / 16777216.0;
}

fn cell_rnd(i: vec2<i32>, seed: u32) -> f32 {
    return rnd((bitcast<u32>(i.x) * 73856093u) ^ (bitcast<u32>(i.y) * 19349663u) ^ (seed * 83492791u));
}

// Smooth value noise in [0, 1] over cells `size` meters across.
fn noise(p: vec2<f32>, size: f32, seed: u32) -> f32 {
    let n = i32(round(PERIOD / size));
    let x = p / size;
    let i = vec2<i32>(floor(x));
    let f = x - floor(x);
    let u = f * f * (3.0 - 2.0 * f);
    let w = vec2(n, n);
    let a = cell_rnd(((i % w) + w) % w, seed);
    let b = cell_rnd(((i + vec2(1, 0)) % w + w) % w, seed);
    let c = cell_rnd(((i + vec2(0, 1)) % w + w) % w, seed);
    let d = cell_rnd(((i + vec2(1, 1)) % w + w) % w, seed);
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

// How much of a pixel `pix` meters across a line `width` meters wide covers,
// `d` meters from its middle.
fn line(d: f32, width: f32, pix: f32) -> f32 {
    let p = max(pix, 1e-4);
    let inside = clamp((width * 0.5 - d) / p + 0.5, 0.0, 1.0);
    return inside * min(1.0, width / p);
}

// One layer at p (meters in the mapping's plane, with its derivatives dx
// and dy), `size` meters a tile. A second sample, turned by an angle whose
// cosine and sine are 4/5 and 3/5 and 1.6 times larger, takes over where
// its own detail stands out, so neither tile's repeat shows.
fn tex(layer: i32, p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, size: f32) -> Look {
    let q = p / size;
    let c = textureSampleGrad(color_tex, tex_sampler, q, layer, dx / size, dy / size);
    let s = textureSampleGrad(surface_tex, tex_sampler, q, layer, dx / size, dy / size);
    var look = Look(c.rgb, s.rg * 2.0 - 1.0, s.b, 0.0);
    if settings.w > 0.5 {
        let turn = mat2x2<f32>(0.8, 0.6, -0.6, 0.8) * (1.0 / 1.6);
        let q2 = turn * q + vec2(0.37, 0.61);
        let c2 = textureSampleGrad(color_tex, tex_sampler, q2, layer, turn * dx / size, turn * dy / size);
        let s2 = textureSampleGrad(surface_tex, tex_sampler, q2, layer, turn * dx / size, turn * dy / size);
        let n2 = s2.rg * 2.0 - 1.0;
        // Its tilt turned back into the first sample's frame.
        let back = vec2(0.8 * n2.x + 0.6 * n2.y, -0.6 * n2.x + 0.8 * n2.y);
        let pick = smoothstep(-0.12, 0.12, luma(c2.rgb) - luma(c.rgb) + (noise(p, 4.0, 77u) - 0.5) * 0.5);
        look = blend(look, Look(c2.rgb, back, s2.b, 0.0), pick);
    }
    return look;
}

// Old asphalt is lighter and greyer; new is near black.
fn aged(albedo: vec3<f32>, age: f32) -> vec3<f32> {
    let tone = mix(0.5, 1.05, age);
    return mix(albedo, vec3(luma(albedo)), 0.5 * age) * tone;
}

// Ground off the streets, from the shares its vertex holds.
fn terrain(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, shares: vec4<f32>, uv: vec2<f32>, uvw: vec2<f32>) -> Look {
    let dry = clamp(uv.x, 0.0, 1.0);
    // Noise sharpens the soft shares into ragged edges.
    let h = vec4(noise(p, 2.0, 71u), noise(p, 2.0, 72u), noise(p, 4.0, 73u), noise(p, 4.0, 74u)) - 0.5;
    let water = max(0.0, 1.0 - dot(shares, vec4(1.0)));
    var w = max(shares + h * 0.5 * shares * (1.0 - shares) * 4.0, vec4(0.0));
    w = w * w * w;
    let sum = dot(w, vec4(1.0)) + 1e-4;
    w = w / sum * (1.0 - water);
    var look = Look(vec3(0.0), vec2(0.0), 0.0, 0.0);
    if w.x > 0.01 {
        var g = tex(GRASS, p, dx, dy, GRASS_M);
        // Lawns are never one green: thin and lush patches, shade and sun.
        g.albedo *= 0.75 + 0.45 * noise(p, 16.0, 70u) * (0.7 + 0.3 * noise(p, 4.0, 69u));
        let gold = vec3(luma(g.albedo)) * vec3(1.45, 1.15, 0.55);
        g.albedo = mix(g.albedo, gold, dry * (0.6 + 0.4 * noise(p, 8.0, 75u)));
        look.albedo += g.albedo * w.x;
        look.n += g.n * w.x;
        look.rough += g.rough * w.x;
    }
    if w.y > 0.01 {
        let s = tex(SOIL, p, dx, dy, SOIL_M);
        look.albedo += s.albedo * w.y;
        look.n += s.n * w.y;
        look.rough += s.rough * w.y;
    }
    if w.z > 0.01 {
        var c: Look;
        if uv.y > 0.5 {
            c = tex(PAVERS, p, dx, dy, PAVERS_M);
        } else {
            c = tex(CONCRETE, p, dx, dy, CONCRETE_M);
            c.albedo *= 0.85 + 0.25 * noise(p, 8.0, 76u);
        }
        look.albedo += c.albedo * w.z;
        look.n += c.n * w.z;
        look.rough += c.rough * w.z;
    }
    if w.w > 0.01 {
        var a = tex(ASPHALT, p, dx, dy, ASPHALT_M);
        a.albedo = aged(a.albedo, 0.7) * (0.85 + 0.3 * noise(p, 16.0, 77u));
        look.albedo += a.albedo * w.w;
        look.n += a.n * w.w;
        look.rough += a.rough * w.w;
    }
    if water > 0.0 {
        // Still water: dark, glossy, stirred a little by the wind.
        let ripple = vec2(noise(p, 0.5, 81u), noise(p + 0.25, 0.5, 82u)) - 0.5;
        look.albedo += vec3(0.02, 0.032, 0.03) * water;
        look.n += ripple * 0.15 * water;
        look.rough += 0.06 * water;
    }
    return look;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    // Where on the ground, the same whichever tile the origin is at.
    let world = in.world_position.xyz + vec3(settings.x, 0.0, settings.z);
    let flat = world.xz;
    // Derivatives only in uniform control flow, so here.
    let fdx = dpdx(flat);
    let fdy = dpdy(flat);
    // How far uv changes across a pixel.
    let uvw = fwidth(in.uv);
    let N = pbr.world_normal;
    // The frame the normal maps tilt in: x and z across the ground.
    let t = normalize(vec3(1.0, 0.0, 0.0) - N * N.x);
    let b = normalize(vec3(0.0, 0.0, 1.0) - N * N.z);
    let look = terrain(flat, fdx, fdy, in.color, in.uv, uvw);
    let n = clamp(look.n, vec2(-0.9), vec2(0.9));
    pbr.N = normalize(t * n.x - b * n.y + N * sqrt(max(1.0 - dot(n, n), 0.05)));
    pbr.material.base_color = vec4(look.albedo, 1.0);
    pbr.material.perceptual_roughness = clamp(look.rough, 0.06, 1.0);
    pbr.material.metallic = look.metal;
    // Bevy works the ambient occlusion out from the base color times the
    // vertex color, which here holds numbers, not a color. Work it out
    // again from the color drawn.
@if(SCREEN_SPACE_AMBIENT_OCCLUSION) {
        let at = vec2<i32>(in.position.xy - view.viewport.xy);
        let ssao = textureLoad(screen_space_ambient_occlusion_texture, at, 0i).r;
        pbr.diffuse_occlusion = min(vec3(1.0), ssao_multibounce(ssao, look.albedo));
        let roughness = perceptualRoughnessToRoughness(pbr.material.perceptual_roughness);
        let n_dot_v = max(dot(pbr.N, pbr.V), 0.0001);
        pbr.specular_occlusion = saturate(pow(n_dot_v + ssao, exp2(-16.0 * roughness - 1.0)) - 1.0 + ssao);
}
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
