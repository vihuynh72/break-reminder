//! The office under silver canopies on Shoreline Boulevard in Mountain View,
//! by the bay: some fifty square canopies of scaled silver panels, each hung
//! between its corners like cloth, step up like tents from the ground at
//! the edges to a peak in the middle, with a band of glass wherever one
//! stands over the next. White struts carry the edge over glass walls, and a
//! white ball of lace, taller than a house, stands on the plaza.
//!
//! Sources: the outline is OpenStreetMap's (way 741753434, © OpenStreetMap
//! contributors, ODbL). The canopies' grid and heights are measured in the
//! public survey from the air of 2020 (USGS 3DEP, Santa Clara County): over
//! each square the surface nearest its points, kept as nine heights. The
//! struts, the walls, the ball and the colors are by eye from photographs on
//! Wikimedia Commons, for shape and color only; the ball's place on the plaza is judged from them too.

use super::kit::{Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use crate::world::facade::{tag, Pattern, Surface};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};

pub const SILVER_CANOPIES: Landmark = Landmark {
    name: "Silver Canopies on Shoreline",
    // The middle of the outline.
    at: (37.422086, -122.079572),
    replaces: &[Replace::Containing(37.422086, -122.079572)],
    bounds: [[-113.0, -4.0, -98.0], [113.0, 34.0, 130.0]],
    build,
};

const WHITE: Finish = Finish::Paint(0xE9EAE8, 0.6, 0.1);
const WOOD: Finish = Finish::Paint(0x7A4A36, 0.8, 0.0);
const SHADE: Finish = Finish::Paint(0x8E9295, 0.9, 0.0);
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x33434A,
    floor: 4.6,
    ground: 4.6,
};

/// The canopies' silver scales, the white strip along their edges, their
/// undersides and the glass between them.
const SCALES: Surface = Surface::Paint {
    rgb: 0x9BA2A8,
    rough: 0.45,
    metal: 0.3,
    pattern: Pattern::Tile,
};
const EDGE: Surface = plain(0xE2E5E6, 0.5);
const UNDER: Surface = plain(0x747778, 0.9);
const CLERESTORY: Surface = Surface::Glass {
    room: Room::Office,
    tint: 0x5F7480,
    floor: 4.0,
    ground: 4.0,
};

const fn plain(rgb: u32, rough: f32) -> Surface {
    Surface::Paint {
        rgb,
        rough,
        metal: 0.0,
        pattern: Pattern::Flat,
    }
}

/// The canopies' grid, meters east and south of the landmark's point: where
/// four of them meet under the peak, and a square's two sides.
const PEAK: DVec2 = DVec2::new(-1.34, 11.85);
const ACROSS: DVec2 = DVec2::new(26.81, 15.9);
const ALONG: DVec2 = DVec2::new(16.02, -26.74);
/// How thick a canopy's edge is, and the most glass under one.
const THICK: f64 = 0.7;
const DROP: f64 = 4.6;

/// One canopy: its square in the grid and its height, tenths of a meter, at
/// the corners, the middles of the sides and the middle, three by three.
type Canopy = (i8, i8, [i16; 9]);

fn build(kit: &mut Kit) {
    for canopy in &CANOPIES {
        cloth(&mut kit.body, canopy);
    }
    // The floors under them, set back from the edge.
    let scaled =
        |by: f64| -> Vec<[f64; 2]> { EDGES.iter().map(|&[x, z]| [x * by, z * by]).collect() };
    let b = &mut kit.body;
    let ground = scaled(0.82);
    b.extrude(&ground, 0.0, 4.6, LOBBY, SHADE);
    b.extrude(&scaled(0.83), 4.6, 5.5, WOOD, SHADE);
    b.extrude(&scaled(0.72), 5.5, 10.0, LOBBY, SHADE);
    kit.solid(&ground);

    // Struts under the peaks along the edge, a pair to each.
    let mut feet = Vec::new();
    for &[x, z, y] in &STRUTS {
        let node = DVec2::new(x, z);
        let out = node.normalize();
        for side in [-1.0, 1.0] {
            let foot = node + out * 4.0 + out.perp() * 2.6 * side;
            let b = &mut kit.body;
            b.bar([foot.x, -2.5, foot.y], [x, y - 0.4, z], 0.75, WHITE);
            feet.push(foot.to_array());
        }
    }
    kit.posts(&feet, 0.6);
    ball(kit);
}

/// A canopy's height at `u` across and `v` along its square, 0 to 1.
fn height(heights: &[i16; 9], u: f64, v: f64) -> f64 {
    let part = |t: f64| {
        [
            2.0 * (t - 0.5) * (t - 1.0),
            4.0 * t * (1.0 - t),
            2.0 * t * (t - 0.5),
        ]
    };
    let (a, b) = (part(u), part(v));
    (0..9)
        .map(|k| a[k % 3] * b[k / 3] * f64::from(heights[k]) / 10.0)
        .sum()
}

/// Where `p` lies in the square at `a`, `b` of the grid, 0 to 1 each way.
fn within(p: DVec2, (a, b): (i8, i8)) -> DVec2 {
    let d = p - PEAK;
    let area = ACROSS.perp_dot(ALONG);
    let u = d.perp_dot(ALONG) / area - f64::from(a);
    let v = ACROSS.perp_dot(d) / area - f64::from(b);
    DVec2::new(u, v)
}

/// The canopies' square cut to the building's edge, its sides in pieces of
/// 10 m or so, counter-clockwise seen from above.
fn rim(&(a, b, _): &Canopy) -> Vec<DVec2> {
    let corner = |u: i8, v: i8| PEAK + ACROSS * f64::from(a + u) + ALONG * f64::from(b + v);
    let mut shape = vec![corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
    for k in 0..EDGES.len() {
        let from = DVec2::from(EDGES[k]);
        let along = DVec2::from(EDGES[(k + 1) % EDGES.len()]) - from;
        let inside = |p: DVec2| along.perp_dot(p - from);
        let mut cut = Vec::new();
        for (j, &p) in shape.iter().enumerate() {
            let q = shape[(j + 1) % shape.len()];
            let (dp, dq) = (inside(p), inside(q));
            if dp >= 0.0 {
                cut.push(p);
            }
            if dp * dq < 0.0 {
                cut.push(p.lerp(q, dp / (dp - dq)));
            }
        }
        shape = cut;
    }
    shape.dedup_by(|p, q| p.distance(*q) < 0.5);
    if shape.len() > 2 && shape[0].distance(shape[shape.len() - 1]) < 0.5 {
        shape.pop();
    }
    let turn: f64 = (0..shape.len())
        .map(|k| shape[k].perp_dot(shape[(k + 1) % shape.len()]))
        .sum();
    if turn > 0.0 {
        shape.reverse();
    }
    let mut points = Vec::new();
    for (k, &p) in shape.iter().enumerate() {
        let q = shape[(k + 1) % shape.len()];
        let pieces = (p.distance(q) / 10.5).ceil().max(1.0);
        points.extend((0..pieces as usize).map(|j| p.lerp(q, j as f64 / pieces)));
    }
    points
}

/// Draws one canopy: its hung top, scaled inside a white edge, an edge, and
/// below it glass down to whichever canopies beside it lie lower.
fn cloth(s: &mut Shapes, canopy: &Canopy) {
    let &(a, b, ref heights) = canopy;
    let rim = rim(canopy);
    let n = rim.len();
    let up = |p: DVec2| {
        let q = within(p, (a, b));
        height(heights, q.x, q.y).max(1.5)
    };
    let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
    // The surface's normal, from its slope.
    let normal = |p: DVec2| {
        let slope = |d: DVec2| (up(p + d) - up(p - d)) / (2.0 * d.length());
        DVec3::new(-slope(DVec2::X * 0.5), 1.0, -slope(DVec2::Y * 0.5))
            .normalize()
            .as_vec3()
    };
    let foot: Vec<f64> = rim
        .iter()
        .map(|&p| {
            let own = up(p);
            let lower = CANOPIES
                .iter()
                .filter(|c| (c.0, c.1) != (a, b))
                .filter_map(|c| {
                    let q = within(p, (c.0, c.1));
                    let near = (-0.01..=1.01).contains(&q.x) && (-0.01..=1.01).contains(&q.y);
                    near.then(|| height(&c.2, q.x, q.y).max(1.5) - THICK)
                })
                .fold(own - THICK, f64::min);
            lower.max(own - DROP)
        })
        .collect();
    let middle = rim.iter().sum::<DVec2>() / n as f64;
    let ring: Vec<DVec2> = rim.iter().map(|&p| p.lerp(middle, 0.13)).collect();
    let place = |s: &mut Shapes, p: DVec3, normal: Vec3, uv: Vec2, surface: Surface| {
        let p = s.world(p.to_array());
        s.geometry.vertex(p, normal, uv, tag(0, 0, surface))
    };
    // The scales run along the square's sides.
    let flat = |p: DVec2| {
        let q = within(p, (a, b));
        Vec2::new(
            (q.x * ACROSS.length()) as f32,
            (q.y * ALONG.length()) as f32,
        )
    };
    let top = |s: &mut Shapes, p: DVec2, surface: Surface| {
        place(s, at(p, up(p)), normal(p), flat(p), surface)
    };
    let crown = top(s, middle, SCALES);
    let inner: Vec<u32> = ring.iter().map(|&p| top(s, p, SCALES)).collect();
    let within_edge: Vec<u32> = ring.iter().map(|&p| top(s, p, EDGE)).collect();
    let outer: Vec<u32> = rim.iter().map(|&p| top(s, p, EDGE)).collect();
    let under: Vec<u32> = rim
        .iter()
        .zip(&foot)
        .map(|(&p, &y)| place(s, at(p, y), Vec3::NEG_Y, flat(p), UNDER))
        .collect();
    let low = foot.iter().sum::<f64>() / n as f64;
    let hub = place(s, at(middle, low), Vec3::NEG_Y, Vec2::ZERO, UNDER);
    for k in 0..n {
        let j = (k + 1) % n;
        s.geometry.triangle(crown, inner[k], inner[j]);
        s.geometry
            .quad([within_edge[k], outer[k], outer[j], within_edge[j]]);
        s.geometry.triangle(hub, under[j], under[k]);
        // The edge, and the glass under it where it stands high enough.
        let out = (rim[j] - rim[k]).normalize();
        let out = DVec3::new(-out.y, 0.0, out.x).as_vec3();
        let mut strip = |[y0, y1]: [f64; 2], [z0, z1]: [f64; 2], surface: Surface| {
            let long = rim[k].distance(rim[j]) as f32;
            let corners = [
                (rim[k], z0, 0.0),
                (rim[j], z1, long),
                (rim[j], y1, long),
                (rim[k], y0, 0.0),
            ];
            let quad =
                corners.map(|(p, y, u)| place(s, at(p, y), out, Vec2::new(u, y as f32), surface));
            s.geometry.quad(quad);
        };
        let tops = [up(rim[k]), up(rim[j])];
        let feet = [foot[k], foot[j]];
        let tall = tops[0] - feet[0] + tops[1] - feet[1] > 2.0 * THICK + 1.0;
        let lip = tops.map(|y| y - 0.55);
        strip(tops, lip, EDGE);
        strip(lip, feet, if tall { CLERESTORY } else { EDGE });
    }
}

/// The ball on the plaza: a white shell full of round holes.
fn ball(kit: &mut Kit) {
    const AT: [f64; 2] = [-98.0, 116.0];
    const RADIUS: f64 = 4.9;
    let mut profile: Vec<[f64; 2]> = (0..9)
        .map(|k| f64::from(k) * 20.0 - 90.0)
        .map(|a| a.to_radians().sin_cos())
        .map(|(up, out)| [RADIUS * out, RADIUS + RADIUS * up])
        .collect();
    // It stands on a flat foot and closes in a point.
    profile[0] = [1.4, 0.0];
    profile.push([0.0, 2.0 * RADIUS]);
    kit.body.turned(AT, &profile, 18, 0.0, WHITE);
    for k in 0..10 {
        let bearing = f64::from(k) * 36.0;
        let y = [4.0, 6.2][k as usize % 2];
        let flat = (RADIUS * RADIUS - (y - RADIUS) * (y - RADIUS)).sqrt() - 0.12;
        let d = super::kit::dir(bearing) * flat;
        let radius = [1.15, 0.8][k as usize % 2];
        kit.fine
            .disc([AT[0] + d.x, y, AT[1] + d.y], bearing, radius, 0.3, SHADE);
    }
    kit.posts(&[AT], 2.5);
}

/// Way 741753434, the building's edge, simplified to a meter, clockwise
/// seen from above.
const EDGES: [[f64; 2]; 21] = [
    [-111.3, -52.5],
    [-71.0, -71.3],
    [-48.2, -80.9],
    [-20.6, -87.9],
    [-5.8, -91.6],
    [38.3, -95.8],
    [63.2, -96.3],
    [80.7, -58.5],
    [91.3, -33.1],
    [101.9, 9.5],
    [106.1, 53.8],
    [106.8, 78.6],
    [84.8, 89.6],
    [43.8, 106.8],
    [1.2, 117.6],
    [-42.9, 121.7],
    [-67.6, 122.4],
    [-78.6, 100.4],
    [-95.9, 59.2],
    [-106.4, 16.7],
    [-110.6, -27.8],
];
/// Where four canopies meet over the edge's struts: east, south and up.
const STRUTS: [[f64; 3]; 13] = [
    [-97.8, -9.1, 13.0],
    [-65.7, -62.6, 12.4],
    [-87.0, 33.5, 13.8],
    [-22.9, -73.4, 13.8],
    [-76.2, 76.2, 12.8],
    [19.9, -84.3, 12.6],
    [-22.6, 108.0, 13.8],
    [73.5, -52.5, 12.8],
    [20.2, 97.1, 14.7],
    [84.3, -9.8, 14.2],
    [63.1, 86.3, 13.8],
    [95.1, 32.8, 12.6],
    [105.9, 75.4, 2.4],
];
const CANOPIES: [Canopy; 52] = [
    (-4, -2, [-68, 0, 69, -37, 31, 99, -6, 62, 131]),
    (-4, -1, [33, 83, 130, 27, 74, 122, 21, 68, 120]),
    (-4, 0, [31, 82, 133, 30, 78, 126, 28, 78, 126]),
    (-4, 1, [-1, 61, 124, -26, 36, 99, -50, 12, 75]),
    (-3, -3, [39, 66, 93, 68, 94, 122, 98, 124, 151]),
    (-3, -2, [118, 129, 138, 125, 133, 146, 139, 147, 159]),
    (-3, -1, [149, 165, 177, 163, 159, 184, 179, 183, 207]),
    (-3, 0, [178, 198, 215, 160, 160, 185, 148, 167, 187]),
    (-3, 1, [133, 143, 156, 122, 133, 146, 116, 129, 140]),
    (-3, 2, [99, 120, 141, 78, 98, 119, 57, 78, 99]),
    (-2, -4, [-78, -45, -13, 0, 32, 65, 78, 110, 143]),
    (-2, -3, [118, 124, 128, 133, 134, 142, 151, 154, 161]),
    (-2, -2, [156, 175, 186, 178, 170, 189, 202, 198, 227]),
    (-2, -1, [200, 222, 237, 226, 219, 244, 248, 254, 288]),
    (-2, 0, [241, 262, 283, 220, 218, 239, 201, 221, 244]),
    (-2, 1, [188, 189, 215, 175, 170, 186, 158, 177, 199]),
    (-2, 2, [138, 142, 149, 130, 132, 137, 121, 124, 129]),
    (-2, 3, [69, 97, 126, 4, 33, 61, -60, -32, -3]),
    (-1, -4, [31, 35, 36, 85, 85, 91, 140, 139, 148]),
    (-1, -3, [146, 160, 176, 172, 160, 199, 203, 195, 229]),
    (-1, -2, [202, 222, 246, 225, 219, 266, 252, 252, 291]),
    (-1, -1, [257, 277, 303, 283, 271, 305, 309, 297, 317]),
    (-1, 0, [296, 303, 307, 276, 271, 287, 257, 279, 307]),
    (-1, 1, [242, 241, 268, 223, 218, 239, 202, 222, 239]),
    (-1, 2, [196, 185, 203, 170, 159, 176, 149, 160, 166]),
    (-1, 3, [130, 122, 115, 83, 77, 67, 38, 31, 22]),
    (0, -4, [31, 34, 37, 84, 83, 92, 142, 140, 145]),
    (0, -3, [177, 164, 151, 195, 160, 172, 243, 202, 198]),
    (0, -2, [249, 225, 203, 261, 219, 226, 307, 260, 252]),
    (0, -1, [302, 276, 258, 299, 274, 282, 327, 317, 312]),
    (0, 0, [319, 286, 288, 315, 275, 273, 318, 284, 258]),
    (0, 1, [301, 244, 233, 277, 224, 218, 252, 226, 200]),
    (0, 2, [241, 187, 186, 204, 165, 166, 179, 163, 144]),
    (0, 3, [139, 128, 128, 85, 78, 79, 32, 30, 26]),
    (1, -4, [-6, -44, -81, 76, 38, 1, 158, 120, 83]),
    (1, -3, [138, 128, 120, 151, 136, 134, 170, 158, 150]),
    (1, -2, [199, 178, 158, 205, 169, 178, 250, 207, 200]),
    (1, -1, [247, 220, 200, 257, 223, 226, 315, 283, 255]),
    (1, 0, [286, 246, 237, 254, 222, 223, 254, 228, 203]),
    (1, 1, [223, 191, 189, 200, 173, 177, 206, 181, 161]),
    (1, 2, [152, 145, 142, 142, 135, 134, 134, 128, 125]),
    (1, 3, [139, 102, 66, 62, 25, -12, -15, -52, -89]),
    (2, -3, [98, 63, 28, 132, 97, 64, 168, 133, 100]),
    (2, -2, [147, 132, 117, 157, 136, 128, 173, 155, 141]),
    (2, -1, [192, 165, 144, 197, 163, 162, 249, 215, 183]),
    (2, 0, [214, 178, 170, 195, 163, 163, 204, 176, 149]),
    (2, 1, [157, 139, 126, 153, 135, 127, 157, 138, 124]),
    (2, 2, [154, 120, 85, 127, 92, 58, 100, 65, 30]),
    (3, -2, [79, -4, -86, 119, 36, -46, 159, 76, -6]),
    (3, -1, [138, 83, 25, 143, 85, 33, 158, 99, 41]),
    (3, 0, [130, 74, 24, 135, 83, 35, 146, 94, 43]),
    (3, 1, [147, 62, -23, 109, 24, -61, 72, -13, -99]),
];
