//! The east side of North Santa Cruz Avenue in Los Gatos, across from the
//! round bay and the theatre, from the old bank's shops to Bean Avenue, and
//! the corner building across from its north end. Known by the Bogart
//! Block (1907), two tall floors of cream plaster under a green cornice
//! with three wide arched windows, by the hardware store's brick parapet,
//! and by the arcade under a tiled hipped roof at Elm Street.
//!
//! Sources: the outlines are Santa Clara County's as the map has them,
//! parted as OpenStreetMap's are (ways 206146161, 206146162, 206146165 to
//! 206146170, 206146174, 206146176, 206146179 and 206146180; ©
//! OpenStreetMap contributors, ODbL). The heights are from the USGS lidar
//! survey of 2020 (public domain). The Bogart Block and the hardware store
//! are as the National Register of Historic Places form for the Los Gatos
//! Historic Commercial District describes them. Shapes and colors are by
//! eye from open photographs on Wikimedia Commons and Flickr, for shape and
//! color only; fronts none of them show are drawn plainly.

use super::first_street::{glass, plan, spot, Front, ROOF};
use super::kit::{arch, arch_curve, band, Finish, Kit, Room, Shapes};
use super::la_canada::{block, EAST, SOUTH, UP};
use super::los_gatos_theatre::{low_shops, Shop};
use super::{Landmark, Replace};

pub const EAST_SIDE: Landmark = Landmark {
    name: "North Santa Cruz Avenue",
    at: (37.223247, -121.983459),
    replaces: &[
        Replace::Containing(37.222952, -121.983482),
        Replace::Containing(37.223143, -121.983382),
        Replace::Containing(37.223248, -121.983332),
        Replace::Containing(37.223348, -121.983285),
        Replace::Containing(37.223469, -121.983187),
        Replace::Containing(37.223548, -121.983139),
    ],
    bounds: [[-22.0, -2.5, -45.0], [40.0, 15.5, 53.0]],
    build: east_side,
};
pub const ARCADE: Landmark = Landmark {
    name: "North Santa Cruz Avenue, the arcade at Elm Street",
    at: (37.223763, -121.983232),
    replaces: &[Replace::Containing(37.223707, -121.983052)],
    bounds: [[-9.0, -2.5, -16.0], [33.0, 10.0, 26.0]],
    build: arcade,
};
pub const NORTH_OF_ELM: Landmark = Landmark {
    name: "North Santa Cruz Avenue, north of Elm Street",
    at: (37.224268, -121.982985),
    replaces: &[
        Replace::Containing(37.224049, -121.982969),
        Replace::Containing(37.224152, -121.982854),
        Replace::Containing(37.224294, -121.982857),
        Replace::Containing(37.224344, -121.982736),
        Replace::Containing(37.224432, -121.982695),
    ],
    bounds: [[-16.0, -2.5, -34.0], [45.0, 11.0, 48.0]],
    build: north_of_elm,
};
pub const BEAN_CORNER: Landmark = Landmark {
    name: "North Santa Cruz Avenue, the corner of Bean Avenue",
    at: (37.224291, -121.983217),
    replaces: &[Replace::Containing(37.224371, -121.983499)],
    bounds: [[-42.0, -2.5, -30.0], [10.0, 11.5, 18.0]],
    build: bean_corner,
};

/// The Bogart Block's plaster, its green trim and its awnings.
const CREAM: Finish = Finish::Stucco(0xD8CBAE);
const SMOOTH: Finish = Finish::Paint(0xDDD1B6, 0.85, 0.0);
const COURSES: Finish = Finish::Ink {
    rgb: 0xA6997C,
    under: 0xD8CBAE,
    rough: 0.9,
    metal: 0.0,
};
const GREEN: Finish = Finish::Paint(0x1F5240, 0.7, 0.0);
const UMBER: Finish = Finish::Paint(0x6B5542, 0.9, 0.0);
/// The hardware store's combed brick and the green marble at its foot.
const BRICK: Finish = Finish::Brick(0xB07D58);
const MARBLE: Finish = Finish::Paint(0x2F4F45, 0.35, 0.0);
/// The arcade's tan plaster and its tile.
const TAN: Finish = Finish::Stucco(0x9A8262);
const TILE: Finish = Finish::Tile(0x9E4F39);
/// The rest of the row.
const WHITE: Finish = Finish::Stucco(0xE9E6DE);
const SAND: Finish = Finish::Stucco(0xD9C8A8);
const SAGE: Finish = Finish::Stucco(0xB5BBA2);
const CLAY: Finish = Finish::Stucco(0xA8644C);
const RED_BRICK: Finish = Finish::Brick(0x8E4636);
const SHAKES: Finish = Finish::Roof(40);
const CHALK: Finish = Finish::Paint(0xF1EFE8, 0.6, 0.0);
const FRAME: Finish = Finish::Paint(0x3A322C, 0.6, 0.1);
const BLACK: Finish = Finish::Paint(0x1E1F24, 0.9, 0.0);
const WINE: Finish = Finish::Paint(0x64242E, 0.9, 0.0);
const STORE: Finish = glass(Room::Shop, 3.6, 4.8);
const OFFICE: Finish = glass(Room::Office, 3.6, 4.8);
const DINING: Finish = glass(Room::Dining, 3.6, 4.8);

/// The bearing the fronts on the east side face. Their plans run down the
/// avenue, along `SOUTH`: to the right as seen from it, and out toward it.
const WEST: f64 = EAST + 180.0;

/// The front `line` m out from the point.
fn front(line: f64) -> Front {
    Front {
        foot: spot(SOUTH, [0.0, line]),
        facing: WEST,
    }
}

/// A building of one floor: its span down the avenue, how far out its front
/// stands and how far back it goes, the top of its parapet, and its walls.
type Low = ([f64; 2], [f64; 2], f64, Finish);

/// The walls of a low building, its roof set down behind a parapet with a
/// plain cornice.
fn low(kit: &mut Kit, &(span, [back, line], top, walls): &Low) {
    let outline = plan(SOUTH, &block(span, [back, line]));
    kit.solid(&outline);
    kit.body.extrude(&outline, 0.0, top - 1.0, walls, ROOF);
    let front = front(line);
    front.block(&mut kit.body, span, [top - 1.1, top], 0.05, walls);
    front.block(&mut kit.fine, span, [top - 0.25, top + 0.05], 0.22, walls);
}

fn east_side(kit: &mut Kit) {
    const LINE: f64 = 1.2;
    /// Where the Bogart Block stands.
    const BOGART: [f64; 2] = [0.5, 16.2];
    for building in [
        ([16.2, 46.5], [-21.0, LINE], 5.4, SAND),
        ([-13.5, -8.9], [-22.0, LINE], 6.7, WHITE),
        ([-23.1, -13.5], [-22.0, LINE], 6.4, SAGE),
        ([-33.8, -23.1], [-22.0, LINE], 6.6, SAND),
        ([-46.3, -33.8], [-22.0, LINE], 5.6, WHITE),
    ] {
        low(kit, &building);
    }
    let front = front(LINE);
    bogart(kit, &front, BOGART);
    hardware(kit, &front, [-8.9, 0.5]);
    let f = &mut kit.fine;
    for u in [16.6, 24.0, 31.4, 38.8, 46.1] {
        front.block(f, [u - 0.35, u + 0.35], [0.0, 3.4], 0.2, RED_BRICK);
    }
    front.block(f, [16.2, 46.5], [3.4, 3.6], 0.45, CHALK);
    let shops: &[Shop] = &[
        ([16.6, 24.0], FRAME, None, "JEWELRY"),
        ([24.0, 31.4], FRAME, None, "LINENS"),
        ([31.4, 38.8], FRAME, None, "TAVERN"),
        ([38.8, 46.1], FRAME, None, "BAKERY"),
    ];
    low_shops(f, &front, shops, 4.15);
    let shops: &[Shop] = &[
        ([-13.5, -8.9], BLACK, Some(BLACK), "SILVER"),
        ([-23.1, -18.3], CHALK, Some(GREEN), "COOKWARE"),
        ([-18.3, -13.5], CHALK, Some(GREEN), "TEA"),
        ([-28.4, -23.1], UMBER, Some(UMBER), "SHOES"),
        ([-33.8, -28.4], UMBER, Some(UMBER), "RUGS"),
        ([-40.0, -33.8], FRAME, None, "GALLERY"),
        ([-46.3, -40.0], CHALK, Some(WINE), "BRIDAL"),
    ];
    low_shops(f, &front, shops, 4.2);
}

/// The Bogart Block: three shop fronts under a grid of small panes, then
/// three wide arched windows between cut piers, a green cornice on
/// brackets, and a paneled parapet that steps up in the middle.
fn bogart(kit: &mut Kit, front: &Front, [from, to]: [f64; 2]) {
    let walls = plan(SOUTH, &block([from, to], [-22.0, 1.2]));
    kit.solid(&walls);
    kit.body.extrude(&walls, 0.0, 10.7, CREAM, ROOF);
    let hut = plan(SOUTH, &block([4.2, 12.2], [-11.5, -4.0]));
    kit.body.extrude(&hut, 10.7, 13.7, WHITE, ROOF);
    let middle = (from + to) / 2.0;
    let b = &mut kit.body;
    front.block(b, [from, to], [10.6, 11.2], 0.1, CREAM);
    front.block(b, [middle - 2.9, middle + 2.9], [11.2, 11.9], 0.1, CREAM);
    front.block(b, [from - 0.1, to + 0.1], [9.45, 9.75], 0.75, GREEN);

    let f = &mut kit.fine;
    for (span, y) in [([from, to], 11.15), ([middle - 3.05, middle + 3.05], 11.85)] {
        front.block(f, span, [y, y + 0.15], 0.25, SMOOTH);
    }
    front.beat(f, [from, to], [9.05, 9.42], 0.12, [0.42, 0.2], GREEN);
    front.block(f, [from, to], [8.85, 9.0], 0.14, SMOOTH);
    front.block(f, [from, to], [4.75, 5.0], 0.12, SMOOTH);
    let bay = (to - from) / 3.0;
    for k in 0..=3 {
        let u = (from + bay * f64::from(k)).clamp(from + 0.4, to - 0.4);
        // Piers cut into courses upstairs, plain below.
        front.block(f, [u - 0.4, u + 0.4], [5.0, 8.85], 0.12, CREAM);
        let cuts: Vec<_> = (0..8)
            .map(|k| 5.45 + 0.42 * f64::from(k))
            .map(|y| [[u - 0.4, y], [u + 0.4, y]])
            .collect();
        f.strokes(front.on(0.0, 0.0, 0.14), WEST, &cuts, 0.07, COURSES);
        front.block(f, [u - 0.4, u + 0.4], [0.0, 4.75], 0.2, SMOOTH);
    }
    for k in 0..3 {
        let u = from + bay * (f64::from(k) + 0.5);
        front.window(f, u, 6.0, [3.0, 2.2], 0.45, [GREEN, OFFICE]);
        // The arch over the sashes is a green panel.
        let head = arch(3.0, [7.6, 7.75], 0.45);
        f.pane(&head, front.on(u, 0.0, 0.08), WEST, GREEN);
        let bars = [-0.5, 0.5].map(|d| [[d, 6.0], [d, 7.7]]);
        f.strokes(front.on(u, 0.0, 0.1), WEST, &bars, 0.14, GREEN);
        // Small panes over the awning.
        let span = [u - bay / 2.0 + 0.45, u + bay / 2.0 - 0.45];
        front.shops(f, span, 3.5, 9.0, [UMBER, STORE]);
        front.block(f, span, [3.5, 4.55], 0.1, FRAME);
        let mut panes: Vec<_> = (0..=7)
            .map(|k| span[0] + (span[1] - span[0]) * f64::from(k) / 7.0)
            .map(|u| [[u, 3.55], [u, 4.5]])
            .collect();
        panes.push([[span[0], 4.02], [span[1], 4.02]]);
        f.strokes(front.on(0.0, 0.0, 0.12), WEST, &panes, 0.05, SMOOTH);
        front.awning(f, span, 3.75, 1.2, UMBER);
    }
}

/// The hardware store: tall panes over a green marble foot, a row of upper
/// windows, and a parapet of combed brick stepped over the middle.
fn hardware(kit: &mut Kit, front: &Front, [from, to]: [f64; 2]) {
    low(kit, &([from, to], [-22.0, 1.2], 6.9, SAND));
    let middle = (from + to) / 2.0;
    let b = &mut kit.body;
    front.block(b, [from, to], [5.4, 6.9], 0.18, BRICK);
    front.block(b, [middle - 2.2, middle + 2.2], [6.9, 7.4], 0.18, BRICK);
    let f = &mut kit.fine;
    front.shops(f, [from + 0.5, to - 0.5], 3.4, 2.8, [FRAME, STORE]);
    for u in [from + 0.3, to - 0.3] {
        front.block(f, [u - 0.3, u + 0.3], [0.0, 5.4], 0.22, SAND);
        front.block(f, [u - 0.32, u + 0.32], [0.0, 0.9], 0.26, MARBLE);
        front.block(f, [u - 0.3, u + 0.3], [5.7, 6.6], 0.28, SMOOTH);
    }
    let upper = [
        [from + 0.6, 3.75],
        [to - 0.6, 3.75],
        [to - 0.6, 5.1],
        [from + 0.6, 5.1],
    ];
    f.pane(&upper, front.on(0.0, 0.0, 0.04), WEST, OFFICE);
    let step = (to - from - 1.2) / 8.0;
    let mut bars: Vec<_> = (0..=8)
        .map(|k| from + 0.6 + step * f64::from(k))
        .map(|u| [[u, 3.75], [u, 5.1]])
        .collect();
    bars.extend([3.8, 5.05].map(|y| [[from + 0.6, y], [to - 0.6, y]]));
    f.strokes(front.on(0.0, 0.0, 0.06), WEST, &bars, 0.1, FRAME);
}

/// The arcade: a wall of round arches before the shops, under a hipped roof
/// of tile that runs back along Elm Street.
fn arcade(kit: &mut Kit) {
    const LINE: f64 = 1.1;
    /// The front from Elm Street to its south end, and its arches.
    const SPAN: [f64; 2] = [-9.4, 12.0];
    const COUNT: usize = 5;
    const WIDTH: f64 = 3.3;
    let behind = [
        [SPAN[0], -1.6],
        [SPAN[1], -1.6],
        [SPAN[1], -1.3],
        [14.5, -1.3],
        [14.5, -26.0],
        [-14.5, -26.0],
        [-14.5, -5.8],
        [SPAN[0], -5.8],
    ];
    let behind = plan(SOUTH, &behind);
    kit.solid(&behind);
    kit.body.extrude(&behind, 0.0, 4.4, TAN, ROOF);
    let pitch = (SPAN[1] - SPAN[0]) / COUNT as f64;
    let mut wall = vec![[SPAN[0], 4.4], [SPAN[0], -1.0]];
    let mut piers = vec![SPAN[0]];
    for k in 0..COUNT {
        let u = SPAN[0] + pitch * (k as f64 + 0.5);
        wall.push([u - WIDTH / 2.0, -1.0]);
        wall.extend(
            arch_curve(WIDTH, [2.1, WIDTH / 2.0], 10)
                .iter()
                .map(|p| [u + p[0], p[1]]),
        );
        wall.push([u + WIDTH / 2.0, -1.0]);
        piers.push(u + pitch / 2.0);
    }
    wall.extend([[SPAN[1], -1.0], [SPAN[1], 4.4]]);
    let front = front(LINE);
    kit.body
        .upright(&wall, front.on(0.0, 0.0, -0.25), WEST, 0.5, TAN);
    for &u in &piers {
        let half = (pitch - WIDTH) / 2.0;
        let ends = [(u - half).max(SPAN[0]), (u + half).min(SPAN[1])];
        kit.solid(&plan(SOUTH, &block(ends, [LINE - 0.5, LINE])));
    }
    // The ends of the walk.
    for u in [[SPAN[0], SPAN[0] + 0.4], [SPAN[1] - 0.4, SPAN[1]]] {
        let end = plan(SOUTH, &block(u, [-1.7, LINE - 0.4]));
        kit.solid(&end);
        kit.body.extrude(&end, 0.0, 4.4, TAN, TAN);
    }
    let middle = [(SPAN[0] + SPAN[1]) / 2.0, -11.5];
    kit.body.roof(
        spot(SOUTH, middle),
        [27.0, SPAN[1] - SPAN[0] + 1.6],
        WEST,
        [4.35, 8.0],
        true,
        [TILE, TILE],
    );
    let shops = Front {
        foot: spot(SOUTH, [0.0, -1.6]),
        facing: WEST,
    };
    let f = &mut kit.fine;
    shops.shops(f, [SPAN[0] + 0.5, SPAN[1] - 0.5], 3.4, 4.2, [FRAME, STORE]);
    for k in 0..COUNT {
        let u = SPAN[0] + pitch * (k as f64 + 0.5);
        let ring = arch_curve(WIDTH + 0.35, [2.1, (WIDTH + 0.35) / 2.0], 10);
        f.upright(
            &band(&ring, 0.28),
            front.on(u, 0.0, 0.0),
            WEST,
            0.1,
            RED_BRICK,
        );
    }
    // One more arch at the end, glazed, and windows toward Elm Street.
    let end = Front {
        foot: spot(SOUTH, [SPAN[0], -2.4]),
        facing: UP,
    };
    end.window(f, 0.0, 0.4, [3.0, 3.2], 1.5, [FRAME, STORE]);
    let ring = arch_curve(3.5, [2.1, 1.75], 10);
    f.upright(
        &band(&ring, 0.28),
        end.on(0.0, 0.0, 0.0),
        UP,
        0.1,
        RED_BRICK,
    );
    let elm = Front {
        foot: spot(SOUTH, [-14.5, -15.9]),
        facing: UP,
    };
    elm.shops(f, [-9.6, 9.6], 3.2, 3.2, [FRAME, STORE]);
}

/// From Elm Street to Bean Avenue: a low plaster front, a taller white one,
/// one with dark timber windows, the clay one with a brick arch, and one
/// under a shingled slope.
fn north_of_elm(kit: &mut Kit) {
    for building in [
        ([14.0, 34.1], [-26.0, -1.6], 5.8, SAND),
        ([-4.0, 14.0], [-31.0, 2.0], 8.0, WHITE),
        ([-11.8, -4.0], [-20.0, 1.0], 6.8, WHITE),
        ([-20.7, -11.8], [-32.0, 0.0], 5.0, CLAY),
        ([-33.5, -22.8], [-33.5, 0.0], 4.8, SAGE),
    ] {
        low(kit, &building);
    }
    let b = &mut kit.body;
    // Tile over the clay front, and shingles over the last.
    for (span, tile) in [([-20.9, -11.7], TILE), ([-33.7, -22.6], SHAKES)] {
        let slope = plan(SOUTH, &block(span, [-1.4, 0.9]));
        b.slab(&slope, [3.6, 5.2], EAST, 0.16, tile);
    }

    let f = &mut kit.fine;
    let shops: &[Shop] = &[
        ([27.4, 34.1], GREEN, Some(GREEN), "DELICATESSEN"),
        ([20.7, 27.4], FRAME, None, "ART"),
        ([14.0, 20.7], CHALK, Some(BLACK), "SCARVES"),
    ];
    low_shops(f, &front(-1.6), shops, 4.0);
    let tall = front(2.0);
    let shops: &[Shop] = &[
        ([5.0, 14.0], CHALK, None, "PHARMACY"),
        ([-4.0, 5.0], CHALK, None, "TRAVEL"),
    ];
    low_shops(f, &tall, shops, 3.8);
    for u in [-1.8, 1.6, 5.0, 8.4, 11.8] {
        tall.window(f, u, 5.0, [1.6, 1.7], 0.0, [CHALK, OFFICE]);
    }
    // Dark timber windows in two tiers between white piers.
    let timber = front(1.0);
    for (u0, u1) in [(-11.4, -8.1), (-7.7, -4.4)] {
        timber.shops(f, [u0, u1], 3.1, 9.0, [FRAME, STORE]);
        let sheet = [[u0, 3.4], [u1, 3.4], [u1, 6.0], [u0, 6.0]];
        f.pane(&sheet, timber.on(0.0, 0.0, 0.04), WEST, OFFICE);
        let mut bars: Vec<_> = (0..=3)
            .map(|k| u0 + (u1 - u0) * f64::from(k) / 3.0)
            .map(|u| [[u, 3.4], [u, 6.0]])
            .collect();
        bars.extend([3.45, 5.0, 5.95].map(|y| [[u0, y], [u1, y]]));
        f.strokes(timber.on(0.0, 0.0, 0.06), WEST, &bars, 0.16, FRAME);
    }
    timber.awning(f, [-11.6, -4.2], 3.5, 1.2, BLACK);
    let word = timber.on(-7.9, 2.48, 1.22);
    f.letters(word, WEST, "BEDDING", 0.24, CHALK);
    brick_arch(f, &front(0.0), -16.2);
    let last = front(0.0);
    last.shops(f, [-33.0, -23.2], 2.9, 2.6, [FRAME, STORE]);
}

/// The clay front's doorway: a wide arch of brick with its name over the
/// glass, between two windows.
fn brick_arch(f: &mut Shapes, front: &Front, u: f64) {
    let ring = arch(3.9, [0.0, 2.2], 1.0);
    f.upright(&ring, front.on(u, 0.0, 0.1), WEST, 0.3, RED_BRICK);
    let opening = arch(2.9, [0.05, 2.0], 0.75);
    f.pane(&opening, front.on(u, 0.0, 0.27), WEST, STORE);
    f.doors(front.on(u, 0.0, 0.3), WEST, [1.5, 2.1], [FRAME, STORE]);
    let word = front.on(u, 2.75, 0.32);
    f.weighted_letters(word, WEST, "PETS", 0.32, 0.16, CHALK);
    for d in [-3.2, 3.2] {
        front.window(f, u + d, 0.9, [1.6, 1.6], 0.0, [CHALK, STORE]);
    }
}

/// The corner across from the north end: shops under a white upper floor
/// with two long gabled roofs along the avenue.
fn bean_corner(kit: &mut Kit) {
    const SPAN: [f64; 2] = [-15.4, 15.4];
    const LINE: f64 = 0.9;
    let outline = plan(UP, &block(SPAN, [-32.5, LINE]));
    kit.solid(&outline);
    kit.body.extrude(&outline, 0.0, 7.2, WHITE, ROOF);
    for v in [-8.4, -25.0] {
        kit.body.roof(
            spot(UP, [0.0, v]),
            [SPAN[1] - SPAN[0], 14.0],
            UP,
            [7.2, 9.7],
            false,
            [SHAKES, WHITE],
        );
    }
    let avenue = Front {
        foot: spot(UP, [0.0, LINE]),
        facing: EAST,
    };
    let bean = Front {
        foot: spot(UP, [SPAN[1], (LINE - 32.5) / 2.0]),
        facing: UP,
    };
    let f = &mut kit.fine;
    for (wall, half) in [(&avenue, 15.4), (&bean, 16.7)] {
        wall.block(f, [-half, half], [7.0, 7.3], 0.25, CHALK);
        wall.block(f, [-half, half], [3.9, 4.15], 0.15, CHALK);
        for k in 0..8 {
            let u = (f64::from(k) - 3.5) * half / 4.0;
            wall.window(f, u, 4.8, [1.7, 1.5], 0.0, [CHALK, OFFICE]);
        }
    }
    let shops: &[Shop] = &[
        ([-15.0, -5.0], FRAME, Some(BLACK), "LUGGAGE"),
        ([-5.0, 5.0], FRAME, Some(BLACK), "DRESSES"),
        ([5.0, 15.0], FRAME, Some(BLACK), "BEAUTY"),
    ];
    low_shops(f, &avenue, shops, 3.45);
    bean.shops(f, [-16.0, 16.0], 3.3, 4.0, [FRAME, DINING]);
}
