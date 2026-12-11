//! Buildings: footprints extruded to their height, with a grid of windows on
//! the walls.

use super::shape::polygon;
use super::Geometry;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    math::{DVec2, DVec3},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use pitstop_map::tile::{Building, HeightGrid};
use std::collections::{HashMap, HashSet};

/// One window of the texture covers a bay this wide and a floor this tall.
const BAY: f64 = 3.0;
const FLOOR: f64 = 3.5;
/// Walls start this far below the lowest ground under the outline.
const SINK: f64 = 0.5;

const WALLS: [(f32, f32, f32); 6] = [
    (0.78, 0.76, 0.72),
    (0.82, 0.72, 0.56),
    (0.62, 0.36, 0.28),
    (0.55, 0.62, 0.7),
    (0.9, 0.9, 0.88),
    (0.6, 0.6, 0.62),
];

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
struct Style {
    floor: f64,
    ground: f64,
    parapet: f64,
    bay: f64,
}

impl Kind {
    fn style(self) -> Style {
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
}

/// What a building is used for, from its footprint `area`, its `height`,
/// how much of its rotated bounding box it fills, and whether most
/// buildings around it are houses.
// shortcut: guessed from size until the map carries the city's land-use
// class per building; then take that class first and keep this as the fallback.
fn kind(area: f64, height: f64, rectangular: f64, homes_around: bool, hash: u32) -> Kind {
    let chance = |p: f64, bits: u32| f64::from((hash >> bits) & 255) < p * 256.0;
    if area < 30.0 || height < 2.5 {
        Kind::Shed
    } else if height > 40.0 {
        Kind::Tower
    } else if height < 12.0 {
        if homes_around && area < 400.0 {
            Kind::House
        } else if area > 2_500.0 {
            Kind::Warehouse
        } else if homes_around {
            Kind::Apartment
        } else {
            Kind::Shop
        }
    } else if area > 1_500.0 && height < 26.0 && rectangular > 0.85 && chance(0.3, 8) {
        Kind::Garage
    } else if homes_around {
        Kind::Apartment
    } else if height > 22.0 || chance(0.4, 16) {
        Kind::Office
    } else {
        Kind::Mixed
    }
}

/// For each building given as (middle, area, height), whether most of the
/// buildings within 120 m are small and low, as houses are.
fn homes_around(sites: &[(DVec2, f64, f64)]) -> Vec<bool> {
    const REACH: f64 = 120.0;
    let small = |&(_, area, height): &(DVec2, f64, f64)| area < 400.0 && height < 12.0;
    let cell = |p: DVec2| ((p.x / REACH).floor() as i64, (p.y / REACH).floor() as i64);
    let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (k, site) in sites.iter().enumerate() {
        grid.entry(cell(site.0)).or_default().push(k);
    }
    sites
        .iter()
        .enumerate()
        .map(|(k, site)| {
            let (cx, cz) = cell(site.0);
            let (mut near, mut houses, mut tall) = (0, 0, 0);
            for (dx, dz) in (-1..=1).flat_map(|dx| (-1..=1).map(move |dz| (dx, dz))) {
                for &j in grid.get(&(cx + dx, cz + dz)).into_iter().flatten() {
                    if j != k && sites[j].0.distance(site.0) < REACH {
                        near += 1;
                        houses += usize::from(small(&sites[j]));
                        tall += usize::from(sites[j].2 > 20.0);
                    }
                }
            }
            if near < 4 {
                small(site)
            } else {
                houses * 10 >= near * 7 && tall * 20 < near
            }
        })
        .collect()
}

/// Floor height and ground floor height for walls rising `height` meters
/// from the ground floor's floor to the eaves or roof deck, so that the
/// floors above the ground floor fill them exactly.
fn floors(style: &Style, height: f64) -> (f64, f64) {
    let above = height - style.ground;
    if above < 0.6 * style.floor {
        return (style.floor, height.max(0.5));
    }
    let n = (above / style.floor).round().max(1.0);
    (above / n, style.ground)
}

/// Adds the buildings of the tile at `corner`, standing on its `ground`.
pub fn build(geometry: &mut Geometry, buildings: &[Building], ground: &HeightGrid, corner: DVec3) {
    let mut drawn = HashSet::new();
    for building in buildings {
        // The county lists some outlines twice; two copies would flicker.
        let key: Vec<[u64; 2]> = building
            .footprint
            .iter()
            .map(|p| [p.x.to_bits(), p.y.to_bits()])
            .collect();
        if !drawn.insert(key) {
            continue;
        }
        let mut outline = building.footprint.clone();
        // Counter-clockwise seen from above, so the walls face out.
        if signed_area(&outline) > 0.0 {
            outline.reverse();
        }
        // The base is the ground at the middle; on a slope the walls reach
        // further down, to the lowest corner.
        let low = outline
            .iter()
            .map(|p| ground.sample(p.x - corner.x, p.y - corner.z))
            .fold(f64::from(building.base_y), f64::min);
        let (bottom, top) = (low - SINK, f64::from(building.base_y + building.height));
        let seed = (outline[0].x * 7.0 + outline[0].y * 13.0).abs() as usize;
        let (r, g, b) = WALLS[seed % WALLS.len()];
        let wall = Color::srgb(r, g, b);

        let mut around = 0.0;
        for (k, &p0) in outline.iter().enumerate() {
            let p1 = outline[(k + 1) % outline.len()];
            let along = p1.distance(p0);
            if along < 1e-6 {
                continue;
            }
            let d = (p1 - p0) / along;
            let normal = Vec3::new(-d.y as f32, 0.0, d.x as f32);
            let (u0, u1) = ((around / BAY) as f32, ((around + along) / BAY) as f32);
            let v = ((top - bottom) / FLOOR) as f32;
            let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
            let corners = [
                geometry.vertex(at(p0, bottom), normal, Vec2::new(u0, v), wall),
                geometry.vertex(at(p1, bottom), normal, Vec2::new(u1, v), wall),
                geometry.vertex(at(p1, top), normal, Vec2::new(u1, 0.0), wall),
                geometry.vertex(at(p0, top), normal, Vec2::new(u0, 0.0), wall),
            ];
            geometry.quad(corners);
            around += along;
        }
        // The roof samples the wall between windows.
        let roof = Color::srgb(r * 0.6, g * 0.6, b * 0.6);
        polygon(geometry, &outline, top, Vec2::splat(0.02), roof);
    }
}

/// Twice the signed area of an (x, z) outline; negative when it runs
/// counter-clockwise seen from above.
fn signed_area(outline: &[DVec2]) -> f64 {
    (0..outline.len())
        .map(|i| outline[i].perp_dot(outline[(i + 1) % outline.len()]))
        .sum()
}

/// One bay of wall with one window, white so each building tints it, with
/// mipmaps so distant facades do not shimmer.
pub fn window_texture() -> Image {
    const N: usize = 128;
    let (wall, glass) = ([235u8, 235, 235, 255], [64u8, 78, 92, 255]);
    let mut level: Vec<[u8; 4]> = (0..N * N)
        .map(|k| {
            let (x, y) = (k % N, k / N);
            if (N * 7 / 32..N * 25 / 32).contains(&x) && (N / 4..N * 13 / 16).contains(&y) {
                glass
            } else {
                wall
            }
        })
        .collect();
    let mut data: Vec<u8> = level.iter().flatten().copied().collect();
    let (mut size, mut levels) = (N, 1);
    while size > 1 {
        let half = size / 2;
        level = (0..half * half)
            .map(|k| {
                let (x, y) = (k % half * 2, k / half * 2);
                let texels = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)];
                std::array::from_fn(|c| {
                    (texels
                        .iter()
                        .map(|&(x, y)| u32::from(level[y * size + x][c]))
                        .sum::<u32>()
                        / 4) as u8
                })
            })
            .collect();
        data.extend(level.iter().flatten());
        (size, levels) = (half, levels + 1);
    }

    let mut image = Image::new_fill(
        Extent3d {
            width: N as u32,
            height: N as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &wall,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 16,
        ..default()
    });
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ground rising 10 m from west to east across a 512 m tile.
    fn slope() -> HeightGrid {
        HeightGrid {
            n: 2,
            cell: 512.0,
            heights: vec![10.0, 20.0, 10.0, 20.0],
        }
    }

    fn building(outline: &[(f64, f64)]) -> Building {
        Building {
            footprint: outline.iter().map(|&(x, z)| DVec2::new(x, z)).collect(),
            base_y: 15.0,
            height: 12.0,
            kind: Default::default(),
            name: None,
        }
    }

    fn inside(outline: &[DVec2], p: DVec2) -> bool {
        let mut inside = false;
        for (k, &a) in outline.iter().enumerate() {
            let b = outline[(k + 1) % outline.len()];
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
                inside = !inside;
            }
        }
        inside
    }

    #[test]
    fn roofs_face_up_and_walls_out_in_either_winding() {
        let l = [
            (250.0, 250.0),
            (270.0, 250.0),
            (270.0, 260.0),
            (260.0, 260.0),
            (260.0, 270.0),
            (250.0, 270.0),
        ];
        for outline in [l.to_vec(), l.iter().rev().copied().collect()] {
            let b = building(&outline);
            let mut g = Geometry::new(DVec3::ZERO);
            build(&mut g, &[b.clone()], &slope(), DVec3::ZERO);
            // Six walls of two triangles, and a roof of four.
            assert_eq!(g.indices.len() / 3, 16);
            for t in g.indices.chunks(3) {
                let [a, b2, c] = [0, 1, 2].map(|k| Vec3::from(g.positions[t[k] as usize]));
                let normal = (b2 - a).cross(c - a).normalize();
                if normal.y.abs() > 0.5 {
                    assert!(normal.y > 0.0, "roof faces down at {a}");
                } else {
                    let out = ((a + b2 + c) / 3.0 + normal * 0.1).xz().as_dvec2();
                    assert!(!inside(&b.footprint, out), "wall faces in at {a}");
                }
            }
        }
    }

    #[test]
    fn walls_reach_the_lowest_ground_and_twins_are_drawn_once() {
        let b = building(&[
            (100.0, 100.0),
            (140.0, 100.0),
            (140.0, 140.0),
            (100.0, 140.0),
        ]);
        let (mut once, mut twice) = (Geometry::new(DVec3::ZERO), Geometry::new(DVec3::ZERO));
        build(&mut once, &[b.clone()], &slope(), DVec3::ZERO);
        build(&mut twice, &[b.clone(), b], &slope(), DVec3::ZERO);
        assert_eq!(once.positions, twice.positions);
        let bottom = once.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        // The west wall stands where the ground is lowest.
        let ground = 10.0 + 10.0 * 100.0 / 512.0;
        assert!(
            (f64::from(bottom) - (ground - SINK)).abs() < 1e-4,
            "{bottom}"
        );
    }

    #[test]
    fn floors_fill_the_walls() {
        let office = Kind::Office.style();
        let (floor, ground) = floors(&office, 40.0);
        let n = (40.0 - ground) / floor;
        assert!((n - n.round()).abs() < 1e-9 && (floor - 3.8).abs() < 0.4);
        // Too short for a second floor: one tall ground floor.
        assert_eq!(floors(&Kind::Shop.style(), 6.0).1, 6.0);
    }

    #[test]
    fn kinds_follow_size_and_neighbours() {
        assert_eq!(kind(150.0, 6.0, 0.9, true, 0), Kind::House);
        assert_eq!(kind(150.0, 6.0, 0.9, false, 0), Kind::Shop);
        assert_eq!(kind(5_000.0, 9.0, 0.9, false, 0), Kind::Warehouse);
        assert_eq!(kind(2_000.0, 90.0, 0.9, false, 0), Kind::Tower);
        assert_eq!(kind(12.0, 3.0, 0.9, true, 0), Kind::Shed);
        let street = [
            (0.0, 0.0),
            (20.0, 0.0),
            (40.0, 0.0),
            (60.0, 0.0),
            (80.0, 0.0),
        ]
        .map(|(x, z)| (DVec2::new(x, z), 160.0, 5.0));
        assert!(homes_around(&street).iter().all(|&h| h));
        let mut downtown = street.to_vec();
        downtown.push((DVec2::new(30.0, 30.0), 3_000.0, 60.0));
        assert!(!homes_around(&downtown)[0]);
    }
}
