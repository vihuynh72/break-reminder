// The cars' shader. One material draws every traffic and parked car: a
// vertex says what its surface is and its color (see body.rs), and the
// mesh's tag gives the car's paint, which lamps are lit, how fast its wheels
// turn and a number of its own (see finish.rs). Glass is traced into the
// cabin behind it: seats, head rests, a driver, and the day through the
// windows on the far side, so it keeps its depth as the car is passed. After
// dark whoever drives has the lamps on, and the streetlights fall on all.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_functions::{get_local_from_world, get_tag},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::{lights, view},
};
import pitstop_game::world::lamplight::{evening, place, shed};

@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

struct Looks {
    // The paints' colors, linear, and how much flake each has.
    paints: array<vec4<f32>, 16>,
    // For each body four: the front and back of its cabin along the car, the
    // foot and head of its windows; half its cabin's width, its two rows of
    // seats, and 1 where a wall stands behind the seats; where its doors
    // part; then how far out from the middle the gap round its trunk or
    // tailgate is, between which heights, and 1 if it parts in the middle.
    plans: array<vec4<f32>, 40>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> looks: Looks;
@group(constants::MATERIAL_BIND_GROUP) @binding(50) var lamp_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(51) var lamp_sampler: sampler;

// What a surface is, numbered as in body.rs.
const PAINT: u32 = 0u;
const TRIM: u32 = 1u;
const METAL: u32 = 2u;
const GLASS: u32 = 3u;
const HEAD: u32 = 4u;
const TAIL: u32 = 5u;
const LEFT: u32 = 6u;
const RIGHT: u32 = 7u;
const WHEEL: u32 = 8u;
const PLATE: u32 = 9u;
const GRILLE: u32 = 10u;

// The tag's bits, as in finish.rs.
const LIT: u32 = 8u;
const ROLL: u32 = 12u;
const SEED: u32 = 16u;
const DRIVEN: u32 = 1u << 5u;

// The green of the fill light in the afternoon, as sky.rs has it, which what
// shows through the glass is as bright as.
const AFTERNOON: f32 = 21900.0;
// How high above a lamp's foot its light still falls on cars, m.
const REACH: f32 = 8.0;

fn rnd(seed: u32) -> f32 {
    let s = seed * 747796405u + 2891336453u;
    let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return f32(((w >> 22u) ^ w) >> 8u) / 16777216.0;
}

// 1 between `a` and `b`, with edges `w` wide.
fn span(x: f32, a: f32, b: f32, w: f32) -> f32 {
    return smoothstep(a - w, a + w, x) * (1.0 - smoothstep(b - w, b + w, x));
}

// 1 inside an ellipse about `c`, with an edge `w` wide.
fn oval(q: vec2<f32>, c: vec2<f32>, r: vec2<f32>, w: f32) -> f32 {
    return 1.0 - smoothstep(1.0 - w / r.x, 1.0 + w / r.x, length((q - c) / r));
}

// How much of a pixel `w` meters across, `d` off its middle, a gap a
// centimeter wide takes.
fn gap(d: f32, w: f32) -> f32 {
    let half = 0.5 * w;
    return clamp((min(d + half, 0.005) - max(d - half, -0.005)) / w, 0.0, 1.0);
}

// How much of a pixel at `p` in the car's frame, facing `n`, `dp` across,
// is gap round the doors or the trunk of body `k`.
fn gaps(p: vec3<f32>, n: vec3<f32>, dp: vec3<f32>, k: u32) -> f32 {
    let w = dp + 1e-4;
    if abs(n.x) > 0.6 {
        let d = p.z - looks.plans[4u * k + 2u];
        return max(max(gap(d.x, w.z), gap(d.y, w.z)), max(gap(d.z, w.z), gap(d.w, w.z)));
    }
    let gate = looks.plans[4u * k + 3u];
    if n.z < 0.5 || p.y > gate.z || p.y < gate.y - 0.01 {
        return 0.0;
    }
    let sides = max(gap(abs(p.x) - gate.x, w.x), gate.w * gap(p.x, w.x));
    return max(sides, step(abs(p.x), gate.x) * gap(p.y - gate.y, w.y));
}

// What shows through the glass of cabin `k` from `p` along `d`, both in the
// car's frame, as light the camera's exposure leaves alone. `w`: meters a
// pixel.
fn through(p: vec3<f32>, d: vec3<f32>, k: u32, driven: bool, w: f32) -> vec3<f32> {
    let a = looks.plans[4u * k];
    let b = looks.plans[4u * k + 1u];
    let v = select(d, vec3(1e-4), abs(d) < vec3(1e-4));
    let side = max((sign(v.x) * b.x - p.x) / v.x, 0.0);
    let end = max((select(a.y, a.x, v.z < 0.0) - p.z) / v.z, 0.0);
    let lid = max((select(a.z - 0.3, a.w + 0.02, v.y > 0.0) - p.y) / v.y, 0.0);
    let t = min(side, min(end, lid));
    let q = p + v * t;
    // The day outside the window the view leaves by.
    var open = span(q.y, a.z + 0.03, a.w - 0.08, w);
    if t == side {
        open *= 1.0 - span(q.z, b.y - 0.06, b.y + 0.06, w);
        open *= span(q.z, a.x + 0.2, mix(a.y - 0.25, b.y + 0.1, b.w), w);
    } else if t == end {
        open *= 1.0 - smoothstep(0.86 * b.x - w, 0.86 * b.x + w, abs(q.x));
        open *= 1.0 - b.w * step(0.0, v.z);
    } else {
        open = 0.0;
    }
    let day = mix(vec3(0.1, 0.1, 0.095), vec3(0.42, 0.47, 0.52), smoothstep(-0.12, 0.1, d.y));
    let liner = 0.035 * step(0.0, v.y) * step(lid, t + 1e-3);
    var seen = mix(vec3(0.008 + liner), day * 0.55, open);
    // The rows of seats the view passes on the way.
    for (var row = 0u; row < 2u; row++) {
        let at = select(b.z, b.y, row == 0u);
        let far = (at - p.z) / v.z;
        if at > 50.0 || far < 0.0 || far > t {
            continue;
        }
        let s = p + v * far;
        let u = vec2(abs(s.x), s.y - a.z);
        var solid = span(u.x, 0.13, 0.62, w + 0.01) * (1.0 - smoothstep(0.04 - w, 0.1 + w, u.y));
        solid = max(solid, span(u.x, 0.26, 0.5, w + 0.015) * span(u.y, 0.12, 0.29, w + 0.02));
        solid = max(solid, span(u.x, 0.345, 0.415, w) * span(u.y, 0.0, 0.2, w));
        if driven && row == 0u {
            let m = vec2(s.x, s.y - a.z);
            solid = max(solid, oval(m, vec2(-0.38, 0.27), vec2(0.09, 0.125), w));
            solid = max(solid, oval(m, vec2(-0.38, -0.02), vec2(0.25, 0.17), w));
        }
        seen = mix(seen, vec3(0.012, 0.012, 0.013), solid);
    }
    return seen;
}

// A plate's lettering: seven marks of random bars, unlike any plate's.
fn lettering(uv: vec2<f32>, seed: u32, fine: f32) -> f32 {
    let x = (uv.x - 0.07) / 0.86 * 7.0;
    let y = (uv.y - 0.2) / 0.5;
    if x < 0.0 || x >= 7.0 || y < 0.0 || y >= 1.0 {
        return 0.0;
    }
    let mark = u32(x);
    let cell = vec2<u32>(vec2((fract(x) - 0.14) / 0.72 * 3.0, y * 5.0));
    let inside = step(0.14, fract(x)) * step(fract(x), 0.86);
    let on = step(0.42, rnd(seed * 97u + mark * 31u + cell.x * 7u + cell.y));
    return mix(0.45, inside * on, fine);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr = pbr_input_from_standard_material(in, is_front);
    // The engine leaves the coat's normal out where a prepass drew the scene's.
    pbr.clearcoat_N = pbr.N;
    // Derivatives only in uniform control flow, so here.
    let duv = fwidth(in.uv);
    let what = u32(round(in.color.a));
    let tag = get_tag(in.instance_index);
    let seed = tag >> SEED;
    let drawn = in.world_position.xyz;
    let first = textureLoad(lamp_map, vec2(0), 0);
    let here = textureSampleLevel(lamp_map, lamp_sampler, place(first, drawn), 0.0);
    let running = select(0.0, step(0.01, evening(first)), (tag & DRIVEN) != 0u);
    let to_car = get_local_from_world(in.instance_index);
    let p = (to_car * in.world_position).xyz;
    let dp = fwidth(p);
    let w = 0.5 * length(dp);
    let facing = normalize((to_car * vec4(in.world_normal, 0.0)).xyz);
    let up = facing.y;

    var color = in.color.rgb;
    var rough = 0.6;
    var metal = 0.0;
    var refl = 0.3;
    var coat = 0.0;
    var glow = vec3(0.0);
    if what == PAINT {
        let paint = looks.paints[tag & 15u];
        color *= paint.rgb * (1.0 - 0.75 * gaps(p, facing, dp, u32(round(in.uv.x))));
        // The base coat takes none of the fill light's reflection, which is
        // the same white veil from every side; the sky shows in the clear
        // coat over it, and flake catches the sun.
        rough = 0.38;
        metal = 0.5 * paint.a;
        refl = 0.1;
        coat = 1.0;
    } else if what == METAL {
        rough = 0.16;
        metal = 1.0;
    } else if what == GLASS {
        let eye = (to_car * vec4(view.world_position, 1.0)).xyz;
        let k = u32(round(in.uv.x));
        glow = color * through(p, normalize(p - eye), k, (tag & DRIVEN) != 0u, w);
        // Posts between the doors, which a body far off has no pieces for.
        let doors = looks.plans[4u * k + 2u];
        let posts = max(span(p.z, doors.y - 0.045, doors.y + 0.045, w), span(p.z, doors.w - 0.045, doors.w + 0.045, w));
        glow *= (1.0 - posts * step(0.5, abs(facing.x))) * lights.ambient_color.g / AFTERNOON;
        color = vec3(0.004);
        rough = 0.06;
        refl = 0.5;
    } else if what == HEAD {
        // Two round lamps in a dark housing over a bright strip.
        let lit = max(f32((tag >> LIT) & 1u), running);
        let lamps = max(oval(in.uv, vec2(0.33, 0.6), vec2(0.17, 0.27), 0.02), oval(in.uv, vec2(0.72, 0.6), vec2(0.17, 0.27), 0.02));
        let strip = span(in.uv.y, 0.07, 0.22, duv.y);
        color = mix(vec3(0.03), vec3(0.45, 0.46, 0.47), max(lamps, strip));
        glow = strip * vec3(0.8, 0.82, 0.85) + lit * lamps * vec3(1.6, 1.55, 1.4);
        rough = 0.12;
        refl = 0.5;
        coat = 1.0;
    } else if what == TAIL {
        // Red lens over a dark housing: a bright band within a dimmer rim.
        let lit = max(f32((tag >> (LIT + 1u)) & 1u), 0.35 * running);
        let rim = span(in.uv.x, 0.03, 0.97, 0.03) * span(in.uv.y, 0.08, 0.92, 0.07);
        let band = span(in.uv.x, 0.08, 0.92, 0.05) * span(in.uv.y, 0.3, 0.78, 0.1);
        let rib = mix(1.0, 0.8 + 0.4 * step(0.5, fract(in.uv.x * 9.0)), 1.0 - smoothstep(0.02, 0.05, duv.x));
        color *= mix(0.25, 1.0, rim) * mix(0.55, 1.15, band) * rib;
        glow = lit * vec3(0.9, 0.01, 0.0) * (0.22 * rim + 0.85 * band) * rib;
        rough = 0.12;
        refl = 0.5;
        coat = 1.0;
    } else if what == LEFT || what == RIGHT {
        let lit = f32((tag >> (LIT + what - 4u)) & 1u);
        glow = lit * vec3(1.5, 0.5, 0.0);
        rough = 0.12;
        refl = 0.5;
        coat = 1.0;
    } else if what == WHEEL {
        // The wheel's face, uv from its middle, the tire's tread at 1. Its
        // spokes smear into rings as it turns faster than frames can show.
        let rho = length(in.uv);
        let e = max(duv.x, duv.y);
        let kind = seed % 4u;
        // How many spokes, how much of the wheel they fill, and how light.
        var wheels = array(vec3(5.0, 0.42, 0.4), vec3(10.0, 0.5, 0.33), vec3(7.0, 0.45, 0.07), vec3(5.0, 0.72, 0.36));
        let count = wheels[kind].x;
        let share = wheels[kind].y;
        let light = wheels[kind].z;
        let turn = abs(fract(atan2(in.uv.y, in.uv.x) * count / 6.2831853) - 0.5) * 2.0;
        let blur = min(f32((tag >> ROLL) & 3u) * 0.34 + e * count / max(rho, 0.05), 1.0);
        // Spokes broaden toward the hub.
        let wide = clamp(share + 0.35 * (0.45 - rho), 0.0, 1.0);
        let spoke = mix(1.0 - smoothstep(wide - 0.06 - blur, wide + 0.06 + blur, turn), wide, blur * blur);
        let hub = 1.0 - smoothstep(0.17 - e, 0.17 + e, rho);
        let ring = smoothstep(0.62 - e, 0.62 + e, rho);
        // Behind the spokes, the brake's disc in the dark of the wheel.
        let behind = mix(0.012, 0.07, span(rho, 0.2, 0.42, e + 0.01));
        let rim = mix(behind, light, max(spoke, max(hub, ring))) * mix(1.0, 0.6, span(rho, 0.055, 0.075, e));
        let tire = smoothstep(0.7 - e, 0.7 + e, rho);
        let wall = 0.026 + 0.012 * span(rho, 0.78, 0.86, e + 0.01);
        color = vec3(mix(rim, wall, tire));
        rough = mix(0.34, 0.85, tire);
        metal = mix(0.55, 0.0, tire);
    } else if what == PLATE {
        let fine = 1.0 - smoothstep(0.03, 0.09, duv.x);
        color = mix(color, vec3(0.012, 0.02, 0.09), lettering(in.uv, seed, fine));
        color = mix(color, vec3(0.3, 0.03, 0.03), 0.7 * span(in.uv.x, 0.3, 0.7, 0.01) * span(in.uv.y, 0.8, 0.9, duv.y));
        // The back one has a lamp of its own.
        glow = 0.3 * running * step(0.5, facing.z) * color;
        rough = 0.5;
    } else if what == GRILLE {
        // Bars, uv in meters.
        let bars = span(fract(in.uv.y / 0.045), 0.3, 0.7, 0.04 + duv.y / 0.045);
        color = mix(vec3(0.006), color, bars);
        rough = 0.35;
    }

    pbr.material.base_color = vec4(color, 1.0);
    pbr.material.perceptual_roughness = rough;
    pbr.material.metallic = metal;
    pbr.material.reflectance = vec3(refl);
    pbr.material.clearcoat = coat;
    // From above, so roofs and shoulders take the most of the streetlights',
    // sides some, and what faces down only what the road throws back.
    let takes = mix(0.12, 1.0, smoothstep(-0.6, 1.0, pbr.N.y));
    glow += color * takes * shed(here, drawn.y, REACH, drawn);
    pbr.material.emissive = vec4(glow, 0.0);
    // The road hides the sky from what faces down and from what is low.
    let shade = mix(0.3, 1.0, smoothstep(-0.7, 0.2, up)) * mix(0.55, 1.0, smoothstep(0.15, 0.7, p.y));
    pbr.diffuse_occlusion *= shade;
    // What a smooth surface gives back below the skyline is the street, not
    // the sky.
    let r = reflect(-pbr.V, pbr.N);
    pbr.specular_occlusion *= mix(0.12, 1.0, smoothstep(-0.04, 0.22, r.y));
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
