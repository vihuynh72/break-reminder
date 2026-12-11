//! The hotel at 170 South Market Street (HOK, 1987), the east wall of
//! Plaza de César Chávez: a 22-storey tower of pale pink-beige stone with
//! punched windows, stepped bays and three pediments over green-grey
//! roofs; a podium with granite piers along Market Street and gabled
//! pavilions at its entrance and north corner; and, across the Paseo de San
//! Antonio and joined to it by a glass bridge, the 13-storey annex (2002)
//! whose curved front faces the plaza. The map draws the hotel, the annex,
//! the flats south of it and a hall beside them as one outline, so all of
//! them are here.
//!
//! Sources: the outlines and heights are OpenStreetMap's (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter: the hotel, way 28503866,
//! and its parts, ways 435423244 (the tower, 74.5 m), 499579812 and
//! 995947765 to 995947771 (the podium at 15.7 m, the wings at 21.7 m, the
//! entrance pavilion at 23.2 m and the canopy); the bridge, way 315567463
//! (6.4 to 13.4 m); the annex, way 39018242, and its parts 1062759045,
//! 995947761 and 995947762; Casa del Pueblo, way 39018229 and part
//! 995947763 (36.7 m); and the hall, way 315407506 (4 m). Wikipedia's
//! "Signia by Hilton San Jose" gives the tower's 22 floors and 77 m and the
//! annex's 13 floors. The rest is by eye from photographs on Wikimedia
//! Commons (category "Fairmont San Jose"), for shape and color only.

use super::kit::{band, dir, rect, stations, Finish, Kit, Shapes};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const PLAZA_HOTEL: Landmark = Landmark {
    name: "170 South Market Street",
    // The middle of the tower.
    at: (37.333135, -121.888813),
    replaces: &[Replace::Named("Signia by Hilton San Jose")],
    bounds: [[-82.0, -1.5, -55.5], [67.5, 84.5, 163.0]],
    build,
};

/// The tower's pale pink-beige walls and single windows, floors 3 m apart
/// above the podium.
const ROOMS: Finish = Finish::Windows {
    kind: Kind::Apartment,
    look: 166,
    floor: 3.0,
    ground: 12.0,
};
/// The same stone without windows: the podium, cornices and pediments.
const STONE: Finish = Finish::Paint(0xE0D1BD, 0.85, 0.0);
/// The pink granite of the piers.
const GRANITE: Finish = Finish::Paint(0xBBA295, 0.6, 0.0);
/// Green-grey metal roofs.
const ROOF: Finish = Finish::Paint(0x6A7668, 0.55, 0.3);
const DECK: Finish = Finish::Deck(3);
const GLASS: Finish = Finish::Paint(0x2C3A42, 0.12, 0.7);
/// The podium's ground floor: glass between thin mullions.
const LOBBY: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 4,
    floor: 9.15,
    ground: 6.5,
};
/// The entrance canopy, its sign left blank.
const CANOPY: Finish = Finish::Paint(0x33383C, 0.5, 0.2);
const METAL: Finish = Finish::Paint(0xC8CACA, 0.3, 0.8);
/// The annex: darker, warm grey stone with single windows, floors 3.08 m
/// apart, and a band under its glass top.
const ANNEX: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 137,
    floor: 3.08,
    ground: 15.65,
};
/// Its top two floors, glass between mullions.
const ANNEX_TOP: Finish = Finish::Windows {
    kind: Kind::Tower,
    look: 10,
    floor: 3.08,
    ground: 15.65,
};
/// Its base: shops and cafés under two tall floors.
const ANNEX_BASE: Finish = Finish::Windows {
    kind: Kind::Mixed,
    look: 23,
    floor: 5.0,
    ground: 5.65,
};
/// The dark metal brim over the annex's curve.
const BRIM: Finish = Finish::Paint(0x857A72, 0.5, 0.3);
/// Light louvres under the bridge's glass.
const LOUVRES: Finish = Finish::Slats(0xCDC0AE, 0.6, 0.1);
/// The flats and the hall south of the annex, drawn plainly.
const FLATS: Finish = Finish::Windows {
    kind: Kind::Apartment,
    look: 19,
    floor: 3.0,
    ground: 3.7,
};
const HALL: Finish = Finish::Windows {
    kind: Kind::Apartment,
    look: 76,
    floor: 3.0,
    ground: 3.95,
};

/// Market Street's bearing here, south-south-east; the hotel is square to
/// it.
const STREET: f64 = 149.0;
/// Heights: the arcade, the podium and the tower's cornice.
const ARCADE: f64 = 6.5;
const PODIUM: f64 = 15.65;
const EAVES: f64 = 69.0;
/// The top of the cornice, where the roofs start.
const CORNICE: f64 = EAVES + 0.7;
/// The podium's front on Market Street, behind the piers, and the
/// pavilions' front, before it.
const FRONT: f64 = -68.4;
const PAVILION: f64 = -68.7;

/// A point `u` m down Market Street and `v` m back from it, from the middle
/// of the tower.
fn at(u: f64, v: f64) -> [f64; 2] {
    (dir(STREET) * u + dir(STREET - 90.0) * v).to_array()
}

fn plan(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&[u, v]| at(u, v)).collect()
}

/// The rectangle between `u` and `v`.
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    plan(&[[u0, v0], [u1, v0], [u1, v1], [u0, v1]])
}

/// A block between `u` and `v`, deeper than it is wide, whose gables face
/// the street and the back.
fn gable(shapes: &mut Shapes, [u0, u1]: [f64; 2], [v0, v1]: [f64; 2], heights: [f64; 2]) {
    debug_assert!(v1 - v0 > u1 - u0, "the ridge runs back from the street");
    let middle = at((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    shapes.gabled(
        middle,
        [v1 - v0, u1 - u0],
        STREET - 90.0,
        heights,
        STONE,
        ROOF,
    );
}

/// The bearing a wall faces: toward the street or away from it.
fn toward(street: bool) -> f64 {
    if street {
        STREET + 90.0
    } else {
        STREET - 90.0
    }
}

/// A pane of glass `width` m wide set in the wall through `middle` facing
/// `facing`, from `sill` to `head` m up, its head round.
fn arched(shapes: &mut Shapes, middle: [f64; 2], facing: f64, width: f64, [sill, head]: [f64; 2]) {
    let r = width / 2.0;
    let spring = head - r;
    let pane = |w: f64| rect(middle, [w, 0.12], facing + 90.0);
    shapes.extrude(&pane(width), sill, spring, GLASS, GLASS);
    // The head in three courses.
    for k in 0..3 {
        let y = r * f64::from(k) / 3.0;
        let w = 2.0 * (r * r - (y + r / 6.0).powi(2)).sqrt();
        shapes.extrude(&pane(w), spring + y, spring + y + r / 3.0, GLASS, GLASS);
    }
}

/// A round pane `radius` m across its middle at `y` m up, in six courses.
fn round(shapes: &mut Shapes, middle: [f64; 2], facing: f64, radius: f64, y: f64) {
    let course = radius / 3.0;
    for k in 0..6 {
        let low = -radius + course * f64::from(k);
        let mid = low + course / 2.0;
        let w = 2.0 * (radius * radius - mid * mid).sqrt();
        let pane = rect(middle, [w, 0.12], facing + 90.0);
        shapes.extrude(&pane, y + low, y + low + course, GLASS, GLASS);
    }
}

fn build(kit: &mut Kit) {
    podium(kit);
    tower(kit);
    bridge(kit);
    annex(kit);
    neighbours(kit);
}

/// Way 435423244, the tower, from its middle to its south end: each step
/// runs to `u` m along the street and stands `v` m out on both faces from
/// the middle line. The north half mirrors it, as the map's outline does
/// to within 0.2 m.
const STEPS: [[f64; 2]; 5] = [
    [5.6, 18.0],
    [10.1, 14.1],
    [21.9, 10.9],
    [33.1, 14.1],
    [37.8, 5.45],
];

/// The tower's outline, grown `by` m on every side.
fn tower_plan(by: f64) -> Vec<[f64; 2]> {
    // A quarter, from the middle of the back face to the south end: a step's
    // end moves out with the wall it turns onto.
    let mut quarter = Vec::new();
    let mut from = 0.0;
    for (k, &[u, v]) in STEPS.iter().enumerate() {
        let next = STEPS.get(k + 1).map_or(0.0, |s| s[1]);
        let to = if next < v { u + by } else { u - by };
        quarter.extend([[from, v + by], [to, v + by]]);
        from = to;
    }
    let back = quarter.iter().map(|&[u, v]| [u, v]);
    let south = quarter.iter().rev().map(|&[u, v]| [u, -v]);
    let front = quarter.iter().map(|&[u, v]| [-u, -v]);
    let north = quarter.iter().rev().map(|&[u, v]| [-u, v]);
    plan(
        &back
            .chain(south)
            .chain(front)
            .chain(north)
            .collect::<Vec<_>>(),
    )
}

/// The tower: rooms to the cornice, the middle bay a floor higher, a
/// hipped roof and pediments with arched windows over the middle and end
/// bays on both faces.
fn tower(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&tower_plan(0.0), 15.0, EAVES, ROOMS, DECK);
    b.extrude(&tower_plan(0.35), EAVES, CORNICE, STONE, DECK);
    b.extrude(
        &block([-5.6, 5.6], [-18.0, 18.0]),
        CORNICE,
        72.4,
        ROOMS,
        DECK,
    );
    b.extrude(
        &block([-5.95, 5.95], [-18.35, 18.35]),
        72.4,
        73.0,
        STONE,
        DECK,
    );
    b.hipped(
        at(0.0, 0.0),
        [65.8, 21.4],
        STREET,
        [CORNICE, 75.5],
        STONE,
        ROOF,
    );
    gable(b, [-5.4, 5.4], [-17.8, 17.8], [73.0, 77.0]);
    for u in [-27.5, 27.5] {
        gable(b, [u - 5.4, u + 5.4], [-13.9, 13.9], [CORNICE, 73.6]);
    }
    for side in [-1.0, 1.0] {
        let facing = toward(side < 0.0);
        arched(
            &mut kit.fine,
            at(0.0, 17.8 * side),
            facing,
            2.6,
            [73.3, 75.9],
        );
        for u in [-27.5, 27.5] {
            let window = [CORNICE + 0.2, 72.6];
            arched(&mut kit.fine, at(u, 13.9 * side), facing, 2.4, window);
        }
    }
    kit.fine
        .cylinder(at(0.0, -15.0), 0.1, 76.5, 84.0, METAL, METAL);
}

/// Way 28503866, the outline, from its north-west corner on Market Street
/// round by the north side, its walls straightened; the walls along
/// Market Street and the paseo stand back for the piers.
const OUTLINE: [[f64; 2]; 8] = [
    [-42.3, -69.0],
    [-42.3, 26.1],
    [-3.7, 26.1],
    [-3.6, 28.9],
    [3.6, 28.9],
    [3.5, 26.0],
    [41.8, 26.0],
    [41.8, -69.0],
];
/// The bays standing out of it: round ones on the north side and the
/// paseo, and two stair towers on the north side.
const BAYS: [&[[f64; 2]]; 4] = [
    &[
        [-42.0, -45.6],
        [-42.3, -45.6],
        [-45.9, -41.7],
        [-47.2, -36.3],
        [-45.8, -30.7],
        [-42.3, -26.8],
        [-42.0, -26.8],
    ],
    &[
        [41.5, -27.5],
        [41.8, -27.5],
        [45.4, -31.4],
        [46.8, -36.9],
        [45.7, -41.8],
        [41.8, -46.2],
        [41.5, -46.2],
    ],
    &[[-42.0, -14.7], [-48.5, -14.7], [-48.5, -9.6], [-42.0, -9.6]],
    &[[-42.0, 21.1], [-48.0, 21.1], [-48.0, 26.1], [-42.0, 26.1]],
];

/// The outline with its Market Street front at `front`.
fn podium_plan(front: f64) -> Vec<[f64; 2]> {
    let mut outline = OUTLINE;
    outline[0][1] = front;
    outline[OUTLINE.len() - 1][1] = front;
    plan(&outline)
}

/// Ways 995947765, 995947768 and 995947766 to 995947769, the wings round
/// the tower, at 21.7 m.
const NORTH_WING: [[f64; 2]; 12] = [
    [-16.9, -10.9],
    [-16.9, -60.9],
    [-22.1, -60.9],
    [-22.1, -62.0],
    [-33.2, -62.0],
    [-33.2, -60.9],
    [-38.2, -60.9],
    [-38.2, -12.2],
    [-33.1, -12.2],
    [-33.1, -14.1],
    [-21.9, -14.1],
    [-21.9, -10.9],
];
const SOUTH_WING: [[f64; 2]; 12] = [
    [33.1, -5.45],
    [38.5, -5.45],
    [38.5, -60.9],
    [32.7, -60.9],
    [32.7, -62.0],
    [21.7, -62.0],
    [21.7, -60.9],
    [16.5, -60.9],
    [16.5, -10.9],
    [21.9, -10.9],
    [21.9, -14.1],
    [33.1, -14.1],
];

/// The podium: glass behind granite piers on Market Street and the paseo,
/// tall windows above, a green roof along the street with gabled
/// pavilions at the entrance and the north corner, and the wings and the
/// pool deck round the tower.
fn podium(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&podium_plan(-66.0), 0.0, ARCADE, LOBBY, DECK);
    b.extrude(&podium_plan(FRONT), ARCADE, PODIUM, STONE, DECK);
    for bay in BAYS {
        b.extrude(&plan(bay), 0.0, ARCADE, LOBBY, DECK);
        b.extrude(&plan(bay), ARCADE, PODIUM, STONE, DECK);
    }
    // The roof along Market Street; its front wall is the glass behind the
    // arcade's piers.
    b.hipped(
        at(-0.3, -64.7),
        [83.2, 7.0],
        STREET,
        [PODIUM, 18.4],
        LOBBY,
        ROOF,
    );
    b.extrude(&plan(&NORTH_WING), PODIUM - 1.0, 21.7, ROOMS, DECK);
    b.extrude(&plan(&SOUTH_WING), PODIUM - 1.0, 21.7, ROOMS, DECK);
    b.extrude(
        &block([-37.8, 37.8], [5.45, 19.6]),
        PODIUM - 1.0,
        21.7,
        ROOMS,
        DECK,
    );
    // The pool on the deck between the wings.
    let pool = Finish::Paint(0x3C8FB5, 0.1, 0.0);
    b.extrude(
        &block([-6.0, 6.0], [-48.0, -26.0]),
        PODIUM,
        PODIUM + 0.15,
        pool,
        pool,
    );

    // Cornices over the third floor on Market Street and the paseo.
    let cornices = [
        block([-42.3, 41.8], [-69.3, FRONT]),
        block([41.8, 42.7], [-69.3, -46.2]),
        block([41.8, 42.7], [-27.5, 26.0]),
    ];
    for cornice in &cornices {
        b.extrude(cornice, 14.9, PODIUM, STONE, STONE);
    }

    // The pavilions: the entrance in the middle under a canopy, with an
    // arched window and a round one in its gable, and one with a fan window
    // at the north corner.
    for [u0, u1] in [[-5.6, 5.3], [-41.9, -31.0]] {
        gable(b, [u0, u1], [PAVILION, -56.0], [18.8, 23.2]);
        let middle = (u0 + u1) / 2.0;
        let doors = rect(at(middle, PAVILION - 0.05), [u1 - u0 - 2.0, 0.12], STREET);
        b.extrude(&doors, 0.0, 5.5, GLASS, GLASS);
        arched(b, at(middle, PAVILION), toward(true), 6.0, [7.2, 14.6]);
    }
    round(b, at(-0.15, PAVILION), toward(true), 1.1, 20.6);
    b.extrude(
        &block([-5.3, 5.0], [-71.6, -68.6]),
        5.6,
        6.3,
        CANOPY,
        CANOPY,
    );

    // Tall windows between granite piers on Market Street, two rows of
    // them on the paseo, and plain windows on the north side.
    let tall = [[8.3, 14.0]];
    let paseo = [[7.6, 12.6], [13.2, 14.3]];
    let street = [0.0, -1.0];
    windows(kit, [[-31.0, FRONT], [-5.6, FRONT]], street, &tall, true);
    windows(kit, [[5.3, FRONT], [41.2, FRONT]], street, &tall, true);
    windows(
        kit,
        [[41.8, -67.8], [41.8, -46.8]],
        [1.0, 0.0],
        &paseo,
        true,
    );
    windows(kit, [[41.8, -27.0], [41.8, 25.5]], [1.0, 0.0], &paseo, true);
    for [v0, v1] in [[-67.8, -46.2], [-26.2, -15.3], [-9.0, 20.5]] {
        windows(kit, [[-42.3, v0], [-42.3, v1]], [-1.0, 0.0], &tall, false);
    }
    // Round the curved bays, a band half sunk in the wall.
    for bay in &BAYS[..2] {
        let curve = band(&plan(&bay[1..bay.len() - 1]), 0.24);
        for &[low, high] in &paseo {
            kit.body.extrude(&curve, low, high, GLASS, GLASS);
        }
    }
}

/// Dark windows along the podium's wall from `a` to `b`, standing proud of
/// it toward `out`, a step in the street frame, at each of `heights`; with
/// `piers`, granite piers from the pavement to the cornice before them.
fn windows(kit: &mut Kit, [a, b]: [[f64; 2]; 2], out: [f64; 2], heights: &[[f64; 2]], piers: bool) {
    let shift = |[u, v]: [f64; 2], by: f64| at(u + out[0] * by, v + out[1] * by);
    let pane = [
        shift(a, -0.01),
        shift(b, -0.01),
        shift(b, 0.11),
        shift(a, 0.11),
    ];
    for &[low, high] in heights {
        kit.body.extrude(&pane, low, high, GLASS, GLASS);
    }
    if piers {
        for p in stations(&[shift(a, 0.0), shift(b, 0.0)], 5.6) {
            let pier = rect(p, [1.2, 1.2], STREET);
            kit.fine.extrude(&pier, 0.0, 14.9, GRANITE, GRANITE);
        }
    }
}

/// Way 315567463: the glass bridge over the paseo, on a band of louvres.
fn bridge(kit: &mut Kit) {
    let b = &mut kit.body;
    let deck = block([41.5, 60.3], [-20.2, -12.5]);
    b.extrude(&deck, 6.4, 7.8, LOUVRES, LOUVRES);
    b.extrude(&deck, 7.8, 12.7, GLASS, GLASS);
    b.extrude(&deck, 12.7, 13.4, STONE, DECK);
}

/// Way 39018242 less part 995947761: the annex's base, at 15.65 m.
const ANNEX_PLAN: [[f64; 2]; 22] = [
    [60.7, -33.9],
    [60.0, -27.5],
    [60.1, 25.4],
    [87.1, 25.2],
    [87.2, 22.2],
    [88.2, 22.1],
    [88.2, 0.7],
    [94.9, 0.6],
    [94.8, -11.7],
    [88.0, -11.7],
    [88.0, -34.2],
    [86.9, -34.2],
    [86.8, -42.8],
    [93.9, -46.2],
    [102.1, -46.7],
    [102.1, -64.5],
    [90.2, -64.9],
    [82.1, -62.3],
    [74.9, -57.8],
    [70.6, -54.1],
    [65.6, -47.3],
    [62.9, -42.0],
];
/// Part 995947761, a low wing at 6.6 m.
const ANNEX_LOW: [[f64; 2]; 7] = [
    [86.8, -42.8],
    [86.9, -34.2],
    [88.0, -34.2],
    [88.0, -29.7],
    [102.2, -29.7],
    [102.1, -46.7],
    [93.9, -46.2],
];
/// The annex's tower: the base less part 1062759045, the ring of the base
/// round it.
const ANNEX_TOWER: [[f64; 2]; 26] = [
    [62.5, 25.0],
    [62.5, 6.0],
    [60.7, 6.0],
    [60.6, -6.7],
    [62.5, -6.7],
    [62.7, -32.0],
    [63.8, -37.5],
    [67.1, -45.4],
    [72.5, -52.4],
    [79.0, -57.8],
    [86.8, -61.4],
    [95.1, -63.1],
    [95.2, -46.9],
    [89.7, -45.4],
    [84.3, -41.7],
    [84.2, -34.2],
    [88.0, -34.2],
    [88.0, -11.7],
    [94.8, -11.7],
    [94.9, 0.6],
    [88.2, 0.7],
    [88.2, 22.2],
    [77.6, 22.2],
    [77.6, 19.8],
    [75.2, 19.8],
    [75.2, 25.0],
];
/// The curve facing the plaza, under the brim.
const CURVE: [[f64; 2]; 9] = [
    [62.6, -27.0],
    [62.7, -32.0],
    [63.8, -37.5],
    [67.1, -45.4],
    [72.5, -52.4],
    [79.0, -57.8],
    [86.8, -61.4],
    [95.1, -63.1],
    [99.0, -63.4],
];
/// Part 995947762, on the roof at 49.4 m.
const ANNEX_ROOF: [[f64; 2]; 6] = [
    [86.0, -23.4],
    [86.1, -6.5],
    [80.5, -6.5],
    [80.5, -9.3],
    [76.2, -9.3],
    [76.1, -23.4],
];

/// The annex: shops in its base, ten floors of rooms above, the top two in
/// glass, and a brim over the curve.
fn annex(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&plan(&ANNEX_PLAN), 0.0, PODIUM, ANNEX_BASE, DECK);
    b.extrude(&plan(&ANNEX_LOW), 0.0, 6.6, ANNEX_BASE, DECK);
    b.extrude(&plan(&ANNEX_TOWER), PODIUM, 40.4, ANNEX, DECK);
    b.extrude(&plan(&ANNEX_TOWER), 40.4, 46.45, ANNEX_TOP, DECK);
    b.extrude(&band(&plan(&CURVE), 4.0), 46.45, 47.2, BRIM, BRIM);
    b.extrude(&plan(&ANNEX_ROOF), 46.45, 49.4, STONE, DECK);
}

/// Way 39018229, Casa del Pueblo, twelve floors of flats.
const CASA: [[f64; 2]; 8] = [
    [102.3, -44.5],
    [102.4, -25.3],
    [149.9, -25.5],
    [149.7, -44.8],
    [114.4, -44.6],
    [114.4, -45.5],
    [111.6, -45.5],
    [111.6, -44.5],
];
/// Way 315407506, a one-storey hall beside it.
const HALL_PLAN: [[f64; 2]; 10] = [
    [149.7, -44.8],
    [149.6, -65.5],
    [144.7, -65.4],
    [144.6, -64.6],
    [107.7, -64.4],
    [107.9, -44.5],
    [111.6, -44.5],
    [111.6, -45.5],
    [114.4, -45.5],
    [114.4, -44.6],
];

/// The buildings south of the annex that the map's outline takes in.
fn neighbours(kit: &mut Kit) {
    kit.body.extrude(&plan(&CASA), 0.0, 36.7, FLATS, DECK);
    kit.body.extrude(&plan(&HALL_PLAN), 0.0, 3.95, HALL, DECK);
}
