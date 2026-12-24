// The ground shader: terrain, roads and walks, the paint on them, and the
// campus's paving and lawns (see ground.rs for what each mesh's vertices
// carry). Photographed surfaces are laid in world meters, or along the
// campus's slabs, and sampled twice, turned and scaled apart, so they
// never show a repeat; the wear, patches, joints and stains of a real
// street are worked out here per pixel. Lines thinner than a pixel fade to
// their share of it, so the distance stays calm.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

import pitstop_game::world::lamplight::lamplight;

@if(SCREEN_SPACE_AMBIENT_OCCLUSION)
import bevy_pbr::render::mesh_view_bindings::{view, screen_space_ambient_occlusion_texture};
@if(SCREEN_SPACE_AMBIENT_OCCLUSION)
import bevy_pbr::render::pbr_lighting::perceptualRoughnessToRoughness;
@if(SCREEN_SPACE_AMBIENT_OCCLUSION)
import bevy_pbr::ssao::utils::ssao_multibounce;

// x, z: the render origin wrapped to PERIOD; y: the mesh (0 terrain, 1 road,
// 2 paint, 3 campus); w: 0 at Low quality, 1 above. Low draws one sample of each
// surface, one cover at each point of the terrain and one in planting
// strips, and the streets' wear only within a few meters; above, a second
// sample hides the tiling, covers blend, and wear reaches about 30 m.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> settings: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var color_tex: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var tex_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var surface_tex: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var lamp_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var lamp_sampler: sampler;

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
const S_DECK: u32 = 5u;
const S_TRACK: u32 = 6u;
const S_FREEWAY: u32 = 7u;
const S_RAIL: u32 = 8u;

// A drive lane's wheels run this far either side of its middle; a vertex
// further than NO_LANE from any lane's middle has none.
const WHEEL: f32 = 0.85;
const NO_LANE: f32 = 50.0;
// Half the gauge of standard track, and half the width of a street's
// trackway (landcover.rs), m.
const GAUGE: f32 = 0.7175;
const TRACKWAY: f32 = 1.6;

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

// A tooled joint's floor, in shadow, is about half as bright as the
// concrete beside it; the joint is about 2 cm across. Walks, gutters and
// the campus's slabs all take these, so their joints match where they meet.
const TOOLED: f32 = 0.5;
const TOOLED_W: f32 = 0.02;

// One layer at p (meters in the mapping's plane, with its derivatives dx
// and dy), `size` meters a tile, sampled once.
fn sample(layer: i32, p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, size: f32) -> Look {
    let q = p / size;
    let c = textureSampleGrad(color_tex, tex_sampler, q, layer, dx / size, dy / size);
    let s = textureSampleGrad(surface_tex, tex_sampler, q, layer, dx / size, dy / size);
    return Look(c.rgb, s.rg * 2.0 - 1.0, s.b, 0.0);
}

// One layer as `sample` gives it; above Low a second sample, turned by an
// angle whose cosine and sine are 4/5 and 3/5 and 1.6 times larger, takes
// over where its own detail stands out, so neither tile's repeat shows.
fn tex(layer: i32, p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, size: f32) -> Look {
    let q = p / size;
    var look = sample(layer, p, dx, dy, size);
    let c = look.albedo;
    if settings.w > 0.5 {
        let turn = mat2x2<f32>(0.8, 0.6, -0.6, 0.8) * (1.0 / 1.6);
        let q2 = turn * q + vec2(0.37, 0.61);
        let c2 = textureSampleGrad(color_tex, tex_sampler, q2, layer, turn * dx / size, turn * dy / size);
        let s2 = textureSampleGrad(surface_tex, tex_sampler, q2, layer, turn * dx / size, turn * dy / size);
        let n2 = s2.rg * 2.0 - 1.0;
        // Its tilt turned back into the first sample's frame.
        let back = vec2(0.8 * n2.x + 0.6 * n2.y, -0.6 * n2.x + 0.8 * n2.y);
        let pick = smoothstep(-0.12, 0.12, luma(c2.rgb) - luma(c) + (noise(p, 4.0, 77u) - 0.5) * 0.5);
        look = blend(look, Look(c2.rgb, back, s2.b, 0.0), pick);
    }
    return look;
}

// How much of the fine wear to draw at a pixel `pix` meters across: none
// once it would be lost in the pixel, sooner at Low.
fn detail(pix: f32) -> f32 {
    let far = select(0.06, 0.6, settings.w > 0.5);
    return 1.0 - smoothstep(far * 0.5, far, pix);
}

// How rough old tar is, in the cracks and the seams of cuts.
const TAR: f32 = 0.95;

// Old asphalt is lighter and greyer; new is near black.
fn aged(albedo: vec3<f32>, age: f32) -> vec3<f32> {
    let tone = mix(0.5, 1.05, age);
    return mix(albedo, vec3(luma(albedo)), 0.5 * age) * tone;
}

// Sealed cracks: wandering lines of tar, darker than the asphalt and as dull,
// as a gloss would catch the sun and turn them white. Few on good roads and
// many on old ones, in world space so they cross lanes.
fn cracks(look: Look, p: vec2<f32>, age: f32, pix: f32) -> Look {
    let warp = vec2(noise(p, 2.0, 21u), noise(p, 2.0, 22u)) - 0.5;
    let f = noise(p + warp * 2.5, 8.0, 23u);
    // Meters from the line where the field crosses its middle.
    let d = abs(f - 0.5) * 8.0 * 1.6;
    let shown = smoothstep(0.68, 0.86, noise(p, 16.0, 24u) + age * 0.35);
    let tar = line(d, 0.05, pix) * shown;
    var out = look;
    out.albedo = mix(out.albedo, vec3(0.025, 0.025, 0.027), tar * 0.85);
    out.rough = mix(out.rough, TAR, tar);
    out.n = mix(out.n, vec2(0.0), tar);
    return out;
}

// A cast-iron cover `r` meters round, centered `at` in the street's own
// meters (right of its middle, along it); with the ring of newer asphalt
// laid round it.
fn manhole(look: Look, q: vec2<f32>, at: vec2<f32>, r: f32, seed: u32, pix: f32) -> Look {
    let v = q - at;
    let d = length(v);
    if d > r + 0.3 {
        return look;
    }
    var out = look;
    let ring = 1.0 - smoothstep(r + 0.18, r + 0.22, d);
    out.albedo *= mix(1.0, 0.7, ring);
    let lid = 1.0 - smoothstep(r - pix, r + pix, d);
    // A waffle of raised squares, polished on top by tires.
    let g = abs(fract(v / 0.07) - 0.5);
    let ridge = smoothstep(0.3, 0.42, max(g.x, g.y));
    let worn = 0.5 + 0.5 * rnd(seed);
    let iron = Look(
        mix(vec3(0.055, 0.05, 0.045), vec3(0.11, 0.105, 0.1) * worn, 1.0 - ridge),
        -normalize(v + 1e-5) * 0.25 * smoothstep(r - 0.04, r, d),
        mix(0.35, 0.7, ridge),
        mix(0.55, 0.2, ridge),
    );
    let rim = line(abs(d - r + 0.015), 0.02, pix);
    out = blend(out, iron, lid);
    out.albedo = mix(out.albedo, vec3(0.02), rim);
    return out;
}

// Asphalt of a road: `lane` meters from the nearest drive lane's middle,
// `q` in the road's meters (right of its middle, along it), `age` 0 to 1,
// `len` meters long, `stops` which ends traffic stops at, `street` whether
// it has pipes below it, and so covers, cuts and tarred cracks.
fn asphalt(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, lane: f32, q: vec2<f32>, age: f32, len: f32, stops: u32, street: bool, pix: f32) -> Look {
    var look = tex(ASPHALT, p, dx, dy, ASPHALT_M);
    // Resurfaced in patches and stained over years.
    let big = noise(p, 32.0, 1u);
    let mid = noise(p, 8.0, 2u);
    look.albedo = aged(look.albedo, age) * (0.88 + 0.24 * big) * (0.93 + 0.14 * mid);
    let seed = bitcast<u32>(age) ^ (bitcast<u32>(len) * 2654435761u);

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

    let fine = detail(pix);
    if !street || fine <= 0.0 {
        return look;
    }
    let plain = look;
    // Utility cuts: rectangles of newer asphalt edged with tar.
    let cell = floor(q.y / 11.0);
    let cut = pcg(seed ^ (bitcast<u32>(i32(cell)) * 2246822519u));
    if rnd(cut) < 0.05 + 0.12 * age && len > 20.0 {
        let s0 = cell * 11.0 + 2.0 + rnd(cut + 1u) * 5.0;
        let along = 1.2 + rnd(cut + 2u) * 3.5;
        let x0 = (rnd(cut + 3u) - 0.5) * 6.0;
        let across = 1.0 + rnd(cut + 4u) * 2.2;
        let e = max(abs(q.y - s0 - along * 0.5) - along * 0.5, abs(q.x - x0) - across * 0.5);
        if e < 0.05 {
            let inside = 1.0 - smoothstep(-pix, pix, e);
            look.albedo = mix(look.albedo, look.albedo * (0.78 + 0.1 * noise(p, 0.5, 25u)), inside);
            look.rough = mix(look.rough, 0.86, inside);
            let seam = line(abs(e + 0.01), 0.04, pix);
            look.albedo = mix(look.albedo, vec3(0.025), seam * 0.6);
            look.rough = mix(look.rough, TAR, seam);
        }
    }
    // A trench patch along some streets, where a pipe was laid.
    let trench = pcg(seed + 99u);
    if rnd(trench) < 0.3 && len > 30.0 {
        let x0 = (rnd(trench + 1u) - 0.5) * 5.0;
        let start = rnd(trench + 2u) * len * 0.5;
        let stop = start + len * (0.2 + 0.5 * rnd(trench + 3u));
        let e = max(abs(q.x - x0) - 0.45, max(start - q.y, q.y - stop));
        if e < 0.05 {
            let inside = 1.0 - smoothstep(-pix, pix, e);
            look.albedo = mix(look.albedo, look.albedo * 0.75, inside);
            look.albedo = mix(look.albedo, vec3(0.03), line(abs(e + 0.01), 0.04, pix) * 0.7);
        }
    }
    // Clear of the crosswalks at its ends, as the covers are.
    if min(q.y, len - q.y) > 7.0 {
        look = cracks(look, p, age, pix);
    }
    // Sewer and utility covers along the street, clear of the crosswalks.
    if len > 16.0 {
        let m = floor(q.y / 30.0);
        let h = pcg(seed ^ (bitcast<u32>(i32(m)) * 3266489917u));
        let at = vec2((rnd(h + 1u) - 0.5) * 2.4, m * 30.0 + 4.0 + rnd(h + 2u) * 22.0);
        if rnd(h) < 0.45 && at.y > 7.0 && at.y < len - 7.0 {
            look = manhole(look, q, at, 0.33, h, pix);
        }
    }
    return blend(plain, look, fine);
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
    look.albedo *= 1.0 - TOOLED * line(abs(fract(s / 3.0 + 0.5) - 0.5) * 3.0, TOOLED_W, w.y);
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

// A bridge deck's concrete, streaked where rain runs off its edge; p runs
// along it and up on its sides.
fn deck(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> Look {
    var look = tex(CONCRETE, p, dx, dy, CONCRETE_M);
    let streaks = noise(vec2(p.x, p.y * 0.1), 0.5, 44u);
    look.albedo *= (0.7 + 0.25 * noise(p, 4.0, 45u)) * (1.0 - 0.3 * smoothstep(0.55, 0.85, streaks));
    return look;
}

// Galvanized steel, dulled by weather, `p` along it and up.
fn steel(p: vec2<f32>) -> Look {
    let streaks = noise(vec2(p.x * 0.6, p.y * 4.0), 1.0, 47u);
    return Look(vec3(0.27, 0.28, 0.29) * (0.7 + 0.5 * streaks), vec2(0.0), 0.5, 0.35);
}

// A track, `x` meters across from its middle and `s` along it, `w` how far
// each changes across a pixel. In a street its two rails are set flush in
// a concrete trackway, each with the groove its wheels' flanges run in;
// elsewhere they lie on concrete ties in ballast. Their polished heads
// catch the sun.
fn track(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, x: f32, s: f32, street: bool, w: vec2<f32>) -> Look {
    var look: Look;
    let rail = abs(abs(x) - GAUGE);
    if street {
        look = tex(CONCRETE, p, dx, dy, CONCRETE_M);
        look.albedo *= 0.62 + 0.25 * noise(p, 4.0, 101u);
        // Panels cast between the rails and outside them, joined every 6 m.
        let panel = max(line(abs(abs(x) - (TRACKWAY - 0.03)), 0.03, w.x), line(abs(fract(s / 6.0 + 0.5) - 0.5) * 6.0, 0.02, w.y));
        look.albedo *= 1.0 - 0.6 * panel;
        let groove = line(abs(abs(x) - (GAUGE - 0.06)), 0.045, w.x);
        look.albedo = mix(look.albedo, vec3(0.015), groove);
        look.n = mix(look.n, vec2(0.0), groove);
    } else {
        look = tex(GRAVEL, p, dx, dy, GRAVEL_M);
        let tie = line(abs(fract(s / 0.6 + 0.5) - 0.5) * 0.6, 0.24, w.y) * (1.0 - smoothstep(1.25, 1.3, abs(x)));
        look = blend(look, Look(vec3(0.36, 0.35, 0.33) * (0.85 + 0.3 * noise(p, 1.0, 102u)), vec2(0.0), 0.85, 0.0), tie);
        // Rust and brake dust stain the bed along each rail.
        look.albedo *= 1.0 - 0.35 * line(rail, 0.3, w.x);
    }
    let head = line(rail, 0.07, w.x);
    return blend(look, Look(vec3(0.6, 0.59, 0.57), vec2(0.0), 0.22, 0.95), head);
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
    let joint = max(max(line(along, TOOLED_W, w.y), line(wide, 1.5 * TOOLED_W, w.y)), max(line(across, TOOLED_W, w.x), line(abs(x - 0.15), TOOLED_W, w.x)));
    look.albedo *= 1.0 - TOOLED * joint;
    // A crack across one square in a few.
    if r < 0.06 {
        let c = (fract(s / 1.5) - 0.5) - (fract((x - 0.15) / 1.5) - 0.5) * (0.6 + r * 5.0);
        look.albedo *= 1.0 - 0.5 * line(abs(c) * 1.5, 0.01, max(w.x, w.y));
    }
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
    // Low draws only the surface most there.
    let low = settings.w < 0.5;
    if kind < 0.33 {
        let rock = tex(GRAVEL, p, dx, dy, GRAVEL_M);
        if low {
            return rock;
        }
        return blend(rock, tex(SOIL, p, dx, dy, SOIL_M), 0.35 * smoothstep(0.5, 0.8, noise(p, 1.0, 63u)));
    }
    let kept = (kind - 0.33) / 0.67;
    var bare = smoothstep(0.35, 0.75, noise(p, 1.0, 61u) * 0.6 + noise(p, 4.0, 62u) * 0.4 + 0.5 - kept);
    if low {
        bare = step(0.5, bare);
    }
    var look: Look;
    if bare <= 0.0 {
        look = tex(GRASS, p, dx, dy, GRASS_M);
    } else if bare >= 1.0 {
        look = tex(SOIL, p, dx, dy, SOIL_M);
    } else {
        look = blend(tex(GRASS, p, dx, dy, GRASS_M), tex(SOIL, p, dx, dy, SOIL_M), bare);
    }
    look.albedo = mix(look.albedo, look.albedo * vec3(1.25, 1.05, 0.6), (1.0 - kept) * 0.6 * (1.0 - bare));
    return look;
}

// Ground off the streets, from the shares its vertex holds.
fn terrain(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, shares: vec4<f32>, uv: vec2<f32>, uvw: vec2<f32>, pix: f32) -> Look {
    let dry = clamp(uv.x, 0.0, 1.0);
    // Noise sharpens the soft shares into ragged edges.
    let h = vec4(noise(p, 2.0, 71u), noise(p, 2.0, 72u), noise(p, 4.0, 73u), noise(p, 4.0, 74u)) - 0.5;
    let water = max(0.0, 1.0 - dot(shares, vec4(1.0)));
    var w = max(shares + h * 0.5 * shares * (1.0 - shares) * 4.0, vec4(0.0));
    w = w * w * w;
    let sum = dot(w, vec4(1.0)) + 1e-4;
    w = w / sum;
    if settings.w < 0.5 {
        // Low draws only the cover most there.
        let most = step(vec4(max(max(w.x, w.y), max(w.z, w.w))), w);
        w = most / dot(most, vec4(1.0));
    }
    w *= 1.0 - water;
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
        // Inside a car park uv runs along and out from its longest side
        // (landcover.rs); near its edge it is mixed with other ground's.
        if shares.w > 0.98 && detail(pix * 0.25) > 0.0 {
            a = stalls(a, p, uv, uvw);
        }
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

// A car park's stalls, 9 ft by 18 ft in back-to-back rows along its
// longest side with 24 ft aisles between, lined in worn white paint, an oil
// stain under each car's engine. `at` is meters along that side and out
// from it, `w` how far each changes across a pixel.
fn stalls(look: Look, p: vec2<f32>, at: vec2<f32>, w: vec2<f32>) -> Look {
    let row = 5.5;
    let bay = 2.75;
    let v = at.y % (2.0 * row + 7.3);
    var out = look;
    if v > 2.0 * row {
        return out;
    }
    let u = abs(fract(at.x / bay + 0.5) - 0.5) * bay;
    let head = abs(v - row);
    let lines = max(line(u, 0.1, w.x), line(head, 0.1, w.y));
    let worn = smoothstep(0.3, 0.6, noise(p, 0.5, 83u) * 0.7 + noise(p, 2.0, 84u) * 0.3);
    out.albedo = mix(out.albedo, vec3(0.55, 0.55, 0.52), lines * worn);
    out.rough = mix(out.rough, 0.6, lines * worn);
    // Cars park nose in: engines stand about a meter in from the stall's
    // head end.
    let engine = vec2((fract(at.x / bay) - 0.5) * bay, head - 1.2);
    let drip = 1.0 - smoothstep(0.2, 0.75, length(engine * vec2(1.0, 0.7)) + (noise(p, 0.25, 85u) - 0.5) * 0.5);
    out.albedo *= 1.0 - 0.55 * drip * rnd(bitcast<u32>(i32(floor(at.x / bay))) * 7919u + u32(floor(v / row)));
    out.rough = mix(out.rough, 0.5, drip * 0.5);
    return out;
}

// Pavement paint: it lies in the asphalt's grain, wears through where
// tires and years take it, and is smoother than the road, so it shines
// differently in the sun; `alpha` gets how much of it is left.
fn paint(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, color: vec3<f32>, alpha: ptr<function, f32>) -> Look {
    let road = tex(ASPHALT, p, dx, dy, ASPHALT_M);
    // Repainted a street or a block at a time.
    let wear = noise(p, 64.0, 94u);
    let grain = clamp(luma(road.albedo) / 0.095, 0.6, 1.4);
    let dirt = noise(p, 1.0, 91u) * 0.6 + noise(p, 0.25, 92u) * 0.4;
    let albedo = color * mix(1.0, grain, 0.35) * (1.0 - 0.3 * dirt * (0.4 + wear));
    let gone = smoothstep(0.6, 0.85, dirt * 0.6 + noise(p, 4.0, 93u) * 0.3 + wear * 0.3 - 0.15 + (grain - 1.0) * 0.25);
    *alpha = 1.0 - gone;
    return Look(albedo, road.n * 0.6, 0.55, 0.0);
}

// Campus surfaces, numbered as in ground.rs.
const C_CONCRETE: u32 = 0u;
const C_PAVERS: u32 = 1u;
const C_BRICK: u32 = 2u;
const C_ASPHALT: u32 = 3u;
const C_LAWN: u32 = 4u;
const C_BED: u32 = 5u;
const C_COURT: u32 = 6u;
const C_WATER: u32 = 7u;
const C_SAND: u32 = 9u;
const C_TENNIS: u32 = 10u;
const C_BASKETBALL: u32 = 11u;
const C_SOCCER: u32 = 12u;
const C_FOOTBALL: u32 = 13u;
const C_LOT: u32 = 14u;
const C_WELL: u32 = 15u;
const C_GRATE: u32 = 16u;
const C_BASEBALL: u32 = 17u;
const C_SOFTBALL: u32 = 18u;
const C_SURROUND: u32 = 19u;
const C_GRANITE: u32 = 20u;
const C_BANK: u32 = 21u;

// A bed's margin of bare mulch inside its edge, m (campus/margin.rs).
const MARGIN: f32 = 0.3;

// A planting bed: low leafy groundcover inside a margin of bark mulch, its
// edge wandering where the plants have spread. `l` and `e` are what its
// corners carry (campus/margin.rs): two edges' distances from their lines
// and past the end each is rounded at, and a third's from its line.
fn bed(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, l: vec2<f32>, e: vec3<f32>, pix: f32) -> Look {
    let edge = min(min(length(vec2(l.x, max(l.y, 0.0))), length(vec2(e.x, max(e.y, 0.0)))), abs(e.z));
    let wander = (noise(p, 0.6, 161u) - 0.5) * 0.25 + (noise(p, 0.15, 162u) - 0.5) * 0.08;
    let cover = smoothstep(-pix, pix, edge - MARGIN + wander);
    var mulch = Look(vec3(0.0), vec2(0.0), 1.0, 0.0);
    if cover < 1.0 {
        mulch = tex(SOIL, p, dx, dy, SOIL_M);
        // Bark mulch: darker and redder than the soil it covers.
        mulch.albedo *= vec3(0.62, 0.48, 0.38) * (0.85 + 0.3 * noise(p, 0.6, 149u));
    }
    if cover <= 0.0 {
        return mulch;
    }
    // Low leafy cover: the grass photograph finer, darker and bluer, in
    // clumps of light and shade, rough, never mown.
    var leaves = tex(GRASS, p, dx, dy, GRASS_M * 0.6);
    let clump = noise(p, 0.7, 159u) * 0.6 + noise(p, 0.25, 160u) * 0.4;
    leaves.albedo *= vec3(0.55, 0.78, 0.5) * (0.6 + 0.6 * clump);
    leaves.n *= 1.6;
    leaves.rough = 0.95;
    return blend(mulch, leaves, cover);
}

// A bank too steep to mow (campus/banks.rs): shrubs and groundcover in
// clumps a meter or two across, darker than a bed's, bark mulch between.
fn bank(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, pix: f32) -> Look {
    var mulch = tex(SOIL, p, dx, dy, SOIL_M);
    mulch.albedo *= vec3(0.62, 0.48, 0.38) * (0.85 + 0.3 * noise(p, 0.6, 149u));
    var leaves = tex(GRASS, p, dx, dy, GRASS_M * 0.5);
    leaves.albedo *= vec3(0.2, 0.29, 0.17) * (0.5 + 0.7 * noise(p, 0.5, 165u));
    leaves.n *= 2.5;
    leaves.rough = 0.95;
    let clump = noise(p, 1.6, 163u) * 0.65 + noise(p, 0.45, 164u) * 0.35;
    return blend(mulch, leaves, smoothstep(0.3 - pix, 0.36 + pix, clump));
}

// A lawn is mown in passes along the campus's grid, its stripes a whole
// number of times across PERIOD either way, so they keep their place
// wherever the render origin is: 701 and 1172 stripes, 3 m wide at 59.1°.
const MOWN: vec2<f32> = vec2(701.0 / 4096.0, 1172.0 / 4096.0);
// Where a lawn meets paving: a concrete mow curb, then a line of bare soil
// the blades lean over, m.
const MOW_CURB: f32 = 0.15;
const SOIL_LINE: f32 = 0.04;

// A watered, kept lawn: greener than the streets' grass, thicker and
// thinner patches, and the mower's stripes, light and dark as the blades
// lean, gone before they would shimmer. `l` and `e` are what its corners
// carry, as a bed's (campus/margin.rs), for its edges against paving.
fn lawn(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, l: vec2<f32>, e: vec3<f32>, pix: f32) -> Look {
    var g = tex(GRASS, p, dx, dy, GRASS_M);
    g.albedo *= vec3(0.78, 1.0, 0.62) * (0.8 + 0.35 * noise(p, 9.0, 147u) * (0.7 + 0.3 * noise(p, 2.5, 148u)));
    let mown = fract(p.x * MOWN.x) + fract(p.y * MOWN.y);
    let stripe = smoothstep(-0.4, 0.4, sin(mown * 6.2832));
    g.albedo *= 1.0 + 0.12 * (stripe - 0.5) * (1.0 - smoothstep(0.4, 1.2, pix));
    let edge = min(min(length(vec2(l.x, max(l.y, 0.0))), length(vec2(e.x, max(e.y, 0.0)))), abs(e.z));
    if edge > MOW_CURB + SOIL_LINE + 0.1 {
        return g;
    }
    // Fresh, smooth concrete, lighter than the paving, a tooled joint where
    // it meets it and the grass's shade along its inner edge.
    var curb = tex(CONCRETE, p, dx, dy, CONCRETE_M);
    curb.albedo *= 1.1 * (1.0 - TOOLED * line(edge, TOOLED_W * 2.0, pix));
    curb.albedo *= 1.0 - 0.35 * smoothstep(MOW_CURB - 0.04, MOW_CURB, edge);
    curb.rough = mix(curb.rough, 0.9, 0.3);
    // Damp, dark soil.
    var soil = tex(SOIL, p, dx, dy, SOIL_M);
    soil.albedo *= vec3(0.5, 0.48, 0.45);
    // The blades lean over the soil, farther in clumps.
    let ragged = (noise(p, 0.3, 166u) - 0.5) * 0.05 + (noise(p, 0.07, 167u) - 0.5) * 0.03;
    let on_soil = smoothstep(-pix, pix, edge - MOW_CURB);
    let on_grass = smoothstep(-pix, pix, edge - MOW_CURB - SOIL_LINE + ragged);
    return blend(blend(curb, soil, on_soil), g, on_grass);
}

// Of a ball diamond laid from home plate (q from it toward center
// field, `base` its base path): how much is skinned infield clay, and how
// much is painted foul line. Baseball's grass infield is the diamond of
// the bases less a meter round, its skin the arc 95 ft from the mound, and
// clay round home plate and the mound; softball's infield is all clay out
// to 60 ft past the pitcher.
fn diamond(q: vec2<f32>, base: f32, softball: bool, w: vec2<f32>) -> vec2<f32> {
    let fair = abs(atan2(q.y, max(q.x, 1e-3))) < 0.84 && q.x > -4.0;
    var clay = 0.0;
    if softball {
        // A grass edge round it: no clay more than a meter past the foul
        // lines, nor within a meter of the arc's rim.
        let inside_lines = abs(q.y) < q.x + 1.4;
        clay = select(0.0, 1.0, fair && inside_lines && length(q - vec2(13.1, 0.0)) < 17.3);
    } else {
        let mound = vec2(18.44, 0.0);
        // The diamond of the bases, turned 45° to the line to second.
        let d = vec2(q.x - base * 0.7071, q.y);
        let inside = abs(d.x) + abs(d.y) < base * 0.7071 - 1.0;
        let skin = fair && length(q - mound) < 28.96;
        clay = select(0.0, 1.0, (skin && !inside) || length(q - mound) < 2.74 || length(q) < 3.96);
    }
    // Foul lines from home along 45° either way, out past the infield.
    let r = length(q);
    let foul = line(abs(abs(q.y) - q.x) * 0.7071, 0.08, length(w)) * step(0.0, q.x) * step(r, 100.0);
    return vec2(clay, foul);
}
// A tree well's curb's width, m.
const CURB: f32 = 0.1;

// How much of a pixel a line `width` wide along x at y = `at` covers, from
// x = `lo` to `hi`; and the same across, along y at x = `at`.
fn along_x(q: vec2<f32>, at: f32, lo: f32, hi: f32, width: f32, w: vec2<f32>) -> f32 {
    return line(abs(q.y - at), width, w.y) * step(lo, q.x) * step(q.x, hi);
}
fn along_y(q: vec2<f32>, at: f32, lo: f32, hi: f32, width: f32, w: vec2<f32>) -> f32 {
    return line(abs(q.x - at), width, w.x) * step(lo, q.y) * step(q.y, hi);
}

// A rectangle's outline `half` either way of the middle; and a circle's.
fn boxed(q: vec2<f32>, half: vec2<f32>, width: f32, w: vec2<f32>) -> f32 {
    let a = abs(q);
    return max(along_x(a, half.y, 0.0, half.x, width, w), along_y(a, half.x, 0.0, half.y, width, w));
}
fn ring(q: vec2<f32>, middle: vec2<f32>, r: f32, width: f32, w: vec2<f32>) -> f32 {
    return line(abs(length(q - middle) - r), width, length(w));
}

// The white lines of a court or pitch `size` either way of its middle,
// `q` from its middle along its length: the rules' measures, a pitch's
// lines a meter in from its edges, each fitted inside where it is small.
fn markings(kind: u32, q: vec2<f32>, size: vec2<f32>, w: vec2<f32>) -> f32 {
    let a = abs(q);
    if kind == C_TENNIS {
        // Doubles and singles sidelines, baselines, service lines and the
        // center service line.
        return max(max(boxed(q, vec2(11.885, 5.485), 0.05, w), along_x(a, 4.115, 0.0, 11.885, 0.05, w)),
            max(along_y(a, 6.4, 0.0, 4.115, 0.05, w), along_x(a, 0.0, 0.0, 6.4, 0.05, w)));
    }
    if kind == C_BASKETBALL {
        let h = min(vec2(14.325, 7.62), size - 0.3);
        let basket = vec2(h.x - 1.575, 0.0);
        let free = h.x - 5.79;
        let three = ring(a, basket, 6.75, 0.05, w) * step(a.x, basket.x);
        return max(max(max(boxed(q, h, 0.05, w), along_y(a, 0.0, 0.0, h.y, 0.05, w)), max(ring(q, vec2(0.0), 1.83, 0.05, w), three)),
            max(max(along_y(a, free, 0.0, 2.44, 0.05, w), along_x(a, 2.44, free, h.x, 0.05, w)), ring(a, vec2(free, 0.0), 1.83, 0.05, w)));
    }
    if kind == C_SOCCER {
        let h = size - 1.0;
        let arc = ring(a, vec2(h.x - 11.0, 0.0), 9.15, 0.12, w) * step(a.x, h.x - 16.5);
        return max(max(max(boxed(q, h, 0.12, w), along_y(a, 0.0, 0.0, h.y, 0.12, w)), max(ring(q, vec2(0.0), 9.15, 0.12, w), arc)),
            max(max(along_y(a, h.x - 16.5, 0.0, 20.16, 0.12, w), along_x(a, 20.16, h.x - 16.5, h.x, 0.12, w)),
                max(along_y(a, h.x - 5.5, 0.0, 9.16, 0.12, w), along_x(a, 9.16, h.x - 5.5, h.x, 0.12, w))));
    }
    // American football: sidelines and end lines, the goal lines, and a
    // yard line every five yards between them.
    let h = min(vec2(54.86, 24.38), size - 0.5);
    let goal = min(45.72, h.x);
    let yards = line(off_grid(q.x, 4.572), 0.1, w.x) * step(a.x, goal) * step(a.y, h.y);
    return max(max(boxed(q, h, 0.1, w), along_y(a, goal, 0.0, h.y, 0.1, w)), yards);
}

// `look` with white paint over `paint` of it, a little worn.
fn painted(look: Look, paint: f32) -> Look {
    var out = look;
    out.albedo = mix(out.albedo, vec3(0.75, 0.75, 0.72), paint * 0.9);
    out.rough = mix(out.rough, 0.6, paint);
    return out;
}
// The photographed brick floor's bond: 13 bricks along a tile in each of
// 18 courses across it, every other course set half a brick along. Its
// first course's joint lies this far across the tile, and that course's
// first brick ends this far along it; its joints are about 4 thousandths
// of the tile wide.
const BRICKS: f32 = 13.0;
const COURSES: f32 = 18.0;
const COURSE_AT: f32 = 0.0503;
const END_AT: f32 = 0.0454;
const MORTAR: f32 = 0.004;

// How far `x` is from the nearest multiple of `size`.
fn off_grid(x: f32, size: f32) -> f32 {
    return abs(fract(x / size + 0.5) - 0.5) * size;
}

// The integral of a square wave of period 1, 0 over the first half of
// each period and 1 over the second.
fn square_sum(x: f32) -> f32 {
    return floor(x) * 0.5 + max(fract(x) - 0.5, 0.0);
}

// That square wave averaged over a pixel `fw` periods across, so it fades
// to grey instead of flickering where it is finer than the pixels.
fn square(x: f32, fw: f32) -> f32 {
    let f = max(fw, 1e-3);
    return (square_sum(x + f * 0.5) - square_sum(x - f * 0.5)) / f;
}

// The campus's ground: `kind` the surface, `size` its slabs' length and
// width (0 for none), `seed` a number of its own; `q` is meters in its
// slabs' frame (along, across), from a round plaza's middle for rings,
// with its derivatives dq and dr, and `w` how far it changes across a
// pixel. Paving is laid in that frame, so its bond and joints follow it;
// grass, soil and asphalt lie in the world's.
fn campus(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, kind: u32, size: vec2<f32>, seed: u32, q: vec2<f32>, dq: vec2<f32>, dr: vec2<f32>, w: vec2<f32>, pix: f32) -> Look {
    if kind == C_BRICK || kind == C_PAVERS {
        // One sample, so the bond runs true.
        let tile = size.x * BRICKS;
        var look = sample(PAVERS, q, dq, dr, tile);
        // Laid flat and tamped: the photograph's worn, rounded bricks
        // stand too proud.
        look.n *= 0.4;
        // A few meters off, the photograph's joints blur into its smaller
        // mip levels. The bond's own joints, drawn over it, fade only as
        // they grow thinner than a pixel, so the courses running away from
        // the eye still read as brick.
        let far = smoothstep(0.02, 0.06, max(length(dq), length(dr)));
        if far > 0.0 {
            let t = q / tile - vec2(END_AT, COURSE_AT);
            let course = floor(t.y * COURSES);
            let shift = select(0.0, 0.5, (i32(course) & 1) == 1);
            let end = off_grid(t.x - shift / BRICKS, 1.0 / BRICKS) * tile;
            let side = off_grid(t.y, 1.0 / COURSES) * tile;
            let joint = max(line(end, MORTAR * tile, w.x), line(side, MORTAR * tile, w.y));
            look.albedo *= 1.0 - 0.7 * joint * far;
        }
        if kind == C_PAVERS {
            // Concrete pavers: the bricks' shape in the warm light grey of
            // the campus's paving, each unit near its neighbours' tone.
            look.albedo = vec3(mix(1.0, luma(look.albedo) / 0.07, 0.5)) * vec3(0.33, 0.3, 0.26);
        } else {
            // The photograph's brown brick fired redder, as the campus's is.
            look.albedo *= vec3(2.3, 1.25, 1.1);
        }
        return look;
    }
    if kind == C_ASPHALT || kind == C_LOT {
        var a = tex(ASPHALT, p, dx, dy, ASPHALT_M);
        a.albedo = aged(a.albedo, 0.65) * (0.85 + 0.3 * noise(p, 12.0, 146u));
        if kind == C_LOT && detail(pix * 0.25) > 0.0 {
            // Its rows of stalls run along the side q is measured from.
            a = stalls(a, p, vec2(q.x, abs(q.y)), w);
        }
        return cracks(a, p, 0.6, pix);
    }
    if kind == C_BASEBALL || kind == C_SOFTBALL {
        var g = tex(GRASS, p, dx, dy, GRASS_M);
        g.albedo *= vec3(0.78, 1.0, 0.62) * (0.85 + 0.25 * noise(p, 6.0, 157u));
        let marks = diamond(q, size.x, kind == C_SOFTBALL, w);
        var clay = tex(SOIL, p, dx, dy, SOIL_M);
        clay.albedo = vec3(luma(clay.albedo) / 0.1) * vec3(0.4, 0.2, 0.12) * (0.9 + 0.2 * noise(p, 1.0, 158u));
        clay.rough = 0.95;
        return painted(blend(g, clay, marks.x), marks.y);
    }
    if kind == C_SOCCER || kind == C_FOOTBALL {
        var g = tex(GRASS, p, dx, dy, GRASS_M);
        // A pitch, kept as a lawn is, mown along its length.
        g.albedo *= vec3(0.78, 1.0, 0.62) * (0.8 + 0.35 * noise(p, 9.0, 147u) * (0.7 + 0.3 * noise(p, 2.5, 148u)));
        let stripe = smoothstep(-0.4, 0.4, sin(q.y * 2.094));
        g.albedo *= 1.0 + 0.12 * (stripe - 0.5) * (1.0 - smoothstep(0.4, 1.2, max(w.x, w.y)));
        return painted(g, markings(kind, q, size, w));
    }
    if kind == C_TENNIS || kind == C_BASKETBALL || kind == C_SURROUND {
        var c = tex(ASPHALT, p, dx, dy, ASPHALT_M);
        // Acrylic: blue in the court, green round it.
        let court = select(vec2(14.4, 7.7), vec2(11.9, 5.5), kind == C_TENNIS);
        let inside = step(abs(q.x), court.x) * step(abs(q.y), court.y) * select(1.0, 0.0, kind == C_SURROUND);
        let color = mix(vec3(0.13, 0.3, 0.18), vec3(0.12, 0.25, 0.36), inside);
        c.albedo = color * (0.8 + 0.4 * luma(c.albedo) / 0.1) * (0.92 + 0.16 * noise(p, 6.0, 150u));
        c.rough = 0.7;
        if kind == C_SURROUND {
            return c;
        }
        return painted(c, markings(kind, q, size, w));
    }
    if kind == C_COURT {
        var c = tex(ASPHALT, p, dx, dy, ASPHALT_M);
        c.albedo = vec3(0.12, 0.25, 0.32) * (0.8 + 0.4 * luma(c.albedo) / 0.1) * (0.92 + 0.16 * noise(p, 6.0, 150u));
        c.rough = 0.7;
        return c;
    }
    if kind == C_WATER {
        let ripple = vec2(noise(p, 0.5, 151u), noise(p + 0.25, 0.5, 152u)) - 0.5;
        return Look(vec3(0.03, 0.12, 0.15), ripple * 0.12, 0.05, 0.0);
    }
    if kind == C_WELL || kind == C_GRATE || kind == C_GRANITE {
        // Square round the trunk, its side the slabs' length.
        let half = size.x * 0.5;
        let a = abs(q);
        let edge = max(a.x, a.y);
        let wm = max(w.x, w.y);
        let r = length(q);
        // The curb: fresher, lighter concrete than the paving round it, a
        // tooled joint at its outer edge and the fill's shadow at its inner.
        var curb = tex(CONCRETE, q.yx, dq.yx, dr.yx, CONCRETE_M);
        curb.albedo *= 1.22;
        curb.albedo *= 1.0 - TOOLED * line(abs(edge - half), TOOLED_W, wm);
        curb.albedo *= 1.0 - 0.45 * line(abs(edge - half + CURB), 0.025, wm);
        let inner = smoothstep(half - CURB + wm * 0.5, half - CURB - wm * 0.5, edge);
        var fill: Look;
        if kind == C_GRANITE {
            // Decomposed granite raked flush: pale tan grit, damper and
            // darker round the trunk.
            fill = tex(SOIL, p, dx, dy, SOIL_M * 0.5);
            fill.albedo = vec3(luma(fill.albedo) / 0.1) * vec3(0.5, 0.35, 0.19) * (0.9 + 0.2 * noise(p, 0.5, 163u));
            fill.albedo *= mix(0.8, 1.0, smoothstep(0.3, 0.65, r));
            fill.n *= 0.5;
            fill.rough = 0.95;
        } else {
            // Shredded bark: warm brown chips, paler where they have dried.
            fill = tex(SOIL, p, dx, dy, SOIL_M);
            fill.albedo *= vec3(0.78, 0.55, 0.38) * (0.75 + 0.5 * noise(p, 0.1, 154u));
            fill.n += (vec2(noise(p, 0.07, 164u), noise(p, 0.07, 165u)) - 0.5) * 0.8;
        }
        if kind == C_GRATE {
            // Cast iron weathered to a dusty grey, in rings of slots round
            // an opening for the trunk; through the slots, the bark in shade.
            let slot = line(off_grid(edge, 0.06), 0.025, wm) * step(0.3, r);
            let iron = vec3(0.1, 0.095, 0.088) * (0.85 + 0.3 * noise(p, 0.4, 155u)) + vec3(0.03, 0.012, 0.0) * noise(p, 0.2, 156u);
            let grate = Look(mix(iron, fill.albedo * 0.35, slot), vec2(0.0), mix(0.55, 0.95, slot), 0.5 * (1.0 - slot));
            fill = blend(grate, fill, 1.0 - step(0.3, r));
        }
        return blend(curb, fill, inner);
    }
    if kind == C_SAND {
        // Pale sand: the soil's grain, lighter and yellower, scuffed.
        var s = tex(SOIL, p, dx, dy, SOIL_M);
        s.albedo = vec3(luma(s.albedo) / 0.1) * vec3(0.42, 0.36, 0.26) * (0.9 + 0.2 * noise(p, 1.5, 153u));
        s.rough = 0.95;
        return s;
    }
    // Concrete, its broom marks across the slabs; or a round plaza's rings.
    var look = tex(CONCRETE, q.yx, dq.yx, dr.yx, CONCRETE_M);
    // Weathered: bleached in the sun, greyer in the grime.
    look.albedo *= 0.88 + 0.24 * noise(p, 6.0, 141u);
    var joint = 0.0;
    var sealed = 0.0;
    var cell = vec2<i32>(0);
    // How much of a slab or paver a pixel spans.
    var spans = 1.0;
    if kind == C_CONCRETE && size.x > 0.0 {
        // Tooled joints between slabs, each slab poured a shade of its own.
        cell = vec2<i32>(floor(q / size));
        joint = max(line(off_grid(q.x, size.x), TOOLED_W, w.x), line(off_grid(q.y, size.y), TOOLED_W, w.y));
        spans = max(w.x, w.y) / min(size.x, size.y);
        if size.y < 0.5 {
            // A header band, poured apart from the paving either side of
            // it: a shade darker and greyer, so it reads as a line.
            look.albedo *= vec3(0.8, 0.8, 0.79);
        }
        if size.x == size.y {
            // A plaza's expansion joints, every fourth: sawn and filled with
            // dark sealant, one line narrower and darker than a tooled joint.
            let d = vec2(off_grid(q.x, 4.0 * size.x), off_grid(q.y, 4.0 * size.y));
            sealed = max(line(d.x, 0.012, w.x), line(d.y, 0.012, w.y));
        }
    } else if kind != C_CONCRETE {
        // Rings `size.x` wide of pavers `size.y` long round them, buff and
        // a darker red-grey in turn.
        let r = length(q);
        let around = atan2(q.y, q.x) * r;
        cell = vec2<i32>(i32(floor(r / size.x)), i32(floor(around / size.y)));
        let wr = length(w);
        let dark = square(r / (2.0 * size.x), wr / (2.0 * size.x));
        look.albedo *= mix(vec3(1.08, 1.02, 0.92), vec3(0.8, 0.66, 0.58), dark);
        joint = max(line(off_grid(r, size.x), 0.015, wr), line(off_grid(around, size.y), 0.01, wr) * step(size.x, r));
        spans = wr / size.y;
    }
    // Each its own shade, until they are too small to tell apart.
    look.albedo *= 1.0 + (0.1 * cell_rnd(cell, seed) - 0.05) * (1.0 - smoothstep(0.25, 0.5, spans));
    look.albedo *= 1.0 - TOOLED * joint;
    look.rough = mix(look.rough, 1.0, joint * 0.5);
    look.albedo *= 1.0 - 0.75 * sealed;
    look.rough = mix(look.rough, 0.7, sealed);
    // Spills and leaf stains here and there, and gum, sharper near the car.
    let stain = smoothstep(0.65, 0.92, noise(p, 1.6, 143u) * 0.6 + noise(p, 0.25, 144u) * 0.4);
    look.albedo *= 1.0 - 0.2 * stain * (0.4 + 0.6 * detail(pix));
    return look;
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
    let udx = dpdx(in.uv);
    let udy = dpdy(in.uv);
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
        look = terrain(flat, fdx, fdy, in.color, in.uv, uvw, pix);
    } else if part == 1 {
        let code = u32(round(in.color.r));
        let surface = code / 4u;
        let flags = code % 4u;
        let age = in.color.g;
        let len = in.color.b;
        if surface == S_ASPHALT || surface == S_FREEWAY {
            look = asphalt(flat, fdx, fdy, in.uv.x, vec2(in.color.a, in.uv.y), age, len, flags, surface == S_ASPHALT, pix);
        } else if surface == S_GUTTER {
            look = gutter(flat, fdx, fdy, in.uv.x, in.uv.y, age, len, flags, uvw);
        } else if surface == S_CURB {
            // Alpha holds the height of the road beside it.
            look = curb(side, sdx, sdy, world.y - in.color.a, flags == 1u, age);
            walled = true;
        } else if surface == S_WALK {
            look = walk(flat, fdx, fdy, in.uv.x, in.uv.y, age, uvw);
        } else if surface == S_TRACK {
            look = track(flat, fdx, fdy, in.uv.x, in.uv.y, flags == 1u, uvw);
        } else if surface == S_DECK {
            walled = abs(N.y) < 0.5;
            if walled {
                look = deck(side, sdx, sdy);
            } else {
                look = deck(flat, fdx, fdy);
            }
        } else if surface == S_RAIL {
            look = steel(side);
        } else {
            look = strip(flat, fdx, fdy, in.uv.x, age, uvw);
        }
    } else if part == 2 {
        look = paint(flat, fdx, fdy, in.color.rgb, &alpha);
    } else {
        let kind = u32(round(in.color.r));
        if kind == C_BED {
            look = bed(flat, fdx, fdy, in.uv, in.color.gba, pix);
        } else if kind == C_LAWN {
            look = lawn(flat, fdx, fdy, in.uv, in.color.gba, pix);
        } else if kind == C_BANK {
            look = bank(flat, fdx, fdy, pix);
        } else {
            let seed = u32(round(in.color.a));
            look = campus(flat, fdx, fdy, kind, in.color.gb, seed, in.uv, udx, udy, uvw, pix);
        }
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
    let lamps = lamplight(lamp_map, lamp_sampler, world, 4.0, in.world_position.xyz);
    pbr.material.emissive = vec4(look.albedo * lamps, 0.0);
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
