// The facade shader. It paints building walls and roofs from the numbers
// each vertex carries (see facade.rs): uv.x counts bays along a facade and
// uv.y meters up from the ground floor, so windows follow floors on any wall.
// Openings are set into the wall: the view is traced into each recess, so
// jambs, heads and sills show and catch the sun, and through glass into a
// room behind it, so windows keep their depth as the car passes. Rooms glow
// a little rather than take the sun, as rooms seen through glass do.
// Detail too small to draw fades to the facade's average color. Landmarks'
// glass shows rooms of the kinds a campus and a downtown have, laid out in
// the world along the wall, within a reach the quality level sets.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::view,
};

import pitstop_game::world::lamplight::lamplight;

@if(SCREEN_SPACE_AMBIENT_OCCLUSION)
import bevy_pbr::render::mesh_view_bindings::screen_space_ambient_occlusion_texture;
@if(SCREEN_SPACE_AMBIENT_OCCLUSION)
import bevy_pbr::render::pbr_lighting::perceptualRoughnessToRoughness;
@if(SCREEN_SPACE_AMBIENT_OCCLUSION)
import bevy_pbr::ssao::utils::ssao_multibounce;

// x, z: the render origin; y: how far off rooms behind landmarks' glass
// are drawn, meters (facade.rs).
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> settings: vec4<f32>;

// The share of homes (x), offices (y) and shops (z) with their lights on,
// and how dark it is outside (w), 0 by day to 1 (facade.rs).
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> lit_up: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var lamp_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var lamp_sampler: sampler;

// The paints below are given as they look; buildings reflect this share of
// it, so sunlit walls sit in the same range as the walks and roads.
const ALBEDO: f32 = 0.75;
// How bright a room behind glass shows, as emitted light that the camera's
// exposure leaves alone: rooms are dim beside the day outside, so glass in
// a sunlit wall reads a tenth or so as light as the wall.
const INDOOR: f32 = 0.06;
// How much brighter than that a room with its lamps on shows after dark,
// and what is left of one with them off.
const LAMPLIT: f32 = 5.0;
const UNLIT: f32 = 0.08;
// The same for a shop with the strongest lamps, dimmer than they are, as a
// window full of light flattens all that stands in it.
const SHOP_LIT: f32 = 4.0;
// How bright a white shop sign is, lit from within.
const SIGN_LIT: f32 = 0.8;

// Building kinds, numbered as in buildings.rs.
const HOUSE: u32 = 0u;
const APARTMENT: u32 = 1u;
const MIXED: u32 = 2u;
const SHOP: u32 = 3u;
const OFFICE: u32 = 4u;
const TOWER: u32 = 5u;
const GARAGE: u32 = 6u;
const WAREHOUSE: u32 = 7u;
const SHED: u32 = 8u;

// Surfaces other than walls with windows, numbered as in facade.rs.
const ROOF: i32 = 1;
const DECK: i32 = 2;
const PLAIN: i32 = 3;
const UNIT: i32 = 4;
const PAINT: i32 = 5;
const SLATS: i32 = 6;
const TILE: i32 = 7;
const STUCCO: i32 = 8;
const CANVAS: i32 = 9;
const STRIPES: i32 = 10;
const TRIM: i32 = 11;
const BRICK: i32 = 12;
const SOLAR: i32 = 13;
const PANELS: i32 = 14;
const INK: i32 = 15;
const SIGN: i32 = 16;

// Rooms behind glass.
const HOME: u32 = 0u;
const WORK: u32 = 1u;
const STORE: u32 = 2u;
const LOBBY: u32 = 3u;
const PARKING: u32 = 4u;
// and behind landmarks' glass, numbered as Room in facade.rs.
const CLASSROOM: u32 = 5u;
const LAB: u32 = 6u;
const STACKS: u32 = 7u;
const DINING: u32 = 8u;
const GYM: u32 = 9u;
const STAIR: u32 = 10u;
const SERVICE: u32 = 11u;
const FITNESS: u32 = 12u;

// The building kind a wall's number marks landmarks' glass by.
const GLASS: u32 = 15u;

// Each facade's bays start at a multiple of this (buildings.rs).
const FACADE: u32 = 100u;
// A wall's number holds the building's below this, and its bays' width in
// eighths of a meter times this.
const BAYS: u32 = 4096u;
// How wide a street is from wall to wall, m, for what glass gives back.
const ACROSS: f32 = 26.0;
// The bit a wall's landmark render starts at in its number (facade.rs).
const RENDER: u32 = 20u;

struct Look {
    color: vec3<f32>,
    rough: f32,
    metal: f32,
    // Bevy's reflectance: 0.5 is the 4% of glass and most walls.
    refl: f32,
}

// A look with the way it faces, in facade space (x along the wall, y up,
// z out of it), and the light a room behind glass gives off.
struct Shade {
    look: Look,
    n: vec3<f32>,
    glow: vec3<f32>,
}

fn matte(color: vec3<f32>, rough: f32) -> Look {
    return Look(color, rough, 0.0, 0.5);
}

fn blend(a: Look, b: Look, t: f32) -> Look {
    return Look(
        mix(a.color, b.color, t),
        mix(a.rough, b.rough, t),
        mix(a.metal, b.metal, t),
        mix(a.refl, b.refl, t),
    );
}

fn solid(look: Look) -> Shade {
    return Shade(look, vec3(0.0, 0.0, 1.0), vec3(0.0));
}

fn mixs(a: Shade, b: Shade, t: f32) -> Shade {
    return Shade(blend(a.look, b.look, t), normalize(mix(a.n, b.n, t)), mix(a.glow, b.glow, t));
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

fn rnd2(a: u32, b: u32) -> f32 {
    return rnd(pcg(a) ^ (b * 2654435761u));
}

// A number in [0, 1) for the unit cell holding p.
fn cell(p: vec2<f32>, seed: u32) -> f32 {
    let i = vec2<i32>(floor(p));
    return rnd((bitcast<u32>(i.x) * 73856093u) ^ (bitcast<u32>(i.y) * 19349663u) ^ seed);
}

// Smooth value noise in [0, 1].
fn noise(p: vec2<f32>, seed: u32) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let a = cell(i, seed);
    let b = cell(i + vec2(1.0, 0.0), seed);
    let c = cell(i + vec2(0.0, 1.0), seed);
    let d = cell(i + vec2(1.0, 1.0), seed);
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

fn srgb(c: vec3<f32>) -> vec3<f32> {
    return pow(c, vec3(2.2));
}

// 1 between a and b, 0 outside, with edges w wide.
fn span(x: f32, a: f32, b: f32, w: f32) -> f32 {
    return clamp(smoothstep(a - w, a + w, x) - smoothstep(b - w, b + w, x), 0.0, 1.0);
}

// 1 inside the box from lo to hi, with edges w wide.
fn inbox(p: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, w: vec2<f32>) -> f32 {
    return span(p.x, lo.x, hi.x, w.x) * span(p.y, lo.y, hi.y, w.y);
}

fn house_paint(r: f32) -> vec3<f32> {
    var c = array<vec3<f32>, 10>(
        vec3(0.87, 0.80, 0.66), vec3(0.93, 0.90, 0.82), vec3(0.94, 0.94, 0.92),
        vec3(0.80, 0.80, 0.78), vec3(0.70, 0.74, 0.66), vec3(0.72, 0.78, 0.83),
        vec3(0.92, 0.86, 0.64), vec3(0.88, 0.70, 0.60), vec3(0.78, 0.68, 0.54),
        vec3(0.62, 0.64, 0.66),
    );
    return srgb(c[min(u32(r * 10.0), 9u)]);
}

fn stucco_paint(r: f32) -> vec3<f32> {
    var c = array<vec3<f32>, 8>(
        vec3(0.85, 0.78, 0.65), vec3(0.78, 0.74, 0.68), vec3(0.90, 0.88, 0.84),
        vec3(0.76, 0.56, 0.44), vec3(0.66, 0.68, 0.70), vec3(0.82, 0.72, 0.55),
        vec3(0.58, 0.62, 0.58), vec3(0.88, 0.82, 0.74),
    );
    return srgb(c[min(u32(r * 8.0), 7u)]);
}

fn brick_paint(r: f32) -> vec3<f32> {
    var c = array<vec3<f32>, 4>(
        vec3(0.56, 0.31, 0.23), vec3(0.64, 0.40, 0.29), vec3(0.47, 0.28, 0.22),
        vec3(0.72, 0.56, 0.42),
    );
    return srgb(c[min(u32(r * 4.0), 3u)]);
}

fn concrete_paint(r: f32) -> vec3<f32> {
    var c = array<vec3<f32>, 5>(
        vec3(0.74, 0.73, 0.70), vec3(0.80, 0.77, 0.70), vec3(0.64, 0.64, 0.64),
        vec3(0.86, 0.85, 0.81), vec3(0.70, 0.66, 0.60),
    );
    return srgb(c[min(u32(r * 5.0), 4u)]);
}

fn glass_tint(r: f32) -> vec3<f32> {
    var c = array<vec3<f32>, 5>(
        vec3(0.40, 0.56, 0.60), vec3(0.38, 0.46, 0.58), vec3(0.52, 0.54, 0.56),
        vec3(0.50, 0.42, 0.34), vec3(0.30, 0.44, 0.42),
    );
    return srgb(c[min(u32(r * 5.0), 4u)]);
}

fn sign_paint(r: f32) -> vec3<f32> {
    var c = array<vec3<f32>, 6>(
        vec3(0.70, 0.12, 0.10), vec3(0.10, 0.25, 0.55), vec3(0.12, 0.40, 0.22),
        vec3(0.85, 0.70, 0.20), vec3(0.92, 0.92, 0.90), vec3(0.12, 0.12, 0.13),
    );
    return srgb(c[min(u32(r * 6.0), 5u)]);
}

// Window and door frames: white, black, bronze or bare aluminum.
fn frame_paint(r: f32) -> vec3<f32> {
    var c = array<vec3<f32>, 4>(
        vec3(0.92, 0.91, 0.88), vec3(0.13, 0.13, 0.14), vec3(0.30, 0.24, 0.18),
        vec3(0.66, 0.67, 0.68),
    );
    return srgb(c[min(u32(r * 4.0), 3u)]);
}

// The paint of a room's walls.
fn room_paint(r: f32) -> vec3<f32> {
    var c = array<vec3<f32>, 6>(
        vec3(0.92, 0.89, 0.82), vec3(0.95, 0.95, 0.93), vec3(0.85, 0.80, 0.70),
        vec3(0.78, 0.84, 0.86), vec3(0.88, 0.78, 0.70), vec3(0.80, 0.82, 0.74),
    );
    return srgb(c[min(u32(r * 6.0), 5u)]);
}

// Goods on a shelf: any color, darkish.
fn goods(r: f32) -> vec3<f32> {
    return srgb(0.25 + 0.6 * vec3(fract(r * 7.1), fract(r * 3.7), fract(r * 5.3)));
}

// The nominal bay of a kind in meters, for walls too small to measure.
fn bay_meters(kind: u32) -> f32 {
    var m = array<f32, 9>(3.2, 3.4, 3.6, 4.2, 3.0, 1.6, 8.0, 7.5, 3.0);
    return m[min(kind, 8u)];
}

// The paint of a parked car: mostly white, silver, grey and black, some
// dark red and blue, dimmed as in a garage's shade.
fn car_paint(r: f32) -> vec3<f32> {
    var c = array<vec3<f32>, 6>(
        vec3(0.80, 0.80, 0.78), vec3(0.58, 0.59, 0.60), vec3(0.34, 0.35, 0.36),
        vec3(0.06, 0.06, 0.07), vec3(0.42, 0.07, 0.06), vec3(0.10, 0.15, 0.30),
    );
    return srgb(c[min(u32(fract(r * 7.31) * 6.0), 5u)]) * 0.7;
}

// Parked cars nose-on against a garage's far wall at p, meters across and
// up from its floor, one in most stalls 2.6 m wide, some taller: a body to
// the belt, darker glass narrowing to the roof, lamps, a grille and dark
// wheels; their color, and in .a how much of p a car covers.
fn parked(p: vec2<f32>, seed: u32, w: f32) -> vec4<f32> {
    let stall = floor(p.x / 2.6);
    let r = cell(vec2(stall, 0.0), seed);
    let x = abs(p.x - stall * 2.6 - 1.3);
    let y = p.y / (1.0 + 0.3 * fract(r * 13.0));
    let body = span(x, -1.0, 0.9, w) * span(y, 0.18, 0.8, w);
    let cabin = span(x, -1.0, 0.86 - 0.3 * clamp((y - 0.8) / 0.5, 0.0, 1.0), w) * span(y, 0.8, 1.3, w);
    let wheel = span(x, 0.52, 0.84, w) * span(y, -1.0, 0.34, w);
    var c = car_paint(r) * mix(0.6, 1.0, smoothstep(0.2, 0.75, y));
    c = mix(c, srgb(vec3(0.70, 0.69, 0.64)), span(x, 0.56, 0.82, w) * span(y, 0.58, 0.68, w));
    c = mix(c, srgb(vec3(0.04)), span(x, -1.0, 0.34, w) * span(y, 0.34, 0.52, w));
    // The glass catches the sky over the opening, darker low down; the
    // roof's edge shows over it in the paint.
    let shine = srgb(vec3(0.88, 0.93, 1.0) * mix(0.12, 0.45, smoothstep(0.85, 1.25, y)));
    c = mix(c, mix(shine, car_paint(r), span(y, 1.21, 1.4, w)), cabin);
    c = mix(c, srgb(vec3(0.025)), wheel);
    return vec4(c, step(0.3, r) * max(max(body, cabin), wheel));
}

// The first row of a garage's cars, parked nose-in just behind its
// opening, as the view from q drifting `drift` a meter meets them: their
// color, in the daylight that reaches them from the opening, and how far
// back, or past `limit` where it misses them.
fn front_row(q: vec2<f32>, drift: vec2<f32>, floor: f32, seed: u32, limit: f32) -> vec4<f32> {
    let d = 0.9;
    let p = q + drift * d;
    let car = parked(vec2(p.x + 1.3, p.y - floor), seed + 5u, max(room_mpp, 0.01));
    if d < limit && car.a > 0.5 {
        return vec4(car.rgb * 4.0, d);
    }
    return vec4(0.0, 0.0, 0.0, limit + 1.0);
}

// Brick in running bond; far away, its average. The tops of the bricks
// catch the sky and their undersides shade, through the normal.
fn brick(p: vec2<f32>, color: vec3<f32>, seed: u32, dv: f32) -> Shade {
    let mortar = srgb(vec3(0.62, 0.60, 0.56));
    let far = mix(color, mortar, 0.15);
    let near = 1.0 - smoothstep(0.008, 0.025, dv);
    if near <= 0.0 {
        return solid(matte(far, 0.85));
    }
    let course = p.y / 0.077;
    let row = floor(course);
    let along = p.x / 0.205 + 0.5 * fract(row * 0.5) * 2.0;
    let joint = max(
        1.0 - smoothstep(0.0, 0.14, fract(course)),
        1.0 - smoothstep(0.0, 0.05, fract(along)),
    );
    let each = color * (0.82 + 0.36 * cell(vec2(floor(along), row), seed));
    let f = fract(course);
    let tilt = (smoothstep(0.75, 1.0, f) - smoothstep(0.14, 0.3, f)) * 0.5 * near;
    return Shade(
        matte(mix(far, mix(each, mortar, joint), near), 0.85),
        normalize(vec3(0.0, tilt, 1.0)),
        vec3(0.0),
    );
}

// Stucco or render in a color, mottled and, close up, grained. p is in
// meters across and up the wall; dv is meters per pixel.
fn stucco(color: vec3<f32>, p: vec2<f32>, seed: u32, dv: f32) -> Look {
    let fine = 1.0 - smoothstep(0.015, 0.05, dv);
    let blotch = noise(p * 0.6, seed) - 0.5;
    var grain = 0.0;
    if fine > 0.0 {
        grain = (noise(p * 6.0, seed + 7u) - 0.5) * fine;
    }
    return matte(color * (1.0 + 0.08 * blotch + 0.06 * grain), 0.9);
}

// Whether a kind's walls are brick, as wall_material picks.
fn is_brick(id: u32, kind: u32) -> bool {
    let pick = rnd(id * 3u + 1u);
    return ((kind == MIXED || kind == SHOP) && pick < 0.4) || (kind == OFFICE && pick < 0.3);
}

// A landmark's own render under its windows, where its wall's tag names
// one (facade.rs, Render): 0 for none, the palettes' pick instead.
var<private> wall_render: u32 = 0u;

fn render_paint(k: u32) -> vec3<f32> {
    var c = array<vec3<f32>, 4>(
        vec3(0.0), vec3(0.90, 0.85, 0.75), vec3(0.88, 0.78, 0.76),
        vec3(0.557, 0.369, 0.341),
    );
    return srgb(c[min(k, 3u)]);
}

// The wall itself before any opening: siding, stucco, brick, concrete or
// panels. p is in meters across and up the wall; dv is meters per pixel.
fn wall_material(id: u32, kind: u32, p: vec2<f32>, dv: f32) -> Shade {
    if wall_render > 0u {
        return solid(stucco(render_paint(wall_render), p, id, dv));
    }
    let pick = rnd(id * 3u + 1u);
    let paint = rnd(id * 5u + 2u);
    let fine = 1.0 - smoothstep(0.015, 0.05, dv);
    let blotch = noise(p * 0.6, id) - 0.5;
    var grain = 0.0;
    if fine > 0.0 {
        grain = (noise(p * 6.0, id + 7u) - 0.5) * fine;
    }
    if kind == HOUSE || kind == SHED || (kind == APARTMENT && pick > 0.7) {
        var color = house_paint(paint);
        if kind == APARTMENT {
            color = stucco_paint(paint);
        }
        if pick < 0.55 || kind == APARTMENT {
            // Lap siding: each board leans out at its foot, with a shadow
            // under its lip.
            let near = 1.0 - smoothstep(0.01, 0.03, dv);
            let board = fract(p.y / 0.2);
            let lip = (1.0 - smoothstep(0.0, 0.18, board)) * fine;
            return Shade(
                matte(color * (1.0 - 0.25 * lip) * (1.0 + 0.04 * blotch), 0.8),
                normalize(vec3(0.0, -0.22 * near, 1.0)),
                vec3(0.0),
            );
        }
        return solid(stucco(color, p, id, dv));
    }
    if kind == APARTMENT {
        return solid(stucco(stucco_paint(paint), p, id, dv));
    }
    if is_brick(id, kind) {
        var b = brick(p, brick_paint(paint), id, dv);
        b.look.color *= 1.0 + 0.06 * blotch;
        return b;
    }
    if kind == MIXED || kind == SHOP {
        return solid(stucco(stucco_paint(paint), p, id, dv));
    }
    if kind == WAREHOUSE {
        return solid(matte(stucco_paint(paint) * (1.0 + 0.05 * blotch + 0.04 * grain), 0.85));
    }
    // Offices, towers and garages: concrete, cast in panels whose joints
    // show close up.
    let joints = (1.0 - span(fract(p.x / 1.5), 0.012, 0.988, 0.01)) * fine;
    return solid(matte(concrete_paint(paint) * (1.0 + 0.07 * blotch + 0.05 * grain) * (1.0 - 0.25 * joints), 0.85));
}

// The trim of a wall: sills, casings, cornices and fascias, lighter than
// brick, a shade off stucco and concrete.
fn trim_color(id: u32, kind: u32) -> vec3<f32> {
    let paint = rnd(id * 5u + 2u);
    if wall_render > 0u {
        // Cream sills and casings on rose walls; the others' in their own.
        return render_paint(select(wall_render, 1u, wall_render == 2u)) * 1.04;
    }
    if is_brick(id, kind) {
        return srgb(vec3(0.84, 0.80, 0.72));
    }
    if kind == HOUSE || kind == SHED {
        return srgb(vec3(0.93, 0.92, 0.88));
    }
    if kind == APARTMENT || kind == MIXED || kind == SHOP {
        return stucco_paint(paint) * 1.12 + 0.02;
    }
    return concrete_paint(paint) * 1.08;
}

// What the view meets in a recess from lo to hi set `depth` meters into a
// wall at p: the plane at the back, or first a jamb (1 left, 2 right), the
// head (3) or the sill (4), with the depth it meets it at and where. drift
// is how far the view moves across the wall per meter of depth.
struct Trace {
    q: vec2<f32>,
    side: u32,
    t: f32,
}

fn trace(p: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, depth: f32, drift: vec2<f32>) -> Trace {
    var t = depth;
    var side = 0u;
    if drift.x < 0.0 {
        let tx = (lo.x - p.x) / drift.x;
        if tx < t {
            t = tx;
            side = 1u;
        }
    } else if drift.x > 0.0 {
        let tx = (hi.x - p.x) / drift.x;
        if tx < t {
            t = tx;
            side = 2u;
        }
    }
    if drift.y > 0.0 {
        let ty = (hi.y - p.y) / drift.y;
        if ty < t {
            t = ty;
            side = 3u;
        }
    } else if drift.y < 0.0 {
        let ty = (lo.y - p.y) / drift.y;
        if ty < t {
            t = ty;
            side = 4u;
        }
    }
    return Trace(p + drift * max(t, 0.0), side, max(t, 0.0));
}

// The way a side of a recess faces, in facade space.
fn side_normal(side: u32) -> vec3<f32> {
    var n = array<vec3<f32>, 5>(
        vec3(0.0, 0.0, 1.0), vec3(1.0, 0.0, 0.0), vec3(-1.0, 0.0, 0.0),
        vec3(0.0, -1.0, 0.0), vec3(0.0, 1.0, 0.0),
    );
    return n[min(side, 4u)];
}

// A reveal: the wall's material turned into the recess, darker deeper in.
fn reveal(base: Look, tr: Trace, depth: f32) -> Shade {
    let shade = 1.0 - 0.45 * tr.t / max(depth, 0.01);
    return Shade(Look(base.color * shade, base.rough, 0.0, 0.5), side_normal(tr.side), vec3(0.0));
}

// Meters a pixel covers on glass whose room is being drawn: the room's
// finest lines are no sharper.
var<private> room_mpp: f32 = 0.0;
// How bright the lamps behind landmarks' glass show against their walls:
// seen from a few meters, as bright as lamps by day.
const LAMPS: f32 = 2.5;

// Rows of boxes standing on a room's floor, parallel to its window: the
// first `first` m back, then every `pitch` m, each `deep` m deep and
// `height` tall, open below `legs` m but for a leg at each end (tables
// and chairs; 0 for cabinets and shelving), cut every seg.x m across by
// gaps seg.y wide, shifted seg.z across.
struct Rows {
    first: f32,
    pitch: f32,
    deep: f32,
    height: f32,
    legs: f32,
    seg: vec3<f32>,
}

// Where a view meets rows: how far back, 1 on a top or 0 on a front, and
// where across and up.
struct Hit {
    t: f32,
    top: f32,
    at: vec2<f32>,
}

// Where the view from q (across and up from the room's floor), drifting
// as `drift` per meter back, meets a row's box whose front is `z` m back,
// if it does before `limit`; t is past the limit where it does not.
fn box_hit(q: vec2<f32>, drift: vec2<f32>, z: f32, row: Rows, limit: f32) -> Hit {
    let solid = row.seg.x - row.seg.y;
    let f = q + drift * z;
    let u = fract((f.x + row.seg.z) / row.seg.x) * row.seg.x;
    let leg = u < 0.05 || u > solid - 0.05 || f.y > row.legs;
    if z < limit && f.y > 0.0 && f.y < row.height && u < solid && leg {
        return Hit(z, 0.0, f);
    }
    if drift.y < 0.0 && f.y >= row.height {
        let top = (row.height - q.y) / drift.y;
        let a = q + drift * top;
        if top < min(z + row.deep, limit) && fract((a.x + row.seg.z) / row.seg.x) * row.seg.x < solid {
            return Hit(top, 1.0, a);
        }
    }
    return Hit(limit + 1.0, 0.0, q);
}

// The first of the rows, and of the chairs behind them at the same pitch
// (none where chairs.height is 0), the view meets before `limit`, as
// box_hit gives it, a chair's with top 2. The four nearest rows are
// enough: further back, the room fades to its average. One loop, as two
// made the shader take seconds to compile.
fn rows(q: vec2<f32>, drift: vec2<f32>, row: Rows, chairs: Rows, limit: f32) -> Hit {
    for (var k = 0; k < 4; k++) {
        let back = f32(k) * row.pitch;
        if row.first + back >= limit {
            break;
        }
        let hit = box_hit(q, drift, row.first + back, row, limit);
        if hit.t < limit {
            return hit;
        }
        if chairs.height > 0.0 {
            let seat = box_hit(q, drift, chairs.first + back, chairs, limit);
            if seat.t < limit {
                return Hit(seat.t, 2.0, seat.at);
            }
        }
    }
    return Hit(limit + 1.0, 0.0, q);
}

// Books on shelves at p, meters across and up from the floor: spines of
// many colors on a shelf every 0.33 m; too fine to draw, their average.
fn books(p: vec2<f32>, seed: u32) -> vec3<f32> {
    let f = fract(p.y / 0.33);
    let shelf = floor(p.y / 0.33);
    let spine = cell(vec2(p.x / 0.035, shelf), seed);
    // Each book stands to its own height under the shelf above.
    var c = goods(spine) * step(f, 0.72 + 0.2 * spine);
    c = mix(c, srgb(vec3(0.75, 0.73, 0.68)), step(f, 0.06));
    let fine = 1.0 - smoothstep(0.008, 0.02, room_mpp);
    return mix(srgb(vec3(0.30, 0.27, 0.24)), c, fine);
}

// A stair's flights seen on the far wall of its shaft at p (meters across
// and up from the floor, `height` to the ceiling, `width` across): up to
// a landing half way, then back, a rail over each.
fn flights(p: vec2<f32>, height: f32, width: f32, wall: vec3<f32>, w: f32) -> vec3<f32> {
    let mid = 0.5 * height;
    let run = max(width - 1.6, 1.0);
    // The first flight climbs left to right, the second right to left.
    var x = p.x - 0.8;
    var y = p.y;
    if p.y > mid {
        x = width - 0.8 - p.x;
        y = p.y - mid;
    }
    let line = mid * clamp(x, 0.0, run) / run;
    // Treads every 0.17 m up.
    let stepped = floor(line / 0.17) * 0.17;
    var c = wall;
    c = mix(c, srgb(vec3(0.58, 0.58, 0.57)), span(y, stepped - 0.3, stepped + 0.17, w) * span(x, 0.0, run, w));
    c = mix(c, srgb(vec3(0.15)), span(y, line + 0.88, line + 0.94, w) * span(x, 0.0, run, w));
    return c;
}

// The color of a kind of room's lamps, and the share of such rooms lit.
fn lamps_of(kind: u32) -> vec4<f32> {
    if kind == HOME {
        return vec4(1.0, 0.74, 0.46, lit_up.x);
    }
    if kind == WORK || kind == CLASSROOM || kind == LAB {
        return vec4(0.94, 1.0, 0.96, lit_up.y);
    }
    if kind == STORE || kind == DINING || kind == FITNESS || kind == GYM {
        return vec4(1.0, 0.88, 0.70, lit_up.z);
    }
    // Lobbies, stairs and car parks are lit all night.
    return vec4(1.0, 0.90, 0.74, 1.0);
}

// The shop behind the windows at hand, which has the same lamps in all of
// them; the floor they are on, with the building's own number; and whether
// they go round its corner.
var<private> shop: u32 = 0u;
var<private> storey: u32 = 0u;
var<private> corner: bool = false;

// What its lamps make of a room's light: nothing by day, and after dark
// they light the rooms in use and leave the others all but black.
fn lamplit(kind: u32, seed: u32) -> vec3<f32> {
    let lamps = lamps_of(kind);
    if kind == STORE {
        // Each shop's are of its own color and strength. Of those that have
        // closed, some leave a light on at the back.
        let color = mix(vec3(1.0, 0.76, 0.48), vec3(0.93, 0.98, 1.0), rnd(shop + 3u));
        let strength = SHOP_LIT * mix(0.35, 1.0, rnd(shop + 7u));
        let left = mix(0.03, 0.25, step(0.6, rnd(shop + 11u)));
        let on = step(rnd(shop + 29u), lamps.w);
        return mix(vec3(1.0), color * mix(left, strength, on), lit_up.w);
    }
    var share = lamps.w;
    var color = lamps.rgb;
    if varied && kind == WORK {
        // Whole floors of an office work late and others have gone home, each
        // under lamps of its own white.
        share *= select(0.35, 1.65, rnd(storey) < 0.5);
        color *= mix(vec3(1.0, 0.86, 0.66), vec3(0.96, 1.0, 1.04), rnd(storey + 3u));
    }
    let on = step(rnd(seed + 29u), share);
    return mix(vec3(1.0), mix(vec3(UNLIT), color * LAMPLIT, on), lit_up.w);
}

// How much of a shop's light its lamps, up in the ceiling, leave at a share
// of its height.
fn from_above(kind: u32, high: f32) -> f32 {
    return mix(1.0, 0.25 + 0.85 * high * high, lit_up.w * f32(kind == STORE));
}

// The light of blinds drawn in a room with its lamps on, after dark.
fn blind_glow(color: vec3<f32>, kind: u32, seed: u32) -> vec3<f32> {
    return color * 0.25 * INDOOR * lamplit(kind, seed) * lit_up.w;
}

// The light a room gives off where the view through glass at q meets it:
// a room from lo to hi across and up, deep meters back, of a kind.
fn room(q: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, deep: f32, drift: vec2<f32>, kind: u32, seed: u32) -> vec3<f32> {
    let tr = trace(q, lo, hi, deep, drift);
    let h = tr.q;
    let r = rnd(seed);
    let lit = rnd(seed + 17u);
    var light = 0.5 + 0.9 * step(0.6, lit);
    var walls = room_paint(r);
    var floor_c = srgb(vec3(0.45, 0.32, 0.22));
    var ceiling = srgb(vec3(0.85, 0.85, 0.82));
    if kind == WORK {
        walls = srgb(vec3(0.86, 0.86, 0.84));
        floor_c = srgb(vec3(0.30, 0.32, 0.36));
        light = 1.2;
    } else if kind == STORE {
        floor_c = srgb(vec3(0.70, 0.68, 0.64));
        light = 1.3;
    } else if kind == LOBBY {
        walls = srgb(mix(vec3(0.55, 0.40, 0.28), vec3(0.80, 0.78, 0.74), step(0.5, r)));
        floor_c = srgb(vec3(0.75, 0.73, 0.70));
        light = 1.6;
    } else if kind == PARKING {
        walls = srgb(vec3(0.42, 0.42, 0.41));
        floor_c = srgb(vec3(0.20, 0.20, 0.21));
        ceiling = srgb(vec3(0.50, 0.50, 0.49));
        light = 1.0;
    }
    var c = walls;
    var t = tr.t;
    if tr.side == 0u {
        // The back walls: furniture, shelves or parked cars against it.
        if kind == HOME && h.y < lo.y + 0.85 && span(fract((h.x + r * 3.0) / 2.7), 0.1, 0.65, 0.01) > 0.5 {
            c = srgb(mix(vec3(0.25, 0.20, 0.17), vec3(0.45, 0.42, 0.40), r));
        } else if kind == STORE && h.y < lo.y + 2.2 {
            let shelf = floor((h.y - lo.y) / 0.45);
            let item = cell(vec2(h.x / 0.22, shelf), seed);
            c = mix(select(goods(item), wares(item), varied), srgb(vec3(0.9)), step(0.82, fract((h.y - lo.y) / 0.45)));
        } else if kind == PARKING && h.y < lo.y + 1.8 {
            let car = parked(vec2(h.x, h.y - lo.y), seed, max(room_mpp, 0.01));
            c = mix(c, car.rgb, car.a);
        }
    } else if tr.side == 1u || tr.side == 2u {
        c = walls * 0.8;
    } else if tr.side == 3u {
        c = ceiling;
        if kind == WORK || kind == STORE || kind == LOBBY || kind == PARKING {
            // Light panels in rows, a lamp every few bays in a garage;
            // deep in, too fine to draw, their average.
            var pitch = vec2(1.5, 2.4);
            if kind == PARKING {
                pitch = vec2(5.0, 6.0);
            }
            let along = fract(h.x / pitch.x);
            let back = fract(t / pitch.y);
            let size = vec2(0.36, 0.25) / pitch;
            var panel = span(along, 0.5 - size.x, 0.5 + size.x, 0.02) * span(back, 0.5 - size.y, 0.5 + size.y, 0.02);
            panel = mix(panel, 4.0 * size.x * size.y, smoothstep(5.0, 12.0, t));
            c = mix(c * 0.7, vec3(2.2), panel);
        }
    } else {
        c = floor_c;
    }
    // Desks, counters and car roofs stand between the window and the back.
    if kind == WORK || kind == STORE || kind == PARKING {
        var top = 0.75;
        if kind == STORE {
            top = 0.95;
        } else if kind == PARKING {
            top = 1.35;
        }
        let y = lo.y + top;
        if drift.y < 0.0 && q.y > y {
            let td = (y - q.y) / drift.y;
            let at = q + drift * td;
            if td < t && td > 1.2 && span(fract(td / 3.0 + r), 0.2, 0.65, 0.02) > 0.5 && span(fract(at.x / 2.4 + r), 0.1, 0.8, 0.02) > 0.5 {
                c = srgb(vec3(0.24, 0.24, 0.25));
                if kind == PARKING {
                    // A roof, glass fore and aft of it.
                    let along = fract(td / 3.0 + r);
                    let screen = 1.0 - span(along, 0.29, 0.56, 0.02);
                    c = mix(car_paint(cell(vec2(at.x / 2.4 + r, td / 3.0), seed)), srgb(vec3(0.05, 0.06, 0.07)), screen);
                }
                t = td;
            }
        }
    }
    if kind == PARKING {
        let row = front_row(q, drift, lo.y, seed, t);
        if row.w < t {
            c = row.rgb;
            t = row.w;
        }
    }
    // Daylight from the window falls off toward the back; lamps light it all.
    let fall = mix(1.0, mix(0.35, 0.8, lit_up.w), clamp(t / max(deep, 1.0), 0.0, 1.0));
    let high = saturate((h.y - lo.y) / (hi.y - lo.y));
    return c * light * fall * from_above(kind, high) * INDOOR * lamplit(kind, seed);
}

// The light a room behind landmarks' glass gives off where the view
// meets it, as room() for buildings but for the kinds a campus and a
// downtown have, furnished. Its own function, called once, so the
// shader compiles in seconds: room() is inlined at every window.
fn interior(q: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, deep: f32, drift: vec2<f32>, kind: u32, seed: u32) -> vec3<f32> {
    let tr = trace(q, lo, hi, deep, drift);
    let h = tr.q;
    let r = rnd(seed);
    let lit = rnd(seed + 17u);
    var light = 0.5 + 0.9 * step(0.6, lit);
    var walls = room_paint(r);
    var floor_c = srgb(vec3(0.45, 0.32, 0.22));
    var ceiling = srgb(vec3(0.85, 0.85, 0.82));
    if kind == WORK {
        walls = srgb(vec3(0.86, 0.86, 0.84));
        floor_c = srgb(vec3(0.30, 0.32, 0.36));
        light = 1.2;
    } else if kind == STORE {
        floor_c = srgb(vec3(0.70, 0.68, 0.64));
        light = 1.3;
    } else if kind == LOBBY {
        walls = srgb(mix(vec3(0.55, 0.40, 0.28), vec3(0.80, 0.78, 0.74), step(0.5, r)));
        floor_c = srgb(vec3(0.75, 0.73, 0.70));
        light = 1.6;
    } else if kind == PARKING {
        walls = srgb(vec3(0.42, 0.42, 0.41));
        floor_c = srgb(vec3(0.20, 0.20, 0.21));
        ceiling = srgb(vec3(0.50, 0.50, 0.49));
        light = 1.0;
    } else if kind == CLASSROOM {
        // Lights on where a class is in, off in the empty rooms.
        walls = srgb(mix(vec3(0.88, 0.86, 0.80), vec3(0.80, 0.84, 0.86), step(0.5, r)));
        floor_c = srgb(vec3(0.40, 0.42, 0.45));
        light = mix(0.35, 1.3, step(0.4, lit));
    } else if kind == LAB {
        walls = srgb(vec3(0.92, 0.93, 0.92));
        floor_c = srgb(vec3(0.72, 0.74, 0.72));
        light = 1.5;
    } else if kind == STACKS {
        walls = srgb(vec3(0.84, 0.82, 0.77));
        floor_c = srgb(vec3(0.28, 0.32, 0.40));
        light = 1.2;
    } else if kind == DINING {
        walls = srgb(mix(vec3(0.82, 0.58, 0.38), vec3(0.62, 0.46, 0.34), step(0.5, r)));
        floor_c = srgb(vec3(0.60, 0.54, 0.48));
        ceiling = srgb(vec3(0.30, 0.29, 0.28));
        light = 1.4;
    } else if kind == GYM {
        walls = srgb(vec3(0.80, 0.80, 0.78));
        floor_c = srgb(vec3(0.74, 0.54, 0.32));
        ceiling = srgb(vec3(0.40, 0.41, 0.42));
        light = 1.5;
    } else if kind == STAIR {
        walls = srgb(vec3(0.78, 0.78, 0.76));
        floor_c = srgb(vec3(0.55, 0.55, 0.54));
        light = 1.1;
    } else if kind == SERVICE {
        walls = srgb(vec3(0.42, 0.43, 0.43));
        floor_c = srgb(vec3(0.25, 0.25, 0.26));
        ceiling = srgb(vec3(0.35, 0.35, 0.35));
        light = 0.35;
    } else if kind == FITNESS {
        // Pale walls, some painted a strong blue, a dark rubber floor and
        // a dark open ceiling.
        walls = srgb(mix(vec3(0.86, 0.86, 0.84), vec3(0.18, 0.36, 0.62), step(0.65, r)));
        floor_c = srgb(vec3(0.09, 0.09, 0.10));
        ceiling = srgb(vec3(0.24, 0.25, 0.26));
        light = 1.5;
    }
    var c = walls;
    var t = tr.t;
    let w = max(room_mpp, 0.01);
    let width = hi.x - lo.x;
    // Across the room from its left wall, and up from its floor.
    let a = h - lo;
    // Where the view meets books, if it does, and how lit they are.
    var shelf = vec3(0.0);
    if tr.side == 0u {
        // The back walls: furniture, shelves or parked cars against it.
        if kind == HOME && h.y < lo.y + 0.85 && span(fract((h.x + r * 3.0) / 2.7), 0.1, 0.65, 0.01) > 0.5 {
            c = srgb(mix(vec3(0.25, 0.20, 0.17), vec3(0.45, 0.42, 0.40), r));
        } else if kind == STORE && h.y < lo.y + 2.2 {
            let shelf = floor((h.y - lo.y) / 0.45);
            let item = cell(vec2(h.x / 0.22, shelf), seed);
            c = mix(goods(item), srgb(vec3(0.9)), step(0.82, fract((h.y - lo.y) / 0.45)));
        } else if kind == PARKING && h.y < lo.y + 1.8 {
            let car = parked(vec2(h.x, h.y - lo.y), seed, max(room_mpp, 0.01));
            c = mix(c, car.rgb, car.a);
        } else if kind == CLASSROOM {
            // A whiteboard in a grey frame, the clock over it.
            let board = vec2(0.15 * width, 0.9);
            let frame = inbox(a, board - 0.05, vec2(width - board.x, 2.15) + 0.05, vec2(w));
            c = mix(c, srgb(vec3(0.45)), frame);
            c = mix(c, srgb(vec3(0.93, 0.94, 0.93)), inbox(a, board, vec2(width - board.x, 2.15), vec2(w)));
            c = mix(c, srgb(vec3(0.12)), step(length(a - vec2(0.5 * width, 2.55)), 0.15));
        } else if kind == LAB {
            // Cabinets under a black top, and a fume hood or shelves of
            // bottles over it in turn.
            let base = 1.0 - 0.3 * step(0.97, fract(a.x / 0.6));
            c = mix(srgb(vec3(0.86, 0.87, 0.86)) * base, srgb(vec3(0.06)), step(0.86, a.y));
            if a.y > 0.92 {
                let hood = fract(a.x / 3.0 + r) < 0.45;
                if hood && a.y < 2.3 {
                    let sash = inbox(vec2(fract(a.x / 3.0 + r) * 3.0, a.y), vec2(0.12, 1.0), vec2(1.23, 1.75), vec2(w));
                    c = mix(srgb(vec3(0.80, 0.81, 0.80)), vec3(2.0 * LAMPS), sash);
                } else if !hood && a.y > 1.45 && a.y < 2.25 {
                    let shelf = floor((a.y - 1.45) / 0.27);
                    let bottle = cell(vec2(a.x / 0.09, shelf), seed);
                    c = mix(goods(bottle), srgb(vec3(0.9)), step(0.8, fract((a.y - 1.45) / 0.27)));
                } else {
                    c = srgb(vec3(0.90, 0.92, 0.92));
                }
            }
        } else if kind == STACKS && a.y < 2.2 {
            shelf = vec3(a, 1.0);
        } else if kind == DINING {
            // The serving counter, a menu board lit over it and a cooler.
            if a.y < 1.05 {
                c = srgb(vec3(0.62, 0.63, 0.64)) * (1.0 - 0.25 * step(0.95, a.y));
            } else if a.y > 1.8 && a.y < 2.5 && fract(a.x / 4.0) < 0.75 {
                let line = step(0.55, fract(a.y / 0.11)) * step(0.3, cell(vec2(a.x / 0.4, a.y / 0.11), seed));
                c = mix(srgb(vec3(0.07)), vec3(1.6 * LAMPS), line * 0.7);
            }
            if fract(a.x / 4.0) > 0.8 && a.y < 2.0 {
                // A cooler: bottles on lit shelves behind its glass door.
                let u = fract(a.x / 4.0) * 4.0 - 3.2;
                let bottles = goods(cell(vec2(a.x / 0.09, floor(a.y / 0.4)), seed));
                c = mix(bottles, srgb(vec3(0.80, 0.86, 0.90)), step(0.8, fract(a.y / 0.4))) * 1.4;
                c = mix(c, srgb(vec3(0.15)), max(1.0 - span(u, 0.05, 0.75, w), step(a.y, 0.12)));
            }
        } else if kind == GYM {
            // Mats round the foot of the walls, and a backboard and hoop.
            c = mix(c, srgb(vec3(0.10, 0.24, 0.52)), step(a.y, 2.0));
            let hoop = vec2(0.5 * width, 3.05);
            if r < 0.7 {
                let board = inbox(a, hoop + vec2(-0.9, -0.15), hoop + vec2(0.9, 0.9), vec2(w));
                c = mix(c, srgb(vec3(0.95)), board);
                c = mix(c, srgb(vec3(0.85, 0.30, 0.08)), inbox(a, hoop + vec2(-0.3, 0.0), hoop + vec2(0.3, 0.45), vec2(w)) * (1.0 - inbox(a, hoop + vec2(-0.25, 0.05), hoop + vec2(0.25, 0.4), vec2(w))));
            }
        } else if kind == STAIR {
            c = flights(a, hi.y - lo.y, width, c, w);
        } else if kind == SERVICE && a.y < 1.8 && fract(a.x / 2.5 + r) < 0.6 {
            c = goods(cell(vec2(a.x / 0.6, floor(a.y / 0.6)), seed)) * 0.4;
        } else if kind == FITNESS {
            // Screens high on the wall every 4 m, most of them on.
            let u = vec2(fract(a.x / 4.0 + r) * 4.0, a.y);
            let on = step(0.25, cell(vec2(a.x / 4.0 + r, 0.0), seed));
            c = mix(c, srgb(vec3(0.04)), inbox(u, vec2(1.3, 2.1), vec2(2.7, 2.9), vec2(w)));
            let picture = srgb(mix(vec3(0.20, 0.45, 0.75), vec3(0.75, 0.55, 0.30), cell(u * 3.0, seed)));
            c = mix(c, picture * LAMPS * 0.6, on * inbox(u, vec2(1.36, 2.16), vec2(2.64, 2.84), vec2(w)));
        }
    } else if tr.side == 1u || tr.side == 2u {
        c = walls * 0.8;
        let board = (kind == CLASSROOM || kind == WORK) && a.y > 0.9 && a.y < 2.1 && fract(tr.t / 4.0 + r) < 0.55;
        if (kind == STACKS && a.y < 2.2) || (board && kind == WORK) {
            // Books, or an office's shelves of files.
            shelf = vec3(tr.t, a.y, 0.8);
        } else if board {
            // A pinboard.
            c = srgb(vec3(0.50, 0.37, 0.26));
        }
    } else if tr.side == 3u {
        c = ceiling;
        if kind == CLASSROOM || kind == STACKS {
            // Strip lights across the room, each room's spaced its own way,
            // or along the stacks' aisles.
            let pitch = 1.8 + 0.8 * fract(r * 5.3);
            var strip = span(a.x, 0.5, width - 0.5, w) * span(fract(t / pitch + r), 0.46, 0.54, w / pitch);
            if kind == STACKS {
                strip = span(fract(a.x / 1.6), 0.46, 0.54, w / 1.6);
            }
            strip = mix(strip, 0.08, smoothstep(5.0, 12.0, t));
            c = mix(c * 0.8, vec3(mix(0.9, 2.4 * LAMPS, step(0.9, light))), strip);
        } else if kind == DINING || kind == GYM {
            // Pendant lamps, or high lamps over a court.
            var pitch = 2.4;
            var size = 0.14;
            var lamp = vec3(2.4, 1.9, 1.3) * LAMPS;
            if kind == GYM {
                pitch = 6.0;
                size = 0.4;
                lamp = vec3(2.4 * LAMPS);
            }
            let p = vec2(fract(a.x / pitch), fract(t / pitch)) * pitch - 0.5 * pitch;
            var spot = 1.0 - smoothstep(size - w, size + w, length(p));
            spot = mix(spot, 3.14 * size * size / (pitch * pitch), smoothstep(5.0, 12.0, t));
            c = mix(c, lamp, spot);
        } else if kind == LAB {
            let panel = span(fract(a.x / 1.5), 0.26, 0.74, w / 1.5) * span(fract(t / 2.4), 0.4, 0.6, w / 2.4);
            c = mix(c * 0.7, vec3(2.2 * LAMPS), mix(panel, 0.1, smoothstep(5.0, 12.0, t)));
        }
        if kind == WORK || kind == STORE || kind == LOBBY || kind == PARKING || kind == FITNESS {
            // Light panels in rows, a lamp every few bays in a garage;
            // deep in, too fine to draw, their average.
            var pitch = vec2(1.5, 2.4);
            if kind == PARKING {
                pitch = vec2(5.0, 6.0);
            }
            let along = fract(h.x / pitch.x);
            let back = fract(t / pitch.y);
            let size = vec2(0.36, 0.25) / pitch;
            var panel = span(along, 0.5 - size.x, 0.5 + size.x, 0.02) * span(back, 0.5 - size.y, 0.5 + size.y, 0.02);
            panel = mix(panel, 4.0 * size.x * size.y, smoothstep(5.0, 12.0, t));
            c = mix(c * 0.7, vec3(2.2 * LAMPS), panel);
        }
    } else {
        c = floor_c;
        if kind == GYM {
            // The court's lines.
            let line = max(span(a.x, 0.5 * width - 0.03, 0.5 * width + 0.03, w), span(t, 2.97, 3.03, w));
            c = mix(c, srgb(vec3(0.92)), line * (1.0 - smoothstep(6.0, 14.0, t)));
        }
    }
    // Rows standing on the floor between the window and the back: desks
    // and tables on legs with chairs behind them, benches, ranges of
    // shelving, a lobby's desk, and desks behind landmarks' office glass.
    var row = Rows(0.0, 1.0, 1.0, 0.0, 0.0, vec3(1.0, 0.0, 0.0));
    var chairs = row;
    if kind == CLASSROOM {
        row = Rows(1.2, 1.1, 0.5, 0.74, 0.69, vec3(1.7, 0.25, r));
        chairs = Rows(1.75, 1.1, 0.4, 0.86, 0.46, vec3(0.6, 0.18, r));
    } else if kind == LAB {
        row = Rows(1.4, 2.7, 0.8, 0.92, 0.0, vec3(4.0, 0.9, r));
    } else if kind == STACKS {
        row = Rows(1.6, 1.5, 0.45, 2.1, 0.0, vec3(5.8, 1.3, 5.8 * r));
    } else if kind == DINING {
        row = Rows(1.0, 2.2, 0.8, 0.75, 0.7, vec3(2.0, 1.2, r));
        chairs = Rows(1.85, 2.2, 0.4, 0.88, 0.46, vec3(0.5, 0.05, r + 0.25));
    } else if kind == LOBBY && r < 0.5 {
        row = Rows(4.0, 99.0, 0.8, 1.05, 0.0, vec3(99.0, 99.0 - 0.3 * width, -0.35 * width));
    } else if kind == WORK {
        row = Rows(1.3, 2.4, 0.75, 0.74, 0.0, vec3(1.6, 0.2, r));
    } else if kind == FITNESS {
        // Treadmills and bikes facing the glass: a console on two uprights.
        row = Rows(1.2, 2.3, 1.8, 1.35, 1.05, vec3(1.1, 0.45, r));
    }
    if row.height > 0.0 {
        let hit = rows(q - lo, drift, row, chairs, t);
        let front = step(hit.top, 0.5);
        if hit.t < t && hit.top > 1.5 {
            t = hit.t;
            shelf.z = 0.0;
            // Chairs in a plastic or fabric of the room's.
            c = srgb(mix(vec3(0.12, 0.14, 0.20), vec3(0.35, 0.16, 0.10), step(0.6, r)));
        } else if hit.t < t {
            t = hit.t;
            shelf.z = 0.0;
            if kind == CLASSROOM {
                c = srgb(mix(vec3(0.70, 0.64, 0.54), vec3(0.30, 0.30, 0.32), front));
            } else if kind == LAB {
                c = srgb(mix(vec3(0.07), vec3(0.85, 0.86, 0.85), front * step(hit.at.y, 0.86)));
            } else if kind == STACKS {
                shelf = vec3(hit.at, 1.0);
            } else if kind == DINING {
                c = srgb(mix(vec3(0.55, 0.40, 0.28), vec3(0.25, 0.20, 0.16), front));
            } else if kind == WORK {
                c = srgb(mix(vec3(0.75, 0.74, 0.70), vec3(0.42, 0.43, 0.45), front));
            } else if kind == FITNESS {
                // Black frames, the consoles' screens lit.
                let screen = front * span(hit.at.y, 1.12, 1.3, w) * span(fract((hit.at.x + r) / 1.1), 0.1, 0.5, w);
                c = mix(srgb(vec3(0.07, 0.07, 0.08)), srgb(vec3(0.30, 0.55, 0.80)) * LAMPS * 0.5, screen);
            } else {
                c = srgb(mix(vec3(0.85, 0.83, 0.78), vec3(0.45, 0.30, 0.20), front));
            }
        }
    }
    if kind == STAIR {
        // A landing across the glass half way up, a rail at its edge.
        let mid = 0.5 * (hi.y - lo.y);
        let s = q - lo;
        if abs(s.y - mid + 0.12) < 0.13 {
            c = srgb(vec3(0.62, 0.62, 0.60));
            t = 0.0;
        } else if abs(s.y + drift.y * 1.4 - mid - 1.0) < 0.03 {
            c = srgb(vec3(0.15));
            t = 1.4;
        } else {
            let land = (select(mid - 0.25, mid, s.y > mid) - s.y) / drift.y;
            if land > 0.0 && land < min(1.4, t) {
                c = select(srgb(vec3(0.45)), floor_c, s.y > mid);
                t = land;
            }
        }
    }
    // Desks, counters and car roofs stand between the window and the back.
    if kind == WORK || kind == STORE || kind == PARKING {
        var top = 0.75;
        if kind == STORE {
            top = 0.95;
        } else if kind == PARKING {
            top = 1.35;
        }
        let y = lo.y + top;
        if drift.y < 0.0 && q.y > y {
            let td = (y - q.y) / drift.y;
            let at = q + drift * td;
            if td < t && td > 1.2 && span(fract(td / 3.0 + r), 0.2, 0.65, 0.02) > 0.5 && span(fract(at.x / 2.4 + r), 0.1, 0.8, 0.02) > 0.5 {
                c = srgb(vec3(0.24, 0.24, 0.25));
                if kind == PARKING {
                    // A roof, glass fore and aft of it.
                    let along = fract(td / 3.0 + r);
                    let screen = 1.0 - span(along, 0.29, 0.56, 0.02);
                    c = mix(car_paint(cell(vec2(at.x / 2.4 + r, td / 3.0), seed)), srgb(vec3(0.05, 0.06, 0.07)), screen);
                }
                t = td;
            }
        }
    }
    // Books drawn once, wherever the view met them.
    if shelf.z > 0.0 {
        c = books(shelf.xy, seed) * shelf.z;
    }
    if kind == PARKING {
        let row = front_row(q, drift, lo.y, seed, t);
        if row.w < t {
            c = row.rgb;
            t = row.w;
        }
    }
    // Daylight from the window falls off toward the back; lamps light it all.
    let fall = mix(1.0, mix(0.35, 0.8, lit_up.w), clamp(t / max(deep, 1.0), 0.0, 1.0));
    let high = saturate((h.y - lo.y) / (hi.y - lo.y));
    return c * light * fall * from_above(kind, high) * INDOOR * lamplit(kind, seed);
}

// How much of the room behind a window to work out, from 0 for windows a
// few pixels across, whose rooms would only shimmer, to 1 up close.
var<private> room_detail: f32 = 1.0;

// A room's light as room() gives it, or, for windows too small to show
// one, the average a room of the kind gives.
fn room_lit(q: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, deep: f32, drift: vec2<f32>, kind: u32, seed: u32) -> vec3<f32> {
    var light = array<f32, 5>(0.9, 1.2, 1.3, 1.6, 1.0);
    let average = srgb(vec3(0.6)) * light[min(kind, 4u)] * 0.6 * INDOOR * lamplit(kind, seed);
    if room_detail < 0.01 {
        return average;
    }
    return mix(average, room(q, lo, hi, deep, drift, kind, seed), room_detail);
}

// Whether the wall at hand is an ordinary building's, laid out by what it is,
// and not a landmark's, whose looks are chosen by hand (facade.rs).
var<private> varied: bool = false;
// How many bays its facade has, 0 where that is not told; an ordinary
// building's ground floor's height has them in it, times this (facade.rs).
var<private> bays: u32 = 0u;
const COUNT: f32 = 64.0;

// A building's window glass: coated, so it gives back a sixth of what it
// faces, and all but black besides, as nothing falls on glass and stays.
fn window_glass(id: u32, rough: f32) -> Look {
    return Look(glass_tint(rnd(id * 29u + 1u)) * 0.08, rough, 0.0, 1.0);
}

// Glass at q in a pane from lo to hi with a room behind it: dark, smooth
// and reflective, with blinds or curtains drawn in some.
fn glazing(
    id: u32, pane: u32, q: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, drift: vec2<f32>,
    room_lo: vec2<f32>, room_hi: vec2<f32>, deep: f32, kind: u32, blinds: bool,
) -> Shade {
    let r = rnd2(id, pane);
    let y = (q.y - lo.y) / max(hi.y - lo.y, 0.01);
    if blinds && r > 0.6 && y > 1.0 - (r - 0.6) * 2.2 {
        let slat = 0.9 + 0.1 * step(0.5, fract(q.y / 0.08));
        let color = srgb(mix(vec3(0.85, 0.83, 0.78), vec3(0.62, 0.60, 0.55), fract(r * 7.0))) * slat;
        return Shade(matte(color, 0.7), vec3(0.0, 0.0, 1.0), blind_glow(color, kind, pane ^ (id * 7919u)));
    }
    let glow = room_lit(q, room_lo, room_hi, deep, drift, kind, pane ^ (id * 7919u));
    // Each pane a little out of true, so no two give back the same sky.
    let tilt = vec3(rnd2(id, pane + 3u) - 0.5, rnd2(id, pane + 5u) - 0.5, 0.0) * 0.05;
    return Shade(window_glass(id, 0.04), normalize(vec3(tilt.xy, 1.0)), glow);
}

// A window or door set into the wall: the box from lo to hi in the cell,
// `depth` back to a frame `frame` wide holding glass divided by mullions
// `bars` apart (0 for none), with a room behind it.
struct Opening {
    lo: vec2<f32>,
    hi: vec2<f32>,
    depth: f32,
    frame: f32,
    bars: vec2<f32>,
    frame_color: vec3<f32>,
    room_lo: vec2<f32>,
    room_hi: vec2<f32>,
    deep: f32,
    room: u32,
    blinds: bool,
}

// The view at p (cell meters) into an opening: its reveal, or the frame,
// or the glass and the room behind.
fn look_in(id: u32, pane: u32, o: Opening, base: Look, p: vec2<f32>, drift: vec2<f32>, w: vec2<f32>) -> Shade {
    let tr = trace(p, o.lo, o.hi, o.depth, drift);
    if tr.side != 0u {
        return reveal(base, tr, o.depth);
    }
    let q = tr.q;
    let fr = vec2(o.frame);
    let inner = inbox(q, o.lo + fr, o.hi - fr, w);
    var bar = 0.0;
    if o.bars.x > 0.0 {
        let k = (q.x - o.lo.x) / o.bars.x;
        bar = max(bar, 1.0 - span(fract(k), 0.5 * o.frame / o.bars.x, 1.0 - 0.5 * o.frame / o.bars.x, w.x / o.bars.x));
    }
    if o.bars.y > 0.0 {
        let k = (q.y - o.lo.y) / o.bars.y;
        bar = max(bar, 1.0 - span(fract(k), 0.5 * o.frame / o.bars.y, 1.0 - 0.5 * o.frame / o.bars.y, w.y / o.bars.y));
    }
    let frame = solid(matte(o.frame_color, 0.45));
    let g = glazing(id, pane, q, o.lo, o.hi, drift, o.room_lo, o.room_hi, o.deep, o.room, o.blinds);
    return mixs(frame, g, inner * (1.0 - bar));
}

// What a wall looks like near and far.
struct Facade {
    near: Shade,
    far: Look,
}

// The glass's look from afar: dark, with the room's glow in its color.
fn far_glass(rough: f32) -> Look {
    return Look(srgb(vec3(0.10, 0.11, 0.12)), rough, 0.0, 0.6);
}

// The same for a wall of windows, as window_glass has them.
fn far_window(id: u32) -> Look {
    return window_glass(id, 0.08);
}

// The far side of a street as its windows show it at p, meters along it and up:
// houses with windows of their own, trees before some, cars at the curb and
// the pavement in the sun. `w` is how soft its edges are, meters.
fn over_the_way(p: vec2<f32>, w: f32) -> vec3<f32> {
    if p.y < 0.0 {
        // The walk before the glass, then the road.
        return srgb(mix(vec3(0.70, 0.67, 0.62), vec3(0.42, 0.41, 0.40), smoothstep(-1.6, -0.2, p.y)));
    }
    let house = floor(p.x / 14.0);
    let r = cell(vec2(house, 1.0), 91u);
    // Some stand in the sun and some in their own shade.
    let sunny = select(0.3, 1.0, fract(r * 5.0) > 0.45);
    let wide = 2.6 + 1.6 * fract(r * 7.0);
    let dark = span(fract(p.x / wide), 0.3, 0.75, w / wide) * span(fract(p.y / 3.3), 0.25, 0.75, w / 3.3);
    var c = srgb(mix(vec3(0.42, 0.38, 0.33), vec3(0.78, 0.73, 0.64), r)) * (1.0 - 0.8 * dark) * sunny;
    // A tree every 11 m or so, its crown ragged over a trunk.
    let stem = floor(p.x / 11.0);
    let t = cell(vec2(stem, 2.0), 91u);
    let to = vec2(p.x - (stem + 0.3 + 0.4 * t) * 11.0, p.y - 4.6 - t);
    let ragged = 1.0 - 0.35 * noise(p * 1.7, 92u);
    let crown = step(0.35, t) * (1.0 - smoothstep(0.8, 1.0, length(to / vec2(2.6, 2.2)) / ragged));
    let trunk = step(0.35, t) * (1.0 - smoothstep(0.12, 0.12 + w, abs(to.x))) * (1.0 - step(0.0, to.y));
    c = mix(c, srgb(vec3(0.17, 0.21, 0.12)), max(crown, trunk));
    // Cars at the curb, one in two places.
    let place = floor(p.x / 6.0);
    let car = cell(vec2(place, 3.0), 91u);
    let x = abs(fract(p.x / 6.0) - 0.5) * 6.0;
    let body = max(span(x, -1.0, 2.2, w) * span(p.y, 0.2, 0.9, w), span(x, -1.0, 1.2, w) * span(p.y, 0.8, 1.4, w));
    return mix(c, car_paint(car) * 1.3, body * step(0.5, car));
}

// A shop's goods in the colors most have: far from as bright as paint.
fn wares(r: f32) -> vec3<f32> {
    let c = goods(r);
    return mix(vec3(luma(c)), c, 0.45) * 0.8;
}

// What a shop shows a step behind its glass, where the view from q (meters
// across and up) drifting `drift` a meter meets it, in the light of the
// street, and in .a how much of the view it covers: goods in two tiers and
// plants on stands, and in a few shops figures in clothes. `w` is half a
// pixel, meters.
fn display(q: vec2<f32>, drift: vec2<f32>, seed: u32, w: vec2<f32>) -> vec4<f32> {
    let p = q + drift * 0.6;
    let clothes = rnd(seed + 41u) < 0.18;
    let pitch = select(1.15, 0.95, clothes);
    let at = p.x / pitch;
    let r = cell(vec2(floor(at), 0.0), seed);
    let x = abs((fract(at) - 0.5) * pitch);
    let up = p.y - 0.45;
    if clothes {
        // Legs, a coat wider at the shoulders, and a plain pale head.
        let coat = span(up, 0.62, 1.36, w.y) * (1.0 - smoothstep(-w.x, w.x, x - mix(0.12, 0.2, smoothstep(0.62, 1.25, up))));
        let legs = span(up, -1.0, 0.66, w.y) * span(x, 0.02, 0.1, w.x);
        let head = 1.0 - smoothstep(0.09 - w.x, 0.09 + w.x, length(vec2(x, up - 1.5)));
        let c = mix(mix(srgb(vec3(0.16, 0.16, 0.19)), wares(r) * 0.8, coat), srgb(vec3(0.72, 0.67, 0.61)), head);
        return vec4(c, max(max(coat, legs), head) * step(0.3, r));
    }
    let stand = span(up, -1.0, 0.32 + 0.2 * r, w.y) * span(x, -1.0, 0.36, w.x);
    let top = 0.32 + 0.2 * r;
    var shape = 0.0;
    var c = srgb(vec3(0.34, 0.31, 0.28));
    if r > 0.72 {
        // A plant in a pot.
        let leaves = 1.0 - smoothstep(0.75, 1.0, length(vec2(x / 0.3, (up - top - 0.45) / 0.36)) / (1.0 - 0.4 * noise(p * 9.0, seed)));
        let pot = span(up, top, top + 0.2, w.y) * span(x, -1.0, 0.1, w.x);
        c = mix(c, srgb(vec3(0.24, 0.31, 0.17)), leaves);
        shape = max(leaves, pot);
    } else {
        let low = span(up, top, top + 0.24, w.y) * span(x, -1.0, 0.3, w.x);
        let high = span(up, top + 0.24, top + 0.42, w.y) * span(x, -1.0, 0.17, w.x);
        c = mix(c, wares(fract(r * 31.0 + floor(p.x / 0.2) * 0.37)), low);
        c = mix(c, wares(fract(r * 57.0)), high);
        shape = max(low, high);
    }
    return vec4(c, max(shape, stand) * step(0.15, r));
}

// The width and depth of a room of a kind behind landmarks' glass, meters.
fn room_size(kind: u32) -> vec2<f32> {
    var s = array<vec2<f32>, 13>(
        vec2(3.6, 4.5), vec2(3.6, 6.0), vec2(6.0, 8.0), vec2(12.0, 10.0), vec2(6.0, 12.0),
        vec2(9.0, 8.0), vec2(7.5, 7.0), vec2(9.0, 10.0), vec2(12.0, 10.0), vec2(24.0, 20.0),
        vec2(5.0, 3.5), vec2(4.0, 4.0), vec2(10.0, 10.0),
    );
    return s[min(kind, 12u)];
}

// A landmark's glass at p, meters along the wall and up from the
// landmark's ground, with a room of a kind behind it on each floor:
// floors floor_h apart over a ground floor ground_h tall, the slab dark
// behind the glass under each. tint is the glass's packed color; dp is
// meters per pixel along and up; near is how much of a room the distance
// leaves to draw, and upright 0 on a skylight, which shows no floors.
fn glass(
    kind: u32, tint_packed: f32, p: vec2<f32>, floor_h: f32, ground_h: f32, dp: vec2<f32>,
    view: vec3<f32>, near: f32, upright: f32,
) -> Shade {
    let tint = paint(tint_packed, 0.0, 0.0).color;
    var fl = 0u;
    var y = p.y;
    var h = ground_h;
    if p.y >= ground_h {
        let k = floor((p.y - ground_h) / floor_h);
        fl = 1u + u32(k);
        y = p.y - ground_h - k * floor_h;
        h = floor_h;
    }
    let size = room_size(kind);
    let bay = floor(p.x / size.x);
    let c = vec2(p.x - bay * size.x, y);
    let seed = pcg(bitcast<u32>(i32(bay)) * 7919u + fl * 131u + kind) ^ u32(tint_packed);
    shop = pcg(bitcast<u32>(i32(floor(bay / 3.0))) * 7919u + kind) ^ u32(tint_packed);
    // Some of a classroom building's rooms are offices.
    var k = kind;
    if kind == CLASSROOM && rnd(seed + 5u) < 0.2 {
        k = WORK;
    }
    let ceiling = h - min(0.6, 0.12 * h);
    let w = max(0.5 * dp, vec2(1e-4));
    let px = min(size.x / max(dp.x, 1e-6), h / max(dp.y, 1e-6));
    room_detail = smoothstep(10.0, 24.0, px) * near;
    room_mpp = max(dp.x, dp.y);
    let drift = -view.xy / max(view.z, 0.25);
    // Through tinted glass a room takes the tint's hue, not its darkness.
    let hue = tint / max(max(tint.r, tint.g), max(tint.b, 1e-3));
    // A room's average light where it is too small or far to draw.
    var light = array<f32, 13>(0.9, 1.2, 1.3, 1.6, 1.0, 1.1, 1.5, 1.0, 1.3, 1.4, 1.0, 0.3, 1.1);
    var lit = srgb(vec3(0.6)) * light[min(k, 12u)] * 0.6 * INDOOR * lamplit(k, seed);
    if room_detail > 0.01 {
        lit = mix(lit, interior(c, vec2(0.0), vec2(size.x, ceiling), size.y, drift, k, seed), room_detail);
    }
    // Lamps are bright enough to keep most of their own.
    let glow = lit * mix(vec3(1.8), hue * 1.8, 0.7 - 0.45 * lit_up.w);
    // What stands opposite, faint in the glass where the sky is not: the
    // sunlit ground below the eye's height, trees and walls above it, so
    // glass in shade or under a canopy still reads as glass: a sheen at a
    // glancing look, never a sheet as pale as the walls across the way.
    // After sunset there is none.
    let fresnel = 0.05 + 0.6 * pow(1.0 - clamp(view.z, 0.0, 1.0), 5.0);
    let opposite = mix(srgb(vec3(0.62, 0.58, 0.52)), srgb(vec3(0.30, 0.33, 0.29)), smoothstep(-0.04, 0.04, -view.y));
    let mirrored = opposite * fresnel * (1.0 - smoothstep(0.15, 0.4, -view.y)) * mix(vec3(1.0), hue, 0.5)
        * (1.0 - lit_up.w);
    // The glass's own color, and some of it in what it reflects: blue or
    // green glass, coated, gives back the sky in its own color, strongest
    // high up where it faces the sky.
    let sat = 1.0 - min(min(hue.r, hue.g), hue.b);
    let pane = Look(tint * mix(0.45, 1.0, sat), 0.04, 0.25 + 0.3 * sat, 1.0);
    var g = Shade(pane, vec3(0.0, 0.0, 1.0), glow + mirrored);
    // Blinds or curtains down from the ceiling in some rooms, lit by the
    // day through the glass in front of them.
    let b = rnd(seed + 11u);
    if (k == WORK || k == CLASSROOM || k == LAB || k == HOME) && b > 0.55 && c.y > ceiling * (1.0 - (b - 0.55) * 1.8) {
        let slat = 1.0 - 0.1 * step(0.5, fract(c.y / 0.08)) * (1.0 - smoothstep(0.01, 0.03, room_mpp));
        let blind = srgb(mix(vec3(0.85, 0.83, 0.78), vec3(0.62, 0.60, 0.55), fract(b * 7.0))) * slat;
        g = Shade(Look(blind * 0.8, 0.06, 0.0, 0.6), g.n, glow * 0.2 + blind_glow(blind, k, seed));
    }
    // The slab and the ceiling's void behind the glass at each floor.
    let slab = solid(Look(pane.color * 0.6, 0.05, pane.metal, 0.8));
    return mixs(g, slab, (1.0 - span(y, 0.0, ceiling, w.y)) * upright);
}

// How the windows of a floor are laid out: `n` to a bay, each half as wide as
// `reach` of its part of the bay and drawn `close` to its neighbour, by the
// share of the part it moves; from `sill` up to `head` meters over the floor,
// divided by `bars` parts across. A `strip` runs from floor to floor, with a
// panel between the glass of one and the next.
struct Rhythm {
    n: f32,
    reach: f32,
    close: f32,
    sill: f32,
    head: f32,
    bars: f32,
    strip: bool,
}

// The rhythm of a building's floors: one for all of the middle, and for the
// top one of some, small attic windows or a wall of glass.
fn rhythm(id: u32, kind: u32, h: f32, top: u32) -> Rhythm {
    let r = rnd(id * 13u + 3u);
    let pick = rnd(id * 61u + 11u);
    let head = min(2.35 + 0.4 * r, h - 0.45);
    if !varied {
        let two = kind != TOWER && kind != OFFICE && rnd(id * 31u + 7u) < 0.45;
        return Rhythm(select(1.0, 2.0, two), (0.2 + 0.1 * r) * select(1.0, 1.4, two), 0.0, 0.85, head, 0.0, false);
    }
    if top == ATTIC {
        return Rhythm(1.0, 0.2, 0.0, 1.1, min(2.0, h - 0.4), 0.0, false);
    }
    if top == GLAZED {
        return Rhythm(1.0, 0.46, 0.0, 0.15, h - 0.35, 2.0, false);
    }
    if kind == TOWER {
        // Its bays are half as wide as the others'.
        if pick < 0.6 {
            return Rhythm(1.0, 0.3 + 0.08 * r, 0.0, 0.9, h - 0.3, 0.0, true);
        }
        return Rhythm(1.0, 0.34, 0.0, 0.7, head, 0.0, false);
    }
    if pick < 0.28 {
        return Rhythm(1.0, 0.22 + 0.1 * r, 0.0, 0.85, head, 0.0, false);
    }
    if pick < 0.52 {
        // In pairs.
        return Rhythm(2.0, 0.3 + 0.06 * r, 0.12, 0.8, head, 0.0, false);
    }
    if pick < 0.76 {
        // Wide, with two mullions.
        return Rhythm(1.0, 0.36, 0.0, 0.7, head, 3.0, false);
    }
    if kind == OFFICE {
        return Rhythm(1.0, 0.27 + 0.06 * r, 0.0, 0.95, h - 0.35, 2.0, true);
    }
    // Tall and narrow, down to the floor.
    return Rhythm(2.0, 0.2 + 0.05 * r, 0.0, 0.12, head, 0.0, false);
}

// What a building's top floor is, if not as those under it.
const SAME: u32 = 0u;
const ATTIC: u32 = 1u;
const GLAZED: u32 = 2u;

// Which it is on floor `fl` of one whose highest is `last`.
fn top_floor(id: u32, kind: u32, fl: u32, last: u32) -> u32 {
    if !varied || fl < last || last < 3u || kind == HOUSE || kind == GARAGE {
        return SAME;
    }
    let pick = rnd(id * 67u + 5u);
    if pick < 0.3 {
        return ATTIC;
    }
    return select(SAME, GLAZED, pick < 0.65);
}

// How many of a building's floors make its base, in a stone or a paint of
// its own under a band: none on low ones and houses.
fn base_floors(kind: u32, last: u32) -> u32 {
    if !varied || last < 2u || kind == HOUSE || kind == GARAGE || kind >= WAREHOUSE {
        return 0u;
    }
    return select(1u, 2u, last >= 7u);
}

// What breaks the grid of the floors over the base.
const PLAINLY: u32 = 0u;
const COURSES: u32 = 1u;
const PIERS: u32 = 2u;
const BLOCKS: u32 = 3u;

fn accent_of(id: u32, kind: u32) -> u32 {
    let pick = rnd(id * 79u + 13u);
    if kind == APARTMENT || kind == MIXED {
        // Homes built of late come in blocks of two paints.
        if pick < 0.35 && !is_brick(id, kind) {
            return BLOCKS;
        }
        return select(select(PLAINLY, PIERS, pick < 0.75), COURSES, pick < 0.55);
    }
    return select(select(PLAINLY, COURSES, pick < 0.7), PIERS, pick < 0.45);
}

// The wall with it, at c in a bay `bay` of a floor `h` tall: a course at each
// floor's foot, a pier between bays, or some of the bays in another paint.
fn accented(id: u32, kind: u32, wall: Look, bay: u32, fl: u32, c: vec2<f32>, bay_m: f32, h: f32, w: vec2<f32>) -> Look {
    let accent = accent_of(id, kind);
    var out = wall;
    if accent == COURSES {
        let course = 1.0 - smoothstep(0.13 - w.y, 0.13 + w.y, c.y);
        out = blend(out, matte(trim_color(id, kind), 0.7), course);
        out.color *= 1.0 - 0.3 * span(c.y, h - 0.12, h + 1.0, w.y);
    } else if accent == PIERS {
        let off = min(c.x, bay_m - c.x);
        let half = 0.07 * bay_m;
        out = blend(out, Look(wall.color * 1.14 + 0.01, wall.rough, 0.0, 0.5), 1.0 - smoothstep(half - w.x, half + w.x, off));
        out.color *= 1.0 - 0.3 * span(off, half, half + 0.07, w.x);
    } else if accent == BLOCKS && rnd2(id, (bay / 2u) * 17u + (fl / 3u) * 5u) < 0.38 {
        out.color = mix(stucco_paint(rnd(id * 89u + 3u)), srgb(vec3(0.42, 0.38, 0.35)), 0.35);
    }
    return out;
}

// What the ends of a long wall are, if not as the rest of it: piers of the
// base's stone all the way up, or glass round the corner.
const STONE: u32 = 1u;
const GLASSY: u32 = 2u;

fn end_of(id: u32, kind: u32, bay: u32, last: u32) -> u32 {
    let at = bay % FACADE;
    if bays < 6u || last < 3u || kind == TOWER || kind == GARAGE || kind >= WAREHOUSE || (at > 0u && at + 1u < bays) {
        return SAME;
    }
    let pick = rnd(id * 83u + 9u);
    return select(select(SAME, GLASSY, pick < 0.55), STONE, pick < 0.3);
}

// The wall of the base: darker, or paler than a dark wall, and on offices and
// towers cut into courses of stone.
fn base_wall(id: u32, kind: u32, wall: Look, y: f32, dv: f32) -> Look {
    let deep = luma(wall.color) > 0.12 && rnd(id * 71u + 7u) < 0.75;
    var color = select(mix(wall.color, vec3(0.45, 0.42, 0.37), 0.6), wall.color * vec3(0.52, 0.50, 0.49), deep);
    if kind == OFFICE || kind == TOWER {
        let joint = 1.0 - span(fract(y / 0.62), 0.03, 0.97, max(0.5 * dv / 0.62, 1e-3));
        color *= 1.0 - 0.35 * joint * (1.0 - smoothstep(0.03, 0.1, dv));
    }
    return Look(color, wall.rough, wall.metal, wall.refl);
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

// A wall in cell (bay, fl), at c meters across a bay `bay` meters wide and
// up a floor h meters tall. w is half a pixel in meters; drift is how far
// the view moves across the wall per meter of depth.
fn openings(
    id: u32, kind: u32, base_s: Shade, bay: u32, fl: u32, top: u32, c: vec2<f32>, bay_m: f32, h: f32,
    w: vec2<f32>, drift: vec2<f32>,
) -> Facade {
    let base = base_s.look;
    let r = rnd(id * 13u + 3u);
    let pane = bay * 131u + fl * 7919u;
    shop = pcg(id * 7919u + bay / 3u);
    let x = c.x / bay_m;
    var near = base_s;
    var glass_share = 0.0;
    var avg_glass = far_glass(0.1);
    let trim = matte(trim_color(id, kind), 0.6);
    let frame_c = frame_paint(rnd(id * 41u + 9u));

    if kind == HOUSE {
        let facade = bay / FACADE;
        let local = bay % FACADE;
        let white = matte(srgb(vec3(0.93, 0.92, 0.88)), 0.6);
        var opened = false;
        if fl == 0u && local == 0u && rnd2(id, facade * 3u + 1u) < 0.4 {
            // A garage door of horizontal panels, set in a little.
            let lo = vec2(0.07 * bay_m, -1.0);
            let hi = vec2(0.93 * bay_m, 2.2);
            let tr = trace(c, lo, hi, 0.12, drift);
            if inbox(c, lo, hi, w) > 0.5 {
                if tr.side != 0u {
                    near = reveal(base, tr, 0.12);
                } else {
                    let groove = 1.0 - smoothstep(0.0, 0.08, fract(tr.q.y / 0.55));
                    near = Shade(matte(srgb(vec3(0.88, 0.87, 0.84)) * (1.0 - 0.18 * groove), 0.6), normalize(vec3(0.0, -0.3 * groove, 1.0)), vec3(0.0));
                }
            } else {
                near = mixs(near, solid(white), inbox(c, lo - vec2(0.12, 0.0), hi + vec2(0.12, 0.12), w));
            }
            opened = true;
        } else if fl == 0u && local == 1u + pcg(id ^ facade) % 2u && rnd2(id, facade * 5u + 2u) < 0.6 {
            // The front door, panelled, in a white casing.
            let lo = vec2(0.37 * bay_m, -1.0);
            let hi = vec2(0.63 * bay_m, 2.1);
            if inbox(c, lo, hi, w) > 0.5 {
                let tr = trace(c, lo, hi, 0.1, drift);
                if tr.side != 0u {
                    near = reveal(white, tr, 0.1);
                } else {
                    let door = sign_paint(rnd2(id, 77u)) * 0.8 + srgb(vec3(0.18, 0.12, 0.08)) * 0.4;
                    let dx = (tr.q.x - lo.x) / (hi.x - lo.x);
                    let panel = inbox(vec2(fract(dx * 2.0), tr.q.y), vec2(0.18, 0.25), vec2(0.82, 1.9), w * 2.0);
                    let lite = inbox(vec2(dx, tr.q.y), vec2(0.2, 1.45), vec2(0.8, 1.9), w);
                    near = solid(matte(door * (1.0 - 0.15 * panel), 0.5));
                    near = mixs(near, solid(far_glass(0.05)), lite);
                }
            } else {
                near = mixs(near, solid(white), inbox(c, lo - vec2(0.12, 0.0), hi + vec2(0.12, 0.14), w));
            }
            opened = true;
        }
        if !opened && rnd2(id, pane) < 0.7 {
            let reach = (0.16 + 0.07 * r) * bay_m;
            let head = min(2.25, h - 0.4);
            let lo = vec2(0.5 * bay_m - reach, 0.95);
            let hi = vec2(0.5 * bay_m + reach, head);
            let casing = inbox(c, lo - vec2(0.09), hi + vec2(0.09), w);
            if inbox(c, lo, hi, w) > 0.5 {
                let o = Opening(
                    lo, hi, 0.1, 0.05, vec2(0.0, (hi.y - lo.y) * 0.5), srgb(vec3(0.93, 0.92, 0.88)),
                    vec2(0.0, 0.0), vec2(bay_m, h - 0.1), 3.5, HOME, true,
                );
                near = look_in(id, pane, o, white, c, drift, w);
            } else if casing > 0.0 {
                near = mixs(near, solid(white), casing);
            } else if rnd(id * 43u + 5u) < 0.35 {
                // Shutters either side, in a dark paint.
                let shutter = max(
                    inbox(c, vec2(lo.x - 0.09 - 0.45 * reach, lo.y), vec2(lo.x - 0.11, hi.y), w),
                    inbox(c, vec2(hi.x + 0.11, lo.y), vec2(hi.x + 0.09 + 0.45 * reach, hi.y), w),
                );
                let louvre = 0.85 + 0.15 * step(0.5, fract(c.y / 0.07));
                near = mixs(near, solid(matte(sign_paint(rnd(id * 47u)) * 0.5 * louvre, 0.6)), shutter);
            }
            // The sill's shadow under it.
            near.look.color *= 1.0 - 0.3 * inbox(c, lo - vec2(0.12, 0.14), vec2(hi.x + 0.12, lo.y - 0.09), w);
        }
        glass_share = 0.7 * (0.32 + 0.14 * r) * 1.3 / h;
        avg_glass = far_glass(0.2);
    } else if kind == SHED {
        glass_share = 0.0;
    } else if kind == WAREHOUSE {
        // Tilt-up panels with joints at the bay edges, roll-up doors, some
        // up at a loading dock, a stripe of color near the top and a row
        // of high windows.
        let joint = 1.0 - span(x, 0.006, 0.994, w.x / bay_m);
        near.look.color *= 1.0 - 0.45 * joint;
        if rnd(id * 19u + 5u) < 0.5 {
            let stripe = span(c.y, h - 1.7, h - 1.3, w.y);
            near = mixs(near, solid(matte(sign_paint(rnd(id * 23u)), 0.7)), stripe);
        }
        let dock = rnd(id * 53u + 1u) < 0.5;
        let office = bay % FACADE == 0u && rnd2(id, (bay / FACADE) * 11u + 3u) < 0.6;
        if office {
            // A small office at the end of a facade: shop-front glazing
            // with a door in it.
            let lo = vec2(0.12 * bay_m, 0.0);
            let hi = vec2(0.88 * bay_m, min(2.7, h - 1.0));
            if inbox(c, lo, hi, w) > 0.5 {
                let o = Opening(
                    lo, hi, 0.12, 0.06, vec2(1.25, 2.2), srgb(vec3(0.66, 0.67, 0.68)),
                    vec2(-1.0, 0.0), vec2(bay_m + 1.0, 3.2), 6.0, WORK, true,
                );
                near = look_in(id, pane, o, base, c, drift, w);
            }
        } else if rnd2(id, bay) < 0.3 {
            var sill = -1.0;
            if dock {
                sill = 1.2;
            }
            let lo = vec2(0.2 * bay_m, sill);
            let hi = vec2(0.8 * bay_m, sill + 4.3);
            if inbox(c, lo, hi, w) > 0.5 {
                let tr = trace(c, lo, hi, 0.2, drift);
                if tr.side != 0u {
                    near = reveal(base, tr, 0.2);
                } else {
                    let rib = fract(tr.q.y / 0.09);
                    let ribs = 1.0 - 0.2 * step(0.5, rib);
                    near = Shade(Look(srgb(vec3(0.78, 0.79, 0.80)) * ribs, 0.5, 0.3, 0.5), normalize(vec3(0.0, 0.3 * (step(0.5, rib) - 0.5), 1.0)), vec3(0.0));
                }
            } else if dock {
                // Black bumpers either side under the door, and the dock's
                // shadow.
                let bump = max(
                    inbox(c, vec2(lo.x + 0.1, 0.7), vec2(lo.x + 0.35, 1.15), w),
                    inbox(c, vec2(hi.x - 0.35, 0.7), vec2(hi.x - 0.1, 1.15), w),
                );
                near = mixs(near, solid(matte(srgb(vec3(0.05)), 0.8)), bump);
                near.look.color *= 1.0 - 0.35 * inbox(c, vec2(lo.x - 0.3, -1.0), vec2(hi.x + 0.3, 1.2), w);
            }
        } else if rnd2(id, bay + 999u) < 0.15 {
            let lo = vec2(0.45 * bay_m, -1.0);
            let hi = vec2(0.57 * bay_m, 2.1);
            if inbox(c, lo, hi, w) > 0.5 {
                let tr = trace(c, lo, hi, 0.1, drift);
                if tr.side != 0u {
                    near = reveal(base, tr, 0.1);
                } else {
                    near = solid(matte(srgb(vec3(0.35, 0.36, 0.37)), 0.6));
                }
            }
        }
        if h > 6.5 && rnd(id * 59u + 3u) < 0.6 {
            let lo = vec2(0.12 * bay_m, h - 2.6);
            let hi = vec2(0.88 * bay_m, h - 2.0);
            if inbox(c, lo, hi, w) > 0.5 {
                let o = Opening(lo, hi, 0.08, 0.04, vec2(1.2, 0.0), srgb(vec3(0.6, 0.6, 0.6)), vec2(0.0, 0.0), vec2(bay_m, h), 20.0, PARKING, false);
                near = look_in(id, pane, o, base, c, drift, w);
            }
        }
        glass_share = 0.0;
    } else if kind == GARAGE {
        // Open floors between concrete spandrels and columns, cars and
        // lamps inside.
        var bottom = 1.05;
        if fl == 0u && rnd2(id, bay) < 0.2 {
            bottom = -1.0;
        }
        let lo = vec2(0.04 * bay_m, bottom);
        let hi = vec2(0.96 * bay_m, h - 0.3);
        if inbox(c, lo, hi, w) > 0.5 {
            let tr = trace(c, lo, hi, 0.3, drift);
            if tr.side != 0u {
                near = reveal(base, tr, 0.3);
            } else {
                let glow = room_lit(tr.q, vec2(-20.0, 0.0), vec2(bay_m + 20.0, h - 0.4), 12.0, drift, PARKING, id + bay * 7u);
                near = Shade(Look(srgb(vec3(0.03)), 0.9, 0.0, 0.3), vec3(0.0, 0.0, 1.0), glow * 1.6);
            }
        }
        avg_glass = matte(srgb(vec3(0.07, 0.07, 0.07)), 0.9);
        glass_share = 0.92 * (h - 1.35) / h;
    } else if fl == 0u && kind != APARTMENT {
        // Storefronts or a lobby on the ground floor.
        let lobby = kind == OFFICE || kind == TOWER;
        var sill = 0.45;
        var head = h - 1.25;
        if lobby {
            sill = 0.0;
            head = h - 0.6;
        }
        let door = rnd2(id, bay * 3u + 9u) < 0.3;
        let pier = 0.05 * bay_m;
        let dark = matte(srgb(vec3(0.14, 0.14, 0.15)), 0.5);
        if lobby {
            // Glass set back behind the columns, a transom bar across it.
            let lo = vec2(pier, 0.0);
            let hi = vec2(bay_m - pier, head);
            if inbox(c, lo, hi, w) > 0.5 {
                let o = Opening(
                    lo, hi, 0.6, 0.05, vec2((hi.x - lo.x) / 3.0, 0.0), frame_c,
                    vec2(-4.0, 0.0), vec2(bay_m + 4.0, h + 1.0), 9.0, LOBBY, false,
                );
                let tr = trace(c, lo, hi, 0.6, drift);
                near = look_in(id, pane, o, base, c, drift, w);
                if tr.side == 0u {
                    // The transom bar, and doors where there are doors.
                    near = mixs(near, solid(matte(frame_c, 0.45)), span(tr.q.y, 2.9, 3.0, w.y));
                    if door {
                        let d = inbox(tr.q, vec2(0.3 * bay_m, 0.0), vec2(0.7 * bay_m, 2.6), w);
                        let leaf = 1.0 - span(abs(tr.q.x - 0.5 * bay_m), 0.03, 2.0, w.x);
                        near = mixs(near, solid(matte(frame_c, 0.45)), d * max(leaf, 1.0 - inbox(tr.q, vec2(0.3 * bay_m + 0.08, 0.1), vec2(0.7 * bay_m - 0.08, 2.5), w)));
                    }
                }
            }
            avg_glass = far_glass(0.1);
            glass_share = 0.85;
        } else {
            // A shopfront: piers, a tiled base, display windows and a
            // transom over them, set into a recessed entry where there is a
            // door, and a fascia above.
            let transom = head - 0.5;
            let tile = matte(srgb(mix(vec3(0.16, 0.16, 0.17), vec3(0.42, 0.20, 0.16), step(0.6, rnd(id * 61u + 4u)))), 0.3);
            if c.y < sill && c.x > pier && c.x < bay_m - pier {
                near = solid(tile);
            }
            var lo = vec2(pier, sill);
            var hi = vec2(bay_m - pier, head);
            var depth = 0.15;
            let entry_lo = vec2(0.5 * bay_m - 0.8, 0.0);
            let entry_hi = vec2(0.5 * bay_m + 0.8, transom);
            if door && inbox(c, entry_lo, entry_hi, w) > 0.5 {
                lo = entry_lo;
                hi = entry_hi;
                depth = 1.2;
            }
            if inbox(c, lo, hi, w) > 0.5 {
                let tr = trace(c, lo, hi, depth, drift);
                if tr.side == 1u || tr.side == 2u {
                    // The sides of an entry are display glass too.
                    if depth > 1.0 {
                        let g = glazing(id, pane + 3u, vec2(tr.t, tr.q.y), lo, hi, vec2(drift.x, drift.y), vec2(0.0, 0.0), vec2(4.0, h), 4.0, STORE, false);
                        near = mixs(g, solid(matte(frame_c, 0.45)), 1.0 - span(tr.q.y, 0.45, transom, w.y));
                        near.n = side_normal(tr.side);
                    } else {
                        near = reveal(base, tr, depth);
                    }
                } else if tr.side == 4u {
                    near = reveal(tile, tr, depth);
                } else if tr.side != 0u {
                    near = reveal(base, tr, depth);
                } else if depth > 1.0 {
                    // The door at the back of the entry: glass in a frame.
                    let d = inbox(tr.q, vec2(0.5 * bay_m - 0.5, 0.0), vec2(0.5 * bay_m + 0.5, 2.3), w);
                    let pane_in = inbox(tr.q, vec2(0.5 * bay_m - 0.4, 0.15), vec2(0.5 * bay_m + 0.4, 2.2), w);
                    let o = Opening(
                        lo, hi, 0.0, 0.06, vec2(0.0, 0.0), frame_c,
                        vec2(-2.0, 0.0), vec2(bay_m + 2.0, h - 0.6), 8.0, STORE, false,
                    );
                    let g = look_in(id, pane, o, base, tr.q, drift, w);
                    near = mixs(g, solid(matte(frame_c, 0.45)), d * (1.0 - pane_in));
                    near.look.color *= 0.75;
                } else {
                    var bars = vec2(0.0, transom - sill);
                    if bay_m > 3.2 {
                        bars.x = (hi.x - lo.x) / 2.0;
                    }
                    let o = Opening(
                        lo, hi, 0.0, 0.06, bars, frame_c,
                        vec2(-2.0, 0.0), vec2(bay_m + 2.0, h - 0.6), 8.0, STORE, false,
                    );
                    near = look_in(id, pane, o, base, tr.q, drift, w);
                    if varied && near.look.rough < 0.1 && room_detail > 0.01 {
                        let goods_on = display(tr.q, drift, shop, w);
                        let shine = mix(0.16, 0.35 * SHOP_LIT * INDOOR, lit_up.w);
                        near.glow = mix(near.glow, goods_on.rgb * shine, goods_on.a * room_detail);
                        // A poster or two on the glass, in the sun as the wall is.
                        let k = rnd2(shop, bay);
                        let pinned = vec2(lo.x + 0.25 + (hi.x - lo.x - 1.3) * fract(k * 9.0), 0.9 + 0.3 * k);
                        let paper = inbox(tr.q, pinned, pinned + vec2(0.62, 0.86), w) * step(k, 0.4);
                        let ink = inbox(tr.q, pinned + vec2(0.06, 0.3), pinned + vec2(0.56, 0.8), w);
                        near = mixs(near, solid(matte(mix(srgb(vec3(0.88, 0.86, 0.80)), wares(fract(k * 23.0)) * 1.5, ink), 0.7)), paper);
                    }
                    // Paper or blinds in the transom of some shops.
                    if tr.q.y > transom + 0.06 && rnd2(id, bay * 5u + 1u) < 0.4 {
                        near = mixs(near, solid(matte(srgb(vec3(0.80, 0.78, 0.72)), 0.8)), 0.85);
                    }
                }
            }
            // The fascia over the shopfront, and its shadow line.
            let fascia = span(c.y, head + 0.1, h - 0.35, w.y) * span(c.x, pier, bay_m - pier, w.x);
            near = mixs(near, solid(Look(trim.color * 0.92, 0.6, 0.0, 0.5)), fascia);
            near.look.color *= 1.0 - 0.3 * span(c.y, h - 0.45, h - 0.35, w.y);
            avg_glass = far_glass(0.1);
        }
        glass_share = 0.85 * (head - sill) / h;
    } else if top == SAME && kind == TOWER && r < 0.75 {
        // Curtain wall: vision glass over spandrel panels, mullions standing
        // proud at the bays, each pane a little out of true.
        let tint = glass_tint(rnd(id * 29u + 1u));
        let spandrel = Look(tint * 0.45, 0.12, 0.7, 0.8);
        let mullion = matte(srgb(vec3(0.55, 0.56, 0.57)), 0.35);
        let lo = vec2(0.025 * bay_m, 1.0);
        let hi = vec2(0.975 * bay_m, h - 0.1);
        let wobble = vec3(rnd2(id, pane) - 0.5, rnd2(id, pane + 1u) - 0.5, 0.0) * 0.04;
        if inbox(c, vec2(lo.x, -1.0), vec2(hi.x, h + 1.0), w) > 0.5 {
            let tr = trace(c, vec2(lo.x, -1.0), vec2(hi.x, h + 1.0), 0.08, drift);
            if tr.side != 0u {
                near = Shade(mullion, side_normal(tr.side), vec3(0.0));
            } else if tr.q.y > lo.y && tr.q.y < hi.y {
                let glow = room_lit(tr.q, vec2(-6.0, 0.0), vec2(bay_m + 6.0, h - 0.6), 10.0, drift, WORK, pane ^ id);
                near = Shade(Look(tint * 0.5, 0.03, 0.55, 1.0), normalize(vec3(wobble.xy, 1.0)), glow * mix(0.35, 0.8, lit_up.w));
            } else {
                near = Shade(spandrel, normalize(vec3(wobble.xy * 0.5, 1.0)), vec3(0.0));
            }
        } else {
            near = solid(mullion);
        }
        let vision = Look(tint * 0.5, 0.03, 0.55, 1.0);
        return Facade(near, blend(spandrel, vision, 0.7));
    } else if top == SAME && kind == OFFICE && r < 0.5 {
        // Ribbon windows with mullions every half bay.
        let lo = vec2(-1.0, 0.9);
        let hi = vec2(bay_m + 1.0, h - 0.5);
        if c.y > lo.y && c.y < hi.y {
            let tint = glass_tint(rnd(id * 29u + 1u));
            let tr = trace(c, lo, hi, 0.12, drift);
            if tr.side != 0u {
                near = reveal(base, tr, 0.12);
            } else {
                let bar = 1.0 - span(fract(tr.q.x / bay_m * 2.0), 0.02, 0.98, w.x * 2.0 / bay_m);
                let glow = room_lit(tr.q, vec2(-4.0, -0.9), vec2(bay_m + 4.0, h - 1.4), 9.0, drift, WORK, pane ^ id);
                let g = Shade(Look(tint * 0.3, 0.04, 0.3, 0.9), vec3(0.0, 0.0, 1.0), glow);
                near = mixs(g, solid(matte(srgb(vec3(0.3, 0.31, 0.32)), 0.4)), bar);
            }
        }
        avg_glass = Look(glass_tint(rnd(id * 29u + 1u)) * 0.45, 0.04, 0.6, 1.0);
        glass_share = (h - 1.4) / h;
    } else if kind == APARTMENT && fl == 0u && rnd2(id, bay * 3u + 9u) < 0.15 {
        // An entrance: glazed double doors set back in a surround, under
        // the canopy fronts.rs puts over it.
        let lo = vec2(0.5 * bay_m - 0.95, 0.0);
        let hi = vec2(0.5 * bay_m + 0.95, min(2.7, h - 0.3));
        if inbox(c, lo, hi, w) > 0.5 {
            let o = Opening(
                lo, hi, 0.35, 0.06, vec2(0.95, 2.2), frame_c,
                vec2(-2.0, 0.0), vec2(bay_m + 2.0, h), 6.0, LOBBY, false,
            );
            near = look_in(id, pane, o, base, c, drift, w);
        } else {
            near = mixs(near, solid(trim), inbox(c, lo - vec2(0.15, 0.0), hi + vec2(0.15, 0.15), w));
        }
        glass_share = 0.3 * 2.7 / h;
    } else {
        // Windows set into the wall in the building's own rhythm, with a sill
        // under each.
        let o_ = rhythm(id, kind, h, top);
        let sub_m = bay_m / o_.n;
        let k = floor(x * o_.n);
        let sx = c.x - k * sub_m;
        let middle = (0.5 + o_.close * (1.0 - 2.0 * k)) * sub_m;
        let reach = o_.reach * sub_m;
        // A strip's recess runs on past the floors.
        var lo = vec2(middle - reach, select(o_.sill, -1.0, o_.strip));
        var hi = vec2(middle + reach, select(o_.head, h + 1.0, o_.strip));
        var window_trim = matte(srgb(vec3(0.14, 0.14, 0.15)), 0.5);
        if rnd(id * 37u + 2u) < 0.4 {
            window_trim = matte(srgb(vec3(0.90, 0.89, 0.86)), 0.6);
        }
        // On homes with no balconies standing out (fronts.rs), some bays have
        // one cut into the wall: a rail before glass doors in its shade.
        var p = vec2(sx, c.y);
        let cut = varied && kind == APARTMENT && fl > 0u && top == SAME && rnd2(id, 811u) >= 0.55
            && rnd2(id, (bay % FACADE) * 13u + 7u) < 0.35;
        var on_wall = true;
        if cut {
            let front = vec2(0.08 * bay_m, 0.0);
            let far = vec2(0.92 * bay_m, h - 0.28);
            on_wall = false;
            p = c;
            lo = vec2(0.24 * bay_m, 0.05);
            hi = vec2(0.76 * bay_m, min(2.3, h - 0.5));
            if inbox(c, front, far, w) > 0.5 {
                let back = trace(c, front, far, 1.1, drift);
                p = back.q;
                on_wall = back.side == 0u;
                if on_wall {
                    near.look.color *= 0.6;
                } else {
                    near = reveal(base, back, 1.1);
                }
            }
        }
        if (on_wall || !cut) && inbox(p, lo, hi, w) > 0.5 {
            var depth = 0.18;
            var room_kind = HOME;
            if kind == OFFICE || kind == TOWER {
                room_kind = WORK;
            }
            if is_brick(id, kind) || o_.strip {
                depth = 0.24;
            }
            // A glazed top floor stands back, in the shade of the roof; glass
            // round a corner does not.
            if top == GLAZED {
                depth = select(0.7, 0.12, corner);
            }
            var bars = vec2(0.0, 0.0);
            if cut {
                depth = 0.05;
                bars.x = 0.5 * (hi.x - lo.x);
            } else if o_.bars > 0.0 {
                bars.x = 2.0 * reach / o_.bars;
            }
            let o = Opening(
                lo, hi, depth, 0.06, bars, window_trim.color,
                vec2(-0.5 * sub_m, 0.0), vec2(1.5 * sub_m, h - 0.2), 4.5, room_kind, true,
            );
            near = look_in(id, pane + u32(k), o, base, p, drift, w);
            if o_.strip && !cut {
                let q = p + drift * depth;
                let panel = max(1.0 - smoothstep(o_.sill - w.y, o_.sill + w.y, q.y), smoothstep(o_.head - w.y, o_.head + w.y, q.y));
                near = mixs(near, solid(Look(glass_tint(rnd(id * 29u + 1u)) * 0.3, 0.35, 0.4, 0.6)), panel * step(abs(q.x - middle), reach));
            }
        } else if !o_.strip && !cut {
            // The sill, lit on top, and its shadow under it.
            let sill = o_.sill;
            let s = inbox(p, vec2(lo.x - 0.07, sill - 0.07), vec2(hi.x + 0.07, sill), w);
            near = mixs(near, Shade(trim, vec3(0.0, 0.5, 0.86), vec3(0.0)), s);
            near.look.color *= 1.0 - 0.35 * inbox(p, vec2(lo.x - 0.07, sill - 0.2), vec2(hi.x + 0.07, sill - 0.07), w) * (1.0 - smoothstep(sill - 0.2, sill - 0.07, c.y));
            // A lintel over brick openings.
            if is_brick(id, kind) {
                near = mixs(near, solid(trim), inbox(p, vec2(lo.x - 0.05, hi.y), vec2(hi.x + 0.05, hi.y + 0.18), w));
            }
        }
        if cut {
            // The rail, of bars or of one sheet, over a sill.
            let sheet = rnd(id * 101u + 3u) < 0.45;
            let bars_at = select(span(fract(c.x / 0.12), 0.0, 0.3, max(w.x / 0.12, 1e-3)), 1.0, sheet);
            let rail = span(c.x, 0.08 * bay_m, 0.92 * bay_m, w.x) * max(span(c.y, 0.98, 1.05, w.y), bars_at * span(c.y, 0.06, 1.0, w.y));
            let color = select(srgb(vec3(0.13, 0.13, 0.14)), trim.color, sheet);
            near = mixs(near, solid(matte(color, 0.5)), rail);
        }
        glass_share = 2.0 * o_.reach * (o_.head - o_.sill) / h;
        avg_glass = far_window(id);
    }
    return Facade(near, blend(base, avg_glass, glass_share));
}

// The wall above the top floor's windows: a gable, a parapet with a
// cornice, or a tower's crown. d is meters above the windows.
fn above(id: u32, kind: u32, base: Look, x: f32, d: f32, w: vec2<f32>) -> Look {
    let wy = w.y;
    if kind == MIXED || kind == SHOP || kind == OFFICE {
        let cornice = span(d, 0.0, 0.4, wy);
        let shadow = 1.0 - 0.5 * span(d, 0.4, 0.5, wy);
        let trim = Look(base.color * 1.25 + 0.02, base.rough, 0.0, 0.5);
        let b = Look(base.color * shadow, base.rough, base.metal, base.refl);
        if varied && rnd(id * 97u + 1u) < 0.45 {
            // A deeper one, on a row of brackets.
            let bracket = span(fract(x / 0.45), 0.0, 0.34, max(w.x / 0.45, 1e-3)) * span(d, 0.2, 0.42, wy);
            let shelf = span(d, 0.42, 0.72, wy);
            let under = Look(base.color * (1.0 - 0.28 * span(d, 0.17, 0.42, wy)), base.rough, base.metal, base.refl);
            return blend(under, trim, max(bracket, shelf));
        }
        return blend(b, trim, cornice);
    }
    if varied && kind == APARTMENT && rnd(id * 73u + 1u) < 0.6 {
        return blend(base, matte(trim_color(id, kind), 0.7), span(d, 0.0, 0.3, wy));
    }
    if kind == TOWER && rnd(id * 13u + 3u) < 0.75 {
        let tint = glass_tint(rnd(id * 29u + 1u));
        return Look(tint * 0.45, 0.12, 0.7, 0.8);
    }
    return base;
}

fn wall(
    id: u32, uv: vec2<f32>, du: f32, dv: f32, bay_m: f32, floor_h: f32, ground_h: f32, top: f32,
    view: vec3<f32>,
) -> Shade {
    let kind = id / 256u;
    let v = uv.y;
    let p = vec2(uv.x * bay_m, v);
    var base = wall_material(id, kind, p, dv);
    // Splash and grime darken the foot of the wall.
    base.look.color *= mix(0.8, 1.0, smoothstep(0.0, 2.0, v));
    if v < 0.0 {
        // The foundation, where the ground falls away.
        return solid(matte(srgb(vec3(0.52, 0.51, 0.49)) * (0.9 + 0.2 * noise(p * 2.0, id)), 0.9));
    }
    if v >= top {
        return Shade(above(id, kind, base.look, p.x, v - top, vec2(0.5 * du * bay_m, 0.5 * dv)), base.n, vec3(0.0));
    }
    var fl = 0u;
    var y = v;
    var h = ground_h;
    if v >= ground_h {
        let k = floor((v - ground_h) / floor_h);
        fl = 1u + u32(k);
        y = v - ground_h - k * floor_h;
        h = floor_h;
    }
    let last = u32(round(max(top - ground_h, 0.0) / floor_h));
    var crown = top_floor(id, kind, fl, last);
    let end = end_of(id, kind, u32(floor(uv.x)), last);
    let foot = base_floors(kind, last);
    if fl < foot || end == STONE {
        base.look = base_wall(id, kind, base.look, v, dv);
    }
    if end == GLASSY && fl > 0u {
        crown = GLAZED;
        corner = true;
    }
    // The rooms of a floor of offices are let together.
    storey = pcg(id * 7919u + fl * 31u);
    let w = vec2(max(0.5 * du * bay_m, 1e-4), max(0.5 * dv, 1e-4));
    let c = vec2(fract(uv.x) * bay_m, y);
    if foot > 0u && fl >= foot && crown == SAME && end == SAME {
        base.look = accented(id, kind, base.look, u32(floor(uv.x)), fl, c, bay_m, h, w);
    }
    // Pixels per window, across and up: below a few, show the average.
    let px = min(1.0 / max(du, 1e-6), h / max(dv, 1e-6));
    room_detail = smoothstep(10.0, 24.0, px);
    // Seen edge on, recesses would smear across the wall.
    let drift = -view.xy / max(view.z, 0.25);
    if px < 3.0 {
        let f = openings_far(id, kind, crown, base.look, h);
        return Shade(f, base.n, glow_far(kind, fl));
    }
    var f = openings(id, kind, base, u32(floor(uv.x)), fl, crown, c, bay_m, h, w, drift);
    // The band over the base, and the one under a top floor of its own, each
    // with its shadow on the wall below.
    let up = f32(foot > 0u && fl + 1u == foot) + f32(crown == SAME && last > 2u && fl + 1u == last && top_floor(id, kind, last, last) != SAME);
    if up > 0.0 {
        f.near = mixs(f.near, solid(matte(trim_color(id, kind), 0.7)), span(y, h - 0.26, h + 1.0, w.y));
        f.near.look.color *= 1.0 - 0.45 * span(y, h - 0.42, h - 0.26, w.y);
    }
    let far = Shade(f.far, vec3(0.0, 0.0, 1.0), glow_far(kind, fl));
    return mixs(far, f.near, smoothstep(3.0, 9.0, px));
}

// The light after dark of a wall whose windows are too far off to tell
// apart: that of the rooms lit, spread over the wall.
fn glow_far(kind: u32, fl: u32) -> vec3<f32> {
    var room = WORK;
    var glass = 0.35;
    if kind == HOUSE || kind == APARTMENT || (kind == MIXED && fl > 0u) {
        room = HOME;
        glass = 0.2;
    } else if kind == SHOP || kind == MIXED {
        room = STORE;
    } else if kind == GARAGE {
        room = PARKING;
    } else if kind == WAREHOUSE || kind == SHED {
        return vec3(0.0);
    }
    let lamps = lamps_of(room);
    let strength = select(LAMPLIT, 0.4 * SHOP_LIT, room == STORE);
    return lamps.rgb * (lamps.w * glass * 0.33 * INDOOR * strength * lit_up.w);
}

// A wall's average from afar, as openings gives it, without working out
// the openings.
fn openings_far(id: u32, kind: u32, top: u32, base: Look, h: f32) -> Look {
    let r = rnd(id * 13u + 3u);
    if kind == SHED || kind == WAREHOUSE {
        return base;
    }
    if kind == HOUSE {
        return blend(base, far_glass(0.2), 0.7 * (0.32 + 0.14 * r) * 1.3 / h);
    }
    if kind == GARAGE {
        return blend(base, matte(srgb(vec3(0.07)), 0.9), 0.92 * (h - 1.35) / h);
    }
    if top == SAME && kind == TOWER && r < 0.75 {
        let tint = glass_tint(rnd(id * 29u + 1u));
        return blend(Look(tint * 0.45, 0.12, 0.7, 0.8), Look(tint * 0.5, 0.03, 0.55, 1.0), 0.7);
    }
    if top == SAME && kind == OFFICE && r < 0.5 {
        let g = Look(glass_tint(rnd(id * 29u + 1u)) * 0.45, 0.04, 0.6, 1.0);
        return blend(base, g, (h - 1.4) / h);
    }
    let o = rhythm(id, kind, h, top);
    return blend(base, far_window(id), 2.0 * o.reach * (o.head - o.sill) / h);
}

// Clay tile in barrel courses of a color; uv as for a pitched roof.
fn clay(color: vec3<f32>, uv: vec2<f32>, seed: u32, du: f32, dv: f32) -> Look {
    let fade = 1.0 - smoothstep(0.02, 0.06, max(du, dv));
    let barrel = 0.5 + 0.5 * sin(uv.x * 6.2832 / 0.25);
    let course = smoothstep(0.85, 1.0, fract(uv.y / 0.35));
    let shade = mix(0.92, (0.72 + 0.4 * barrel) * (1.0 - 0.25 * course), fade);
    let mottle = 0.85 + 0.3 * noise(uv * vec2(4.0, 2.8), seed);
    return matte(color * shade * mottle, 0.75);
}

// A pitched roof: asphalt shingles, or clay tile in barrel courses. uv is
// meters along the eaves and up the slope.
fn roof(id: u32, uv: vec2<f32>, du: f32, dv: f32) -> Look {
    let r = rnd(id * 29u + 3u);
    let fade = 1.0 - smoothstep(0.02, 0.06, max(du, dv));
    if r < 0.15 {
        let color = srgb(vec3(0.62, 0.40, 0.30)) * (0.8 + 0.3 * rnd(id * 31u));
        return clay(color, uv, id, du, dv);
    }
    var greys = array<vec3<f32>, 6>(
        vec3(0.34, 0.33, 0.32), vec3(0.25, 0.24, 0.24), vec3(0.38, 0.32, 0.27),
        vec3(0.46, 0.42, 0.36), vec3(0.30, 0.27, 0.24), vec3(0.42, 0.42, 0.41),
    );
    let color = srgb(greys[min(u32(r * 6.0), 5u)]);
    let course = uv.y / 0.25;
    let row = floor(course);
    let along = uv.x / 0.9 + cell(vec2(row, 0.0), id + 1u);
    let tab = cell(vec2(floor(along), row), id);
    let lip = smoothstep(0.8, 1.0, fract(course));
    let shade = mix(1.0, (0.88 + 0.24 * tab) * (1.0 - 0.3 * lip), fade);
    let streaks = 0.9 + 0.2 * noise(uv * vec2(0.5, 0.25), id + 3u);
    return matte(color * shade * streaks, 0.85);
}

// A flat roof: white or grey membrane, gravel or tar. uv in meters.
fn deck(id: u32, uv: vec2<f32>, du: f32, dv: f32) -> Look {
    let r = rnd(id * 37u + 11u);
    var color = vec3(0.30, 0.30, 0.31);
    if r < 0.35 {
        color = vec3(0.80, 0.80, 0.78);
    } else if r < 0.65 {
        color = vec3(0.55, 0.55, 0.54);
    } else if r < 0.85 {
        color = vec3(0.60, 0.56, 0.50);
    }
    let fade = 1.0 - smoothstep(0.03, 0.1, max(du, dv));
    let seam = 1.0 - 0.15 * (1.0 - smoothstep(0.0, 0.03, abs(fract(uv.x) - 0.5))) * fade;
    let stains = 0.9 + 0.12 * noise(uv * 0.3, id) + 0.06 * noise(uv * 2.0, id + 5u);
    return matte(srgb(color) * seam * stains, 0.85);
}

// A rooftop unit: painted metal with louvres.
fn unit(id: u32, uv: vec2<f32>, du: f32, dv: f32) -> Look {
    let color = srgb(vec3(0.70, 0.71, 0.70)) * (0.85 + 0.2 * rnd(id * 41u));
    let fade = 1.0 - smoothstep(0.01, 0.04, max(du, dv));
    let louvre = 1.0 - 0.3 * step(0.5, fract(uv.y / 0.06)) * fade * step(0.3, uv.y);
    return Look(color * louvre, 0.5, 0.4, 0.5);
}

// One color, packed six bits a channel (facade.rs), with the roughness and
// metalness given; metal reflects more, as glass and polished metal do.
fn paint(packed: f32, rough: f32, metal: f32) -> Look {
    let p = u32(round(packed));
    let c = vec3(f32(p >> 12u), f32((p >> 6u) & 63u), f32(p & 63u)) / 63.0;
    return Look(srgb(c), rough, metal, mix(0.5, 1.0, metal));
}

// Horizontal blades every 0.4 m, v meters up, with dark glass between;
// far off, their average.
fn slats(blade: Look, v: f32, dv: f32) -> Look {
    let glass = Look(blade.color * 0.3, 0.08, 0.8, 0.9);
    let gap = span(fract(v / 0.4), 0.62, 0.96, max(dv / 0.8, 1e-4));
    let near = 1.0 - smoothstep(0.05, 0.2, dv);
    return blend(blade, glass, mix(0.3, gap, near));
}

// Awning canvas: woven and a little mottled. uv in
// meters along the awning and down its slope.
fn canvas(color: vec3<f32>, uv: vec2<f32>, dv: f32) -> Look {
    let fine = 1.0 - smoothstep(0.01, 0.04, dv);
    let weave = 1.0 - 0.05 * fine * step(0.5, fract(uv.x / 0.02));
    return matte(color * weave * (0.92 + 0.08 * noise(uv * 2.0, 3u)), 0.95);
}

// Solar panels: dark blue cells in a silver grid. uv in meters.
fn solar(uv: vec2<f32>, du: f32) -> Look {
    let fade = 1.0 - smoothstep(0.02, 0.06, du);
    let grid = 1.0 - span(fract(uv.x / 0.17), 0.06, 0.94, 0.02) * span(fract(uv.y / 0.17), 0.06, 0.94, 0.02);
    let frame = 1.0 - span(fract(uv.y / 1.65), 0.01, 0.99, 0.005);
    let c = mix(srgb(vec3(0.06, 0.08, 0.16)), srgb(vec3(0.6, 0.62, 0.65)), max(grid * 0.5, frame) * fade);
    return Look(c, 0.15, 0.3, 0.9);
}

// Precast or stone panels of a color, `size` m wide and tall, with
// joints `joint` m wide and `tone` darker, each panel a shade off its
// neighbours. p is meters along and up the wall, dp meters a pixel; far
// off, the joints fade to their average.
fn panels(color: vec3<f32>, p: vec2<f32>, size: vec2<f32>, joint: f32, tone: f32, dp: vec2<f32>) -> Look {
    let w = max(0.5 * dp, vec2(1e-4));
    let a = fract(p / size) * size;
    let h = 0.5 * joint;
    let face = span(a.x, h, size.x - h, w.x) * span(a.y, h, size.y - h, w.y);
    let fine = 1.0 - smoothstep(0.5 * joint, 2.0 * joint, max(dp.x, dp.y));
    let average = 1.0 - (1.0 - joint / size.x) * (1.0 - joint / size.y);
    let seam = mix(average, 1.0 - face, fine);
    let shade = 0.97 + 0.06 * cell(p / size, 31u);
    return matte(color * shade * (1.0 - tone * seam), 0.85);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    // Derivatives only in uniform control flow, so here.
    let du = fwidth(in.uv.x);
    let dv = fwidth(in.uv.y);
    // The true change of v a pixel, which fwidth overstates on a slant.
    let dv_true = length(vec2(dpdx(in.uv.y), dpdy(in.uv.y)));
    var id = u32(round(in.color.r));
    let surface = i32(round(-min(in.color.g, 0.0)));
    // The facade's frame: along the wall as uv.x runs, up, and out.
    let n = normalize(in.world_normal);
    let along = normalize(cross(vec3(0.0, 1.0, 0.0), n) + vec3(1e-6, 0.0, 0.0));
    let up = cross(n, along);
    // Meters along the wall in the world, for landmarks' glass, so its
    // rooms keep their place however the wall was built.
    let gx = dot(in.world_position.xyz + vec3(settings.x, 0.0, settings.z), along);
    let dgx = fwidth(gx);
    var look: Look;
    var shade_n = vec3(0.0, 0.0, 1.0);
    var glow = vec3(0.0);
    // Whether it is a wall of windows, which faces a street.
    var windowed = false;
    if surface == ROOF {
        look = roof(id, in.uv, du, dv);
    } else if surface == DECK {
        look = deck(id, in.uv, du, dv);
    } else if surface == UNIT {
        look = unit(id, in.uv, du, dv);
    } else if surface == PAINT {
        look = paint(in.color.r, in.color.b, in.color.a);
    } else if surface == SIGN {
        look = paint(in.color.r, in.color.b, in.color.a);
        glow = look.color * SIGN_LIT * lit_up.z * lit_up.w;
    } else if surface == SLATS {
        look = slats(paint(in.color.r, in.color.b, in.color.a), in.uv.y, dv);
    } else if surface == TILE {
        look = clay(paint(in.color.r, 0.0, 0.0).color, in.uv, id, du, dv);
    } else if surface == STUCCO {
        let p = vec2(in.uv.x * 3.0, in.uv.y);
        look = stucco(paint(in.color.r, 0.0, 0.0).color, p, id, dv);
    } else if surface == CANVAS {
        look = canvas(paint(in.color.r, 0.0, 0.0).color, in.uv, dv);
    } else if surface == STRIPES {
        let c = paint(in.color.r, 0.0, 0.0).color;
        let stripe = span(fract(in.uv.x / 0.6), 0.5, 1.0, max(du / 0.6, 1e-3));
        look = canvas(mix(c, srgb(vec3(0.92, 0.91, 0.87)), stripe), in.uv, dv);
    } else if surface == BRICK {
        let b = brick(in.uv, paint(in.color.r, 0.0, 0.0).color, 7u, dv);
        look = b.look;
        shade_n = b.n;
    } else if surface == SOLAR {
        look = solar(in.uv, max(du, dv));
    } else if surface == INK {
        // A stroke, uv.y running from -1 to 1 across it, so its change a
        // pixel gives its width in pixels: under two it fades into the
        // color under it, gone at one, rather than breaking into dashes
        // that crawl.
        let rm = u32(round(in.color.a));
        let ink = paint(in.color.r, f32(rm & 1023u) / 100.0, f32(rm >> 10u) / 100.0);
        let under = paint(in.color.b, 0.6, 0.0);
        let px = 2.0 / max(dv_true, 1e-6);
        look = blend(under, ink, smoothstep(1.0, 2.0, px));
    } else if surface == PANELS {
        // Sizes in twentieths of a meter, the joint in millimeters and its
        // tone in hundredths, ten bits apiece (facade.rs).
        let b = u32(round(in.color.b));
        let a = u32(round(in.color.a));
        let size = vec2(f32(b & 1023u), f32(b >> 10u)) / 20.0;
        let p = vec2(in.uv.x * 3.0, in.uv.y);
        let c = paint(in.color.r, 0.0, 0.0).color;
        look = panels(c, p, size, f32(a & 1023u) / 1000.0, f32(a >> 10u) / 100.0, vec2(3.0 * du, dv));
    } else if surface == TRIM {
        let kind = id / 256u;
        look = matte(trim_color(id, kind), 0.7);
    } else if surface == PLAIN {
        wall_render = id >> RENDER;
        id = id & ((1u << RENDER) - 1u);
        let kind = id / 256u;
        let s = wall_material(id, kind, vec2(in.uv.x * bay_meters(kind), in.uv.y), dv);
        look = s.look;
        shade_n = s.n;
    } else {
        // A landmark's render in the bits over the bay (facade.rs).
        wall_render = id >> RENDER;
        id = id & ((1u << RENDER) - 1u);
        // Meters per bay on this facade, given with the building's number.
        var bay_m = bay_meters((id % BAYS) / 256u);
        if id >= BAYS {
            bay_m = f32(id / BAYS) / 8.0;
        }
        id = id % BAYS;
        let view_f = vec3(dot(pbr.V, along), dot(pbr.V, up), dot(pbr.V, n));
        var s: Shade;
        if id / 256u == GLASS {
            let upright = 1.0 - step(0.5, abs(n.y));
            let far = smoothstep(0.7 * settings.y, settings.y, distance(in.world_position.xyz, view.world_position));
            let near = upright * (1.0 - far);
            s = glass(id % 256u, in.color.a, vec2(gx, in.uv.y), in.color.g, in.color.b, vec2(dgx, dv), view_f, near, upright);
        } else {
            // An ordinary building's top is given below zero (facade.rs).
            varied = in.color.a < 0.0;
            windowed = true;
            var ground_h = in.color.b;
            if varied {
                bays = u32(floor(in.color.b / COUNT));
                ground_h -= COUNT * f32(bays);
            }
            s = wall(id, in.uv, du, dv, bay_m, in.color.g, ground_h, abs(in.color.a), view_f);
        }
        look = s.look;
        shade_n = s.n;
        glow = s.glow;
    }
    pbr.material.base_color = vec4(look.color * ALBEDO, 1.0);
    pbr.material.perceptual_roughness = look.rough;
    pbr.material.metallic = look.metal;
    pbr.material.reflectance = vec3(look.refl);
    // The streetlights' light on the wall, as on the walk before it.
    let before = in.world_position.xyz + n * 2.0 + vec3(settings.x, 0.0, settings.z);
    glow += 0.35 * look.color * ALBEDO * lamplight(lamp_map, lamp_sampler, before, 11.0, in.world_position.xyz);
    pbr.material.emissive = vec4(glow, 0.0);
    if surface == 0 || surface == PLAIN || surface == BRICK {
        pbr.N = normalize(along * shade_n.x + up * shade_n.y + n * shade_n.z);
    }
    // Bevy works the ambient occlusion out from the base color times the
    // vertex color, which here holds the surface's numbers, not a color: it
    // left red unshaded and green shaded, tinting the shade pink. Work it
    // out again from the color drawn.
@if(SCREEN_SPACE_AMBIENT_OCCLUSION) {
        let at = vec2<i32>(in.position.xy - view.viewport.xy);
        let ssao = textureLoad(screen_space_ambient_occlusion_texture, at, 0i).r;
        pbr.diffuse_occlusion = min(vec3(1.0), ssao_multibounce(ssao, pbr.material.base_color.rgb));
        let roughness = perceptualRoughnessToRoughness(look.rough);
        let n_dot_v = max(dot(pbr.N, pbr.V), 0.0001);
        pbr.specular_occlusion = saturate(pow(n_dot_v + ssao, exp2(-16.0 * roughness - 1.0)) - 1.0 + ssao);
}
    // The ambient light is the sun thrown back by the ground and the walls
    // into the shade, and the engine gives it back off glossy surfaces as if
    // from all round, which turns glass a milky grey as light as the wall
    // it sits in. Glass gives back only what it faces: the sky from the sky
    // map and the street across the way (`mirrored`), so on glass the fill
    // is mostly left out.
    let gloss = 1.0 - smoothstep(0.08, 0.3, look.rough);
    pbr.diffuse_occlusion *= mix(1.0, 0.25, gloss);
    // The sky shows in a wall only where the street lets it: low on a wall,
    // reflections aimed near the horizon meet the buildings and trees
    // across the way, darker than the sky, so ground-floor glass keeps a
    // dark body at a glancing look and only glass high up, seen from
    // below, gives back the sky.
    var skyline = -0.2;
    if surface == 0 {
        skyline = mix(0.3, -0.2, saturate(in.uv.y / 60.0));
    }
    let r = reflect(-pbr.V, pbr.N);
    var open = smoothstep(skyline, skyline + 0.35, r.y);
    if windowed {
        // An ordinary building's windows face a street: a ray that leaves
        // them rises as it crosses, over the roofs there to the sky or under
        // them to what stands there. Roofs are of many heights, so the sky has
        // a broken edge in the glass, which moves as the car does.
        let across = ACROSS / max(dot(r, n), 0.15);
        let there = vec2(gx + across * dot(r, along), in.uv.y + across * r.y);
        // One lot in four is open, with the sky down to its hedge.
        let lot = cell(vec2(floor(there.x / 14.0), 0.0), 91u);
        let roof = select(1.7, 5.0 + 13.0 * (lot - 0.25), lot > 0.25);
        open = smoothstep(-0.5, 0.5, there.y - roof);
        if gloss * (1.0 - open) * (1.0 - lit_up.w) > 0.01 {
            // The day's light on it, more of which glass gives back the
            // further it is seen along the wall.
            let glancing = pow(1.0 - saturate(dot(pbr.V, pbr.N)), 5.0);
            let light = (0.15 + 0.6 * glancing) * gloss * (1.0 - open) * (1.0 - lit_up.w);
            pbr.material.emissive += vec4(over_the_way(there, clamp(3.0 * dv, 0.03, 0.5)) * light, 0.0);
        }
    }
    pbr.specular_occlusion *= mix(0.12, 1.0, open);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
