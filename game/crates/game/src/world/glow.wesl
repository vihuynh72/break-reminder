// Lamps as the eye sees them lit (see glow.rs): each a quad turned to the
// eye, a bright core in a soft halo. A lamp seen from so far that it would
// be less than a pixel or two is drawn that large and fainter instead, so
// rows of lamps run on into the distance and none flickers. The patch of
// road before a car's headlights is drawn here too, flat on the ground, and
// the light of the whole city in the sky over the horizon.

import bevy_pbr::render::{
    forward_io::Vertex,
    mesh_functions,
    mesh_view_bindings::view,
    view_transformations::position_world_to_clip,
};

// x: how far the city's lamps are up, 0 to 1.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> settings: vec4<f32>;

// The least and the greatest radius of a lamp's halo, as shares of its
// distance: right before the eye it would hide the car it is on.
const LEAST: f32 = 0.006;
const MOST: f32 = 0.06;
// A lamp stands this much in front of its lens, out of its housing, m.
const PROUD: f32 = 0.45;
// How fast haze takes a lamp's light, by distance squared, as sky.rs has it.
const HAZE: f32 = 0.00054;

struct Lit {
    @builtin(position) position: vec4<f32>,
    // Across the quad, -1 to 1; z: 1 for a patch of road, 2 for the sky.
    @location(0) uv: vec3<f32>,
    @location(1) light: vec3<f32>,
}

@vertex
fn vertex(v: Vertex) -> Lit {
    let model = mesh_functions::get_world_from_local(v.instance_index);
    var p = (model * vec4(v.position, 1.0)).xyz;
    let to_eye = view.world_position - p;
    let far = max(length(to_eye), 0.01);
    var out: Lit;
    out.light = v.color.rgb * settings.x * exp(-pow(far * HAZE, 2.0));
    // Alpha is a lamp's radius, m, -1 for a patch of road and -2 for the sky.
    let radius = v.color.a;
    out.uv = vec3(v.uv, max(-radius, 0.0));
    if radius < -1.5 {
        // Round the eye, and as far off as can be: behind all but the sky.
        out.light = v.color.rgb * settings.x;
        out.position = position_world_to_clip(view.world_position + v.position);
        out.position.z = 0.0;
        return out;
    }
    if radius > 0.0 {
        // A lamp that faces a way is seen from before it alone.
        let facing = (model * vec4(v.normal, 0.0)).xyz;
        if dot(facing, facing) > 0.1 {
            out.light *= smoothstep(0.0, 0.45, dot(normalize(facing), to_eye) / far);
        }
        // Brake lamps outshine the tail lamps they share a lens with.
        if mesh_functions::get_tag(v.instance_index) == 1u && v.color.r > 8.0 * v.color.g {
            out.light *= 3.0;
        }
        let size = clamp(radius, far * LEAST, far * MOST);
        out.light *= min(radius / size, 1.0);
        p += to_eye / far * min(PROUD, 0.5 * far);
        p += (view.world_from_view[0].xyz * v.uv.x + view.world_from_view[1].xyz * v.uv.y) * size;
    } else {
        // Too faint to see from afar.
        out.light *= 1.0 - smoothstep(60.0, 120.0, far);
    }
    out.position = position_world_to_clip(p);
    return out;
}

@fragment
fn fragment(in: Lit) -> @location(0) vec4<f32> {
    let r = length(in.uv.xy);
    var shape: f32;
    if in.uv.z > 1.5 {
        shape = pow(1.0 - in.uv.y, 3.0);
    } else if in.uv.z > 0.5 {
        // Brightest a third of the way out, and wider as it goes.
        let along = 0.5 * (in.uv.y + 1.0);
        let across = in.uv.x / mix(0.45, 1.0, along);
        shape = smoothstep(0.0, 0.25, along) * pow(1.0 - along, 1.5) * exp(-3.0 * across * across);
    } else {
        let halo = max(1.0 - r, 0.0);
        shape = 1.0 - smoothstep(0.10, 0.20, r) + 0.12 * halo * halo * halo;
    }
    return vec4(in.light * shape, 0.0);
}
