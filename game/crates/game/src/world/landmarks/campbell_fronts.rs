//! What the shop fronts along East Campbell Avenue share: a wall measured
//! from its left end as one faces it, windows with flat and arched heads,
//! rows of shop windows round a door, awnings, and the avenue's green lamp
//! posts with their banners.

use super::kit::{arch, dir, rect, Finish, Kit, Room, Shapes};
use super::san_pedro_parts::glazed;
use super::trim::bands;
use bevy::math::DVec2;

/// The rooms behind the glass.
pub(super) const SHOP: Finish = glass(Room::Shop);
pub(super) const DINING: Finish = glass(Room::Dining);
pub(super) const OFFICE: Finish = glass(Room::Office);
pub(super) const ROOMS: Finish = glass(Room::Residence);
pub(super) const LOBBY: Finish = glass(Room::Lobby);

pub(super) const FLAT_ROOF: Finish = Finish::Deck(0);
const COPING: Finish = Finish::Paint(0xE8E6DF, 0.7, 0.0);
const LAMP_GREEN: Finish = Finish::Paint(0x1E6B4E, 0.5, 0.1);
const GLOBE: Finish = Finish::Paint(0xF3F1E8, 0.4, 0.0);
const BANNER: Finish = Finish::Paint(0x2A5C93, 0.8, 0.0);
const BANNER_INK: Finish = Finish::Paint(0xE8D9B0, 0.8, 0.0);

const fn glass(room: Room) -> Finish {
    Finish::Glass {
        room,
        tint: 0x20272A,
        floor: 3.9,
        ground: 4.0,
    }
}

/// A wall as one faces it: x runs right from its left end, y up, and `out`
/// toward the viewer.
#[derive(Clone, Copy)]
pub(super) struct Face {
    pub left: [f64; 2],
    pub facing: f64,
}

impl Face {
    pub(super) fn p(self, x: f64, y: f64, out: f64) -> [f64; 3] {
        let p = DVec2::from(self.left) + dir(self.facing - 90.0) * x + dir(self.facing) * out;
        [p.x, y, p.y]
    }

    /// A block across `x` and up `y`, from `out[0]` to `out[1]` m proud of
    /// the wall.
    pub(super) fn block(
        self,
        s: &mut Shapes,
        x: [f64; 2],
        y: [f64; 2],
        out: [f64; 2],
        finish: Finish,
    ) {
        let [px, _, pz] = self.p((x[0] + x[1]) / 2.0, 0.0, (out[0] + out[1]) / 2.0);
        let plan = rect([px, pz], [out[1] - out[0], x[1] - x[0]], self.facing);
        s.extrude(&plan, y[0], y[1], finish, finish);
    }

    /// A window about `x`, `size` = [width, height] m over its sill, parted
    /// into `panes` = [columns, rows], in [glass, frame].
    pub(super) fn window(
        self,
        kit: &mut Kit,
        [x, sill]: [f64; 2],
        size: [f64; 2],
        panes: [u32; 2],
        look: [Finish; 2],
    ) {
        glazed(kit, self.p(x, sill, 0.0), self.facing, size, panes, look);
    }

    /// An arched window about `x`, `width` m wide, upright from its sill to
    /// `spring` and `rise` m more to its crown, in `columns` lights under a
    /// transom at the springing, in [glass, frame], and round its head a
    /// hood `hood` m deep in the third finish.
    pub(super) fn arched(
        self,
        kit: &mut Kit,
        [x, sill, spring]: [f64; 3],
        [width, rise, hood]: [f64; 3],
        columns: u32,
        [glass, frame, over]: [Finish; 3],
    ) {
        let outline = arch(width, [sill, spring], rise);
        let at = |out: f64| self.p(x, 0.0, out);
        let f = &mut kit.fine;
        f.pane(&outline, at(0.02), self.facing, glass);
        let mut lines: Vec<_> = outline.windows(2).map(|w| [w[0], w[1]]).collect();
        lines.push([outline[outline.len() - 1], outline[0]]);
        let half = width / 2.0;
        let radius = (half * half + rise * rise) / (2.0 * rise);
        for k in 1..columns {
            let u = width * f64::from(k) / f64::from(columns) - half;
            let top = spring + rise - radius + (radius * radius - u * u).sqrt();
            lines.push([[u, sill], [u, top]]);
        }
        lines.push([[-half, spring], [half, spring]]);
        f.strokes(at(0.04), self.facing, &lines, 0.1, frame);
        if hood > 0.0 {
            // Clear of the frame, following the arch.
            let grown = (half + hood) / half;
            let ring: Vec<_> = outline[1..outline.len() - 1]
                .iter()
                .map(|&[u, v]| [u * grown, spring + (v - spring) * grown + 0.05])
                .collect();
            let ring: Vec<_> = ring.windows(2).map(|w| [w[0], w[1]]).collect();
            f.strokes(at(0.05), self.facing, &ring, hood, over);
        }
    }

    /// Shop windows from `x[0]` to `x[1]`, up to `head`, in equal bays over
    /// a base `sill` m high, a pair of doors in bay `door`: in [glass,
    /// frame, base].
    pub(super) fn shop(
        self,
        kit: &mut Kit,
        x: [f64; 2],
        [sill, head]: [f64; 2],
        [bays, door]: [u32; 2],
        [glass, frame, base]: [Finish; 3],
    ) {
        let bay = (x[1] - x[0]) / f64::from(bays);
        for k in 0..bays {
            let middle = x[0] + bay * (f64::from(k) + 0.5);
            if k == door {
                let width = bay.min(1.9) - 0.3;
                let at = self.p(middle, 0.0, 0.08);
                kit.fine
                    .doors(at, self.facing, [width, 2.3], [frame, glass]);
                let over = [bay - 0.1, head - 2.45];
                self.window(kit, [middle, 2.45], over, [1, 1], [glass, frame]);
                continue;
            }
            let size = [bay - 0.1, head - sill];
            self.window(kit, [middle, sill], size, [1, 1], [glass, frame]);
            let edges = [middle - bay / 2.0, middle + bay / 2.0];
            self.block(&mut kit.fine, edges, [0.0, sill], [-0.1, 0.08], base);
        }
    }

    /// An awning over `x[0]` to `x[1]`, from `y[1]` at the wall down to
    /// `y[0]` at its edge, `reach` m out, with a valance.
    pub(super) fn awning(
        self,
        s: &mut Shapes,
        x: [f64; 2],
        y: [f64; 2],
        reach: f64,
        finish: Finish,
    ) {
        let [px, _, pz] = self.p((x[0] + x[1]) / 2.0, 0.0, reach / 2.0);
        let plan = rect([px, pz], [reach, x[1] - x[0]], self.facing);
        s.slab(&plan, y, self.facing + 180.0, 0.08, finish);
        self.block(
            s,
            x,
            [y[0] - 0.3, y[0] - 0.02],
            [reach - 0.07, reach],
            finish,
        );
    }
}

/// A shop's walls, `[sign, roof, top]` m: a band for its name from `sign` to
/// the parapet's top stands a little out over the windows.
pub(super) fn shell(kit: &mut Kit, plan: &[[f64; 2]], [sign, roof, top]: [f64; 3], walls: Finish) {
    kit.solid(plan);
    kit.body.extrude(plan, 0.0, roof, walls, FLAT_ROOF);
    bands(&mut kit.body, plan, [sign, top], 0.3, 0.0, walls);
    bands(
        &mut kit.fine,
        plan,
        [top - 0.05, top + 0.08],
        0.44,
        -0.1,
        COPING,
    );
}

/// A shop's name on that band, its middle `x` m along and its foot `y` m up.
pub(super) fn name(s: &mut Shapes, face: Face, x: f64, y: f64, text: &str, ink: Finish) {
    s.weighted_letters(face.p(x, y, 0.18), face.facing, text, 0.4, 0.16, ink);
}

/// A lamp post of the avenue at `at`, its two globes along the street and
/// its banner toward `facing`.
pub(super) fn lamp_post(kit: &mut Kit, [x, z]: [f64; 2], facing: f64) {
    let s = &mut kit.fine;
    s.extrude(
        &rect([x, z], [0.4, 0.4], 0.0),
        0.0,
        0.5,
        LAMP_GREEN,
        LAMP_GREEN,
    );
    s.columns(&[[x, z]], 0.16, 0.4, 4.1, LAMP_GREEN);
    s.bar([x - 0.5, 3.75, z], [x + 0.5, 3.75, z], 0.1, LAMP_GREEN);
    for side in [-0.45, 0.45] {
        let globe = [[0.0, 3.8], [0.17, 4.05], [0.2, 4.3], [0.0, 4.65]];
        s.turned([x + side, z], &globe, 6, 0.0, GLOBE);
    }
    let out = dir(facing) * 0.45;
    let board = rect([x + out.x, z + out.y], [0.7, 0.06], facing);
    s.extrude(&board, 2.3, 3.6, BANNER, BANNER);
    // The water tower on it, seen along the street.
    let mark = [[[-0.12, 0.1], [0.0, 0.55]], [[0.12, 0.1], [0.0, 0.55]]];
    let tank = [[[-0.06, 0.65], [0.06, 0.65]]];
    for (way, by) in [(90.0, 0.05), (270.0, -0.05)] {
        let at = [x + out.x + by, 2.6, z + out.y];
        s.strokes(at, way, &mark, 0.05, BANNER_INK);
        s.strokes(at, way, &tank, 0.26, BANNER_INK);
    }
    kit.posts(&[[x, z]], 0.25);
}
