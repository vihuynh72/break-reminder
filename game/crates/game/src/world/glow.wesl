// Lamps as the eye sees them lit (see glow.rs): each a quad turned to the
// eye, a bright core in a soft halo. A lamp seen from so far that it would
// be less than a pixel or two is drawn that large and fainter instead, so
// rows of lamps run on into the distance and none flickers. The patch of
// road before a car's headlights is drawn here too, flat on the ground, and
// the night sky with its stars and the glare of the sun.

import bevy_pbr::render::{
    forward_io::Vertex,
    mesh_functions,
    mesh_view_bindings::view,
    view_transformations::position_world_to_clip,
};

struct Glow {
    // x: how far the city's lamps are up, 0 to 1; y: how far the night sky
    // is; z: how much of the dusk is left in it. The sun's glare has its
    // color here, and w: how much of it is light in the haze.
    up: vec4<f32>,
    // The way to the sun on the level: east and south. The glare has the way
    // itself, and w: how wide it is, as a slope from its middle.
    sun: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> glow: Glow;

// The least radius of a lamp's halo, as a share of its distance.
const LEAST: f32 = 0.006;
// Between these, m, a car's lamp loses its bright core as it comes near and
// its lens shows instead, and any lamp its halo right before the eye: it
// would hide the car it is on.
const CLOSE: vec2<f32> = vec2(12.0, 35.0);
// A lamp stands this much in front of its lens, out of its housing, m.
const PROUD: f32 = 0.45;
// How fast haze takes a lamp's light, by distance squared, as sky.rs has it.
const HAZE: f32 = 0.00054;

// The clear night sky over a city: blue-gray overhead, the light of the
// lamps on the haze in a band over the horizon, and the last blue where the
// sun went down.
const OVERHEAD: vec3<f32> = vec3(0.0090, 0.0125, 0.0240);
const CITY: vec3<f32> = vec3(0.0850, 0.0620, 0.0430);
const DUSK: vec3<f32> = vec3(0.0220, 0.0500, 0.1200);
// How far a far lamp's pool reaches, m, as glow.rs has it.
const POOL: f32 = 17.0;
// A star's radius, as a share of its distance: a pixel or so.
const STAR: f32 = 0.0014;

struct Lit {
    @builtin(position) position: vec4<f32>,
    // Across the quad, -1 to 1; z: 1 for a patch of road, 2 for the sky, 3
    // for a star, 4 for the sun, 5 for a far lamp's pool on the ground, and up
    // to 0.4 as a lamp shows its core.
    @location(0) uv: vec3<f32>,
    // For the sky, the way it is seen.
    @location(1) light: vec3<f32>,
}

@vertex
fn vertex(v: Vertex) -> Lit {
    let model = mesh_functions::get_world_from_local(v.instance_index);
    var p = (model * vec4(v.position, 1.0)).xyz;
    let to_eye = view.world_position - p;
    let far = max(length(to_eye), 0.01);
    var out: Lit;
    out.light = v.color.rgb * glow.up.x * exp(-pow(far * HAZE, 2.0));
    // Alpha is a lamp's radius, m, -1 for a patch of road, -2 for the sky, -3
    // for a star, -4 for the sun and -5 for a far lamp's pool.
    let radius = v.color.a;
    out.uv = vec3(v.uv, select(0.4, -radius, radius < 0.0));
    if radius < -4.5 {
        // Where the painted pools end (lamplight.wesl), and lifted a little
        // toward the eye, off ground drawn coarser there. None of it is
        // drawn nearer.
        let middle = p - POOL * vec3(v.uv.x, 0.0, v.uv.y);
        let off = distance(middle, view.world_position);
        out.light *= smoothstep(400.0, 500.0, off);
        out.position = select(
            position_world_to_clip(p + to_eye * 0.004), vec4(0.0, 0.0, -1.0, 1.0), off < 400.0);
        return out;
    }
    if radius < -1.5 {
        // Round the eye, and as far off as can be: behind all but the sky.
        out.light = v.position;
        p = view.world_position + v.position;
        if radius < -3.5 {
            out.light = glow.up.rgb;
            let across = normalize(cross(glow.sun.xyz, vec3(0.0, 1.0, 0.0)));
            let up = cross(across, glow.sun.xyz);
            p = view.world_position + glow.sun.xyz + (across * v.uv.x + up * v.uv.y) * glow.sun.w;
        } else if radius < -2.5 {
            out.light = v.color.rgb * glow.up.y * (1.0 - glow.up.z);
            p += (view.world_from_view[0].xyz * v.uv.x + view.world_from_view[1].xyz * v.uv.y) * STAR;
        }
        out.position = position_world_to_clip(p);
        out.position.z = 0.0;
        return out;
    }
    if radius > 0.0 {
        // A lamp that faces a way is seen from before it alone.
        let facing = (model * vec4(v.normal, 0.0)).xyz;
        if dot(facing, facing) > 0.1 {
            out.light *= smoothstep(0.0, 0.45, dot(normalize(facing), to_eye) / far);
            out.uv.z *= smoothstep(CLOSE.x, CLOSE.y, far);
        }
        // Brake lamps outshine the tail lamps they share a lens with.
        if mesh_functions::get_tag(v.instance_index) == 1u && v.color.r > 8.0 * v.color.g {
            out.light *= 3.0;
        }
        let size = max(radius, far * LEAST);
        out.light *= radius / size * smoothstep(0.0, 12.0, far);
        p += to_eye / far * min(PROUD, 0.5 * far);
        p += (view.world_from_view[0].xyz * v.uv.x + view.world_from_view[1].xyz * v.uv.y) * size;
    } else {
        // Too faint to see from afar.
        out.light *= 1.0 - smoothstep(60.0, 120.0, far);
    }
    out.position = position_world_to_clip(p);
    return out;
}

// What the night sky adds to the engine's, seen along `way`.
fn sky(way: vec3<f32>) -> vec3<f32> {
    let high = max(way.y, 0.0);
    let west = saturate(dot(normalize(way.xz + vec2(1e-5, 0.0)), glow.sun.xy));
    return OVERHEAD * (0.65 + 0.35 * exp(-3.0 * high)) + CITY * exp(-16.0 * high)
        + DUSK * glow.up.z * (0.3 + 0.7 * west * west) * exp(-4.0 * high);
}

@fragment
fn fragment(in: Lit) -> @location(0) vec4<f32> {
    let r = length(in.uv.xy);
    var shape: f32;
    if in.uv.z > 4.5 {
        let rim = max(1.0 - r, 0.0);
        shape = rim * rim;
    } else if in.uv.z > 3.5 {
        // Too bright to look at close by, then the light in the haze.
        let rim = max(1.0 - r, 0.0);
        shape = (12.0 * exp(-26.0 * r) + glow.up.w * exp(-5.0 * r)) * rim * rim;
    } else if in.uv.z > 2.5 {
        shape = 1.0 - smoothstep(0.2, 1.0, r);
    } else if in.uv.z > 1.5 {
        return vec4(sky(normalize(in.light)) * glow.up.y, 0.0);
    } else if in.uv.z > 0.5 {
        // Brightest a third of the way out, and wider as it goes.
        let along = 0.5 * (in.uv.y + 1.0);
        let across = in.uv.x / mix(0.45, 1.0, along);
        shape = smoothstep(0.0, 0.25, along) * pow(1.0 - along, 1.5) * exp(-3.0 * across * across);
    } else {
        let halo = max(1.0 - r, 0.0);
        shape = in.uv.z / 0.4 * (1.0 - smoothstep(0.10, 0.20, r)) + 0.12 * halo * halo * halo;
    }
    return vec4(in.light * shape, 0.0);
}
