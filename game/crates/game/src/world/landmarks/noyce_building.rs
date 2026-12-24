//! The Robert Noyce Building (1992) on Mission College Boulevard, by the
//! Montague Expressway: six floors of blue mirror glass in a thick white
//! frame, two wings meeting in a corner round the forecourt, dark notches
//! with blue balconies where the glass stops, and a pale blue box on the
//! roof. The map has it as one block 34 m tall with the plant and garages
//! behind it, which are drawn here as the low plain blocks they are.
//!
//! Sources: the outlines are OpenStreetMap's ways 37947213 (the building),
//! 37947209, 37947243, 37947231 and 37947223 (© OpenStreetMap contributors,
//! ODbL), simplified to a meter. Its top is Santa Clara County's 33.6 m; the
//! frame, the notches and the colors are by eye from photographs on
//! Wikimedia Commons (category "2200 Mission College Boulevard, Santa
//! Clara, California"). The low blocks' heights are guesses from their
//! floors; the garage takes its twins' 8.5 m. No photograph shows the south
//! side, which repeats the ribbon windows of the west.

use super::kit::{bearing, dir, inset, rect, Finish, Kit, Room, Shapes};
use super::trim::curtain;
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

pub const NOYCE_BUILDING: Landmark = Landmark {
    name: "Robert Noyce Building",
    at: (37.3870, -121.9638),
    replaces: &[Replace::Containing(37.387585, -121.963461)],
    bounds: [[-163.0, -2.5, -127.0], [124.5, 35.0, 286.0]],
    build,
};

const WHITE: Finish = Finish::Panels {
    rgb: 0xE6E6E2,
    size: [3.0, 2.15],
    joint: 0.04,
    tone: 0.12,
};
const FRAME: Finish = Finish::Paint(0xE6E6E2, 0.75, 0.0);
const MIRROR: u32 = 0x2C5CA6;
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: MIRROR,
    floor: FLOOR as f32,
    ground: FOOT as f32,
};
/// The ribbon windows, the arcade and the notches.
const DARK: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x2A3A50,
    floor: FLOOR as f32,
    ground: FOOT as f32,
};
const GRID: Finish = Finish::Ink {
    rgb: 0x9FB7DC,
    under: MIRROR,
    rough: 0.4,
    metal: 0.3,
};
const BALCONY: Finish = Finish::Paint(0x35528F, 0.5, 0.2);
/// The box on the roof.
const PENTHOUSE: Finish = Finish::Paint(0x5FA6C8, 0.5, 0.2);
const ROOF: Finish = Finish::Deck(0);

/// The arcade's height, a floor's, the glass's top, the frame's and the
/// roof box's.
const FOOT: f64 = 4.6;
const FLOOR: f64 = 4.1;
const GLASS_TOP: f64 = 25.1;
const TOP: f64 = 27.4;
const BOX_TOP: f64 = 33.6;

/// The building, from its east corner round by the north, the forecourt's
/// corner third.
const PLAN: [[f64; 2]; 6] = [
    [94.7, -70.6],
    [69.4, -119.1],
    [17.4, -92.0],
    [0.5, -124.6],
    [-46.4, -100.2],
    [-4.2, -19.1],
];

/// One face, from `a` on the right to `b` on the left as seen from in
/// front.
#[derive(Clone, Copy)]
struct Face {
    a: DVec2,
    b: DVec2,
}

impl Face {
    fn new(a: [f64; 2], b: [f64; 2]) -> Self {
        Self {
            a: a.into(),
            b: b.into(),
        }
    }

    fn length(self) -> f64 {
        self.a.distance(self.b)
    }

    fn facing(self) -> f64 {
        bearing(self.a.to_array(), self.b.to_array()) - 90.0
    }

    /// The point `t` m along from `a` and `out` m before the face.
    fn at(self, t: f64, out: f64) -> [f64; 2] {
        let along = (self.b - self.a).normalize();
        (self.a + along * t + dir(self.facing()) * out).to_array()
    }

    /// A plate from `t` to `t` m along, `out` to `out` m before the face
    /// and `h` to `h` m up.
    fn plate(self, s: &mut Shapes, t: [f64; 2], out: [f64; 2], h: [f64; 2], finish: Finish) {
        let middle = self.at((t[0] + t[1]) / 2.0, (out[0] + out[1]) / 2.0);
        let size = [t[1] - t[0], out[1] - out[0]];
        let plan = rect(middle, size, self.facing() + 90.0);
        s.extrude(&plan, h[0], h[1], finish, finish);
    }

    /// Mirror glass from `t` to `t` m along, ruled in squares, over an
    /// arcade on white columns.
    fn mirror(self, kit: &mut Kit, t: [f64; 2]) {
        self.plate(&mut kit.body, t, [-0.3, 0.12], [FOOT, GLASS_TOP], GLASS);
        self.plate(&mut kit.body, t, [-0.3, 0.12], [0.0, FOOT - 0.9], DARK);
        let ends = [self.at(t[0], 0.12), self.at(t[1], 0.12)];
        let rows = [FOOT, GLASS_TOP, GLASS_TOP];
        curtain(
            &mut kit.fine,
            ends,
            self.facing(),
            rows,
            [2.05, FLOOR / 2.0, 0.11],
            GRID,
        );
        let count = ((t[1] - t[0]) / 8.5).round();
        for k in 0..=count as usize {
            let c = t[0] + 0.5 + (t[1] - t[0] - 1.0) * k as f64 / count;
            let column = [c - 0.45, c + 0.45];
            self.plate(&mut kit.body, column, [-0.2, 0.5], [0.0, FOOT], FRAME);
        }
    }

    /// A dark notch from `t` to `t` m along with white floors across it and
    /// blue balconies on two of them.
    fn notch(self, kit: &mut Kit, t: [f64; 2]) {
        let b = &mut kit.body;
        self.plate(b, t, [-0.3, 0.12], [0.0, GLASS_TOP], DARK);
        for k in 0..5 {
            let y = FOOT + FLOOR * f64::from(k);
            self.plate(b, t, [-0.2, 0.3], [y - 0.6, y + 0.4], FRAME);
        }
        for floor in [2.0, 4.0] {
            let y = FOOT + FLOOR * floor;
            let wide = [t[0] - 0.6, t[1] + 0.6];
            self.plate(b, wide, [0.1, 2.0], [y - 0.5, y - 0.1], FRAME);
            self.plate(b, wide, [0.2, 2.1], [y - 0.1, y + 1.1], BALCONY);
        }
    }

    /// Ribbons of windows from `t` to `t` m along, one to a floor.
    fn ribbons(self, kit: &mut Kit, t: [f64; 2]) {
        for k in 0..6 {
            let y = 1.3 + 4.35 * f64::from(k);
            self.plate(&mut kit.body, t, [-0.3, 0.12], [y, y + 1.9], DARK);
        }
    }

    /// The white frame standing out along the top and down the ends the
    /// face keeps.
    fn frame(self, kit: &mut Kit, ends: [bool; 2]) {
        let long = self.length();
        let b = &mut kit.body;
        self.plate(b, [0.0, long], [-0.3, 0.45], [GLASS_TOP, TOP], FRAME);
        for (keep, t) in ends.into_iter().zip([[0.0, 1.9], [long - 1.9, long]]) {
            if keep {
                self.plate(b, t, [-0.3, 0.45], [0.0, GLASS_TOP], FRAME);
            }
        }
    }
}

fn build(kit: &mut Kit) {
    kit.body.extrude(&PLAN, 0.0, TOP, WHITE, ROOF);
    kit.solid(&PLAN);
    let face = |i: usize, j: usize| Face::new(PLAN[i], PLAN[j]);

    // The two faces round the forecourt, a notch by their corner.
    let east = face(2, 1);
    let long = east.length();
    east.frame(kit, [false, true]);
    east.notch(kit, [1.6, 8.6]);
    east.mirror(kit, [9.2, long - 1.9]);
    let west = face(3, 2);
    let long = west.length();
    west.frame(kit, [true, false]);
    west.mirror(kit, [1.9, long - 0.6]);

    // The west wing's end: glass, a notch, a white stair tower, ribbons.
    let end = face(4, 3);
    let long = end.length();
    end.frame(kit, [true, true]);
    end.mirror(kit, [long - 20.5, long - 1.9]);
    end.notch(kit, [long - 29.0, long - 21.1]);
    let b = &mut kit.body;
    end.plate(
        b,
        [long - 37.0, long - 29.7],
        [-0.3, 1.2],
        [0.0, 28.6],
        FRAME,
    );
    end.ribbons(kit, [2.2, long - 37.4]);

    for (i, j) in [(5, 4), (0, 5), (1, 0)] {
        let side = face(i, j);
        side.ribbons(kit, [2.2, side.length() - 2.2]);
    }
    // The roof's box stands over the stair tower.
    let c = end.at(long - 28.0, -12.0);
    let plan = rect(c, [27.0, 17.0], end.facing() + 90.0);
    kit.body.extrude(&plan, TOP - 0.1, BOX_TOP, PENTHOUSE, ROOF);
    kit.body
        .extrude(&inset(&plan, -0.1), BOX_TOP - 0.4, BOX_TOP, FRAME, ROOF);

    low_blocks(kit);
}

/// What stands behind: the offices west of it, the plant, the garage and
/// the offices south of that.
fn low_blocks(kit: &mut Kit) {
    let office = |look: u8| Finish::Windows {
        kind: Kind::Office,
        look,
        floor: 4.4,
        ground: 5.0,
    };
    let garage = Finish::Windows {
        kind: Kind::Garage,
        look: 9,
        floor: 3.1,
        ground: 3.4,
    };
    for (outline, top, walls) in [
        (&OFFICES[..], 10.5, office(13)),
        (&PLANT[..], 14.5, WHITE),
        (&GARAGE[..], 8.5, garage),
        (&SOUTH[..], 14.0, office(13)),
    ] {
        kit.body.extrude(outline, 0.0, top, walls, ROOF);
        kit.solid(outline);
    }
}

const OFFICES: [[f64; 2]; 4] = [
    [-161.4, -50.2],
    [-73.4, -97.2],
    [-37.0, -29.3],
    [-125.0, 17.7],
];
const PLANT: [[f64; 2]; 10] = [
    [122.5, 59.3],
    [72.9, -32.4],
    [-37.0, 27.0],
    [-52.6, -1.8],
    [-134.5, 42.6],
    [-75.8, 150.9],
    [3.5, 108.0],
    [26.1, 149.7],
    [54.2, 134.5],
    [38.2, 104.9],
];
const GARAGE: [[f64; 2]; 6] = [
    [-71.1, 230.0],
    [10.0, 189.5],
    [12.2, 182.0],
    [-9.4, 142.4],
    [-94.9, 182.1],
    [-96.5, 190.3],
];
const SOUTH: [[f64; 2]; 4] = [[33.9, 253.3], [9.0, 207.6], [-48.0, 238.6], [-23.0, 284.3]];
