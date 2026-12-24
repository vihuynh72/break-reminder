// What tires and bodywork leave to see (see effects/mod.rs, which says what
// the corners of each quad hold). Marks and shadows lie on the ground; smoke
// and dust are balls of billows on sheets turned to the eye; scraps and
// sparks are streaks along their way. A pixel says how much it takes of the
// light behind it and what light it adds: a shadow only takes and a spark
// only adds, so one blending does for all.

import bevy_pbr::render::{
    clustered_forward::{get_clusterable_object_id, unpack_clusterable_object_index_ranges, view_fragment_cluster_index},
    forward_io::Vertex,
    mesh_functions,
    mesh_view_bindings::{clustered_lights, globals, lights, view},
    mesh_view_types::{DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT, POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE},
    pbr_lighting::getDistanceAttenuation,
    shadow_sampling::sample_shadow_map_hardware,
    shadows::{get_cascade_index, world_to_directional_light_local},
    view_transformations::position_world_to_clip,
};
import pitstop_game::world::lamplight::{place, shed};

@if(DEPTH_PREPASS)
import bevy_pbr::render::mesh_view_bindings::depth_prepass_texture;

@if(ATMOSPHERE)
import bevy_pbr::{
    atmosphere::functions::{calculate_visible_sun_ratio, clamp_to_surface},
    render::{mesh_view_bindings::atmosphere, pbr_lighting::sample_transmittance_lut},
};

struct Effect {
    // The way from the mesh's frame into the player's car's.
    car: mat4x4<f32>,
    // Half the car's width, its height and half its length, m, and how bright
    // its tail lamps are.
    body: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> effect: Effect;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var grain: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var grain_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var lamp_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var lamp_sampler: sampler;

const MARK: u32 = 0u;
const SHADE: u32 = 1u;
const SMOKE: u32 = 2u;
const DUST: u32 = 3u;
const SCRAP: u32 = 4u;
const SPARK: u32 = 5u;

// How long a mark lasts and fades, s, as marks.rs has them, and after how
// long the clock starts over.
const LIFE: f32 = 900.0;
const FADE: f32 = 10.0;
const CLOCK: f32 = 3600.0;
// What lies on the ground is drawn this share of its distance nearer the eye,
// where it looks the same but wins from the ground, paint and all.
const TOWARD: f32 = 0.004;
// A streak is at least this wide, as a share of its distance: a pixel.
const THIN: f32 = 0.0006;
// What rubber, smoke, dust, grass and soil give back of the light.
const RUBBER: f32 = 0.028;
const WHITE: vec3<f32> = vec3(0.64, 0.65, 0.66);
const EARTH: vec3<f32> = vec3(0.40, 0.32, 0.23);
const GRASS: vec3<f32> = vec3(0.10, 0.12, 0.035);
const SOIL: vec3<f32> = vec3(0.09, 0.065, 0.04);
const PI: f32 = 3.14159265;

struct Seen {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    // A number of its own, and the rest as the corners have it.
    @location(1) look: vec4<f32>,
    // Where it is drawn, and in w how high over the ground.
    @location(2) world: vec4<f32>,
    // The streetlights' light there.
    @location(3) lamps: vec3<f32>,
    // How much is left of a mark that goes early.
    @location(4) @interpolate(flat) left: f32,
    @location(5) @interpolate(flat) kind: u32,
    @location(6) @interpolate(flat) size: vec3<f32>,
    // Where it is in the car's frame.
    @location(7) car: vec3<f32>,
}

@vertex
fn vertex(v: Vertex) -> Seen {
    let model = mesh_functions::get_world_from_local(v.instance_index);
    let to_eye = view.world_position - model[3].xyz - v.position;
    let far = max(length(to_eye), 0.01);
    let kind = u32(v.color.r);
    var at = v.position;
    var out: Seen;
    out.kind = kind;
    out.uv = v.uv;
    out.look = vec4(fract(v.color.r), v.color.gba);
    out.size = v.normal;
    out.left = 1.0;
    var reach = 8.0;
    if kind <= SHADE {
        at += to_eye * TOWARD;
        reach = 4.0;
        let tag = mesh_functions::get_tag(v.instance_index);
        if tag > 0u {
            let left = f32(tag - 1u) / 16.0 - globals.time;
            out.left = saturate(select(left, left + CLOCK, left < -0.5 * CLOCK) / FADE);
        }
    } else if kind <= DUST {
        // The mirrors, whose view is narrow, would be filled by them many
        // times over: they show a third of them, each deeper.
        if view.clip_from_view[1][1] > 4.0 {
            out.look.w *= 2.0;
            if fract(out.look.x * 17.0) > 0.35 {
                out.position = vec4(0.0, 0.0, -1.0, 1.0);
                return out;
            }
        }
        at += (view.world_from_view[0].xyz * v.uv.x + view.world_from_view[1].xyz * v.uv.y) * v.normal.x;
    } else {
        let side = normalize(cross(v.normal, to_eye) + vec3(1e-6, 0.0, 0.0));
        at += v.normal * v.uv.y + side * v.uv.x * max(v.color.b, far * THIN);
    }
    let world = at + model[3].xyz;
    out.world = vec4(world, at.y - v.normal.y);
    out.car = (effect.car * vec4(at, 1.0)).xyz;
    let map = place(textureLoad(lamp_map, vec2(0), 0), world);
    out.lamps = shed(textureSampleLevel(lamp_map, lamp_sampler, map, 0.0), world.y, reach, world);
    out.position = position_world_to_clip(world);
    return out;
}

// The light there: the sun's on what faces it, the way to the sun, and the
// sky's and the ground's from all round, all as they come out of white.
struct Light {
    sun: vec3<f32>,
    toward: vec3<f32>,
    sky: vec3<f32>,
}

fn light(in: Seen, far: f32) -> Light {
    var out: Light;
    let sun = &lights.directional_lights[0];
    out.toward = (*sun).direction_to_light;
    out.sky = lights.ambient_color.rgb * view.exposure;
    out.sun = (*sun).color.rgb * view.exposure / PI;
    let cascade = get_cascade_index(0u, -far);
    if ((*sun).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u && cascade < (*sun).num_cascades {
        // One look at the shadow map: what is soft needs no soft edges.
        let off = vec3(0.0, (*sun).shadow_normal_bias * (*sun).cascades[cascade].texel_size, 0.0);
        let at = in.world.xyz + off + (*sun).shadow_depth_bias * out.toward;
        let on = world_to_directional_light_local(0u, cascade, vec4(at, 1.0));
        if on.w != 0.0 {
            out.sun *= sample_shadow_map_hardware(on.xy, on.z, i32((*sun).depth_texture_base_index + cascade));
        }
    }
@if(ATMOSPHERE) {
    // As the engine tints it (pbr_lighting.wesl).
    let air = atmosphere;
    let here = clamp_to_surface(air, (air.world_to_atmosphere * vec4(in.world.xyz, 1.0)).xyz);
    let high = dot(out.toward, normalize(here));
    out.sun *= sample_transmittance_lut(length(here), high)
        * calculate_visible_sun_ratio(air, length(here), high, (*sun).sun_disk_angular_size);
}
    return out;
}

// The headlights' light, on what gives it back any way it comes, or on level
// ground.
fn beams(in: Seen, far: f32, level: bool) -> vec3<f32> {
    let cluster = view_fragment_cluster_index(in.position.xy, -far, false);
    let found = unpack_clusterable_object_index_ranges(cluster);
    var sum = vec3(0.0);
    for (var i = found.first_spot_light_index_offset; i < found.first_rect_light_index_offset; i++) {
        let lamp = &clustered_lights.data[get_clusterable_object_id(i)];
        let to = (*lamp).position_radius.xyz - in.world.xyz;
        let way = normalize(to);
        let cone = (*lamp).light_custom_data;
        var aim = vec3(cone.x, sqrt(max(1.0 - cone.x * cone.x - cone.y * cone.y, 0.0)), cone.y);
        if ((*lamp).flags & POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE) != 0u {
            aim.y = -aim.y;
        }
        let inside = saturate(dot(-aim, way) * cone.z + cone.w);
        let left = getDistanceAttenuation(dot(to, to), (*lamp).color_inverse_square_range.w);
        sum += (*lamp).color_inverse_square_range.rgb * inside * inside * left * select(0.5, max(way.y, 0.0), level);
    }
    return sum * view.exposure / PI;
}

// Rubber on the road: ragged at its edges and patchy, with the grooves of the
// tread in it where the tire slid the way it points.
fn mark(in: Seen, far: f32, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    // Meters across and along it, on a picture of this size, m.
    let on = vec2(0.13, 1.0) / 0.7;
    let look = textureSampleGrad(grain, grain_sampler, in.uv * on, dx * on, dy * on);
    let wide = vec2(0.05, 0.19);
    let patches = textureSampleGrad(grain, grain_sampler, in.uv * wide + 0.37, dx * wide, dy * wide).b;
    let across = abs(in.uv.x);
    let edge = 1.0 - smoothstep(0.60, 1.0, across + 0.45 * (look.a - 0.5));
    // Gone where a pixel is as wide as a groove.
    let near = 1.0 - smoothstep(0.12, 0.4, abs(dx.x) + abs(dy.x));
    let grooves = smoothstep(0.35, 0.95, cos(in.uv.x * 15.7 + 1.2 * patches)) * in.look.z * near;
    var age = globals.time - in.look.y;
    age = select(age, age + CLOCK, age < 0.0);
    let left = in.left * (1.0 - smoothstep(LIFE - FADE, LIFE, age)) * (1.0 - smoothstep(110.0, 180.0, far));
    let much = in.look.w * edge * (1.0 - 0.4 * grooves) * (0.55 + 0.6 * patches) * (0.8 + 0.4 * look.a);
    let covers = min(0.86 * much, 0.86) * left;
    if covers < 0.004 {
        return vec4(0.0);
    }
    let lit = light(in, far);
    let falls = lit.sun * max(lit.toward.y, 0.0) + lit.sky + beams(in, far, true) + in.lamps;
    return vec4(RUBBER * falls * covers, covers);
}

// What smoke and dust keep of the sun off the ground: of the light there, the
// sun's share.
fn shade(in: Seen, far: f32) -> vec4<f32> {
    let ball = max(1.0 - dot(in.uv, in.uv), 0.0);
    let deep = in.look.w * ball * sqrt(ball) * 0.9;
    if deep < 0.004 {
        return vec4(0.0);
    }
    let lit = light(in, far);
    let sun = lit.sun * max(lit.toward.y, 0.0);
    let share = sun.g / (sun.g + lit.sky.g + in.lamps.g + 1e-4);
    return vec4(0.0, 0.0, 0.0, share * (1.0 - exp(-deep)));
}

// A puff: a ball of billows that comes apart into wisps as it ages, lit by
// the sun, more round its edge against it, by the sky and by every lamp.
fn sheet(in: Seen, far: f32, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    let ball = 1.0 - dot(in.uv, in.uv);
    if ball <= 0.0 {
        return vec4(0.0);
    }
    let radius = in.size.x;
    let age = in.look.y;
    // Its own piece of the picture, turned its own way.
    let turn = in.look.x * 50.0;
    let c = cos(turn);
    let s = sin(turn);
    let part = mat2x2(c, s, -s, c) * (0.13 + 0.07 * radius);
    let own = vec2(in.look.x * 7.31, in.look.x * 3.77) + age * 0.05;
    let look = textureSampleGrad(grain, grain_sampler, part * in.uv + own, part * dx, part * dy);
    let billows = ball + (look.b - 0.55) * 0.9 * sqrt(ball) - mix(0.1, 0.55, age);
    let thick = smoothstep(0.0, 0.55, billows) * smoothstep(0.0, 0.35, ball);
    var covers = 1.0 - exp(-in.look.w * thick);
    // Soft where it meets the ground, the car, and all else there is a depth
    // of to go by.
    covers *= smoothstep(0.0, 0.35 * radius + 0.05, in.world.w);
    let body = abs(in.car - vec3(0.0, 0.5 * effect.body.y + 0.1, 0.0)) - effect.body.xyz * vec3(1.0, 0.5, 1.0) + vec3(0.0, 0.1, 0.0);
    covers *= smoothstep(-0.02, 0.2, max(max(body.x, body.y), body.z));
@if(DEPTH_PREPASS) {
    let behind = textureLoad(depth_prepass_texture, vec2<i32>(in.position.xy), 0);
    covers *= smoothstep(0.0, 0.5, view.clip_from_view[3][2] / max(behind, 1e-7) - far);
}
    if covers < 0.004 {
        return vec4(0.0);
    }

    // The billows' slopes on the ball's own, turned back with the picture;
    // both they and their folds blur with age.
    let calm = 0.7 * age;
    let slope = (look.rg * 2.0 - 1.0) * 1.1 * (1.0 - calm);
    let lean = in.uv * 0.9 - vec2(c * slope.x + s * slope.y, c * slope.y - s * slope.x);
    let N = normalize(view.world_from_view[0].xyz * lean.x + view.world_from_view[1].xyz * lean.y
        + view.world_from_view[2].xyz * sqrt(max(ball, 0.08)));
    let folds = mix(0.35 + 0.65 * calm, 1.0, saturate(look.b * 1.3));
    let lit = light(in, far);
    let ahead = normalize(in.world.xyz - view.world_position);
    let facing = pow(0.5 * dot(N, lit.toward) + 0.5, 1.4) * folds;
    let through = pow(saturate(dot(ahead, lit.toward)), 6.0) * (1.0 - covers) * 1.2;
    let above = 0.5 * N.y + 0.5;
    var falls = lit.sun * (facing + through) * in.look.z
        + lit.sky * (0.55 + 0.45 * above) * (0.7 + 0.3 * folds) * in.size.z
        + in.lamps * (0.35 + 0.65 * above) * folds;
    if effect.body.w > 0.0 {
        falls += beams(in, far, false) * (0.6 + 0.4 * folds);
        // The car's tail lamps, either side the same.
        let tail = vec3(abs(in.car.x), in.car.yz) - vec3(0.68 * effect.body.x, 0.7, effect.body.z);
        let glow = effect.body.w * smoothstep(-0.4, 0.3, tail.z) / (0.12 + 4.0 * dot(tail, tail));
        falls += vec3(1.0, 0.03, 0.012) * glow;
    }
    let color = select(WHITE, EARTH, in.kind == DUST);
    return vec4(color * falls * covers, covers);
}

// Sparks glow, white hot and then red; scraps of grass and soil tumble.
fn streak(in: Seen, far: f32) -> vec4<f32> {
    let across = in.uv.x * in.uv.x;
    if in.kind == SPARK {
        // Brightest at its head, and cooling.
        let hot = 1.0 - in.look.y;
        let along = 0.5 * in.uv.y + 0.5;
        let color = mix(vec3(2.6, 0.45, 0.04), vec3(9.0, 5.2, 2.0), hot * hot);
        // As wide as a pixel it is as faint as it is thin.
        let thin = saturate(in.look.z / (far * THIN));
        return vec4(color * exp(-3.0 * across) * along * along * smoothstep(0.0, 0.25, hot) * thin, 0.0);
    }
    let covers = in.look.w * (1.0 - smoothstep(0.5, 1.0, across)) * smoothstep(0.0, 0.2, 1.0 - in.look.y)
        * saturate(in.look.z / (far * THIN));
    let lit = light(in, far);
    let falls = 0.6 * lit.sun + lit.sky + in.lamps + beams(in, far, false);
    return vec4(mix(GRASS, SOIL, step(0.45, in.look.x)) * falls * covers, covers);
}

@fragment
fn fragment(in: Seen) -> @location(0) vec4<f32> {
    // Derivatives only in uniform control flow, so here.
    let dx = dpdx(in.uv);
    let dy = dpdy(in.uv);
    let far = view.clip_from_view[3][2] / in.position.z;
    if in.kind == MARK {
        return mark(in, far, dx, dy);
    }
    if in.kind == SHADE {
        return shade(in, far);
    }
    if in.kind <= DUST {
        return sheet(in, far, dx, dy);
    }
    return streak(in, far);
}
