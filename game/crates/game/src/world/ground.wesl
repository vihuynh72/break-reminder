// The ground shader: terrain, roads and walks, and the paint on them (see
// ground.rs for what each mesh's vertices carry). Photographed surfaces are
// laid in world meters and sampled twice, turned and scaled apart, so they
// never show a repeat; the wear, patches, joints and stains of a real
// street are worked out here per pixel. Lines thinner than a pixel fade to
// their share of it, so the distance stays calm.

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

// Road surfaces, numbered as in ground.rs.
const S_ASPHALT: u32 = 0u;
const S_GUTTER: u32 = 1u;
const S_CURB: u32 = 2u;
const S_WALK: u32 = 3u;
const S_STRIP: u32 = 4u;

// A drive lane's wheels run this far either side of its middle; a vertex
// further than NO_LANE from any lane's middle has none.
const WHEEL: f32 = 0.85;
const NO_LANE: f32 = 50.0;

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

// Asphalt of a street: `lane` meters from the nearest drive lane's middle,
// `q` in the street's meters (right of its middle, along it), `age` 0 to 1,
// `len` meters long, `stops` which ends traffic stops at.
fn asphalt(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, lane: f32, q: vec2<f32>, age: f32, len: f32, stops: u32, pix: f32) -> Look {
    var look = tex(ASPHALT, p, dx, dy, ASPHALT_M);
    // Resurfaced in patches and stained over years.
    let big = noise(p, 32.0, 1u);
    let mid = noise(p, 8.0, 2u);
    look.albedo = aged(look.albedo, age) * (0.88 + 0.24 * big) * (0.93 + 0.14 * mid);

    if lane < NO_LANE {
        // Tires polish the wheel paths lighter and smoother, so they catch
        // the sun.
        let track = exp(-pow((lane - WHEEL) / 0.32, 2.0));
        look.albedo *= 1.0 + 0.07 * track * (0.4 + age);
        look.rough -= 0.14 * track;
        // Oil drips between the wheels, thickest where cars wait.
        var to_end = 1e4;
        if (stops & 1u) != 0u {
            to_end = min(to_end, q.y);
        }
        if (stops & 2u) != 0u {
            to_end = min(to_end, len - q.y);
        }
        let waiting = 1.0 - smoothstep(3.0, 28.0, to_end);
        let middle = exp(-pow(lane / (0.32 + 0.15 * waiting), 2.0));
        let drips = noise(p, 0.5, 3u) * 0.6 + noise(p, 2.0, 4u) * 0.4;
        let oil = middle * smoothstep(0.35, 0.75, drips + 0.3 * waiting) * (0.15 + 0.85 * waiting);
        look.albedo *= 1.0 - 0.5 * oil;
        look.rough -= 0.3 * oil;
    }

    return look;
}

// The concrete gutter pan, `x` meters out from the asphalt toward the curb.
fn gutter(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, x: f32, s: f32, age: f32, len: f32, stops: u32, w: vec2<f32>) -> Look {
    var look = tex(CONCRETE, p, dx, dy, CONCRETE_M);
    look.albedo *= 0.8 + 0.25 * noise(p, 4.0, 31u) - 0.15 * age;
    // Silt, leaves and dust settle against the curb.
    let silt = smoothstep(0.15, 0.42, x) * smoothstep(0.3, 0.7, noise(p, 1.0, 32u) * 0.7 + noise(p, 0.25, 33u) * 0.3);
    look.albedo = mix(look.albedo, vec3(0.06, 0.05, 0.035), silt * 0.6);
    // The joint with the asphalt and the pan's own joints every 3 m.
    look.albedo *= 1.0 - 0.75 * line(x, 0.03, w.x);
    look.albedo *= 1.0 - 0.6 * line(abs(fract(s / 3.0 + 0.5) - 0.5) * 3.0, 0.015, w.y);
    // A storm drain grate ahead of each corner traffic stops at.
    var grate = -1.0;
    if (stops & 2u) != 0u {
        grate = len - 9.0;
    } else if (stops & 1u) != 0u {
        grate = 8.0;
    }
    if grate > 0.0 && abs(s - grate) < 0.5 && x > 0.04 && x < 0.42 {
        let slot = smoothstep(0.3, 0.4, abs(fract((s - grate) / 0.06) - 0.5));
        look = Look(mix(vec3(0.004), vec3(0.06, 0.055, 0.05), slot), vec2(0.0), 0.5, 0.5 * slot);
    }
    return look;
}

// A curb's face or a walk's back, `up` meters above the road.
fn curb(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, up: f32, corner: bool, age: f32) -> Look {
    var look = tex(CONCRETE, p, dx, dy, CONCRETE_M);
    look.albedo *= 1.05 + 0.2 * noise(p, 2.0, 41u);
    // Tire scuffs and road dirt along its foot.
    let foot = 1.0 - smoothstep(0.0, 0.06, up);
    look.albedo *= 1.0 - 0.35 * foot * noise(vec2(p.x, 0.0), 0.5, 42u);
    // Corners kept clear for turning cars are painted red.
    if corner && rnd(bitcast<u32>(age)) < 0.35 {
        let worn = smoothstep(0.3, 0.6, noise(p, 0.25, 43u) + 0.25);
        look.albedo = mix(look.albedo, vec3(0.32, 0.03, 0.025), worn);
        look.rough = mix(look.rough, 0.6, worn);
    }
    return look;
}

// A walk's top, `x` meters out from the curb's face and `s` along it; `w`
// is how far each of those changes across a pixel.
fn walk(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, x: f32, s: f32, age: f32, w: vec2<f32>) -> Look {
    var look = tex(CONCRETE, p, dx, dy, CONCRETE_M);
    // Poured in 5 ft squares, each its own shade; a few replaced since.
    let slab = vec2<i32>(i32(floor(s / 1.5)), i32(floor((x - 0.15) / 1.5)));
    let r = cell_rnd(slab, bitcast<u32>(age));
    var tone = 0.8 + 0.3 * r;
    if r > 0.95 {
        tone = 1.15;
    }
    look.albedo *= tone * (0.9 + 0.2 * noise(p, 8.0, 51u));
    // Spills and gum, darker where people walk most.
    let stain = smoothstep(0.55, 0.85, noise(p, 1.0, 52u) * 0.6 + noise(p, 0.25, 53u) * 0.4);
    look.albedo *= 1.0 - 0.3 * stain;
    // Tooled joints between the squares; wider ones every third, and one
    // behind the curb.
    let along = abs(fract(s / 1.5 + 0.5) - 0.5) * 1.5;
    let wide = abs(fract(s / 4.5 + 0.5) - 0.5) * 4.5;
    let across = select(abs(fract((x - 0.15) / 1.5 + 0.5) - 0.5) * 1.5, 1e3, x < 0.15);
    let joint = max(max(line(along, 0.03, w.y), line(wide, 0.04, w.y)), max(line(across, 0.03, w.x), line(abs(x - 0.15), 0.03, w.x)));
    look.albedo *= 1.0 - 0.75 * joint;
    return look;
}

// The planting strip behind the curb, with the curb's top along its front:
// a lawn, watered or going dry and bare, or, on a third of the streets,
// rock mulch laid instead of a lawn.
fn strip(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, x: f32, age: f32, w: vec2<f32>) -> Look {
    if x < 0.15 {
        return walk(p, dx, dy, x, 0.0, age, w);
    }
    let kind = rnd(bitcast<u32>(age) + 7u);
    let soil = tex(SOIL, p, dx, dy, SOIL_M);
    if kind < 0.33 {
        let rock = tex(GRAVEL, p, dx, dy, GRAVEL_M);
        return blend(rock, soil, 0.35 * smoothstep(0.5, 0.8, noise(p, 1.0, 63u)));
    }
    let kept = (kind - 0.33) / 0.67;
    let grass = tex(GRASS, p, dx, dy, GRASS_M);
    let bare = smoothstep(0.35, 0.75, noise(p, 1.0, 61u) * 0.6 + noise(p, 4.0, 62u) * 0.4 + 0.5 - kept);
    var look = blend(grass, soil, bare);
    look.albedo = mix(look.albedo, look.albedo * vec3(1.25, 1.05, 0.6), (1.0 - kept) * 0.6 * (1.0 - bare));
    return look;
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

// Pavement paint: it lies in the asphalt's grain, wears through where
// tires and years take it, and is smoother than the road, so it shines
// differently in the sun.
fn paint(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, color: vec3<f32>) -> vec4<f32> {
    let road = tex(ASPHALT, p, dx, dy, ASPHALT_M);
    // Repainted a street or a block at a time.
    let wear = noise(p, 64.0, 94u);
    let grain = clamp(luma(road.albedo) / 0.095, 0.6, 1.4);
    let dirt = noise(p, 1.0, 91u) * 0.6 + noise(p, 0.25, 92u) * 0.4;
    let albedo = color * mix(1.0, grain, 0.35) * (1.0 - 0.3 * dirt * (0.4 + wear));
    let gone = smoothstep(0.6, 0.85, dirt * 0.6 + noise(p, 4.0, 93u) * 0.3 + wear * 0.3 - 0.15 + (grain - 1.0) * 0.25);
    return vec4(albedo, 1.0 - gone);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let part = i32(round(settings.y));
    // Where on the ground, the same whichever tile the origin is at.
    let world = in.world_position.xyz + vec3(settings.x, 0.0, settings.z);
    let flat = world.xz;
    let side = vec2(in.uv.y, world.y);
    // Derivatives only in uniform control flow, so here.
    let fdx = dpdx(flat);
    let fdy = dpdy(flat);
    let sdx = dpdx(side);
    let sdy = dpdy(side);
    let wdx = dpdx(world);
    let wdy = dpdy(world);
    // Meters a pixel spans across the ground.
    let pix = 0.5 * (length(wdx) + length(wdy));
    // How far uv changes across a pixel, for lines along and across a street.
    let uvw = fwidth(in.uv);
    let N = pbr.world_normal;
    // The frame the normal maps tilt in: flat surfaces take x and z; walls
    // the frame their uv runs in.
    let flat_t = normalize(vec3(1.0, 0.0, 0.0) - N * N.x);
    let flat_b = normalize(vec3(0.0, 0.0, 1.0) - N * N.z);
    let perp_x = cross(N, wdx);
    let perp_y = cross(wdy, N);
    var side_t = perp_y * sdx.x + perp_x * sdy.x;
    var side_b = perp_y * sdx.y + perp_x * sdy.y;
    let scale = inverseSqrt(max(max(dot(side_t, side_t), dot(side_b, side_b)), 1e-12));
    side_t *= scale;
    side_b *= scale;

    var look: Look;
    var alpha = 1.0;
    var walled = false;
    if part == 0 {
        look = terrain(flat, fdx, fdy, in.color, in.uv, uvw);
    } else if part == 1 {
        let code = u32(round(in.color.r));
        let surface = code / 4u;
        let flags = code % 4u;
        let age = in.color.g;
        let len = in.color.b;
        if surface == S_ASPHALT {
            look = asphalt(flat, fdx, fdy, in.uv.x, vec2(in.color.a, in.uv.y), age, len, flags, pix);
        } else if surface == S_GUTTER {
            look = gutter(flat, fdx, fdy, in.uv.x, in.uv.y, age, len, flags, uvw);
        } else if surface == S_CURB {
            // Alpha holds the height of the road beside it.
            look = curb(side, sdx, sdy, world.y - in.color.a, flags == 1u, age);
            walled = true;
        } else if surface == S_WALK {
            look = walk(flat, fdx, fdy, in.uv.x, in.uv.y, age, uvw);
        } else {
            look = strip(flat, fdx, fdy, in.uv.x, age, uvw);
        }
    } else {
        let p = paint(flat, fdx, fdy, in.color.rgb);
        let road = tex(ASPHALT, flat, fdx, fdy, ASPHALT_M);
        look = Look(p.rgb, road.n * 0.6, 0.55, 0.0);
        alpha = p.a;
    }

    var t = flat_t;
    var b = flat_b;
    if walled {
        t = side_t;
        b = side_b;
    }
    let n = clamp(look.n, vec2(-0.9), vec2(0.9));
    pbr.N = normalize(t * n.x - b * n.y + N * sqrt(max(1.0 - dot(n, n), 0.05)));
    pbr.material.base_color = vec4(look.albedo, alpha);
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
