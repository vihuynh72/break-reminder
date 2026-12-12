//! What the ground is made of: the share of grass, bare soil, paving and
//! asphalt at each terrain vertex, which the ground shader draws (see
//! `ground.rs`). The map's ground cover (parking, lawns, parks, pitches,
//! water and plazas) goes over open ground, which is lawn, dry grass and
//! soil where buildings are few and low, and paving where they are many and
//! tall. Railway and light-rail tracks lie on top.

use super::ground;
use super::shape::{band, length};
use super::Geometry;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::tile::{inside, Area, AreaKind, Building, RailKind, Tile, TILE_SIZE};

/// Weathered asphalt reflects about a tenth of the light.
pub const ASPHALT: Color = Color::srgb(0.32, 0.32, 0.33);

/// `color` brightened by `tone`.
pub fn shade(color: Color, tone: f64) -> Color {
    let c = color.to_linear() * tone as f32;
    Color::linear_rgb(c.red, c.green, c.blue)
}

/// What the ground under one terrain vertex is: its shares as the vertex
/// color; as uv, how dry the grass is and how much of the paving is brick,
/// or in a car park where the vertex lies in it (see [`stalls`]).
pub struct Ground {
    pub shares: Color,
    pub uv: Vec2,
}

/// The ground an area of cover lays at `p`.
fn cover(area: &Area, p: DVec3) -> Ground {
    let lawn = |dry: f64| Ground {
        shares: ground::terrain(1.0, 0.0, 0.0, 0.0),
        uv: Vec2::new(dry as f32, 0.0),
    };
    match area.kind {
        AreaKind::Parking => Ground {
            shares: ground::terrain(0.0, 0.0, 0.0, 1.0),
            uv: stalls(&area.outline, DVec2::new(p.x, p.z)),
        },
        // Watered lawns, drier in patches.
        AreaKind::Grass | AreaKind::Park => lawn(0.35 * noise(p, 23.0)),
        AreaKind::Pitch => lawn(0.0),
        AreaKind::Water => Ground {
            shares: ground::terrain(0.0, 0.0, 0.0, 0.0),
            uv: Vec2::ZERO,
        },
        AreaKind::Plaza => {
            // Half the plazas are laid in brick.
            let first = area.outline[0];
            let seed = (first.x * 4.0) as i64 as u64 ^ ((first.y * 4.0) as i64 as u64) << 21;
            let brick = super::roads::hash(seed) < 0.5;
            Ground {
                shares: ground::terrain(0.0, 0.0, 1.0, 0.0),
                uv: Vec2::new(0.0, f32::from(u8::from(brick))),
            }
        }
    }
}

/// Where `p` lies in a car park, in meters along its longest side and out
/// from it, so its stalls line up with that side.
fn stalls(outline: &[DVec2], p: DVec2) -> Vec2 {
    let n = outline.len();
    let (a, b) = (0..n)
        .map(|k| (outline[k], outline[(k + 1) % n]))
        .max_by(|x, y| x.0.distance(x.1).total_cmp(&y.0.distance(y.1)))
        .expect("an area has an outline");
    let along = (b - a).normalize_or_zero();
    let d = p - a;
    Vec2::new(d.dot(along) as f32, along.perp_dot(d).abs() as f32)
}

/// Smooth noise in [0, 1] over the ground, changing over about `scale` meters.
pub fn noise(p: DVec3, scale: f64) -> f64 {
    let (x, z) = (p.x / scale, p.z / scale);
    let (i, j) = (x.floor(), z.floor());
    let (u, v) = (smooth(x - i), smooth(z - j));
    let corner = |di: f64, dj: f64| {
        let (a, b) = ((i + di) as i64 as u64, (j + dj) as i64 as u64);
        super::roads::hash(a.wrapping_mul(0x1f1f_1f1f) ^ b.wrapping_mul(0x5bd1_e995))
    };
    let top = corner(0.0, 0.0) + (corner(1.0, 0.0) - corner(0.0, 0.0)) * u;
    let bottom = corner(0.0, 1.0) + (corner(1.0, 1.0) - corner(0.0, 1.0)) * u;
    top + (bottom - top) * v
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// Meters per cell of the built-up map, and the cells either side its
/// average reaches.
const CELL: f64 = 16.0;
const REACH: i32 = 3;
/// Built volume per ground area, in meters, of a quiet residential street
/// and of downtown.
const SUBURB: f64 = 2.5;
const CITY: f64 = 8.0;

/// How built-up the land is around each point of one tile, from 0 for open
/// lawns and houses to 1 for downtown blocks.
struct Density {
    corner: DVec2,
    n: usize,
    cells: Vec<f64>,
}

impl Density {
    /// From the buildings of the tile whose north-west corner is `corner`.
    /// Only this tile's buildings count, so averages stop at its edge.
    fn new(buildings: &[Building], corner: DVec3) -> Self {
        let n = (TILE_SIZE / CELL).ceil() as usize;
        let corner = DVec2::new(corner.x, corner.z);
        let mut volume = vec![0.0; n * n];
        for b in buildings {
            let f = &b.footprint;
            if f.len() < 3 {
                continue;
            }
            let area = (0..f.len())
                .map(|k| f[k].perp_dot(f[(k + 1) % f.len()]))
                .sum::<f64>()
                .abs()
                / 2.0;
            let middle = f.iter().sum::<DVec2>() / f.len() as f64;
            let cell = ((middle - corner) / CELL).floor();
            if cell.x >= 0.0 && cell.y >= 0.0 && (cell.x as usize) < n && (cell.y as usize) < n {
                volume[cell.y as usize * n + cell.x as usize] += area * f64::from(b.height);
            }
        }
        // The volume per area over a square of cells around each one.
        let cells = (0..n * n)
            .map(|k| {
                let (i, j) = ((k % n) as i32, (k / n) as i32);
                let (mut sum, mut count) = (0.0, 0.0);
                for dj in -REACH..=REACH {
                    for di in -REACH..=REACH {
                        let (a, b) = (i + di, j + dj);
                        if a >= 0 && b >= 0 && (a as usize) < n && (b as usize) < n {
                            sum += volume[b as usize * n + a as usize];
                            count += 1.0;
                        }
                    }
                }
                let per_area = sum / (count * CELL * CELL);
                ((per_area - SUBURB) / (CITY - SUBURB)).clamp(0.0, 1.0)
            })
            .collect();
        Self { corner, n, cells }
    }

    /// Blended from the four nearest cell middles.
    fn at(&self, x: f64, z: f64) -> f64 {
        let last = (self.n - 1) as f64;
        let f =
            ((DVec2::new(x, z) - self.corner) / CELL - 0.5).clamp(DVec2::ZERO, DVec2::splat(last));
        let (i, j) = (
            (f.x as usize).min(self.n - 2),
            (f.y as usize).min(self.n - 2),
        );
        let (u, v) = (f.x - i as f64, f.y - j as f64);
        let c = |i: usize, j: usize| self.cells[j * self.n + i];
        let top = c(i, j) + (c(i + 1, j) - c(i, j)) * u;
        let bottom = c(i, j + 1) + (c(i + 1, j + 1) - c(i, j + 1)) * u;
        top + (bottom - top) * v
    }
}

/// The ground cover of one tile.
pub struct Cover<'a> {
    built: Density,
    /// The tile's areas in drawing order, each with its bounding box.
    areas: Vec<(&'a Area, DVec2, DVec2)>,
}

impl<'a> Cover<'a> {
    /// For the tile whose north-west corner is `corner`.
    pub fn new(tile: &'a Tile, corner: DVec3) -> Self {
        let mut areas: Vec<_> = tile
            .areas
            .iter()
            .map(|a| {
                let lo = a.outline.iter().copied().fold(DVec2::INFINITY, DVec2::min);
                let hi = a
                    .outline
                    .iter()
                    .copied()
                    .fold(DVec2::NEG_INFINITY, DVec2::max);
                (a, lo, hi)
            })
            .collect();
        areas.sort_by_key(|(a, _, _)| a.kind);
        Self {
            built: Density::new(&tile.buildings, corner),
            areas,
        }
    }

    /// The last area over `p`, if any.
    fn area_at(&self, p: DVec2) -> Option<&'a Area> {
        let (a, _, _) = self.areas.iter().rev().find(|(a, lo, hi)| {
            p.cmpge(*lo).all() && p.cmple(*hi).all() && inside(std::slice::from_ref(&a.outline), p)
        })?;
        Some(a)
    }

    /// The ground at `p`: the last area over it, else open ground.
    pub fn at(&self, p: DVec3) -> Ground {
        match self.area_at(DVec2::new(p.x, p.z)) {
            Some(area) => cover(area, p),
            None => open(p, self.built.at(p.x, p.z)),
        }
    }
}

/// Half the distance between the rails of standard-gauge track.
const GAUGE: f64 = 0.7175;
/// Meters between points where a track's height is taken from the ground.
const RAIL_STEP: f64 = 4.0;

/// The tile's tracks: two steel rails on a bed, ballast for railways and
/// dark concrete for light rail, laid over the ground.
pub fn rails(geometry: &mut Geometry, tile: &Tile, corner: DVec3) {
    let steel = Color::srgb(0.55, 0.55, 0.56);
    for rail in &tile.rails {
        let (bed, color) = match rail.kind {
            RailKind::Railway => (3.4, Color::srgb(0.33, 0.3, 0.27)),
            RailKind::LightRail => (2.8, Color::srgb(0.27, 0.27, 0.28)),
        };
        let mut line = Vec::new();
        for w in rail.path.windows(2) {
            let pieces = (w[0].distance(w[1]) / RAIL_STEP).ceil().max(1.0);
            for k in 0..pieces as usize {
                line.push(w[0].lerp(w[1], k as f64 / pieces));
            }
        }
        line.extend(rail.path.last());
        let line: Vec<DVec3> = line
            .iter()
            .map(|p| {
                let y = tile.terrain.sample(p.x - corner.x, p.y - corner.z);
                DVec3::new(p.x, y, p.y)
            })
            .collect();
        let len = length(&line);
        band(geometry, &line, 0.0, len, 0.0, bed, 0.08, color);
        for side in [-1.0, 1.0] {
            band(geometry, &line, 0.0, len, side * GAUGE, 0.08, 0.12, steel);
        }
    }
}

/// Open ground at `p` where the land is `built` up (0 to 1): lawn going dry
/// and bare in patches, paved over where the city is dense.
fn open(p: DVec3, built: f64) -> Ground {
    let dry = smooth(noise(p, 41.0));
    let bare = noise(p + DVec3::splat(311.0), 13.0);
    let soil = (((bare - 0.62) / 0.2).clamp(0.0, 1.0) * 0.8).max(dry * 0.25);
    let paved = smooth(built.clamp(0.0, 1.0));
    let green = 1.0 - paved;
    Ground {
        shares: ground::terrain(green * (1.0 - soil), green * soil, paved, 0.0),
        uv: Vec2::new((dry * 0.9) as f32, 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::tile::HeightGrid;

    fn square(x: f64, side: f64) -> Vec<DVec2> {
        vec![
            DVec2::new(x, x),
            DVec2::new(x + side, x),
            DVec2::new(x + side, x + side),
            DVec2::new(x, x + side),
        ]
    }

    fn tile(buildings: Vec<Building>, areas: Vec<Area>) -> Tile {
        Tile {
            tx: 0,
            tz: 0,
            terrain: HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![0.0; 4],
            },
            buildings,
            trees: Vec::new(),
            lights: Vec::new(),
            areas,
            rails: Vec::new(),
        }
    }

    fn blocks(every: f64, side: f64, height: f32) -> Vec<Building> {
        let n = (TILE_SIZE / every) as i32;
        (0..n * n)
            .map(|k| Building {
                footprint: square(0.0, side)
                    .into_iter()
                    .map(|p| p + DVec2::new(f64::from(k % n), f64::from(k / n)) * every)
                    .collect(),
                base_y: 0.0,
                height,
                kind: Default::default(),
                name: None,
            })
            .collect()
    }

    #[test]
    fn towers_read_as_city_and_houses_as_suburb() {
        let built = |b: Vec<Building>| Density::new(&b, DVec3::ZERO).at(250.0, 250.0);
        // Houses: 12 m squares, 6 m tall, every 25 m.
        assert!(built(blocks(25.0, 12.0, 6.0)) < 0.1);
        // Towers: 40 m squares, 40 m tall, every 60 m.
        assert!(built(blocks(60.0, 40.0, 40.0)) > 0.9);
        assert_eq!(Density::new(&[], DVec3::ZERO).at(-10.0, 900.0), 0.0);
    }

    #[test]
    fn areas_cover_open_ground_in_their_drawing_order() {
        let area = |kind, outline| Area {
            kind,
            outline,
            name: None,
        };
        // Listed out of order: the pitch inside the park must still show.
        let t = tile(
            Vec::new(),
            vec![
                area(AreaKind::Pitch, square(120.0, 20.0)),
                area(AreaKind::Park, square(100.0, 100.0)),
            ],
        );
        let cover = Cover::new(&t, DVec3::ZERO);
        let at = |x: f64| cover.area_at(DVec2::splat(x)).map(|a| a.kind);
        assert_eq!(at(110.0), Some(AreaKind::Park));
        assert_eq!(at(130.0), Some(AreaKind::Pitch));
        assert_eq!(at(90.0), None);
    }

    #[test]
    fn stalls_line_up_with_a_car_parks_longest_side() {
        // 20 m deep, its longest side 60 m running north-east, from its
        // far end back to `o`.
        let d = DVec2::new(1.0, -1.0).normalize();
        let n = DVec2::new(d.y, -d.x);
        let o = DVec2::new(100.0, 50.0);
        let lot = [
            o,
            o + n * 20.0 + d * 5.0,
            o + n * 20.0 + d * 50.0,
            o + d * 60.0,
        ];
        let at = stalls(&lot, o + d * 12.0 + n * 5.0);
        assert!((at - Vec2::new(48.0, 5.0)).length() < 1e-4, "{at}");
    }

    #[test]
    fn tracks_lie_on_the_ground_with_rails_a_gauge_apart() {
        let mut t = tile(Vec::new(), Vec::new());
        t.terrain.heights = vec![10.0; 4];
        t.rails = vec![pitstop_map::tile::Rail {
            kind: RailKind::LightRail,
            path: vec![DVec2::new(100.0, 50.0), DVec2::new(100.0, 90.0)],
        }];
        let mut g = Geometry::new(DVec3::ZERO);
        rails(&mut g, &t, DVec3::ZERO);
        let rail_x: Vec<f32> = g
            .positions
            .iter()
            .filter(|p| (p[1] - 10.12).abs() < 1e-4)
            .map(|p| p[0])
            .collect();
        assert!(!rail_x.is_empty());
        for x in rail_x {
            let off = (x - 100.0).abs();
            assert!((off - GAUGE as f32).abs() < 0.05, "a rail at {x}");
        }
        assert!(g.positions.iter().all(|p| p[1] >= 10.0 && p[1] < 10.2));
    }

    #[test]
    fn noise_stays_in_range_and_is_smooth() {
        let mut last = noise(DVec3::ZERO, 10.0);
        for k in 1..2_000 {
            let p = DVec3::new(f64::from(k) * 0.05, 0.0, f64::from(k) * 0.031);
            let v = noise(p, 10.0);
            assert!((0.0..=1.0).contains(&v));
            assert!((v - last).abs() < 0.05, "jumps at {p}");
            last = v;
        }
    }
}
