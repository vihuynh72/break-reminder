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
    // It is painted for a tile, 512 m, every way from the camera's.
    let near = 1.0 - smoothstep(400.0, 500.0, distance(drawn, view.world_position));
    let here = textureSampleLevel(map, tiled, p.xz / SPAN, 0.0);
    let up = p.y - here.b * 255.0;
    let level = smoothstep(-6.0, -3.0, up) * (1.0 - smoothstep(0.5 * reach, reach, up));
    return (here.r * ROAD_LAMP + here.g * LANTERN) * BRIGHTEST * near * level;
}
