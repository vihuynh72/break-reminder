//! Market Square, North Market and West Saint John Streets, San José: two
//! plain slabs set at a right angle. Their long sides are bands of white
//! metal panels and dark glass from end to end, their narrow ends blank;
//! the north one shows its blank end down Market Street, tan over a black
//! foot, with a tall screen of pale panels hung on it. White canopies on
//! thin posts run along their feet.
//!
//! Sources: the outlines are OpenStreetMap's (ways 39018316 and 435423241;
//! © OpenStreetMap contributors, ODbL). The heights (roofs 43.8 and
//! 38.3 m, plants 49.0 and 43.1 m, canopies 5.1 m) are measured from the
//! 2020 USGS 3DEP lidar survey of the county. The end wall, the bands and
//! the colors are by eye from a photograph at night on Wikimedia Commons,
//! for shape and color only: of the north end and of the south slab behind
//! it. The north slab's long sides repeat the south one's.

use super::kit::{inset, Finish, Kit, Room};
use super::office_walls::{glass, paint, Frame, ROOF};
use super::{Landmark, Replace};

pub const MARKET_SQUARE: Landmark = Landmark {
    name: "Market Square",
    at: (37.33758, -121.89413),
    replaces: &[Replace::Named("Market Square")],
    bounds: [[-40.0, -1.5, -62.0], [44.0, 50.5, 56.0]],
    build,
};

const WHITE: Finish = panels(0xC9CACB);
const TAN: Finish = panels(0xBDB4A6);
const SCREEN: Finish = Finish::Panels {
    rgb: 0xE4E6E4,
    size: [1.1, 1.9],
    joint: 0.06,
    tone: 0.25,
};
const WINDOW: Finish = glass(Room::Office, 0x1D2229, 3.86, FOOT as f32);
const LOBBY: Finish = glass(Room::Lobby, 0x23282C, FOOT as f32, FOOT as f32);
const BLACK: Finish = paint(0x24262A);
const CANOPY: Finish = Finish::Paint(0xDFE2E3, 0.6, 0.0);
const FRAME: Finish = Finish::Paint(0x555B60, 0.5, 0.3);

/// Metal panels a floor and more tall, joints up them.
const fn panels(rgb: u32) -> Finish {
    Finish::Panels {
        rgb,
        size: [1.5, 9.0],
        joint: 0.05,
        tone: 0.3,
    }
}

/// Where the floors start over the open foot.
const FOOT: f64 = 5.4;

/// A slab with bands of windows along its two long sides, which run along
/// its own u; a canopy runs along the first of them.
struct Slab {
    axes: Frame,
    u: [f64; 2],
    v: [f64; 2],
    floors: u32,
    top: f64,
    ends: Finish,
    plant: ([f64; 2], [f64; 2], f64),
    canopy: f64,
}

/// Along Saint John Street, u toward Market Street.
const SOUTH: Slab = Slab {
    axes: Frame {
        origin: [0.0, 0.0],
        bearing: 59.2,
    },
    u: [-37.0, 22.4],
    v: [17.3, 38.5],
    floors: 10,
    top: 43.8,
    ends: WHITE,
    plant: ([-19.0, 5.5], [19.5, 34.0], 49.0),
    canopy: 4.8,
};
/// Along Market Street, u south-south-east.
const NORTH: Slab = Slab {
    axes: Frame {
        origin: [0.0, 0.0],
        bearing: 149.2,
    },
    u: [-53.7, 4.9],
    v: [-18.3, 7.4],
    floors: 9,
    top: 38.3,
    ends: TAN,
    plant: ([-29.0, -12.0], [-10.6, -0.3], 43.1),
    canopy: 3.4,
};

fn build(kit: &mut Kit) {
    SOUTH.build(kit);
    NORTH.build(kit);

    // The north end: a black foot, and the pale screen hung on two rails.
    let (axes, end, [a, b]) = (&NORTH.axes, NORTH.u[0], NORTH.v);
    let foot = axes.block([end - 0.15, end + 4.0], [a - 0.15, b + 0.15]);
    kit.body.extrude(&foot, 0.0, 5.6, BLACK, BLACK);
    kit.solid(&foot);
    let across = [a + 5.2, b - 5.2];
    let screen = axes.block([end - 0.7, end - 0.35], across);
    kit.body.extrude(&screen, 11.4, 35.9, SCREEN, SCREEN);
    for y in [13.0, 34.0] {
        let rail = axes.block([end - 0.4, end], across);
        kit.body.extrude(&rail, y, y + 0.4, FRAME, FRAME);
    }
    let wall = axes.wall([end, b], [end, a]);
    for along in [6.8, 18.6] {
        let [x, z] = wall.at(along, 0.2);
        kit.fine.service_door([x, 0.0, z], wall.facing(), 1.2);
    }
}

impl Slab {
    fn build(&self, kit: &mut Kit) {
        let ([u0, u1], [v0, v1]) = (self.u, self.v);
        let plan = self.axes.block(self.u, self.v);
        let floor = (self.top - FOOT) / f64::from(self.floors);
        let b = &mut kit.body;
        b.extrude(
            &inset(&plan, 0.25),
            FOOT - 0.2,
            self.top - 0.2,
            WINDOW,
            ROOF,
        );
        // A band is half a floor deep, about the floor.
        for k in 0..=self.floors {
            let y = FOOT + floor * f64::from(k);
            let (from, to) = ((y - 0.95).max(FOOT - 0.3), (y + 1.0).min(self.top));
            b.extrude(&plan, from, to, WHITE, ROOF);
        }
        // The blank ends, a little proud, turn the corners.
        for u in [u0, u1 - 0.6] {
            let end = self.axes.block([u - 0.1, u + 0.7], [v0 - 0.1, v1 + 0.1]);
            kit.body.extrude(&end, 0.0, self.top + 0.1, self.ends, ROOF);
            kit.solid(&end);
        }
        let (u, v, top) = self.plant;
        let b = &mut kit.body;
        b.extrude(&self.axes.block(u, v), self.top - 0.1, top, WHITE, ROOF);

        // The foot stands back in the shade, dark glass behind columns.
        let lobby = inset(&plan, 2.4);
        b.extrude(&lobby, 0.0, FOOT, LOBBY, ROOF);
        kit.solid(&lobby);
        for (v, back) in [(v0, 1.0), (v1, -1.0)] {
            let line = |by: f64| {
                let v = v + back * by;
                let [a, b] = if back > 0.0 { [u0, u1] } else { [u1, u0] };
                self.axes.wall([a, v], [b, v])
            };
            let wall = line(0.0);
            let count = (wall.length() / 7.4).round() as usize;
            let bay = wall.length() / count as f64;
            let columns: Vec<_> = (1..count).map(|k| wall.at(bay * k as f64, -0.6)).collect();
            kit.body.columns(&columns, 0.8, 0.0, FOOT, WHITE);
            kit.posts(&columns, 0.5);
            // Bars on the glass, which the bands hide between the windows.
            let bars = (wall.length() / 1.5).round() as usize;
            line(0.25).uprights(&mut kit.fine, bars, [FOOT, self.top - 0.5], 0.07, FRAME);
            let door = line(2.4);
            let [x, z] = door.at(door.length() / 2.0, 0.08);
            kit.fine
                .doors([x, 0.0, z], door.facing(), [3.4, 2.7], [FRAME, LOBBY]);
        }

        // The canopy, on a row of thin posts.
        let out = v0 - self.canopy;
        let roof = self.axes.block([u0, u1 - 0.5], [out, v0 - 0.1]);
        kit.body.extrude(&roof, 4.6, 5.1, CANOPY, ROOF);
        let count = ((u1 - u0) / 7.4).round();
        let posts: Vec<_> = (0..=count as usize)
            .map(|k| u0 + 0.5 + (u1 - u0 - 1.5) * k as f64 / count)
            .map(|u| self.axes.at(u, out + 0.4))
            .collect();
        kit.body.columns(&posts, 0.3, 0.0, 4.7, CANOPY);
        kit.posts(&posts, 0.25);
    }
}
