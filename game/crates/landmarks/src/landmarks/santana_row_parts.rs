//! What the buildings of Santana Row share: one frame of meters for the
//! whole street, and the pieces their fronts are made of, laid on the
//! walls a few triangles each: rows of windows with their rails, shop
//! fronts between piers, awnings and cornices.
//!
//! Sources for all of them: the outlines are OpenStreetMap's (©
//! OpenStreetMap contributors, ODbL). Eaves, parapets, towers and roofs
//! are measured on the United States Geological Survey's 2020 lidar survey
//! of the county (public domain). Fronts and colors are by eye from
//! photographs on Wikimedia Commons (category "Santana Row" and those under
//! it); no company's name is lettered.

use super::kit::{dir, inset, rect, Finish, Kit, Room, Shapes};
use super::office_walls::{Frame, Wall};

/// The streets here run with the compass: x east, z south.
const GRID: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 90.0,
};

pub(super) const WHITE: Finish = Finish::Paint(0xE9E6DC, 0.7, 0.0);
pub(super) const DARK: Finish = Finish::Paint(0x2E2D2C, 0.6, 0.2);
pub(super) const IRON: Finish = Finish::Ink {
    rgb: 0x23262A,
    under: 0x4A4A48,
    rough: 0.6,
    metal: 0.3,
};
pub(super) const FLAT: Finish = Finish::Deck(0);
/// Clay tile, and the timber under its eaves.
pub(super) const TILE: Finish = Finish::Tile(0x8E4B38);
pub(super) const EAVES: Finish = Finish::Paint(0x4A3930, 0.9, 0.0);
pub(super) const HOMES: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x2B333A,
    floor: 3.3,
    ground: 5.4,
};
pub(super) const SHOPS: Finish = Finish::Glass {
    room: Room::Shop,
    tint: 0x333A3E,
    floor: 5.4,
    ground: 5.4,
};

/// A building's own point in the street's frame, which its parts are
/// measured from.
#[derive(Clone, Copy)]
pub(super) struct Plot(pub [f64; 2]);

impl Plot {
    pub(super) fn at(self, [x, z]: [f64; 2]) -> [f64; 2] {
        [x - self.0[0], z - self.0[1]]
    }

    /// The rectangle over `x` and `z`, clockwise from its north-west.
    pub(super) fn span(self, [x0, x1]: [f64; 2], [z0, z1]: [f64; 2]) -> Vec<[f64; 2]> {
        [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
            .map(|p| self.at(p))
            .to_vec()
    }

    /// The wall from `a` to `b`, clockwise round its building.
    pub(super) fn wall(self, a: [f64; 2], b: [f64; 2]) -> Wall {
        GRID.wall(self.at(a), self.at(b))
    }
}

/// The walls of an outline given clockwise, already from its plot's point.
pub(super) fn walls(outline: &[[f64; 2]]) -> Vec<Wall> {
    GRID.walls(outline)
}

/// Middles of `count` equal bays between `from` and `to`.
pub(super) fn bays([from, to]: [f64; 2], count: usize) -> Vec<f64> {
    (0..count)
        .map(|k| from + (to - from) * (k as f64 + 0.5) / count as f64)
        .collect()
}

/// A sheet [width, height] m lying `out` m proud of a wall, `along` m from
/// its first corner, its foot `y` m up.
pub(super) fn sheet(
    s: &mut Shapes,
    wall: Wall,
    along: f64,
    y: f64,
    [w, h]: [f64; 2],
    out: f64,
    finish: Finish,
) {
    let [x, z] = wall.at(along, out);
    let half = w / 2.0;
    let outline = [[-half, 0.0], [half, 0.0], [half, h], [-half, h]];
    s.pane(&outline, [x, y, z], wall.facing(), finish);
}

/// Strokes `out` m proud of a wall, each end [along, up].
pub(super) fn marks(
    s: &mut Shapes,
    wall: Wall,
    out: f64,
    lines: &[[[f64; 2]; 2]],
    width: f64,
    finish: Finish,
) {
    let [x, z] = wall.at(0.0, out);
    // Seen from in front, a clockwise wall runs from right to left.
    let lines: Vec<_> = lines
        .iter()
        .map(|line| line.map(|[along, y]| [-along, y]))
        .collect();
    s.strokes([x, 0.0, z], wall.facing(), &lines, width, finish);
}

/// How windows look: the panel behind them that shows as their surround,
/// their glass and their bars.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub surround: Finish,
    pub glass: Finish,
    pub bars: Finish,
}

/// Windows `[width, height]` m at every one of `along` on each of the sills
/// `ys`.
pub(super) fn windows(
    s: &mut Shapes,
    wall: Wall,
    along: &[f64],
    ys: &[f64],
    [w, h]: [f64; 2],
    look: Look,
) {
    let mut bars = Vec::new();
    for &y in ys {
        for &a in along {
            sheet(
                s,
                wall,
                a,
                y - 0.15,
                [w + 0.36, h + 0.3],
                0.03,
                look.surround,
            );
            sheet(s, wall, a, y, [w, h], 0.05, look.glass);
            bars.push([[a, y], [a, y + h]]);
            bars.push([[a - w / 2.0, y + h * 0.68], [a + w / 2.0, y + h * 0.68]]);
        }
    }
    marks(s, wall, 0.07, &bars, 0.09, look.bars);
}

/// Iron rails before windows `w` m wide, on a shallow ledge.
pub(super) fn rails(s: &mut Shapes, wall: Wall, along: &[f64], ys: &[f64], w: f64) {
    let mut lines = Vec::new();
    for &y in ys {
        for &a in along {
            let ledge = rect(wall.at(a, 0.3), [0.6, w], wall.facing());
            s.extrude(&ledge, y - 0.14, y, IRON_LEDGE, IRON_LEDGE);
            let half = w / 2.0;
            for up in [0.1, 1.0] {
                lines.push([[a - half, y + up], [a + half, y + up]]);
            }
            for k in 0..=3 {
                let u = a - half + w * f64::from(k) / 3.0;
                lines.push([[u, y], [u, y + 1.0]]);
            }
        }
    }
    marks(s, wall, 0.61, &lines, 0.07, IRON);
}

const IRON_LEDGE: Finish = Finish::Paint(0x3A3A3A, 0.7, 0.2);

/// A shop front along `[from, to]` of a wall, from the ground to `top` m:
/// glass between `count` bays' piers, a dark foot and a transom.
pub(super) fn shops(
    s: &mut Shapes,
    wall: Wall,
    [from, to]: [f64; 2],
    top: f64,
    count: usize,
    pier: Finish,
) {
    let middle = (from + to) / 2.0;
    sheet(s, wall, middle, 0.0, [to - from, top], 0.05, SHOPS);
    let mut lines = vec![
        [[from, 0.2], [to, 0.2]],
        [[from, top * 0.72], [to, top * 0.72]],
    ];
    for a in bays([from, to], count) {
        lines.push([[a, 0.0], [a, top]]);
    }
    marks(s, wall, 0.07, &lines, 0.12, DARK);
    for k in 0..=count {
        let a = from + (to - from) * k as f64 / count as f64;
        let post = rect(wall.at(a, 0.15), [0.5, 0.9], wall.facing());
        s.extrude(&post, 0.0, top, pier, pier);
    }
}

/// Awnings `w` m wide sloping down to `y` m over the windows at `along`.
pub(super) fn awnings(
    s: &mut Shapes,
    wall: Wall,
    along: &[f64],
    y: f64,
    [w, rise]: [f64; 2],
    finish: Finish,
) {
    for &a in along {
        let cloth = rect(wall.at(a, 0.6), [1.15, w], wall.facing());
        s.slab(&cloth, [y, y + rise], wall.facing() + 180.0, 0.1, finish);
    }
}

/// A cornice round `outline`, standing `out` m out of it from `from` to
/// `to` m up; at the top of a wall let it rise a little past the roof.
pub(super) fn cornice(
    s: &mut Shapes,
    outline: &[[f64; 2]],
    [from, to]: [f64; 2],
    out: f64,
    finish: Finish,
) {
    s.extrude(&inset(outline, -out), from, to, finish, FLAT);
}

/// A word down a blade that stands out of a wall at `along`: its letters
/// one under another from `top` m, `size` m tall, read from both ways
/// along the street.
pub(super) fn blade(
    s: &mut Shapes,
    wall: Wall,
    along: f64,
    [foot, top]: [f64; 2],
    word: &str,
    size: f64,
    [board, ink]: [Finish; 2],
) {
    let middle = wall.at(along, 1.3);
    let facing = wall.facing();
    s.extrude(
        &rect(middle, [size * 1.7, 0.4], facing),
        foot,
        top,
        board,
        board,
    );
    let step = (top - foot - 0.6) / word.chars().count() as f64;
    let side = dir(facing + 90.0) * 0.21;
    for (k, c) in word.chars().enumerate() {
        let y = top - 0.3 - step * (k as f64 + 0.5) - size / 2.0;
        for (sign, way) in [(1.0, facing + 90.0), (-1.0, facing - 90.0)] {
            let p = [middle[0] + side.x * sign, y, middle[1] + side.y * sign];
            s.weighted_letters(p, way, &c.to_string(), size, 0.16, ink);
        }
    }
}

/// The colors of the street's houses.
pub(super) const YELLOW: u32 = 0xD8BC78;
pub(super) const SAGE: u32 = 0xB4B8A2;
pub(super) const CREAM: u32 = 0xE0D3B4;
pub(super) const CLAY: u32 = 0xAF7C65;
pub(super) const SLATE: u32 = 0x8C9AA8;
pub(super) const PEACH: u32 = 0xD2AE94;
pub(super) const MAUVE: u32 = 0xA39794;
pub(super) const TAUPE: Finish = Finish::Stucco(0xB8AD9E);

/// One house of a block's rim: how far it runs, its color, the height of
/// its roof and whether its windows have rails.
pub(super) type House = ([f64; 2], u32, f64, bool);

/// A house of four storeys over its outline, its front on the wall `face`:
/// shops, three rows of windows and a cornice.
pub(super) fn house(kit: &mut Kit, outline: &[[f64; 2]], face: Wall, (_, rgb, top, railed): House) {
    let long = face.length();
    let count = (long / 4.6).round() as usize;
    let b = &mut kit.body;
    b.extrude(outline, 0.0, top, Finish::Stucco(rgb), FLAT);
    let trim = if rgb == CREAM || rgb == SAGE {
        DARK
    } else {
        WHITE
    };
    cornice(b, outline, [top - 0.45, top + 0.05], 0.55, trim);
    let look = Look {
        surround: if rgb == CREAM { TAUPE } else { WHITE },
        glass: HOMES,
        bars: DARK,
    };
    let f = &mut kit.fine;
    let middles = bays([0.4, long - 0.4], count);
    windows(f, face, &middles, &[6.7, 9.9, 13.1], [2.1, 2.1], look);
    if railed {
        rails(f, face, &middles, &[9.85], 2.6);
    }
    let shop = (long / 6.0).round().max(1.0) as usize;
    shops(
        f,
        face,
        [0.5, long - 0.5],
        4.6,
        shop,
        if railed { WHITE } else { TAUPE },
    );
}
