//! The frame of a glass ground floor, as the campus's newer buildings have
//! it: piers standing out of the glass, mullions between them, a base
//! under the glass broken at the doors, a transom over the doors' heads,
//! and pairs of glass doors.

use super::kit::{bearing, dir, rect, stations, Finish, Shapes};
use bevy::math::DVec2;
use pitstop_map::tile::inside;

/// How a ground floor's frame looks.
pub(super) struct Storefront {
    /// The piers, and how far apart they stand.
    pub piers: Finish,
    pub spacing: f64,
    /// The mullions, the base, the transom and the doors' frames.
    pub frame: Finish,
    /// The doors' glass.
    pub glass: Finish,
    /// The top of the piers and mullions: the glass's.
    pub top: f64,
}

/// A door: its middle on the wall, the way out and its width.
pub(super) type Door = (DVec2, f64, f64);

impl Storefront {
    /// The frame round every face of `outline` (kit meters, either
    /// winding) 2 m long or more, and `doors` in it.
    pub(super) fn draw(&self, s: &mut Shapes, outline: &[[f64; 2]], doors: &[Door]) {
        let ring: Vec<DVec2> = outline.iter().map(|&p| DVec2::from(p)).collect();
        let n = ring.len();
        let near_door =
            |p: DVec2, by: f64| doors.iter().any(|&(d, _, w)| d.distance(p) < w / 2.0 + by);
        for k in 0..n {
            let (a, b) = (ring[k], ring[(k + 1) % n]);
            let length = a.distance(b);
            if length < 2.0 {
                continue;
            }
            let along = (b - a) / length;
            let mut out = along.perp();
            if inside(std::slice::from_ref(&ring), (a + b) / 2.0 + out * 0.5) {
                out = -out;
            }
            let facing = bearing([0.0, 0.0], out.to_array());
            let run = bearing(a.to_array(), b.to_array());
            // The base, broken at the doors on this face.
            let mut cuts = vec![0.0];
            for &(d, _, w) in doors {
                let t = (d - a).dot(along);
                if (d - a).perp_dot(along).abs() < 0.5 && (0.0..length).contains(&t) {
                    cuts.extend([t - w / 2.0 - 0.1, t + w / 2.0 + 0.1]);
                }
            }
            cuts.push(length);
            for piece in cuts.chunks(2) {
                let [from, to] = [piece[0], piece[1]];
                let middle = (a + along * (from + to) / 2.0 + out * 0.06).to_array();
                s.extrude(
                    &rect(middle, [to - from, 0.12], run),
                    0.0,
                    0.35,
                    self.frame,
                    self.frame,
                );
            }
            let middle = ((a + b) / 2.0 + out * 0.06).to_array();
            s.extrude(
                &rect(middle, [length, 0.1], run),
                2.95,
                3.05,
                self.frame,
                self.frame,
            );
            let line = [a.to_array(), b.to_array()];
            let piers = stations(&line, self.spacing);
            for &p in &piers {
                if !near_door(DVec2::from(p), 0.4) {
                    let q = (DVec2::from(p) + out * 0.18).to_array();
                    s.extrude(
                        &rect(q, [0.36, 0.6], facing),
                        0.0,
                        self.top,
                        self.piers,
                        self.piers,
                    );
                }
            }
            for p in stations(&line, 1.5) {
                let p = DVec2::from(p);
                let by_pier = piers.iter().any(|&q| DVec2::from(q).distance(p) < 0.7);
                if !by_pier && !near_door(p, 0.2) {
                    let q = (p + out * 0.06).to_array();
                    s.extrude(
                        &rect(q, [0.12, 0.08], facing),
                        0.35,
                        self.top,
                        self.frame,
                        self.frame,
                    );
                }
            }
        }
        for &(d, facing, width) in doors {
            let [x, z] = (d + dir(facing) * 0.1).to_array();
            s.doors([x, 0.0, z], facing, [width, 2.7], [self.frame, self.glass]);
        }
    }
}
