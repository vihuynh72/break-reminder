//! The Family Justice Center Courthouse (ZGF Architects, 2016), between
//! North 1st and Market Streets along St. James Street: pale precast and
//! blue glass in tall stripes. A nine-floor slab along St. James Street
//! ends toward 1st Street in a wall of blue glass inside a pale portal,
//! and toward Market Street in a blank tower with a round seal; a wing as
//! tall runs north from it, with a lower block and a planted terrace in
//! the corner between them. A long flat canopy on round stone columns
//! leads from 1st Street to the door, beside a wall lettered with the
//! court's name.
//!
//! Sources: the outline is OpenStreetMap's way 435423228 (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter; the flagpoles are its
//! too. Santa Clara County's building outlines give 47.3 m to the top,
//! taken to be the plant on the roof: the parapet at 42.8 m, the portal,
//! the lower block, the terrace, the canopy and the base are measured on
//! photographs of the finished building (the precaster's and the
//! builder's project pages, and Wikimedia Commons), scaled by the outline,
//! for shape and color only.

use super::kit::{circle, dir, rect, Finish, Kit, Room, Shapes};
use super::st_james_square::{at, block, EAST, NORTH, SOUTH, WEST};
use super::{Landmark, Replace};

pub const FAMILY_JUSTICE_CENTER: Landmark = Landmark {
    name: "Family Justice Center Courthouse",
    at: (37.338984, -121.893841),
    replaces: &[Replace::Named("Family Justice Center Courthouse")],
    bounds: [[-56.0, -1.5, -48.0], [69.0, 47.5, 40.0]],
    build,
};

/// Precast panels with a travertine's grain.
const PRECAST: Finish = Finish::Panels {
    rgb: 0xDCD6CA,
    size: [3.2, 1.55],
    joint: 0.05,
    tone: 0.1,
};
/// The same stone on the canopy, its columns and the copings.
const STONE: Finish = Finish::Paint(0xDCD3C2, 0.8, 0.0);
/// Blue glass, too deep a blue to see much through.
const GLASS: Finish = Finish::Glass {
    room: Room::Service,
    tint: 0x4A92BE,
    floor: 4.75,
    ground: 4.4,
};
/// The dark line where the stripes shift under the top floor.
const JOINT: Finish = Finish::Ink {
    rgb: 0x1E3444,
    under: 0x6F8794,
    rough: 0.6,
    metal: 0.0,
};
/// The open joints between the panels.
const SEAM: Finish = Finish::Ink {
    rgb: 0xADA598,
    under: 0xDCD6CA,
    rough: 0.9,
    metal: 0.0,
};
/// The wood under the canopy and at the top of the portal.
const WOOD: Finish = Finish::Paint(0x8A4B2A, 0.6, 0.0);
/// The seals and the letters, cast in bronze.
const BRONZE: Finish = Finish::Paint(0x8E8474, 0.5, 0.3);
/// Planting on the terrace.
const HEDGE: Finish = Finish::Paint(0x5A6B34, 1.0, 0.0);
/// Plant on the roof, behind louvres.
const LOUVRES: Finish = Finish::Slats(0xA9A8A2, 0.7, 0.2);
/// Steel gates in the base.
const STEEL: Finish = Finish::Paint(0x7F8790, 0.6, 0.3);
const ROOF: Finish = Finish::Deck(0);

/// Heights: the top of the solid base, of the terrace, the lower block,
/// the canopy, the portal and the parapet.
const BASE: f64 = 4.3;
const TERRACE: f64 = 9.9;
const LOWER: f64 = 24.3;
const CANOPY: f64 = 10.1;
const PORTAL: f64 = 38.1;
const PARAPET: f64 = 42.8;

/// `count` stripes of glass between the points `a` and `b` of a face, in
/// `[u, v]`, from `from` to `to` m up: each a little proud of the wall and
/// `share` of its bay wide.
fn stripes(s: &mut Shapes, [a, b]: [[f64; 2]; 2], count: usize, [from, to]: [f64; 2], share: f64) {
    let [du, dv] = [b[0] - a[0], b[1] - a[1]];
    let width = du.hypot(dv) / count as f64 * share;
    // Along the face, which runs along the grid one way or the other.
    let along = if du.abs() > dv.abs() { EAST } else { NORTH };
    for k in 0..count {
        let t = (k as f64 + 0.5) / count as f64;
        let c = at(a[0] + du * t, a[1] + dv * t);
        s.extrude(&rect(c, [width, 0.16], along), from, to, GLASS, GLASS);
    }
}

fn build(kit: &mut Kit) {
    masses(kit);
    facades(&mut kit.body);
    shifts(kit);
    joints(&mut kit.fine);
    portal(kit);
    canopy(kit);
    court_name(kit);
}

/// The slab, the tall wing, the blank tower, the lower block, the terrace
/// between them and the plant on the roof.
fn masses(kit: &mut Kit) {
    let slab = block([-39.3, 19.4], [-21.4, -1.7]);
    let wing = block([-21.4, 8.3], [-2.2, 33.7]);
    let lower = block([-39.0, -2.2], [25.0, 41.2]);
    let terrace = block([-39.0, -21.0], [1.5, 25.5]);
    let b = &mut kit.body;
    b.extrude(&slab, 0.0, PARAPET, PRECAST, ROOF);
    b.extrude(&wing, 0.0, PARAPET - 0.02, PRECAST, ROOF);
    b.extrude(&lower, 0.0, LOWER, PRECAST, ROOF);
    b.extrude(&terrace, 0.0, TERRACE, PRECAST, ROOF);
    // The tower stands out over the gates to the yard.
    b.extrude(
        &block([-42.5, -34.0], [-9.9, 2.1]),
        3.1,
        PARAPET + 0.1,
        PRECAST,
        ROOF,
    );
    b.extrude(
        &block([-30.0, 8.0], [-16.0, -5.0]),
        PARAPET - 0.1,
        47.2,
        LOUVRES,
        ROOF,
    );
    // Planting along the terrace's edge.
    b.extrude(
        &block([-38.4, -36.2], [3.0, 24.6]),
        TERRACE - 0.1,
        TERRACE + 1.3,
        HEDGE,
        HEDGE,
    );
    // The gates, and slits in the solid base along St. James Street.
    let f = &mut kit.fine;
    for (v, width) in [(6.5, 5.5), (15.0, 5.5)] {
        let [x, z] = at(-39.0, v);
        let gate = rect([0.0, 1.8], [width, 3.4], 90.0);
        f.upright(&gate, [x, 0.0, z], WEST, 0.12, STEEL);
        f.service_door([x, 0.0, z], WEST, width);
    }
    for k in 0..9 {
        let [x, z] = at(-34.0 + 6.0 * f64::from(k), -21.4);
        let slit = rect([0.0, 2.3], [0.5, 2.6], 90.0);
        f.upright(&slit, [x, 0.0, z], SOUTH, 0.12, GLASS);
    }

    for outline in [slab, wing, lower, terrace] {
        kit.solid(&outline);
    }
}

/// Where the glass runs on each face: from the base up to the roof along
/// the streets, and stopping short of it over the yard.
fn facades(b: &mut Shapes) {
    let (tall, over) = (PARAPET - 0.35, PARAPET - 4.6);
    // The slab to St. James Street and to Market Street.
    stripes(b, [[-39.0, -21.4], [18.6, -21.4]], 16, [BASE, tall], 0.52);
    stripes(b, [[-39.3, -21.0], [-39.3, -10.2]], 3, [BASE, tall], 0.52);
    // Over the terrace: the slab's back and the wing's side.
    stripes(b, [[-33.8, -1.7], [-21.8, -1.7]], 4, [TERRACE, over], 0.55);
    stripes(b, [[-21.4, 0.0], [-21.4, 28.0]], 8, [TERRACE, over], 0.5);
    // The wing to 1st Street and its one window to the north.
    stripes(b, [[8.3, 9.4], [8.3, 33.2]], 7, [BASE, tall], 0.52);
    stripes(b, [[-1.0, 33.7], [2.4, 33.7]], 1, [LOWER, over], 0.55);
    // The lower block and the terrace's front.
    let low = [BASE, LOWER - 0.3];
    stripes(b, [[-39.0, 25.3], [-39.0, 41.0]], 5, low, 0.52);
    stripes(b, [[-38.8, 41.2], [-2.4, 41.2]], 11, low, 0.52);
    stripes(b, [[-2.2, 34.2], [-2.2, 41.0]], 2, low, 0.52);
    stripes(
        b,
        [[-32.0, 25.0], [-22.0, 25.0]],
        3,
        [TERRACE, low[1]],
        0.52,
    );
    let front = [BASE, TERRACE - 0.6];
    stripes(b, [[-39.0, 2.4], [-39.0, 24.8]], 7, front, 0.52);
}

/// The dark line under the top floor, where the stripes step sideways, and
/// the one over the solid base.
fn shifts(kit: &mut Kit) {
    const TOP_FLOOR: f64 = 33.4;
    for (u, v, facing, length, y) in [
        (-9.9, -21.5, SOUTH, 59.0, TOP_FLOOR),
        (-39.4, -15.6, WEST, 11.0, TOP_FLOOR),
        (8.4, 21.3, EAST, 24.0, TOP_FLOOR),
        (-21.5, 14.0, WEST, 28.0, TOP_FLOOR),
        (-9.9, -21.42, SOUTH, 58.6, BASE - 0.15),
        (-39.32, -15.6, WEST, 11.4, BASE - 0.15),
        (8.32, 21.3, EAST, 24.6, BASE - 0.15),
        (-39.02, 21.3, WEST, 39.6, BASE - 0.15),
        (-20.6, 41.22, NORTH, 36.6, BASE - 0.15),
    ] {
        let [x, z] = at(u, v);
        let p = dir(facing) * 0.02;
        let line = [[-length / 2.0, 0.0], [length / 2.0, 0.0]];
        let foot = [x + p.x, y, z + p.y];
        kit.fine.strokes(foot, facing, &[line], 0.2, JOINT);
    }
}

/// The joints on the walls without windows, every second course of panels:
/// all these walls have to show from the street.
fn joints(f: &mut Shapes) {
    const COURSE: f64 = 3.1;
    const PANEL: f64 = 4.2;
    for (u, v, facing, width, [from, to]) in [
        // The tower, to Market Street and over the terrace.
        (-42.52, -3.9, WEST, 12.0, [3.1, PARAPET]),
        (-38.2, 2.12, NORTH, 8.5, [TERRACE, PARAPET]),
        // The wing, over the lower block, beside it, and to 1st Street.
        (-11.8, 33.72, NORTH, 19.2, [LOWER, PARAPET]),
        (3.05, 33.72, NORTH, 10.5, [0.0, PARAPET]),
        (8.32, 3.9, EAST, 11.0, [CANOPY, PARAPET]),
        (-21.42, 15.9, WEST, 35.0, [PARAPET - 4.4, PARAPET]),
    ] {
        let [x, z] = at(u, v);
        let half = width / 2.0;
        let mut lines = Vec::new();
        for k in 1..((to - from) / COURSE).ceil() as i32 {
            let y = to - from - COURSE * f64::from(k);
            lines.push([[-half, y], [half, y]]);
        }
        let panels = (width / PANEL).round();
        for k in 1..panels as i32 {
            let along = width * (f64::from(k) / panels - 0.5);
            lines.push([[along, 0.0], [along, to - from]]);
        }
        f.strokes([x, from, z], facing, &lines, 0.18, SEAM);
    }
}

/// The wall of glass to 1st Street inside its portal, open under a wood
/// ceiling at the top, and the round seal on the blank tower.
fn portal(kit: &mut Kit) {
    let b = &mut kit.body;
    for v in [[-21.6, -20.5], [-7.8, -6.7]] {
        b.extrude(&block([19.0, 21.2], v), 0.0, PORTAL, PRECAST, ROOF);
    }
    let across = [-20.6, -7.7];
    b.extrude(&block([19.0, 21.2], across), 0.0, BASE, PRECAST, STONE);
    b.extrude(&block([19.0, 20.6], across), BASE - 0.1, 33.0, GLASS, STONE);
    b.extrude(&block([19.0, 19.7], across), 32.9, 36.7, GLASS, STONE);
    b.extrude(&block([19.0, 21.1], across), 36.6, 36.95, WOOD, WOOD);
    b.extrude(&block([19.0, 21.2], across), 36.9, PORTAL, PRECAST, ROOF);

    let [x, z] = at(-42.5, -3.9);
    let f = &mut kit.fine;
    f.disc([x, 35.0, z], WEST, 2.0, 0.3, BRONZE);
    f.disc([x, 35.0, z], WEST, 1.45, 0.4, STONE);
    f.disc([x, 35.0, z], WEST, 1.2, 0.5, BRONZE);
}

/// The canopy from the door to 1st Street: a flat slab over a wood
/// ceiling, round columns along its south side and square piers along the
/// north before a stone wall.
fn canopy(kit: &mut Kit) {
    let columns: Vec<[f64; 2]> = (0..8)
        .map(|k| at(23.0 + 5.35 * f64::from(k), 0.4))
        .collect();
    let b = &mut kit.body;
    let roof = block([8.0, 62.4], [-1.6, 8.8]);
    b.extrude(&roof, CANOPY - 0.95, CANOPY, STONE, STONE);
    let ceiling = block([19.5, 61.4], [-0.6, 8.2]);
    b.extrude(&ceiling, CANOPY - 1.15, CANOPY - 0.9, WOOD, WOOD);
    for &c in &columns {
        b.extrude(&circle(c, 0.65, 12), 0.0, CANOPY - 1.1, STONE, STONE);
    }
    kit.posts(&columns, 0.65);
    for k in 0..6 {
        let u = 24.5 + 7.3 * f64::from(k);
        let pier = block([u - 1.2, u + 1.2], [7.3, 8.7]);
        kit.body.extrude(&pier, 0.0, CANOPY - 0.9, STONE, STONE);
        kit.solid(&pier);
    }
    let wall = block([19.4, 62.0], [8.9, 9.3]);
    kit.body.extrude(&wall, 0.0, 3.4, STONE, STONE);
    kit.solid(&wall);

    // The glazed lobby at its inner end.
    let lobby = Finish::Glass {
        room: Room::Lobby,
        tint: 0x3A5A68,
        floor: 9.0,
        ground: 9.0,
    };
    let porch = block([8.0, 19.6], [-1.8, 8.8]);
    kit.body.extrude(&porch, 0.0, CANOPY - 0.9, lobby, STONE);
    kit.solid(&porch);
    let [x, z] = at(19.65, 3.5);
    kit.fine
        .doors([x, 0.0, z], EAST, [2.4, 2.6], [STEEL, lobby]);
}

/// The wall beside the canopy lettered with the court's name, a seal at
/// its head, and the two flagpoles before the steps.
fn court_name(kit: &mut Kit) {
    let wall = block([62.4, 75.4], [8.8, 9.3]);
    kit.body.extrude(&wall, 0.0, 3.2, STONE, STONE);
    kit.solid(&wall);
    let f = &mut kit.fine;
    let [x, z] = at(64.6, 8.8);
    f.disc([x, 1.95, z], SOUTH, 0.85, 0.16, BRONZE);
    let [x, z] = at(70.8, 8.77);
    for (y, text) in [
        (2.3, "SUPERIOR COURT OF CALIFORNIA"),
        (1.65, "COUNTY OF SANTA CLARA"),
        (1.0, "FAMILY JUSTICE CENTER"),
    ] {
        f.letters([x, y, z], SOUTH, text, 0.42, BRONZE);
    }
    let poles = [at(69.3, -15.5), at(69.3, -11.5)];
    for &c in &poles {
        f.frustum(c, [0.11, 0.06], [0.0, 13.0], 8, [STEEL, STEEL]);
    }
    kit.posts(&poles, 0.12);
}
