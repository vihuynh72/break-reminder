//! Los Gatos High School (W. H. Weeks, 1925), across its lawn from East
//! Main Street: a long cream front of two floors with a tall porch in the
//! middle, two round columns between broad square piers under the school's
//! name, rose-colored steps up the bank to it, and the wing of three floors
//! that closes the lawn on the east.
//!
//! Sources: the outlines are Santa Clara County's as the map has them,
//! checked against OpenStreetMap's (ways 82710819, 198098316 and 361802056;
//! © OpenStreetMap contributors, ODbL). The heights are from the USGS lidar
//! survey of 2020 (public domain). The columns, windows and colors are by
//! eye from photographs on Wikimedia Commons (category "Los Gatos High
//! School"), for shape and color only.

use super::first_street::{glass, plan, spot, Front, ROOF};
use super::kit::{Finish, Kit, Room, Shapes};
use super::la_canada::block;
use super::{Landmark, Replace};

pub const SCHOOL: Landmark = Landmark {
    name: "Los Gatos High School",
    // On the terrace before the porch.
    at: (37.222063, -121.976279),
    replaces: &[
        Replace::Containing(37.22218, -121.976275),
        Replace::Named("English Wing/Main Offices"),
    ],
    bounds: [[-38.0, -5.5, -68.0], [39.0, 14.0, 34.0]],
    build: school,
};
pub const EAST_WING: Landmark = Landmark {
    name: "Los Gatos High School, the east wing",
    at: (37.221968, -121.975655),
    replaces: &[Replace::Named("Math/World Languages Wing")],
    bounds: [[-23.0, -2.5, -28.5], [13.0, 15.0, 28.5]],
    build: east_wing,
};

const CREAM: Finish = Finish::Stucco(0xCFC5A0);
const TRIM: Finish = Finish::Paint(0xD6CDAB, 0.85, 0.0);
/// Lines cut into the plaster, and the crest along the top of the porch.
const CUT: Finish = Finish::Ink {
    rgb: 0x9E9678,
    under: 0xCFC5A0,
    rough: 0.9,
    metal: 0.0,
};
const CREST: Finish = Finish::Paint(0xBDB391, 0.9, 0.0);
const COPING: Finish = Finish::Paint(0x9C7A60, 0.85, 0.0);
const NAVY: Finish = Finish::Paint(0x262C42, 0.6, 0.0);
const ROSE: Finish = Finish::Paint(0xA08078, 0.9, 0.0);
/// The fronts of the steps.
const RISER: Finish = Finish::Paint(0x7C5C56, 0.9, 0.0);
const GRILLE: Finish = Finish::Paint(0xB49A58, 0.5, 0.3);
const LAMP: Finish = Finish::Paint(0xF4F2EA, 0.4, 0.0);
const STEEL: Finish = Finish::Paint(0xC9CCCE, 0.4, 0.5);
const CLASS: Finish = glass(Room::Classroom, 4.4, 5.2);
const HALL: Finish = glass(Room::Lobby, 4.4, 5.2);

/// The bearing of the school's front, toward the east, and the one it faces.
const ALONG: f64 = 91.7;
const SOUTH: f64 = ALONG + 90.0;
/// How far back from the point the front's wings stand, its porch, and the
/// doors at the back of that.
const WINGS: f64 = -3.0;
const PORCH: f64 = -1.8;
const BACK: f64 = -5.6;
/// Half the porch's front, and the opening between its piers.
const HALF: f64 = 8.2;
const OPEN: f64 = 4.2;
/// How far either side of its middle the blocks beside its steps reach.
const LAMPS: f64 = 6.9;
/// The porch's floor, the tops of its columns, of the wings and of itself.
const FLOOR: f64 = 0.95;
const COLUMNS: f64 = 9.0;
const TOP: f64 = 11.15;
const ATTIC: f64 = 12.3;

fn school(kit: &mut Kit) {
    // The front range, set back behind the porch.
    let range = plan(
        ALONG,
        &[
            [-33.0, WINGS],
            [-OPEN, WINGS],
            [-OPEN, BACK],
            [OPEN, BACK],
            [OPEN, WINGS],
            [32.9, WINGS],
            [32.9, -26.0],
            [-33.0, -26.0],
        ],
    );
    kit.body.extrude(&range, 0.0, TOP, CREAM, ROOF);
    // The car stops at the foot of the steps to the porch.
    let foot = PORCH + 0.4 + 6.0 * 0.38;
    kit.solid(&plan(
        ALONG,
        &[
            [-33.0, WINGS],
            [-HALF, WINGS],
            [-HALF, PORCH],
            [-LAMPS, PORCH],
            [-LAMPS, foot],
            [LAMPS, foot],
            [LAMPS, PORCH],
            [HALF, PORCH],
            [HALF, WINGS],
            [32.9, WINGS],
            [32.9, -26.0],
            [-33.0, -26.0],
        ],
    ));
    // The wing behind its east end, the corridor along the court and the
    // theatre behind its west end.
    for (u, v, top) in [
        ([13.2, 35.5], [-64.5, -26.0], 11.1),
        ([-13.0, 13.2], [-33.6, -26.0], 3.7),
        ([-31.5, -13.6], [-39.0, -26.0], 10.7),
        ([-33.0, -13.6], [-50.0, -39.0], 12.3),
    ] {
        let outline = plan(ALONG, &block(u, v));
        kit.solid(&outline);
        kit.body.extrude(&outline, 0.0, top, CREAM, ROOF);
    }
    let house = spot(ALONG, [-22.5, -32.5]);
    kit.body.roof(
        house,
        [13.0, 17.9],
        ALONG + 90.0,
        [10.7, 12.4],
        false,
        [ROOF, CREAM],
    );
    porch(kit);
    let front = Front {
        foot: spot(ALONG, [0.0, WINGS]),
        facing: SOUTH,
    };
    wings(&mut kit.fine, &front);
    // The ends that show from the drives either side.
    for (at, facing, count) in [
        ([-33.0, -14.0], ALONG + 180.0, 5),
        ([35.5, -45.0], ALONG, 8),
    ] {
        let wall = Front {
            foot: spot(ALONG, at),
            facing,
        };
        for k in 0..count {
            let u = 4.5 * (f64::from(k) - f64::from(count - 1) / 2.0);
            sashes(&mut kit.fine, &wall, u, [1.6, 1.45, 4.35]);
            sashes(&mut kit.fine, &wall, u, [1.6, 6.05, 9.1]);
        }
    }
    steps(kit);
}

/// Three sashes together, or one alone: `size` = [half its width, sill,
/// head] m, in dark steel frames over a sill.
fn sashes(f: &mut Shapes, front: &Front, u: f64, [half, sill, head]: [f64; 3]) {
    let sheet = [[-half, sill], [half, sill], [half, head], [-half, head]];
    f.pane(&sheet, front.on(u, 0.0, 0.03), front.facing, CLASS);
    let parts = if half > 1.0 { 3 } else { 1 };
    let mut bars: Vec<_> = (0..=parts)
        .map(|k| half * (2.0 * f64::from(k) / f64::from(parts) - 1.0))
        .map(|u| [[u, sill], [u, head]])
        .collect();
    let rail = sill + 0.55 * (head - sill);
    bars.extend([sill, rail, head].map(|y| [[-half, y], [half, y]]));
    f.strokes(front.on(u, 0.0, 0.06), front.facing, &bars, 0.18, NAVY);
    let by = half + 0.15;
    front.block(f, [u - by, u + by], [sill - 0.25, sill - 0.08], 0.14, TRIM);
}

/// The wings either side of the porch: two floors of dark windows by
/// threes with cut panels between them, a molding and a tiled coping.
fn wings(f: &mut Shapes, front: &Front) {
    for side in [-1.0, 1.0] {
        let span = |from: f64, to: f64| {
            if side < 0.0 {
                [-to, -from]
            } else {
                [from, to]
            }
        };
        for (u, half) in [
            (9.6, 0.45),
            (12.7, 1.6),
            (17.3, 1.6),
            (21.9, 1.6),
            (25.4, 0.45),
            (29.0, 1.6),
        ] {
            sashes(f, front, side * u, [half, 1.45, 4.35]);
            sashes(f, front, side * u, [half, 6.05, 9.1]);
            if half > 1.0 {
                let panels: Vec<_> = [-1.05, 0.0, 1.05]
                    .into_iter()
                    .flat_map(|d| {
                        let u = side * u + d;
                        let corners = [
                            [u - 0.35, 4.85],
                            [u + 0.35, 4.85],
                            [u + 0.35, 5.5],
                            [u - 0.35, 5.5],
                        ];
                        (0..4).map(move |k| [corners[k], corners[(k + 1) % 4]])
                    })
                    .collect();
                f.strokes(front.on(0.0, 0.0, 0.04), SOUTH, &panels, 0.07, CUT);
            }
        }
        let long = span(HALF, 33.0);
        front.block(f, long, [0.0, 0.8], 0.1, TRIM);
        front.block(f, long, [9.75, 10.0], 0.16, TRIM);
        front.block(f, long, [TOP - 0.05, TOP + 0.15], 0.14, COPING);
        // The end bays stand a little forward.
        front.block(f, span(24.0, 24.5), [0.0, TOP], 0.2, CREAM);
        front.block(f, span(32.4, 33.0), [0.0, TOP], 0.2, CREAM);
    }
}

/// The porch: the attic with the school's name on two broad piers and the
/// two round columns between them, the doors and windows behind, and a
/// narrow bay with a window over a window at each side.
fn porch(kit: &mut Kit) {
    let front = Front {
        foot: spot(ALONG, [0.0, PORCH]),
        facing: SOUTH,
    };
    let b = &mut kit.body;
    let deep = |u: [f64; 2]| plan(ALONG, &block(u, [WINGS - 0.5, PORCH]));
    for side in [-1.0, 1.0] {
        let (near, mid, far) = (side * OPEN, side * 6.1, side * HALF);
        let pier = [f64::min(near, mid), f64::max(near, mid)];
        let bay = [f64::min(mid, far), f64::max(mid, far)];
        b.extrude(&deep(bay), 0.0, 11.9, CREAM, ROOF);
        front.block(b, pier, [0.0, COLUMNS], 0.35, CREAM);
        front.block(b, pier, [COLUMNS - 0.55, COLUMNS], 0.5, TRIM);
    }
    let floor = plan(ALONG, &block([-OPEN, OPEN], [BACK - 0.2, PORCH]));
    b.extrude(&floor, 0.0, FLOOR, ROSE, ROSE);
    let attic = plan(ALONG, &block([-6.1, 6.1], [BACK - 0.5, PORCH]));
    b.extrude(&attic, COLUMNS, ATTIC, CREAM, ROOF);
    front.block(b, [-6.1, 6.1], [COLUMNS, 9.95], 0.35, TRIM);
    front.block(b, [-6.1, 6.1], [9.95, ATTIC], 0.2, CREAM);
    let columns = [-1.45, 1.45].map(|u| spot(ALONG, [u, PORCH - 0.35]));
    for column in columns {
        b.turned(
            column,
            &[
                [0.68, FLOOR],
                [0.68, FLOOR + 0.2],
                [0.55, FLOOR + 0.3],
                [0.46, COLUMNS - 0.5],
                [0.5, COLUMNS - 0.45],
                [0.68, COLUMNS - 0.2],
                [0.68, COLUMNS],
            ],
            14,
            SOUTH,
            TRIM,
        );
    }

    let f = &mut kit.fine;
    let name = front.on(0.0, 10.75, 0.23);
    f.weighted_letters(name, SOUTH, "LOS GATOS UNION HIGH SCHOOL", 0.5, 0.15, NAVY);
    front.block(f, [-6.25, 6.25], [ATTIC - 0.3, ATTIC], 0.34, TRIM);
    front.beat(
        f,
        [-6.2, 6.2],
        [ATTIC, ATTIC + 0.27],
        0.2,
        [0.36, 0.2],
        CREST,
    );
    for side in [-1.0, 1.0] {
        let u = side * 7.15;
        front.block(f, [u - 1.1, u + 1.1], [11.7, 11.95], 0.15, TRIM);
        front.beat(
            f,
            [u - 1.0, u + 1.0],
            [11.95, 12.2],
            0.1,
            [0.36, 0.2],
            CREST,
        );
        sashes(f, &front, u, [0.48, 1.3, 4.6]);
        sashes(f, &front, u, [0.48, 6.2, 9.3]);
    }
    // At the back of the porch.
    let back = Front {
        foot: spot(ALONG, [0.0, BACK]),
        facing: SOUTH,
    };
    for u in [-2.9, 2.9] {
        sashes(f, &back, u, [0.75, 1.75, 4.7]);
        sashes(f, &back, u, [0.75, 6.2, 8.7]);
    }
    sashes(f, &back, 0.0, [1.1, 6.2, 8.7]);
    f.doors(back.on(0.0, FLOOR, 0.1), SOUTH, [2.0, 2.4], [NAVY, HALL]);
    let grille = [[-1.0, 3.6], [1.0, 3.6], [1.0, 4.9], [-1.0, 4.9]];
    f.pane(&grille, back.on(0.0, 0.0, 0.04), SOUTH, HALL);
    let mut bars: Vec<_> = [3.7, 3.95, 4.3, 4.5, 4.8]
        .map(|y| [[-1.0, y], [1.0, y]])
        .to_vec();
    bars.extend([-0.95, -0.6, -0.15, 0.2, 0.65, 0.95].map(|u| [[u, 3.6], [u, 4.9]]));
    f.strokes(back.on(0.0, 0.0, 0.07), SOUTH, &bars, 0.09, GRILLE);
    back.block(f, [-OPEN, OPEN], [5.2, 5.4], 0.08, TRIM);
}

/// The steps: a flight to the porch between lamps on blocks, and a wider
/// one up the bank from the lawn between sloping walls.
fn steps(kit: &mut Kit) {
    let foot = spot(ALONG, [0.0, PORCH + 0.4]);
    kit.fine.flight(foot, SOUTH, 11.0, [FLOOR, 0.38], 6, RISER);
    for u in [-6.2, 6.2] {
        let at = plan(
            ALONG,
            &block([u - 0.7, u + 0.7], [PORCH + 0.4, PORCH + 2.6]),
        );
        kit.body.extrude(&at, 0.0, FLOOR + 0.1, ROSE, ROSE);
        let [x, z] = spot(ALONG, [u, PORCH + 1.5]);
        let f = &mut kit.fine;
        f.turned(
            [x, z],
            &[
                [0.28, FLOOR + 0.1],
                [0.2, FLOOR + 0.5],
                [0.13, FLOOR + 0.6],
                [0.1, FLOOR + 2.4],
                [0.2, FLOOR + 2.5],
            ],
            8,
            SOUTH,
            TRIM,
        );
        let globe = super::kit::Dome {
            center: [x, z],
            radius: 0.2,
            base: FLOOR + 2.5,
            rise: 0.42,
        };
        f.dome(&globe, LAMP);
    }
    // The bank falls 2 m from here to the lawn; each step lies on it.
    const COUNT: u32 = 10;
    const FROM: f64 = 9.0;
    const TREAD: f64 = 0.95;
    for k in 0..COUNT {
        let v = FROM + TREAD * f64::from(k);
        let step = plan(ALONG, &block([-7.0, 7.0], [v, v + TREAD]));
        let top = 0.1 - 0.2 * f64::from(k);
        kit.fine.extrude(&step, -2.5, top, RISER, ROSE);
    }
    let run = TREAD * f64::from(COUNT);
    kit.solid(&plan(
        ALONG,
        &block([-7.7, 7.7], [FROM - 0.5, FROM + run + 0.4]),
    ));
    for u in [-7.35, 7.35] {
        let wall = plan(
            ALONG,
            &block([u - 0.35, u + 0.35], [FROM - 0.5, FROM + run + 0.4]),
        );
        kit.fine
            .sloped(&wall, -2.5, [-1.6, 0.55], ALONG + 270.0, ROSE, ROSE);
    }
    // The flagpole on the lawn.
    let [x, z] = spot(ALONG, [-17.0, 22.0]);
    kit.posts(&[[x, z]], 0.12);
    kit.signature.bar([x, -2.5, z], [x, 11.0, z], 0.14, STEEL);
}

/// The east wing: three floors of windows by threes toward the lawn and the
/// street, with a tall cut panel in the blank bay at the corner.
fn east_wing(kit: &mut Kit) {
    const WIDE: f64 = 10.6;
    const LONG: f64 = 26.2;
    let outline = plan(ALONG, &block([-WIDE, WIDE], [-LONG, LONG]));
    let link = plan(ALONG, &block([-20.3, -WIDE], [-26.0, -21.6]));
    for (outline, top) in [(&outline, 13.3), (&link, 12.4)] {
        kit.solid(outline);
        kit.body.extrude(outline, 0.0, top, CREAM, ROOF);
    }
    let f = &mut kit.fine;
    let lawn = Front {
        foot: spot(ALONG, [-WIDE, 0.0]),
        facing: ALONG + 180.0,
    };
    let street = Front {
        foot: spot(ALONG, [0.0, LONG]),
        facing: SOUTH,
    };
    let drive = Front {
        foot: spot(ALONG, [WIDE, 0.0]),
        facing: ALONG,
    };
    let bays = |count: u32, pitch: f64| {
        (0..count).map(move |k| pitch * (f64::from(k) - f64::from(count - 1) / 2.0))
    };
    for (wall, half, count, pitch) in [
        (&lawn, LONG, 10, 4.5),
        (&street, WIDE, 3, 5.6),
        (&drive, LONG, 10, 4.5),
    ] {
        for u in bays(count, pitch) {
            for (sill, head) in [(1.1, 3.8), (5.3, 8.0), (9.1, 11.7)] {
                sashes(f, wall, u, [1.6, sill, head]);
            }
        }
        wall.block(f, [-half, half], [0.0, 0.7], 0.1, TRIM);
        wall.block(f, [-half, half], [12.2, 12.4], 0.14, TRIM);
        wall.block(f, [-half, half], [13.2, 13.45], 0.14, COPING);
        if half > WIDE {
            for u in [-24.6, 24.6] {
                let panel = [
                    [[u - 0.6, 2.2], [u - 0.6, 11.0]],
                    [[u + 0.6, 2.2], [u + 0.6, 11.0]],
                    [[u - 0.6, 11.0], [u + 0.6, 11.0]],
                    [[u - 0.6, 2.2], [u + 0.6, 2.2]],
                    [[u, 6.5], [u, 10.2]],
                ];
                f.strokes(wall.on(0.0, 0.0, 0.04), wall.facing, &panel, 0.12, CUT);
            }
        }
    }
}
