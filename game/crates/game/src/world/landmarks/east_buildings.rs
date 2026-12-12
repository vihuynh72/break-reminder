//! The smaller buildings of San José State University's north-east, near
//! South 10th Street: the Student Health Center on Paseo de San Carlos, the
//! brick cogeneration plant, the corporation yard at San Fernando Street,
//! the Associated Students House, the service building, the cash machines'
//! kiosk and the sheds among them. Plain blocks of their real heights and
//! materials, with bands of windows where they have them.
//!
//! Sources: the outlines are OpenStreetMap's (ways 25774724, 25774697,
//! 25790948, 25790942, 372288906, 411543435 and 411542756; © OpenStreetMap
//! contributors, ODbL) or, for the unnamed sheds, the county's as the map
//! has them, simplified to half a meter; the heights are OpenStreetMap's,
//! the house's and the sheds' the county's. The cogeneration plant's and
//! yard's brick is OpenStreetMap's; the rest is by eye from an aerial
//! photograph on the university's pages.

use super::kit::{bearing, dir, inset, rect, Finish, Kit, Room};
use super::trim::{bands, bold, mullions};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const HEALTH_CENTER: Landmark = Landmark {
    name: "Student Health Center",
    at: (37.335698, -121.879210),
    replaces: &[Replace::Named("Student Health Center")],
    bounds: [[-16.0, -1.5, -27.0], [26.0, 21.0, 23.0]],
    build: health_center,
};

pub const COGENERATION: Landmark = Landmark {
    name: "Cogeneration Plant",
    // Toward the plant's west side: the map reads its building in the tile
    // west of x 1024 m, and a landmark draws in its point's tile.
    at: (37.336151, -121.878458),
    replaces: &[Replace::Named("San Jose Cogeneration")],
    bounds: [[-30.0, -1.5, -33.0], [46.0, 13.0, 38.0]],
    build: cogeneration,
};

pub const CORPORATION_YARD: Landmark = Landmark {
    name: "Corporation Yard",
    // Corporation Yard B.
    at: (37.338090, -121.879726),
    replaces: &[
        Replace::Named("Corporation Yard A"),
        Replace::Named("Corporation Yard B"),
        // Two sheds by San Fernando Street.
        Replace::Containing(37.338585, -121.879664),
        Replace::Containing(37.338536, -121.879828),
    ],
    bounds: [[-68.0, -1.5, -68.0], [35.0, 10.0, 38.0]],
    build: corporation_yard,
};

pub const STUDENTS_HOUSE: Landmark = Landmark {
    name: "Associated Students House",
    at: (37.337456, -121.879137),
    replaces: &[Replace::Named("Associated Students House")],
    bounds: [[-15.0, -1.5, -17.0], [14.0, 12.0, 16.0]],
    build: students_house,
};

pub const SERVICE_BUILDING: Landmark = Landmark {
    name: "Service Building",
    at: (37.337130, -121.879491),
    replaces: &[
        Replace::Named("Service Building"),
        Replace::Named("Campus ATM Center"),
        // The sheds beside them.
        Replace::Containing(37.337403, -121.879441),
        Replace::Containing(37.337322, -121.879612),
    ],
    bounds: [[-30.0, -1.5, -46.0], [17.0, 7.0, 15.0]],
    build: service_building,
};

pub const PLANT_SHED: Landmark = Landmark {
    name: "Cogeneration Plant, shed",
    at: (37.335996, -121.878009),
    replaces: &[Replace::Containing(37.335996, -121.878009)],
    bounds: [[-17.0, -1.5, -13.0], [17.0, 7.0, 13.0]],
    build: plant_shed,
};

const BUFF: Finish = Finish::Stucco(0xD6CDB8);
/// The Health Building's salmon brick, its fascia and window frames.
const SALMON: Finish = Finish::Paint(0xA8746A, 0.9, 0.0);
const CREAM: Finish = Finish::Paint(0xE6E0D0, 0.7, 0.0);
const FRAME: Finish = Finish::Paint(0xB8BCBE, 0.4, 0.6);
const BRICK: Finish = Finish::Paint(0x9C5440, 0.9, 0.0);
const TAN_BRICK: Finish = Finish::Paint(0xB89A78, 0.9, 0.0);
const WHITE: Finish = Finish::Stucco(0xE6E4DE);
/// The cash machines' dark grey fronts, their lit screens and keypads, and
/// the lettering over them.
const SCREEN: Finish = Finish::Paint(0x7FA2B8, 0.2, 0.0);
const KEYPAD: Finish = Finish::Paint(0x2A2C2E, 0.5, 0.3);
const INK: Finish = Finish::Paint(0x24385C, 0.6, 0.0);
/// The Health Building's windows' glass, onto offices.
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x2E363A,
    floor: 4.8,
    ground: 4.8,
};
/// Its entrance's glass, onto the lobby.
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2E363A,
    floor: 4.8,
    ground: 4.8,
};
/// The cogeneration plant's high windows' glass, onto the plant.
const PLANT_GLASS: Finish = Finish::Glass {
    room: Room::Service,
    tint: 0x2E363A,
    floor: 5.0,
    ground: 5.0,
};
/// The yard buildings' and the service building's windows' glass, onto
/// workshops.
const YARD_GLASS: Finish = Finish::Glass {
    room: Room::Service,
    tint: 0x2E363A,
    floor: 3.4,
    ground: 3.6,
};
/// The students' house's windows' glass, onto offices.
const HOUSE_GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x2E363A,
    floor: 3.3,
    ground: 3.3,
};
const METAL: Finish = Finish::Paint(0xA8ACAE, 0.5, 0.4);
/// Roll-up doors' slats, steel doors and louvres.
const ROLL: Finish = Finish::Slats(0xB8BCBE, 0.5, 0.4);
const STEEL: Finish = Finish::Paint(0x6A6E70, 0.5, 0.4);
const LOUVRE: Finish = Finish::Slats(0x8A8E90, 0.5, 0.4);
const SHINGLE: Finish = Finish::Roof(2);
const ROOF: Finish = Finish::Deck(7);

/// The bearing of the campus grid, along San Fernando Street.
const GRID: f64 = 59.1;

/// A point `u` m along the grid (east-north-east) and `v` m across it
/// (south-south-east) from the landmark's point.
fn g([u, v]: [f64; 2]) -> [f64; 2] {
    (dir(GRID) * u + dir(GRID + 90.0) * v).to_array()
}

fn map(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&p| g(p)).collect()
}

/// A block over `outline` to `top` with `walls`, a base course and bands
/// of `glass` windows from each of `rows`' sill to head.
fn block(
    kit: &mut Kit,
    outline: &[[f64; 2]],
    top: f64,
    [walls, glass]: [Finish; 2],
    rows: &[[f64; 2]],
) {
    kit.body.extrude(outline, 0.0, top, walls, ROOF);
    kit.solid(outline);
    bands(
        &mut kit.body,
        outline,
        [top - 0.4, top + 0.1],
        0.25,
        -0.12,
        walls,
    );
    for &row in rows {
        bands(&mut kit.body, outline, row, 0.16, 1.0, glass);
    }
}

/// Four floors of salmon brick with aluminium-framed windows in a band on
/// each, now the Health Building: its glass doors on Paseo de San Carlos
/// under a cream fascia, lettered beside them.
fn health_center(kit: &mut Kit) {
    let corners = [[-5.3, 21.9], [-5.2, -20.7], [16.0, -20.7], [15.9, 22.0]];
    let outline = map(&corners);
    let rows = [[1.2, 3.4], [6.0, 8.2], [10.8, 13.0], [15.6, 17.8]];
    block(kit, &outline, 19.4, [SALMON, GLASS], &rows);
    for k in 0..4 {
        let side = [g(corners[k]), g(corners[(k + 1) % 4])];
        for row in &rows[1..] {
            mullions(&mut kit.fine, side, *row, 1.8, FRAME);
        }
    }
    // The entrance, two pairs of doors in a glass wall under a fascia.
    let b = &mut kit.body;
    let entry = rect(g([5.3, 22.0]), [9.0, 0.3], GRID);
    b.extrude(&entry, 0.0, 3.6, LOBBY, LOBBY);
    let fascia = rect(g([5.3, 22.4]), [10.0, 1.0], GRID);
    b.extrude(&fascia, 3.6, 4.6, CREAM, CREAM);
    for u in [3.1, 7.5] {
        let [x, z] = g([u, 22.15]);
        let out = dir(GRID + 90.0) * 0.06;
        kit.fine.doors(
            [x + out.x, 0.0, z + out.y],
            GRID + 90.0,
            [2.4, 2.6],
            [FRAME, LOBBY],
        );
    }
    // On the brick between the ground floor's windows and the first
    // floor's.
    let [x, z] = g([12.6, 22.05]);
    bold(
        &mut kit.fine,
        [x, 3.8, z],
        GRID + 90.0,
        "HEALTH",
        0.42,
        FRAME,
    );
}

/// Brick walls with high windows and louvred plant on the roof; on the
/// 9th Street Plaza two roll-up doors for the plant's machines, a steel
/// door between them and louvres at each end, and a steel door and a
/// louvre on the side toward Paseo de San Carlos.
fn cogeneration(kit: &mut Kit) {
    let corners = [[-23.9, 28.8], [-23.8, -15.6], [34.7, -15.5], [34.0, 28.4]];
    let outline = map(&corners);
    block(kit, &outline, 9.9, [BRICK, PLANT_GLASS], &[[6.4, 8.4]]);
    let unit = map(&[[-6.0, 0.0], [14.0, 0.0], [14.0, 14.0], [-6.0, 14.0]]);
    kit.body.extrude(&unit, 9.9, 12.4, METAL, METAL);
    use Opening::{Louvre, Roll, Steel};
    let plaza = [Louvre, Roll, Steel, Roll, Louvre];
    service_face(kit, [corners[0], corners[1]], GRID + 180.0, &plaza);
    let south = [Steel, Louvre];
    service_face(kit, [corners[3], corners[0]], GRID + 90.0, &south);
}

/// What opens in a service building's wall.
#[derive(Clone, Copy)]
enum Opening {
    /// A roll-up door 3.6 m wide and 4 m tall under its housing.
    Roll,
    /// A painted steel door in its frame.
    Steel,
    /// A louvred vent 1.8 m wide, high in the wall.
    Louvre,
}

/// `openings` spaced evenly along the face from `a` to `b`, [u, v] (see
/// [`g`]), looking `facing`.
fn service_face(kit: &mut Kit, [a, b]: [[f64; 2]; 2], facing: f64, openings: &[Opening]) {
    let f = &mut kit.fine;
    let (a, b) = (DVec2::from(g(a)), DVec2::from(g(b)));
    let out = dir(facing);
    let n = openings.len() as f64;
    for (k, opening) in openings.iter().enumerate() {
        let at = a.lerp(b, (k as f64 + 0.5) / n);
        let slab = |width: f64, d: f64| rect((at + out * d / 2.0).to_array(), [d, width], facing);
        match opening {
            Opening::Roll => {
                f.extrude(&slab(3.6, 0.1), 0.0, 4.0, ROLL, ROLL);
                f.extrude(&slab(4.0, 0.35), 4.0, 4.5, METAL, METAL);
                f.service_door([at.x, 0.0, at.y], facing, 3.6);
            }
            Opening::Steel => {
                f.extrude(&slab(1.2, 0.08), 0.0, 2.3, FRAME, FRAME);
                f.extrude(&slab(1.0, 0.12), 0.05, 2.2, STEEL, STEEL);
                f.service_door([at.x, 0.0, at.y], facing, 1.0);
            }
            Opening::Louvre => {
                f.extrude(&slab(1.8, 0.1), 3.0, 4.2, LOUVRE, LOUVRE);
            }
        }
    }
}

/// The yard's two buildings of tan brick and its sheds.
fn corporation_yard(kit: &mut Kit) {
    let b = map(&[
        [-12.9, 1.5],
        [-7.8, 1.5],
        [-7.8, -12.2],
        [25.2, -12.2],
        [25.2, -20.5],
        [31.1, -20.5],
        [30.8, 15.5],
        [-1.1, 15.5],
        [-1.1, 18.2],
        [-21.5, 18.2],
        [-21.5, 15.4],
        [-46.4, 15.4],
        [-46.4, 1.5],
    ]);
    block(
        kit,
        &b,
        7.0,
        [TAN_BRICK, YARD_GLASS],
        &[[1.2, 3.2], [4.4, 6.0]],
    );
    // Yard A, 44 m west, measured from its own middle.
    let a: Vec<[f64; 2]> = [
        [0.3, 17.8],
        [-13.5, 17.8],
        [-13.5, -23.2],
        [3.4, -23.2],
        [3.5, -2.7],
        [9.9, -2.7],
        [9.9, 16.1],
    ]
    .iter()
    .map(|&[u, v]| g([u - 32.9, v - 29.2]))
    .collect();
    block(
        kit,
        &a,
        6.9,
        [TAN_BRICK, YARD_GLASS],
        &[[1.2, 3.2], [4.4, 6.0]],
    );
    for shed in [
        [[7.9, 9.5], [4.4, 11.5], [-7.9, -9.6], [-4.5, -11.5]].map(|[x, z]| [x + 5.5, z - 55.1]),
        [[2.4, -4.2], [4.8, 0.1], [-2.4, 4.1], [-4.8, -0.2]].map(|[x, z]| [x - 9.1, z - 49.7]),
    ] {
        block(kit, &shed, 3.3, [METAL, YARD_GLASS], &[]);
    }
}

/// A two-storey house under a shingled hipped roof.
fn students_house(kit: &mut Kit) {
    let walls = map(&[[-7.6, -13.4], [7.2, -13.4], [7.2, 11.9], [-7.6, 11.9]]);
    kit.body.extrude(&walls, 0.0, 6.6, WHITE, ROOF);
    kit.solid(&walls);
    bands(&mut kit.body, &walls, [1.0, 2.6], 0.16, 2.0, HOUSE_GLASS);
    bands(&mut kit.body, &walls, [4.0, 5.6], 0.16, 2.0, HOUSE_GLASS);
    let middle = g([-0.2, -0.75]);
    kit.body.roof(
        middle,
        [26.3, 15.8],
        GRID + 90.0,
        [6.6, 11.0],
        true,
        [SHINGLE, WHITE],
    );
}

/// One storey of buff stucco, the kiosk beside it and the sheds.
fn service_building(kit: &mut Kit) {
    let outline = map(&[
        [-12.7, 9.0],
        [-12.7, -9.0],
        [5.5, -8.9],
        [5.5, -2.0],
        [1.8, -2.0],
        [1.8, 1.9],
        [5.5, 1.9],
        [5.4, 9.1],
    ]);
    block(kit, &outline, 4.3, [BUFF, YARD_GLASS], &[[1.2, 3.0]]);
    kiosk(kit);
    // The sheds, from the landmark's point in meters east and south.
    for (shed, top) in [
        (
            [
                [-3.0, 13.8],
                [-11.7, -2.9],
                [-3.9, -7.0],
                [-5.2, -9.5],
                [3.1, -13.9],
                [11.7, 2.8],
                [3.8, 6.9],
                [5.2, 9.5],
            ]
            .map(|[x, z]| [x + 4.4, z - 30.3])
            .to_vec(),
            4.1,
        ),
        (
            [[-1.6, 3.6], [-3.9, -0.9], [1.5, -3.6], [3.8, 0.8]]
                .map(|[x, z]| [x - 10.6, z - 21.4])
                .to_vec(),
            2.8,
        ),
    ] {
        block(kit, &shed, top, [METAL, YARD_GLASS], &[]);
    }
}

/// The cash machines' kiosk, 31 m south-west of the service building,
/// measured from its own middle: buff walls on a grey base under a white
/// canopy reaching out over the plaza, a cash machine in each of its two
/// long faces with "ATM" over it, and a steel door at its back. No
/// photograph of it was found: plain, not known.
fn kiosk(kit: &mut Kit) {
    let corners = [
        [0.3, 6.7],
        [-6.4, 0.1],
        [0.3, -6.8],
        [2.9, -4.2],
        [2.9, 4.2],
    ];
    let at = |[u, v]: [f64; 2]| DVec2::from(g([u - 7.3, v - 30.2]));
    let outline: Vec<[f64; 2]> = corners.iter().map(|&p| at(p).to_array()).collect();
    kit.body.extrude(&outline, 0.0, 3.1, BUFF, ROOF);
    kit.solid(&outline);
    kit.body
        .extrude(&inset(&outline, -1.0), 3.1, 3.45, CREAM, ROOF);
    kit.fine
        .extrude(&inset(&outline, -0.04), 0.0, 0.3, METAL, METAL);
    let middle = corners.iter().map(|&p| at(p)).sum::<DVec2>() / 5.0;
    // The faces: two long ones with a machine each, and the back with the
    // door, each its two corners.
    for (k, machine) in [(0, true), (1, true), (3, false)] {
        let (a, b) = (at(corners[k]), at(corners[(k + 1) % 5]));
        let mut out = (b - a).normalize().perp();
        if out.dot((a + b) / 2.0 - middle) < 0.0 {
            out = -out;
        }
        let facing = bearing([0.0, 0.0], out.to_array());
        let on = |ahead: f64| {
            let p = (a + b) / 2.0 + out * ahead;
            [p.x, 0.0, p.y]
        };
        let f = &mut kit.fine;
        if !machine {
            f.service_doors(on(0.05), facing, [1.0, 2.2], [STEEL, STEEL]);
            continue;
        }
        f.pane(
            &rect([0.0, 1.25], [1.3, 2.1], 90.0),
            on(0.01),
            facing,
            STEEL,
        );
        f.pane(
            &rect([0.0, 1.6], [0.62, 0.48], 90.0),
            on(0.02),
            facing,
            SCREEN,
        );
        f.pane(
            &rect([0.0, 1.0], [0.6, 0.3], 90.0),
            on(0.02),
            facing,
            KEYPAD,
        );
        let [x, _, z] = on(0.02);
        bold(f, [x, 2.5, z], facing, "ATM", 0.45, INK);
    }
}

/// A metal shed.
fn plant_shed(kit: &mut Kit) {
    let outline = [[-11.0, 12.6], [-16.2, 3.9], [11.0, -12.6], [16.2, -3.9]];
    block(kit, &outline, 5.8, [METAL, YARD_GLASS], &[]);
}
