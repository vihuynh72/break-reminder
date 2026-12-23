//! Swig Residence Hall (1966), the tallest building of Santa Clara
//! University: eleven floors of taupe concrete at Market Street, its long
//! sides ribbed from the ground up, the ribs curving out at the top to
//! carry a wide crown with a slotted parapet, and a column of balconies up
//! the middle of each end.
//!
//! Sources: OpenStreetMap's way 211301180 (© OpenStreetMap contributors,
//! ODbL) for the outline and the eleven floors; Santa Clara County's
//! building heights for its 37 m; a photograph on Wikimedia Commons ("KSCU
//! transmitter Swig Hall.jpg") for the ribs, crown, balconies and color.

use super::kit::{dir, rect, Finish, Kit, Room};
use super::santa_clara_halls::{at, block, faces, glass};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const SWIG_HALL: Landmark = Landmark {
    name: "Santa Clara University, Swig Residence Hall",
    at: (37.347079, -121.940321),
    replaces: &[Replace::Named("Swig Residence Hall")],
    bounds: [[-38.0, -2.5, -27.0], [38.0, 45.0, 27.0]],
    build,
};

const CONCRETE: Finish = Finish::Paint(0xB9AF9F, 0.9, 0.0);
const PALE: Finish = Finish::Paint(0xCFC8BB, 0.9, 0.0);
/// The parapet's slots, as joints between narrow panels.
const SLOTS: Finish = Finish::Panels {
    rgb: 0xB9AF9F,
    size: [0.7, 2.4],
    joint: 0.22,
    tone: 0.6,
};
const STEEL: Finish = Finish::Paint(0x8A3A34, 0.6, 0.2);

const FLOOR: f64 = 2.9;
const CROWN: f64 = 34.2;
const U: [f64; 2] = [-31.4, 31.4];
const V: [f64; 2] = [-8.0, 8.0];

fn build(kit: &mut Kit) {
    let walls = |by: f64| block([U[0] + by, U[1] - by], [V[0] + by, V[1] - by]);
    let b = &mut kit.body;
    let rooms = glass(Room::Residence, FLOOR as f32, 4.0);
    b.extrude(&walls(0.9), 0.0, CROWN, rooms, CONCRETE);
    b.extrude(&walls(0.6), 0.0, 1.2, CONCRETE, CONCRETE);
    for k in 0..=10 {
        let y = 4.0 + FLOOR * f64::from(k) - 0.3;
        b.extrude(&walls(0.6), y, y + 1.15, CONCRETE, CONCRETE);
    }
    b.extrude(&walls(-1.5), CROWN, CROWN + 0.6, PALE, CONCRETE);
    b.extrude(&walls(-1.4), CROWN + 0.6, 37.0, SLOTS, Finish::Deck(0));
    kit.solid(&walls(0.0));
    for (middle, facing, length) in faces(U, V) {
        let right = dir(facing - 90.0);
        let foot =
            |r: f64, out: f64| -> [f64; 2] { (middle + right * r + dir(facing) * out).to_array() };
        if length > 20.0 {
            // A rib, seen from the side: straight, then curving out.
            let rib = [
                [-0.9, 0.0],
                [0.0, 0.0],
                [0.0, 29.0],
                [0.35, 31.6],
                [1.3, CROWN],
                [-0.9, CROWN],
            ];
            for k in 0..=24 {
                let r = (f64::from(k) / 24.0 - 0.5) * (length - 0.6);
                let [x, z] = foot(r, 0.0);
                kit.body
                    .upright(&rib, [x, 0.0, z], facing + 90.0, 0.5, CONCRETE);
            }
            continue;
        }
        // The end: blank either side of the balconies.
        for side in [-1.0, 1.0] {
            let plate = rect(foot(side * 5.1, -0.45), [5.6, 0.9], facing + 90.0);
            kit.body.extrude(&plate, 0.0, CROWN, CONCRETE, CONCRETE);
        }
        for k in 0..=9 {
            let y = 4.0 + FLOOR * f64::from(k);
            let rail = rect(foot(0.0, 0.1), [4.2, 0.7], facing + 90.0);
            kit.fine.extrude(&rail, y - 0.2, y + 0.95, PALE, PALE);
        }
    }
    // The radio mast.
    let [x, z] = DVec2::from(at(-24.0, 0.0)).to_array();
    kit.signature.bar([x, 36.5, z], [x, 44.0, z], 0.22, STEEL);
}
