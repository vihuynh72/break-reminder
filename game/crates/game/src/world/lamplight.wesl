// The light the streetlights throw on what stands near them, read from the
// map of it that lamps.rs paints round the car.

import bevy_pbr::render::mesh_view_bindings::view;

// The map's side, m, after which it repeats, and how bright its white is:
// both as lamps.rs has them.
const SPAN: f32 = 2048.0;
const BRIGHTEST: f32 = 4.0;
// The colors of the lamps over the road and of the lanterns on the walks.
const ROAD_LAMP: vec3<f32> = vec3(1.0, 0.86, 0.66);
const LANTERN: vec3<f32> = vec3(1.0, 0.72, 0.42);

// The light at p, in the world's meters, on a surface with a matte color of
// one. `reach` is how far above the lamp's foot it still falls: a little on
// the ground, so a bridge's lamps leave the street below it dark, and about
// as high as the lamp on walls.
fn lamplight(map: texture_2d<f32>, tiled: sampler, p: vec3<f32>, reach: f32, drawn: vec3<f32>) -> vec3<f32> {
    return shed(textureSampleLevel(map, tiled, p.xz / SPAN, 0.0), p.y, reach, drawn);
}

// The same from what the map holds there, at the height y.
fn shed(here: vec4<f32>, y: f32, reach: f32, drawn: vec3<f32>) -> vec3<f32> {
    // It is painted for a tile, 512 m, every way from the camera's. Past
    // that glow.wesl draws a faint pool under each lamp.
    let near = 1.0 - smoothstep(400.0, 500.0, distance(drawn, view.world_position));
    let up = y - here.b * 255.0;
    let level = smoothstep(-6.0, -3.0, up) * (1.0 - smoothstep(0.5 * reach, reach, up));
    return (here.r * ROAD_LAMP + here.g * LANTERN) * BRIGHTEST * near * level;
}

// How far the lamps are up, 0 to 1, by the map's first pixel.
fn evening(first: vec4<f32>) -> f32 {
    return f32(u32(round(first.a * 255.0)) / 16u) / 15.0;
}

// Where on the map to look for what is drawn at `drawn`, by the map's first
// pixel, which says which of its four tiles a side is drawn at zero.
fn place(first: vec4<f32>, drawn: vec3<f32>) -> vec2<f32> {
    let tile = u32(round(first.a * 255.0)) % 16u;
    return drawn.xz / SPAN + vec2(f32(tile % 4u), f32(tile / 4u)) / 4.0;
}
