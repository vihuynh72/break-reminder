//! Yoshihiro Uchida Hall, the old women's gymnasium of San José State
//! University, at South 4th Street and Paseo de San Carlos: khaki stucco
//! over a red-brick base. A gym under a hipped red tile roof runs along 4th
//! Street; a smaller gym north of it is vaulted, its end wall a broad
//! segmental arch with five tall windows; round turrets under tile cones
//! stand at three corners; a two-storey block toward the paseo carries rows
//! of scalloped corbels beside the entrance; and the block renovated to the
//! east rises above the rest, with a ribbon of red-framed windows between
//! white fins under its parapet and the hall's name over its glazed ground
//! floor on the lawn side.
//!
//! Sources: the outline is OpenStreetMap's way 649334874, 9.5 m tall (©
//! OpenStreetMap contributors, ODbL), simplified to half a meter and split
//! into its parts by the roofs on the USGS National Agriculture Imagery
//! Program's photograph (public domain). The shapes, heights and colors are
//! by eye from photographs on Wikimedia Commons ("Yoshihiro Uchida Hall (San
//! Jose State University)" DSC03872, 03874, 03947, 03950 and 03951), for
//! shape and color only.

use super::kit::{arch_curve, circle, dir, inset, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const UCHIDA_HALL: Landmark = Landmark {
    name: "Yoshihiro Uchida Hall",
    // The middle of the outline.
    at: (37.333587, -121.883771),
    replaces: &[Replace::Named("Yoshihiro Uchida Hall")],
    bounds: [[-44.0, -1.5, -51.0], [60.0, 15.0, 36.0]],
    build,
};

/// Coarse ochre stucco, mottled, cooler than it looks because the sun
/// warms it.
const STUCCO: Finish = Finish::Stucco(0xA69D79);
/// The base's muted red-brown brick, its courses drawn by the shader;
/// greyer than it looks because the sun here warms it toward orange.
const BRICK: Finish = Finish::Brick(0x5F3F3F);
const TILE: Finish = Finish::Tile(0xA8604E);
/// The red frames and panels of the renovated windows.
const RED: Finish = Finish::Paint(0xA63A2C, 0.6, 0.0);
const WHITE: Finish = Finish::Paint(0xE8E6E0, 0.6, 0.0);
/// The glazing bars: red, white, and the dark steel of the vaulted gym's
/// sashes, each over the windows' glass.
const RED_BARS: Finish = Finish::Ink {
    rgb: 0xA63A2C,
    under: 0x262B2E,
    rough: 0.6,
    metal: 0.0,
};
const WHITE_BARS: Finish = Finish::Ink {
    rgb: 0xE8E6E0,
    under: 0x262B2E,
    rough: 0.6,
    metal: 0.0,
};
const DARK_BARS: Finish = Finish::Ink {
    rgb: 0x3A3430,
    under: 0x262B2E,
    rough: 0.5,
    metal: 0.3,
};
/// The glass of the block toward the paseo and of the renovated block's
/// windows and ribbon, onto offices.
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x262B2E,
    floor: 3.9,
    ground: 5.2,
};
/// The glass of the gyms' windows, onto the courts.
const GYM_GLASS: Finish = Finish::Glass {
    room: Room::Gym,
    tint: 0x262B2E,
    floor: 4.0,
    ground: 9.5,
};
/// The glass of the glazed ground floor and of the doors, onto the lobby.
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x262B2E,
    floor: 3.9,
    ground: 5.2,
};
/// The turrets' slot windows' glass, onto their stairs.
const STAIR_GLASS: Finish = Finish::Glass {
    room: Room::Stair,
    tint: 0x262B2E,
    floor: 3.2,
    ground: 6.4,
};
/// The canopy over the glazed ground floor.
const METAL: Finish = Finish::Paint(0xC9CCCD, 0.4, 0.6);
/// Concrete sills and steps.
const SILL: Finish = Finish::Paint(0xC9C3B0, 0.85, 0.0);
/// The pale grey membrane of the flat roofs.
const ROOF: Finish = Finish::Paint(0xC4C5C1, 0.9, 0.0);

/// The bearing of Paseo de San Carlos, toward 10th Street; the hall's
/// faces look the four ways square to it.
const EAST: f64 = 58.9;
const SOUTH: f64 = EAST + 90.0;
const WEST: f64 = EAST + 180.0;
const NORTH: f64 = EAST - 90.0;

/// The top of the brick base all round.
const BASE: f64 = 2.4;
/// The main gym's eaves and ridge; the vaulted gym's eaves and crown; the
/// entrance block, the renovated block and its ribbon of windows.
const GYM: [f64; 2] = [9.5, 12.4];
const VAULT: [f64; 2] = [7.2, 10.2];
const ENTRANCE: f64 = 9.0;
const RENOVATED: f64 = 13.0;
const RIBBON: [f64; 2] = [9.2, 11.4];

/// The parts as [a, b]: a m toward 10th Street, b toward San Fernando
/// Street, from the middle.
const GYM_A: [f64; 2] = [-22.4, 4.6];
const GYM_B: [f64; 2] = [-15.4, 28.3];
const VAULT_A: [f64; 2] = [-15.2, 6.5];
const VAULT_B: [f64; 2] = [28.3, 52.5];
const PORCH_A: [f64; 2] = [-14.4, 6.7];
const PORCH_B: [f64; 2] = [-25.2, -15.4];
/// The renovated block east of the gyms.
const EAST_BLOCK: [[f64; 2]; 16] = [
    [4.6, -15.1],
    [21.0, -15.1],
    [21.0, -18.0],
    [54.6, -18.0],
    [54.6, -16.5],
    [57.2, -16.5],
    [57.2, -9.3],
    [54.6, -9.3],
    [54.6, 17.2],
    [49.5, 17.2],
    [49.5, 21.7],
    [21.0, 21.7],
    [21.0, 35.2],
    [6.5, 35.2],
    [6.5, 28.3],
    [4.6, 28.3],
];
/// The turrets: middle [a, b], radius, and the top of the drum.
const TURRETS: [([f64; 2], f64, f64); 3] = [
    ([-19.9, 28.3], 2.5, 10.8),
    ([-19.2, -15.9], 3.0, 10.8),
    ([11.6, -15.5], 2.3, 10.2),
];

/// The point `a` m toward 10th Street and `b` m toward San Fernando Street
/// from the middle.
fn p(a: f64, b: f64) -> [f64; 2] {
    let v = dir(EAST) * a + dir(NORTH) * b;
    [v.x, v.y]
}

/// The rectangle over `a` and `b`, each [from, to].
fn block([a0, a1]: [f64; 2], [b0, b1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        p((a0 + a1) / 2.0, (b0 + b1) / 2.0),
        [a1 - a0, b1 - b0],
        EAST,
    )
}

fn build(kit: &mut Kit) {
    let east: Vec<[f64; 2]> = EAST_BLOCK.iter().map(|&[a, b]| p(a, b)).collect();
    // Each part: a brick base, stucco walls set a little back above it.
    let parts = [
        (block(GYM_A, GYM_B), GYM[0]),
        (block(VAULT_A, VAULT_B), VAULT[0]),
        (block(PORCH_A, PORCH_B), ENTRANCE),
        (east, RENOVATED),
    ];
    for (outline, top) in &parts {
        walls(kit, outline, *top);
        kit.solid(outline);
    }
    gym(kit);
    vaulted_gym(kit);
    porch(kit);
    renovated(kit);
    for (c, radius, top) in TURRETS {
        let middle = p(c[0], c[1]);
        let b = &mut kit.body;
        b.cylinder(middle, radius + 0.1, 0.0, BASE, BRICK, BRICK);
        b.cylinder(middle, radius, BASE - 0.1, top, STUCCO, STUCCO);
        b.cone(middle, radius + 0.5, top, 0.5 * radius + 0.4, 12, TILE);
        kit.fine.cylinder(
            middle,
            radius + 0.18,
            BASE - 0.08,
            BASE + 0.08,
            BRICK,
            BRICK,
        );
        // Two slot windows in the drum, toward the walks.
        for turn in [-25.0, 25.0] {
            let facing = if c[1] > 0.0 { WEST } else { SOUTH } + turn;
            let q = DVec2::from(middle) + dir(facing) * (radius - 0.05);
            let slot = rect([0.0, 5.0], [0.35, 2.4], 90.0);
            kit.fine
                .upright(&slot, [q.x, 0.0, q.y], facing, 0.2, STAIR_GLASS);
        }
        kit.solid(&circle(middle, radius + 0.1, 12));
    }
}

/// Walls over `outline` up to `top`: brick to the base under a brick cap,
/// stucco above set 0.1 m back, with a flat roof.
fn walls(kit: &mut Kit, outline: &[[f64; 2]], top: f64) {
    kit.body.extrude(outline, 0.0, BASE, BRICK, BRICK);
    kit.body
        .extrude(&inset(outline, 0.1), BASE - 0.1, top, STUCCO, ROOF);
    kit.fine.extrude(
        &inset(outline, -0.06),
        BASE - 0.08,
        BASE + 0.08,
        BRICK,
        BRICK,
    );
}

/// The point on a wall: `at` [a, b] on the outline, `out` m out along
/// `facing` (negative to reach the stucco above the base).
fn on([a, b]: [f64; 2], facing: f64, out: f64) -> [f64; 3] {
    let q = p(a, b);
    let d = dir(facing) * out;
    [q[0] + d.x, 0.0, q[1] + d.y]
}

/// A window `width` m wide from `sill` to `head` at `at` [a, b] on the
/// outline of a wall facing `facing`, of `glass`, in a frame of `frame` if
/// given.
fn window(
    s: &mut Shapes,
    at: [f64; 2],
    facing: f64,
    width: f64,
    [sill, head]: [f64; 2],
    glass: Finish,
    frame: Option<Finish>,
) {
    let pane = rect([0.0, (sill + head) / 2.0], [width, head - sill], 90.0);
    s.upright(&pane, on(at, facing, -0.02), facing, 0.2, glass);
    // A concrete sill under it, standing out of the stucco.
    let [x, _, z] = on(at, facing, 0.0);
    let ledge = rect([x, z], [width + 0.3, 0.24], facing + 90.0);
    s.extrude(&ledge, sill - 0.14, sill - 0.04, SILL, SILL);
    if let Some(frame) = frame {
        let edge = rect(
            [0.0, (sill + head) / 2.0],
            [width + 0.24, head - sill + 0.24],
            90.0,
        );
        s.upright(&edge, on(at, facing, -0.03), facing, 0.14, frame);
    }
}

/// Glazing bars in `ink` across a window `width` m wide from `sill` to
/// `head` at `at` [a, b] on a wall facing `facing`, `across` panes wide
/// and `up` panes tall, on the face of the glass [`window`] stands out.
fn panes(
    s: &mut Shapes,
    at: [f64; 2],
    facing: f64,
    width: f64,
    [sill, head]: [f64; 2],
    [across, up]: [u32; 2],
    ink: Finish,
) {
    let half = width / 2.0;
    let mut bars: Vec<[[f64; 2]; 2]> = (1..across)
        .map(|i| {
            let x = -half + width * f64::from(i) / f64::from(across);
            [[x, sill], [x, head]]
        })
        .collect();
    bars.extend((1..up).map(|j| {
        let y = sill + (head - sill) * f64::from(j) / f64::from(up);
        [[-half, y], [half, y]]
    }));
    s.strokes(on(at, facing, 0.1), facing, &bars, 0.05, ink);
}

/// The main gym: a hipped tile roof whose flat top stands for the gym's
/// roof deck, and two rows of small red-framed windows along 4th Street.
fn gym(kit: &mut Kit) {
    let [a0, a1] = GYM_A;
    let [b0, b1] = GYM_B;
    let middle = p((a0 + a1) / 2.0, (b0 + b1) / 2.0);
    let size = [b1 - b0 + 1.0, a1 - a0 + 1.0];
    let b = &mut kit.body;
    b.roof(middle, size, NORTH, GYM, true, [TILE, STUCCO]);
    // The flat top: everything above it is hidden in it.
    let deck = block([a0 + 9.5, a1 - 9.5], [b0 + 9.5, b1 - 9.5]);
    b.extrude(&deck, GYM[0] + 1.0, GYM[1] + 0.05, STUCCO, ROOF);
    let f = &mut kit.fine;
    for k in 0..7 {
        let at = [a0, b0 + 4.0 + 6.0 * f64::from(k)];
        for rows in [[3.2, 4.8], [6.0, 7.8]] {
            window(f, at, WEST, 1.4, rows, GYM_GLASS, Some(RED));
            panes(f, at, WEST, 1.4, rows, [3, 4], RED_BARS);
        }
    }
    // A side door on 4th Street between two bays: glass doors in a white
    // frame through the brick base, a flat canopy and a concrete step.
    let door = [a0, b0 + 25.0];
    let [x, _, z] = on(door, WEST, 0.06);
    f.doors([x, 0.15, z], WEST, [1.8, 2.45], [WHITE, LOBBY]);
    let [x, _, z] = on(door, WEST, 0.7);
    kit.body.extrude(
        &rect([x, z], [3.0, 1.4], EAST + 90.0),
        2.9,
        3.1,
        STUCCO,
        STUCCO,
    );
    let [x, _, z] = on(door, WEST, 0.5);
    kit.body.extrude(
        &rect([x, z], [2.6, 1.0], EAST + 90.0),
        0.0,
        0.15,
        SILL,
        SILL,
    );
}

/// The vaulted gym: a segmental vault of tile between end walls that rise
/// above it, the north one with five tall windows over the base.
fn vaulted_gym(kit: &mut Kit) {
    let [a0, a1] = VAULT_A;
    let [b0, b1] = VAULT_B;
    let width = a1 - a0 - 0.2;
    let [eave, crown] = VAULT;
    let curve = arch_curve(width, [eave, crown - eave], 10);
    // The vault, from the chord at the eaves up to the curve, running the
    // length of the gym but for the end walls.
    let mut vault = curve.clone();
    vault.push([width / 2.0, eave - 0.05]);
    vault.push([-width / 2.0, eave - 0.05]);
    let length = b1 - b0 - 0.8;
    let middle = [(a0 + a1) / 2.0, (b0 + b1) / 2.0];
    let c = p(middle[0], middle[1]);
    kit.body
        .upright(&vault, [c[0], 0.0, c[1]], NORTH, length, TILE);
    // The end walls, a little higher than the vault.
    let mut end: Vec<[f64; 2]> = arch_curve(width, [eave, crown - eave + 0.3], 10);
    end.push([width / 2.0, eave - 0.1]);
    end.push([-width / 2.0, eave - 0.1]);
    for (bb, facing) in [(b1 - 0.3, NORTH), (b0 + 0.3, SOUTH)] {
        let q = p(middle[0], bb);
        kit.body
            .upright(&end, [q[0], 0.0, q[1]], facing, 0.4, STUCCO);
    }
    let f = &mut kit.fine;
    for k in -2..=2 {
        let at = [middle[0] + 2.0 * f64::from(k), b1];
        window(f, at, NORTH, 1.2, [3.4, 6.9], GYM_GLASS, None);
        panes(f, at, NORTH, 1.2, [3.4, 6.9], [3, 8], DARK_BARS);
        // The sashes tipped open at their foot.
        let sash = rect([0.0, 4.3], [1.2, 0.12], 90.0);
        let q = on(at, NORTH, 0.3);
        f.upright(&sash, q, NORTH, 0.5, WHITE);
    }
}

/// The two-storey block toward the paseo: windows over the base, rows of
/// scalloped corbels under the upper windows, and the entrance in brick
/// under a flat canopy beside it.
fn porch(kit: &mut Kit) {
    let [a0, a1] = PORCH_A;
    let b0 = PORCH_B[0];
    let f = &mut kit.fine;
    // A corbel: a narrow tab hanging from a shelf, round at its foot, as
    // the photographs show them, a tab's width apart.
    let r = 0.2;
    let corbel: Vec<[f64; 2]> = [[-r, 1.3], [r, 1.3]]
        .into_iter()
        .chain((0..=6).map(|k| {
            let t = std::f64::consts::PI * f64::from(k) / 6.0;
            [r * t.cos(), r - r * t.sin()]
        }))
        .collect();
    let pitch = 0.75;
    for (a, facing, count) in [(a0 + 4.0, SOUTH, 5), (a1 - 4.5, SOUTH, 6)] {
        for k in 0..count {
            let along = a + pitch * (f64::from(k) - f64::from(count - 1) / 2.0);
            // Back to the stucco, which stands 0.1 m inside the outline.
            let at = on([along, b0], facing, 0.15);
            f.upright(&corbel, [at[0], 4.9, at[2]], facing, 0.5, STUCCO);
        }
        let [x, _, z] = on([a, b0], facing, 0.15);
        let shelf = rect([x, z], [pitch * f64::from(count) + 0.3, 0.5], facing + 90.0);
        f.extrude(&shelf, 6.2, 6.42, STUCCO, STUCCO);
        window(f, [a, b0], facing, 2.4, [6.6, 8.0], GLASS, Some(WHITE));
        panes(f, [a, b0], facing, 2.4, [6.6, 8.0], [4, 2], WHITE_BARS);
        window(f, [a, b0], facing, 1.6, [2.8, 4.3], GLASS, Some(RED));
        panes(f, [a, b0], facing, 1.6, [2.8, 4.3], [3, 3], RED_BARS);
    }
    // The entrance between the block and the turret to its east.
    let door = [a1 + 1.4, -15.1];
    let brick = rect([0.0, 1.7], [2.6, 3.4], 90.0);
    f.upright(&brick, on(door, SOUTH, 0.02), SOUTH, 0.1, BRICK);
    let [x, _, z] = on(door, SOUTH, 0.06);
    f.doors([x, 0.0, z], SOUTH, [1.8, 2.6], [WHITE, LOBBY]);
    let [x, _, z] = on(door, SOUTH, 0.9);
    let canopy = rect([x, z], [3.2, 1.8], EAST);
    kit.body.extrude(&canopy, 3.4, 3.6, STUCCO, STUCCO);
}

/// The renovated block: a glazed ground floor in red frames under a thin
/// canopy and the hall's name on the lawn side, small windows elsewhere,
/// and a ribbon of red-framed windows between white fins under the
/// parapet on the faces that show over the gyms.
fn renovated(kit: &mut Kit) {
    let f = &mut kit.fine;
    // The lawn side, toward Washington Square Hall.
    let lawn = |a: f64| [a, 21.7];
    let (from, to) = (22.0, 48.5);
    let glazing = rect([0.0, 1.75], [to - from, 2.5], 90.0);
    let middle = (from + to) / 2.0;
    f.upright(&glazing, on(lawn(middle), NORTH, -0.02), NORTH, 0.2, LOBBY);
    let [x, _, z] = on(lawn(middle), NORTH, 0.8);
    let canopy = rect([x, z], [to - from + 1.0, 1.6], EAST);
    kit.body.extrude(&canopy, 3.3, 3.4, METAL, METAL);
    let f = &mut kit.fine;
    // Tie rods from the wall to the canopy's edge, and a pair of glass
    // doors in a white frame at its middle.
    for k in 0..5 {
        let a = from + 0.5 + (to - from - 1.0) * f64::from(k) / 4.0;
        let wall = on(lawn(a), NORTH, 0.0);
        let edge = on(lawn(a), NORTH, 1.5);
        f.bar(
            [wall[0], 4.6, wall[2]],
            [edge[0], 3.4, edge[2]],
            0.06,
            METAL,
        );
    }
    let [x, _, z] = on(lawn(middle + 1.3), NORTH, 0.06);
    f.doors([x, 0.0, z], NORTH, [1.8, 2.5], [WHITE, LOBBY]);
    let mut a = from;
    while a <= to + 1e-6 {
        let q = on(lawn(a), NORTH, 0.02);
        f.bar([q[0], 0.5, q[2]], [q[0], 3.0, q[2]], 0.14, RED);
        a += 2.65;
    }
    let q = on(lawn(middle), NORTH, 0.02);
    f.letters(
        [q[0], 5.2, q[2]],
        NORTH,
        "YOSHIHIRO UCHIDA HALL",
        0.75,
        WHITE,
    );
    // The ribbon under the parapet, with a fin every 1.8 m.
    let faces: [([f64; 2], [f64; 2], f64); 3] = [
        ([21.0, 21.7], [49.5, 21.7], NORTH),
        ([54.6, -16.5], [54.6, 17.2], EAST),
        ([21.0, -18.0], [54.6, -18.0], SOUTH),
    ];
    for (start, end, facing) in faces {
        let mid = [(start[0] + end[0]) / 2.0, (start[1] + end[1]) / 2.0];
        let length = (end[0] - start[0]).abs() + (end[1] - start[1]).abs();
        let band = rect(
            [0.0, (RIBBON[0] + RIBBON[1]) / 2.0],
            [length - 1.0, 2.2],
            90.0,
        );
        f.upright(&band, on(mid, facing, -0.02), facing, 0.2, RED);
        let panes = rect(
            [0.0, (RIBBON[0] + RIBBON[1]) / 2.0],
            [length - 1.4, 1.6],
            90.0,
        );
        f.upright(&panes, on(mid, facing, -0.01), facing, 0.24, GLASS);
        let fins = (length / 1.8).floor() as usize;
        for k in 0..=fins {
            let t = 0.5 / length + (1.0 - 1.0 / length) * k as f64 / fins as f64;
            let at = [
                start[0] + (end[0] - start[0]) * t,
                start[1] + (end[1] - start[1]) * t,
            ];
            let q = on(at, facing, 0.15);
            f.bar(
                [q[0], RIBBON[0] - 0.2, q[2]],
                [q[0], RIBBON[1] + 0.2, q[2]],
                0.25,
                WHITE,
            );
        }
        // Small red-framed windows on the floor below.
        let windows = (length / 6.0).floor() as usize;
        for k in 0..windows {
            let t = (k as f64 + 0.5) / windows as f64;
            let at = [
                start[0] + (end[0] - start[0]) * t,
                start[1] + (end[1] - start[1]) * t,
            ];
            // The lawn side has its glazing and the name instead.
            if facing != NORTH {
                window(f, at, facing, 1.3, [3.4, 5.0], GLASS, Some(RED));
                window(f, at, facing, 1.3, [6.0, 7.6], GLASS, Some(RED));
            }
        }
    }
}
