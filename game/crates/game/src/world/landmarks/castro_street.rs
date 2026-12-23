//! What the blocks of small shops along Castro Street in Mountain View
//! share: the line of the street, and a shop front drawn from a few
//! numbers: its parapet, its colors, the glass between its piers, an awning,
//! its windows upstairs and a sign.
//!
//! Every front's place, width, depth and parapet are OpenStreetMap's
//! outlines and the public survey from the air of 2020 (USGS 3DEP, Santa
//! Clara County), to a quarter of a meter. Colors are by eye from
//! photographs on Wikimedia Commons where they show the front, and plain
//! elsewhere. The shops' names are made up.

use super::kit::{rect, Finish, Kit, Room};
use super::office_walls::{Frame, Wall};

/// The bearing Castro Street runs south on. In its axes u is meters south
/// along it and v meters west of its middle.
pub(super) const SOUTH: f64 = 206.2;
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: SOUTH,
};

/// Where what stands on the ground starts, m up: below the street's lower end.
pub(super) const UNDER: f64 = -2.0;
pub(super) const ROOF: Finish = Finish::Deck(0);
pub(super) const DARK: Finish = Finish::Paint(0x2B2A2A, 0.6, 0.2);
pub(super) const CREAM: Finish = Finish::Paint(0xEFE9DA, 0.8, 0.0);
const SHOP: Finish = Finish::Glass {
    room: Room::Dining,
    tint: 0x22292D,
    floor: 4.0,
    ground: 4.0,
};
pub(super) const UPSTAIRS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x222A30,
    floor: 3.6,
    ground: 4.4,
};

pub(super) const fn paint(rgb: u32) -> Finish {
    Finish::Paint(rgb, 0.85, 0.0)
}

/// One side of a block, measured from a landmark's point on it.
#[derive(Clone, Copy)]
pub(super) struct Side {
    /// Where the point is: m south along the street and west of its middle.
    pub at: [f64; 2],
    /// How much the ground rises for each meter south.
    pub rise: f64,
}

impl Side {
    /// 1 where the buildings stand west of the street, -1 east of it.
    fn west(self) -> f64 {
        self.at[1].signum()
    }

    /// The height of the ground `south` m along over the point's.
    pub(super) fn ground(self, south: f64) -> f64 {
        (south - self.at[0]) * self.rise
    }

    /// `back` m from the middle of the street, away from it.
    fn axes(self, south: f64, back: f64) -> [f64; 2] {
        [south - self.at[0], back * self.west() - self.at[1]]
    }

    pub(super) fn at(self, south: f64, back: f64) -> [f64; 2] {
        let [u, v] = self.axes(south, back);
        AXES.at(u, v)
    }

    pub(super) fn up(self, south: f64, y: f64, back: f64) -> [f64; 3] {
        let [x, z] = self.at(south, back);
        [x, self.ground(south) + y, z]
    }

    /// The rectangle over [from, to] m south and [from, to] m back.
    pub(super) fn block(self, [s0, s1]: [f64; 2], [b0, b1]: [f64; 2]) -> Vec<[f64; 2]> {
        [[s0, b0], [s1, b0], [s1, b1], [s0, b1]]
            .map(|[s, b]| self.at(s, b))
            .to_vec()
    }

    /// The way the fronts look.
    pub(super) fn facing(self) -> f64 {
        SOUTH - 90.0 * self.west()
    }

    /// The front wall `back` m from the middle of the street.
    pub(super) fn front(self, [s0, s1]: [f64; 2], back: f64) -> Wall {
        let (a, b) = (self.axes(s0, back), self.axes(s1, back));
        if self.west() > 0.0 {
            AXES.wall(a, b)
        } else {
            AXES.wall(b, a)
        }
    }

    /// The end wall at `south` m, over [from, to] m back: a block's north
    /// end or its south one.
    pub(super) fn end(self, south: f64, [b0, b1]: [f64; 2], north: bool) -> Wall {
        let (a, b) = (self.axes(south, b0), self.axes(south, b1));
        // Round the building clockwise its north end runs east.
        if north == (self.west() > 0.0) {
            AXES.wall(b, a)
        } else {
            AXES.wall(a, b)
        }
    }

    /// A plain building behind the fronts, by [south], [back] and height.
    pub(super) fn behind(
        self,
        kit: &mut Kit,
        south: [f64; 2],
        back: [f64; 2],
        height: f64,
        wall: Finish,
    ) {
        let outline = self.block(south, back);
        let y = self.ground((south[0] + south[1]) / 2.0);
        kit.body.extrude(&outline, UNDER, y + height, wall, ROOF);
        kit.solid(&outline);
    }
}

/// A shop front and the building behind it.
pub(super) struct Front {
    /// The parapet's line from its north end to its south: [m south, m up].
    pub top: &'static [[f64; 2]],
    /// The front and the back of the building, m from the street's middle.
    pub back: [f64; 2],
    /// The height of its roof behind the parapet.
    pub roof: f64,
    pub wall: Finish,
    pub trim: Finish,
    pub awning: Option<u32>,
    /// Rows of windows upstairs: their sills, how many and their size.
    pub windows: &'static [(f64, usize, [f64; 2])],
    pub name: &'static str,
}

/// The heads of the shop windows, the signs over them and their tops.
const HEAD: f64 = 3.1;
const BAND: [f64; 2] = [3.25, 4.0];

impl Front {
    pub(super) fn span(&self) -> [f64; 2] {
        [self.top[0][0], self.top[self.top.len() - 1][0]]
    }

    pub(super) fn draw(&self, kit: &mut Kit, side: Side) {
        self.shell(kit, side);
        let wall = side.front(self.span(), self.back[0]);
        let y = side.ground((self.span()[0] + self.span()[1]) / 2.0);
        shop(kit, wall, y, self.trim, self.awning);
        sign(kit, wall, y, self.name, self.trim);
        for &(sill, count, size) in self.windows {
            row(kit, wall, count, y + sill, size, self.trim);
        }
    }

    /// The building and its parapet, without what is on the front.
    pub(super) fn shell(&self, kit: &mut Kit, side: Side) {
        let [s0, s1] = self.span();
        let [front, back] = self.back;
        let middle = (s0 + s1) / 2.0;
        let y = side.ground(middle);
        let outline = side.block([s0, s1], [front + 0.1, back]);
        kit.body
            .extrude(&outline, UNDER, y + self.roof, self.wall, ROOF);
        kit.solid(&side.block([s0, s1], [front, back]));
        // The face: right is north as one looks west, south looking east.
        let across = |s: f64| (middle - s) * side.west();
        let mut face = vec![[across(s1), -1.0], [across(s0), -1.0]];
        face.extend(self.top.iter().map(|&[s, up]| [across(s), up]));
        let [x, z] = side.at(middle, front + 0.2);
        kit.body
            .upright(&face, [x, y, z], side.facing(), 0.4, self.wall);
        for w in self.top.windows(2) {
            let end = |[s, up]: [f64; 2]| {
                let [x, z] = side.at(s, front + 0.1);
                [x, y + up, z]
            };
            kit.fine.bar(end(w[0]), end(w[1]), 0.3, self.trim);
        }
    }
}

/// A glass ground floor along a wall whose ground is `y` m up: piers and a
/// band in `trim` standing out of the glass, a base under it, a door in the
/// middle and an awning.
pub(super) fn shop(kit: &mut Kit, wall: Wall, y: f64, trim: Finish, awning: Option<u32>) {
    let length = wall.length();
    let bays = ((length - 0.6) / 4.4).round().max(1.0);
    let bay = (length - 0.6) / bays;
    let facing = wall.facing();
    let middle = length / 2.0;
    let f = &mut kit.fine;
    wall.pane(f, middle, y + 0.3, [length - 0.5, HEAD - 0.3], SHOP);
    wall.lines(f, &[y + 2.4], 0.09, DARK);
    wall.uprights(f, (bays * 3.0) as usize, [y + 0.3, y + HEAD], 0.09, DARK);
    let block = |along: f64, out: f64, size: [f64; 2]| rect(wall.at(along, out), size, facing);
    f.extrude(
        &block(middle, 0.12, [0.24, length]),
        y + HEAD,
        y + BAND[1],
        trim,
        trim,
    );
    f.extrude(
        &block(middle, 0.1, [0.16, length - 0.2]),
        UNDER,
        y + 0.45,
        DARK,
        DARK,
    );
    for k in 0..=bays as usize {
        let along = 0.3 + bay * k as f64;
        f.extrude(
            &block(along, 0.14, [0.28, 0.5]),
            UNDER,
            y + HEAD,
            trim,
            trim,
        );
    }
    let along = 0.3 + bay * ((bays / 2.0).floor() + 0.5);
    let [x, z] = wall.at(along, 0.24);
    f.doors([x, y, z], facing, [1.7, 2.3], [DARK, SHOP]);
    if let Some(rgb) = awning {
        let over = block(middle, 0.85, [1.4, length - 0.7]);
        let heights = [y + 2.55, y + 3.3];
        f.slab(&over, heights, facing + 180.0, 0.12, paint(rgb));
    }
}

/// A shop's name on its band, light on a dark `band` and dark on a light one.
pub(super) fn sign(kit: &mut Kit, wall: Wall, y: f64, name: &str, band: Finish) {
    let ink = match band {
        Finish::Paint(rgb, ..) if rgb >> 8 & 255 < 0x90 => CREAM,
        _ => DARK,
    };
    let [x, z] = wall.at(wall.length() / 2.0, 0.26);
    let foot = [x, y + BAND[0] + 0.12, z];
    kit.fine
        .weighted_letters(foot, wall.facing(), name, 0.48, 0.16, ink);
}

/// `count` windows evenly along a wall, their sills `y` m up, in borders of
/// `trim`, each parted in two.
pub(super) fn row(kit: &mut Kit, wall: Wall, count: usize, y: f64, size: [f64; 2], trim: Finish) {
    let bay = wall.length() / count as f64;
    let f = &mut kit.fine;
    for k in 0..count {
        let along = bay * (k as f64 + 0.5);
        let [x, z] = wall.at(along, 0.09);
        let (half, height) = (size[0] / 2.0, size[1]);
        let border = [size[0] + 0.36, size[1] + 0.36];
        wall.pane(f, along, y - 0.18, border, trim);
        let glass = [[-half, 0.0], [half, 0.0], [half, height], [-half, height]];
        f.pane(&glass, [x, y, z], wall.facing(), UPSTAIRS);
        let bars = [
            [[0.0, 0.0], [0.0, height]],
            [[-half, height * 0.55], [half, height * 0.55]],
        ];
        let [x, z] = wall.at(along, 0.11);
        f.strokes([x, y, z], wall.facing(), &bars, 0.08, DARK);
    }
}

/// A corner shop's side street: glass for its first `shop` m from the
/// corner, a service door at the far end and windows upstairs.
pub(super) fn flank(kit: &mut Kit, side: Side, front: &Front, north: bool, glazed: f64) {
    let [s0, s1] = front.span();
    let south = if north { s0 } else { s1 };
    let [b0, b1] = front.back;
    let y = side.ground(south);
    let near = side.end(south, [b0, b0 + glazed], north);
    shop(kit, near, y, front.trim, front.awning);
    // A post fills the corner between the two shop fronts' piers.
    let post = rect(side.at(south, b0), [0.56, 0.56], SOUTH);
    kit.fine
        .extrude(&post, UNDER, y + BAND[1], front.trim, front.trim);
    let whole = side.end(south, [b0, b1], north);
    for &(sill, _, size) in front.windows {
        let count = ((b1 - b0) / 3.6).round() as usize;
        row(kit, whole, count, y + sill, size, front.trim);
    }
    let door = side.end(south, [b1 - 3.0, b1 - 1.0], north);
    let [x, z] = door.at(1.0, 0.05);
    let sheet = [[-0.6, 0.0], [0.6, 0.0], [0.6, 2.2], [-0.6, 2.2]];
    kit.fine.pane(&sheet, [x, y, z], door.facing(), DARK);
    kit.fine.service_door([x, y, z], door.facing(), 1.2);
}
