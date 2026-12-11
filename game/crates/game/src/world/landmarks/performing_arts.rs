//! The San José Center for the Performing Arts (William Wesley Peters of
//! Taliesin Associated Architects, 1972), at 255 Almaden Boulevard between
//! Park Avenue and West San Carlos Street: a theater drawn in circles. A
//! buff concrete drum holds the hall, and the stage's fly tower rises past
//! it toward Almaden. On the plaza side a glass lobby drum stands in a ring
//! of gold columns under gold circles set in round arches, with white
//! globes on its rim and a deep band cantilevered round its foot; a low
//! arcade wraps the hall's west side, and a fountain of three round basins
//! stands on the plaza.
//!
//! Sources: the outlines and heights of the hall, fly tower, lobby, south
//! drum and wings are OpenStreetMap's (ways 34852843 and 963262118 to
//! 963262125), as is the fountain (way 1432656349); © OpenStreetMap
//! contributors, ODbL. Their round parts are circles to a few centimeters:
//! the hall 24.4 m in radius, the lobby 11.6 m, the arcade 30.7 m round the
//! hall's middle. The arcade's height (OpenStreetMap has 4.5 m), the
//! lobby's band, columns, circles and globes and the colors are by eye from
//! photographs on Wikimedia Commons (category "San Jose Center for the
//! Performing Arts"), for shape and color only.

use super::kit::{arc, dir, rect, stations, Dome, Finish, Kit, Shapes};
use super::{Landmark, Replace};
use crate::world::facade::{tag, Surface};
use bevy::math::{DVec2, DVec3, Vec2, Vec3};
use std::f64::consts::TAU;

pub const PERFORMING_ARTS: Landmark = Landmark {
    name: "San Jose Center for the Performing Arts",
    // The middle of the hall's drum.
    at: (37.329654, -121.892593),
    replaces: &[Replace::Named("San Jose Center for the Performing Arts")],
    bounds: [[-43.0, -1.5, -62.5], [45.0, 21.5, 43.0]],
    build,
};

/// Board-marked concrete with a buff aggregate.
const CONCRETE: Finish = Finish::Paint(0xD4C6A4, 0.9, 0.0);
/// The hall's low cone of a roof.
const ROOF: Finish = Finish::Paint(0xA8A7A2, 0.9, 0.0);
const DECK: Finish = Finish::Deck(0);
const GLASS: Finish = Finish::Paint(0x283236, 0.1, 0.85);
/// Gold anodized aluminium: the lobby's columns and circles.
const GOLD: Finish = Finish::Paint(0xB8914E, 0.35, 0.8);
const GLOBE: Finish = Finish::Paint(0xF2EFE6, 0.3, 0.0);
/// The shade under the arcade's arches.
const SHADE: Finish = Finish::Paint(0x4A4136, 0.9, 0.0);
const RIM: Finish = Finish::Paint(0xB3AEA4, 0.9, 0.0);
const WATER: Finish = Finish::Paint(0x3D6B70, 0.25, 0.2);
const SPRAY: Finish = Finish::Paint(0xEEF2F2, 0.5, 0.0);
/// Bronze letters.
const INK: Finish = Finish::Paint(0x5A4A32, 0.6, 0.3);

const HALL_TOP: f64 = 16.4;
/// The lobby drum's middle.
const LOBBY: [f64; 2] = [7.78, -29.48];
/// Its glass.
const LOBBY_GLASS: f64 = 11.2;
/// The middle of the circles over the columns, and their radius: they
/// touch, and the parapet starts at their tops.
const CIRCLES: f64 = 8.95;
const CIRCLE: f64 = 1.3;
const PARAPET: f64 = CIRCLES + CIRCLE;
/// The arcade's outer face round the hall's middle, and its arches' feet.
const ARCADE: f64 = 30.67;
const ARCHES: f64 = 3.0;

fn build(kit: &mut Kit) {
    kit.body.extrude(&HALL, 0.0, HALL_TOP, CONCRETE, DECK);
    let o = point(&kit.body, &HALL, HALL_TOP);
    kit.body.cone([0.0, 0.0], 18.5, HALL_TOP, 2.0, 32, ROOF);
    kit.body.extrude(&FLY_TOWER, 0.0, 21.2, CONCRETE, DECK);
    kit.body.extrude(&SOUTH, 0.0, 12.1, CONCRETE, DECK);
    kit.body.extrude(&STEP, 0.0, 7.3, CONCRETE, DECK);
    kit.body.extrude(&EAST_WING, 0.0, 3.9, CONCRETE, DECK);
    // Globes along the east wing's parapet, set in from its face.
    for p in stations(&EAST_WING[14..=25], 6.5) {
        let p = DVec2::from(p);
        let [x, z] = (p + (DVec2::new(5.0, 1.0) - p).normalize() * 0.4).to_array();
        kit.fine.dome(&globe([x, z], 3.9), GLOBE);
    }
    lobby(kit, o);
    arcade(kit, o);
    fountain(kit);
    // Lettered on the east wing, toward Almaden Boulevard.
    for (line, y) in [("CENTER FOR THE", 2.55), ("PERFORMING ARTS", 1.6)] {
        kit.fine.sign(
            [43.75, y, 1.0],
            90.0,
            [7.6, 0.9, 0.4],
            line,
            0.55,
            [CONCRETE, INK],
        );
    }
}

/// The lobby: glass doors under a band cantilevered 4 m, a drum of glass
/// in gold columns, each carrying a gold circle with a tulip of arcs in it
/// under a round arch, a parapet with a globe over each bay, and the fly
/// tower's wide foot beside it.
fn lobby(kit: &mut Kit, o: DVec3) {
    let b = &mut kit.body;
    // What lies between the drum, the hall and the tower, closed through
    // the drum's middle.
    let mut foot = LOBBY_FOOT.to_vec();
    foot.push(LOBBY);
    b.extrude(&foot, 0.0, 12.3, CONCRETE, DECK);
    b.cylinder(LOBBY, 10.8, 0.0, 2.9, GLASS, CONCRETE);
    b.ring(LOBBY, [10.6, 15.3], 2.9, 4.3, CONCRETE);
    b.cylinder(LOBBY, LOBBY_GLASS, 4.3, PARAPET, GLASS, CONCRETE);
    b.cylinder(LOBBY, 11.58, PARAPET, 12.3, CONCRETE, DECK);

    // 26 bays round the drum, 13 of them in the open from the hall round
    // the north to the tower.
    let bay = |k: f64| k * 360.0 / 26.0;
    let at = |bearing: f64, out: f64| {
        let d = dir(bearing) * out;
        [LOBBY[0] + d.x, LOBBY[1] + d.y]
    };
    let f = &mut kit.fine;
    for k in 19..=31 {
        let bearing = bay(f64::from(k));
        f.columns(&[at(bearing, 11.4)], 0.2, 4.3, CIRCLES - CIRCLE, GOLD);
        let face = Upright::new(o, LOBBY, 11.45, bearing);
        face.bow(f, [0.0, CIRCLES], CIRCLE, [0.0, 360.0], GOLD);
        // The tulip: a shallow arc from the circle's foot up to each side.
        for (side, turn) in [(-1.0, [-48.8, -16.1]), (1.0, [196.1, 228.8])] {
            let middle = [1.974 * CIRCLE * side, CIRCLES + 1.257 * CIRCLE];
            face.bow(f, middle, 3.0 * CIRCLE, turn, GOLD);
        }
        f.dome(&globe(at(bearing, 11.1), 12.3), GLOBE);
    }
    // The concrete between the arches over neighbouring circles.
    let half = 11.5 * (TAU / 52.0).sin();
    for k in 19..31 {
        let face = Upright::new(o, LOBBY, 11.5, bay(f64::from(k) + 0.5));
        face.spandrel(f, half, [CIRCLES, PARAPET], CIRCLE + 0.08, CONCRETE);
    }
}

/// The arcade round the hall's west side: a buff fascia on shallow arches
/// over glass set back under it, with a globe over every other pier.
fn arcade(kit: &mut Kit, o: DVec3) {
    let b = &mut kit.body;
    b.extrude(&WEST_WING, ARCHES, 6.0, CONCRETE, DECK);
    let behind: Vec<[f64; 2]> = WEST_WING[..32]
        .iter()
        .copied()
        .chain(arc([0.0, 0.0], ARCADE - 1.5, [213.0, 353.0], 28))
        .chain(WEST_WING[57..].iter().copied())
        .collect();
    b.extrude(&behind, 0.0, ARCHES, GLASS, CONCRETE);

    let piers: Vec<f64> = (0..=17).map(|k| 215.0 + 8.0 * f64::from(k)).collect();
    let f = &mut kit.fine;
    for (k, &bearing) in piers.iter().enumerate() {
        let d = dir(bearing);
        let middle = [d.x * (ARCADE - 0.75), d.y * (ARCADE - 0.75)];
        f.extrude(
            &rect(middle, [0.5, 0.5], bearing),
            0.0,
            ARCHES,
            CONCRETE,
            CONCRETE,
        );
        if k % 2 == 1 {
            let d = d * (ARCADE - 0.4);
            f.dome(&globe([d.x, d.y], 6.0), GLOBE);
        }
    }
    let span = ARCADE * (4.0_f64).to_radians().sin() * 2.0 - 0.5;
    for w in piers.windows(2) {
        let face = Upright::new(o, [0.0, 0.0], ARCADE + 0.06, (w[0] + w[1]) / 2.0);
        face.arch(f, span / 2.0, ARCHES, 0.9, SHADE);
    }
}

/// The fountain on the plaza: three round basins run together, with jets.
fn fountain(kit: &mut Kit) {
    kit.body.extrude(&FOUNTAIN, 0.0, 0.5, RIM, WATER);
    let jets = [
        [-28.25, -51.68],
        [-33.9, -55.14],
        [-34.05, -45.54],
        [-31.0, -50.5],
        [-36.5, -51.0],
    ];
    kit.fine.columns(&jets, 0.3, 0.5, 3.5, SPRAY);
}

/// A white globe lamp standing on a parapet `top` m up.
fn globe(center: [f64; 2], top: f64) -> Dome {
    Dome {
        center,
        radius: 0.12,
        base: top,
        rise: 0.7,
    }
}

/// The point the kit measures from, in world meters, read off the first
/// solid built in `shapes`: `outline` from the ground up to `top`.
// shortcut: the kit keeps its point to itself and has no upright flat
// parts; once it has, build the circles and arches there and drop this.
fn point(shapes: &Shapes, outline: &[[f64; 2]], top: f64) -> DVec3 {
    let g = &shapes.geometry;
    let (mut low, mut high) = (DVec3::INFINITY, f64::NEG_INFINITY);
    for p in &g.positions {
        let p = g.corner + Vec3::from_array(*p).as_dvec3();
        low = low.min(p);
        high = high.max(p.y);
    }
    let least = |i: usize| outline.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min);
    DVec3::new(low.x - least(0), high - top, low.z - least(1))
}

/// A vertical plane `out` m from `center` toward `bearing` and facing that
/// way, for flat parts drawn on it in meters right (seen from in front) and
/// up from the ground.
struct Upright {
    origin: DVec3,
    middle: DVec3,
    right: DVec2,
    normal: Vec3,
}

impl Upright {
    fn new(origin: DVec3, center: [f64; 2], out: f64, bearing: f64) -> Self {
        let d = dir(bearing);
        let p = DVec2::from(center) + d * out;
        Self {
            origin,
            middle: origin + DVec3::new(p.x, 0.0, p.y),
            right: dir(bearing - 90.0),
            normal: Vec3::new(d.x as f32, 0.0, d.y as f32),
        }
    }

    /// A quad whose corners run counter-clockwise seen from in front.
    fn quad(&self, shapes: &mut Shapes, corners: [[f64; 2]; 4], finish: Finish) {
        let Finish::Paint(rgb, rough, metal) = finish else {
            unreachable!("upright parts are painted")
        };
        let color = tag(
            0,
            0,
            Surface::Paint {
                rgb,
                rough,
                metal,
                pattern: crate::world::facade::Pattern::Flat,
            },
        );
        let g = &mut shapes.geometry;
        let corners = corners.map(|[u, v]| {
            let p = self.middle + DVec3::new(self.right.x * u, v, self.right.y * u);
            let d = p - self.origin;
            let uv = Vec2::new(DVec2::new(d.x, d.z).length() as f32, d.y as f32);
            g.vertex(p, self.normal, uv, color)
        });
        g.quad(corners);
    }

    /// A tube 0.16 m across bent round `center` at `radius`, from one
    /// angle to the other counter-clockwise, in degrees from the right.
    fn bow(
        &self,
        shapes: &mut Shapes,
        [u, v]: [f64; 2],
        radius: f64,
        [from, to]: [f64; 2],
        finish: Finish,
    ) {
        let steps = ((to - from) / 22.5).ceil().max(2.0) as usize;
        let p = |k: usize, r: f64| {
            let a = (from + (to - from) * k as f64 / steps as f64).to_radians();
            [u + r * a.cos(), v + r * a.sin()]
        };
        let (inner, outer) = (radius - 0.08, radius + 0.08);
        for k in 0..steps {
            let corners = [p(k, inner), p(k, outer), p(k + 1, outer), p(k + 1, inner)];
            self.quad(shapes, corners, finish);
        }
    }

    /// The wall between two arches of `radius` centered `half` m to either
    /// side at height `middle`, from where they meet up to `top`.
    fn spandrel(
        &self,
        shapes: &mut Shapes,
        half: f64,
        [middle, top]: [f64; 2],
        radius: f64,
        finish: Finish,
    ) {
        let steps = 4;
        let lowest = (half / radius).min(1.0).acos();
        let highest = ((top - middle) / radius).clamp(-1.0, 1.0).asin();
        let side = |k: usize| {
            let a = lowest + (highest - lowest) * k as f64 / steps as f64;
            (radius * a.cos() - half, middle + radius * a.sin())
        };
        for k in 0..steps {
            let ((u0, v0), (u1, v1)) = (side(k), side(k + 1));
            self.quad(shapes, [[u1, v1], [u0, v0], [-u0, v0], [-u1, v1]], finish);
        }
    }

    /// A shallow arch `half` m to either side of the middle, standing on
    /// `foot` and rising `rise` m.
    fn arch(&self, shapes: &mut Shapes, half: f64, foot: f64, rise: f64, finish: Finish) {
        let radius = (half * half + rise * rise) / (2.0 * rise);
        let center = foot + rise - radius;
        let reach = (half / radius).asin();
        let steps = 6;
        let point = |k: usize| {
            let a = -reach + 2.0 * reach * k as f64 / steps as f64;
            [radius * a.sin(), center + radius * a.cos()]
        };
        for k in 0..steps {
            let ([u0, v0], [u1, v1]) = (point(k), point(k + 1));
            self.quad(shapes, [[u0, foot], [u1, foot], [u1, v1], [u0, v0]], finish);
        }
    }
}

// Outlines from OpenStreetMap, in meters from the middle of the hall.

/// Way 963262118, the hall at 16.4 m: its round drum, cut on the west by a
/// round bite the arcade fills, and on the east by the fly tower.
const HALL: [[f64; 2]; 44] = [
    [-2.6, -24.2],
    [0.0, -24.4],
    [2.7, -24.2],
    [5.3, -23.8],
    [7.9, -23.0],
    [10.4, -22.0],
    [12.8, -20.7],
    [15.0, -19.2],
    [17.0, -17.4],
    [18.8, -15.5],
    [21.3, -15.1],
    [15.0, 21.4],
    [12.3, 21.0],
    [10.0, 22.2],
    [7.5, 23.2],
    [4.9, 23.9],
    [2.2, 24.3],
    [-0.4, 24.4],
    [-3.1, 24.2],
    [-5.7, 23.7],
    [-8.3, 23.0],
    [-10.8, 21.9],
    [-13.1, 20.6],
    [-15.3, 19.0],
    [-17.2, 17.2],
    [-19.0, 15.2],
    [-20.6, 13.0],
    [-21.9, 10.6],
    [-22.9, 8.2],
    [-23.7, 5.6],
    [-21.9, 3.3],
    [-20.5, 0.8],
    [-19.6, -2.0],
    [-19.1, -4.8],
    [-19.0, -7.7],
    [-19.5, -10.6],
    [-20.4, -13.3],
    [-18.8, -15.5],
    [-17.0, -17.5],
    [-14.9, -19.2],
    [-12.7, -20.8],
    [-10.4, -22.0],
    [-7.9, -23.1],
    [-5.3, -23.8],
];
/// Way 963262123, the fly tower at 21.2 m: round at both ends, its east
/// face a long gentle curve.
const FLY_TOWER: [[f64; 2]; 40] = [
    [21.3, -15.1],
    [22.0, -19.1],
    [22.4, -20.1],
    [23.1, -21.0],
    [23.8, -21.7],
    [24.8, -22.3],
    [25.8, -22.6],
    [26.9, -22.8],
    [27.9, -22.7],
    [29.0, -22.3],
    [29.9, -21.8],
    [30.7, -21.0],
    [31.3, -20.1],
    [31.7, -19.1],
    [32.2, -16.6],
    [32.6, -14.0],
    [33.1, -8.7],
    [33.2, -6.1],
    [33.0, -0.8],
    [32.8, 1.8],
    [32.4, 4.4],
    [31.4, 9.6],
    [30.8, 12.1],
    [29.1, 17.1],
    [27.1, 22.0],
    [26.0, 24.4],
    [24.7, 26.7],
    [23.4, 28.9],
    [22.7, 29.8],
    [21.8, 30.5],
    [20.8, 30.9],
    [19.7, 31.1],
    [18.6, 31.1],
    [17.6, 30.9],
    [16.6, 30.4],
    [15.7, 29.7],
    [15.0, 28.8],
    [14.5, 27.9],
    [14.3, 26.8],
    [14.2, 25.7],
];
/// Way 963262124 less the lobby drum: the tower's wide foot at 12.3 m and
/// the strip between the drum and the hall.
const LOBBY_FOOT: [[f64; 2]; 30] = [
    [19.1, -32.0],
    [19.4, -30.2],
    [21.6, -30.2],
    [23.8, -29.7],
    [25.8, -28.7],
    [27.6, -27.3],
    [29.0, -25.6],
    [29.9, -23.5],
    [30.4, -21.3],
    [29.9, -21.8],
    [29.0, -22.3],
    [27.9, -22.7],
    [26.9, -22.8],
    [25.8, -22.6],
    [24.8, -22.3],
    [23.8, -21.7],
    [23.1, -21.0],
    [22.4, -20.1],
    [22.0, -19.1],
    [21.3, -15.1],
    [18.8, -15.5],
    [17.0, -17.4],
    [15.0, -19.2],
    [12.8, -20.7],
    [10.4, -22.0],
    [7.9, -23.0],
    [5.3, -23.8],
    [2.7, -24.2],
    [0.0, -24.4],
    [-2.6, -24.2],
];
/// Way 963262121, the round block on the south side at 12.1 m.
const SOUTH: [[f64; 2]; 58] = [
    [15.0, 21.4],
    [14.2, 25.7],
    [14.3, 26.8],
    [14.5, 27.9],
    [15.0, 28.8],
    [15.7, 29.7],
    [16.6, 30.4],
    [17.6, 30.9],
    [18.6, 31.1],
    [19.7, 31.1],
    [20.8, 30.9],
    [21.8, 30.5],
    [22.7, 29.8],
    [20.8, 31.9],
    [18.4, 34.2],
    [17.1, 35.0],
    [15.7, 35.7],
    [14.2, 36.1],
    [12.6, 36.3],
    [11.0, 36.2],
    [9.5, 35.9],
    [8.0, 35.3],
    [7.4, 36.6],
    [6.5, 37.8],
    [5.5, 38.9],
    [4.4, 39.8],
    [3.2, 40.6],
    [1.9, 41.3],
    [0.5, 41.8],
    [-1.0, 42.1],
    [-2.4, 42.2],
    [-3.9, 42.1],
    [-5.3, 41.8],
    [-6.7, 41.4],
    [-8.1, 40.8],
    [-9.3, 40.0],
    [-10.5, 39.1],
    [-11.5, 38.0],
    [-12.4, 36.8],
    [-13.1, 35.5],
    [-13.6, 34.2],
    [-14.0, 32.8],
    [-14.2, 31.3],
    [-14.2, 29.8],
    [-14.0, 28.4],
    [-13.5, 26.5],
    [-12.8, 24.9],
    [-11.9, 23.4],
    [-10.6, 22.0],
    [-8.3, 23.0],
    [-5.7, 23.7],
    [-3.1, 24.2],
    [-0.4, 24.4],
    [2.2, 24.3],
    [4.9, 23.9],
    [7.5, 23.2],
    [10.0, 22.2],
    [12.3, 21.0],
];
/// Way 963262125, a step between the south block and the arcade.
const STEP: [[f64; 2]; 12] = [
    [-10.6, 22.0],
    [-11.9, 23.4],
    [-12.8, 24.9],
    [-13.4, 24.5],
    [-13.8, 24.0],
    [-14.1, 23.4],
    [-14.4, 22.7],
    [-14.4, 22.0],
    [-14.4, 21.3],
    [-14.2, 20.6],
    [-13.8, 20.0],
    [-13.1, 20.6],
];
/// Way 963262120, the low wing round the tower's east side, simplified to
/// a quarter meter.
const EAST_WING: [[f64; 2]; 43] = [
    [30.4, -21.3],
    [29.9, -23.5],
    [29.0, -25.6],
    [27.6, -27.3],
    [25.8, -28.7],
    [23.8, -29.7],
    [21.6, -30.2],
    [19.4, -30.2],
    [18.5, -33.9],
    [21.3, -33.9],
    [24.3, -32.8],
    [27.3, -31.2],
    [31.4, -28.2],
    [33.9, -25.8],
    [37.0, -21.7],
    [39.4, -17.7],
    [42.0, -11.3],
    [43.5, -4.7],
    [43.8, 2.1],
    [43.3, 7.2],
    [41.1, 15.3],
    [38.2, 21.4],
    [35.4, 25.6],
    [32.0, 29.4],
    [26.9, 33.7],
    [21.9, 36.8],
    [15.5, 39.3],
    [11.7, 39.6],
    [8.0, 38.9],
    [6.2, 38.2],
    [8.0, 35.3],
    [11.0, 36.2],
    [14.2, 36.1],
    [17.1, 35.0],
    [20.8, 31.9],
    [23.4, 28.9],
    [24.7, 26.7],
    [29.1, 17.1],
    [32.0, 7.0],
    [33.1, -3.4],
    [33.1, -8.7],
    [32.2, -16.6],
    [31.7, -19.1],
];
/// Way 963262122, the arcade round the hall's west side. Its outer face,
/// points 33 to 55, is a circle of 30.7 m round the hall's middle.
const WEST_WING: [[f64; 2]; 59] = [
    [-2.6, -24.2],
    [-5.3, -23.8],
    [-7.9, -23.1],
    [-10.4, -22.0],
    [-12.7, -20.8],
    [-14.9, -19.2],
    [-17.0, -17.5],
    [-18.8, -15.5],
    [-20.4, -13.3],
    [-19.5, -10.6],
    [-19.0, -7.7],
    [-19.1, -4.8],
    [-19.6, -2.0],
    [-20.5, 0.8],
    [-21.9, 3.3],
    [-23.7, 5.6],
    [-22.9, 8.2],
    [-21.9, 10.6],
    [-20.6, 13.0],
    [-19.0, 15.2],
    [-17.2, 17.2],
    [-15.3, 19.0],
    [-13.8, 20.0],
    [-14.2, 20.6],
    [-14.4, 21.3],
    [-14.4, 22.0],
    [-14.4, 22.7],
    [-14.1, 23.4],
    [-13.8, 24.0],
    [-13.4, 24.5],
    [-12.8, 24.9],
    [-13.5, 26.5],
    [-13.8, 27.5],
    [-16.8, 25.8],
    [-19.5, 23.8],
    [-22.0, 21.5],
    [-24.3, 18.9],
    [-26.2, 16.1],
    [-27.8, 13.1],
    [-29.1, 9.9],
    [-30.0, 6.6],
    [-30.6, 3.3],
    [-30.7, -0.1],
    [-30.5, -3.5],
    [-30.0, -6.9],
    [-29.0, -10.2],
    [-27.7, -13.3],
    [-26.0, -16.3],
    [-24.1, -19.1],
    [-21.8, -21.6],
    [-19.2, -23.9],
    [-16.5, -25.9],
    [-13.5, -27.5],
    [-10.4, -28.8],
    [-7.1, -29.8],
    [-3.7, -30.4],
    [-3.8, -29.6],
    [-3.7, -27.8],
    [-3.3, -26.0],
];
/// Way 1432656349, the fountain: three circles run together.
const FOUNTAIN: [[f64; 2]; 31] = [
    [-26.1, -47.2],
    [-24.8, -48.1],
    [-23.8, -49.3],
    [-23.3, -50.8],
    [-23.3, -52.4],
    [-23.8, -53.9],
    [-24.7, -55.2],
    [-26.0, -56.2],
    [-27.5, -56.6],
    [-28.4, -58.7],
    [-30.0, -60.4],
    [-32.0, -61.4],
    [-34.2, -61.7],
    [-36.4, -61.2],
    [-38.3, -59.9],
    [-39.7, -58.1],
    [-40.4, -56.0],
    [-40.3, -53.7],
    [-39.4, -51.6],
    [-41.0, -49.7],
    [-42.0, -47.3],
    [-42.1, -44.7],
    [-41.4, -42.1],
    [-40.0, -40.0],
    [-37.9, -38.4],
    [-35.4, -37.6],
    [-32.8, -37.5],
    [-30.3, -38.3],
    [-28.2, -39.9],
    [-26.7, -42.0],
    [-26.0, -44.5],
];
