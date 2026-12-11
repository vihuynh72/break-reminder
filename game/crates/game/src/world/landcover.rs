//! What the ground is made of, as the colors the terrain and road meshes
//! are painted with. The map's ground cover (parking, lawns, parks,
//! pitches, water and plazas) goes over open ground, which is lawn, dry
//! grass and soil where buildings are few and low, and paving where they
//! are many and tall. Railway and light-rail tracks lie on top.

use super::shape::{band, length};
use super::Geometry;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::tile::{inside, Area, AreaKind, Building, RailKind, Tile, TILE_SIZE};

/// Weathered asphalt reflects about a tenth of the light.
pub const ASPHALT: Color = Color::srgb(0.32, 0.32, 0.33);
pub const GUTTER_PAN: Color = Color::srgb(0.5, 0.49, 0.46);
pub const CONCRETE: Color = Color::srgb(0.6, 0.59, 0.56);
pub const CURB_FACE: Color = Color::srgb(0.68, 0.67, 0.64);
pub const GRASS: Color = Color::srgb(0.27, 0.36, 0.15);
const LAWN: Color = Color::srgb(0.25, 0.36, 0.13);
const DRY: Color = Color::srgb(0.46, 0.43, 0.26);
const SOIL: Color = Color::srgb(0.4, 0.33, 0.24);
const PAVED: Color = Color::srgb(0.5, 0.49, 0.46);

// shortcut: the palette tints the road and terrain materials, and vertex
// colors multiply that tint, so these divide it out; once those materials
// are white, drop the division.
const ROAD_TINT: Color = Color::srgb(0.17, 0.17, 0.18);
const TERRAIN_TINT: Color = Color::srgb(0.55, 0.54, 0.5);

/// The vertex color that shows `color`, brightened by `tone`, on the road material.
pub fn on_road(color: Color, tone: f64) -> Color {
    over(ROAD_TINT, color, tone)
}

/// The vertex color that shows `color` on the terrain material.
pub fn on_ground(color: Color) -> Color {
    over(TERRAIN_TINT, color, 1.0)
}

fn over(tint: Color, color: Color, tone: f64) -> Color {
    let (t, c) = (tint.to_linear(), color.to_linear());
    let tone = tone as f32;
    Color::linear_rgb(
        c.red * tone / t.red,
        c.green * tone / t.green,
        c.blue * tone / t.blue,
    )
}

/// The color of each kind of ground cover.
fn cover(kind: AreaKind) -> Color {
    match kind {
        AreaKind::Parking => Color::srgb(0.3, 0.3, 0.31),
        AreaKind::Grass => LAWN,
        AreaKind::Park => Color::srgb(0.22, 0.37, 0.12),
        AreaKind::Pitch => Color::srgb(0.27, 0.44, 0.15),
        AreaKind::Water => Color::srgb(0.1, 0.17, 0.2),
        AreaKind::Plaza => Color::srgb(0.62, 0.58, 0.52),
    }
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

    /// The kind of the last area over `p`, if any.
    fn area_at(&self, p: DVec2) -> Option<AreaKind> {
        let (a, _, _) = self.areas.iter().rev().find(|(a, lo, hi)| {
            p.cmpge(*lo).all() && p.cmple(*hi).all() && inside(std::slice::from_ref(&a.outline), p)
        })?;
        Some(a.kind)
    }

    /// The color of the ground at `p`: the last area over it, else open ground.
    pub fn color(&self, p: DVec3) -> Color {
        let color = match self.area_at(DVec2::new(p.x, p.z)) {
            Some(kind) => cover(kind),
            None => open(p, self.built.at(p.x, p.z)),
        };
        let shade = (0.9 + 0.2 * noise(p + DVec3::splat(97.0), 5.0)) as f32;
        let c = color.to_srgba();
        Color::srgb(c.red * shade, c.green * shade, c.blue * shade)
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

/// The color of open ground at `p` where the land is `built` up (0 to 1).
fn open(p: DVec3, built: f64) -> Color {
    let dry = smooth(noise(p, 41.0));
    let mut green = LAWN.mix(&DRY, dry as f32 * 0.8);
    let bare = noise(p + DVec3::splat(311.0), 13.0);
    if bare > 0.62 {
        green = green.mix(&SOIL, (((bare - 0.62) / 0.2).min(1.0) * 0.8) as f32);
    }
    let paved = PAVED.mix(&CONCRETE, noise(p, 17.0) as f32);
    green.mix(&paved, smooth(built.clamp(0.0, 1.0)) as f32)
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
        let at = |x: f64| cover.area_at(DVec2::splat(x));
        assert_eq!(at(110.0), Some(AreaKind::Park));
        assert_eq!(at(130.0), Some(AreaKind::Pitch));
        assert_eq!(at(90.0), None);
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
