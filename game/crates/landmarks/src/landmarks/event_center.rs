//! The Event Center of San José State University (1989), the 5,000-seat
//! arena at the crossing of Paseo de César Chávez and Paseo de San Carlos:
//! a sand-coloured stucco block on a terracotta base, its upper storey a
//! band of dark triangular openings between light struts whose ends fall
//! away at 45 degrees, and on its west side low wings under red clay tile,
//! one lettered "SPORT CLUB", round a court where a wide stair climbs
//! under a beam lettered "ARENA ENTRANCE" in sky blue beside a square
//! pylon with a small metal pyramid on top.
//!
//! Sources: the outlines and heights of the arena (17.3 m) and its wings
//! (5.9, 4.4 and 8.5 m) are OpenStreetMap's (way 25774723 and its parts,
//! ways 973338152, 973338156, 973338157, 973338160, 973338162, 973338163
//! and 791962165; © OpenStreetMap contributors, ODbL), simplified to half
//! a meter and squared to the campus grid. Wikipedia's "Provident Credit
//! Union Event Center" gives the date and the seats. The rest is by eye
//! from photographs on Wikimedia Commons ("Event Center (San José State
//! University) - DSC03932.JPG", "SJSU Event Center.jpg", and for the
//! lamps along the paseo "Sjsu View FROM EC.JPG"), for shape and colour
//! only.

use super::kit::{dir, rect, Finish, Kit, Room, Shapes};
use super::trim::{bands, bold};
use super::{Landmark, Replace};

pub const EVENT_CENTER: Landmark = Landmark {
    name: "Event Center",
    // The middle of the map's outline, in the arena.
    at: (37.335204, -121.880119),
    replaces: &[Replace::Named("Event Center")],
    bounds: [[-82.0, -1.5, -77.0], [89.0, 22.0, 66.0]],
    build,
};

/// Sand-coloured stucco, painted cooler than it is because the sun warms
/// it toward cream.
const SAND: Finish = Finish::Stucco(0xCDBB9C);
/// The muted brick-salmon base and the wings' walls, pinker than they
/// look because the sun here warms them toward orange.
const TERRA: Finish = Finish::Stucco(0xA87F74);
const TILE: Finish = Finish::Tile(0xB8603F);
/// The arena's own walls, scored into panels.
/// Their scored joints are wide, as stucco reveals are, to read along the
/// paseo.
const TERRA_PANELS: Finish = Finish::Panels {
    rgb: 0xA87F74,
    size: [3.0, 1.75],
    joint: 0.04,
    tone: 0.3,
};
const SAND_PANELS: Finish = Finish::Panels {
    rgb: 0xCDBB9C,
    size: [3.0, 1.75],
    joint: 0.04,
    tone: 0.25,
};
/// The dark openings in the truss band.
const OPENING: Finish = Finish::Paint(0x3A3632, 0.9, 0.0);
/// The sky-blue letters and the pylon's metal cap.
const BLUE: Finish = Finish::Paint(0x4F9BE0, 0.5, 0.0);
const METAL: Finish = Finish::Paint(0x9A9C9A, 0.4, 0.6);
/// The drum lamps' darker grey metal.
const DRUM: Finish = Finish::Paint(0x6A6C6A, 0.45, 0.5);
/// The stair's terracotta treads.
const STEPS: Finish = Finish::Paint(0xB0877D, 0.85, 0.0);
/// The medallion's green tile, the window frames, and the windows' glass
/// onto the sport club's gym.
const GREEN: Finish = Finish::Paint(0x4E8C6A, 0.4, 0.0);
const WHITE: Finish = Finish::Paint(0xEEEDE8, 0.6, 0.0);
/// The exit doors' dark steel and its frames, and the vents' louvres.
const STEEL_DOOR: Finish = Finish::Paint(0x6A4A3C, 0.6, 0.3);
const STEEL: Finish = Finish::Paint(0x4A3C34, 0.6, 0.3);
const LOUVRE: Finish = Finish::Slats(0xB8A88C, 0.7, 0.1);
const GLASS: Finish = Finish::Glass {
    room: Room::Gym,
    tint: 0x2E363A,
    floor: 5.0,
    ground: 5.0,
};
const ROOF: Finish = Finish::Deck(1);

/// The bearing of the campus grid, along San Fernando Street.
const GRID: f64 = 59.1;

/// The arena: its outline, the top of its terracotta base and of its lower
/// walls, and its top.
const ARENA: [[f64; 2]; 13] = [
    [-24.6, -18.7],
    [-11.3, -31.8],
    [-7.0, -31.8],
    [-7.0, -38.0],
    [71.0, -38.0],
    [71.0, -25.3],
    [75.0, -25.3],
    [75.0, 18.2],
    [70.8, 18.2],
    [70.8, 31.8],
    [-7.0, 31.8],
    [-12.1, 24.5],
    [-24.7, 12.7],
];
const BASE: f64 = 3.5;
const PODIUM: f64 = 9.0;
const TOP: f64 = 17.3;
/// The upper storey over `UPPER` [u, v], each [from, to].
const UPPER: [[f64; 2]; 2] = [[-10.0, 68.0], [-32.0, 26.0]];
/// The truss band: its foot and head, a triangle's width and the spacing.
const BAND: [f64; 2] = [11.2, 15.6];
const TRIANGLE: [f64; 2] = [3.6, 2.2];

/// A point `u` m along the grid (east-north-east) and `v` m across it
/// (south-south-east) from the landmark's point.
fn g([u, v]: [f64; 2]) -> [f64; 2] {
    (dir(GRID) * u + dir(GRID + 90.0) * v).to_array()
}

fn map(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&p| g(p)).collect()
}

/// The rectangle over `u` and `v`, each [from, to].
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        g([(u0 + u1) / 2.0, (v0 + v1) / 2.0]),
        [u1 - u0, v1 - v0],
        GRID,
    )
}

fn build(kit: &mut Kit) {
    arena(kit);
    wings(kit);
    entrance(kit);
    exits(kit);
}

/// The arena's flanks on Paseo de San Carlos and the 9th Street Plaza: a
/// sand coping over the terracotta base, pairs of steel exit doors under
/// concrete hoods along it, louvred vents high in the wall over them, and
/// on the paseo a row of big grey drum lamps on the wall between them.
fn exits(kit: &mut Kit) {
    bands(
        &mut kit.fine,
        &map(&ARENA),
        [BASE - 0.15, BASE + 0.1],
        0.24,
        -0.12,
        SAND,
    );
    for (u, v, facing, vent) in [
        (4.0, 31.8, GRID + 90.0, true),
        (22.0, 31.8, GRID + 90.0, false),
        (40.0, 31.8, GRID + 90.0, true),
        (58.0, 31.8, GRID + 90.0, false),
        (75.0, -2.0, GRID, true),
        (75.0, 12.0, GRID, false),
    ] {
        let out = dir(facing);
        let at = |d: f64| {
            let [x, z] = g([u, v]);
            [x + out.x * d, z + out.y * d]
        };
        let [x, z] = at(0.06);
        kit.fine
            .doors([x, 0.0, z], facing, [1.8, 2.3], [STEEL, STEEL_DOOR]);
        let hood = rect(at(0.3), [0.6, 2.6], facing);
        kit.fine.extrude(&hood, 2.55, 2.75, SAND, SAND);
        if vent {
            let [x, z] = at(0.04);
            let panel = [[-1.6, 0.0], [1.6, 0.0], [1.6, 1.2], [-1.6, 1.2]];
            kit.fine.upright(&panel, [x, 6.2, z], facing, 0.08, LOUVRE);
        }
    }
    // On the paseo, big grey drum lamps on the wall every 4.5 m between
    // the exits.
    let lamps: Vec<[f64; 2]> = [4.0, 22.0, 40.0, 58.0]
        .iter()
        .flat_map(|&door| [door - 4.5, door + 4.5, door + 9.0])
        .filter(|&u| u < ARENA[9][0] - 1.0)
        .map(|u| g([u, ARENA[10][1] + 0.3]))
        .collect();
    kit.fine.columns(&lamps, 0.56, 1.9, 3.35, DRUM);
}

/// The arena: its base and lower walls, the upper storey with its ends
/// falling away, the truss band round it and the plant on the roof.
fn arena(kit: &mut Kit) {
    let outline = map(&ARENA);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, BASE, TERRA_PANELS, ROOF);
    b.extrude(&outline, BASE, PODIUM, SAND_PANELS, ROOF);
    kit.solid(&outline);
    // The east annex.
    for (v, top) in [([-9.6, 13.0], 6.0), ([13.0, 21.0], 3.9)] {
        let annex = block([74.5, 81.6], v);
        kit.body.extrude(&annex, 0.0, top, TERRA, ROOF);
        kit.solid(&annex);
    }

    // The upper storey: two prisms crossing, each a trapezoid standing on
    // the lower walls, so every face is upright with its ends falling away.
    let [[u0, u1], [v0, v1]] = UPPER;
    let rise = TOP - PODIUM;
    let middle = g([(u0 + u1) / 2.0, (v0 + v1) / 2.0]);
    let at = [middle[0], PODIUM, middle[1]];
    for (length, depth, facing) in [
        (u1 - u0, v1 - v0, GRID + 90.0),
        (v1 - v0, u1 - u0, GRID + 180.0),
    ] {
        let half = length / 2.0;
        let profile = [
            [-half, 0.0],
            [half, 0.0],
            [half - rise, rise],
            [-half + rise, rise],
        ];
        kit.body.upright(&profile, at, facing, depth, SAND);
    }
    for u in [8.0, 46.0] {
        kit.body.extrude(
            &block([u - 4.0, u + 4.0], [-7.0, 1.0]),
            TOP,
            20.8,
            SAND,
            ROOF,
        );
    }

    // The truss band on each face, where the face stands tall enough.
    let f = &mut kit.fine;
    for (from, to, at, along_u, facing) in [
        (u0, u1, v0, true, GRID - 90.0),
        (u0, u1, v1, true, GRID + 90.0),
        (v0, v1, u0, false, GRID + 180.0),
        (v0, v1, u1, false, GRID),
    ] {
        band(f, [from, to], at, along_u, facing);
    }
}

/// Dark triangles, pointing up and down by turns, across a face of the
/// upper storey from `from` to `to` at `at` across it.
fn band(s: &mut Shapes, [from, to]: [f64; 2], at: f64, along_u: bool, facing: f64) {
    let [foot, head] = BAND;
    let [width, spacing] = TRIANGLE;
    // The face's top falls a meter for every meter from its ends.
    let start = from + (head + 0.4 - PODIUM);
    let end = to - (head + 0.4 - PODIUM);
    let n = ((end - start - width) / spacing).floor() as usize;
    let first = (start + end) / 2.0 - spacing * n as f64 / 2.0;
    let out = dir(facing) * 0.05;
    let tall = head - foot;
    for k in 0..=n {
        let along = first + spacing * k as f64;
        let [x, z] = if along_u {
            g([along, at])
        } else {
            g([at, along])
        };
        let outline = if k % 2 == 0 {
            [[-width / 2.0, 0.0], [width / 2.0, 0.0], [0.0, tall]]
        } else {
            [[-width / 2.0, tall], [0.0, 0.0], [width / 2.0, tall]]
        };
        s.upright(
            &outline,
            [x + out.x, foot, z + out.y],
            facing,
            0.12,
            OPENING,
        );
    }
}

/// The west wings under red tile, the taller link between them and the
/// pieces filling the arena's cut corners.
fn wings(kit: &mut Kit) {
    // The north wing and the sport club, each under a hipped roof.
    for (u, v, [eave, ridge]) in [
        ([-69.6, -31.0], [-31.8, -18.4], [3.4, 4.4]),
        ([-69.8, -24.7], [15.3, 32.0], [4.4, 5.9]),
    ] {
        let walls = block(u, v);
        let b = &mut kit.body;
        b.extrude(&walls, 0.0, eave - 1.0, TERRA, ROOF);
        b.extrude(&walls, eave - 1.0, eave, SAND, ROOF);
        let size = [u[1] - u[0] + 1.2, v[1] - v[0] + 1.2];
        let middle = g([(u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0]);
        b.roof(middle, size, GRID, [eave, ridge], true, [TILE, SAND]);
        kit.solid(&walls);
    }
    // The link, and the tiled pieces against the arena's west face and its
    // cut corners.
    let pieces: [(&[[f64; 2]], f64, Finish); 4] = [
        (
            &[[-37.7, -19.6], [-30.9, -19.6], [-30.9, 15.3], [-37.7, 15.3]],
            8.5,
            ROOF,
        ),
        (
            &[
                [-31.0, -31.8],
                [-11.3, -31.8],
                [-24.6, -18.7],
                [-31.0, -18.7],
            ],
            5.9,
            TILE,
        ),
        (
            &[[-30.9, -18.7], [-24.6, -18.7], [-24.7, 12.7], [-30.9, 15.3]],
            5.9,
            TILE,
        ),
        (
            &[[-24.7, 12.7], [-12.1, 24.5], [-7.0, 31.8], [-24.7, 31.8]],
            5.9,
            TILE,
        ),
    ];
    for (outline, top, roof) in pieces {
        let outline = map(outline);
        let walls = if top > 8.0 { SAND } else { TERRA };
        kit.body.extrude(&outline, 0.0, top, walls, roof);
        kit.solid(&outline);
    }
    // "SPORT CLUB" on the sport club's fascia, facing the court clear of
    // the pylon, and white-framed windows under it.
    let [x, z] = g([-64.5, 15.3 - 0.03]);
    bold(
        &mut kit.fine,
        [x, 3.55, z],
        GRID - 90.0,
        "SPORT CLUB",
        0.7,
        BLUE,
    );
    for u in [-67.0, -63.0, -53.0, -49.0] {
        window(&mut kit.fine, g([u, 15.3]), GRID - 90.0);
    }
}

/// The court's stair up to the concourse, the beam lettered over its foot,
/// the terracotta wall on its north side and the pylon on its south.
fn entrance(kit: &mut Kit) {
    const STAIR: [f64; 2] = [-8.0, 12.0];
    const FOOT: f64 = -57.0;
    const HEAD: f64 = -44.3;
    const RISE: f64 = 3.6;
    let steps = 20;
    let run = (HEAD - FOOT) / steps as f64;
    for k in 0..steps {
        let u = FOOT + run * k as f64;
        let tread = block([u, HEAD], STAIR);
        kit.body.extrude(
            &tread,
            RISE * k as f64 / steps as f64,
            RISE * (k + 1) as f64 / steps as f64,
            STEPS,
            STEPS,
        );
    }
    // The concourse the stair reaches, against the link.
    let landing = block([HEAD, -37.7], STAIR);
    kit.body.extrude(&landing, 0.0, RISE, STEPS, STEPS);
    kit.solid(&block([FOOT, -37.7], STAIR));

    let b = &mut kit.body;
    // The wall on the north side, and the beam from it to the pylon.
    let wall = block([FOOT - 1.0, HEAD], [STAIR[0] - 1.0, STAIR[0]]);
    b.extrude(&wall, 0.0, 7.4, TERRA, SAND);
    let beam = block([FOOT - 1.0, FOOT + 0.6], [STAIR[0], STAIR[1] + 0.4]);
    b.extrude(&beam, 4.8, 7.4, SAND, SAND);
    let pylon = block([FOOT - 1.4, FOOT + 1.4], [STAIR[1] + 0.4, STAIR[1] + 3.2]);
    b.extrude(&pylon, 0.0, 12.6, SAND, SAND);
    kit.solid(&wall);
    kit.solid(&pylon);
    let centre = g([FOOT, STAIR[1] + 1.8]);
    let s = &mut kit.signature;
    s.cone(centre, 1.3, 12.6, 1.4, 4, METAL);

    let [x, z] = g([FOOT - 1.03, (STAIR[0] + STAIR[1]) / 2.0]);
    bold(
        &mut kit.fine,
        [x, 5.5, z],
        GRID + 180.0,
        "ARENA ENTRANCE",
        1.0,
        BLUE,
    );

    // Handrails dividing the stair, with posts at the foot, middle and
    // head, and running on over the landing.
    let f = &mut kit.fine;
    let rail = |u: f64, v: f64, y: f64| {
        let [x, z] = g([u, v]);
        [x, y, z]
    };
    for v in [-3.0, 2.0, 7.0] {
        let foot = rail(FOOT + 0.3, v, RISE * 0.3 / (HEAD - FOOT) + 0.95);
        let head = rail(HEAD, v, RISE + 0.95);
        f.bar(foot, head, 0.06, METAL);
        f.bar(head, rail(HEAD + 1.2, v, RISE + 0.95), 0.06, METAL);
        for t in [0.0, 0.5, 1.0] {
            let u = FOOT + 0.3 + (HEAD - FOOT - 0.3) * t;
            let y = RISE * (u - FOOT) / (HEAD - FOOT);
            f.bar(rail(u, v, y), rail(u, v, y + 0.95), 0.06, METAL);
        }
    }

    // The tile medallion on the link over the landing: a red ring round
    // stepped diamonds of red and green.
    let [x, z] = g([-37.7 - 0.05, 11.0]);
    let f = &mut kit.fine;
    f.disc([x, 6.9, z], GRID + 180.0, 1.4, 0.1, TERRA);
    let out = dir(GRID + 180.0);
    for (k, (size, finish)) in [(1.6, SAND), (1.15, GREEN), (0.7, TERRA), (0.3, GREEN)]
        .into_iter()
        .enumerate()
    {
        let lift = 0.03 * (k + 1) as f64;
        let at = [x + out.x * lift, 6.9 - size, z + out.y * lift];
        let diamond = [[0.0, 0.0], [size, size], [0.0, 2.0 * size], [-size, size]];
        f.upright(&diamond, at, GRID + 180.0, 0.1, finish);
    }
}

/// A window of four panes in a white frame, its sill 1.2 m up, on the
/// face at `at` facing `facing`.
fn window(s: &mut Shapes, at: [f64; 2], facing: f64) {
    let out = dir(facing);
    let place = |d: f64| [at[0] + out.x * d, at[1] + out.y * d];
    let pane = |w: f64, h: f64| [[-w / 2.0, 0.0], [w / 2.0, 0.0], [w / 2.0, h], [-w / 2.0, h]];
    let [x, z] = place(0.0);
    s.upright(&pane(2.3, 1.7), [x, 1.05, z], facing, 0.1, WHITE);
    let [x, z] = place(0.04);
    s.upright(&pane(2.0, 1.4), [x, 1.2, z], facing, 0.1, GLASS);
    let [x, z] = place(0.08);
    s.upright(&pane(0.1, 1.4), [x, 1.2, z], facing, 0.1, WHITE);
    s.upright(&pane(2.0, 0.1), [x, 1.85, z], facing, 0.1, WHITE);
}
