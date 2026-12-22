//! The San Jose McEnery Convention Center on West San Carlos Street: the
//! entrance of 1989 behind a free-standing wall of white tile with a flight
//! of red, black and blue shapes across it, and the halls behind under a
//! long stepped barrel vault. The wing of 2013 and the two hotels on the
//! same block are in files of their own.
//!
//! Sources: outlines are OpenStreetMap's (ways 24168622, 962729217 to
//! 962729225, 962751732 and 963113729 to 963113731; © OpenStreetMap
//! contributors, ODbL), to half a meter. Heights and the sections of the
//! roofs are measured from the USGS lidar survey of Santa Clara County of
//! 2020, public domain. The openings of the tiled wall and the colors are
//! by eye from photographs on Wikimedia Commons (category "San Jose
//! Convention Center"), for shape and color only. The shapes on the tile
//! are a loose impression of Lin Utzon's mural, not a copy.

use super::kit::{arch_curve, band, bearing, dir, Finish, Kit, Room, Shapes};
use super::trim::{bands, curtain};
use super::{Landmark, Replace};
use bevy::math::DVec2;

/// The map has the center, its wing and both hotels as one building.
pub(super) const BLOCK: &[Replace] = &[Replace::Named("San Jose McEnery Convention Center")];

pub const CONVENTION_CENTER: Landmark = Landmark {
    name: "San Jose McEnery Convention Center",
    // The middle of the tiled wall, on the plaza before the doors.
    at: (37.329927, -121.888903),
    replaces: BLOCK,
    bounds: [[-153.0, -2.0, -45.0], [177.0, 27.5, 249.0]],
    build: center,
};

/// The glazed tile of the great wall, in its fine square grid.
const TILE: Finish = Finish::Panels {
    rgb: 0xE9EAE6,
    size: [0.4, 0.4],
    joint: 0.02,
    tone: 0.12,
};
/// The mural's red, black and blue tile.
const RED: Finish = Finish::Paint(0xBA3416, 0.4, 0.0);
const BLACK: Finish = Finish::Paint(0x1C1F2B, 0.4, 0.0);
const BLUE: Finish = Finish::Paint(0xA9BCD6, 0.4, 0.0);
/// The entrance's raw concrete.
pub(super) const CONCRETE: Finish = Finish::Paint(0xA09A8D, 0.95, 0.0);
/// White panels and painted steel.
pub(super) const WHITE: Finish = Finish::Paint(0xEDEEEC, 0.5, 0.0);
/// The halls' plain grey walls, in wide panels.
const PRECAST: Finish = Finish::Panels {
    rgb: 0xA8A4A0,
    size: [6.0, 4.75],
    joint: 0.05,
    tone: 0.1,
};
/// The dark blue frames of the windows on Market Street.
const NAVY: Finish = Finish::Paint(0x24405E, 0.5, 0.2);
/// The vaults' metal and the flat roofs, both pale in the sun.
const VAULT: Finish = Finish::Paint(0xC9CAC6, 0.6, 0.1);
pub(super) const FLAT: Finish = Finish::Paint(0xDAD8D3, 0.9, 0.0);
/// The lobbies' blue-green glass.
pub(super) const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x1D3238,
    floor: 5.0,
    ground: 4.4,
};
pub(super) const FRAME: Finish = Finish::Paint(0x23292B, 0.5, 0.5);
const LETTERS: Finish = Finish::Paint(0x24262A, 0.6, 0.2);
/// The bearing of San Carlos Street and of everything square to it, and
/// the bearing that looks from the center onto the street.
pub(super) const SITE: Axes = Axes(59.1);
pub(super) const STREET: f64 = SITE.0 - 90.0;

/// Plans measured along a bearing and, to the right of it, across.
#[derive(Clone, Copy)]
pub(super) struct Axes(pub f64);

impl Axes {
    pub fn at(self, u: f64, v: f64) -> [f64; 2] {
        (dir(self.0) * u + dir(self.0 + 90.0) * v).to_array()
    }

    pub fn up(self, u: f64, y: f64, v: f64) -> [f64; 3] {
        let [x, z] = self.at(u, v);
        [x, y, z]
    }

    pub fn plan(self, corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
        corners.iter().map(|&[u, v]| self.at(u, v)).collect()
    }

    pub fn block(self, [u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
        self.plan(&[[u0, v0], [u1, v0], [u1, v1], [u0, v1]])
    }

    /// A solid of one `section`, `[v, y]`, all the way between two points
    /// `u` along: a vault, a tent.
    pub fn vault(self, s: &mut Shapes, section: &[[f64; 2]], [u0, u1]: [f64; 2], finish: Finish) {
        let middle = self.up((u0 + u1) / 2.0, 0.0, 0.0);
        s.upright(section, middle, self.0 + 180.0, u1 - u0, finish);
    }

    /// Panes `[w, h]` m lying on the wall at `v` that looks toward `side`
    /// (1 for the right of the axis, -1 for the left): one at every middle
    /// `us` along it and foot `feet` up it.
    pub fn panes(
        self,
        s: &mut Shapes,
        [v, side]: [f64; 2],
        us: &[f64],
        feet: &[f64],
        [w, h]: [f64; 2],
        finish: Finish,
    ) {
        let pane = [[-w / 2.0, 0.0], [w / 2.0, 0.0], [w / 2.0, h], [-w / 2.0, h]];
        for &u in us {
            for &y in feet {
                let at = self.up(u, y, v + 0.03 * side);
                s.pane(&pane, at, self.0 + 90.0 * side, finish);
            }
        }
    }
}

/// `count` heights `step` m apart from `from` up.
pub(super) fn feet(from: f64, step: f64, count: u32) -> Vec<f64> {
    (0..count).map(|k| from + step * f64::from(k)).collect()
}

fn center(kit: &mut Kit) {
    halls(kit);
    market_front(kit);
    entrance(kit);
    tiled_wall(kit);
    mural(&mut kit.signature);
    ring_canopy(kit);
}

/// The halls: a low block to the edges of the site, the concourse's three
/// ridges, whose upright sides look at the street, and over the exhibit
/// halls a barrel vault in three steps, highest at the Almaden end.
fn halls(kit: &mut Kit) {
    let site = SITE.plan(&FOOTPRINT);
    kit.solid(&site);
    let b = &mut kit.body;
    b.extrude(&site, 0.0, 3.6, PRECAST, FLAT);
    for (outline, top) in [
        (SITE.block([-155.9, 73.0], [30.0, 60.0]), 9.1),
        (SITE.block([-183.5, -155.0], [38.0, 132.4]), 12.0),
        (SITE.plan(&SOUTH_ROOFS), 9.5),
    ] {
        b.extrude(&outline, 3.0, top, PRECAST, FLAT);
    }
    bands(b, &SITE.plan(&SOUTH_ROOFS), [9.4, 9.9], 0.5, -0.2, CONCRETE);
    SITE.vault(b, &CONCOURSE, [-187.7, 96.1], VAULT);
    for (v, ends) in [(38.8, [-100.0, 72.0]), (49.8, [-37.0, 72.0])] {
        let ridge = RIDGE.map(|[across, y]| [v + across, y]);
        SITE.vault(b, &ridge, ends, VAULT);
    }
    for (ends, [v0, v1], crown) in [
        ([-37.0, 63.8], [58.6, 132.5], 24.1),
        ([-101.4, -37.0], [47.4, 132.5], 25.5),
        ([-156.0, -101.4], [37.6, 132.5], 26.9),
    ] {
        const EAVE: f64 = 13.9;
        let mut section = vec![[v0, 8.0]];
        let curve = arch_curve(v1 - v0, [EAVE, crown - EAVE], 18);
        section.extend(curve.iter().map(|&[v, y]| [(v0 + v1) / 2.0 + v, y]));
        section.push([v1, 8.0]);
        SITE.vault(b, &section, ends, VAULT);
    }
}

/// The side on Market Street: a long glazed ground floor under an upper
/// wall that stands back with large windows, and past a low glass front a
/// porch on white columns with a balcony.
fn market_front(kit: &mut Kit) {
    /// The sidewalk there, below the plaza.
    const WALK: f64 = -0.7;
    let f = &mut kit.fine;
    // Runs of windows along the walls, in meters from their north ends.
    for (wall, runs, heights) in [
        (
            [[102.5, 58.5], [113.7, 107.5]],
            [[3.0, 14.0], [19.0, 30.0], [35.0, 46.0]],
            [0.4, 3.1],
        ),
        (
            [[98.0, 58.5], [109.3, 108.5]],
            [[4.0, 12.0], [20.0, 28.0], [36.0, 44.0]],
            [5.2, 8.4],
        ),
        (
            [[109.3, 108.5], [117.1, 141.0]],
            [[3.0, 10.0], [13.0, 20.0], [23.0, 30.0]],
            [0.4, 3.1],
        ),
    ] {
        let [a, b] = wall.map(|[u, v]| DVec2::from(SITE.at(u, v)));
        let along = (b - a).normalize();
        for run in runs {
            glazed(f, run.map(|m| (a + along * m).to_array()), heights);
        }
    }
    // The low part beside the porch, and the glass that looks out over it.
    glazed(f, [SITE.at(73.0, 36.0), SITE.at(73.0, 58.0)], [3.7, 8.7]);
    glazed(f, [SITE.at(91.6, 36.6), SITE.at(91.6, 58.0)], [WALK, 3.1]);
    for v in [41.0, 47.3, 53.6] {
        f.doors(SITE.up(91.7, WALK, v), SITE.0, [1.9, 2.4], [NAVY, LOBBY]);
    }
    // The porch: two floors of glass under the end of the concourse's vault.
    for heights in [[WALK, 3.1], [3.9, 7.9]] {
        glazed(f, [SITE.at(96.1, 22.2), SITE.at(96.1, 34.8)], heights);
    }
    f.doors(SITE.up(96.2, WALK, 28.5), SITE.0, [1.9, 2.4], [NAVY, LOBBY]);
    let porch = SITE.block([96.0, 98.4], [21.9, 35.0]);
    for [from, to] in [[3.2, 3.8], [7.9, 8.7]] {
        f.extrude(&porch, from, to, WHITE, WHITE);
    }
    let columns: Vec<_> = [22.3, 28.4, 34.6].map(|v| SITE.at(98.0, v)).into();
    f.columns(&columns, 0.6, 0.0, 7.9, WHITE);
    let rail = [SITE.at(98.3, 35.0), SITE.at(98.3, 21.9)];
    curtain(f, rail, SITE.0, [3.8, 4.9, 4.9], [0.3, 1.1, 0.05], WHITE);
    kit.posts(&columns, 0.3);
}

/// A window in a dark blue frame lying on a wall between two points, the
/// second to the left as seen from in front.
pub(super) fn glazed(f: &mut Shapes, [a, b]: [[f64; 2]; 2], [from, to]: [f64; 2]) {
    let facing = bearing(a, b) - 90.0;
    let out = dir(facing) * 0.02;
    let [a, b] = [a, b].map(|p| DVec2::from(p) + out);
    let (middle, half) = ((a + b) / 2.0, a.distance(b) / 2.0);
    let pane = [[-half, from], [half, from], [half, to], [-half, to]];
    f.pane(&pane, [middle.x, 0.0, middle.y], facing, LOBBY);
    let ends = [b.to_array(), a.to_array()];
    curtain(f, ends, facing, [from, to, to], [1.8, 1.5, 0.1], NAVY);
}

/// The entrance behind the tiled wall: two storeys of glass in a concrete
/// frame with the name between them, walls splaying out to the ends of the
/// tiled one, and the lobby's half vault rising behind to its highest edge.
fn entrance(kit: &mut Kit) {
    let hall = SITE.block([-18.0, 17.9], [5.2, 23.0]);
    let front = SITE.block([-9.5, 9.6], [2.6, 5.4]);
    kit.solid(&hall);
    kit.solid(&front);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, 9.9, CONCRETE, FLAT);
    b.extrude(&front, 0.0, 10.9, CONCRETE, FLAT);
    SITE.vault(b, &LOBBY_VAULT, [-18.0, 17.9], VAULT);
    for side in [-1.0, 1.0] {
        let splay = band(&[SITE.at(17.9 * side, 0.9), SITE.at(9.4 * side, 3.6)], 0.45);
        let toward = if side > 0.0 { SITE.0 } else { SITE.0 + 180.0 };
        kit.body
            .sloped(&splay, 0.0, [12.4, 14.3], toward, CONCRETE, CONCRETE);
        kit.solid(&splay);
    }

    let f = &mut kit.fine;
    // Two bays, given from the hotel's side to the wing's.
    for [u0, u1] in [[1.6, 8.9], [-6.8, 0.6]] {
        for [from, to] in [[0.0, 3.2], [4.4, 9.4]] {
            f.extrude(&SITE.block([u0, u1], [2.52, 2.6]), from, to, LOBBY, FRAME);
        }
        let ends = [SITE.at(u1, 2.52), SITE.at(u0, 2.52)];
        curtain(f, ends, STREET, [4.4, 9.4, 9.4], [1.2, 2.5, 0.09], FRAME);
        for k in 0..3 {
            let u = u0 + (u1 - u0) * (f64::from(k) + 0.5) / 3.0;
            f.doors(SITE.up(u, 0.0, 2.46), STREET, [1.8, 2.4], [FRAME, LOBBY]);
        }
    }
    f.letters(
        SITE.up(1.3, 3.5, 2.57),
        STREET,
        "SAN JOSE MCENERY CONVENTION CENTER",
        0.55,
        LETTERS,
    );
}

/// The free-standing wall of white tile: four piers, a wide opening before
/// the doors and a tall one at each side, under one deep lintel.
fn tiled_wall(kit: &mut Kit) {
    // Given from left to right as seen from the street.
    let part = |[x0, x1]: [f64; 2]| SITE.block([-x1, -x0], WALL);
    for pier in PIERS {
        let pier = part(pier);
        kit.body.extrude(&pier, 0.0, TOP, TILE, CONCRETE);
        kit.solid(&pier);
    }
    for (k, sill) in [14.1, 10.3, 14.1].into_iter().enumerate() {
        let lintel = part([PIERS[k][1], PIERS[k + 1][0]]);
        kit.body.extrude(&lintel, sill, TOP, TILE, CONCRETE);
    }
}

/// The tiled wall's front and back, the piers across it, and its top.
const WALL: [f64; 2] = [-0.3, 0.7];
const PIERS: [[f64; 2]; 4] = [[-20.6, -18.1], [-11.4, -8.9], [8.7, 11.1], [17.9, 20.6]];
const TOP: f64 = 17.85;

/// The shapes across the tile, a made-up arrangement in the manner of the
/// real one: rows of small black triangles, torn red and blue strips
/// sweeping out over the doors, and red bands round the piers. The center
/// is known by it, so it shows from afar.
fn mural(s: &mut Shapes) {
    let layer = |proud: f64| SITE.up(0.0, 0.0, WALL[0] - proud);
    let mut triangle = |x: f64, y: f64| {
        let corners = [[x, y], [x + 0.95, y], [x - 0.35, y - 1.05]];
        s.pane(&corners, layer(0.02), STREET, BLACK);
    };
    for [x0, x1] in PIERS {
        for y in feet(1.9, 1.05, 15) {
            triangle((x0 + x1) / 2.0 - 0.3, y);
        }
    }
    for y in feet(11.6, 1.05, 6) {
        for k in 0..12 {
            triangle(-6.0 + 1.05 * f64::from(k), y);
        }
    }
    // Each strip's ends, `[x, y]` on the wall, and its width.
    for (from, to, width, finish) in [
        ([-0.2, 11.4], [-1.9, 17.2], 0.8, BLUE),
        ([0.4, 13.6], [4.4, 17.4], 0.9, BLUE),
        ([-8.6, 11.6], [-3.0, 11.4], 0.8, BLUE),
        ([13.6, 14.7], [19.6, 15.9], 0.9, BLUE),
        ([-19.6, 14.9], [-12.4, 14.7], 0.9, BLUE),
        ([-1.2, 13.4], [-8.4, 17.0], 2.1, RED),
        ([-1.0, 11.5], [-7.4, 13.4], 1.4, RED),
        ([0.8, 12.6], [8.6, 14.8], 2.1, RED),
        ([1.6, 11.1], [6.4, 11.9], 1.2, RED),
        ([10.4, 15.6], [18.8, 17.2], 1.7, RED),
        ([-18.8, 17.0], [-11.4, 15.8], 1.7, RED),
    ] {
        let proud = if width < 1.0 { 0.04 } else { 0.06 };
        shard(s, layer(proud), [from, to], width, finish);
    }
    // Round the outer piers two bands, round the inner ones one.
    for (pier, foot) in [(0, 8.4), (0, 3.4), (1, 5.9), (2, 5.9), (3, 8.4), (3, 3.4)] {
        let [x0, x1] = PIERS[pier];
        for (from, height, finish) in [(foot, 1.7, RED), (foot - 0.9, 0.5, BLUE)] {
            let to = from + 0.8;
            let band = [[x0, from], [x1, to], [x1, to + height], [x0, from + height]];
            s.pane(&band, layer(0.06), STREET, finish);
        }
    }
}

/// A torn strip from one end to the other, `[x, y]` on the wall, about
/// `width` m across its middle and running out to a point at each end.
fn shard(s: &mut Shapes, at: [f64; 3], [a, b]: [[f64; 2]; 2], width: f64, finish: Finish) {
    /// How far the edges stand from the line between the ends, in widths.
    const EDGES: [[f64; 2]; 5] = [
        [0.40, -0.28],
        [0.33, -0.55],
        [0.56, -0.42],
        [0.37, -0.52],
        [0.26, -0.22],
    ];
    let (a, b) = (DVec2::from(a), DVec2::from(b));
    let across = (b - a).normalize().perp() * width;
    let steps = (EDGES.len() + 1) as f64;
    let edge = |k: usize, side: usize| {
        let along = a.lerp(b, (k + 1) as f64 / steps);
        (along + across * EDGES[k][side]).to_array()
    };
    let last = EDGES.len() - 1;
    let mut piece = |outline: &[[f64; 2]]| s.pane(outline, at, STREET, finish);
    piece(&[a.to_array(), edge(0, 1), edge(0, 0)]);
    for k in 0..last {
        piece(&[edge(k, 1), edge(k + 1, 1), edge(k + 1, 0), edge(k, 0)]);
    }
    piece(&[edge(last, 1), b.to_array(), edge(last, 0)]);
}

/// The white steel canopy on the plaza: a wide ring and a small one held up
/// on branching legs, with yellow panels between them.
fn ring_canopy(kit: &mut Kit) {
    const MIDDLE: [f64; 2] = [3.2, -21.5];
    const YELLOW: Finish = Finish::Paint(0xD9DC5A, 0.4, 0.0);
    let middle = SITE.at(MIDDLE[0], MIDDLE[1]);
    let around = |radius: f64, bearing: f64, y: f64| {
        let p = DVec2::from(middle) + dir(bearing) * radius;
        [p.x, y, p.y]
    };
    let f = &mut kit.fine;
    f.ring(middle, [6.3, 6.5], 4.2, 4.4, WHITE);
    f.ring(middle, [3.0, 3.15], 3.6, 3.75, WHITE);
    let mut legs = Vec::new();
    for k in 0..4 {
        let bearing = SITE.0 + 45.0 + 90.0 * f64::from(k);
        let foot = around(2.2, bearing, -0.9);
        legs.push([foot[0], foot[2]]);
        for (radius, turn, y) in [(6.4, -24.0, 4.3), (6.4, 24.0, 4.3), (3.1, 0.0, 3.7)] {
            f.bar(foot, around(radius, bearing + turn, y), 0.11, WHITE);
        }
        for turn in [-18.0, 6.0, 30.0] {
            let [inner, outer] =
                [(3.1, 3.7), (6.0, 4.25)].map(|(r, y)| around(r, bearing + turn, y));
            f.bar(inner, outer, 0.2, YELLOW);
        }
    }
    kit.posts(&legs, 0.3);
}

// The center's outlines, as `[u, v]` along San Carlos Street and away from
// it, from the middle of the tiled wall.

/// Way 24168622 without the entrance and the wing.
const FOOTPRINT: [[f64; 2]; 26] = [
    [-187.7, 21.9],
    [96.1, 21.9],
    [96.1, 28.2],
    [98.4, 28.2],
    [98.4, 35.8],
    [91.6, 35.8],
    [91.6, 58.5],
    [102.5, 58.5],
    [113.7, 107.5],
    [109.3, 108.5],
    [117.1, 141.0],
    [-19.4, 169.6],
    [-19.4, 155.4],
    [-28.3, 155.4],
    [-28.3, 144.8],
    [-110.0, 144.8],
    [-110.0, 173.5],
    [-188.2, 173.5],
    [-188.2, 136.7],
    [-191.0, 136.7],
    [-191.0, 39.3],
    [-183.4, 39.3],
    [-183.4, 35.0],
    [-190.6, 35.0],
    [-190.6, 27.8],
    [-187.7, 27.8],
];

/// The flat roofs round the vault on the south and Market Street sides
/// (way 962751732).
const SOUTH_ROOFS: [[f64; 2]; 13] = [
    [62.0, 59.8],
    [98.0, 58.5],
    [109.3, 108.5],
    [117.1, 141.0],
    [-19.4, 169.6],
    [-19.4, 155.4],
    [-28.3, 155.4],
    [-28.3, 144.8],
    [-110.0, 144.8],
    [-110.0, 173.2],
    [-183.5, 173.2],
    [-183.5, 130.0],
    [62.0, 130.0],
];

/// The section of the concourse's first ridge, `[v, y]`: a curve up from
/// the street, a row of windows, and a curve down behind.
const CONCOURSE: [[f64; 2]; 13] = [
    [21.9, 3.0],
    [21.9, 8.1],
    [22.7, 9.7],
    [24.5, 11.8],
    [26.5, 12.9],
    [28.1, 13.1],
    [28.1, 15.6],
    [29.8, 15.3],
    [31.5, 14.8],
    [33.0, 14.1],
    [34.3, 13.0],
    [35.0, 11.0],
    [35.0, 3.0],
];

/// The section of the ridges behind it, from their upright side.
const RIDGE: [[f64; 2]; 8] = [
    [0.0, 8.0],
    [0.0, 15.6],
    [1.7, 15.3],
    [3.4, 14.8],
    [4.9, 14.1],
    [6.4, 13.0],
    [7.6, 11.2],
    [7.6, 8.0],
];

/// The section of the lobby's half vault.
const LOBBY_VAULT: [[f64; 2]; 10] = [
    [17.7, 8.0],
    [17.7, 10.6],
    [18.6, 13.2],
    [19.8, 15.6],
    [21.6, 17.6],
    [23.8, 18.9],
    [26.0, 19.6],
    [28.6, 19.9],
    [29.8, 19.8],
    [29.8, 8.0],
];
