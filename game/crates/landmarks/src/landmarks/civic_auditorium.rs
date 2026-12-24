//! The San Jose Civic (Binder & Curtis, 1936), the city's old auditorium
//! on West San Carlos Street opposite the convention center, and the
//! Montgomery Theater on its corner with Market Street: cream stucco under
//! red tile in the manner of the missions. The front has an arcade of five
//! round arches under a long iron balcony, and at its east end a tower that
//! turns from square to eight-sided, with an open belfry, a crown of eight
//! finials and a steep green copper roof.
//!
//! Sources: the outlines are OpenStreetMap's (ways 26341327, 157782118,
//! 499736149, 499736150, 986088666 to 986088673; © OpenStreetMap
//! contributors, ODbL), rectangles square to the street given here to half
//! a meter. Heights and the slopes of the roofs are measured from the USGS
//! lidar survey of Santa Clara County of 2020, public domain. The front's
//! openings are measured from photographs on Wikimedia Commons (category
//! "San Jose Civic"), and the colors are by eye from them, for shape and
//! color only.

use super::kit::{arc, arch, arch_curve, circle, dir, rect, Finish, Kit, Room, Shapes};
use super::trim::bold;
use super::{Landmark, Replace};

pub const CIVIC_AUDITORIUM: Landmark = Landmark {
    name: "San Jose Civic",
    // In the hall, at the height of the arcade's floor.
    at: (37.330683, -121.889774),
    replaces: &[Replace::Named("San Jose Civic")],
    bounds: [[-76.0, -1.5, -62.0], [75.0, 30.5, 60.0]],
    build,
};

const STUCCO: Finish = Finish::Stucco(0xE6D8BA);
/// The darker surrounds of the windows, the paler base course and columns,
/// and the shaded walls inside the arcade.
const TRIM: Finish = Finish::Paint(0xA48C6C, 0.9, 0.0);
const STONE: Finish = Finish::Paint(0xCBB794, 0.9, 0.0);
const SHADED: Finish = Finish::Paint(0x8A7657, 0.95, 0.0);
const TILE: Finish = Finish::Tile(0xA04A32);
/// The hall's flat middle roof.
const FLAT: Finish = Finish::Paint(0xD9D7D0, 0.9, 0.0);
const COPPER: Finish = Finish::Paint(0x6F8579, 0.6, 0.2);
const GILT: Finish = Finish::Paint(0x96805A, 0.7, 0.2);
const IRON: Finish = Finish::Paint(0x2B2A2A, 0.6, 0.4);
/// Balusters, which fade into the stucco far off.
const BALUSTER: Finish = Finish::Ink {
    rgb: 0x2B2A2A,
    under: 0xE6D8BA,
    rough: 0.6,
    metal: 0.4,
};
const WOOD: Finish = Finish::Paint(0x6B3A26, 0.6, 0.0);
const PAVING: Finish = Finish::Paint(0x9C8D7B, 0.9, 0.0);
/// The belfry's openings.
const SHADE: Finish = Finish::Paint(0x2A2724, 0.95, 0.0);
const GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x23282B,
    floor: 5.4,
    ground: 5.4,
};
/// Letters cut in the frieze, and those standing on the tower.
const CUT: Finish = Finish::Paint(0xAD9A76, 0.9, 0.0);
const LETTERS: Finish = Finish::Paint(0x2B2C30, 0.6, 0.2);
/// The upright sign at the west end, its head, and the tubes down its edges.
const BLADE: Finish = Finish::Paint(0x27346B, 0.5, 0.1);
const HEAD: Finish = Finish::Paint(0x7A2A1C, 0.5, 0.1);
const TUBE: Finish = Finish::Paint(0xFF8A3C, 0.4, 0.0);

/// The bearing of the front, along San Carlos Street toward Market Street.
const ALONG: f64 = 59.0;
/// The bearing the front faces, toward the street.
const FRONT: f64 = ALONG + 90.0;
/// The front wall, and the top of the block behind it.
const WALL: f64 = 26.4;
const DECK: f64 = 11.2;
/// The tower's middle, along the front and toward the street.
const TOWER: [f64; 2] = [28.9, 20.9];

/// The point `u` m along the front and `v` m toward the street.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * u + dir(FRONT) * v;
    [p.x, p.y]
}

fn up(u: f64, y: f64, v: f64) -> [f64; 3] {
    let [x, z] = at(u, v);
    [x, y, z]
}

/// The outline of the block between spans along and across the front.
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        at((u0 + u1) / 2.0, (v0 + v1) / 2.0),
        [u1 - u0, v1 - v0],
        ALONG,
    )
}

/// The middles of the arcade's five bays, and of the windows over them.
fn bays() -> impl Iterator<Item = f64> {
    (-2..=2).map(|k| 10.85 + 4.63 * f64::from(k))
}

fn build(kit: &mut Kit) {
    hall(kit);
    front(kit);
    balconies(&mut kit.fine);
    tower(kit);
    west_wing(kit);
    theater(kit);
}

/// The auditorium: tiled slopes up to a wide flat middle, a tiled roof
/// across the front, and the stage house standing over the back.
fn hall(kit: &mut Kit) {
    let walls = block([-11.2, 34.5], [-30.0, 20.1]);
    kit.solid(&walls);
    let b = &mut kit.body;
    b.extrude(&walls, 0.0, 14.0, STUCCO, FLAT);
    for ([u0, u1], [low, high], toward, top) in [
        ([-11.2, -0.7], [13.95, 18.0], ALONG, TILE),
        ([-0.7, 11.6], [18.0, 19.2], ALONG, FLAT),
        ([11.6, 23.8], [18.0, 19.2], ALONG + 180.0, FLAT),
        ([23.8, 34.5], [13.95, 18.0], ALONG + 180.0, TILE),
    ] {
        let part = block([u0, u1], [-30.0, 11.5]);
        b.sloped(&part, 13.0, [low, high], toward, STUCCO, top);
    }
    b.extrude(&block([-11.2, 34.5], [3.0, 20.1]), 13.0, 16.0, STUCCO, FLAT);
    b.roof(
        at(11.65, 11.55),
        [46.3, 17.9],
        ALONG,
        [15.9, 19.3],
        false,
        [TILE, STUCCO],
    );
    let stage = at(11.75, -35.9);
    b.hipped(stage, [35.8, 11.9], ALONG, [23.3, 25.3], STUCCO, TILE);
    kit.solid(&rect(stage, [35.8, 11.9], ALONG));
    for (u, v, top) in [
        ([-17.0, -11.2], [-46.4, 19.5], 6.4),
        ([-17.0, 23.8], [-46.4, -41.8], 8.5),
        ([23.7, 34.9], [-49.0, -34.5], 10.2),
    ] {
        let outline = block(u, v);
        kit.body.extrude(&outline, 0.0, top, STUCCO, FLAT);
        kit.solid(&outline);
    }

    let f = &mut kit.fine;
    // The third storey's windows behind the terrace, and the half-round ones
    // between piers on the Market Street side.
    for u in [-3.5, 5.0, 13.0, 20.5] {
        window(f, [u, 20.1], FRONT, 12.3, [1.8, 1.7]);
    }
    for v in [-24.0, -16.0, -8.0, 0.0] {
        let [x, y, z] = up(34.53, 0.0, v);
        f.pane(&arch(3.2, [9.0, 10.4], 1.6), [x, y, z], ALONG, GLASS);
        let pier = block([34.5, 34.9], [v + 3.4, v + 4.6]);
        f.extrude(&pier, 6.0, 13.6, STUCCO, STUCCO);
    }
    // The round grille in the gable beside the tower.
    f.disc(up(34.85, 17.1, 11.55), ALONG, 0.95, 0.12, SHADED);
}

/// The street front: the arcade with its steps and doors, a window and an
/// oval one at the west end by the upright sign, the frieze and cornice,
/// and the terrace's low piers.
fn front(kit: &mut Kit) {
    /// An arch's width, the height its curve springs from, and the wall's
    /// thickness.
    const SPAN: f64 = 3.4;
    const SPRING: f64 = 2.5;
    const THICK: f64 = 0.6;
    /// The arcade's ends and its back wall.
    const ENDS: [f64; 2] = [-0.3, 22.0];
    const BACK: f64 = 22.4;

    let inner = WALL - THICK;
    for (u, v) in [
        ([-11.2, 23.3], [20.0, BACK]),
        ([-11.2, ENDS[0]], [BACK, inner]),
        ([ENDS[1], 23.3], [BACK, inner]),
    ] {
        let outline = block(u, v);
        kit.body.extrude(&outline, 0.0, DECK, STUCCO, FLAT);
        kit.solid(&outline);
    }
    let b = &mut kit.body;
    b.extrude(&block(ENDS, [BACK, inner]), 4.6, DECK, STUCCO, FLAT);
    // The front wall, open below from the first arch to the last.
    let [first, last] = [bays().next(), bays().last()].map(|u| u.expect("five bays"));
    let mut wall = vec![[-11.2, DECK], [-11.2, -1.4], [first - SPAN / 2.0, -1.4]];
    for u in bays() {
        let curve = arch_curve(SPAN, [SPRING, SPAN / 2.0], 10);
        wall.extend(curve.iter().map(|&[x, y]| [u + x, y]));
    }
    wall.extend([[last + SPAN / 2.0, -1.4], [23.3, -1.4], [23.3, DECK]]);
    b.upright(
        &wall,
        up(0.0, 0.0, WALL - THICK / 2.0),
        FRONT,
        THICK,
        STUCCO,
    );
    kit.solid(&block([-11.2, first - SPAN / 2.0], [inner, WALL]));
    kit.solid(&block([last + SPAN / 2.0, 23.3], [inner, WALL]));

    let columns: Vec<_> = bays()
        .take(4)
        .map(|u| at(u + 4.63 / 2.0, WALL - THICK / 2.0))
        .collect();
    for &column in &columns {
        kit.body.cylinder(column, 0.45, 0.0, 2.0, STONE, STONE);
    }
    kit.posts(&columns, 0.5);
    let f = &mut kit.fine;
    for &column in &columns {
        f.extrude(&circle(column, 0.62, 8), 2.0, 2.25, GILT, GILT);
        f.extrude(&rect(column, [1.23, 0.75], ALONG), 2.25, SPRING, GILT, GILT);
    }
    f.extrude(&block(ENDS, [BACK, WALL]), 0.0, 0.05, PAVING, PAVING);
    f.extrude(&block(ENDS, [BACK, inner]), 4.5, 4.62, SHADED, SHADED);
    let back = [[-11.0, 0.0], [11.0, 0.0], [11.0, 4.5], [-11.0, 4.5]];
    f.pane(&back, up(10.85, 0.0, BACK + 0.02), FRONT, SHADED);
    let end = [[-1.7, 0.0], [1.7, 0.0], [1.7, 4.5], [-1.7, 4.5]];
    let deep = (BACK + inner) / 2.0;
    for (u, facing) in [(ENDS[0] + 0.02, ALONG), (ENDS[1] - 0.02, ALONG + 180.0)] {
        f.pane(&end, up(u, 0.0, deep), facing, SHADED);
    }
    for (out, top) in [(0.45, -0.12), (0.9, -0.28)] {
        let step = block([ENDS[0] + 0.2, ENDS[1]], [WALL, WALL + out]);
        f.extrude(&step, -0.3, top, PAVING, PAVING);
    }
    f.steps_foot(at(10.85, WALL + 0.9), FRONT, 21.0);
    for u in bays() {
        f.doors(up(u, 0.05, BACK + 0.07), FRONT, [1.9, 2.3], [WOOD, GLASS]);
        let light = arch(2.0, [2.5, 2.55], 1.0);
        f.pane(&light, up(u, 0.0, BACK + 0.05), FRONT, GLASS);
    }

    // The oval window over a tall one with its own balcony.
    let oval = |scale: f64| -> Vec<[f64; 2]> {
        circle([0.0, 0.0], scale, 16)
            .iter()
            .map(|&[x, y]| [0.55 * x, 0.85 * y])
            .collect()
    };
    f.upright(&oval(1.35), up(-6.4, 7.7, WALL), FRONT, 0.12, TRIM);
    f.pane(&oval(1.0), up(-6.4, 7.7, WALL + 0.08), FRONT, GLASS);
    window(f, [-6.4, WALL], FRONT, 1.9, [1.4, 3.4]);

    // The upright sign, its name reading down both sides between a
    // six-sided head and a wide blue panel.
    let out = |from: f64, to: f64| block([-9.9, -9.5], [WALL + from, WALL + to]);
    f.extrude(&out(0.1, 2.1), 2.2, 3.9, BLADE, BLADE);
    f.extrude(&out(0.6, 1.6), 3.9, 8.2, BLADE, BLADE);
    let head = circle([0.0, 0.0], 1.1, 6);
    f.upright(&head, up(-9.7, 8.9, WALL + 1.1), ALONG, 0.5, HEAD);
    for v in [WALL + 0.55, WALL + 1.65] {
        f.bar(up(-9.7, 3.9, v), up(-9.7, 8.2, v), 0.12, TUBE);
    }
    for (k, letter) in ["C", "I", "V", "I", "C"].into_iter().enumerate() {
        let y = 7.2 - 0.78 * k as f64;
        for (u, facing) in [(-9.92, ALONG + 180.0), (-9.48, ALONG)] {
            bold(f, up(u, y, WALL + 1.1), facing, letter, 0.6, FLAT);
        }
    }

    // The clock on its post by the curb, with four faces.
    let [u, v] = [22.4, WALL + 2.6];
    f.bar(up(u, -0.8, v), up(u, 3.0, v), 0.16, IRON);
    for (k, out) in [
        (0, [0.0, 0.3]),
        (1, [-0.3, 0.0]),
        (2, [0.0, -0.3]),
        (3, [0.3, 0.0]),
    ] {
        let facing = FRONT + 90.0 * f64::from(k);
        f.disc(up(u + out[0], 3.4, v + out[1]), facing, 0.42, 0.1, IRON);
        let face = [out[0] * 1.2, out[1] * 1.2];
        f.pane(
            &circle([0.0, 0.0], 0.34, 8),
            up(u + face[0], 3.4, v + face[1]),
            facing,
            FLAT,
        );
    }

    // The frieze's name and shield, the cornice, and the base course.
    f.letters(
        up(10.85, 9.75, WALL + 0.03),
        FRONT,
        "MUNICIPAL  AUDITORIUM",
        0.55,
        CUT,
    );
    f.disc(up(10.85, 9.35, WALL + 0.05), FRONT, 0.5, 0.2, GILT);
    for ([from, to], out) in [([10.35, 10.7], 0.2), ([10.7, DECK], 0.45)] {
        let cornice = block([-11.2 - out, 23.3], [WALL, WALL + out]);
        f.extrude(&cornice, from, to, STUCCO, STUCCO);
        let end = block([-11.2 - out, -11.2], [20.1, WALL]);
        f.extrude(&end, from, to, STUCCO, STUCCO);
    }
    f.extrude(
        &block([-11.3, -0.3], [WALL, WALL + 0.08]),
        0.0,
        0.5,
        STONE,
        STONE,
    );

    for k in 0..8 {
        let u = -10.7 + 4.75 * f64::from(k);
        let pier = block([u - 0.5, u + 0.5], [WALL - 0.5, WALL]);
        f.extrude(&pier, DECK, 12.4, STUCCO, STUCCO);
        if k < 7 {
            rail(
                f,
                [[u + 0.5, WALL - 0.25], [u + 4.25, WALL - 0.25]],
                DECK,
                FRONT,
            );
        }
    }
    kit.posts(&[at(u, v)], 0.15);
}

/// The long iron balcony over the arcade on its brackets, with the five
/// windows that open onto it under flat hoods and the lamps between them.
fn balconies(f: &mut Shapes) {
    const OUT: f64 = WALL + 1.2;
    const FLOOR: f64 = 5.45;
    let [from, to] = [-1.6, 22.7];
    f.extrude(&block([from, to], [WALL, OUT]), 5.2, FLOOR, STUCCO, STUCCO);
    rail(f, [[from, OUT - 0.05], [to, OUT - 0.05]], FLOOR, FRONT);
    rail(
        f,
        [[from + 0.05, WALL], [from + 0.05, OUT]],
        FLOOR,
        ALONG + 180.0,
    );
    rail(f, [[to - 0.05, WALL], [to - 0.05, OUT]], FLOOR, ALONG);
    for u in bays() {
        window(f, [u, WALL], FRONT, FLOOR, [1.8, 2.9]);
        let hood = block([u - 1.4, u + 1.4], [WALL, WALL + 0.3]);
        f.extrude(&hood, 8.75, 8.92, STUCCO, STUCCO);
    }
    for k in -3..=2 {
        let u = 10.85 + 4.63 * (f64::from(k) + 0.5);
        let bracket = block([u - 0.25, u + 0.25], [WALL, WALL + 0.9]);
        f.extrude(&bracket, 4.75, 5.2, STUCCO, STUCCO);
        f.bar(up(u, 6.6, WALL), up(u, 8.3, WALL + 0.7), 0.05, IRON);
        f.disc(up(u, 8.4, WALL + 0.75), ALONG, 0.28, 0.06, IRON);
    }
    // The tall window's own.
    let out = WALL + 0.8;
    f.extrude(&block([-8.0, -4.8], [WALL, out]), 1.7, 1.85, STUCCO, STUCCO);
    rail(f, [[-8.0, out - 0.05], [-4.8, out - 0.05]], 1.85, FRONT);
}

/// The tower: a plain square foot with paired slits, an eight-sided shaft
/// with a pair of arched windows, a railed gallery round an open belfry,
/// and the copper roof inside its crown of finials.
fn tower(kit: &mut Kit) {
    let [u, v] = TOWER;
    let middle = at(u, v);
    // Its flat sides face the street and along it.
    let eight = |radius: f64| arc(middle, radius, [FRONT + 22.5, FRONT + 337.5], 7);
    let foot = block([23.3, 34.3], [15.0, WALL]);
    kit.solid(&foot);
    let b = &mut kit.body;
    b.extrude(&foot, 0.0, 12.5, STUCCO, FLAT);
    b.extrude(
        &block([u - 2.3, u + 2.3], [v, WALL]),
        12.0,
        15.9,
        STUCCO,
        STUCCO,
    );
    for (radius, [from, to]) in [
        (5.7, [12.0, 15.9]),
        (6.2, [15.9, 16.4]),
        (6.6, [16.4, 16.8]),
        (4.9, [16.8, 21.4]),
        (5.3, [21.4, 21.8]),
        (4.7, [21.8, 22.5]),
    ] {
        b.extrude(&eight(radius), from, to, STUCCO, STUCCO);
    }
    let eaves = eight(4.1);
    for k in 0..8 {
        let side = [eaves[k], eaves[(k + 1) % 8], middle];
        let toward = FRONT + 45.0 * (k as f64 + 1.0) + 180.0;
        b.sloped(&side, 22.4, [22.6, 28.0], toward, COPPER, COPPER);
    }

    // What it is known by from down the street.
    let s = &mut kit.signature;
    for corner in eight(4.4) {
        s.cone(corner, 0.45, 22.5, 1.9, 4, STUCCO);
    }
    s.cone(middle, 0.16, 27.7, 2.0, 6, IRON);
    let [face, height] = [4.9 * 22.5_f64.to_radians().cos(), 17.0];
    for k in 0..8 {
        let facing = FRONT + 45.0 * f64::from(k);
        let out = dir(facing) * (face + 0.03);
        let sill = [middle[0] + out.x, height, middle[1] + out.y];
        s.pane(&arch(1.9, [0.0, 2.3], 0.95), sill, facing, SHADE);
    }

    let f = &mut kit.fine;
    let edge = eight(6.4);
    for k in 0..8 {
        let ([ax, az], [bx, bz]) = (edge[k], edge[(k + 1) % 8]);
        for y in [16.95, 17.8] {
            f.bar([ax, y, az], [bx, y, bz], 0.05, IRON);
        }
        f.bar([ax, 16.8, az], [ax, 17.85, az], 0.08, IRON);
    }
    for u in [u - 1.0, u + 1.0] {
        window(f, [u, WALL], FRONT, 1.6, [1.0, 2.5]);
        window(f, [u, WALL], FRONT, 6.3, [1.0, 2.3]);
        let sill = up(u, 11.75, WALL + 0.03);
        f.pane(&arch(1.2, [0.0, 1.9], 0.6), sill, FRONT, GLASS);
    }
    let floor = block([u - 2.6, u + 2.6], [WALL, WALL + 0.8]);
    f.extrude(&floor, 11.45, 11.6, STUCCO, STUCCO);
    rail(
        f,
        [[u - 2.6, WALL + 0.75], [u + 2.6, WALL + 0.75]],
        11.6,
        FRONT,
    );
    f.letters(
        up(u, 4.85, WALL + 0.05),
        FRONT,
        "SAN JOSE CIVIC",
        0.75,
        LETTERS,
    );
}

/// The low wing west of the hall: tiled slopes round a flat roof, and two
/// parts standing out toward the street.
fn west_wing(kit: &mut Kit) {
    const EAVE: f64 = 6.8;
    for (u, v) in [
        ([-77.6, -17.0], [-11.4, 19.5]),
        ([-43.2, -27.0], [19.0, 25.6]),
        ([-27.0, -11.2], [15.0, 23.1]),
    ] {
        let outline = block(u, v);
        kit.body.extrude(&outline, 0.0, EAVE, STUCCO, FLAT);
        kit.solid(&outline);
    }
    let b = &mut kit.body;
    b.extrude(&block([-72.4, -17.0], [-6.2, 14.3]), 6.0, 8.9, STUCCO, FLAT);
    skirt(b, [-77.9, -16.7], [-11.7, 19.8], 5.5, [EAVE + 0.1, 9.3]);
    let size = [16.8, 12.6];
    b.roof(
        at(-35.1, 19.6),
        size,
        ALONG,
        [EAVE, 9.4],
        true,
        [TILE, TILE],
    );
    let front = block([-27.0, -11.2], [15.0, 23.4]);
    b.sloped(
        &front,
        EAVE - 0.2,
        [EAVE + 0.1, 9.2],
        FRONT + 180.0,
        STUCCO,
        TILE,
    );

    let f = &mut kit.fine;
    let glass = arch(1.7, [0.9, 3.0], 0.85);
    let walls: [(&[f64], f64); 3] = [
        (&[-72.0, -66.0, -60.0, -54.0, -48.0], 19.5),
        (&[-39.5, -35.1, -30.7], 25.6),
        (&[-23.0, -18.5, -14.0], 23.1),
    ];
    for (us, v) in walls {
        for &u in us {
            f.pane(&glass, up(u, 0.0, v + 0.03), FRONT, GLASS);
        }
    }
}

/// The Montgomery Theater on the corner: a low arched storey under a skirt
/// of tile, the theater's own tiled roof over it, and a court toward Market
/// Street behind.
fn theater(kit: &mut Kit) {
    const EAVE: f64 = 6.8;
    for (u, v, top) in [
        ([34.2, 67.7], [5.2, 25.7], EAVE),
        ([34.8, 65.2], [7.9, 23.3], 10.6),
        ([34.4, 65.8], [-6.0, 5.4], 4.9),
        ([34.4, 41.5], [-42.2, -6.0], 4.5),
    ] {
        kit.body.extrude(&block(u, v), 0.0, top, STUCCO, FLAT);
    }
    for (u, v) in [
        ([34.2, 67.7], [5.2, 25.7]),
        ([34.4, 65.8], [-6.0, 5.4]),
        ([34.4, 41.5], [-42.2, -6.0]),
    ] {
        kit.solid(&block(u, v));
    }
    let b = &mut kit.body;
    skirt(b, [32.0, 68.0], [4.9, 26.0], 3.0, [EAVE + 0.05, 7.9]);
    // Its west end lies inside the hall.
    b.roof(
        at(46.3, 15.6),
        [38.8, 16.4],
        ALONG,
        [10.55, 13.5],
        true,
        [TILE, TILE],
    );
    let court = block([34.4, 41.8], [-42.2, -6.0]);
    b.sloped(&court, 4.3, [4.6, 6.1], ALONG + 180.0, STUCCO, TILE);

    let f = &mut kit.fine;
    let glass = arch(2.4, [0.5, 2.3], 1.2);
    for u in [44.0, 49.0, 54.0, 59.0] {
        f.pane(&glass, up(u, 0.0, 25.73), FRONT, GLASS);
        window(f, [u, 23.3], FRONT, 8.6, [1.4, 1.0]);
    }
    for v in [11.5, 19.5] {
        window(f, [65.2, v], ALONG, 8.6, [1.4, 1.0]);
    }
    for v in [-2.6, 2.4] {
        f.pane(&glass, up(65.83, 0.0, v), ALONG, GLASS);
    }
    // The way in at the corner, on both streets.
    for (u, v, facing) in [(63.9, 25.7, FRONT), (67.7, 21.6, ALONG)] {
        let out = dir(facing) * 0.04;
        let [x, z] = at(u, v);
        let porch = arch(3.2, [0.0, 2.6], 1.6);
        f.pane(&porch, [x + out.x, 0.0, z + out.y], facing, SHADE);
        let door = dir(facing) * 0.12;
        let sill = [x + door.x, 0.0, z + door.y];
        f.doors(sill, facing, [1.9, 2.3], [WOOD, GLASS]);
    }
    f.letters(
        up(67.75, 4.9, 14.5),
        ALONG,
        "MONTGOMERY THEATER",
        0.6,
        LETTERS,
    );
}

/// Four tiled slopes round a rectangle, `by` m deep, from its eaves up to
/// their inner edge.
fn skirt(s: &mut Shapes, us: [f64; 2], vs: [f64; 2], by: f64, [low, high]: [f64; 2]) {
    let ring = |by: f64| {
        let ([u0, u1], [v0, v1]) = (us, vs);
        [
            at(u0 + by, v0 + by),
            at(u1 - by, v0 + by),
            at(u1 - by, v1 - by),
            at(u0 + by, v1 - by),
        ]
    };
    let (outer, inner) = (ring(0.0), ring(by));
    for k in 0..4 {
        let next = (k + 1) % 4;
        let side = [outer[k], outer[next], inner[next], inner[k]];
        let toward = FRONT + 90.0 * k as f64;
        s.sloped(&side, low - 0.25, [low, high], toward, STUCCO, TILE);
    }
}

/// A window `[w, h]` m on the wall through `[u, v]` that looks `facing`,
/// its sill `y` m up, in a dark surround.
fn window(f: &mut Shapes, [u, v]: [f64; 2], facing: f64, y: f64, [w, h]: [f64; 2]) {
    let [x, z] = at(u, v);
    let pane = |by: f64| {
        let half = w / 2.0 + by;
        [[-half, -by], [half, -by], [half, h + by], [-half, h + by]]
    };
    for (by, proud, finish) in [(0.22, 0.02, TRIM), (0.0, 0.04, GLASS)] {
        let out = dir(facing) * proud;
        f.pane(&pane(by), [x + out.x, y, z + out.y], facing, finish);
    }
    // A mullion and two bars.
    let out = dir(facing) * 0.05;
    let lines = [
        [[0.0, 0.0], [0.0, h]],
        [[-w / 2.0, h * 0.4], [w / 2.0, h * 0.4]],
        [[-w / 2.0, h * 0.7], [w / 2.0, h * 0.7]],
    ];
    f.strokes([x + out.x, y, z + out.y], facing, &lines, 0.07, WOOD);
}

/// An iron rail about a meter tall between two points `[u, v]` on a floor
/// `y` m up, its balusters drawn on the side that looks `facing`.
fn rail(f: &mut Shapes, [a, b]: [[f64; 2]; 2], y: f64, facing: f64) {
    for height in [0.1, 1.0] {
        let [from, to] = [a, b].map(|[u, v]| up(u, y + height, v));
        f.bar(from, to, 0.05, IRON);
    }
    let length = (b[0] - a[0]).hypot(b[1] - a[1]);
    let lines: Vec<_> = (0..=(length / 0.4) as u32)
        .map(|k| {
            let x = 0.4 * f64::from(k) - length / 2.0;
            [[x, 0.1], [x, 1.0]]
        })
        .collect();
    let middle = up((a[0] + b[0]) / 2.0, y, (a[1] + b[1]) / 2.0);
    f.strokes(middle, facing, &lines, 0.035, BALUSTER);
}
