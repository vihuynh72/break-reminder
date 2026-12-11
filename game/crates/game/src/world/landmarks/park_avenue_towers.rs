//! The office towers on Park Avenue between Almaden Boulevard and the
//! Guadalupe River (1996 to 2003): three slabs of 16 to 18 floors in pale
//! precast with punched windows and green glass corner bays, standing on a
//! shared podium and joined by glass links. The west tower is the tallest,
//! the east tower's south face bows out, and the Almaden tower carries four
//! round lights on the glass prow it turns to San Fernando Street. Across
//! that street stands the newer north tower (2022), blue glass behind
//! vertical fins over a garage podium, whose footbridge lands on the
//! podium here at its seventh level.
//!
//! Sources: the ground floor follows the map's outline of the campus, and
//! the podium's parts and heights are OpenStreetMap's (ways 315707781,
//! 316660673, 963262097, 963262098, 963262100 to 963262102, 963262106 and
//! 963262108 of relation 7292000; © OpenStreetMap contributors, ODbL),
//! simplified to half a meter. The towers' outlines are the gaps those
//! parts leave inside the outline, and the links' and the corner bays'
//! heights are the parts' that sit between the towers. The north tower's
//! site and the footbridge are ways 1506416882, 1506416884 and 1506416885.
//! The Council on Tall Buildings' pages (skyscrapercenter.com buildings
//! 49552 to 49554) give 78.9 m and 18 floors for the west tower, 72 m for
//! the Almaden tower and 74.7 m and 18 floors for the north tower;
//! Wikipedia's article on the campus gives 71.9 m and 16 floors for the
//! east tower. The bridge's builder and engineer give its 76 m length, its
//! steel box truss clad in perforated aluminium and its landing at the
//! seventh level. The rest is by eye from photographs on Wikimedia
//! Commons, for shape and color only. The signs are left as blank panels.

use super::kit::{band, dir, rect, stations, Finish, Kit, Shapes};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

pub const TOWERS: Landmark = Landmark {
    name: "Park Avenue towers",
    // Between the west and east towers.
    at: (37.3308, -121.8938),
    replaces: &[Replace::Containing(37.3308, -121.8938)],
    bounds: [[-112.0, -1.5, -126.0], [75.0, 80.0, 64.0]],
    build: towers,
};

pub const NORTH_TOWER: Landmark = Landmark {
    name: "Park Avenue north tower",
    // The west end of the north tower, in the map tile that holds it.
    at: (37.3318, -121.8959),
    replaces: &[Replace::Containing(37.3318, -121.8959)],
    bounds: [[-16.0, -1.5, -70.0], [150.0, 79.0, 56.0]],
    build: north_tower,
};

/// Pale precast with punched windows, floors 4 m apart over a 6 m lobby.
const PRECAST: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 67,
    floor: 4.0,
    ground: 6.0,
};
/// The Almaden tower fits 17 floors under 72 m.
const PRECAST_ALMADEN: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 67,
    floor: 3.75,
    ground: 6.0,
};
/// The lobbies along the streets, under the podium.
const LOBBY: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 67,
    floor: 4.0,
    ground: 6.2,
};
/// The podium's garage floors.
const PODIUM: Finish = Finish::Windows {
    kind: Kind::Garage,
    look: 10,
    floor: 3.3,
    ground: 6.2,
};
/// The precast without windows.
const PLAIN: Finish = Finish::Wall(Kind::Office, 67);
/// The blue-green glass of the corner bays, links and prow.
const GREEN_GLASS: Finish = Finish::Windows {
    kind: Kind::Tower,
    look: 8,
    floor: 4.0,
    ground: 6.0,
};
/// The north tower's blue curtain wall, office floors from the seventh
/// level at 19.6 m.
const BLUE_GLASS: Finish = Finish::Windows {
    kind: Kind::Tower,
    look: 5,
    floor: 4.55,
    ground: 6.0,
};
const ROOF: Finish = Finish::Deck(67);
/// Louvres in the recessed top floor of the east and Almaden towers.
const LOUVRES: Finish = Finish::Slats(0x8E9596, 0.5, 0.3);
/// The blank panels where the signs are.
const BLANK: Finish = Finish::Paint(0xE4E3DE, 0.5, 0.1);
/// The red piers along Park Avenue.
const RED: Finish = Finish::Paint(0xC4412D, 0.6, 0.0);
/// The four lights on the Almaden tower.
const LIGHTS: Finish = Finish::Paint(0xE8783A, 0.4, 0.0);
/// The north tower's anodised fins.
const FINS: Finish = Finish::Paint(0xBCA683, 0.45, 0.4);
/// The footbridge's perforated aluminium, its steel and its glass rail.
const ALUMINIUM: Finish = Finish::Slats(0xD5D8D8, 0.4, 0.5);
const STEEL: Finish = Finish::Paint(0x7E8487, 0.5, 0.6);
const RAIL: Finish = Finish::Paint(0x9DB4B6, 0.1, 0.6);

/// The top of the lobbies, where the podium and the towers start.
const LOBBY_TOP: f64 = 6.2;

/// A tower's own axes: `u` m along its length from `origin` at `bearing`,
/// `v` m across it to the right.
struct Frame {
    origin: [f64; 2],
    bearing: f64,
}

impl Frame {
    fn at(&self, [u, v]: [f64; 2]) -> [f64; 2] {
        let p = DVec2::from(self.origin) + dir(self.bearing) * u + dir(self.bearing + 90.0) * v;
        p.to_array()
    }

    fn plan(&self, points: &[[f64; 2]]) -> Vec<[f64; 2]> {
        points.iter().map(|&p| self.at(p)).collect()
    }
}

/// Each of the three runs along its north face from its west corner.
const WEST: Frame = Frame {
    origin: [-88.0, 7.0],
    bearing: 58.0,
};
const EAST: Frame = Frame {
    origin: [-6.0, 1.0],
    bearing: 57.7,
};
const ALMADEN: Frame = Frame {
    origin: [-17.0, -70.0],
    bearing: 59.7,
};
/// The north tower, from its east corner west along West San Fernando
/// Street.
const NORTH: Frame = Frame {
    origin: [100.2, -7.9],
    bearing: 239.2,
};

fn towers(kit: &mut Kit) {
    podium(kit);
    west(kit);
    east(kit);
    almaden(kit);
    // Glass links between the towers, and the bridge from the east tower
    // to the Almaden tower's south face.
    let b = &mut kit.body;
    let link = band(&[WEST.at([67.5, 31.5]), EAST.at([1.5, 2.0])], 4.0);
    b.extrude(&link, LOBBY_TOP, 59.7, GREEN_GLASS, ROOF);
    let link = band(&[WEST.at([64.0, 4.0]), ALMADEN.at([-6.0, 30.0])], 6.0);
    b.extrude(&link, LOBBY_TOP, 60.7, GREEN_GLASS, ROOF);
    let bridge = band(&[EAST.at([48.0, 2.0]), ALMADEN.at([42.0, 31.0])], 5.0);
    b.extrude(&bridge, 30.0, 38.0, GREEN_GLASS, ROOF);
}

/// The lobbies under the map's outline, the podium's garage floors in
/// steps from 8 to 20 m, and the drum on Park Avenue.
fn podium(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&BASE, 0.0, LOBBY_TOP, LOBBY, ROOF);
    for (outline, top) in [
        (&NORTH_PODIUM[..], 19.5),
        (&EAST_PODIUM[..], 19.6),
        (&WEST_STRIP[..], 15.9),
        (&SOUTH_HIGH[..], 14.8),
        (&SOUTH_LOW[..], 13.3),
        (&RIVER_HIGH[..], 12.2),
        (&RIVER_MID[..], 9.2),
        (&RIVER_LOW[..], 8.3),
    ] {
        b.extrude(outline, LOBBY_TOP, top, PODIUM, ROOF);
    }
    b.cylinder([-36.0, 45.0], 13.0, LOBBY_TOP, 11.6, PLAIN, ROOF);
    // Red piers along the lobby on Park Avenue.
    let park = [[65.1, 5.8], [29.9, 25.9], [16.8, 30.3], [-22.4, 34.6]];
    piers(&mut kit.fine, &park, 5.0, 0.0, [0.9, 5.8, 0.35], RED);
}

/// The west tower: 18 floors to 76 m, green glass at its south corner and
/// a raised crown at its east corner where the sign is.
fn west(kit: &mut Kit) {
    let b = &mut kit.body;
    let plan = WEST.plan(&[
        [0.0, 0.0],
        [60.2, 0.0],
        [69.5, 5.8],
        [69.2, 33.5],
        [3.5, 33.5],
        [0.0, 30.0],
    ]);
    b.extrude(&plan, LOBBY_TOP, 76.0, PRECAST, ROOF);
    let bay = band(&[WEST.at([3.5, 33.5]), WEST.at([0.0, 30.0])], 1.4);
    b.extrude(&bay, LOBBY_TOP, 76.5, GREEN_GLASS, ROOF);
    let crown = WEST.plan(&[[59.5, 25.0], [69.2, 25.0], [69.2, 33.5], [59.5, 33.5]]);
    b.extrude(&crown, 76.0, 78.9, PLAIN, ROOF);
    let plant = WEST.plan(&[[28.0, 10.0], [46.0, 10.0], [46.0, 24.0], [28.0, 24.0]]);
    b.extrude(&plant, 76.0, 78.2, PLAIN, ROOF);
    let [x, z] = WEST.at([64.3, 33.65]);
    kit.fine.sign(
        [x, 76.3, z],
        WEST.bearing + 90.0,
        [7.0, 2.3, 0.3],
        "",
        0.0,
        [BLANK; 2],
    );
}

/// The east tower: 16 floors to 66 m under a louvred top floor, its south
/// face bowing 4 m out, green glass at its north and west corners.
fn east(kit: &mut Kit) {
    // The bowed south face, east to west.
    let face = (0..=8).map(|k| {
        let t = f64::from(k) / 8.0;
        [
            68.6 - 66.2 * t,
            33.8 - 3.9 * t + 4.3 * (1.0 - (2.0 * t - 1.0).powi(2)),
        ]
    });
    let local: Vec<[f64; 2]> = [[0.0, 0.0], [58.0, 0.0], [69.5, 6.0]]
        .into_iter()
        .chain(face)
        .chain([[-1.7, 21.4]])
        .collect();
    let plan = EAST.plan(&local);
    crown(kit, &plan, 66.0, 68.8, 69.6, PRECAST);
    let b = &mut kit.body;
    for (ends, top) in [
        ([[2.4, 29.9], [-1.7, 21.4]], 59.8),
        ([[58.0, 0.0], [69.5, 6.0]], 64.6),
    ] {
        let bay = band(&EAST.plan(&ends), 1.4);
        b.extrude(&bay, LOBBY_TOP, top, GREEN_GLASS, ROOF);
    }
    let raised = EAST.plan(&[[59.0, 27.0], [68.2, 27.0], [68.2, 33.2], [59.0, 34.6]]);
    b.extrude(&raised, 69.6, 71.9, PLAIN, ROOF);
    let plant = EAST.plan(&[[20.0, 10.0], [40.0, 10.0], [40.0, 22.0], [20.0, 22.0]]);
    b.extrude(&plant, 69.6, 71.6, PLAIN, ROOF);
    let [x, z] = EAST.at([68.35, 30.1]);
    kit.fine.sign(
        [x, 69.8, z],
        EAST.bearing,
        [5.0, 1.9, 0.3],
        "",
        0.0,
        [BLANK; 2],
    );
}

/// The Almaden tower: 17 floors to 66 m under a louvred top floor, and a
/// glass prow to 77.8 m facing San Fernando Street with four round lights
/// along its top floor.
fn almaden(kit: &mut Kit) {
    let plan = ALMADEN.plan(&[
        [0.0, 0.0],
        [18.4, 0.0],
        [53.2, 21.9],
        [53.1, 28.6],
        [49.6, 32.4],
        [33.2, 34.4],
        [-3.5, 33.9],
        [-11.3, 29.3],
        [-11.4, 3.8],
    ]);
    crown(kit, &plan, 66.0, 70.0, 72.0, PRECAST_ALMADEN);
    let b = &mut kit.body;
    let prow = ALMADEN.plan(&[[18.4, 0.0], [27.8, 0.0], [53.2, 16.0], [53.2, 21.9]]);
    b.extrude(&prow, LOBBY_TOP, 76.6, GREEN_GLASS, ROOF);
    b.extrude(&inset(&prow, -0.5), 76.6, 77.8, PLAIN, ROOF);
    for (ends, top) in [
        ([[-3.5, 33.9], [-11.3, 29.3]], 69.0),
        ([[53.1, 28.6], [49.6, 32.4]], 70.5),
    ] {
        let bay = band(&ALMADEN.plan(&ends), 1.4);
        b.extrude(&bay, LOBBY_TOP, top, GREEN_GLASS, ROOF);
    }
    let plant = ALMADEN.plan(&[[6.0, 12.0], [24.0, 12.0], [24.0, 24.0], [6.0, 24.0]]);
    b.extrude(&plant, 72.0, 74.4, PLAIN, ROOF);

    // The lights: round, as two crossed panels each, on the prow's face.
    let (a, z) = (ALMADEN.at([27.8, 0.0]), ALMADEN.at([53.2, 16.0]));
    let facing = bearing(a, z) - 90.0;
    for k in 0..4 {
        let t = 0.18 + 0.213 * f64::from(k);
        let p = DVec2::from(a).lerp(DVec2::from(z), t) + dir(facing) * 0.2;
        for (size, depth) in [([3.8, 2.4], 0.3), ([2.4, 3.8], 0.34)] {
            let y = 74.3 - size[1] / 2.0;
            let size = [size[0], size[1], depth];
            kit.fine
                .sign([p.x, y, p.y], facing, size, "", 0.0, [LIGHTS; 2]);
        }
    }
}

/// A tower of `plan` with windows to `windows` m, a top floor of louvres
/// set back between precast piers from `louvres` m, and the cornice to
/// `top`.
fn crown(kit: &mut Kit, plan: &[[f64; 2]], windows: f64, louvres: f64, top: f64, walls: Finish) {
    const DEPTH: f64 = 1.4;
    let b = &mut kit.body;
    let mut recess = inset(plan, DEPTH);
    b.extrude(plan, LOBBY_TOP, windows, walls, ROOF);
    b.extrude(&recess, windows, louvres, LOUVRES, ROOF);
    b.extrude(plan, louvres, top, PLAIN, ROOF);
    // Walked with the tower on the right, all the way round.
    if turn(&recess) < 0.0 {
        recess.reverse();
    }
    recess.push(recess[0]);
    let size = [0.8, louvres - windows, DEPTH];
    piers(&mut kit.fine, &recess, 3.0, windows, size, PLAIN);
}

/// The north tower: a garage podium to the seventh level over its whole
/// site, a blue glass tower of 12 office floors to 74.7 m with fins on
/// its south and west faces, a recessed slot and a lower east block, and
/// the footbridge over West San Fernando Street to the podium across it.
fn north_tower(kit: &mut Kit) {
    const LEVEL_7: f64 = 19.6;
    let b = &mut kit.body;
    b.extrude(&SITE, 0.0, LEVEL_7, PODIUM, ROOF);
    // The site's south face is 120 m long and its west face leans: in the
    // north tower's frame it runs u = 120 - 0.412 v.
    let main = NORTH.plan(&[[116.8, 2.0], [35.0, 2.0], [35.0, 68.5], [89.4, 68.5]]);
    b.extrude(&main, LEVEL_7, 74.7, BLUE_GLASS, ROOF);
    let slot = NORTH.plan(&[[36.0, 6.5], [26.0, 6.5], [26.0, 63.0], [36.0, 63.0]]);
    b.extrude(&slot, LEVEL_7, 70.6, BLUE_GLASS, ROOF);
    let east = NORTH.plan(&[[27.0, 2.0], [2.0, 2.0], [3.3, 68.5], [27.0, 68.5]]);
    b.extrude(&east, LEVEL_7, 66.0, BLUE_GLASS, ROOF);
    let plant = NORTH.plan(&[[98.0, 28.0], [70.0, 28.0], [70.0, 46.0], [98.0, 46.0]]);
    b.extrude(&plant, 74.7, 77.6, PLAIN, ROOF);

    // Fins on the south and west faces.
    let f = &mut kit.fine;
    for (path, top) in [
        (NORTH.plan(&[[35.0, 2.0], [116.8, 2.0], [89.4, 68.5]]), 74.7),
        (NORTH.plan(&[[2.0, 2.0], [27.0, 2.0]]), 66.0),
    ] {
        piers(f, &path, 4.5, LEVEL_7, [0.3, top - LEVEL_7, 0.7], FINS);
    }

    // The footbridge: a box truss from the podium's seventh level, on two
    // pairs of columns south of the street, with a glass rail each side.
    let (truss, deck) = (17.2, 19.8);
    kit.body.extrude(&BRIDGE, truss, deck, ALUMINIUM, ROOF);
    for side in [&BRIDGE[..2], &BRIDGE[2..]] {
        let edge: Vec<[f64; 2]> = side.to_vec();
        f.extrude(&band(&edge, 0.12), deck, deck + 1.1, RAIL, RAIL);
    }
    let (start, end) = (DVec2::from(WALK[0]), DVec2::from(WALK[1]));
    let along = (end - start).normalize();
    for (s, half) in [(32.0, 2.5), (58.0, 2.0)] {
        for side in [-1.0, 1.0] {
            let p = start + along * s + along.perp() * half * side;
            f.extrude(
                &rect(p.to_array(), [0.8, 0.8], bearing(WALK[0], WALK[1])),
                0.0,
                truss,
                STEEL,
                STEEL,
            );
        }
    }
}

/// Panels `size` = [width, height, depth] m from `from` m up, about
/// `spacing` m apart along an open `path` with the building on its right,
/// their backs on its walls: piers, fins.
fn piers(
    f: &mut Shapes,
    path: &[[f64; 2]],
    spacing: f64,
    from: f64,
    size: [f64; 3],
    finish: Finish,
) {
    for (k, w) in path.windows(2).enumerate() {
        let facing = bearing(w[0], w[1]) - 90.0;
        let out = dir(facing) * (size[2] / 2.0);
        for p in stations(w, spacing).into_iter().skip(usize::from(k > 0)) {
            let at = [p[0] + out.x, from, p[1] + out.y];
            f.sign(at, facing, size, "", 0.0, [finish; 2]);
        }
    }
}

/// The compass bearing from `a` to `b`, in degrees.
fn bearing(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).atan2(a[1] - b[1]).to_degrees()
}

/// Positive when an outline runs with its inside on the right, as east
/// along a north face.
fn turn(outline: &[[f64; 2]]) -> f64 {
    let n = outline.len();
    (0..n)
        .map(|k| DVec2::from(outline[k]).perp_dot(DVec2::from(outline[(k + 1) % n])))
        .sum()
}

/// A convex outline moved `by` m in at every edge, or out where `by` is
/// negative.
fn inset(outline: &[[f64; 2]], by: f64) -> Vec<[f64; 2]> {
    let p: Vec<DVec2> = outline.iter().map(|&q| DVec2::from(q)).collect();
    let n = p.len();
    let right = turn(outline) > 0.0;
    let inward = |k: usize| {
        let d = (p[(k + 1) % n] - p[k]).normalize();
        if right {
            d.perp()
        } else {
            -d.perp()
        }
    };
    (0..n)
        .map(|k| {
            let (a, b) = (inward((k + n - 1) % n), inward(k));
            let mitre = (a + b).normalize();
            (p[k] + mitre * by / mitre.dot(a)).to_array()
        })
        .collect()
}

// Outlines in meters from the landmark's point.

/// The map's outline of the campus, the lobbies' walls.
const BASE: [[f64; 2]; 35] = [
    [-109.6, 10.2],
    [-97.6, 8.2],
    [-103.8, -1.7],
    [-34.9, -42.5],
    [-44.5, -58.8],
    [-34.1, -64.9],
    [-46.8, -86.5],
    [-35.5, -93.2],
    [-42.1, -104.5],
    [-8.7, -124.3],
    [8.0, -95.8],
    [-11.6, -84.2],
    [-9.1, -79.9],
    [27.3, -101.5],
    [35.6, -87.4],
    [34.9, -87.1],
    [72.9, -22.3],
    [64.0, -17.0],
    [70.1, -6.7],
    [61.6, -1.7],
    [65.1, 5.8],
    [29.9, 25.9],
    [16.8, 30.3],
    [-22.4, 34.6],
    [-20.2, 39.7],
    [-20.1, 43.6],
    [-21.3, 50.3],
    [-26.9, 57.3],
    [-30.3, 59.8],
    [-34.0, 61.2],
    [-48.4, 62.3],
    [-50.5, 58.9],
    [-67.4, 60.3],
    [-81.8, 35.9],
    [-94.3, 36.2],
];
/// Way 963262108, round the Almaden tower at 19.5 m.
const NORTH_PODIUM: [[f64; 2]; 12] = [
    [9.0, -84.7],
    [-18.3, -68.5],
    [-15.5, -64.0],
    [-13.8, -64.1],
    [-12.7, -62.2],
    [-25.1, -61.3],
    [-11.7, -39.0],
    [-26.5, -29.3],
    [-43.4, -58.2],
    [27.9, -100.5],
    [35.7, -87.4],
    [8.9, -85.7],
];
/// Way 963262106, between the three towers at 19.6 m.
const EAST_PODIUM: [[f64; 2]; 18] = [
    [41.3, -68.0],
    [42.3, -66.0],
    [35.2, -65.5],
    [55.4, -31.2],
    [54.2, -31.1],
    [52.6, -33.9],
    [47.4, -30.5],
    [44.7, -30.3],
    [6.4, -7.5],
    [9.7, -1.7],
    [-11.7, -0.3],
    [-26.5, -25.3],
    [-3.5, -39.5],
    [-1.4, -39.6],
    [32.1, -59.5],
    [28.7, -65.1],
    [26.7, -64.9],
    [25.5, -66.9],
];
/// Way 316660673, along the west tower's north face at 15.9 m.
const WEST_STRIP: [[f64; 2]; 12] = [
    [-26.5, -29.3],
    [-33.3, -24.8],
    [-37.0, -24.6],
    [-75.5, -1.5],
    [-72.1, 4.1],
    [-71.1, 4.0],
    [-70.2, 5.9],
    [-88.4, 7.2],
    [-73.4, 32.2],
    [-78.0, 32.5],
    [-99.4, -2.8],
    [-33.9, -42.2],
];
/// Ways 963262098 and 963262097, along Park Avenue at 14.8 and 13.3 m.
const SOUTH_HIGH: [[f64; 2]; 6] = [
    [-6.4, 1.5],
    [5.3, 21.2],
    [-21.7, 23.9],
    [-52.6, 25.2],
    [-24.5, 8.6],
    [-27.9, 2.9],
];
const SOUTH_LOW: [[f64; 2]; 6] = [
    [6.8, 20.9],
    [7.3, 25.6],
    [-26.5, 28.4],
    [-60.4, 29.9],
    [-52.6, 25.2],
    [-21.7, 23.9],
];
/// Ways 963262102, 963262101 and 963262100, stepping down to the river.
const RIVER_HIGH: [[f64; 2]; 4] = [[-78.0, 32.5], [-83.2, 32.9], [-103.0, -0.7], [-99.4, -2.8]];
const RIVER_MID: [[f64; 2]; 4] = [[-83.2, 32.9], [-87.4, 33.1], [-102.3, 8.5], [-97.8, 8.0]];
const RIVER_LOW: [[f64; 2]; 4] = [[-87.4, 33.1], [-95.6, 33.5], [-109.9, 9.4], [-102.3, 8.5]];

// Outlines in meters from the north tower's point.

/// Way 1506416882, the north tower's site.
const SITE: [[f64; 2]; 4] = [[-14.1, -22.3], [62.8, -68.0], [100.2, -7.9], [-2.9, 53.5]];
/// Way 1506416884, the footbridge, from the north tower's podium to the
/// podium across the street; its west side first, then its east side.
const BRIDGE: [[f64; 2]; 5] = [
    [86.6, -1.5],
    [142.2, 53.0],
    [147.2, 49.9],
    [116.4, 19.4],
    [95.0, -6.3],
];
/// Way 1506416885, the walk along the footbridge.
const WALK: [[f64; 2]; 2] = [[91.5, -2.7], [144.6, 51.6]];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inset_moves_every_edge_in_by_the_same_amount() {
        let square = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
        for outline in [square.to_vec(), square.iter().rev().copied().collect()] {
            for p in inset(&outline, 1.0) {
                assert!(p
                    .iter()
                    .all(|&c| (c - 1.0).abs() < 1e-9 || (c - 3.0).abs() < 1e-9));
            }
        }
        assert!((bearing([0.0, 0.0], [1.0, 0.0]) - 90.0).abs() < 1e-9);
        assert!(bearing([0.0, 0.0], [0.0, -1.0]).abs() < 1e-9);
    }
}
