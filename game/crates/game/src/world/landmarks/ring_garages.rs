//! The two long garages between the ring-shaped office and Interstate 280 in
//! Cupertino (2016): four decks behind a frame of white precast with rounded
//! ends, 474 m and 412 m long, under one flat roof of solar panels each, with
//! two straight ramps up between them.
//!
//! Sources: the outlines are OpenStreetMap's (ways 518029225 and 518029226,
//! © OpenStreetMap contributors, ODbL) and the USGS 3DEP lidar's of 2020
//! (public domain), which gives the decks, the roofs, the ramps and the
//! bridges. The frame is by eye from the precast builder's photographs, for
//! shape and color only.

use super::kit::{arc, rect, Finish, Kit};
use super::office_walls::{paint, Frame, SHADE};
use super::{Landmark, Replace};

pub const SOUTH: Landmark = Landmark {
    name: "Ring Garages",
    // Between the two, where the ground is level.
    at: (37.329_65, -122.009_85),
    replaces: &[Replace::Containing(37.329_41, -122.009_957)],
    bounds: [[-224.0, -3.0, -124.0], [180.0, 17.0, 188.0]],
    build: south,
};

pub const NORTH: Landmark = Landmark {
    name: "Ring Garages, north",
    replaces: &[Replace::Containing(37.330_013, -122.009_801)],
    bounds: [[-174.0, -3.0, -192.0], [178.0, 17.0, 88.0]],
    build: north,
    ..SOUTH
};

const PRECAST: Finish = paint(0xDAD8D2);
const DECK: Finish = paint(0xC9C7C1);
const SOLAR: Finish = Finish::Paint(0x141D31, 0.35, 0.0);
const STEEL: Finish = Finish::Paint(0x8D9296, 0.5, 0.2);
/// The roof's grid of beams, seen from below.
const UNDERSIDE: Finish = paint(0x4E5358);

/// `u` runs south-east along the garages and the freeway, `v` toward the
/// freeway.
const SITE: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 126.05,
};
/// Half a garage's width: its ends are half circles.
const HALF: f64 = 27.4;
/// The frame's beams, each the rail of a deck; between them the decks are
/// open.
const BEAMS: [[f64; 2]; 4] = [[-1.0, 0.7], [3.2, 4.7], [7.0, 8.5], [10.7, 12.4]];
const ROOF: f64 = 14.9;
/// How far apart its piers stand, about.
const BAY: f64 = 10.4;
/// Pieces of a round end.
const TURN: usize = 8;

struct Garage {
    /// Its middle line, and where its round ends are struck from.
    v: f64,
    u: [f64; 2],
    /// Where its solar roof runs; the rest of the top deck is open.
    roof: [f64; 2],
    /// The openings in the roof over its stairs.
    wells: [f64; 3],
}

fn south(kit: &mut Kit) {
    garage(
        kit,
        &Garage {
            v: 38.5,
            u: [-209.0, 210.2],
            roof: [-214.0, 203.5],
            wells: [-120.0, 8.0, 120.0],
        },
    );
    // The west end of its roof is a frame of louvers over a round ramp.
    let well = SITE.block([-206.0, -184.0], [18.0, 59.0]);
    kit.body.extrude(&well, ROOF, ROOF + 0.5, STEEL, STEEL);
    between(kit);
}

fn north(kit: &mut Kit) {
    garage(
        kit,
        &Garage {
            v: -45.7,
            u: [-209.0, 148.3],
            roof: [-214.0, 140.5],
            wells: [-130.0, -36.0, 62.0],
        },
    );
}

/// Four decks behind beams and piers, and a solar roof that runs out over
/// them on raking struts.
fn garage(kit: &mut Kit, g: &Garage) {
    let plan = |out: f64| -> Vec<[f64; 2]> {
        let end = |u: f64, from: f64| {
            let turn = [from, from + 180.0];
            arc(SITE.at(u, g.v), HALF + out, turn, TURN)
        };
        let mut plan = end(g.u[1], SITE.bearing - 90.0);
        plan.extend(end(g.u[0], SITE.bearing + 90.0));
        plan
    };
    let outside = plan(0.0);
    kit.solid(&outside);
    let b = &mut kit.body;
    b.extrude(&plan(-3.2), 0.0, 11.0, SHADE, DECK);
    for [y0, y1] in BEAMS {
        b.extrude(&outside, y0.max(0.0), y1, PRECAST, DECK);
    }
    // A pier 2.8 m wide at every bay of the sides and round the ends.
    let mut pier = |u: f64, v: f64, facing: f64| {
        let foot = rect(SITE.at(u, v), [0.9, 2.8], facing);
        b.extrude(&foot, 0.0, 12.3, PRECAST, PRECAST);
    };
    let bays = ((g.u[1] - g.u[0]) / BAY).round();
    let step = (g.u[1] - g.u[0]) / bays;
    let reach = HALF - 0.4;
    for side in [-1.0, 1.0] {
        for k in 0..=bays as u32 {
            let u = g.u[0] + step * f64::from(k);
            pier(u, g.v + side * reach, SITE.bearing + 90.0 * side);
        }
    }
    for (u, way) in [(g.u[0], -1.0), (g.u[1], 1.0)] {
        for k in 1..TURN {
            let a = 180.0 * k as f64 / TURN as f64;
            let (sin, cos) = a.to_radians().sin_cos();
            // Just inside the curve's corners, which stand on the circle.
            let (du, dv) = (way * (reach - 0.05) * sin, -(reach - 0.05) * cos);
            pier(
                u + du,
                g.v + dv,
                SITE.bearing + way * (a - 90.0) + (1.0 - way) * 90.0,
            );
        }
    }

    // The roof, its seams and the pale housings of its openings.
    let wide = [g.v - 31.2, g.v + 31.2];
    b.extrude(
        &SITE.block(g.roof, wide),
        ROOF,
        ROOF + 0.28,
        UNDERSIDE,
        SOLAR,
    );
    for (k, u) in g.wells.into_iter().enumerate() {
        let v = g.v + if k % 2 == 0 { -8.0 } else { 9.0 };
        let well = SITE.block([u - 5.0, u + 5.0], [v - 2.5, v + 2.5]);
        b.extrude(&well, ROOF, ROOF + 0.9, PRECAST, STEEL);
    }
    // Raking struts from every pier's head to the roof's edge.
    for side in [-1.0, 1.0] {
        for k in 0..=bays as u32 {
            let u = g.u[0] + step * f64::from(k);
            if u < g.roof[0] || u > g.roof[1] - 2.0 {
                continue;
            }
            for du in [-1.9, 1.9] {
                let [x0, z0] = SITE.at(u, g.v + side * reach);
                let [x1, z1] = SITE.at(u + du, g.v + side * (HALF + 1.4));
                kit.fine
                    .bar([x0, 12.2, z0], [x1, ROOF + 0.1, z1], 0.24, STEEL);
            }
        }
    }
    // The light poles on the open deck at the round end.
    for (du, dv) in [(3.0, -14.0), (3.0, 14.0), (14.0, -8.0), (14.0, 8.0)] {
        let [x, z] = SITE.at(g.u[1] + du, g.v + dv);
        kit.fine.bar([x, 12.3, z], [x, 16.6, z], 0.16, STEEL);
    }
}

/// The two ramps that climb toward each other between the garages, and the
/// bridges across.
fn between(kit: &mut Kit) {
    const V: [f64; 2] = [-8.0, 1.0];
    let along = SITE.bearing;
    for (u, up) in [([-162.0, -46.0], along), ([-14.0, 116.0], along + 180.0)] {
        let ramp = SITE.block(u, V);
        kit.solid(&ramp);
        let b = &mut kit.body;
        b.sloped(&ramp, 0.0, [0.4, 11.0], up, SHADE, DECK);
        for v in V {
            let rail = SITE.block(u, [v - 0.2, v + 0.2]);
            b.slab(&rail, [1.4, 12.0], up, 1.9, PRECAST);
        }
    }
    for (u, y) in [
        (-180.0, 7.6),
        (-144.0, 7.6),
        (-96.0, 7.6),
        (-50.0, 11.2),
        (-10.0, 11.2),
        (48.0, 7.6),
        (84.0, 7.6),
        (132.0, 7.6),
    ] {
        let bridge = SITE.block([u - 2.6, u + 2.6], [-18.4, 11.2]);
        kit.body.extrude(&bridge, y - 0.8, y + 0.9, PRECAST, DECK);
    }
}
