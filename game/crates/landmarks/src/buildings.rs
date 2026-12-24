//! The walls of buildings, laid out in the bays the facade shader paints
//! windows in.

use super::facade::{with_bay, with_count};
use super::Geometry;
use bevy_color::Color;
use glam::{DVec2, DVec3, Vec2, Vec3};

/// Walls that meet at a turn gentler than 30 degrees (this is its cosine)
/// make one facade, so a curved wall gets one evenly spaced row of windows.
const SMOOTH: f64 = 0.866;
/// Each facade's bays are numbered from a multiple of this, so the shader
/// can tell facades apart; after `FACADES` facades the numbers start over,
/// keeping them small enough to place windows to the millimeter.
const FACADE: f64 = 100.0;
pub const FACADES: usize = 8;

/// What a building is used for. The numbers are the facade shader's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    House = 0,
    Apartment = 1,
    /// Shops under flats or offices.
    Mixed = 2,
    Shop = 3,
    Office = 4,
    Tower = 5,
    Garage = 6,
    Warehouse = 7,
    /// Sheds, carports and huts: no windows.
    Shed = 8,
}

/// The layout of a kind of building, in meters.
pub struct Style {
    pub floor: f64,
    pub ground: f64,
    pub parapet: f64,
    pub bay: f64,
}

impl Kind {
    pub fn style(self) -> Style {
        let style = |floor, ground, parapet, bay| Style {
            floor,
            ground,
            parapet,
            bay,
        };
        match self {
            Kind::House => style(2.9, 2.9, 0.0, 3.2),
            Kind::Apartment => style(3.0, 3.2, 0.8, 3.4),
            Kind::Mixed => style(3.4, 4.6, 1.0, 3.6),
            Kind::Shop => style(3.6, 4.8, 1.3, 4.2),
            Kind::Office => style(3.8, 5.0, 1.0, 3.0),
            Kind::Tower => style(3.9, 6.0, 2.5, 1.6),
            Kind::Garage => style(3.1, 3.4, 1.1, 8.0),
            // One tall floor of tilt-up panels.
            Kind::Warehouse => style(100.0, 100.0, 0.8, 7.5),
            Kind::Shed => style(3.0, 3.0, 0.0, 3.0),
        }
    }

    /// The width of one bay of windows, in meters.
    pub fn bay(self) -> f64 {
        self.style().bay
    }
}

impl Style {
    /// The style a building of this kind takes, its floors and bays a
    /// little taller or wider than its neighbours' by its `hash`.
    pub fn varied(kind: Kind, hash: u32) -> Style {
        let r = |bits: u32| f64::from((hash.rotate_left(bits) >> 24) & 255) / 255.0;
        let style = kind.style();
        if matches!(kind, Kind::Warehouse | Kind::Shed) {
            return style;
        }
        Style {
            floor: style.floor * (0.95 + 0.12 * r(5)),
            ground: style.ground * (0.95 + 0.15 * r(11)),
            bay: style.bay * (0.88 + 0.27 * r(17)),
            ..style
        }
    }
}

/// How a building's walls are drawn.
pub struct Wall {
    /// Height where the walls start, below ground.
    pub bottom: f64,
    /// Height of the ground floor's floor.
    pub base: f64,
    /// Width of one bay of windows.
    pub bay: f64,
    pub color: Color,
    /// For walls too short for a window.
    pub plain: Color,
}

/// One facade: walls in a row that meet at gentle turns, and the bays that
/// fit it.
pub struct Run {
    /// Each wall by the index of its first corner, in order.
    pub walls: Vec<usize>,
    pub span: f64,
    pub bays: f64,
}

/// The facades of a counter-clockwise outline with bays `bay` m wide.
fn runs(outline: &[DVec2], bay: f64) -> Vec<Run> {
    let n = outline.len();
    let dir = |k: usize| (outline[(k + 1) % n] - outline[k]).normalize_or_zero();
    // Whether the corner where wall k starts is gentle.
    let smooth = |k: usize| dir((k + n - 1) % n).dot(dir(k)) > SMOOTH;
    let start = (0..n).find(|&k| !smooth(k)).unwrap_or(0);
    let mut runs: Vec<Run> = Vec::new();
    for i in 0..n {
        let k = (start + i) % n;
        if i == 0 || !smooth(k) {
            runs.push(Run {
                walls: Vec::new(),
                span: 0.0,
                bays: 0.0,
            });
        }
        let run = runs.last_mut().expect("a run was started");
        run.walls.push(k);
        run.span += outline[(k + 1) % n].distance(outline[k]);
    }
    for run in &mut runs {
        run.bays = (run.span / bay).round().max(1.0);
    }
    runs
}

/// Adds the walls of a counter-clockwise outline up to `top`, and returns
/// its facades. Walls that meet at gentle turns form one facade whose bays
/// fit it exactly; `breaks` gives where along a wall its top changes slope.
pub fn walls(
    geometry: &mut Geometry,
    outline: &[DVec2],
    wall: &Wall,
    top: impl Fn(DVec2) -> f64,
    breaks: impl Fn(DVec2, DVec2) -> Vec<f64>,
) -> Vec<Run> {
    let n = outline.len();
    let next = |k: usize| outline[(k + 1) % n];
    let dir: Vec<DVec2> = (0..n)
        .map(|k| (next(k) - outline[k]).normalize_or_zero())
        .collect();
    let length: Vec<f64> = (0..n).map(|k| next(k).distance(outline[k])).collect();
    let out = |k: usize| DVec2::new(-dir[k].y, dir[k].x);
    let smooth = |k: usize| dir[(k + n - 1) % n].dot(dir[k]) > SMOOTH;
    let runs = runs(outline, wall.bay);

    for (r, run) in runs.iter().enumerate() {
        let (span, bays) = (run.span, run.bays);
        let color = if span < wall.bay * 0.5 {
            wall.plain
        } else {
            with_count(with_bay(wall.color, span / bays), bays)
        };
        let u0 = FACADE * (r % FACADES) as f64;
        let mut along = 0.0;
        for &k in &run.walls {
            if length[k] < 1e-6 {
                continue;
            }
            let (p0, p1) = (outline[k], next(k));
            // Shared corners of a facade take the mean of both walls' facing.
            let n0 = if smooth(k) {
                out((k + n - 1) % n) + out(k)
            } else {
                out(k)
            };
            let n1 = if smooth((k + 1) % n) {
                out(k) + out((k + 1) % n)
            } else {
                out(k)
            };
            let mut stops = vec![0.0];
            stops.extend(breaks(p0, p1));
            stops.push(1.0);
            for w in stops.windows(2) {
                let corners = [w[0], w[1]].map(|t| {
                    let p = p0.lerp(p1, t);
                    let normal = n0.lerp(n1, t).normalize_or_zero();
                    let normal = Vec3::new(normal.x as f32, 0.0, normal.y as f32);
                    let u = (u0 + (along + t * length[k]) * bays / span) as f32;
                    (p, normal, u)
                });
                let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
                let v = |y: f64| (y - wall.base) as f32;
                let [(pa, na, ua), (pb, nb, ub)] = corners;
                let (ta, tb) = (top(pa), top(pb));
                let quad = [
                    geometry.vertex(
                        at(pa, wall.bottom),
                        na,
                        Vec2::new(ua, v(wall.bottom)),
                        color,
                    ),
                    geometry.vertex(
                        at(pb, wall.bottom),
                        nb,
                        Vec2::new(ub, v(wall.bottom)),
                        color,
                    ),
                    geometry.vertex(at(pb, tb), nb, Vec2::new(ub, v(tb)), color),
                    geometry.vertex(at(pa, ta), na, Vec2::new(ua, v(ta)), color),
                ];
                geometry.quad(quad);
            }
            along += length[k];
        }
    }
    runs
}

/// The footprint without repeated corners, counter-clockwise seen from
/// above so the walls face out.
pub fn clean(footprint: &[DVec2]) -> Vec<DVec2> {
    let mut outline: Vec<DVec2> = Vec::with_capacity(footprint.len());
    for &p in footprint {
        if outline.last().is_none_or(|q| q.distance(p) > 0.05) {
            outline.push(p);
        }
    }
    while outline.len() > 2 && outline[0].distance(outline[outline.len() - 1]) <= 0.05 {
        outline.pop();
    }
    if signed_area(&outline) > 0.0 {
        outline.reverse();
    }
    outline
}

/// Twice the signed area of an (x, z) outline; negative when it runs
/// counter-clockwise seen from above.
pub fn signed_area(outline: &[DVec2]) -> f64 {
    (0..outline.len())
        .map(|i| outline[i].perp_dot(outline[(i + 1) % outline.len()]))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn a_curved_wall_is_one_facade_of_whole_bays() {
        let circle: Vec<DVec2> = (0..36)
            .map(|k| {
                DVec2::new(200.0, 200.0)
                    + DVec2::from_angle(f64::from(k) * 10f64.to_radians()) * 20.0
            })
            .collect();
        let wall = Wall {
            bottom: 0.0,
            base: 0.0,
            bay: 3.0,
            color: Color::WHITE,
            plain: Color::BLACK,
        };
        let mut g = Geometry::new(DVec3::ZERO);
        walls(&mut g, &clean(&circle), &wall, |_| 10.0, |_, _| Vec::new());
        let u: Vec<f32> = g.uvs.iter().map(|uv| uv[0]).collect();
        let (lo, hi) = u
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &u| (lo.min(u), hi.max(u)));
        let perimeter = 36.0 * 2.0 * 20.0 * (5f64.to_radians()).sin();
        assert_eq!(lo, 0.0);
        assert!(
            (f64::from(hi) - (perimeter / 3.0).round()).abs() < 1e-3,
            "{hi}"
        );
        // The walls shade as one curve: neighbouring quads share normals.
        assert!(g.normals.iter().all(|n| n[1] == 0.0));
        let distinct: HashSet<[i32; 3]> = g
            .normals
            .iter()
            .map(|n| n.map(|c| (c * 1e4).round() as i32))
            .collect();
        assert_eq!(distinct.len(), 36);
    }
}
