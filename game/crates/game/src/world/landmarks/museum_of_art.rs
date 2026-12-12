//! San José Museum of Art, at South Market and San Fernando Streets: the
//! city's post office of 1892 (Willoughby J. Edbrooke), Romanesque in rough
//! golden sandstone, with round arches, slate hipped roofs, a round turret
//! and a square clock tower on the corner by the plaza, whose spire fell in
//! 1906 and which was rebuilt flat-topped with a three-faced clock; and the
//! plain pale wing of 1991 behind it, with a barrel roof, a columned
//! entrance and, toward the Circle of Palms, an arcade under the museum's
//! red banner.
//!
//! Sources: the outlines and heights of the building and its parts are
//! OpenStreetMap's (ways 25967161, 688307262, 688307264, 688307266,
//! 688307267 and 995947775 to 995947779; © OpenStreetMap contributors,
//! ODbL), simplified to half a meter: the tower is 26.5 m and the wing
//! 15.9 m. The National Register nomination of 1973 gives three storeys of
//! local sandstone, the spire lost in 1906 and the tower rebuilt in 1908-09
//! with a three-faced clock. The rest is by eye from photographs on
//! Wikimedia Commons (category "San Jose Museum of Art"), for shape and
//! color only.

use super::kit::{arch, circle, dir, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};

pub const MUSEUM_OF_ART: Landmark = Landmark {
    name: "San José Museum of Art",
    // The north corner, at Market and San Fernando Streets.
    at: (37.3336519, -121.8904623),
    replaces: &[Replace::Named("San José Museum of Art")],
    bounds: [[-5.0, -1.5, -40.0], [85.0, 28.0, 40.0]],
    build,
};

/// Rough golden sandstone.
const SANDSTONE: Finish = Finish::Paint(0xB5A07C, 0.95, 0.0);
/// The rougher, darker stone of the base course.
const BASE: Finish = Finish::Paint(0x9C8462, 0.95, 0.0);
const SLATE: Finish = Finish::Paint(0x4A4C4E, 0.7, 0.0);
/// The pale stone of the 1991 wing.
const PALE: Finish = Finish::Paint(0xCABDA0, 0.85, 0.0);
/// The windows' glass, onto the galleries and the lobby.
const GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x20262B,
    floor: 4.9,
    ground: 6.4,
};
/// The shade in the wing's arcade.
const SHADE: Finish = Finish::Paint(0x2A2724, 0.95, 0.0);
/// The wing's barrel roof.
const METAL: Finish = Finish::Paint(0xBABEC0, 0.4, 0.6);
const BANNER: Finish = Finish::Paint(0xC8382C, 0.85, 0.0);
const WHITE: Finish = Finish::Paint(0xF4F1EA, 0.8, 0.0);
const DIAL: Finish = Finish::Paint(0xEEE9DC, 0.6, 0.0);
const HANDS: Finish = Finish::Paint(0x1C1C1C, 0.6, 0.0);
/// Cut letters on the wing's entrance.
const INK: Finish = Finish::Paint(0x5A5244, 0.8, 0.0);
const ROOF: Finish = Finish::Deck(0);

/// The bearing of the Market Street front, from San Fernando Street south.
const MARKET: f64 = 149.4;
/// How far windows and trim stand out of a wall, and sink into it.
const PROUD: f64 = 0.08;
const SET: f64 = 0.15;

/// The tower, down the Market front and in from it: [u0, u1], [v0, v1].
/// OpenStreetMap sets it 1.9 m back from the Market front; photographs show
/// its faces flush with the block's, so it stands flush.
const TOWER: [[f64; 2]; 2] = [[29.0, 37.1], [-1.75, 6.35]];
/// The middle of the turret on the plaza front, [u, v].
const TURRET: [f64; 2] = [37.0, 10.0];
/// The eaves of the two-storey block.
const EAVE: f64 = 11.3;
/// Sill and head of its upper windows.
const UPPER: [f64; 2] = [7.3, 9.7];

fn build(kit: &mut Kit) {
    post_office(kit);
    tower(kit);
    wing(kit);
}

/// The point `u` m down the Market Street front from the corner and `v` m
/// in from it.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(MARKET) * u + dir(MARKET - 90.0) * v;
    [p.x, p.y]
}

/// The plan of a block from `u0` to `u1` and from `v0` to `v1`.
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> [[f64; 2]; 4] {
    [at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)]
}

/// A wall: its left end as seen from in front, and the bearing it faces.
#[derive(Clone, Copy)]
struct Face {
    start: [f64; 2],
    facing: f64,
}

impl Face {
    /// The point `along` m right of its start and `out` m in front.
    fn point(self, along: f64, out: f64) -> [f64; 2] {
        let p = dir(self.facing - 90.0) * along + dir(self.facing) * out;
        [self.start[0] + p.x, self.start[1] + p.y]
    }

    /// The same wall `out` m further forward.
    fn ahead(self, out: f64) -> Face {
        Face {
            start: self.point(0.0, out),
            ..self
        }
    }

    /// A slab `width` m wide centered `along` m from the start, standing
    /// `proud` m out of the wall from `from` to `to` m up.
    fn slab(
        self,
        s: &mut Shapes,
        along: f64,
        width: f64,
        [from, to]: [f64; 2],
        proud: f64,
        finish: Finish,
    ) {
        let middle = self.point(along, (proud - SET) / 2.0);
        let outline = rect(middle, [width, proud + SET], self.facing - 90.0);
        s.extrude(&outline, from, to, finish, finish);
    }

    fn window(self, s: &mut Shapes, along: f64, width: f64, span: [f64; 2]) {
        self.slab(s, along, width, span, PROUD, GLASS);
    }

    /// A window under a round arch springing at `spring` m.
    fn arched(self, s: &mut Shapes, along: f64, width: f64, [sill, spring]: [f64; 2]) {
        let [x, z] = self.point(along, (PROUD - SET) / 2.0);
        let outline = arch(width, [sill, spring], width / 2.0);
        s.upright(&outline, [x, 0.0, z], self.facing, PROUD + SET, GLASS);
    }

    /// A clock 2 m across centered `along` m from the start and `y` m up,
    /// at a quarter past twelve.
    fn clock(self, s: &mut Shapes, along: f64, y: f64) {
        let [x, z] = self.point(along, (PROUD - SET) / 2.0);
        s.disc([x, y, z], self.facing, 0.98, PROUD + SET, DIAL);
        self.slab(
            s,
            along + 0.35,
            0.8,
            [y - 0.05, y + 0.05],
            PROUD + 0.04,
            HANDS,
        );
        self.slab(s, along, 0.12, [y, y + 0.55], PROUD + 0.04, HANDS);
    }
}

/// The faces of a block from `u0` to `u1` and `v0` to `v1`: Market Street,
/// the plaza, San Fernando Street and the back.
fn faces([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> [Face; 4] {
    [
        Face {
            start: at(u0, v0),
            facing: MARKET + 90.0,
        },
        Face {
            start: at(u1, v0),
            facing: MARKET,
        },
        Face {
            start: at(u0, v1),
            facing: MARKET + 180.0,
        },
        Face {
            start: at(u1, v1),
            facing: MARKET - 90.0,
        },
    ]
}

/// The post office: a two-storey block under a hipped roof with the tower
/// at its south corner, the turret and gabled entrance on the plaza, and a
/// tall single storey of arched windows along Market Street to San
/// Fernando Street.
fn post_office(kit: &mut Kit) {
    let turret = at(TURRET[0], TURRET[1]);
    let b = &mut kit.body;
    b.hipped(
        at(28.125, 9.3),
        [17.65, 21.8],
        MARKET,
        [EAVE, 17.0],
        SANDSTONE,
        SLATE,
    );
    // Its back, under a flat roof, and the single storey.
    b.extrude(
        &block([19.1, 31.1], [20.0, 24.5]),
        0.0,
        EAVE,
        SANDSTONE,
        SLATE,
    );
    b.hipped(
        at(9.6, 8.9),
        [19.2, 17.8],
        MARKET,
        [7.5, 10.5],
        SANDSTONE,
        SLATE,
    );
    b.extrude(
        &block([0.7, 11.4], [17.6, 27.2]),
        0.0,
        7.5,
        SANDSTONE,
        SLATE,
    );
    b.cylinder(turret, 3.7, 0.0, EAVE + 0.4, SANDSTONE, ROOF);
    b.cone(turret, 4.3, EAVE + 0.4, 3.3, 12, SLATE);

    let s = &mut kit.fine;
    // Cornices and the string course between the floors.
    s.extrude(
        &block([19.0, 37.25], [-1.9, 20.5]),
        EAVE - 0.45,
        EAVE,
        SANDSTONE,
        SANDSTONE,
    );
    s.extrude(
        &block([19.15, 37.2], [-1.85, 20.35]),
        6.6,
        6.9,
        SANDSTONE,
        SANDSTONE,
    );
    s.ring(turret, [3.5, 4.0], EAVE - 0.2, EAVE + 0.4, SANDSTONE);
    s.ring(turret, [3.6, 3.85], 6.6, 6.9, SANDSTONE);
    // Base courses, round the tower too.
    let bases = [
        ([19.2, 37.2], [-1.85, 20.3], 1.2),
        ([19.2, 31.2], [20.0, 24.5], 1.2),
        ([-0.1, 19.25], [-0.1, 17.9], 1.0),
        ([0.6, 11.4], [17.6, 27.3], 1.0),
    ];
    for (u, v, top) in bases {
        s.extrude(&block(u, v), 0.0, top, BASE, BASE);
    }
    s.ring(turret, [3.6, 3.8], 0.0, 1.2, BASE);
    s.extrude(
        &block([-0.2, 19.25], [-0.2, 18.0]),
        7.1,
        7.5,
        SANDSTONE,
        SANDSTONE,
    );
    s.extrude(
        &block([0.5, 11.4], [17.6, 27.4]),
        7.1,
        7.5,
        SANDSTONE,
        SANDSTONE,
    );

    // Market Street: two open arches and four windows over them, then five
    // tall arched windows to the corner.
    let [market, plaza, ..] = faces([19.3, 36.95], [-1.6, 20.2]);
    for along in [3.4, 6.6] {
        market.arched(s, along, 2.6, [1.2, 3.7]);
    }
    for along in [1.9, 3.5, 6.2, 7.8] {
        market.window(s, along, 0.9, UPPER);
    }
    let [market, _, fernando, _] = faces([0.0, 19.2], [0.0, 17.8]);
    for k in 0..5 {
        market.arched(s, 1.9 + 3.85 * f64::from(k), 2.0, [1.2, 4.6]);
    }
    for k in 0..4 {
        fernando.arched(s, 2.2 + 4.45 * f64::from(k), 1.9, [1.2, 4.6]);
    }
    let [_, _, fernando, _] = faces([0.7, 11.4], [17.6, 27.2]);
    for along in [2.6, 6.8] {
        fernando.arched(s, along, 1.8, [1.2, 4.6]);
    }

    // The plaza: the entrance under a stone gable, with two windows over
    // it, and a bay of the back beyond.
    let (porch, size) = (plaza.point(18.6, 0.8 - 2.5), [5.0, 4.6]);
    s.gabled(porch, size, MARKET, [5.3, 7.2], SANDSTONE, SANDSTONE);
    plaza.ahead(0.8).arched(s, 18.6, 2.0, [0.8, 3.4]);
    for along in [17.4, 19.8] {
        plaza.window(s, along, 0.95, UPPER);
    }
    let [_, back, ..] = faces([19.1, 31.1], [20.2, 24.5]);
    back.arched(s, 2.15, 1.8, [1.4, 3.9]);
    back.window(s, 2.15, 1.0, UPPER);

    // The turret's three arched windows and three over them.
    for turn in [-42.0, 0.0, 42.0] {
        let facing = MARKET + turn;
        let p = dir(facing) * 3.7;
        let face = Face {
            start: [turret[0] + p.x, turret[1] + p.y],
            facing,
        };
        face.arched(s, 0.0, 1.2, [1.5, 4.2]);
        face.window(s, 0.0, 1.0, UPPER);
    }

    // The base courses stand round the walls and the tower at their foot,
    // and the turret's and the porch's stand out from them.
    for (u, v, _) in bases {
        kit.solid(&block(u, v));
    }
    kit.solid(&circle(turret, 3.8, 8));
    kit.solid(&rect(porch, size, MARKET));
}

/// The clock tower, 26.5 m: a corbelled cornice and parapet over the clock,
/// a row of louvres and a corbelled balcony, rising from the corner.
fn tower(kit: &mut Kit) {
    let [[u0, u1], [v0, v1]] = TOWER;
    let grow = |d: f64| block([u0 - d, u1 + d], [v0 - d, v1 + d]);
    let b = &mut kit.body;
    b.extrude(&grow(0.0), 0.0, 23.6, SANDSTONE, ROOF);
    b.extrude(&grow(0.4), 23.6, 25.0, SANDSTONE, SANDSTONE);
    b.extrude(&grow(0.25), 25.0, 26.25, SANDSTONE, SANDSTONE);
    b.extrude(&grow(0.35), 26.25, 26.5, SANDSTONE, ROOF);

    let s = &mut kit.fine;
    s.extrude(&grow(0.12), 18.7, 19.0, SANDSTONE, SANDSTONE);
    let width = u1 - u0;
    let middle = width / 2.0;
    let [market, plaza, fernando, back] = faces([u0, u1], [v0, v1]);
    for face in [market, plaza] {
        face.arched(s, middle, 1.8, [1.5, 4.0]);
        for side in [-0.75, 0.75] {
            face.window(s, middle + side, 0.85, UPPER);
        }
        face.window(s, middle, 0.3, [13.6, 14.5]);
    }
    for face in [market, plaza, back] {
        face.slab(s, middle, 4.0, [16.4, 18.4], 0.5, SANDSTONE);
        for k in 0..4 {
            let along = middle - 1.2 + 0.8 * f64::from(k);
            face.ahead(0.5).window(s, along, 0.3, [16.8, 18.0]);
        }
    }
    // The clocks are what the tower is known by from afar.
    for face in [market, plaza, fernando] {
        face.clock(&mut kit.signature, middle, 21.7);
    }
    for face in [market, plaza, fernando, back] {
        for side in [-0.6, 0.0, 0.6] {
            face.window(s, middle + side, 0.45, [19.3, 20.2]);
        }
        for k in 0..8 {
            let along = 0.5 + (width - 1.0) * f64::from(k) / 7.0;
            face.slab(s, along, 0.35, [23.0, 23.6], 0.4, SANDSTONE);
        }
    }
}

/// The 1991 wing: a pale block under a barrel roof, entered between two
/// columns in a tall frame, its plaza front an arcade under the banner.
fn wing(kit: &mut Kit) {
    // The wing, its glass link and the blocks beside it, and the sides of
    // the entrance frame, all standing on the ground.
    for (u, v, top, walls) in [
        ([0.9, 34.4], [31.4, 69.6], 15.9, PALE),
        ([11.4, 30.0], [24.5, 31.4], 15.9, GLASS),
        ([13.4, 19.1], [17.8, 24.5], 15.9, PALE),
        ([11.0, 13.9], [22.3, 26.5], 19.0, PALE),
        ([30.0, 31.4], [24.5, 25.9], 13.4, PALE),
        ([30.0, 31.4], [30.0, 31.4], 13.4, PALE),
    ] {
        kit.body.extrude(&block(u, v), 0.0, top, walls, ROOF);
        kit.solid(&block(u, v));
    }
    let columns = [at(30.7, 27.0), at(30.7, 28.9)];
    kit.posts(&columns, 0.5);
    let b = &mut kit.body;
    // The barrel roof, as a low gable on the wing.
    b.roof(
        at(17.7, 50.5),
        [37.6, 11.4],
        MARKET - 90.0,
        [15.9, 17.6],
        false,
        [METAL, METAL],
    );
    // The entrance frame's head.
    b.extrude(&block([30.0, 31.4], [24.5, 31.4]), 13.4, 15.9, PALE, ROOF);

    let s = &mut kit.fine;
    s.columns(&columns, 1.0, 0.0, 13.4, PALE);
    let [_, door, ..] = faces([30.0, 31.4], [24.5, 31.4]);
    let [x, z] = door.point(3.45, 0.0);
    s.sign(
        [x, 14.15, z],
        MARKET,
        [6.6, 1.0, 0.06],
        "SAN JOSE MUSEUM OF ART",
        0.38,
        [PALE, INK],
    );

    // The plaza front: nine bays of arcade, a window over each, and the
    // banner.
    let [_, plaza, ..] = faces([0.9, 34.4], [31.4, 69.6]);
    for k in 0..9 {
        let along = 1.5 + 3.91 * (f64::from(k) + 0.5);
        plaza.slab(s, along, 3.0, [0.0, 4.6], PROUD, SHADE);
        plaza.window(s, along, 1.1, [5.0, 6.3]);
    }
    for (along, y, width, text, letter) in [
        (19.1, 7.0, 35.0, "MUSEUM OF ART", 2.5),
        (13.1, 10.6, 23.0, "SAN JOSE", 3.0),
    ] {
        let [x, z] = plaza.point(along, 0.03);
        s.sign(
            [x, y, z],
            MARKET,
            [width, 3.6, 0.12],
            text,
            letter,
            [BANNER, WHITE],
        );
    }
}
