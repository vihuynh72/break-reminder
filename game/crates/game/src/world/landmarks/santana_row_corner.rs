//! The rose and cream building on the corner of Winchester Boulevard and
//! Olin Avenue, where Santana Row begins: three tall storeys, rose under
//! peach, under heavy gray-green cornices; a cream corner tower with a
//! balustrade and black awnings; and a square rose tower with a wide roof
//! at its east end. Sources as in `santana_row_parts.rs`.

use super::kit::{arch, rect, Finish, Kit, Shapes};
use super::office_walls::Wall;
use super::santana_row_parts::{
    awnings, bays, cornice, marks, sheet, shops, walls, windows, Look, Plot, FLAT, HOMES, SHOPS,
    WHITE,
};
use super::{Landmark, Replace};

pub const CORNER: Landmark = Landmark {
    name: "Santana Row, the corner building",
    at: (37.320770, -121.949836),
    replaces: &[Replace::Containing(37.320884, -121.949621)],
    bounds: [[-14.0, -3.0, -50.0], [90.0, 26.0, 20.0]],
    build,
};

const PLOT: Plot = Plot([-180.0, -30.0]);
const ROSE: Finish = Finish::Stucco(0x9C6868);
const PEACH: Finish = Finish::Stucco(0xD9B598);
const CREAM: Finish = Finish::Stucco(0xE2D3AE);
const STONE: Finish = Finish::Paint(0xE2D3AE, 0.85, 0.0);
const CORNICE: Finish = Finish::Paint(0x76806A, 0.8, 0.0);
const BLACK: Finish = Finish::Paint(0x24242A, 0.95, 0.0);
const RED: Finish = Finish::Paint(0x7E2C28, 0.8, 0.0);
const EAVE: Finish = Finish::Paint(0x7E3F42, 0.8, 0.0);
const SASH: Finish = Finish::Paint(0x3D4B45, 0.6, 0.1);
/// The tops of the ground floor, the rose floor and the peach one.
const SHOP: f64 = 5.4;
const MIDDLE: f64 = 12.2;
const TOP: f64 = 19.3;

fn build(kit: &mut Kit) {
    // The high block on the corner, then the lower ones north and east.
    let high = PLOT.span([-188.6, -146.0], [-50.6, -14.4]);
    let north = PLOT.span([-189.4, -167.0], [-75.0, -50.6]);
    let east = PLOT.span([-167.0, -95.0], [-75.0, -50.6]);
    let b = &mut kit.body;
    for (outline, top) in [(&high, TOP), (&north, 17.9), (&east, 17.4)] {
        b.extrude(outline, 0.0, MIDDLE, ROSE, FLAT);
        b.extrude(outline, MIDDLE, top, PEACH, FLAT);
        cornice(b, outline, [MIDDLE - 0.45, MIDDLE + 0.1], 0.45, CORNICE);
        cornice(b, outline, [top - 0.7, top - 0.3], 0.5, CORNICE);
        cornice(b, outline, [top - 0.3, top + 0.05], 0.9, CORNICE);
        cornice(b, outline, [SHOP - 0.7, SHOP + 0.2], 0.3, STONE);
    }
    for outline in [&high, &north, &east] {
        kit.solid(outline);
    }
    let look = Look {
        surround: CORNICE,
        glass: HOMES,
        bars: SASH,
    };
    let f = &mut kit.fine;
    let high = walls(&high);
    // West along the boulevard, south along the avenue, and the sides.
    for (wall, count, [from, to]) in [
        (high[3], 4, [7.8, 35.4]),
        (high[2], 4, [13.8, 35.2]),
        (high[1], 4, [0.8, 25.6]),
    ] {
        let middles = bays([from, to], count);
        wide(f, wall, &middles, look);
        shops(f, wall, [from, to], SHOP - 0.7, count, STONE);
        awnings(f, wall, &middles, 2.9, [3.8, 1.3], BLACK);
        let mut panels = Vec::new();
        for &a in &middles {
            panels.push([[a - 2.2, 0.55], [a + 2.2, 0.55]]);
        }
        marks(f, wall, 0.09, &panels, 0.9, RED);
    }
    let north = walls(&north);
    wide(f, north[3], &bays([2.0, 23.0], 3), look);
    wide(f, north[0], &bays([1.0, 21.4], 3), look);
    let east = walls(&east);
    for (wall, count) in [(east[0], 11), (east[1], 3), (east[2], 7)] {
        let to = if count == 7 {
            49.0
        } else {
            wall.length() - 1.0
        };
        let middles = bays([1.0, to], count);
        wide(f, wall, &middles, look);
        shops(f, wall, [1.0, to], SHOP - 0.7, count, STONE);
    }
    corner_tower(kit);
    east_tower(kit);
}

/// A broad window on the rose floor and a low one over it on the peach.
fn wide(s: &mut Shapes, wall: Wall, middles: &[f64], look: Look) {
    windows(s, wall, middles, &[6.9], [4.4, 4.0], look);
    windows(s, wall, middles, &[14.3], [4.4, 2.1], look);
    let mut bars = Vec::new();
    for &a in middles {
        for u in [-1.1, 1.1] {
            bars.push([[a + u, 6.9], [a + u, 10.9]]);
            bars.push([[a + u, 14.3], [a + u, 16.4]]);
        }
    }
    marks(s, wall, 0.08, &bars, 0.09, SASH);
}

/// The cream tower on the corner, set across it: windows under awnings, a
/// balustrade, and a deep cornice.
fn corner_tower(kit: &mut Kit) {
    let outline = PLOT.span([-189.6, -181.6], [-21.6, -13.4]);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, 19.0, CREAM, FLAT);
    for (y, tall, out) in [
        (4.7, 0.9, 0.35),
        (12.6, 0.7, 0.35),
        (18.2, 0.5, 0.4),
        (18.7, 0.5, 0.8),
    ] {
        cornice(b, &outline, [y, y + tall], out, STONE);
    }
    kit.solid(&outline);
    let look = Look {
        surround: WHITE,
        glass: HOMES,
        bars: RED,
    };
    let f = &mut kit.fine;
    let sides = walls(&outline);
    for wall in [sides[2], sides[3]] {
        let middle = [wall.length() / 2.0];
        windows(f, wall, &middle, &[14.6], [3.0, 2.4], look);
        windows(f, wall, &middle, &[7.2], [3.2, 4.4], look);
        awnings(f, wall, &middle, 9.8, [3.8, 2.1], BLACK);
        sheet(f, wall, middle[0], 0.9, [3.6, 3.6], 0.05, SHOPS);
        sheet(f, wall, middle[0], 0.0, [3.6, 0.9], 0.06, RED);
        awnings(f, wall, &middle, 2.8, [3.9, 1.5], BLACK);
        for (y, deep) in [(5.6, 0.9), (6.8, 0.3)] {
            let rail = rect(
                wall.at(middle[0], 0.6 - deep / 2.0),
                [deep, 3.8],
                wall.facing(),
            );
            f.extrude(&rail, y, y + 0.2, STONE, STONE);
        }
        for a in [-1.8, 1.8] {
            let post = rect(wall.at(middle[0] + a, 0.4), [0.4, 0.3], wall.facing());
            f.extrude(&post, 5.7, 7.1, STONE, STONE);
        }
        let posts: Vec<_> = (0..10)
            .map(|k| middle[0] - 1.6 + 0.355 * f64::from(k))
            .map(|a| [[a, 5.9], [a, 6.8]])
            .collect();
        marks(f, wall, 0.5, &posts, 0.17, STONE);
        for a in [0.5, wall.length() - 0.5] {
            let pier = rect(wall.at(a, 0.08), [0.3, 1.0], wall.facing());
            f.extrude(&pier, 0.0, 18.2, STONE, STONE);
        }
    }
}

/// The square tower at the avenue's end of the front: tall arched windows
/// under a roof that stands far out.
fn east_tower(kit: &mut Kit) {
    let outline = PLOT.span([-158.6, -145.6], [-24.0, -13.6]);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, 20.6, ROSE, FLAT);
    b.extrude(
        &PLOT.span([-160.0, -144.2], [-25.4, -12.2]),
        20.6,
        21.1,
        EAVE,
        EAVE,
    );
    let [x, z] = PLOT.at([-152.1, -18.8]);
    b.roof([x, z], [15.8, 13.2], 90.0, [21.1, 22.3], true, [EAVE, EAVE]);
    kit.solid(&outline);
    let f = &mut kit.fine;
    let sides = walls(&outline);
    for wall in [sides[1], sides[2]] {
        let middle = wall.length() / 2.0;
        let [x, z] = wall.at(middle, 0.03);
        f.pane(
            &arch(5.6, [6.6, 15.0], 1.6),
            [x, 0.0, z],
            wall.facing(),
            SASH,
        );
        let [x, z] = wall.at(middle, 0.05);
        f.pane(
            &arch(5.2, [6.8, 14.9], 1.5),
            [x, 0.0, z],
            wall.facing(),
            HOMES,
        );
        let mut bars: Vec<_> = [-1.3, 0.0, 1.3]
            .map(|u| [[middle + u, 6.8], [middle + u, 16.0]])
            .to_vec();
        bars.extend([8.8, 10.9, 13.0, 15.0].map(|y| [[middle - 2.6, y], [middle + 2.6, y]]));
        marks(f, wall, 0.07, &bars, 0.11, SASH);
        shops(f, wall, [1.0, wall.length() - 1.0], 4.7, 2, STONE);
        // Brackets under the roof.
        for a in bays([0.0, wall.length()], 6) {
            let bracket = rect(wall.at(a, 0.55), [1.1, 0.3], wall.facing());
            f.extrude(&bracket, 20.0, 20.6, EAVE, EAVE);
        }
    }
}
