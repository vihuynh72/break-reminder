//! San José's Terminal A (1990) and the garage across the road from it:
//! bands of red-brown granite between dark glass, and between open decks,
//! and the bridge over the road from one to the other, with the name on it.
//!
//! Outlines are the county's, in the map pack, and OpenStreetMap's ways
//! 157607670 and 25356322 with their parts (© OpenStreetMap contributors,
//! ODbL). The terminal's top is the airport layout plan's of 2020, the
//! garage's OpenStreetMap's. Bands and colors are by eye from photographs.

use super::airport::{at, block, plan, AXIS, CONCRETE, DARK};
use super::kit::{circle, inset, rect, stations, Finish, Kit, Room};
use super::{Landmark, Replace};

pub const TERMINAL_A: Landmark = Landmark {
    name: "San José Airport, Terminal A",
    // Between the terminal and its garage.
    at: (37.369984, -121.929248),
    replaces: &[
        Replace::Containing(37.369624, -121.929588),
        Replace::Containing(37.370029, -121.928909),
    ],
    bounds: [[-130.0, -3.0, -145.0], [165.0, 24.0, 150.0]],
    build: terminal_a,
};

const ROOF: Finish = Finish::Paint(0xDCDEDD, 0.85, 0.0);
/// Terminal A's granite.
const GRANITE: Finish = Finish::Panels {
    rgb: 0x80594F,
    size: [1.5, 1.6],
    joint: 0.03,
    tone: 0.3,
};
const DARK_GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2C3338,
    floor: 5.0,
    ground: 4.6,
};

fn terminal_a(kit: &mut Kit) {
    let terminal = plan(&[
        [-93.3, -80.1],
        [-71.0, -57.9],
        [-71.5, -45.7],
        [-59.1, -45.7],
        [-59.1, -32.0],
        [12.8, -29.5],
        [23.4, -18.7],
        [33.8, -29.4],
        [105.5, -31.9],
        [105.5, -45.5],
        [118.2, -45.4],
        [118.2, -57.5],
        [105.5, -70.1],
        [83.0, -70.1],
        [66.0, -90.1],
        [-18.5, -90.2],
        [-35.5, -73.3],
        [-58.2, -70.4],
        [-66.4, -62.4],
        [-90.5, -87.1],
    ]);
    kit.solid(&terminal);
    let set_back = inset(&terminal, 0.25);
    let body = &mut kit.body;
    body.extrude(&set_back, 0.0, 13.0, DARK_GLASS, ROOF);
    for [from, to] in [[4.4, 6.0], [9.4, 11.3], [11.8, 13.5]] {
        body.extrude(&terminal, from, to, GRANITE, ROOF);
    }

    // The bridge, on steel columns by the terminal.
    let bridge = block([18.4, 28.4], [-23.8, 1.8]);
    body.extrude(&bridge, 5.2, 7.0, GRANITE, DARK);
    body.extrude(&inset(&bridge, 0.1), 7.0, 11.3, DARK_GLASS, DARK);
    body.extrude(&bridge, 11.3, 13.5, GRANITE, ROOF);
    let steel = Finish::Paint(0xA9ACAE, 0.35, 0.5);
    let posts = [[19.6, -14.6], [19.6, -17.6], [27.2, -14.6], [27.2, -17.6]].map(|[u, v]| at(u, v));
    kit.body.columns(&posts, 0.9, 0.0, 5.3, steel);
    for p in posts {
        kit.solid(&circle(p, 0.45, 8));
    }
    for y in [7.0, 7.9, 10.3, 11.3] {
        kit.fine.extrude(
            &block([18.25, 28.55], [-20.0, 1.0]),
            y,
            y + 0.1,
            steel,
            steel,
        );
    }
    let [x, z] = at(18.35, -8.5);
    let ink = Finish::Paint(0xC3C5C6, 0.4, 0.4);
    kit.fine
        .weighted_letters([x, 5.4, z], AXIS + 180.0, "TERMINAL A", 1.35, 0.16, ink);

    // The garage: a wing of six decks each side of a lower middle.
    let wings = [
        plan(&[
            [-140.6, 1.0],
            [-52.0, 1.0],
            [-32.0, 13.0],
            [-32.0, 41.1],
            [-135.4, 41.1],
            [-140.6, 35.2],
        ]),
        plan(&[
            [78.0, 1.0],
            [181.3, 1.0],
            [187.0, 6.4],
            [186.5, 35.8],
            [181.1, 41.1],
            [98.2, 41.2],
            [78.4, 41.1],
        ]),
    ];
    let middle = plan(&[
        [-52.0, 1.0],
        [98.0, 1.0],
        [98.2, 41.2],
        [78.4, 60.3],
        [-33.1, 60.2],
        [-52.6, 41.1],
    ]);
    for (outline, decks) in [(&wings[0], 5), (&wings[1], 5), (&middle, 2)] {
        kit.solid(outline);
        let top = 1.6 + 3.1 * f64::from(decks);
        let recess = inset(outline, 0.6);
        kit.body.extrude(&recess, 0.0, top - 0.8, DARK, CONCRETE);
        for k in 0..=decks {
            let y = 3.1 * f64::from(k);
            kit.body.extrude(outline, y, y + 1.6, GRANITE, CONCRETE);
        }
        // The columns that part its openings.
        let mut edge = inset(outline, 0.7);
        edge.push(edge[0]);
        for [x, z] in stations(&edge, 6.0) {
            let post = rect([x, z], [0.6, 0.6], AXIS);
            kit.fine.extrude(&post, 0.0, top, CONCRETE, CONCRETE);
        }
    }
    // The stairs' towers.
    for ([u, v], size, top) in [
        ([-130.5, 3.5], [9.0, 5.6], 20.2),
        ([-53.5, 38.0], [9.0, 5.8], 20.6),
        ([-32.5, 19.5], [7.0, 7.0], 22.7),
        ([78.5, 20.0], [7.0, 6.8], 22.7),
        ([99.5, 38.0], [9.0, 5.7], 21.0),
        ([176.5, 4.0], [9.0, 5.6], 19.7),
    ] {
        let [w, d] = [size[0] / 2.0 + 0.2, size[1] / 2.0 + 0.2];
        let outline = block([u - w, u + w], [v - d, v + d]);
        kit.body.extrude(&outline, 0.0, top, GRANITE, CONCRETE);
    }
}
