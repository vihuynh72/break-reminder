// The cars' shader. One material draws every traffic and parked car: a vertex
// says what its surface is and its color (see body.rs), and the mesh's tag
// gives the car's paint, which lamps are lit and whether someone drives it
// (see finish.rs). After dark whoever drives has the lamps on, and the
// streetlights fall on all.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_functions::get_tag,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};
import pitstop_game::world::lamplight::{evening, place, shed};

@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

struct Looks {
    // The paints' colors, linear, and how much flake each has.
    paints: array<vec4<f32>, 16>,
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

// The tag's bits, as in finish.rs.
const LIT: u32 = 8u;
const DRIVEN: u32 = 1u << 5u;

// How high above a lamp's foot its light still falls on cars, m.
const REACH: f32 = 8.0;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr = pbr_input_from_standard_material(in, is_front);
    // The engine leaves the coat's normal out where a prepass drew the scene's.
    pbr.clearcoat_N = pbr.N;
    let what = u32(round(in.color.a));
    let tag = get_tag(in.instance_index);
    let drawn = in.world_position.xyz;
    let first = textureLoad(lamp_map, vec2(0), 0);
    let here = textureSampleLevel(lamp_map, lamp_sampler, place(first, drawn), 0.0);
    let running = select(0.0, step(0.01, evening(first)), (tag & DRIVEN) != 0u);

    var color = in.color.rgb;
    var rough = 0.6;
    var metal = 0.0;
    var refl = 0.3;
    var coat = 0.0;
    var glow = vec3(0.0);
    if what == PAINT {
        let paint = looks.paints[tag & 15u];
        color *= paint.rgb;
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
        rough = 0.15;
    } else if what == HEAD {
        let lit = max(f32((tag >> LIT) & 1u), running);
        glow = lit * vec3(1.5, 1.45, 1.3);
    } else if what == TAIL {
        let lit = max(f32((tag >> (LIT + 1u)) & 1u), 0.35 * running);
        glow = lit * vec3(0.8, 0.0, 0.0);
    } else if what == LEFT || what == RIGHT {
        let lit = f32((tag >> (LIT + what - 4u)) & 1u);
        glow = lit * vec3(1.5, 0.6, 0.0);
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
    // What a smooth surface gives back below the skyline is the street, not
    // the sky.
    let r = reflect(-pbr.V, pbr.N);
    pbr.specular_occlusion *= mix(0.12, 1.0, smoothstep(-0.04, 0.22, r.y));
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
