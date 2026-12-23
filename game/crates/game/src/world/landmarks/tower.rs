//! A tower of like floors from a few numbers: its walls, the terraces cut
//! into them and the balconies standing out of them, their rails, and the
//! frame drawn on its glass. The towers of flats round downtown are built
//! from it; each adds its own foot and crown.

use super::kit::{bearing, dir, Finish, Kit, Room, Shapes};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

/// A stack of terraces cut into a tower's side, or of balconies standing
/// out of it.
#[derive(Clone, Copy)]
pub(super) struct Bay {
    /// The side it is on: from this corner of the plan to the next.
    pub side: usize,
    /// Where it starts and ends, m along that side.
    pub along: [f64; 2],
    /// How far it is cut in, m: negative for balconies standing out.
    pub depth: f64,
    /// On every floor (1) or every other (2), from floor `first`.
    pub every: usize,
    pub first: usize,
}

/// A tower of like floors.
pub(super) struct Tower<'a> {
    /// Its corners in meters from the landmark's point, counter-clockwise
    /// seen from above, so each side looks to the right of its run.
    pub plan: &'a [[f64; 2]],
    /// The height its floors start at, how many there are, each one's
    /// height, and the top of the parapet.
    pub from: f64,
    pub floors: usize,
    pub floor: f64,
    pub top: f64,
    pub walls: Finish,
    /// The terraces' floors and the balconies.
    pub slab: Finish,
    pub rail: Finish,
    /// What the terraces' side walls are faced with.
    pub lining: Finish,
    /// The frame drawn on the glass: its ink, how wide its line at every
    /// floor and its mullions are, and how far apart these stand.
    pub frame: Option<(Finish, [f64; 3])>,
    /// Those cut into one side listed in their order along it. Two that
    /// meet, with `first` 0 and 1, make a checkerboard.
    pub bays: &'a [Bay],
}

/// How thick a balcony is and how high its rail stands.
const SLAB: f64 = 0.3;
pub(super) const RAIL: f64 = 1.05;

impl Tower<'_> {
    /// A side's start, the way it runs, its length and the bearing it faces.
    pub(super) fn side(&self, k: usize) -> (DVec2, DVec2, f64, f64) {
        let (a, b) = (self.plan[k], self.plan[(k + 1) % self.plan.len()]);
        let along = bearing(a, b);
        let length = DVec2::from(a).distance(DVec2::from(b));
        (a.into(), dir(along), length, along + 90.0)
    }

    /// The outline over [from, to] m along a side, from the wall to `depth`
    /// m behind it, or before it when negative.
    pub(super) fn block(&self, k: usize, [from, to]: [f64; 2], depth: f64) -> [[f64; 2]; 4] {
        let wall = [self.plan[k], self.plan[(k + 1) % self.plan.len()]];
        strip(wall, [from, to], depth)
    }

    /// The plan with its terraces cut out.
    fn carved(&self) -> Vec<[f64; 2]> {
        let mut outline = Vec::new();
        for (k, &corner) in self.plan.iter().enumerate() {
            outline.push(corner);
            let mut end = 0.0;
            for bay in self.bays.iter().filter(|b| b.side == k && b.depth > 0.0) {
                let [p, q, back_q, back_p] = self.block(k, bay.along, bay.depth);
                if end > 0.0 && bay.along[0] == end {
                    // It starts where the last one ended: one cut for both.
                    outline.pop();
                    outline.pop();
                } else {
                    outline.extend([p, back_p]);
                }
                outline.extend([back_q, q]);
                end = bay.along[1];
            }
        }
        outline
    }

    pub(super) fn build(&self, kit: &mut Kit) {
        kit.body
            .extrude(&self.carved(), self.from, self.top, self.walls, ROOF);
        let level = |k: usize| self.from + k as f64 * self.floor;
        for bay in self.bays {
            let outline = self.block(bay.side, bay.along, bay.depth);
            let cut = bay.depth > 0.0;
            for k in 0..self.floors {
                let y = level(k);
                if k % bay.every == bay.first {
                    if !cut || bay.every == 1 || k == 0 {
                        kit.body
                            .extrude(&outline, y - SLAB, y, self.slab, self.slab);
                    }
                    let [p, q, back_q, back_p] = outline;
                    let edges = if cut {
                        vec![[p, q]]
                    } else {
                        vec![[p, back_p], [back_p, back_q], [back_q, q]]
                    };
                    for edge in edges {
                        wall_pane(&mut kit.fine, edge, [0.0, 1.0], [y, y + RAIL], self.rail);
                    }
                } else if cut {
                    // Between two terraces the floor comes out to the wall,
                    // and its roof is the upper one's floor.
                    kit.body
                        .extrude(&outline, y, level(k + 1), self.walls, self.slab);
                }
            }
            if cut {
                kit.body
                    .extrude(&outline, level(self.floors), self.top, self.walls, ROOF);
                // The whole height at once: a floor that comes out hides it.
                let [p, q, back_q, back_p] = outline;
                for side in [[p, back_p], [back_q, q]] {
                    let up = [self.from, level(self.floors)];
                    wall_pane(&mut kit.signature, side, [0.0, 1.0], up, self.lining);
                }
            }
        }
        let Some((ink, [line, mullion, spacing])) = self.frame else {
            return;
        };
        for k in 0..self.plan.len() {
            let (a, _, length, facing) = self.side(k);
            let p = a + dir(facing) * 0.03;
            let at = [p.x, 0.0, p.y];
            let floors: Vec<_> = (0..=self.floors)
                .map(|f| [[0.0, level(f)], [length, level(f)]])
                .collect();
            kit.fine.strokes(at, facing, &floors, line, ink);
            let mut lines = Vec::new();
            let columns = (length / spacing).round().max(1.0);
            for u in (0..=columns as usize).map(|j| length * j as f64 / columns) {
                let open =
                    |b: &Bay| b.side == k && b.depth > 0.0 && b.along[0] < u && u < b.along[1];
                if !self.bays.iter().any(open) {
                    lines.push([[u, self.from], [u, self.top]]);
                }
            }
            kit.fine.strokes(at, facing, &lines, mullion, ink);
        }
    }
}

/// A grid of stone or concrete standing out of a tower's glass, half a meter
/// deep: bands at the floors, piers between the windows.
pub(super) struct Grid {
    /// On every floor (1) or every other (2).
    pub every: usize,
    /// The bands and the piers at the ends.
    pub band: Finish,
    pub pier: Finish,
    /// Panels lying on the glass: over each band, or at the floors that
    /// have none.
    pub sill: Finish,
}

impl Grid {
    /// Stands it on the wall from `a` to `b`, from `from` to `top` m up,
    /// with floors `floor` m apart and windows about `pitch` m apart.
    pub(super) fn on(
        &self,
        kit: &mut Kit,
        wall: [[f64; 2]; 2],
        [from, top]: [f64; 2],
        [floor, pitch]: [f64; 2],
    ) {
        let length = DVec2::from(wall[0]).distance(DVec2::from(wall[1]));
        let n = (length / pitch).round().max(1.0);
        let half = 0.14 * length / n;
        for k in 0..=n as usize {
            let u = length * k as f64 / n;
            let end = k == 0 || k == n as usize;
            let (finish, out) = if end {
                (self.band, 0.42)
            } else {
                (self.pier, 0.3)
            };
            let across = [(u - half).max(0.0), (u + half).min(length)];
            kit.body
                .extrude(&strip(wall, across, -out), from, top, finish, finish);
        }
        let floors = ((top - from) / floor).round() as usize;
        for k in 0..=floors {
            let y = from + k as f64 * floor;
            let banded = k % self.every == 0 || k == floors;
            if banded {
                let band = strip(wall, [0.0, length], -0.45);
                let (low, high) = ((y - 0.25).max(from), (y + 0.5).min(top));
                kit.body.extrude(&band, low, high, self.band, self.band);
            }
            if k < floors && (!banded || self.every == 1) {
                let up = if banded {
                    [y + 0.5, y + 1.0]
                } else {
                    [y - 0.3, y + 0.5]
                };
                wall_pane(&mut kit.fine, wall, [0.0, 1.0], up, self.sill);
            }
        }
    }
}

/// The outline over [from, to] m along the wall from `a` to `b`, which
/// looks to the right of that way, from the wall to `depth` m behind it, or
/// before it when negative.
pub(super) fn strip([a, b]: [[f64; 2]; 2], [from, to]: [f64; 2], depth: f64) -> [[f64; 2]; 4] {
    let along = bearing(a, b);
    let inward = dir(along + 90.0) * -depth;
    let [p, q] = [from, to].map(|u| DVec2::from(a) + dir(along) * u);
    [p, q, q + inward, p + inward].map(|p| p.to_array())
}

/// A flat pane on the wall from `a` to `b`, which looks to the right of
/// that way, over `across`, a share of its length, and `up` m, 3 cm proud.
pub(super) fn wall_pane(
    s: &mut Shapes,
    [a, b]: [[f64; 2]; 2],
    across: [f64; 2],
    [low, high]: [f64; 2],
    finish: Finish,
) {
    let facing = bearing(a, b) + 90.0;
    let (a, b) = (DVec2::from(a), DVec2::from(b));
    let p = a + dir(facing) * 0.03;
    let [u, v] = across.map(|t| t * a.distance(b));
    let outline = [[u, 0.0], [v, 0.0], [v, high - low], [u, high - low]];
    s.pane(&outline, [p.x, low, p.y], facing, finish);
}

/// A row of panes `width` m wide about `spacing` m apart along the wall
/// from `a` to `b`: shop windows between piers, or a floor's windows.
pub(super) fn windows(
    s: &mut Shapes,
    wall: [[f64; 2]; 2],
    up: [f64; 2],
    [width, spacing]: [f64; 2],
    finish: Finish,
) {
    let length = DVec2::from(wall[0]).distance(DVec2::from(wall[1]));
    let n = (length / spacing).round().max(1.0);
    let half = (width / length / 2.0).min(0.46 / n);
    for k in 0..n as usize {
        let mid = (k as f64 + 0.5) / n;
        wall_pane(s, wall, [mid - half, mid + half], up, finish);
    }
}

/// Glass doors `at` a share of the way along the wall from `a` to `b`.
pub(super) fn entrance(kit: &mut Kit, [a, b]: [[f64; 2]; 2], at: f64) {
    let facing = bearing(a, b) + 90.0;
    let p = DVec2::from(a).lerp(DVec2::from(b), at) + dir(facing) * 0.06;
    kit.fine
        .doors([p.x, 0.0, p.y], facing, [3.0, 2.6], [DARK, LOBBY]);
}

/// Every wall of an outline, from each corner to the next.
pub(super) fn walls(outline: &[[f64; 2]]) -> impl Iterator<Item = [[f64; 2]; 2]> + '_ {
    (0..outline.len()).map(|k| [outline[k], outline[(k + 1) % outline.len()]])
}

pub(super) const ROOF: Finish = Finish::Deck(1);
pub(super) const DARK: Finish = Finish::Paint(0x262C34, 0.5, 0.0);
pub(super) const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x4A5660,
    floor: 5.0,
    ground: 5.0,
};
pub(super) const SHOP: Finish = Finish::Glass {
    room: Room::Shop,
    tint: 0x3E4A52,
    floor: 5.0,
    ground: 5.0,
};
/// Glass rails.
pub(super) const GLASS_RAIL: Finish = Finish::Paint(0x86A0AA, 0.15, 0.2);
pub(super) const WHITE: Finish = Finish::Paint(0xE6E8E8, 0.7, 0.0);

/// Glass of a tint that gives back the sky, its rooms dark by day.
pub(super) const fn mirror(tint: u32, floor: f64, from: f64) -> Finish {
    Finish::Glass {
        room: Room::Service,
        tint,
        floor: floor as f32,
        ground: from as f32,
    }
}

/// Pale precast or stone with punched windows.
pub(super) const fn precast(floor: f64, from: f64) -> Finish {
    Finish::Windows {
        kind: Kind::Office,
        look: 67,
        floor: floor as f32,
        ground: from as f32,
    }
}

/// Balconies on a side, on every floor or every other.
pub(super) const fn balconies(
    side: usize,
    along: [f64; 2],
    out: f64,
    every: usize,
    first: usize,
) -> Bay {
    Bay {
        side,
        along,
        depth: -out,
        every,
        first,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terraces_are_cut_out_of_the_plan_and_balconies_are_not() {
        // 10 m square, counter-clockwise seen from above.
        let plan = [[0.0, 0.0], [0.0, 10.0], [10.0, 10.0], [10.0, 0.0]];
        let bay = |along, depth| Bay {
            side: 1,
            along,
            depth,
            every: 1,
            first: 0,
        };
        // Two terraces that meet, and a balcony.
        let bays = [
            bay([2.0, 4.0], 2.0),
            bay([4.0, 5.0], 2.0),
            bay([6.0, 8.0], -1.0),
        ];
        let tower = Tower {
            plan: &plan,
            from: 0.0,
            floors: 1,
            floor: 3.0,
            top: 3.0,
            walls: ROOF,
            slab: ROOF,
            rail: ROOF,
            lining: ROOF,
            frame: None,
            bays: &bays,
        };
        let outline = tower.carved();
        let n = outline.len();
        let area: f64 = (0..n)
            .map(|k| DVec2::from(outline[k]).perp_dot(DVec2::from(outline[(k + 1) % n])))
            .sum::<f64>()
            / 2.0;
        assert!((area.abs() - 94.0).abs() < 1e-9, "{area}");
        assert_eq!(n, 8, "one cut for both: {outline:?}");
        // The balcony stands outside the south wall.
        let balcony = tower.block(1, [6.0, 8.0], -1.0);
        assert!(balcony.iter().all(|p| p[1] >= 10.0 - 1e-9), "{balcony:?}");
    }
}

/// White or tan precast standing a third of a meter out of a tower's glass,
/// so its windows lie deep.
pub(super) struct Precast {
    pub finish: Finish,
    /// Its foot and its top, and how high each floor is.
    pub from: f64,
    pub top: f64,
    pub floor: f64,
    /// Each floor's window sill and head, m over that floor.
    pub window: [f64; 2],
}

impl Precast {
    /// Stands it on the wall from `a` to `b`: whole piers between the
    /// `columns` of windows, given in meters along the wall in their order,
    /// and a band under each floor's.
    pub(super) fn on(&self, kit: &mut Kit, wall: [[f64; 2]; 2], columns: &[[f64; 2]]) {
        let length = DVec2::from(wall[0]).distance(DVec2::from(wall[1]));
        let ends = columns.iter().map(|c| c[1]);
        let starts = columns.iter().map(|c| c[0]);
        for (from, to) in [-0.34]
            .into_iter()
            .chain(ends)
            .zip(starts.chain([length + 0.34]))
        {
            let pier = strip(wall, [from, to], -0.35);
            kit.body
                .extrude(&pier, self.from, self.top, self.finish, self.finish);
        }
        for [from, to] in columns {
            let mid = (from + to) / 2.0 / length;
            let across = [mid - 0.05 / length, mid + 0.05 / length];
            wall_pane(&mut kit.fine, wall, across, [self.from, self.top], DARK);
        }
        let [sill, head] = self.window;
        let band = strip(wall, [-0.36, length + 0.36], -0.37);
        for k in 0..=((self.top - self.from) / self.floor) as usize {
            let y = self.from + k as f64 * self.floor;
            let (low, high) = (y + head - self.floor, y + sill);
            let (low, high) = (low.max(self.from), high.min(self.top));
            kit.body.extrude(&band, low, high, self.finish, self.finish);
        }
    }
}
