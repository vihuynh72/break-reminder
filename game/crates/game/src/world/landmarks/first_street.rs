//! The Hotel Montgomery on South 1st Street (William Binder, 1911): four
//! storeys of golden plaster in two arms round a court open to the street,
//! under a heavy cream cornice, with its name and a row of cypresses along
//! the parking lot beside it.
//!
//! [`Front`] draws the windows, courses and shop fronts of the old fronts
//! on 1st and 2nd Streets.
//!
//! Sources: the outline and its height of 19.2 m are OpenStreetMap's
//! (relation 13363041 and way 39018227; © OpenStreetMap contributors,
//! ODbL), simplified to half a meter. The storeys, the bays, the light court
//! and the balconies are as the hotel's National Register of Historic
//! Places form describes them. The heights of the floors and the colors are
//! by eye from photographs on Wikimedia Commons, for shape and color only.

use super::kit::{arch, dir, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const HOTEL_MONTGOMERY: Landmark = Landmark {
    name: "Hotel Montgomery",
    at: (37.332122, -121.887987),
    replaces: &[Replace::Containing(37.332122, -121.887987)],
    bounds: [[-32.0, -1.5, -31.0], [32.0, 20.0, 31.0]],
    build: hotel_montgomery,
};

/// The bearing of 1st and 2nd Streets, toward San Carlos Street.
pub(super) const DOWN: f64 = 149.2;
/// The bearing the fronts on their east sides face.
pub(super) const WEST: f64 = DOWN + 90.0;

pub(super) const ROOF: Finish = Finish::Deck(0);

/// A street front: the wall through `foot` that faces `facing`, drawn on by
/// where things are seen from in front, `u` m to the right of `foot` and up
/// from the ground.
pub(super) struct Front {
    pub foot: [f64; 2],
    pub facing: f64,
}

impl Front {
    /// The point `u` m right, `y` m up and `out` m in front of the wall.
    pub(super) fn on(&self, u: f64, y: f64, out: f64) -> [f64; 3] {
        let p = DVec2::from(self.foot) + dir(self.facing - 90.0) * u + dir(self.facing) * out;
        [p.x, y, p.y]
    }

    /// The same front `out` m further out.
    pub(super) fn ahead(&self, out: f64) -> Front {
        let [x, _, z] = self.on(0.0, 0.0, out);
        Front {
            foot: [x, z],
            facing: self.facing,
        }
    }

    /// A course, a sill, a pier or any other block standing `out` m proud.
    pub(super) fn block(
        &self,
        s: &mut Shapes,
        [u0, u1]: [f64; 2],
        [from, to]: [f64; 2],
        out: f64,
        finish: Finish,
    ) {
        // Set 20 cm into the wall, so that thin courses are not too thin.
        let [x, _, z] = self.on((u0 + u1) / 2.0, 0.0, (out - 0.2) / 2.0);
        let plan = rect([x, z], [u1 - u0, out + 0.2], self.facing - 90.0);
        s.extrude(&plan, from, to, finish, finish);
    }

    /// A sash window whose middle is at `u`: `size` = [width, height] m from
    /// `sill` m up, its head arched by `rise` m (half the width for a round
    /// one, 0 for a flat one), in a flat frame with a rail across its middle.
    pub(super) fn window(
        &self,
        s: &mut Shapes,
        u: f64,
        sill: f64,
        [width, height]: [f64; 2],
        rise: f64,
        [frame, glass]: [Finish; 2],
    ) {
        const EDGE: f64 = 0.14;
        let head = sill + height;
        let pane = |by: f64| {
            let half = width / 2.0 + by;
            if rise > 0.0 {
                arch(2.0 * half, [sill - by, head - rise], rise + by)
            } else {
                vec![
                    [-half, sill - by],
                    [half, sill - by],
                    [half, head + by],
                    [-half, head + by],
                ]
            }
        };
        s.pane(&pane(EDGE), self.on(u, 0.0, 0.03), self.facing, frame);
        s.pane(&pane(0.0), self.on(u, 0.0, 0.06), self.facing, glass);
        let rail = [[[-width / 2.0, 0.0], [width / 2.0, 0.0]]];
        let middle = self.on(u, sill + height * 0.5, 0.09);
        s.strokes(middle, self.facing, &rail, 0.09, frame);
    }

    /// Shop fronts between piers about `bay` m apart, glazed to `top` m up
    /// over a low base and under a transom, with doors in every other one.
    pub(super) fn shops(
        &self,
        s: &mut Shapes,
        [u0, u1]: [f64; 2],
        top: f64,
        bay: f64,
        [frame, glass]: [Finish; 2],
    ) {
        let count = ((u1 - u0) / bay).round().max(1.0);
        let step = (u1 - u0) / count;
        let sheet = [[u0, 0.0], [u1, 0.0], [u1, top], [u0, top]];
        s.pane(&sheet, self.on(0.0, 0.0, 0.03), self.facing, glass);
        self.block(s, [u0, u1], [0.0, 0.45], 0.06, frame);
        self.block(s, [u0, u1], [2.75, 2.9], 0.1, frame);
        for k in 0..=count as usize {
            let u = u0 + step * k as f64;
            self.block(s, [u - 0.2, u + 0.2], [0.0, top], 0.2, frame);
            if k == count as usize {
                break;
            }
            let middle = u + step / 2.0;
            let mut bars = [-1.0, 1.0].map(|side| middle + side * step / 6.0);
            if k % 2 == 0 {
                let sill = self.on(middle, 0.0, 0.14);
                s.doors(sill, self.facing, [1.8, 2.6], [frame, glass]);
                bars = [middle - 0.98, middle + 0.98];
            }
            let bars = bars.map(|u| [[u, 0.4], [u, top]]);
            s.strokes(self.on(0.0, 0.0, 0.07), self.facing, &bars, 0.1, frame);
        }
    }

    /// A canvas awning from `u0` to `u1` hung from `top` m up on the wall,
    /// falling to a valance `out` m in front of it.
    pub(super) fn awning(
        &self,
        s: &mut Shapes,
        [u0, u1]: [f64; 2],
        top: f64,
        out: f64,
        cloth: Finish,
    ) {
        let [x, _, z] = self.on((u0 + u1) / 2.0, 0.0, (out - 0.1) / 2.0);
        let plan = rect([x, z], [u1 - u0, out + 0.1], self.facing - 90.0);
        let hem = top - 0.3 - 0.55 * out;
        let inward = self.facing + 180.0;
        s.sloped(&plan, hem, [hem + 0.3, top], inward, cloth, cloth);
    }

    /// Upright strokes about `spacing` m apart from `u0` to `u1`: the
    /// brackets under a cornice, the openings of an arcade in the brick.
    pub(super) fn beat(
        &self,
        s: &mut Shapes,
        [u0, u1]: [f64; 2],
        [from, to]: [f64; 2],
        out: f64,
        [spacing, width]: [f64; 2],
        ink: Finish,
    ) {
        let count = ((u1 - u0) / spacing).round().max(1.0);
        let step = (u1 - u0) / count;
        let lines: Vec<_> = (0..count as usize)
            .map(|k| u0 + step * (k as f64 + 0.5))
            .map(|u| [[u, from], [u, to]])
            .collect();
        let at = self.on(0.0, 0.0, out + 0.03);
        s.strokes(at, self.facing, &lines, width, ink);
    }
}

/// An outline through corners `[u, v]`: `u` m along `along` and `v` m to
/// its right.
pub(super) fn plan(along: f64, corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
    corners.iter().map(|&c| spot(along, c)).collect()
}

/// One corner of [`plan`].
pub(super) fn spot(along: f64, [u, v]: [f64; 2]) -> [f64; 2] {
    (dir(along) * u + dir(along + 90.0) * v).to_array()
}

/// Glass onto rooms on floors `floor` m apart over a ground floor `ground`
/// m tall.
pub(super) const fn glass(room: Room, floor: f32, ground: f32) -> Finish {
    Finish::Glass {
        room,
        tint: 0x1E242A,
        floor,
        ground,
    }
}

/// The hotel's golden plaster.
const GOLD: Finish = Finish::Stucco(0xEECD80);
/// Its cast ornament: the cornice, balconies and pendants.
const CREAM: Finish = Finish::Paint(0xEBDDB6, 0.85, 0.0);
/// Its window frames, dark red.
const RED_SASH: Finish = Finish::Paint(0x7A2A28, 0.7, 0.0);
/// The frames of its shop fronts, and the teal glass over their transoms.
const SLATE: Finish = Finish::Paint(0x2C3438, 0.6, 0.1);
const TEAL: Finish = Finish::Glass {
    room: Room::Dining,
    tint: 0x2F6C74,
    floor: 3.6,
    ground: BASE as f32,
};
/// The cypresses along its south side.
const CYPRESS: Finish = Finish::Paint(0x2B4527, 0.95, 0.0);
/// The outlines of the panels where that side has no windows.
const PANEL: Finish = Finish::Ink {
    rgb: 0xB8944E,
    under: 0xEECD80,
    rough: 0.9,
    metal: 0.0,
};
/// The canopy over its door.
const MAROON: Finish = Finish::Paint(0x64202C, 0.7, 0.0);
/// The name on its south wall.
const NAME: Finish = Finish::Paint(0x4A3426, 0.8, 0.0);
const GUEST: Finish = glass(Room::Residence, 3.6, BASE as f32);
const DINING: Finish = glass(Room::Dining, 3.6, BASE as f32);

/// The hotel's front faces 1st Street from its west side, so its plan runs
/// up the street: `u` to the right as seen from the street.
const UP: f64 = DOWN + 180.0;
/// The top of its ground floor, and of its walls.
const BASE: f64 = 5.6;
const WALL: f64 = 17.2;
/// The sills of its three floors of rooms.
const SILLS: [f64; 3] = [6.7, 10.3, 13.9];

/// The hotel: a full ground floor under a U of rooms open to the street,
/// each arm of it four windows wide with balconies on the middle two.
fn hotel_montgomery(kit: &mut Kit) {
    let ground = plan(UP, &HOTEL_GROUND);
    kit.solid(&ground);
    kit.body.extrude(&ground, 0.0, BASE, GOLD, ROOF);
    kit.body
        .extrude(&plan(UP, &HOTEL_ROOMS), BASE, WALL, GOLD, ROOF);
    // The head of the lift, flush with the south wall.
    let lift = plan(
        UP,
        &[[-17.4, 5.5], [-13.0, 5.5], [-13.0, 9.5], [-17.4, 9.5]],
    );
    kit.body.extrude(&lift, WALL, 19.2, GOLD, ROOF);

    let front = Front {
        foot: spot(UP, [0.0, 19.9]),
        facing: UP + 90.0,
    };
    for (arm, half) in [(-11.5, 7.3), (9.1, 7.7)] {
        cornice(kit, &front, [arm - half, arm + half]);
        let f = &mut kit.fine;
        for sill in SILLS {
            for u in [arm - 5.2, arm + 5.2] {
                front.window(f, u, sill, [1.5, 2.0], 0.0, [RED_SASH, GUEST]);
                front.block(
                    f,
                    [u - 0.95, u + 0.95],
                    [sill - 0.3, sill - 0.14],
                    0.2,
                    CREAM,
                );
            }
            for u in [arm - 1.15, arm + 1.15] {
                front.window(f, u, sill - 0.3, [1.2, 2.3], 0.0, [RED_SASH, GUEST]);
            }
            balcony(f, &front, arm, sill - 0.6);
        }
        // Carved pendants hung from the molding between the top windows.
        for u in [arm - 6.8, arm - 3.2, arm + 3.2, arm + 6.8] {
            let pendant = [
                [-0.42, 16.0],
                [-0.34, 15.2],
                [-0.14, 14.6],
                [-0.2, 14.1],
                [0.0, 13.7],
                [0.2, 14.1],
                [0.14, 14.6],
                [0.34, 15.2],
                [0.42, 16.0],
            ];
            f.upright(&pendant, front.on(u, 0.0, 0.1), front.facing, 0.4, CREAM);
        }
    }

    let columns = [-3.6, 0.6].map(|u| {
        let [x, _, z] = front.on(u, 0.0, 1.2);
        [x, z]
    });
    kit.posts(&columns, 0.22);
    let f = &mut kit.fine;
    front.block(f, [-18.8, 16.8], [BASE - 0.5, BASE], 0.35, CREAM);
    for (span, piers) in [
        ([-18.0, -6.2], [-18.4, -12.1, -5.8]),
        ([3.2, 16.0], [2.8, 9.6, 16.4]),
    ] {
        front.shops(f, span, 4.5, 6.0, [SLATE, DINING]);
        let transom = [
            [span[0], 2.95],
            [span[1], 2.95],
            [span[1], 4.4],
            [span[0], 4.4],
        ];
        f.pane(&transom, front.on(0.0, 0.0, 0.05), front.facing, TEAL);
        for u in piers {
            front.block(f, [u - 0.45, u + 0.45], [0.0, BASE - 0.5], 0.25, GOLD);
        }
    }
    // The door in the middle, between white columns under a canopy.
    let lobby = [[-5.4, 0.0], [2.4, 0.0], [2.4, 4.0], [-5.4, 4.0]];
    f.pane(&lobby, front.on(0.0, 0.0, 0.03), front.facing, DINING);
    f.doors(
        front.on(-1.5, 0.0, 0.14),
        front.facing,
        [2.0, 2.6],
        [SLATE, DINING],
    );
    front.block(f, [-5.6, 2.6], [3.4, 4.1], 1.9, MAROON);
    f.columns(&columns, 0.44, 0.0, 3.4, CREAM);

    // The walls of the light court.
    let back = Front {
        foot: spot(UP, [-1.4, 2.7]),
        facing: front.facing,
    };
    for sill in SILLS {
        for u in [-1.3, 1.3] {
            back.window(f, u, sill, [1.2, 1.9], 0.0, [RED_SASH, GUEST]);
        }
        for (u, facing) in [(-4.2, UP), (1.4, DOWN)] {
            let side = Front {
                foot: spot(UP, [u, 11.3]),
                facing,
            };
            for u in [-5.0, 0.0, 5.0] {
                side.window(f, u, sill, [1.2, 1.9], 0.0, [RED_SASH, GUEST]);
            }
        }
    }

    // The south wall over the parking lot, with the hotel's name across it.
    // Its middle stands 1.4 m behind its ends, over a ledge.
    let south = Front {
        foot: spot(UP, [-17.4, 0.0]),
        facing: DOWN,
    };
    for sill in SILLS {
        for u in [-12.9, -10.3, -5.4, -3.0, 2.4, 13.9] {
            south.window(f, u, sill, [1.4, 1.9], 0.0, [RED_SASH, GUEST]);
        }
    }
    for v in [5.6, 9.6] {
        let sides = SILLS.map(|sill| {
            let [low, high] = [sill, sill + 2.0];
            [
                [[v - 0.7, low], [v + 0.7, low]],
                [[v + 0.7, low], [v + 0.7, high]],
                [[v + 0.7, high], [v - 0.7, high]],
                [[v - 0.7, high], [v - 0.7, low]],
            ]
        });
        f.strokes(
            south.on(0.0, 0.0, 0.03),
            DOWN,
            sides.as_flattened(),
            0.08,
            PANEL,
        );
    }
    let lot = south.ahead(1.4);
    for sill in SILLS {
        lot.window(f, -19.4, sill, [1.4, 1.9], 0.0, [RED_SASH, GUEST]);
    }
    lot.block(f, [-21.8, 19.9], [BASE - 0.25, BASE], 0.12, GOLD);
    for v in [-14.4, 7.6] {
        f.service_doors(lot.on(v, 0.0, 0.05), DOWN, [1.9, 2.3], [GOLD, GOLD]);
    }
    for (v, tall) in [
        (-20.9, 6.0),
        (-19.6, 7.4),
        (-17.9, 8.2),
        (-12.2, 7.6),
        (-11.0, 8.4),
        (-8.9, 6.2),
        (-7.6, 7.8),
        (-5.0, 5.4),
        (-2.6, 8.6),
        (0.2, 7.4),
        (3.4, 8.4),
        (4.9, 7.2),
        (10.4, 6.6),
        (15.2, 6.8),
        (17.4, 6.4),
    ] {
        let [x, _, z] = lot.on(v, 0.0, 1.0);
        let waist = 0.4 * tall;
        f.frustum([x, z], [0.4, 0.62], [-0.5, waist], 6, [CYPRESS, CYPRESS]);
        f.cone([x, z], 0.62, waist, tall - waist, 6, CYPRESS);
    }
    f.weighted_letters(
        south.on(-4.0, 16.0, 0.05),
        DOWN,
        "HOTEL MONTGOMERY",
        0.95,
        0.13,
        NAME,
    );
    // The north front, nine bays over the garden.
    let north = Front {
        foot: spot(UP, [16.8, -0.5]),
        facing: UP,
    };
    cornice(kit, &north, [-21.6, 21.0]);
    let f = &mut kit.fine;
    north.block(f, [-20.4, 21.0], [BASE - 0.5, BASE], 0.3, CREAM);
    for k in -4..=4 {
        let u = 4.6 * f64::from(k);
        for sill in SILLS {
            north.window(f, u, sill, [1.6, 2.0], 0.0, [RED_SASH, GUEST]);
        }
        north.window(f, u, 0.6, [2.6, 3.6], 0.0, [SLATE, DINING]);
    }
}

/// The hotel's cornice over a front from `u0` to `u1`: moldings either side
/// of a plaster frieze, and a deep shelf on brackets with the frieze's
/// shadow between them.
fn cornice(kit: &mut Kit, front: &Front, [u0, u1]: [f64; 2]) {
    front.block(&mut kit.body, [u0, u1], [17.25, 17.8], 1.2, CREAM);
    let f = &mut kit.fine;
    front.block(f, [u0, u1], [15.95, 16.15], 0.2, CREAM);
    front.beat(f, [u0, u1], [16.45, 16.65], 0.0, [0.4, 0.2], CREAM);
    let count = ((u1 - u0) / 1.15).round();
    let step = (u1 - u0) / count;
    for k in 0..count as usize {
        let u = u0 + step * (k as f64 + 0.5);
        front.block(f, [u - 0.16, u + 0.16], [16.8, 17.25], 0.95, CREAM);
    }
}

/// A balcony on scrolled brackets before a pair of windows, its floor at
/// `y` m: a rail on balusters between solid ends.
fn balcony(s: &mut Shapes, front: &Front, u: f64, y: f64) {
    const HALF: f64 = 2.5;
    front.block(s, [u - HALF, u + HALF], [y, y + 0.2], 1.1, CREAM);
    let rail = front.on(u - HALF, y + 1.0, 1.0);
    s.bar(rail, front.on(u + HALF, y + 1.0, 1.0), 0.16, CREAM);
    for side in [-1.0, 1.0] {
        let end = u + side * (HALF - 0.3);
        front.block(s, [end - 0.3, end + 0.3], [y + 0.2, y + 1.08], 1.1, CREAM);
        for bracket in [end, end - side * 0.7] {
            let foot = [bracket - 0.13, bracket + 0.13];
            front.block(s, foot, [y - 0.9, y], 0.55, CREAM);
        }
    }
    front.beat(
        s,
        [u - HALF + 0.6, u + HALF - 0.6],
        [y + 0.2, y + 0.95],
        1.0,
        [0.36, 0.14],
        CREAM,
    );
}

// Outlines from OpenStreetMap, as corners along the street and out to it
// from each landmark's point.

/// Way 39018227: the hotel's ground floor, its light court filled.
const HOTEL_GROUND: [[f64; 2]; 4] = [[-18.8, -21.8], [16.8, -21.8], [16.8, 19.9], [-18.8, 19.9]];
/// The same way with the court, open to the street 18 m deep.
const HOTEL_ROOMS: [[f64; 2]; 12] = [
    [-18.8, -21.8],
    [16.8, -21.8],
    [16.8, 19.9],
    [1.4, 19.9],
    [1.4, 2.7],
    [-4.2, 2.7],
    [-4.2, 19.9],
    [-18.8, 19.9],
    [-18.8, 15.3],
    [-17.4, 15.3],
    [-17.4, -16.8],
    [-18.8, -16.8],
];
