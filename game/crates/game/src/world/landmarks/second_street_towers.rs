//! The two white office towers where Santa Clara Street crosses 2nd Street,
//! San José: 75 East Santa Clara Street on the south side and 4 North 2nd
//! Street on the north. Twelve floors of white precast, a deep dark window
//! with an arched head in every bay, set in pairs, stand on an arcade of
//! tall round arches, one to each pair, round a dark lobby; a sloping
//! ribbed roof of grey-tan metal runs round the top.
//!
//! Sources: the outlines are OpenStreetMap's (ways 34852504 and 34852509;
//! © OpenStreetMap contributors, ODbL). The heights (cornices 52.3 and
//! 50.1 m, sloping roofs 57.0 and 55.1 m) are measured from the 2020 USGS
//! 3DEP lidar survey of the county. Windows, arches and colors are by eye
//! from photographs on Wikimedia Commons, for shape and color only: of the
//! south tower's east side, whose windows the other sides repeat, and of
//! the arcade along 2nd Street.

use super::kit::{arch_curve, dir, inset, Finish, Kit, Room};
use super::office_walls::{glass, paint, Frame, Walls, ROOF};
use super::{Landmark, Replace};

pub const SOUTH_TOWER: Landmark = Landmark {
    name: "75 East Santa Clara Street",
    at: (37.33709, -121.88941),
    replaces: &[Replace::Containing(37.33709, -121.88941)],
    bounds: [[-30.0, -1.5, -30.0], [30.0, 59.0, 30.0]],
    build: |kit| {
        let tower = Tower {
            bearing: 59.2,
            u: [-20.1, 21.3],
            v: [-17.2, 19.5],
            windows: [16, 14],
            floor: 3.75,
            cornice: 52.3,
            brow: 57.0,
            plant: ([-12.0, 14.0], [-9.0, 12.0], 57.6),
        };
        tower.build(kit);
    },
};

pub const NORTH_TOWER: Landmark = Landmark {
    name: "4 North 2nd Street",
    at: (37.33758, -121.88979),
    replaces: &[Replace::Containing(37.33758, -121.88979)],
    bounds: [[-32.0, -1.5, -32.0], [32.0, 57.0, 32.0]],
    build: |kit| {
        let tower = Tower {
            bearing: 59.4,
            u: [-19.2, 19.4],
            v: [-21.1, 22.9],
            windows: [14, 16],
            floor: 3.6,
            cornice: 50.1,
            brow: 55.1,
            plant: ([-7.0, 16.0], [-11.0, 15.0], 54.7),
        };
        tower.build(kit);
    },
};

const WHITE: Finish = paint(0xD6D6D2);
const JOINT: Finish = Finish::Ink {
    rgb: 0x9A9C9C,
    under: 0xD6D6D2,
    rough: 0.8,
    metal: 0.0,
};
const RIBBED: Finish = Finish::Paint(0x948A84, 0.6, 0.2);
const RIB: Finish = Finish::Paint(0x7C736E, 0.6, 0.2);
const LOBBY: Finish = glass(Room::Lobby, 0x20262C, ARCADE as f32, ARCADE as f32);
const FRAME: Finish = Finish::Paint(0x3A3E42, 0.5, 0.3);

/// The top of the arcade.
const ARCADE: f64 = 6.3;
const FLOORS: u32 = 12;
/// The piers between the windows.
const PIER: f64 = 0.62;
/// How far in the sloping roof runs, and from where.
const SLOPE: [f64; 2] = [0.6, 3.0];

struct Tower {
    /// The way u runs, along Santa Clara Street away from 2nd Street.
    bearing: f64,
    u: [f64; 2],
    v: [f64; 2],
    /// Windows a floor along u and along v.
    windows: [usize; 2],
    floor: f64,
    cornice: f64,
    /// The top of the sloping roof.
    brow: f64,
    plant: ([f64; 2], [f64; 2], f64),
}

impl Tower {
    fn build(&self, kit: &mut Kit) {
        let axes = Frame {
            origin: [0.0, 0.0],
            bearing: self.bearing,
        };
        let [[w, e], [n, s]] = [self.u, self.v];
        let plan = axes.block(self.u, self.v);
        let from = self.cornice - 1.0 - f64::from(FLOORS) * self.floor;
        let walls = Walls {
            from,
            floors: FLOORS,
            floor: self.floor,
            band: 1.2,
            cap: 0.8,
            bay: (e - w) / self.windows[0] as f64,
            pier: PIER,
            recess: 0.75,
        };
        let windows = glass(Room::Office, 0x1F2A3A, self.floor as f32, from as f32);
        walls.build(&mut kit.body, &plan, [WHITE, windows]);
        let b = &mut kit.body;
        b.extrude(
            &inset(&plan, -0.25),
            walls.head(),
            self.cornice,
            WHITE,
            ROOF,
        );
        let (u, v, top) = self.plant;
        b.extrude(&axes.block(u, v), self.cornice - 0.1, top, WHITE, ROOF);
        self.brow(kit, &axes);

        let corners = [[w, n], [e, n], [e, s], [w, s]];
        for (side, wall) in axes.walls(&corners).into_iter().enumerate() {
            let count = self.windows[side % 2];
            let (length, facing) = (wall.length(), wall.facing());
            let step = (length - PIER) / count as f64;
            let half = (step - PIER) / 2.0;

            // The arched heads: a corner cut off each end of every window's.
            for k in 0..count {
                let [x, z] = wall.at(PIER / 2.0 + step * (k as f64 + 0.5), -0.02);
                for floor in 1..=FLOORS {
                    let head = from + self.floor * f64::from(floor) + 0.02;
                    for end in [-half, half] {
                        let corner = [[end, 0.0], [end * 0.3, 0.0], [end, -0.36]];
                        kit.fine.pane(&corner, [x, head, z], facing, WHITE);
                    }
                }
            }
            // The precast comes in pieces two windows wide.
            let [x, z] = wall.at(length / 2.0, 0.03);
            let joints: Vec<_> = (1..count)
                .step_by(2)
                .map(|k| step * (k as f64 - count as f64 / 2.0))
                .map(|u| [[u, from], [u, self.cornice - 1.0]])
                .collect();
            kit.fine.strokes([x, 0.0, z], facing, &joints, 0.08, JOINT);

            // The arcade, an arch under each pair.
            let far = length / 2.0;
            let mut outline = vec![[-far, ARCADE], [-far, -1.0]];
            for k in (2..count).step_by(2) {
                let u = step * (k as f64 - count as f64 / 2.0);
                let wide = 2.0 * step - 1.1;
                outline.push([u - wide / 2.0, -1.0]);
                for [x, y] in arch_curve(wide, [3.1, wide / 2.0], 8) {
                    outline.push([u + x, y]);
                }
                outline.push([u + wide / 2.0, -1.0]);
            }
            outline.extend([[far, -1.0], [far, ARCADE]]);
            let [x, z] = wall.at(far, -0.4);
            kit.body.upright(&outline, [x, 0.0, z], facing, 0.8, WHITE);
            let piers: Vec<_> = (1..count)
                .step_by(2)
                .map(|k| wall.at(PIER / 2.0 + step * k as f64, -0.4))
                .collect();
            kit.posts(&piers, 0.5);
        }

        let lobby = inset(&plan, 2.6);
        kit.body.extrude(&lobby, 0.0, ARCADE + 0.1, LOBBY, ROOF);
        kit.solid(&lobby);
        // The ceiling of the arcade.
        kit.body
            .extrude(&inset(&plan, 0.3), ARCADE - 0.3, from + 0.1, WHITE, ROOF);
        for (a, b) in [([w + 2.6, s], [w + 2.6, n]), self.street()] {
            let wall = axes.wall(a, b);
            let [x, z] = wall.at(wall.length() / 2.0, 0.06);
            kit.fine
                .doors([x, 0.0, z], wall.facing(), [3.4, 2.7], [FRAME, LOBBY]);
        }
    }

    /// The lobby's wall toward Santa Clara Street, which runs between the
    /// towers.
    fn street(&self) -> ([f64; 2], [f64; 2]) {
        let [[w, e], [n, s]] = [self.u, self.v];
        if self.windows[0] > self.windows[1] {
            ([w, n + 2.6], [e, n + 2.6])
        } else {
            ([e, s - 2.6], [w, s - 2.6])
        }
    }

    /// The sloping roof: a piece on every side, cut to meet the next, with
    /// ribs up it.
    fn brow(&self, kit: &mut Kit, axes: &Frame) {
        let [[w, e], [n, s]] = [self.u, self.v];
        let ring = |by: f64| {
            [
                [w + by, n + by],
                [e - by, n + by],
                [e - by, s - by],
                [w + by, s - by],
            ]
        };
        let [outer, inner] = SLOPE.map(ring);
        let foot = self.cornice;
        for k in 0..4 {
            let j = (k + 1) % 4;
            let wall = axes.wall(outer[k], outer[j]);
            let piece = axes.plan(&[outer[k], outer[j], inner[j], inner[k]]);
            let inward = wall.facing() + 180.0;
            kit.body.sloped(
                &piece,
                foot - 0.5,
                [foot, self.brow],
                inward,
                RIBBED,
                RIBBED,
            );
            let run = SLOPE[1] - SLOPE[0];
            let count = ((wall.length() - 2.0 * run) / 1.5).round() as usize;
            let step = (wall.length() - 2.0 * run) / count as f64;
            for rib in 0..=count {
                let low = wall.at(run + step * rib as f64, 0.0);
                let up = dir(inward) * run;
                let from = [low[0], foot, low[1]];
                let to = [low[0] + up.x, self.brow, low[1] + up.y];
                kit.fine.bar(from, to, 0.16, RIB);
            }
        }
    }
}
