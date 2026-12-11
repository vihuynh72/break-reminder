//! San José's arena (Sink Combs Dethlefs, 1993, opened as San Jose Arena)
//! on West Santa Clara Street at Autumn Street: a box of ribbed stainless
//! steel between concrete piers, about 130 m square with its corners cut,
//! under a white space-frame roof whose edge shows as a truss, split corner
//! to corner with its south-west half raised. Glass halls braced in white
//! stand at the cut corners, under glass pyramids at the south-east, toward
//! the street, and the north-west; a curved, banded drum swells from each
//! side, off its middle and away from the pyramids.
//!
//! Sources: the outline is the county's, in the map pack, and
//! OpenStreetMap's way 24169210 (© OpenStreetMap contributors, ODbL), both
//! traced at the roof: about 130.5 by 131.3 m, turned 3.3° anticlockwise
//! from north, with the drums' bulges. LERA's page on the arena gives
//! 425 by 425 ft; Tutor Perini's gives the space frame roof, the ribbed
//! stainless steel and the glass pyramids at the front and back entrances.
//! Heights and the rest are by eye from photographs on Wikimedia Commons
//! (the arena's category), for shape only.

use super::kit::{dir, rect, Finish, Kit};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use std::f64::consts::SQRT_2;

pub const ARENA: Landmark = Landmark {
    name: "San José Arena",
    // Inside the north wall at the foot of the loading ramp, the lowest
    // ground under the arena, so that the walls reach down to it.
    at: (37.333363, -121.900918),
    // The map's outline carries a sponsor's name, so it is picked by place:
    // the middle of the roof.
    replaces: &[Replace::Containing(37.33278, -121.90125)],
    bounds: [[-110.0, -1.5, -15.0], [50.0, APEX + 0.5, 145.0]],
    build,
};

/// The middle of the arena, in meters east and south along its sides from
/// its point.
const MIDDLE: [f64; 2] = [-33.0, 63.0];
/// How far the streets round the arena are above its point.
const STREET: f64 = 4.9;

/// Ribbed stainless steel.
const STEEL: Finish = Finish::Slats(0x83888C, 0.45, 0.25);
/// The drums' bands, brighter.
const BAND: Finish = Finish::Slats(0x9A9FA2, 0.4, 0.3);
/// Glass block along the top of the drums.
const BLOCK: Finish = Finish::Paint(0xA9B5B3, 0.3, 0.2);
/// The dark bands between courses of steel.
const REVEAL: Finish = Finish::Paint(0x585C60, 0.6, 0.3);
const CONCRETE: Finish = Finish::Paint(0xB8B4AA, 0.9, 0.0);
/// The doors and openings of the ground floor, in the shade.
const OPENINGS: Finish = Finish::Paint(0x45494C, 0.7, 0.2);
/// The truss, the roof's edge and the frames of the glass.
const WHITE: Finish = Finish::Paint(0xF0F0EC, 0.5, 0.0);
/// The shade behind the truss.
const SHADE: Finish = Finish::Paint(0x55595D, 0.8, 0.2);
const ROOF: Finish = Finish::Paint(0xD0D0CB, 0.9, 0.0);
const GLASS: Finish = Finish::Windows {
    kind: Kind::Tower,
    look: 9,
    floor: 3.4,
    ground: STREET as f32 + 4.6,
};
/// The frosted glass of the panel over the front.
const FROSTED: Finish = Finish::Paint(0xDDE3E4, 0.6, 0.1);
/// The pyramids' glazing, pale and green between white bars.
const PYRAMID: Finish = Finish::Slats(0xC6D8D2, 0.15, 0.5);

/// The bearing of the north and south sides, eastward.
const AXIS: f64 = 86.7;
/// Half the walls' length east to west and north to south.
const HALF: [f64; 2] = [64.3, 64.7];
/// How far the corners are cut back along each side: deeply under the
/// pyramids, at the south-east and north-west, less at the other two.
const CUT: [f64; 2] = [12.0, 7.5];
/// The drums' middles, this far along their sides from the sides' middles.
const DRUM: f64 = 13.0;
/// Heights: the ground floor, the top of the steel, the bottom and top of
/// the roof's white edge.
const PLINTH: f64 = STREET + 4.5;
const WALL: f64 = STREET + 16.0;
const TRUSS: f64 = STREET + 18.6;
const EAVE: f64 = STREET + 19.2;
/// The raised half of the roof.
const HIGH: f64 = STREET + 23.0;
/// The halls under the pyramids: their width, their top and the pyramids'
/// tip.
const HALL: f64 = 17.0;
const HALL_TOP: f64 = STREET + 19.0;
const APEX: f64 = STREET + 29.5;
/// How far the glass stands out of the walls.
const PROUD: f64 = 0.5;

fn build(kit: &mut Kit) {
    walls(kit);
    roof(kit);
    let [hu, hv] = HALF;
    let [big, small] = CUT;
    for turn in [1.0, -1.0] {
        // The south-east corner and the south and east sides, or turned
        // round, the north-west corner and the north and west sides.
        let corner = [turn * (hu - big / 2.0), turn * (hv - big / 2.0)];
        hall(kit, corner, [turn / SQRT_2, turn / SQRT_2]);
        let corner = [turn * (hu - small / 2.0), -turn * (hv - small / 2.0)];
        stair(kit, corner, [turn / SQRT_2, -turn / SQRT_2]);
        drum(kit, [-turn * DRUM, turn * hv], [0.0, turn]);
        drum(kit, [turn * hu, -turn * DRUM], [turn, 0.0]);
        piers(kit, turn);
    }
    front(kit);
}

/// The point `u` m east and `v` m south of the middle, along the sides.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(AXIS) * (u + MIDDLE[0]) + dir(AXIS + 90.0) * (v + MIDDLE[1]);
    [p.x, p.y]
}

/// The compass bearing of a way given in meters east and south along the
/// sides.
fn bearing(way: [f64; 2]) -> f64 {
    AXIS + way[1].atan2(way[0]).to_degrees()
}

/// The point `along` m across and `ahead` m in front of a face whose
/// middle is `middle` and whose way out is `out`, both along the sides.
fn on(middle: [f64; 2], out: [f64; 2], along: f64, ahead: f64) -> [f64; 2] {
    at(
        middle[0] - out[1] * along + out[0] * ahead,
        middle[1] + out[0] * along + out[1] * ahead,
    )
}

/// The outline `out` m outside the walls, clockwise from the north side.
fn outline(out: f64) -> Vec<[f64; 2]> {
    let [hu, hv] = HALF.map(|h| h + out);
    // An outline moved out keeps its cut faces parallel.
    let [big, small] = CUT.map(|c| c + out * (2.0 - SQRT_2));
    vec![
        at(-hu + big, -hv),
        at(hu - small, -hv),
        at(hu, -hv + small),
        at(hu, hv - big),
        at(hu - big, hv),
        at(-hu + small, hv),
        at(-hu, hv - small),
        at(-hu, -hv + big),
    ]
}

/// The walls: a ground floor of doors and openings set back under three
/// courses of steel parted by dark bands, and over a white coping the
/// truss in the shade under the roof's white edge.
fn walls(kit: &mut Kit) {
    let wall = outline(0.0);
    let b = &mut kit.body;
    b.extrude(&outline(-0.8), 0.0, PLINTH, OPENINGS, ROOF);
    let bands = [8.0, 8.7, 12.6, 13.3].map(|h| STREET + h);
    let courses = [PLINTH, bands[0], bands[1], bands[2], bands[3], WALL];
    for (k, w) in courses.windows(2).enumerate() {
        let finish = if k % 2 == 0 { STEEL } else { REVEAL };
        b.extrude(&wall, w[0], w[1], finish, ROOF);
    }
    b.extrude(&outline(0.3), WALL, WALL + 0.5, WHITE, WHITE);
    b.extrude(&outline(-0.4), WALL + 0.5, TRUSS, SHADE, ROOF);
    b.extrude(&outline(0.3), TRUSS, EAVE, WHITE, ROOF);

    for k in 0..wall.len() {
        let (p, q) = (wall[k], wall[(k + 1) % wall.len()]);
        let length = (q[0] - p[0]).hypot(q[1] - p[1]);
        // The cut corners under the pyramids are glass to the roof.
        if (length - CUT[0] * SQRT_2).abs() < 0.1 {
            continue;
        }
        // Outward, to the left of the clockwise outline.
        let side = (q[0] - p[0]).atan2(p[1] - q[1]).to_degrees() - 90.0;
        // The kit draws thin slanting strokes only as lettering, so the
        // truss's diagonals are a run of V's, each with its margins 0.89 of
        // its height wide.
        let letter = TRUSS - WALL - 0.7;
        let count = ((length - 1.0) / (0.89 * letter)).floor() as usize;
        let back = dir(side) * -0.05;
        kit.fine.sign(
            [
                (p[0] + q[0]) / 2.0 + back.x,
                WALL + 0.6,
                (p[1] + q[1]) / 2.0 + back.y,
            ],
            side,
            [length - 0.6, letter, 0.1],
            &"V".repeat(count),
            letter,
            [SHADE, WHITE],
        );
    }
}

/// Concrete piers about 6.5 m apart up the steel of the south and east
/// sides, or turned round the north and west, clear of drums and corners.
fn piers(kit: &mut Kit, turn: f64) {
    let [hu, hv] = HALF;
    let [big, small] = CUT;
    // Each side's drum stands away from the south-east corner.
    let gap = 22.5 + 1.0;
    for south in [true, false] {
        let (side, end) = if south { (hv, hu) } else { (hu, hv) };
        for (from, to) in [
            (-end + small + 1.5, -DRUM - gap),
            (-DRUM + gap, end - big - 1.5),
        ] {
            let count = ((to - from) / 6.5).round().max(1.0) as usize;
            for j in 0..=count {
                let s = from + (to - from) * j as f64 / count as f64;
                let ([u, v], out) = if south {
                    ([s, side + 0.2], [0.0, 1.0])
                } else {
                    ([side + 0.2, s], [1.0, 0.0])
                };
                let pier = rect(at(turn * u, turn * v), [0.9, 0.5], bearing(out) + 90.0);
                kit.fine.extrude(&pier, 0.0, WALL, CONCRETE, CONCRETE);
            }
        }
    }
}

/// The roof: white, its south-west half raised along the diagonal between
/// the pyramids.
fn roof(kit: &mut Kit) {
    let [hu, hv] = HALF;
    let [big, small] = CUT;
    // Far enough in to stay out of sight from the streets.
    let inset = 12.0;
    // The middle of the south-east pyramid.
    let tip = [hu - big / 2.0, hv - big / 2.0].map(|c| c - HALL / 2.0 / SQRT_2);
    let raised = [
        at(tip[0], tip[1] + 0.5),
        at(-tip[0], -tip[1] + 0.5),
        at(-hu + inset, -hv + big + inset),
        at(-hu + inset, hv - small - inset * 0.4),
        at(-hu + small + inset * 0.4, hv - inset),
        at(hu - big - inset, hv - inset),
    ];
    kit.body.extrude(&raised, EAVE - 0.3, HIGH, STEEL, ROOF);
}

/// A glass hall in the cut corner whose middle is `middle`, facing `out`,
/// braced in white X's under a glass pyramid.
fn hall(kit: &mut Kit, middle: [f64; 2], out: [f64; 2]) {
    let side = bearing(out);
    kit.body.hipped(
        on(middle, out, 0.0, PROUD - HALL / 2.0),
        [HALL, HALL],
        side,
        [HALL_TOP, APEX],
        GLASS,
        PYRAMID,
    );
    braces(
        kit,
        middle,
        out,
        HALL,
        [STREET + 4.6, STREET + 11.8, HALL_TOP],
        3,
    );
}

/// The glass stair tower in the cut corner whose middle is `middle`,
/// facing `out`, braced as the halls are, up to the coping.
fn stair(kit: &mut Kit, middle: [f64; 2], out: [f64; 2]) {
    let width = CUT[1] * SQRT_2;
    let depth = 6.0;
    let tower = rect(
        on(middle, out, 0.0, PROUD - depth / 2.0),
        [width, depth],
        bearing(out) + 90.0,
    );
    kit.body.extrude(&tower, 0.0, WALL, GLASS, ROOF);
    braces(
        kit,
        middle,
        out,
        width,
        [STREET + 4.6, STREET + 10.3, WALL],
        2,
    );
}

/// White bracing over glass `width` m wide, standing `PROUD` m out of the
/// face whose middle is `middle`: posts at its edges and between `bays`
/// X's in each tier between `heights`, over a concrete lintel.
fn braces(
    kit: &mut Kit,
    middle: [f64; 2],
    out: [f64; 2],
    width: f64,
    heights: [f64; 3],
    bays: usize,
) {
    let side = bearing(out);
    let f = &mut kit.fine;
    for w in heights.windows(2) {
        let [x, z] = on(middle, out, 0.0, PROUD + 0.07);
        let tall = w[1] - w[0];
        f.sign(
            [x, w[0], z],
            side,
            [width - 0.4, tall, 0.1],
            &"X".repeat(bays),
            tall,
            [GLASS, WHITE],
        );
    }
    // An X with its margins is 0.87 of its height wide.
    let bay = 0.87 * (heights[1] - heights[0]);
    let posts = (0..=bays).map(|k| (k as f64 - bays as f64 / 2.0) * bay);
    for along in posts.map(|a| a.clamp(-width / 2.0 + 0.25, width / 2.0 - 0.25)) {
        let post = rect(on(middle, out, along, PROUD + 0.2), [0.5, 0.4], side + 90.0);
        f.extrude(&post, 0.0, heights[2], WHITE, WHITE);
    }
    let beam = rect(on(middle, out, 0.0, PROUD + 0.2), [width, 0.4], side + 90.0);
    f.extrude(&beam, heights[0] - 0.6, heights[0], CONCRETE, CONCRETE);
    f.extrude(&beam, heights[1] - 0.2, heights[1] + 0.2, WHITE, WHITE);
}

/// A drum 45 m wide on the side whose middle is `middle`, facing `out`: a
/// steel wall with piers curving 3 m out to 10.5 m up, a banded rim
/// curving 4.6 m out, glass block and a band to the coping.
fn drum(kit: &mut Kit, middle: [f64; 2], out: [f64; 2]) {
    let half = 22.5;
    // The curve `swell` m out at its middle, `s` m across.
    let curve = |swell: f64, s: f64| {
        let radius = (half * half + swell * swell) / (2.0 * swell);
        (radius * radius - s * s).sqrt() - (radius - swell)
    };
    let slab = |swell: f64| -> Vec<[f64; 2]> {
        (0..=8)
            .map(|k| {
                let s = -half + half * f64::from(k) / 4.0;
                on(middle, out, s, curve(swell, s))
            })
            .chain([on(middle, out, half, -0.5), on(middle, out, -half, -0.5)])
            .collect()
    };
    let b = &mut kit.body;
    b.extrude(&slab(3.0), 0.0, STREET + 10.5, STEEL, ROOF);
    b.extrude(&slab(4.6), STREET + 10.5, STREET + 12.6, BAND, ROOF);
    b.extrude(&slab(4.2), STREET + 12.6, STREET + 15.3, BLOCK, ROOF);
    b.extrude(&slab(4.4), STREET + 15.3, WALL, BAND, ROOF);
    for k in -4..=4 {
        let s = 5.0 * f64::from(k);
        // Square to the curve, which slopes this much there.
        let slope = (curve(3.0, s + 0.1) - curve(3.0, s - 0.1)) / 0.2;
        let way = [-out[1] + out[0] * slope, out[0] + out[1] * slope];
        let pier = rect(
            on(middle, out, s, curve(3.0, s) + 0.2),
            [0.8, 0.5],
            bearing(way),
        );
        kit.fine
            .extrude(&pier, 0.0, STREET + 10.5, CONCRETE, CONCRETE);
    }
}

/// The front, at the south-east hall: a frosted panel across the bracing,
/// left blank where the sponsor's name hangs, and "SAN JOSE", a letter on
/// each of seven striped posts.
fn front(kit: &mut Kit) {
    let middle = [HALF[0] - CUT[0] / 2.0, HALF[1] - CUT[0] / 2.0];
    let out = [1.0 / SQRT_2, 1.0 / SQRT_2];
    let side = bearing(out);
    let panel = rect(on(middle, out, 0.0, PROUD + 0.6), [11.0, 0.3], side + 90.0);
    kit.body
        .extrude(&panel, STREET + 12.9, STREET + 16.5, FROSTED, FROSTED);
    let stripes = [(-0.5, 1.0), (1.0, 1.6), (1.6, 2.6), (2.6, 3.2), (3.2, 4.4)];
    let f = &mut kit.fine;
    for (k, c) in "SANJOSE".chars().enumerate() {
        let p = on(middle, out, 7.5 - 2.5 * k as f64, PROUD + 1.8);
        let post = rect(p, [0.45, 0.45], side);
        for (j, (from, to)) in stripes.into_iter().enumerate() {
            let finish = if j % 2 == 0 { WHITE } else { REVEAL };
            f.extrude(&post, STREET + from, STREET + to, finish, finish);
        }
        // A letter 1 m tall stands on the post, held at its middle.
        f.sign(
            [p[0], STREET + 4.4 + 0.45, p[1]],
            side,
            [0.12, 0.1, 0.12],
            &c.to_string(),
            1.0,
            [WHITE, WHITE],
        );
    }
}
