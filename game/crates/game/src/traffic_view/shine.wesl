// What the smooth surfaces of a car give back, the player's (lamplit.wesl)
// and every other's (finish.wesl), and how their paint takes the light. The
// engine knows of the sky alone, and gives the light that ground and walls
// throw into the shade back off paint and glass as if from all round, a
// milky veil over both. Here that light comes from what throws it: a street
// drawn in a few strokes, the road under the car, trees along the curb,
// houses and gaps behind them, and the sky over their broken edge. It stands
// still in the world, so it runs over the car as the car drives.

import bevy_pbr::render::{
    mesh_view_bindings::{fog, lights, view},
    pbr_functions::calculate_F0,
    pbr_lighting::{EnvBRDFApprox, F_AB, F_Schlick},
    pbr_types::PbrInput,
};
import pitstop_game::world::lamplight::ROAD_LAMP;

// From the middle of a street to its trees and to its houses, how far down it
// one sees, and how much of it a lot and a tree take, m. The street repeats
// with every tile, 512 m, so it stays as it is when another is drawn at zero.
const CURB: f32 = 7.0;
const HOUSES: f32 = 15.0;
const FAR: f32 = 110.0;
const LOT: f32 = 16.0;
const TREE: f32 = 8.0;
// How high the streetlights hang, m, and what the map of their light holds
// right under one, as lamps.rs has it.
const HUNG: f32 = 9.0;
const UNDER: f32 = 0.45;
// The sky in the reflection is as bright as the engine's and far less blue,
// which would turn red paint purple: this much of the engine's own, and the
// rest from the haze at its foot, white by day and warm in the evening. That
// is so many times as bright after dark, when the engine's is black.
const SKY: f32 = 0.25;
const NIGHT: f32 = 3.0;
// From this roughness to that, surfaces give back less and less of a picture.
const MATTE: vec2<f32> = vec2(0.6, 0.8);

// Paint is a base coat under a clear one. The base takes almost none of the
// fill light's reflection, so its color stays deep in the shade, and the
// flake in it, up to this share of metal, catches the sun.
const BASE_ROUGHNESS: f32 = 0.38;
const BASE_REFLECTANCE: f32 = 0.1;
const FLAKE: f32 = 0.5;
// How much the clear coat gives back seen straight on: more than the 0.04 it
// would, so that a dark car shows its shape.
const COAT: f32 = 0.07;

struct Seen {
    // The light of what stands there, as the camera's exposure has it.
    light: vec3<f32>,
    // How much of the view is open sky.
    sky: f32,
}

fn rnd(seed: u32) -> f32 {
    let s = seed * 747796405u + 2891336453u;
    let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return f32(((w >> 22u) ^ w) >> 8u) / 16777216.0;
}

// 1 between `a` and `b`, with edges `w` wide.
fn span(x: f32, a: f32, b: f32, w: f32) -> f32 {
    return smoothstep(a - w, a + w, x) * (1.0 - smoothstep(b - w, b + w, x));
}

// The street as a mirror at `p`, `high` over the ground, shows it along `r`.
// It runs square to `side`; `soft` is how wide a view a pixel takes in,
// radians, and `dark` how far the streetlights are up.
fn street(p: vec2<f32>, high: f32, r: vec3<f32>, side: vec2<f32>, soft: f32, dark: f32) -> Seen {
    let flat = max(length(r.xz), 1e-3);
    let d = r.xz / flat;
    let rise = r.y / flat;
    let across = dot(d, side);
    let off = max(abs(across), 1e-3);
    // Along the street, by the one of the world's axes that is nearer to it.
    let here = select(p.x, p.y, abs(side.x) > abs(side.y));
    let ahead = select(d.x, d.y, abs(side.x) > abs(side.y));
    // Each side of it has houses and trees of its own.
    let own = select(0u, 512u, across > 0.0);
    // The side the sun is not on has it on its walls.
    let sun = lights.directional_lights[0].direction_to_light;
    let lit = 1.0 + max(-sign(across) * dot(side, sun.xz), 0.0);

    // Houses of many heights, one lot in four open but for a hedge.
    let to = min(HOUSES / off, FAR);
    let along = here + ahead * to;
    let up = high + to * rise;
    let w = 0.3 + to * soft;
    let blurred = smoothstep(0.2 * LOT, LOT, w);
    let lot = own + u32(i32(floor(along / LOT)) & 31);
    let house = rnd(lot + 64u) < 0.75;
    let top = mix(select(1.5, 3.5 + 7.0 * rnd(lot), house), 5.5, blurred);
    let panes = span(fract(along / 4.0), 0.3, 0.7, w / 4.0) * span(fract(up / 3.3), 0.3, 0.72, w / 3.3);
    var front = mix(vec3(0.16, 0.13, 0.10), vec3(0.50, 0.46, 0.40), rnd(lot + 32u));
    // By day windows crowded together by the car's curve would look like dirt.
    front *= 1.0 - 0.4 * panes * (1.0 - smoothstep(0.5, 1.5, w));
    front = mix(select(vec3(0.035, 0.05, 0.02), front, house), vec3(0.20, 0.18, 0.15), blurred);

    // The road, darkest right under the car, and the walk along it.
    let t = min(high / max(-rise, 1e-3), to);
    let ground = mix(0.11, 0.3, smoothstep(to - 5.0 - w, to - 5.0 + w, t))
        * mix(0.3, 1.0, smoothstep(0.2, 1.8, t)) * (1.0 + 0.8 * max(sun.y, 0.0));

    // Before the houses the crowns of trees, at not quite every other place;
    // where the car's curve crowds them together, their shade alone.
    let near = min(CURB / off, FAR);
    let row = here + ahead * near;
    let stem = own + 128u + u32(i32(floor(row / TREE)) & 63);
    let big = rnd(stem + 64u);
    let crown = vec2((fract(row / TREE) - 0.5) * TREE / (3.0 + 1.4 * big), (high + near * rise - 5.6 - 1.6 * big) / (2.3 + 1.2 * big));
    let edge = min(0.12 + 0.4 * near * soft, 1.0);
    let tree = step(rnd(stem), 0.45) * (1.0 - smoothstep(1.0 - edge, 1.0 + edge, length(crown)));
    let leaf = mix(tree, 0.25 * (1.0 - smoothstep(0.5, 1.5, abs(crown.y))), smoothstep(0.05, 0.2, near * soft / TREE));

    var seen: Seen;
    seen.sky = smoothstep(top - w, top + w, up) * (1.0 - leaf);
    // Hedges, people and parked cars hide the foot of the houses: a sharp one
    // would part a flat door in two colors.
    let foot = w + 0.6;
    let stands = mix(mix(vec3(ground), front * lit, smoothstep(-foot, foot, up)), vec3(0.035, 0.05, 0.02) * lit, leaf);
    seen.light = stands * lights.ambient_color.rgb * view.exposure;
    // After dark, a light in some of the windows.
    let window = u32(i32(floor(along / 4.0)) & 127) + 128u * u32(max(up, 0.0) / 3.3);
    let glow = dark * panes * (1.0 - blurred) * (1.0 - leaf) * step(0.6, rnd(own + window)) * select(0.0, 1.0, house);
    seen.light = (seen.light + glow * vec3(1.0, 0.7, 0.4)) * (1.0 - seen.sky);
    let pale = mix(1.0, NIGHT, dark) * (0.15 + 0.9 * exp(-2.5 * max(rise, 0.0)));
    seen.light += seen.sky * pale * min(fog.base_color.rgb, fog.base_color.rrr);
    return seen;
}

// Where the view from `p` along `r` passes the streetlights' height.
fn aloft(p: vec3<f32>, high: f32, r: vec3<f32>) -> vec3<f32> {
    return p + r * (HUNG - high) / max(r.y, 0.05);
}

// The streetlight seen there along `r`, from what their map holds under it.
fn lamp(here: f32, r: vec3<f32>, dark: f32) -> vec3<f32> {
    let near = min(here / (UNDER * max(dark, 0.01)), 1.0);
    return dark * 12.0 * pow(near, 16.0) * smoothstep(0.03, 0.12, r.y) * ROAD_LAMP;
}

// A base coat's color as it looks under the clear one, which throws light
// back down on it: darker and deeper, the less so the more flake it has.
fn under_coat(color: vec3<f32>, flake: f32) -> vec3<f32> {
    let back = mix(0.45, 0.2, flake);
    return color * (1.0 - back) / (1.0 - back * color);
}

// How much of the fill light reaches a surface that turns up by `up` at the
// height `high`: the road hides it from what faces down and from what is low.
fn fill(up: f32, high: f32) -> f32 {
    return mix(0.3, 1.0, smoothstep(-0.7, 0.2, up)) * mix(0.55, 1.0, smoothstep(0.15, 0.7, high));
}

// Readies `pbr` for the engine's lighting, and returns the light to add to
// what that makes of it. `bare` is how much of what is `seen` the rest of
// the car does not hide: the engine's own guess at that is grain on anything
// smooth, and on glass is about what is behind it.
fn shine(pbr: ptr<function, PbrInput>, seen: Seen, bare: f32) -> vec3<f32> {
    let m = (*pbr).material;
    let coated = m.clearcoat > 0.0;
    let facing = max(dot((*pbr).N, (*pbr).V), 1e-4);
    let clear = select(1.0 - smoothstep(MATTE.x, MATTE.y, m.perceptual_roughness), 1.0, coated);
    // The coat lies over the rest, which gets and gives what it lets by.
    let takes = m.clearcoat * F_Schlick(0.04, 1.0, facing);
    let gives = m.clearcoat * F_Schlick(COAT, 1.0, facing);
    let f0 = calculate_F0(m.base_color.rgb, m.metallic, m.reflectance);
    let base = EnvBRDFApprox(f0, F_AB(m.perceptual_roughness, facing)) * saturate(dot(f0, vec3(16.5)));
    (*pbr).diffuse_occlusion *= 1.0 - takes;
    let veil = base * lights.ambient_color.rgb * view.exposure * (*pbr).diffuse_occlusion;
    let light = bare * (gives + base * (1.0 - takes)) * seen.light;
    let sky = bare * SKY * seen.sky * select(1.0, gives / max(takes, 1e-4), coated);
    (*pbr).specular_occlusion = mix((*pbr).specular_occlusion, sky, clear);
    return clear * (light - veil);
}
