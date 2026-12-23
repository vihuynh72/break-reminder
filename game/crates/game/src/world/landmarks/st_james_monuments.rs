//! The two monuments that stand in St. James Park. President McKinley in
//! bronze on a tall granite pedestal (1902), up five steps from the lawn
//! before North 1st Street, a cannon and a heap of bronze emblems at his
//! feet. And by North 3rd Street General Henry Morris Naglee's: a slab of
//! buff stone with his likeness in bronze, a stone bench either side.
//!
//! Sources: both places are OpenStreetMap's (© OpenStreetMap contributors,
//! ODbL), moved to the middle of what the 2020 USGS lidar survey of the
//! county (public domain) shows standing there; the lidar also gives the
//! steps' spread, the pedestal's 3.4 m, the slab's 3.7 m and the benches'
//! 1.4 m. The rest is measured on photographs on Wikimedia Commons ("USA-San
//! Jose-William McKinley Statue-1.jpg", "Henry Morris Naglee Memorial - San
//! Jose, CA - DSC03854.JPG"), for shape and color only.

use super::kit::{Finish, Kit, Shapes};
use super::st_james_square::{across, at, block, lay, oblong, relief, up};
use super::st_james_square::{SOUTH, WEST};
use super::Landmark;

pub const MCKINLEY: Landmark = Landmark {
    name: "McKinley Monument",
    at: (37.3386886, -121.8920991),
    replaces: &[],
    bounds: [[-5.6, -1.5, -5.6], [5.6, 6.6, 5.6]],
    build: mckinley,
};

pub const NAGLEE: Landmark = Landmark {
    name: "Naglee Memorial",
    at: (37.3383741, -121.8905266),
    replaces: &[],
    bounds: [[-4.0, -1.5, -4.0], [4.0, 4.0, 4.0]],
    build: naglee,
};

/// Pale gray granite, and the bronzes on it, nearly black with a green
/// cast.
const GRANITE: Finish = Finish::Paint(0xB9B3A8, 0.85, 0.0);
const BRONZE: Finish = Finish::Paint(0x2B3636, 0.45, 0.5);
/// The slab's buff stone and its weathered bronze.
const BUFF: Finish = Finish::Paint(0xBFB19C, 0.85, 0.0);
const PATINA: Finish = Finish::Paint(0x46554E, 0.5, 0.4);

/// The pedestal's courses from the lawn up: how wide each is and how high
/// its top, m.
const COURSES: &[[f64; 2]] = &[
    [7.7, 0.2],
    [6.9, 0.4],
    [5.65, 0.56],
    [4.9, 0.72],
    [4.15, 0.9],
    [3.35, 1.2],
    [2.95, 1.72],
    [2.6, 1.9],
    [2.25, 2.1],
    [1.95, 2.3],
    [1.8, 3.4],
];

fn mckinley(kit: &mut Kit) {
    let square = |w: f64| block([-w / 2.0, w / 2.0], [-w / 2.0, w / 2.0]);
    let b = &mut kit.body;
    let mut from = 0.0;
    for &[wide, top] in COURSES {
        b.extrude(&square(wide), from, top, GRANITE, GRANITE);
        from = top;
    }
    b.extrude(&square(1.72), 3.4, 3.52, BRONZE, BRONZE);
    // The block before the pedestal and the emblems heaped on it: a torch,
    // open books and a wreath.
    b.extrude(
        &block([-2.05, -1.4], [-0.95, 0.95]),
        0.9,
        1.45,
        GRANITE,
        GRANITE,
    );
    let books = [
        [-0.72, 1.4],
        [0.1, 1.15],
        [0.74, 1.6],
        [0.45, 2.3],
        [-0.3, 2.35],
    ];
    b.upright(&books, up(at(-1.6, 0.0), 0.0), WEST, 0.5, BRONZE);
    b.disc(up(at(-1.9, 0.0), 1.42), WEST, 0.52, 0.3, BRONZE);
    b.bar(
        up(at(-1.85, -0.35), 1.0),
        up(at(-1.6, 0.1), 2.6),
        0.2,
        BRONZE,
    );
    // The cannon, aimed up over the steps on its iron rest.
    b.bar(
        up(at(-1.95, 0.0), 1.0),
        up(at(-3.2, 0.0), 1.42),
        0.28,
        BRONZE,
    );
    b.bar(
        up(at(-2.75, 0.0), 0.5),
        up(at(-2.75, 0.0), 1.2),
        0.16,
        BRONZE,
    );
    statesman(b, 3.52);

    let f = &mut kit.fine;
    let face = at(-0.9, 0.0);
    relief(f, &oblong(1.0, [2.8, 3.05]), face, WEST, 0.04, BRONZE);
    let name = up(at(-0.95, 0.0), 2.85);
    f.weighted_letters(name, WEST, "MCKINLEY", 0.15, 0.16, GRANITE);

    kit.solid(&square(7.7));
}

/// McKinley 2.75 m tall on `base` m up, facing 1st Street: a long coat, a
/// cape hanging from his shoulders, his right hand held out and his top hat
/// in the left.
fn statesman(s: &mut Shapes, base: f64) {
    let y = |h: f64| base + h;
    // `right` m to the viewer's right, `out` m toward 1st Street.
    let on = |right: f64, out: f64, h: f64| up(across(at(-out, 0.0), WEST, right), y(h));
    for (side, step) in [(-0.17, 0.0), (0.15, 0.14)] {
        s.bar(on(side, step, 0.0), on(side * 0.9, 0.0, 0.95), 0.26, BRONZE);
        s.bar(
            on(side, step, 0.07),
            on(side, step + 0.28, 0.07),
            0.15,
            BRONZE,
        );
    }
    let coat = [
        [0.44, 0.78],
        [0.4, 1.35],
        [0.36, 1.7],
        [0.42, 2.05],
        [0.34, 2.22],
        [0.11, 2.34],
    ];
    s.turned(
        at(0.0, 0.0),
        &coat.map(|[r, h]| [r, y(h)]),
        10,
        WEST,
        BRONZE,
    );
    let head = [[0.09, 2.28], [0.16, 2.46], [0.16, 2.62], [0.0, 2.76]];
    s.turned(
        at(-0.04, 0.0),
        &head.map(|[r, h]| [r, y(h)]),
        8,
        WEST,
        BRONZE,
    );
    let cape = [[-0.36, 2.2], [0.4, 2.2], [0.6, 0.62], [-0.42, 0.62]];
    s.upright(&cape, up(at(0.3, 0.0), base), WEST, 0.26, BRONZE);
    s.bar(on(-0.38, 0.0, 2.1), on(-0.5, 0.1, 1.68), 0.2, BRONZE);
    s.bar(on(-0.5, 0.1, 1.72), on(-0.52, 0.5, 1.62), 0.17, BRONZE);
    s.bar(on(0.4, 0.0, 2.1), on(0.56, 0.05, 1.7), 0.2, BRONZE);
    s.bar(on(0.56, 0.05, 1.68), on(0.76, 0.2, 1.8), 0.26, BRONZE);
}

fn naglee(kit: &mut Kit) {
    let b = &mut kit.body;
    // The terrace before it, a step down to the walk.
    b.extrude(&block([-2.7, 2.7], [-2.6, 0.4]), 0.0, 0.17, BUFF, BUFF);
    b.extrude(&block([-2.7, 2.7], [-2.2, 0.4]), 0.17, 0.34, BUFF, BUFF);
    // The slab on its lower block, a ledge under the bronze and a cap.
    b.extrude(&block([-0.8, 0.8], [-0.5, 0.4]), 0.34, 1.85, BUFF, BUFF);
    b.extrude(&block([-0.72, 0.72], [-0.42, 0.34]), 1.85, 3.58, BUFF, BUFF);
    b.extrude(&block([-0.82, 0.82], [-0.52, 0.42]), 3.58, 3.72, BUFF, BUFF);
    b.extrude(
        &block([-0.55, 0.55], [-0.52, -0.42]),
        1.87,
        1.95,
        BUFF,
        BUFF,
    );
    // A bench either side, its back and the pier at its end.
    for side in [-1.0, 1.0] {
        let span = |a: f64, b: f64| if side < 0.0 { [-b, -a] } else { [a, b] };
        b.extrude(&block(span(0.8, 2.2), [0.1, 0.4]), 0.34, 1.38, BUFF, BUFF);
        b.extrude(&block(span(0.8, 2.2), [-0.42, 0.1]), 0.34, 0.8, BUFF, BUFF);
        b.extrude(&block(span(2.2, 2.65), [-0.6, 0.4]), 0.34, 1.42, BUFF, BUFF);
    }
    let f = &mut kit.fine;
    let face = at(0.0, -0.42);
    lay(f, &oblong(0.88, [1.98, 3.36]), face, SOUTH, 0.02, PATINA);
    // Naglee to the knees, standing out of the bronze.
    let likeness = [
        [-0.2, 2.02],
        [0.2, 2.02],
        [0.27, 2.75],
        [0.12, 2.92],
        [0.11, 3.18],
        [-0.11, 3.18],
        [-0.12, 2.92],
        [-0.27, 2.75],
    ];
    relief(f, &likeness, face, SOUTH, 0.1, PATINA);
    let name = up(at(0.0, -0.515), 1.6);
    f.letters(name, SOUTH, "HENRY MORRIS NAGLEE", 0.1, PATINA);

    kit.solid(&block([-2.7, 2.7], [-0.6, 0.4]));
}
