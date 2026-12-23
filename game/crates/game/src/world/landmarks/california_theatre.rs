//! The California Theatre (Weeks and Day, 1927), the movie palace at 345
//! South 1st Street: a narrow tower of white cast stone and cream stucco in
//! the Spanish Baroque manner, with a tall round-arched bay of three
//! windows under carved panels and an arcade of twisted columns under a
//! crested parapet, over an open vestibule and a bronze marquee whose lime
//! panel reads CALIFORNIA. At its south edge a sign 13 m tall spells the
//! name down a green blade edged with poppies, over a box that reads
//! THEATRE. Beside it stand the limestone wing of 2004 and a storefront of
//! the 1920s; behind it the foyer, the auditorium and the stage house. The
//! map draws the whole block as one building, so the three low buildings at
//! its San Salvador Street corner are drawn here too, plainly.
//!
//! Sources: the outlines and heights are OpenStreetMap's (ways 28517688,
//! 1072486366, 1072486367, 793535516, 995947751 to 995947759, 165327333,
//! 165327334 and 165327336 and relation 13363038; © OpenStreetMap
//! contributors, ODbL). The year, the architects, the sign's poppies and
//! the marquee rebuilt to its 1927 drawings are from the theatre's
//! restoration notes (shomler.com/calsj). The rest is by eye from
//! photographs on Wikimedia Commons (category "California Theatre (San
//! Jose, California)"), measured against the 9.5 m width of the front, for
//! shape and color only.

use super::kit::{arch, arch_curve, dir, rect, Finish, Kit, Room};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const CALIFORNIA_THEATRE: Landmark = Landmark {
    name: "California Theatre",
    // The middle of the tower's front on 1st Street.
    at: (37.330727, -121.886680),
    replaces: &[Replace::Named("California Theatre")],
    bounds: [[-101.0, -1.5, -30.0], [48.0, 30.5, 101.0]],
    build,
};

/// The cast stone of the columns, arches and crest.
const WHITE: Finish = Finish::Paint(0xF3F0E8, 0.8, 0.0);
/// The front between them.
const CREAM: Finish = Finish::Paint(0xE4DACA, 0.85, 0.0);
/// The carved panels under the arches.
const CARVED: Finish = Finish::Paint(0xBFAF92, 0.9, 0.0);
const CARVING: Finish = ink(0x8F7F64, 0xBFAF92);
/// The sides of the tower, the foyer and the auditorium.
const STUCCO: Finish = Finish::Stucco(0xDDD2BF);
/// The stage house and the back.
const CONCRETE: Finish = Finish::Panels {
    rgb: 0xCDBC9E,
    size: [6.0, 2.4],
    joint: 0.05,
    tone: 0.25,
};
/// The wing of 2004 and the front on Market Street.
const LIMESTONE: Finish = Finish::Panels {
    rgb: 0xDAC8B2,
    size: [1.5, 0.75],
    joint: 0.02,
    tone: 0.18,
};
/// The brown marble round the vestibule, and the dark behind its doors.
const MARBLE: Finish = Finish::Paint(0x7A6350, 0.75, 0.0);
const SHADE: Finish = Finish::Paint(0x2A2320, 0.9, 0.0);
const MAHOGANY: Finish = Finish::Paint(0x5A2F1E, 0.5, 0.0);
const LOBBY: Finish = glass(Room::Lobby);
const SHOP: Finish = glass(Room::Shop);
/// The marquee's and the sign's metal, and the gilding on it.
const BRONZE: Finish = Finish::Paint(0x40372F, 0.5, 0.4);
const GILT: Finish = Finish::Paint(0xA98B4A, 0.4, 0.5);
const BOARD: Finish = Finish::Paint(0x17181A, 0.5, 0.0);
const BILL: Finish = ink(0xF2F1EC, 0x17181A);
const LIME: Finish = Finish::Paint(0x62C23E, 0.5, 0.0);
const BLUE: Finish = Finish::Paint(0x5E93B8, 0.6, 0.0);
const RED: Finish = Finish::Paint(0x8E3326, 0.6, 0.0);
/// The sign's blade, letters and poppies.
const GREEN: Finish = Finish::Paint(0x1F4F33, 0.6, 0.0);
const LETTERS: Finish = Finish::Paint(0xF1E9CF, 0.5, 0.0);
const POPPY: Finish = Finish::Paint(0xD9502A, 0.5, 0.0);
/// The storefront to the south, and its cornice.
const TAN: Finish = Finish::Paint(0xC9B596, 0.85, 0.0);
const UMBER: Finish = Finish::Paint(0x7C5038, 0.85, 0.0);
const ROOF: Finish = Finish::Deck(0);

const fn ink(rgb: u32, under: u32) -> Finish {
    Finish::Ink {
        rgb,
        under,
        rough: 0.8,
        metal: 0.0,
    }
}

const fn glass(room: Room) -> Finish {
    Finish::Glass {
        room,
        tint: 0x20262B,
        floor: 4.0,
        ground: 4.5,
    }
}

/// The bearing of 1st Street going south, and the bearing the front faces.
const ALONG: f64 = 149.2;
const FRONT: f64 = ALONG - 90.0;
/// Half the front's width.
const HALF: f64 = 4.75;
/// How deep the arches are cut into the front, and the vestibule.
const DEEP: f64 = 0.45;
const VESTIBULE: f64 = 2.0;
/// The marquee's underside and top; the foot of the front above it.
const SOFFIT: f64 = 3.8;
const MARQUEE: f64 = 5.0;
const ABOVE: f64 = 4.2;
/// The top of the cornice, and of the parapet over the arcade.
const CORNICE: f64 = 12.1;
const PARAPET: f64 = 14.2;
/// The middles of the three windows, and of the three arches of the arcade.
const WINDOWS: [f64; 3] = [-1.25, 0.0, 1.25];
const ARCADE: [f64; 3] = [-1.1, 0.0, 1.1];

/// The point `u` m down 1st Street and `v` m toward it from the middle of
/// the front.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * u + dir(FRONT) * v;
    [p.x, p.y]
}

/// The block between spans down the street and toward it.
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    rect(middle, [u1 - u0, v1 - v0], ALONG)
}

fn plan(corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
    corners.iter().map(|&[u, v]| at(u, v)).collect()
}

/// The point `u` m down the street, `y` m up and `v` m out from the front.
fn on(u: f64, y: f64, v: f64) -> [f64; 3] {
    let [x, z] = at(u, v);
    [x, y, z]
}

/// An upright rectangle `width` m wide about its middle.
fn oblong(width: f64, [y0, y1]: [f64; 2]) -> [[f64; 2]; 4] {
    let h = width / 2.0;
    [[-h, y0], [h, y0], [h, y1], [-h, y1]]
}

/// A round arch `thick` m wide outside an opening `width` m wide.
fn hoop(width: f64, spring: f64, thick: f64, steps: usize) -> Vec<[f64; 2]> {
    let curve = |w: f64| arch_curve(w, [spring, w / 2.0], steps);
    let mut hoop = curve(width + 2.0 * thick);
    hoop.extend(curve(width).into_iter().rev());
    hoop
}

/// A wall across the front from `from` to `to` m up, cut from below by a
/// round arch about each of `middles`.
fn cut([from, to]: [f64; 2], middles: &[f64], width: f64, spring: f64) -> Vec<[f64; 2]> {
    let mut wall = vec![[HALF, from], [HALF, to], [-HALF, to], [-HALF, from]];
    for &m in middles {
        let mut opening = arch(width, [from, spring], width / 2.0);
        opening.iter_mut().for_each(|p| p[0] += m);
        // `arch` runs from its foot on one side over to the other.
        opening.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let (left, right) = (m - width / 2.0, m + width / 2.0);
        let over = opening.iter().filter(|p| p[1] > from);
        wall.push([left, from]);
        wall.extend(over);
        wall.push([right, from]);
    }
    wall
}

fn build(kit: &mut Kit) {
    front(kit);
    bay(kit);
    crown(kit);
    vestibule(kit);
    marquee(kit);
    sign(kit);
    wing(kit);
    storefront(kit);
    behind(kit);
    corner(kit);
}

/// The tower: its front, cut by the arched bay and the arcade, between
/// tall columns, with a cornice that runs back along the sides.
fn front(kit: &mut Kit) {
    kit.solid(&block([-HALF, HALF], [-9.9, 0.0]));
    let b = &mut kit.body;
    let tower = block([-HALF, HALF], [-9.9, -DEEP]);
    b.extrude(&tower, ABOVE, PARAPET, STUCCO, ROOF);
    let middle = on(0.0, 0.0, -DEEP / 2.0);
    let lower = cut([ABOVE, CORNICE - 0.4], &[0.0], 4.0, 9.35);
    b.upright(&lower, middle, FRONT, DEEP, CREAM);
    let upper = cut([CORNICE, PARAPET], &ARCADE, 0.8, 13.2);
    b.upright(&upper, middle, FRONT, DEEP, CREAM);
    let cornice = block([-HALF - 0.22, HALF + 0.22], [-9.9, 0.3]);
    b.extrude(&cornice, CORNICE - 0.4, CORNICE, WHITE, WHITE);

    let f = &mut kit.fine;
    let lip = block([-HALF - 0.32, HALF + 0.32], [-9.9, 0.4]);
    f.extrude(&lip, CORNICE - 0.12, CORNICE + 0.02, WHITE, WHITE);
    for side in [-1.0, 1.0] {
        for (u, size) in [(4.45, 0.5), (3.05, 0.4), (2.5, 0.4)] {
            let p = [at(side * u, 0.05)];
            f.columns(&p, size, ABOVE, 11.2, WHITE);
            f.columns(&p, size + 0.16, 11.1, CORNICE - 0.4, WHITE);
            f.columns(&p, size - 0.06, CORNICE, PARAPET + 0.1, WHITE);
            let [x, z] = p[0];
            f.cone([x, z], size * 0.45, PARAPET + 0.1, 0.35, 6, WHITE);
        }
        // The diamond panel between the outer columns.
        let panel = on(side * 3.75, 13.15, 0.03);
        f.pane(&oblong(0.8, [-0.75, 0.75]), panel, FRONT, CARVED);
        let diamond = [[0.0, -0.55], [0.33, 0.0], [0.0, 0.55], [-0.33, 0.0]];
        f.pane(&diamond, on(side * 3.75, 13.15, 0.06), FRONT, CREAM);
    }
}

/// The bay in the great arch: three tall windows under carved panels,
/// each under a small arch on thin columns, with shields over them.
fn bay(kit: &mut Kit) {
    let f = &mut kit.fine;
    f.upright(
        &hoop(4.0, 9.35, 0.28, 12),
        on(0.0, 0.0, 0.05),
        FRONT,
        0.3,
        WHITE,
    );
    let back = 0.03 - DEEP;
    f.pane(
        &arch(4.0, [ABOVE, 9.35], 2.0),
        on(0.0, 0.0, back),
        FRONT,
        CARVED,
    );
    // A shell over a leaf in each panel, and scrolls either side of the
    // shield over it.
    let mut carving = Vec::new();
    for u in WINDOWS {
        for (y, reach) in [(8.1, 0.45), (8.75, 0.5)] {
            for turn in [-70.0, -35.0, 0.0, 35.0, 70.0] {
                let (s, c) = f64::sin_cos(f64::to_radians(turn));
                let ray = |r: f64| [u + 0.8 * r * s, y + r * c];
                carving.push([ray(0.12), ray(reach)]);
            }
        }
        carving.push([[u - 0.42, 10.0], [u - 0.3, 10.7]]);
        carving.push([[u + 0.42, 10.0], [u + 0.3, 10.7]]);
    }
    f.strokes(on(0.0, 0.0, back + 0.02), FRONT, &carving, 0.07, CARVING);
    let mut bars = Vec::new();
    for u in WINDOWS {
        f.pane(
            &oblong(0.85, [ABOVE, 7.85]),
            on(u, 0.0, back + 0.03),
            FRONT,
            LOBBY,
        );
        for k in 0..5 {
            let y = 5.4 + 0.5 * f64::from(k);
            bars.push([[u - 0.42, y], [u + 0.42, y]]);
        }
        bars.push([[u, ABOVE], [u, 7.85]]);
        f.upright(
            &hoop(0.92, 9.3, 0.15, 6),
            on(u, 0.0, -0.28),
            FRONT,
            0.24,
            WHITE,
        );
        let (w, y) = if u == 0.0 { (0.24, 10.7) } else { (0.17, 10.3) };
        let shield = [[-w, 0.3], [-w, -0.1], [0.0, -0.32], [w, -0.1], [w, 0.3]];
        f.pane(&shield, on(u, y, back + 0.08), FRONT, WHITE);
    }
    let muntins = ink(0x8A7E6A, 0x20262B);
    f.strokes(on(0.0, 0.0, back + 0.05), FRONT, &bars, 0.05, muntins);
    for u in [-0.625, 0.625] {
        let p = [at(u, -0.22)];
        f.columns(&p, 0.24, ABOVE, 9.0, WHITE);
        f.columns(&p, 0.34, 8.95, 9.35, WHITE);
        f.columns(&p, 0.2, 9.35, 11.0, WHITE);
    }
    for u in [-1.88, 1.88] {
        f.columns(&[at(u, -0.22)], 0.24, ABOVE, 9.35, WHITE);
    }
}

/// The arcade's lattice behind twisted columns, and the crest of three
/// shields between pinnacles over it.
fn crown(kit: &mut Kit) {
    let f = &mut kit.fine;
    for u in ARCADE {
        let opening = arch(0.8, [CORNICE, 13.2], 0.4);
        f.pane(&opening, on(u, 0.0, 0.03 - DEEP), FRONT, SHADE);
        let mut lattice = Vec::new();
        for k in 0..3 {
            let y = CORNICE + 0.05 + 0.42 * f64::from(k);
            lattice.push([[-0.36, y], [0.36, y + 0.42]]);
            lattice.push([[0.36, y], [-0.36, y + 0.42]]);
        }
        let tan = ink(0xA39272, 0x2A2320);
        f.strokes(on(u, 0.0, 0.06 - DEEP), FRONT, &lattice, 0.1, tan);
        f.upright(
            &hoop(0.8, 13.2, 0.12, 6),
            on(u, 0.0, 0.04),
            FRONT,
            0.16,
            WHITE,
        );
    }
    for u in [-1.65, -0.55, 0.55, 1.65] {
        let p = [at(u, 0.06)];
        f.columns(&p, 0.24, CORNICE, 13.2, WHITE);
        f.columns(&p, 0.34, 13.15, 13.45, WHITE);
        f.extrude(
            &block([u - 0.13, u + 0.13], [-0.15, 0.2]),
            13.4,
            15.1,
            WHITE,
            WHITE,
        );
    }
    let crest = [
        [-0.5, 0.0],
        [0.5, 0.0],
        [0.42, 0.75],
        [0.2, 1.0],
        [0.0, 1.12],
        [-0.2, 1.0],
        [-0.42, 0.75],
    ];
    for u in ARCADE {
        let foot = on(u, PARAPET - 0.02, -0.1);
        kit.body.upright(&crest, foot, FRONT, 0.3, WHITE);
        let shield = oblong(0.44, [0.12, 0.72]);
        kit.fine.pane(&shield, on(u, PARAPET, 0.08), FRONT, CREAM);
    }
}

/// The open vestibule under the marquee between piers of brown marble
/// with a poster case on each, and the doors at its back.
fn vestibule(kit: &mut Kit) {
    let b = &mut kit.body;
    let lobby = block([-HALF, HALF], [-9.9, -VESTIBULE]);
    b.extrude(&lobby, 0.0, ABOVE, SHADE, ROOF);
    for side in [-1.0, 1.0] {
        let (a, c) = (side * 2.9, side * HALF);
        let pier = block([a.min(c), a.max(c)], [-VESTIBULE, 0.0]);
        b.extrude(&pier, 0.0, ABOVE, MARBLE, MARBLE);
        let f = &mut kit.fine;
        let case = on(side * 3.85, 0.0, 0.03);
        f.pane(&oblong(1.1, [0.85, 3.0]), case, FRONT, BRONZE);
        let poster = on(side * 3.85, 0.0, 0.06);
        f.pane(&oblong(0.8, [1.05, 2.5]), poster, FRONT, WHITE);
        let picture = on(side * 3.85, 0.0, 0.09);
        f.pane(&oblong(0.66, [1.45, 2.38]), picture, FRONT, BLUE);
    }
    for u in [-1.85, 0.0, 1.85] {
        let sill = on(u, 0.0, 0.08 - VESTIBULE);
        kit.fine.doors(sill, FRONT, [1.5, 2.4], [MAHOGANY, LOBBY]);
    }
}

/// The marquee: a bronze box cut off at its corners, black boards on its
/// front and ends, a pier with a gilt eagle at each corner, and the lime
/// name panel between urns and shields.
fn marquee(kit: &mut Kit) {
    const W: f64 = 4.7;
    const OUT: f64 = 3.7;
    const CUT: f64 = 0.9;
    let edge = [
        [-W, 0.0],
        [-W, OUT - CUT],
        [CUT - W, OUT],
        [W - CUT, OUT],
        [W, OUT - CUT],
        [W, 0.0],
    ];
    kit.body
        .extrude(&plan(&edge), SOFFIT, MARQUEE, BRONZE, BRONZE);
    let panel = block([-2.05, 2.05], [OUT - 0.3, OUT + 0.06]);
    kit.body.extrude(&panel, 4.8, 5.85, BRONZE, BRONZE);
    let s = &mut kit.signature;
    s.pane(
        &oblong(3.9, [4.88, 5.76]),
        on(0.0, 0.0, OUT + 0.09),
        FRONT,
        LIME,
    );
    let name = on(0.0, 5.02, OUT + 0.13);
    let metal = Finish::Paint(0xD9D6CC, 0.4, 0.3);
    s.weighted_letters(name, FRONT, "CALIFORNIA", 0.52, 0.17, metal);

    let f = &mut kit.fine;
    let shadow = on(0.05, 4.97, OUT + 0.11);
    f.weighted_letters(shadow, FRONT, "CALIFORNIA", 0.52, 0.19, BOARD);
    // The soffit's blue panels, seen from the sidewalk and the car.
    let soffit = block([-3.9, 3.9], [0.4, OUT - 0.5]);
    let blue = Finish::Paint(0x2F5673, 0.6, 0.0);
    f.extrude(&soffit, SOFFIT - 0.07, SOFFIT + 0.05, blue, blue);
    f.pane(
        &oblong(7.4, [3.98, 4.86]),
        on(0.0, 0.0, OUT + 0.03),
        FRONT,
        BOARD,
    );
    for (text, y) in [("LIVE ON STAGE", 4.48), ("TONIGHT 8 PM", 4.07)] {
        f.letters(on(0.0, y, OUT + 0.05), FRONT, text, 0.3, BILL);
    }
    let gold = ink(0xB79A58, 0x40372F);
    let lines = [3.9, 4.93].map(|y| [[-3.8, y], [3.8, y]]);
    f.strokes(on(0.0, 0.0, OUT + 0.03), FRONT, &lines, 0.06, gold);
    for side in [-1.0, 1.0] {
        let facing = if side > 0.0 { ALONG } else { ALONG + 180.0 };
        let end = |y: f64, out: f64| on(side * (W + out), y, 1.4);
        f.pane(&oblong(2.4, [3.98, 4.86]), end(0.0, 0.03), facing, BOARD);
        f.letters(end(4.3, 0.05), facing, "TONIGHT", 0.32, BILL);
        // The pier on the cut corner, its eagle and its shield.
        let cant = FRONT + 45.0 * side;
        let c = [side * (W - CUT / 2.0), OUT - CUT / 2.0];
        let pier = rect(at(c[0], c[1]), [0.36, 1.1], cant);
        f.extrude(&pier, SOFFIT, 5.35, BRONZE, BRONZE);
        let out = dir(cant) * 0.21;
        let [x, z] = at(c[0], c[1]);
        let face = [x + out.x, 0.0, z + out.y];
        let eagle = [[-0.24, 4.55], [-0.12, 4.0], [0.12, 4.0], [0.24, 4.55]];
        f.pane(&eagle, face, cant, GILT);
        crest(f, face, 5.05, cant);
        for e in [-0.45, 0.45] {
            let p = dir(cant + 90.0) * e;
            f.cone([x + p.x, z + p.y], 0.12, 5.35, 0.45, 6, GILT);
        }
        // Urns either side of a shield beside the name panel, and the
        // scroll they step down by.
        for u in [2.25, 2.95] {
            let p = [at(side * u, OUT - 0.1)];
            f.columns(&p, 0.24, MARQUEE - 0.1, 5.85, BRONZE);
            f.cone(p[0], 0.15, 5.85, 0.35, 6, GILT);
        }
        let shield = on(side * 2.6, 0.0, OUT + 0.02);
        f.upright(
            &oblong(0.6, [MARQUEE - 0.1, 5.7]),
            on(side * 2.6, 0.0, OUT - 0.1),
            FRONT,
            0.1,
            BRONZE,
        );
        crest(f, shield, 5.4, FRONT);
        let s = -side;
        let scroll = [[0.0, 0.0], [s * 0.75, 0.0], [s * 0.4, 0.25], [0.0, 0.6]];
        let foot = on(side * 3.05, MARQUEE - 0.02, OUT - 0.1);
        f.upright(&scroll, foot, FRONT, 0.1, BRONZE);
    }
}

/// A shield of red, gold and blue, its middle `y` m up over `foot`.
fn crest(f: &mut super::kit::Shapes, foot: [f64; 3], y: f64, facing: f64) {
    let at = [foot[0], y, foot[2]];
    f.pane(&oblong(0.32, [0.08, 0.28]), at, facing, RED);
    f.pane(&oblong(0.32, [-0.04, 0.08]), at, facing, GILT);
    let point = [[-0.16, -0.04], [-0.1, -0.26], [0.1, -0.26], [0.16, -0.04]];
    f.pane(&point, at, facing, BLUE);
}

/// The sign at the south edge of the front: the name down both faces of a
/// green blade, a stepped bronze edge toward the street, a poppy at every
/// step, a crown of them on top and the THEATRE box at the foot. It is
/// what the theatre is known by from down the street.
fn sign(kit: &mut Kit) {
    const MIDDLE: f64 = 3.65;
    const FOOT: f64 = 8.2;
    const HEAD: f64 = 19.4;
    const NAME: &str = "CALIFORNIA";
    let across = |half: f64| [MIDDLE - half, MIDDLE + half];
    let step = (HEAD - FOOT) / NAME.len() as f64;
    let s = &mut kit.signature;
    s.extrude(&block(across(0.25), [0.4, 2.0]), FOOT, HEAD, GREEN, BRONZE);
    s.extrude(
        &block(across(0.36), [1.95, 2.4]),
        FOOT,
        HEAD + 0.5,
        BRONZE,
        BRONZE,
    );
    // Poppies stand on both edges, seen from up and down the street.
    let bloom = |r: f64| {
        [
            [-r, 0.0],
            [-0.4 * r, -r],
            [r, -0.5 * r],
            [r, 0.6 * r],
            [-0.3 * r, r],
        ]
    };
    for k in 0..=NAME.len() {
        let y = FOOT + step * k as f64;
        let ledge = block(across(0.42), [1.95, 2.6]);
        s.extrude(&ledge, y - 0.12, y + 0.12, BRONZE, BRONZE);
        for v in [0.4, 2.1] {
            s.upright(&bloom(0.2), on(MIDDLE, y + 0.3, v), ALONG, 0.66, POPPY);
        }
    }
    for (k, c) in NAME.chars().rev().enumerate() {
        let y = FOOT + step * (k as f64 + 0.5) - 0.45;
        for (facing, out) in [(ALONG, 0.27), (ALONG + 180.0, -0.27)] {
            let foot = on(MIDDLE + out, y, 1.2);
            s.weighted_letters(foot, facing, &c.to_string(), 0.9, 0.17, LETTERS);
        }
    }
    s.extrude(
        &block(across(0.3), [0.7, 2.4]),
        HEAD,
        HEAD + 0.5,
        BOARD,
        BOARD,
    );
    for (v, y, r, finish) in [
        (1.0, 0.75, 0.42, POPPY),
        (1.6, 1.0, 0.36, BLUE),
        (2.1, 1.05, 0.42, POPPY),
    ] {
        s.upright(&bloom(r), on(MIDDLE, HEAD + y, v), ALONG, 0.6, finish);
    }
    let foot = block(across(0.5), [0.2, 2.75]);
    s.extrude(&foot, 7.35, FOOT - 0.1, BRONZE, BRONZE);
    s.extrude(&block(across(0.34), [0.5, 2.5]), 7.05, 7.35, BRONZE, BRONZE);
    for (facing, out) in [(ALONG, 0.52), (ALONG + 180.0, -0.52)] {
        let foot = on(MIDDLE + out, 7.5, 1.45);
        s.letters(foot, facing, "THEATRE", 0.42, LETTERS);
    }

    // What holds it: arms to the wall and to a post on the roof.
    let f = &mut kit.fine;
    f.bar(
        on(MIDDLE, PARAPET - 0.5, -1.0),
        on(MIDDLE, 17.4, -1.0),
        0.3,
        WHITE,
    );
    for y in [15.2, 17.2] {
        f.bar(on(MIDDLE, y, -1.0), on(MIDDLE, y, 0.45), 0.2, WHITE);
    }
    for y in [8.8, 11.0] {
        f.bar(on(MIDDLE, y, -0.1), on(MIDDLE, y, 0.45), 0.25, BRONZE);
    }
}

/// The limestone wing of 2004: a blank wall lettered with the address,
/// then five deep openings with bronze grilles.
fn wing(kit: &mut Kit) {
    const TOP: f64 = 4.55;
    const NORTH: f64 = -23.0;
    let whole = block([NORTH, -HALF], [-4.4, 0.0]);
    kit.solid(&whole);
    let b = &mut kit.body;
    b.extrude(
        &block([NORTH, -HALF], [-4.4, -0.7]),
        0.0,
        TOP,
        LIMESTONE,
        ROOF,
    );
    b.extrude(
        &block([NORTH, -HALF], [-0.8, 0.0]),
        3.1,
        TOP,
        LIMESTONE,
        LIMESTONE,
    );
    b.extrude(
        &block([-11.1, -HALF], [-0.8, 0.0]),
        0.0,
        3.2,
        LIMESTONE,
        LIMESTONE,
    );
    for k in 0..5 {
        let u = -13.05 - 2.4 * f64::from(k);
        let pier = block([(u - 0.45).max(NORTH), u + 0.45], [-0.8, 0.0]);
        b.extrude(&pier, 0.0, 3.2, LIMESTONE, LIMESTONE);
        let f = &mut kit.fine;
        let middle = u + 1.2;
        let back = on(middle, 0.0, -0.66);
        f.pane(&oblong(1.5, [0.0, 3.1]), back, FRONT, LOBBY);
        let mut grille = vec![[[-0.75, 1.0], [0.75, 1.0]], [[-0.75, 2.3], [0.75, 2.3]]];
        grille.extend([-0.7, -0.35, 0.0, 0.35, 0.7].map(|x| [[x, 0.0], [x, 3.1]]));
        let bronze = ink(0x6A5738, 0x20262B);
        f.strokes(on(middle, 0.0, -0.62), FRONT, &grille, 0.09, bronze);
        f.door_drawn(on(middle, 0.0, -0.66), FRONT, 1.5);
    }
    let cut = ink(0x8C7B66, 0xDAC8B2);
    for (text, y, size) in [
        ("345", 2.0, 0.26),
        ("CALIFORNIA", 1.65, 0.2),
        ("THEATRE", 1.35, 0.2),
    ] {
        kit.fine.letters(on(-6.6, y, 0.02), FRONT, text, size, cut);
    }
}

/// The storefront of the 1920s to the south: a tan front under a corbelled
/// cornice, a band of leaded glass and shop windows.
fn storefront(kit: &mut Kit) {
    const SPAN: [f64; 2] = [HALF, 13.6];
    let middle = (SPAN[0] + SPAN[1]) / 2.0;
    let whole = block(SPAN, [-30.6, 0.0]);
    kit.solid(&whole);
    kit.body.extrude(&whole, 0.0, 5.55, TAN, ROOF);
    let cornice = block(SPAN, [-0.5, 0.3]);
    kit.body.extrude(&cornice, 5.45, 5.85, UMBER, TAN);
    let f = &mut kit.fine;
    for k in 0..12 {
        let u = SPAN[0] + 0.45 + 0.725 * f64::from(k);
        let corbel = block([u - 0.12, u + 0.12], [-0.1, 0.22]);
        f.extrude(&corbel, 5.05, 5.5, TAN, TAN);
    }
    f.pane(
        &oblong(8.8, [5.05, 5.45]),
        on(middle, 0.0, 0.03),
        FRONT,
        UMBER,
    );
    let leaded = Finish::Paint(0x3F4470, 0.3, 0.2);
    f.pane(
        &oblong(7.6, [3.35, 4.2]),
        on(middle, 0.0, 0.03),
        FRONT,
        leaded,
    );
    let mut leads = vec![[[-3.8, 3.78], [3.8, 3.78]]];
    leads.extend((0..=12).map(|k| {
        let x = -3.8 + 7.6 / 12.0 * f64::from(k);
        [[x, 3.35], [x, 4.2]]
    }));
    f.strokes(
        on(middle, 0.0, 0.05),
        FRONT,
        &leads,
        0.07,
        ink(0x8A5A3C, 0x3F4470),
    );
    for u in [-2.55, 2.55] {
        f.pane(
            &oblong(2.5, [0.55, 3.1]),
            on(middle + u, 0.0, 0.03),
            FRONT,
            SHOP,
        );
    }
    let door = on(middle, 0.0, 0.03);
    f.doors(door, FRONT, [1.7, 2.6], [MAHOGANY, SHOP]);
}

/// The lobby, the foyer, the auditorium and the stage house, and the back
/// running through to its own front on Market Street.
fn behind(kit: &mut Kit) {
    let parts: [(&[[f64; 2]], f64, Finish); 8] = [
        (&LOBBIES, 10.5, STUCCO),
        (&COURT, 3.4, STUCCO),
        (&AUDITORIUM, 16.3, STUCCO),
        (&STAGE, 29.3, CONCRETE),
        (&BACKSTAGE, 13.7, STUCCO),
        (&FLUE, 17.5, CONCRETE),
        (&MARKET_FRONT, 15.9, LIMESTONE),
        (&STORE, 5.55, STUCCO),
    ];
    for (outline, top, walls) in parts {
        let outline = plan(outline);
        kit.body.extrude(&outline, 0.0, top, walls, ROOF);
        kit.solid(&outline);
    }
}

/// The three low buildings at San Salvador Street.
fn corner(kit: &mut Kit) {
    let parts: [(&[[f64; 2]], u8); 3] = [(&NEAR, 170), (&FAR, 239), (&REAR, 131)];
    for (outline, look) in parts {
        let outline = plan(outline);
        let walls = Finish::Windows {
            kind: Kind::Shop,
            look,
            floor: 3.25,
            ground: 4.5,
        };
        kit.body.extrude(&outline, 0.0, 11.0, walls, ROOF);
        kit.solid(&outline);
    }
}

// Outlines from OpenStreetMap, in meters down 1st Street and toward it.

/// Ways 995947752 and 995947756.
const LOBBIES: [[f64; 2]; 6] = [
    [-23.1, -37.3],
    [-23.1, -20.4],
    [-4.4, -20.4],
    [-4.4, -9.9],
    [4.5, -9.9],
    [4.5, -37.5],
];
/// Way 995947758, the low court behind the wing.
const COURT: [[f64; 2]; 4] = [[-10.8, -20.4], [-10.8, -4.4], [-4.7, -4.4], [-4.7, -20.4]];
/// Way 995947751.
const AUDITORIUM: [[f64; 2]; 8] = [
    [-31.5, -44.9],
    [-23.0, -44.9],
    [-23.0, -37.3],
    [4.6, -37.3],
    [4.6, -70.7],
    [-3.1, -70.7],
    [-3.1, -66.4],
    [-31.5, -66.4],
];
/// Way 995947753.
const STAGE: [[f64; 2]; 4] = [
    [-44.2, -73.8],
    [-44.2, -43.0],
    [-31.5, -43.0],
    [-31.5, -73.8],
];
/// Relation 13363038.
const BACKSTAGE: [[f64; 2]; 10] = [
    [-31.5, -73.8],
    [-31.5, -66.4],
    [-3.1, -66.4],
    [-3.1, -70.7],
    [4.6, -70.7],
    [4.7, -84.4],
    [-1.5, -84.8],
    [-2.9, -87.0],
    [-20.9, -91.3],
    [-24.5, -76.5],
];
/// Way 995947757.
const FLUE: [[f64; 2]; 4] = [
    [-27.8, -74.1],
    [-27.8, -70.1],
    [-20.4, -70.1],
    [-20.4, -74.1],
];
/// Way 995947759, with the strip between it and the stage.
const MARKET_FRONT: [[f64; 2]; 6] = [
    [-41.8, -73.8],
    [-31.5, -73.8],
    [-24.5, -76.5],
    [-20.9, -91.3],
    [-36.7, -95.0],
    [-40.3, -80.2],
];
/// The gap between the storefront, the auditorium and the podium south of
/// them.
const STORE: [[f64; 2]; 4] = [[4.6, -60.6], [4.6, -30.6], [13.6, -30.6], [13.6, -43.6]];
/// Ways 165327333, 165327334 and 165327336.
const NEAR: [[f64; 2]; 4] = [[46.6, -38.4], [46.6, 0.2], [67.6, 0.2], [67.6, -38.4]];
const FAR: [[f64; 2]; 4] = [[77.8, -31.6], [77.8, 0.4], [89.2, 0.4], [89.2, -31.6]];
const REAR: [[f64; 2]; 6] = [
    [67.6, -42.2],
    [67.6, -1.4],
    [77.8, -1.4],
    [77.8, -31.6],
    [88.5, -31.6],
    [88.5, -42.2],
];
