// The facade shader. It paints building walls and roofs from the numbers
// each vertex carries (see facade.rs): uv.x counts bays along a facade and
// uv.y meters up from the ground floor, so windows follow floors on any wall.
// Detail too small to draw fades to the facade's average color.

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

// The paints below are given as they look; buildings reflect this share of
// it, so sunlit walls sit in the same range as the walks and roads.
const ALBEDO: f32 = 0.75;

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

// Each facade's bays start at a multiple of this (buildings.rs).
const FACADE: u32 = 100u;

struct Look {
    color: vec3<f32>,
    rough: f32,
    metal: f32,
    // Bevy's reflectance: 0.5 is the 4% of glass and most walls.
    refl: f32,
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

// The nominal bay of a kind in meters, to give textures a scale.
fn bay_meters(kind: u32) -> f32 {
    var m = array<f32, 9>(3.2, 3.4, 3.6, 4.2, 3.0, 1.6, 8.0, 7.5, 3.0);
    return m[min(kind, 8u)];
}

// Brick in running bond; far away, its average.
fn brick(p: vec2<f32>, color: vec3<f32>, seed: u32, dv: f32) -> vec3<f32> {
    let mortar = srgb(vec3(0.62, 0.60, 0.56));
    let far = mix(color, mortar, 0.15);
    let near = 1.0 - smoothstep(0.008, 0.025, dv);
    if near <= 0.0 {
        return far;
    }
    let course = p.y / 0.077;
    let row = floor(course);
    let along = p.x / 0.205 + 0.5 * fract(row * 0.5) * 2.0;
    let joint = max(
        1.0 - smoothstep(0.0, 0.14, fract(course)),
        1.0 - smoothstep(0.0, 0.05, fract(along)),
    );
    let each = color * (0.82 + 0.36 * cell(vec2(floor(along), row), seed));
    return mix(far, mix(each, mortar, joint), near);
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

// The wall itself before any opening: siding, stucco, brick, concrete or
// panels. p is in meters across and up the wall; dv is meters per pixel.
fn wall_material(id: u32, kind: u32, p: vec2<f32>, dv: f32) -> Look {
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
            // Lap siding: a shadow under each board's lip.
            let board = fract(p.y / 0.2);
            let lip = (1.0 - smoothstep(0.0, 0.18, board)) * fine;
            return matte(color * (1.0 - 0.25 * lip) * (1.0 + 0.04 * blotch), 0.8);
        }
        return stucco(color, p, id, dv);
    }
    if kind == APARTMENT {
        return stucco(stucco_paint(paint), p, id, dv);
    }
    if kind == MIXED || kind == SHOP {
        if pick < 0.4 {
            return matte(brick(p, brick_paint(paint), id, dv) * (1.0 + 0.06 * blotch), 0.85);
        }
        return stucco(stucco_paint(paint), p, id, dv);
    }
    if kind == WAREHOUSE {
        return matte(stucco_paint(paint) * (1.0 + 0.05 * blotch + 0.04 * grain), 0.85);
    }
    if kind == OFFICE && pick < 0.3 {
        return matte(brick(p, brick_paint(paint), id, dv) * (1.0 + 0.06 * blotch), 0.85);
    }
    // Offices, towers and garages: concrete.
    return matte(concrete_paint(paint) * (1.0 + 0.07 * blotch + 0.05 * grain), 0.85);
}

// Glass seen from outside: dark, with blinds or curtains in some windows.
// y is 0 at the window's sill and 1 at its head.
fn glass(id: u32, pane: u32, y: f32) -> Look {
    let r = rnd2(id, pane);
    var color = srgb(vec3(0.09, 0.11, 0.13)) * (0.75 + 0.5 * r);
    if r > 0.6 && y > 1.0 - (r - 0.6) * 2.2 {
        color = srgb(vec3(0.62, 0.60, 0.55)) * (0.5 + 0.3 * r);
    }
    return Look(color, 0.06, 0.0, 0.6);
}

// What a wall looks like near and far.
struct Facade {
    near: Look,
    far: Look,
}

// A wall in cell (bay, fl), at x across the bay (0 to 1) and y meters up a
// floor h meters tall. wx and wy are half a pixel in x and in meters.
fn openings(
    id: u32, kind: u32, base: Look, bay: u32, fl: u32, x: f32, y: f32, h: f32, wx: f32, wy: f32,
) -> Facade {
    let r = rnd(id * 13u + 3u);
    let pane = bay * 131u + fl * 7919u;
    let meters = bay_meters(kind);
    let trim_x = 0.08 / meters;
    var near = base;
    var glass_share = 0.0;
    var avg_glass = glass(id, 1u, 0.5);

    if kind == HOUSE {
        let facade = bay / FACADE;
        let local = bay % FACADE;
        let trim = matte(srgb(vec3(0.93, 0.92, 0.88)), 0.6);
        var opening = false;
        if fl == 0u && local == 0u && rnd2(id, facade * 3u + 1u) < 0.4 {
            // A garage door of horizontal panels.
            let m = span(x, 0.07, 0.93, wx) * span(y, -1.0, 2.2, wy);
            let panel = 1.0 - 0.18 * (1.0 - smoothstep(0.0, 0.08, fract(y / 0.55)));
            near = blend(near, matte(srgb(vec3(0.88, 0.87, 0.84)) * panel, 0.6), m);
            near = blend(near, trim, span(x, 0.05, 0.95, wx) * span(y, -1.0, 2.3, wy) - m);
            opening = true;
        } else if fl == 0u && local == 1u + pcg(id ^ facade) % 2u && rnd2(id, facade * 5u + 2u) < 0.6 {
            // The front door.
            let m = span(x, 0.37, 0.63, wx) * span(y, -1.0, 2.1, wy);
            let door = sign_paint(rnd2(id, 77u)) * 0.8 + srgb(vec3(0.18, 0.12, 0.08)) * 0.4;
            near = blend(near, trim, span(x, 0.37 - trim_x, 0.63 + trim_x, wx) * span(y, -1.0, 2.18, wy) - m);
            near = blend(near, matte(door, 0.5), m);
            opening = true;
        }
        if !opening && rnd2(id, pane) < 0.7 {
            let reach = 0.16 + 0.07 * r;
            let head = min(2.25, h - 0.4);
            let m = span(x, 0.5 - reach, 0.5 + reach, wx) * span(y, 0.95, head, wy);
            let frame = span(x, 0.5 - reach - trim_x, 0.5 + reach + trim_x, wx)
                * span(y, 0.87, head + 0.08, wy);
            near = blend(near, trim, frame - m);
            near = blend(near, glass(id, pane, (y - 0.95) / (head - 0.95)), m);
        }
        glass_share = 0.7 * (0.32 + 0.14 * r) * 1.3 / h;
    } else if kind == SHED {
        glass_share = 0.0;
    } else if kind == WAREHOUSE {
        // Tilt-up panels with joints at the bay edges, roll-up doors and a
        // stripe of color near the top.
        let joint = 1.0 - span(x, 0.006, 0.994, wx);
        near.color *= 1.0 - 0.45 * joint;
        if rnd(id * 19u + 5u) < 0.5 {
            let stripe = span(y, h - 1.7, h - 1.3, wy);
            near = blend(near, matte(sign_paint(rnd(id * 23u)), 0.7), stripe);
        }
        if rnd2(id, bay) < 0.3 {
            let m = span(x, 0.2, 0.8, wx) * span(y, -1.0, 4.3, wy);
            let ribs = 1.0 - 0.2 * step(0.5, fract(y / 0.09));
            near = blend(near, Look(srgb(vec3(0.78, 0.79, 0.80)) * ribs, 0.5, 0.3, 0.5), m);
        } else if rnd2(id, bay + 999u) < 0.15 {
            let m = span(x, 0.45, 0.57, wx) * span(y, -1.0, 2.1, wy);
            near = blend(near, matte(srgb(vec3(0.35, 0.36, 0.37)), 0.6), m);
        }
        glass_share = 0.0;
    } else if kind == GARAGE {
        // Open floors between concrete spandrels and columns.
        var bottom = 1.05;
        if fl == 0u && rnd2(id, bay) < 0.2 {
            bottom = -1.0;
        }
        let m = span(x, 0.04, 0.96, wx) * span(y, bottom, h - 0.3, wy);
        let depth = smoothstep(h - 0.9, h - 0.3, y);
        let inside = srgb(vec3(0.05, 0.05, 0.05)) + srgb(vec3(0.16, 0.16, 0.15)) * depth;
        near = blend(near, matte(inside, 0.9), m);
        avg_glass = matte(srgb(vec3(0.07, 0.07, 0.07)), 0.9);
        glass_share = 0.92 * (h - 1.35) / h;
    } else if fl == 0u && kind != APARTMENT {
        // Storefronts or a lobby on the ground floor.
        let lobby = kind == OFFICE || kind == TOWER;
        let pilaster = 1.0 - span(x, 0.05, 0.95, wx);
        var sill = 0.45;
        var head = h - 1.25;
        if lobby {
            sill = 0.0;
            head = h - 0.6;
        }
        let door = rnd2(id, bay * 3u + 9u) < 0.3;
        var m = span(x, 0.05, 0.95, wx) * span(y, sill, head, wy);
        if door {
            m = max(m, span(x, 0.38, 0.62, wx) * span(y, -1.0, head, wy));
        }
        var mullion = 1.0 - span(fract(x * 3.0), 0.03, 0.97, wx * 3.0);
        if !lobby {
            mullion = 1.0 - span(abs(x - 0.5), 0.012, 2.0, wx);
        }
        let frame = matte(srgb(vec3(0.16, 0.16, 0.17)), 0.4);
        let shop = Look(srgb(vec3(0.20, 0.19, 0.17)) * (0.7 + 0.6 * rnd2(id, pane)), 0.05, 0.0, 0.6);
        near = blend(near, matte(srgb(vec3(0.14, 0.14, 0.15)), 0.5), (1.0 - pilaster) * span(y, -1.0, sill, wy));
        near = blend(near, blend(shop, frame, mullion), m);
        if !lobby {
            let s = rnd2(id, bay * 5u + 4u);
            let band = span(y, head + 0.1, h - 0.35, wy) * (1.0 - pilaster);
            if s < 0.55 {
                near = blend(near, matte(sign_paint(s / 0.55), 0.5), band);
            }
        }
        avg_glass = shop;
        glass_share = 0.85 * (head - sill) / h;
    } else if kind == TOWER && r < 0.75 {
        // Curtain wall: vision glass over spandrel panels, mullions at bays.
        let tint = glass_tint(rnd(id * 29u + 1u));
        let spandrel = Look(tint * 0.45, 0.12, 0.7, 0.8);
        let vision = Look(tint * 0.6, 0.03, 0.8, 1.0);
        let m = span(x, 0.025, 0.975, wx) * span(y, 1.0, h - 0.1, wy);
        let mullion = matte(srgb(vec3(0.55, 0.56, 0.57)), 0.35);
        near = blend(blend(mullion, spandrel, span(x, 0.025, 0.975, wx)), vision, m);
        avg_glass = vision;
        glass_share = 0.7;
        return Facade(near, blend(spandrel, vision, glass_share));
    } else if kind == OFFICE && r < 0.5 {
        // Ribbon windows with mullions every half bay.
        let m = span(fract(x * 2.0), 0.02, 0.98, wx * 2.0) * span(y, 0.9, h - 0.5, wy);
        let band = span(y, 0.9, h - 0.5, wy);
        let frame = matte(srgb(vec3(0.3, 0.31, 0.32)), 0.4);
        let g = Look(glass_tint(rnd(id * 29u + 1u)) * 0.45, 0.04, 0.6, 1.0);
        near = blend(near, blend(frame, g, m), band);
        avg_glass = g;
        glass_share = (h - 1.4) / h;
    } else {
        // Punched windows, one or two to a bay.
        var n = 1.0;
        if kind != TOWER && kind != OFFICE && rnd(id * 31u + 7u) < 0.45 {
            n = 2.0;
        }
        let sub = fract(x * n);
        let reach = (0.2 + 0.1 * r) * mix(1.0, 1.4, n - 1.0);
        let sill = 0.85;
        let head = min(sill + 1.5 + 0.4 * r, h - 0.45);
        let m = span(sub, 0.5 - reach, 0.5 + reach, wx * n) * span(y, sill, head, wy);
        let edge = 0.06 * n / meters;
        let frame = span(sub, 0.5 - reach - edge, 0.5 + reach + edge, wx * n)
            * span(y, sill - 0.06, head + 0.06, wy);
        var trim = matte(srgb(vec3(0.14, 0.14, 0.15)), 0.5);
        if rnd(id * 37u + 2u) < 0.4 {
            trim = matte(srgb(vec3(0.90, 0.89, 0.86)), 0.6);
        }
        near = blend(near, trim, frame - m);
        // The head's shadow inside the reveal.
        let g = glass(id, pane + u32(floor(x * n)), (y - sill) / (head - sill));
        let lintel = 1.0 - 0.5 * smoothstep(head - 0.25, head, y);
        near = blend(near, Look(g.color * lintel, g.rough, g.metal, g.refl), m);
        glass_share = 2.0 * reach * (head - sill) / h;
    }
    return Facade(near, blend(base, avg_glass, glass_share));
}

// The wall above the top floor's windows: a gable, a parapet with a
// cornice, or a tower's crown. d is meters above the windows.
fn above(id: u32, kind: u32, base: Look, d: f32, wy: f32) -> Look {
    if kind == MIXED || kind == SHOP || kind == OFFICE {
        let cornice = span(d, 0.0, 0.4, wy);
        let shadow = 1.0 - 0.5 * span(d, 0.4, 0.5, wy);
        let trim = Look(base.color * 1.25 + 0.02, base.rough, 0.0, 0.5);
        let b = Look(base.color * shadow, base.rough, base.metal, base.refl);
        return blend(b, trim, cornice);
    }
    if kind == TOWER && rnd(id * 13u + 3u) < 0.75 {
        let tint = glass_tint(rnd(id * 29u + 1u));
        return Look(tint * 0.45, 0.12, 0.7, 0.8);
    }
    return base;
}

fn wall(id: u32, uv: vec2<f32>, du: f32, dv: f32, floor_h: f32, ground_h: f32, top: f32) -> Look {
    let kind = id / 256u;
    let v = uv.y;
    let p = vec2(uv.x * bay_meters(kind), v);
    var base = wall_material(id, kind, p, dv);
    // Splash and grime darken the foot of the wall.
    base.color *= mix(0.8, 1.0, smoothstep(0.0, 2.0, v));
    if v < 0.0 {
        // The foundation, where the ground falls away.
        return matte(srgb(vec3(0.52, 0.51, 0.49)) * (0.9 + 0.2 * noise(p * 2.0, id)), 0.9);
    }
    if v >= top {
        return above(id, kind, base, v - top, 0.5 * dv);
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
    let wx = max(0.5 * du, 1e-4);
    let wy = max(0.5 * dv, 1e-4);
    let f = openings(id, kind, base, u32(floor(uv.x)), fl, fract(uv.x), y, h, wx, wy);
    // Pixels per window, across and up: below a few, show the average.
    let px = min(1.0 / max(du, 1e-6), h / max(dv, 1e-6));
    return blend(f.far, f.near, smoothstep(3.0, 9.0, px));
}

// A pitched roof: asphalt shingles, or clay tile in barrel courses. uv is
// meters along the eaves and up the slope.
// Clay tile in barrel courses of a color; uv as for a pitched roof.
fn clay(color: vec3<f32>, uv: vec2<f32>, seed: u32, du: f32, dv: f32) -> Look {
    let fade = 1.0 - smoothstep(0.02, 0.06, max(du, dv));
    let barrel = 0.5 + 0.5 * sin(uv.x * 6.2832 / 0.25);
    let course = smoothstep(0.85, 1.0, fract(uv.y / 0.35));
    let shade = mix(0.92, (0.72 + 0.4 * barrel) * (1.0 - 0.25 * course), fade);
    let mottle = 0.85 + 0.3 * noise(uv * vec2(4.0, 2.8), seed);
    return matte(color * shade * mottle, 0.75);
}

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

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    // Derivatives only in uniform control flow, so here.
    let du = fwidth(in.uv.x);
    let dv = fwidth(in.uv.y);
    let id = u32(round(in.color.r));
    let surface = i32(round(-min(in.color.g, 0.0)));
    var look: Look;
    if surface == ROOF {
        look = roof(id, in.uv, du, dv);
    } else if surface == DECK {
        look = deck(id, in.uv, du, dv);
    } else if surface == UNIT {
        look = unit(id, in.uv, du, dv);
    } else if surface == PAINT {
        look = paint(in.color.r, in.color.b, in.color.a);
    } else if surface == SLATS {
        look = slats(paint(in.color.r, in.color.b, in.color.a), in.uv.y, dv);
    } else if surface == TILE {
        look = clay(paint(in.color.r, 0.0, 0.0).color, in.uv, id, du, dv);
    } else if surface == STUCCO {
        let p = vec2(in.uv.x * 3.0, in.uv.y);
        look = stucco(paint(in.color.r, 0.0, 0.0).color, p, id, dv);
    } else if surface == PLAIN {
        let kind = id / 256u;
        look = wall_material(id, kind, vec2(in.uv.x * bay_meters(kind), in.uv.y), dv);
    } else {
        look = wall(id, in.uv, du, dv, in.color.g, in.color.b, in.color.a);
    }
    pbr.material.base_color = vec4(look.color * ALBEDO, 1.0);
    pbr.material.perceptual_roughness = look.rough;
    pbr.material.metallic = look.metal;
    pbr.material.reflectance = vec3(look.refl);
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
    // The sky shows in a wall only where the street lets it: low on a wall,
    // reflections aimed near the horizon meet the buildings across the way.
    var skyline = -0.2;
    if surface == 0 {
        skyline = mix(0.3, -0.2, saturate(in.uv.y / 60.0));
    }
    let r = reflect(-pbr.V, pbr.N);
    pbr.specular_occlusion *= mix(0.3, 1.0, smoothstep(skyline, skyline + 0.35, r.y));
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
