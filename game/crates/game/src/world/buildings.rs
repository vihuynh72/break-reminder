//! Buildings: footprints raised to their height under pitched or flat
//! roofs. Each gets a kind, and the facade shader paints its walls by kind
//! with windows laid out in meters (see `facade`).

use super::campus;
use super::facade::{ordinary, tag, with_bay, with_count, Surface};
use super::fronts::{self, Front};
use super::landmarks;
use super::roofs::{self, Flat, Frame, Pitched};
use super::Geometry;
use bevy::{
    asset::RenderAssetUsages,
    math::{DVec2, DVec3},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use pitstop_map::tile::{Building, BuildingKind, HeightGrid};
use std::collections::{HashMap, HashSet};

/// Walls start this far below the lowest ground under the outline.
const SINK: f64 = 0.5;
/// Walls that meet at a turn gentler than 30 degrees (this is its cosine)
/// make one facade, so a curved wall gets one evenly spaced row of windows.
const SMOOTH: f64 = 0.866;
/// Each facade's bays are numbered from a multiple of this, so the shader
/// can tell facades apart; after `FACADES` facades the numbers start over,
/// keeping them small enough to place windows to the millimeter.
const FACADE: f64 = 100.0;
pub(super) const FACADES: usize = 8;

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

    /// The width of one bay of windows, in meters.
    pub(super) fn bay(self) -> f64 {
        self.style().bay
    }
}

/// What a building is used for: the map's kind where it knows one and the
/// size agrees, else a guess from its footprint `area`, its `height` and
/// whether most buildings around it are houses. `campus` is whether it
/// stands unnamed on the university's grounds.
fn kind(
    map: BuildingKind,
    campus: bool,
    area: f64,
    height: f64,
    homes_around: bool,
    hash: u32,
) -> Kind {
    let chance = |p: f64, bits: u32| f64::from((hash >> bits) & 255) < p * 256.0;
    let tall = |kind| if height > 40.0 { Kind::Tower } else { kind };
    if area < 30.0 || height < 2.5 {
        return Kind::Shed;
    }
    match map {
        BuildingKind::House if area < 400.0 && height < 12.0 => return Kind::House,
        // Too big for a house, on residential land.
        BuildingKind::House => {
            return kind(BuildingKind::Unknown, campus, area, height, true, hash)
        }
        BuildingKind::Apartments => return tall(Kind::Apartment),
        BuildingKind::Retail if height < 12.0 => return Kind::Shop,
        BuildingKind::Retail => return tall(Kind::Mixed),
        BuildingKind::Office => return tall(Kind::Office),
        BuildingKind::Tower => return Kind::Tower,
        BuildingKind::Industrial => return Kind::Warehouse,
        BuildingKind::ParkingGarage => return Kind::Garage,
        // The university's unnamed small and low buildings are its sheds,
        // stores, plant rooms and grounds yards: painted panels with doors
        // under a flat roof.
        BuildingKind::Civic if campus && area < 600.0 && height < 7.5 => return Kind::Warehouse,
        // Schools, churches and halls: stucco and punched windows when low.
        BuildingKind::Civic if height < 12.0 => return Kind::Apartment,
        BuildingKind::Civic => return tall(Kind::Office),
        BuildingKind::Unknown | BuildingKind::Other => {}
    }
    if height > 40.0 {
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

impl Style {
    /// The style a building of this kind takes, its floors and bays a
    /// little taller or wider than its neighbours' by its `hash`.
    fn varied(kind: Kind, hash: u32) -> Style {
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

/// Adds the buildings of the tile at `corner`, standing on its `ground`,
/// but for those a landmark stands in for, and returns their lettering,
/// which shows only near the camera.
pub fn build(
    geometry: &mut Geometry,
    buildings: &[Building],
    ground: &HeightGrid,
    corner: DVec3,
) -> Geometry {
    let mut fine = Geometry::new(geometry.corner);
    let mut drawn = HashSet::new();
    let mut outlines = Vec::new();
    let replaced = landmarks::replaced(buildings);
    for (building, _) in buildings.iter().zip(replaced).filter(|(_, r)| !r) {
        // The county lists some outlines twice; two copies would flicker.
        let key: Vec<[u64; 2]> = building
            .footprint
            .iter()
            .map(|p| [p.x.to_bits(), p.y.to_bits()])
            .collect();
        if !drawn.insert(key) {
            continue;
        }
        let outline = clean(&building.footprint);
        if outline.len() >= 3 {
            outlines.push((building, outline));
        }
    }
    let sites: Vec<(DVec2, f64, f64)> = outlines
        .iter()
        .map(|(building, outline)| {
            let middle = outline.iter().sum::<DVec2>() / outline.len() as f64;
            let area = -signed_area(outline) / 2.0;
            (middle, area, f64::from(building.height))
        })
        .collect();
    let homes = homes_around(&sites);
    for (k, (building, outline)) in outlines.iter().enumerate() {
        let (middle, area, height) = sites[k];
        let frame = Frame::of(outline);
        let hash = hash(middle);
        let rectangular = area / frame.area().max(1e-9);
        let campus = building.name.is_none() && campus::on_grounds(middle);
        let kind = kind(building.kind, campus, area, height, homes[k], hash);

        // The base is the ground at the middle; on a slope the walls reach
        // further down, to the lowest corner.
        let base = f64::from(building.base_y);
        let low = outline
            .iter()
            .map(|p| ground.sample(p.x - corner.x, p.y - corner.z))
            .fold(base, f64::min);
        let top = base + height;
        let style = Style::varied(kind, hash);
        let id = kind as u32;
        match pitched(kind, &frame, rectangular, area, base, top, hash) {
            Some(roof) => {
                let outline = &simplify(outline, 0.3);
                let (floor, ground) = floors(&style, roof.eave - base);
                let surface = Surface::Wall {
                    floor: floor as f32,
                    ground: ground as f32,
                    top: (roof.eave - base) as f32,
                };
                let wall = Wall {
                    bottom: low - SINK,
                    base,
                    bay: style.bay,
                    color: ordinary(tag(id, hash, surface)),
                    plain: tag(id, hash, Surface::Plain),
                };
                let runs = walls(
                    geometry,
                    outline,
                    &wall,
                    |p| roof.height(p),
                    |a, b| roof.breaks(a, b),
                );
                roofs::pitched(
                    geometry,
                    &roof,
                    outline,
                    tag(id, hash, Surface::Roof),
                    tag(id, hash, Surface::Plain),
                );
                let front = Front {
                    outline,
                    runs: &runs,
                    kind,
                    hash,
                    base,
                    ground,
                    floor,
                    top: roof.eave - base,
                };
                fronts::build(geometry, &mut fine, &front, Some(&roof));
            }
            None => {
                let parapet = style.parapet.min(height * 0.2);
                let deck = top - parapet;
                let (floor, ground) = floors(&style, deck - base);
                let surface = Surface::Wall {
                    floor: floor as f32,
                    ground: ground as f32,
                    top: (deck - base) as f32,
                };
                let wall = Wall {
                    bottom: low - SINK,
                    base,
                    bay: style.bay,
                    color: ordinary(tag(id, hash, surface)),
                    plain: tag(id, hash, Surface::Plain),
                };
                let runs = walls(geometry, outline, &wall, |_| top, |_, _| Vec::new());
                let units = match kind {
                    Kind::House | Kind::Shed | Kind::Garage => 0,
                    _ if area < 150.0 => 0,
                    _ => 1 + (hash >> 20) as usize % 3,
                };
                let penthouse = matches!(kind, Kind::Tower | Kind::Office) && height > 20.0;
                // A stair to the roof of some lower buildings.
                let stair = !penthouse
                    && area > 250.0
                    && height > 8.0
                    && matches!(
                        kind,
                        Kind::Apartment | Kind::Mixed | Kind::Shop | Kind::Office
                    )
                    && hash >> 29 < 5;
                roofs::flat(
                    geometry,
                    &Flat { deck, top },
                    outline,
                    &frame,
                    (id, hash),
                    units,
                    [penthouse, stair],
                );
                let front = Front {
                    outline,
                    runs: &runs,
                    kind,
                    hash,
                    base,
                    ground,
                    floor,
                    top: height,
                };
                fronts::build(geometry, &mut fine, &front, None);
            }
        }
    }
    fine
}

/// A pitched roof for houses and other small low buildings: hipped when the
/// footprint is nearly its bounding box, else gabled along its long side.
/// The building's height is the ridge's.
fn pitched(
    kind: Kind,
    frame: &Frame,
    rectangular: f64,
    area: f64,
    base: f64,
    top: f64,
    hash: u32,
) -> Option<Pitched> {
    let small = matches!(kind, Kind::House | Kind::Shed) || kind == Kind::Apartment && area < 700.0;
    if !small || !(1.0..=9.0).contains(&frame.half_width) {
        return None;
    }
    // Between 4 and 6.5 in 12, as American roofs are.
    let slope = 0.33 + 0.21 * f64::from((hash >> 12) & 255) / 255.0;
    // Eaves on a whole number of floors, then the pitch that meets the
    // ridge, within reason.
    let floor = kind.style().floor;
    let storeys = ((top - slope * frame.half_width - base - 0.3) / floor)
        .round()
        .max(1.0);
    let eave = (base + 0.3 + storeys * floor)
        .clamp(top - 0.75 * frame.half_width, top - 0.25 * frame.half_width);
    let eave = eave.max(base + 2.4);
    let slope = (top - eave) / frame.half_width;
    (slope > 0.12).then_some(Pitched {
        frame: *frame,
        eave,
        slope,
        hipped: rectangular > 0.85,
    })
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

/// How a building's walls are drawn.
pub(super) struct Wall {
    /// Height where the walls start, below ground.
    pub(super) bottom: f64,
    /// Height of the ground floor's floor.
    pub(super) base: f64,
    /// Width of one bay of windows.
    pub(super) bay: f64,
    pub(super) color: Color,
    /// For walls too short for a window.
    pub(super) plain: Color,
}

/// One facade: walls in a row that meet at gentle turns, and the bays that
/// fit it.
pub(super) struct Run {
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
pub(super) fn walls(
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

/// Drops corners that stray less than `by` meters from the line between
/// their neighbours, for small buildings whose outlines trace every jog.
fn simplify(outline: &[DVec2], by: f64) -> Vec<DVec2> {
    let mut out = outline.to_vec();
    let mut k = 0;
    while out.len() > 3 && k < out.len() {
        let n = out.len();
        let (a, p, b) = (out[(k + n - 1) % n], out[k], out[(k + 1) % n]);
        let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-12)).clamp(0.0, 1.0);
        if p.distance(a + (b - a) * t) < by {
            out.remove(k);
            k = k.saturating_sub(1);
        } else {
            k += 1;
        }
    }
    out
}

/// The footprint without repeated corners, counter-clockwise seen from
/// above so the walls face out.
pub(super) fn clean(footprint: &[DVec2]) -> Vec<DVec2> {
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
fn signed_area(outline: &[DVec2]) -> f64 {
    (0..outline.len())
        .map(|i| outline[i].perp_dot(outline[(i + 1) % outline.len()]))
        .sum()
}

/// A number from a building's position, the same on every run.
fn hash(p: DVec2) -> u32 {
    let (x, z) = ((p.x * 10.0).round() as i64, (p.y * 10.0).round() as i64);
    // SplitMix64.
    let mut h = (x as u64 ^ (z as u64).rotate_left(32)).wrapping_add(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (h ^ (h >> 31)) as u32
}

/// The building material's texture. The facade shader paints the walls, so
/// this is plain white.
pub fn window_texture() -> Image {
    Image::new_fill(
        Extent3d::default(),
        TextureDimension::D2,
        &[255, 255, 255, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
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

    fn building(outline: &[(f64, f64)], height: f32) -> Building {
        Building {
            footprint: outline.iter().map(|&(x, z)| DVec2::new(x, z)).collect(),
            base_y: 15.0,
            height,
            kind: Default::default(),
            name: None,
        }
    }

    const L: [(f64, f64); 6] = [
        (250.0, 250.0),
        (270.0, 250.0),
        (270.0, 260.0),
        (260.0, 260.0),
        (260.0, 270.0),
        (250.0, 270.0),
    ];
    const HOUSE: [(f64, f64); 4] = [
        (300.0, 300.0),
        (312.0, 300.0),
        (312.0, 308.0),
        (300.0, 308.0),
    ];

    /// The vertex tag's surface: 0 for walls, else minus the tag's green.
    fn surface(g: &Geometry, index: u32) -> i32 {
        let green = g.colors[index as usize][1];
        if green >= 0.0 {
            0
        } else {
            -green as i32
        }
    }

    #[test]
    fn roofs_face_up_and_walls_out_in_either_winding() {
        for (shape, height, roof) in [(&L[..], 12.0, 2), (&HOUSE[..], 6.0, 1)] {
            for outline in [shape.to_vec(), shape.iter().rev().copied().collect()] {
                let b = building(&outline, height);
                let mut g = Geometry::new(DVec3::ZERO);
                build(&mut g, &[b.clone()], &slope(), DVec3::ZERO);
                let mut roofs = 0;
                for t in g.indices.chunks(3) {
                    let [a, b2, c] = [0, 1, 2].map(|k| Vec3::from(g.positions[t[k] as usize]));
                    let normal = (b2 - a).cross(c - a).normalize();
                    match surface(&g, t[0]) {
                        0 => {
                            let out = ((a + b2 + c) / 3.0 + normal * 0.1).xz().as_dvec2();
                            assert!(!roofs::inside(&b.footprint, out), "wall faces in at {a}");
                        }
                        s if s == roof => {
                            assert!(normal.y > 0.0, "roof faces down at {a}");
                            roofs += 1;
                        }
                        _ => {}
                    }
                }
                assert!(roofs > 0, "no roof of surface {roof}");
            }
        }
    }

    #[test]
    fn walls_reach_the_lowest_ground_and_twins_are_drawn_once() {
        let b = building(
            &[
                (100.0, 100.0),
                (140.0, 100.0),
                (140.0, 140.0),
                (100.0, 140.0),
            ],
            12.0,
        );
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
    fn house_walls_reach_the_roof_and_the_ridge_is_the_top() {
        let b = building(&HOUSE, 6.0);
        let mut g = Geometry::new(DVec3::ZERO);
        build(&mut g, &[b], &slope(), DVec3::ZERO);
        let top = g.positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        assert!((top - 21.0).abs() < 1e-4, "ridge at {top}");
        // Every wall's top corner lies on the roof above it.
        let roof: Vec<[Vec3; 3]> = g
            .indices
            .chunks(3)
            .filter(|t| surface(&g, t[0]) == 1)
            .map(|t| [0, 1, 2].map(|k| Vec3::from(g.positions[t[k] as usize])))
            .filter(|[a, b, c]| (*b - *a).cross(*c - *a).y > 0.0)
            .collect();
        let height_at = |p: Vec2| {
            roof.iter().find_map(|&[a, b, c]| {
                let (a2, b2, c2) = (a.xz(), b.xz(), c.xz());
                let d = (b2 - a2).perp_dot(c2 - a2);
                let u = (p - a2).perp_dot(c2 - a2) / d;
                let v = (b2 - a2).perp_dot(p - a2) / d;
                (u >= -1e-4 && v >= -1e-4 && u + v <= 1.0 + 1e-4)
                    .then(|| a.y + u * (b.y - a.y) + v * (c.y - a.y))
            })
        };
        let wall_tops = (0..g.positions.len())
            .filter(|&k| surface(&g, k as u32) == 0 && g.positions[k][1] > 16.0)
            .map(|k| Vec3::from(g.positions[k]));
        for p in wall_tops {
            let h = height_at(p.xz()).expect("a roof over every wall");
            assert!(
                (h - p.y).abs() < 1e-3,
                "wall top {p} misses the roof at {h}"
            );
        }
    }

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
        let guess =
            |area, height, homes| kind(BuildingKind::Unknown, false, area, height, homes, 0);
        assert_eq!(guess(150.0, 6.0, true), Kind::House);
        assert_eq!(guess(150.0, 6.0, false), Kind::Shop);
        assert_eq!(guess(5_000.0, 9.0, false), Kind::Warehouse);
        assert_eq!(guess(2_000.0, 90.0, false), Kind::Tower);
        assert_eq!(guess(12.0, 3.0, true), Kind::Shed);
        // The map's kind comes first, but a big "house" is flats.
        assert_eq!(
            kind(BuildingKind::Retail, false, 150.0, 6.0, true, 0),
            Kind::Shop
        );
        assert_eq!(
            kind(BuildingKind::ParkingGarage, false, 3_000.0, 18.0, false, 0),
            Kind::Garage
        );
        assert_eq!(
            kind(BuildingKind::House, false, 900.0, 9.0, false, 0),
            Kind::Apartment
        );
        assert_eq!(
            kind(BuildingKind::Apartments, false, 900.0, 60.0, false, 0),
            Kind::Tower
        );
        // A small, low civic building on the university's grounds is a shed
        // or a store; elsewhere, or tall, it keeps a hall's windows.
        let civic =
            |campus, area, height| kind(BuildingKind::Civic, campus, area, height, false, 0);
        assert_eq!(civic(true, 120.0, 3.5), Kind::Warehouse);
        assert_eq!(civic(false, 120.0, 3.5), Kind::Apartment);
        assert_eq!(civic(true, 900.0, 3.5), Kind::Apartment);
        assert_eq!(civic(true, 120.0, 9.0), Kind::Apartment);
        assert!(campus::on_grounds(DVec2::new(1940.0, 1600.0)));
        assert!(!campus::on_grounds(DVec2::new(-525.0, 1565.0)));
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
