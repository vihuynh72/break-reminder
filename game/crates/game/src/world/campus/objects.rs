//! What stands on the campus ground many times over: lamps, emergency
//! phones, bollards, benches, bins, bike racks and tables. Each kind is one
//! mesh, made once with the landmark kit and shared, so each draws as one
//! instanced batch; each shows only near the camera, the small ones nearer.
//! Lamps, phones, bollards and seat walls stop the car; the rest are too
//! small to. What stands on Paseo de César Chávez by hand is `paseo.rs`'s.
//! [`seats`] says where a person can sit on them.
//!
//! The paseo lamps are the campus's own: a black fluted post with a bell
//! lantern on an arm over the walk and a gold banner on the other side.
//! Globe lamps stand round the paseo fountain; where OpenStreetMap maps a
//! lamp, the map's light pole stands. The emergency phones are light blue
//! posts with a blue light on top; the benches black iron with wooden
//! slats, or stone where OpenStreetMap says so; the bins square concrete
//! with a brown panel; the racks steel hoops, a bike or two in them; the
//! tables wooden picnic tables with their benches, and metal café tables
//! and chairs in rows over the outdoor seating OpenStreetMap maps, under
//! blue umbrellas on the Student Union's terrace as the photograph
//! "Student Union on el paseo de chavez.jpg" shows them. Where the tables
//! stand in each place is a guess: rows, evenly spaced.
//!
//! Sources: benches, bins, bike racks, picnic tables, bollards and lamps
//! where OpenStreetMap maps them (© OpenStreetMap contributors, ODbL),
//! leaving out those inside buildings; the paseo lamps along the south
//! edge of Paseo de San Carlos's main walk and both edges of Paseo de César
//! Chávez's plaza, and the globe lamps at the fountain, from the
//! photographs "San José State University - DSC03954.JPG", "-
//! DSC03944.JPG", "El paseo de chavez (50017589496).jpg", "Fountain (San
//! José State University) - DSC03933.JPG" and "Las esculturas logo de SJSU
//! - panoramio.jpg" on Wikimedia Commons;
//! the phones from the university's blue light phone map, set at the edge
//! of the nearest walk. Looks are by eye from those photographs and
//! "Sjsu gate way.JPG", "San José State University - DSC03945.JPG", for
//! shape and color only.

use super::osm::{AREAS, LINES, POINTS};
use super::plan::{Cover, Stroke, Thing};
use super::{point, Lot, Want};
use crate::world::landmarks::{
    self,
    kit::{bearing, dir, rect, Dome, Finish, Kit, Shapes},
};
use crate::world::props::{Band, CampusObject};
use crate::world::{corner, sky::Graphics, Geometry, IntoMesh, Palette, Part};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::tile::{inside, tile_of, Tile};

const IRON: Finish = Finish::Paint(0x1D1D1C, 0.45, 0.4);
const GOLD: Finish = Finish::Paint(0xE2A72A, 0.7, 0.0);
const BLUE: Finish = Finish::Paint(0x0A4CB4, 0.6, 0.0);
const PALE: Finish = Finish::Paint(0xF1E6C8, 0.6, 0.0);
/// The lanterns' and globes' glass.
const LIGHT: Finish = Finish::Paint(0xF4EEDC, 0.3, 0.0);
const SKY_BLUE: Finish = Finish::Paint(0x4BA6D6, 0.5, 0.1);
const BEACON: Finish = Finish::Paint(0x2F6FE0, 0.2, 0.3);
const STEEL: Finish = Finish::Paint(0x9A9EA2, 0.4, 0.7);
const WOOD: Finish = Finish::Paint(0x7A5A3C, 0.8, 0.0);
const CONCRETE: Finish = Finish::Stucco(0xCFC7B5);
const PANEL: Finish = Finish::Paint(0x6E4A33, 0.8, 0.0);
const DARK: Finish = Finish::Paint(0x151515, 0.9, 0.0);
const TIRE: Finish = Finish::Paint(0x1A1A1A, 0.9, 0.0);
const RED: Finish = Finish::Paint(0xA33228, 0.6, 0.2);
/// The terrace's umbrellas, blue.
const CANVAS: Finish = Finish::Paint(0x2F7FD0, 0.8, 0.0);
const SILVER: Finish = Finish::Paint(0x8C9196, 0.4, 0.6);
/// A steel bin's punched panels, darker than its frame.
const PERFORATED: Finish = Finish::Paint(0x44474B, 0.6, 0.5);
/// Seat walls' cast concrete, as the planters' walls.
const CAST: Finish = Finish::Paint(0xA9A69F, 0.9, 0.0);

/// How far a café chair stands from its table's middle, m.
const CHAIR: f64 = 0.7;

/// The kinds of thing, each one mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    /// A paseo lamp: its lantern hangs toward its front; its banner gold.
    Lantern,
    /// A paseo lamp with a blue banner.
    BlueLantern,
    Globe,
    Phone,
    Bollard,
    /// Facing its front.
    Bench,
    StoneBench,
    Bin,
    /// Its hoops across its front, bikes in two of them.
    Rack,
    Picnic,
    /// A round café table with four chairs under a blue umbrella.
    Patio,
    /// A directory pylon, its faces to its front and back.
    Pylon,
    /// A round café table with four chairs.
    Cafe,
    /// A square steel bin, grey perforated panels under a dark lid.
    SteelBin,
    /// A concrete seat wall `SEAT_WALL` long, its long side to its front.
    SeatWall,
}

const MODELS: [Model; 15] = [
    Model::Lantern,
    Model::BlueLantern,
    Model::Globe,
    Model::Phone,
    Model::Bollard,
    Model::Bench,
    Model::StoneBench,
    Model::Bin,
    Model::Rack,
    Model::Picnic,
    Model::Patio,
    Model::Pylon,
    Model::Cafe,
    Model::SteelBin,
    Model::SeatWall,
];

/// A seat wall's length, depth and height, m.
const SEAT_WALL: [f64; 3] = [2.2, 0.5, 0.45];

/// The directory pylon on Paseo de San Carlos stands among the lamps on
/// the lawn by the main walk's south edge, about this far east of Boccardo
/// Gate, m, as "San José State University - DSC03954.JPG" shows it: a cream
/// pylon with a maroon face listing the buildings, here those along the
/// mall.
const PYLON_AT: f64 = 48.0;
const DIRECTORY: &[&str] = &[
    "SPARTAN COMPLEX",
    "UCHIDA HALL",
    "TOWER HALL",
    "MACQUARRIE HALL",
    "SWEENEY HALL",
    "STUDENT UNION",
    "EVENT CENTER",
];
const CREAM: Finish = Finish::Paint(0xE6DECB, 0.7, 0.0);
const MAROON: Finish = Finish::Paint(0x6A2230, 0.6, 0.0);
const WHITE: Finish = Finish::Paint(0xF2F2EE, 0.6, 0.0);

/// The places OpenStreetMap maps as outdoor seating, by their names in
/// the plan, and whether their café tables stand under umbrellas: the
/// Student Union's dining terrace by the César Chávez arch (way 762193698),
/// MacQuarrie Hall's café terrace, Sweeney Hall's courtyard and the
/// Boccardo Study Terrace.
const SEATING: &[(&str, bool)] = &[
    ("Union Square Dining Terrace", true),
    ("Maquarrie Outdoor Cafe Terrace", false),
    ("Sweeney Courtyard", false),
    ("Boccardo Study Terrace", false),
];
/// The King Library's plaza on 4th Street, which the plan leaves unnamed:
/// OpenStreetMap's ways 1291976220 and 762193700.
const LIBRARY_PLAZA: &[&[[f64; 2]]] = &[
    &[
        [410.9, -40.3],
        [416.1, -36.7],
        [431.9, -9.4],
        [420.8, -3.0],
        [402.2, -35.2],
        [394.0, -48.4],
        [405.7, -39.3],
    ],
    &[
        [399.1, -66.8],
        [400.3, -64.8],
        [392.2, -53.1],
        [387.7, -60.6],
        [394.7, -74.5],
    ],
];
/// The tables stand in rows this far apart under umbrellas, this far apart
/// without, where nothing says how many there are, and this far in from
/// the edge.
const TABLE_ROWS: (f64, f64, f64) = (4.6, 6.5, 1.8);

fn table_spacing(shade: bool) -> f64 {
    if shade {
        TABLE_ROWS.0
    } else {
        TABLE_ROWS.1
    }
}

/// The outlines the café tables stand in, each with whether they have
/// umbrellas.
fn seating() -> impl Iterator<Item = (Vec<DVec2>, bool)> {
    let named = SEATING.iter().filter_map(|&(name, shade)| {
        let area = AREAS.iter().find(|a| a.name == name)?;
        Some((area.outline.iter().map(|&p| point(p)).collect(), shade))
    });
    let plaza = LIBRARY_PLAZA
        .iter()
        .map(|outline| (outline.iter().map(|&p| DVec2::from(p)).collect(), false));
    named.chain(plaza)
}

impl Model {
    /// The post that stops the car, m across, for those that do.
    fn post(self) -> Option<f64> {
        match self {
            Model::Lantern | Model::BlueLantern | Model::Globe => Some(0.13),
            Model::Phone => Some(0.13),
            Model::Bollard => Some(0.11),
            Model::Pylon => Some(0.3),
            _ => None,
        }
    }

    /// How far from the camera it shows, as the street's props of its size.
    fn band(self) -> Band {
        match self {
            Model::Lantern | Model::BlueLantern | Model::Globe => Band::Pole,
            // Tall and bright enough to be missed from across a lawn.
            Model::Phone | Model::Pylon | Model::Patio | Model::SeatWall => Band::Large,
            _ => Band::Small,
        }
    }
}

/// A row of paseo lamps: the line it follows, how far right of it the
/// lamps stand (left when less than 0), m, and their spacing, m. Their
/// lanterns hang toward the line's left side when `left`, else its right;
/// `lamp` is the lamp with the mall's banner.
struct Row {
    path: &'static [[f64; 2]],
    out: f64,
    spacing: f64,
    left: bool,
    lamp: Model,
}

/// Paseo de San Carlos's main walk, west to east in two pieces, lamps on
/// the lawn by its south edge, clear of the gates and the fountain, with
/// gold banners as in the 2010 and 2012 photographs; and the two edges of
/// Paseo de César Chávez's plaza, north to south, lamps by the palms just
/// inside it, lanterns over the plaza, with the blue banners of the 2020
/// photographs.
const ROWS: &[Row] = &[
    Row {
        path: &[
            [562.0, 191.7],
            [585.2, 178.2],
            [618.9, 158.1],
            [630.8, 150.6],
            [710.9, 103.1],
            [731.4, 91.6],
            [769.3, 68.1],
            [802.7, 48.2],
        ],
        out: 3.6,
        spacing: 12.0,
        left: true,
        lamp: Model::Lantern,
    },
    Row {
        path: &[
            [831.0, 43.6],
            [995.1, -54.1],
            [997.7, -61.0],
            [1009.7, -68.8],
            [1070.0, -104.0],
        ],
        out: 3.6,
        spacing: 12.0,
        left: true,
        lamp: Model::Lantern,
    },
    Row {
        path: &[
            [716.8, -99.0],
            [760.9, -23.8],
            [765.7, -26.6],
            [798.0, 28.6],
        ],
        out: -1.5,
        spacing: 14.0,
        left: true,
        lamp: Model::BlueLantern,
    },
    Row {
        path: &[
            [727.1, -127.1],
            [753.6, -82.6],
            [791.9, -17.4],
            [794.2, -18.7],
            [821.0, 26.4],
        ],
        out: 1.5,
        spacing: 14.0,
        left: false,
        lamp: Model::BlueLantern,
    },
];

/// The paseo fountain, where four globe lamps stand round it.
const FOUNTAIN: [f64; 2] = [816.2, 46.4];

/// The blue light phones off the university's map, in world meters; each
/// is moved to the edge of the nearest walk.
const PHONES: &[[f64; 2]] = &[
    [393.7, -49.0],
    [458.6, -132.6],
    [606.2, -130.2],
    [515.5, -21.4],
    [696.9, -110.6],
    [629.5, 34.5],
    [660.3, -252.1],
    [805.0, -198.5],
    [878.0, -238.0],
    [883.5, -210.9],
    [981.4, -264.3],
    [822.1, -132.0],
    [943.6, -112.8],
    [536.1, 189.6],
    [706.1, 100.3],
    [672.9, 136.6],
    [800.7, 67.8],
    [913.0, 4.3],
    [1012.4, -42.5],
    [1077.0, -73.4],
    [715.7, 203.3],
    [1056.5, 5.6],
    [957.9, 82.7],
    [884.9, 184.0],
    [1143.7, 45.5],
    [718.8, 307.2],
    [987.1, 156.3],
];

/// The benches OpenStreetMap says are stone without a back, by Tower Hall.
const STONE_BENCHES: &[[f32; 2]] = &[[617.8, -10.3], [612.8, -7.5]];

/// shortcut: the plan keeps the tables OpenStreetMap maps on the ground
/// floor of Engineering's room 135, untagged as indoors; this box, [west,
/// north] to [east, south], leaves them out until `osm.py` skips points
/// inside rooms.
const INDOORS: [[f32; 2]; 2] = [[678.0, -276.0], [702.0, -254.0]];

/// Calls `f` with every thing: its kind, where it stands and the bearing
/// its front faces, in degrees.
fn each(buildings: &[Vec<DVec2>], mut f: impl FnMut(Model, DVec2, f64)) {
    for row in ROWS {
        for (at, along) in stations_along(row.path, row.spacing) {
            let p = DVec2::from(at) + dir(along + 90.0) * row.out;
            let facing = along + if row.left { -90.0 } else { 90.0 };
            f(row.lamp, p, facing);
        }
    }
    // The first station of a spacing twice as long stands that far along.
    if let Some(&(at, along)) = stations_along(ROWS[0].path, 2.0 * PYLON_AT).first() {
        f(
            Model::Pylon,
            DVec2::from(at) + dir(along + 90.0) * 3.2,
            along - 90.0,
        );
    }
    for k in 0..4 {
        let bearing = 58.6 + 45.0 + 90.0 * f64::from(k);
        f(
            Model::Globe,
            DVec2::from(FOUNTAIN) + dir(bearing) * 7.0,
            0.0,
        );
    }
    for &p in PHONES {
        let (at, facing) = beside(DVec2::from(p), 0.7);
        f(Model::Phone, at, facing);
    }
    for p in POINTS {
        let at = point(p.at);
        let [a, b] = INDOORS;
        let indoors = p.thing == Thing::Table
            && (a[0]..b[0]).contains(&p.at[0])
            && (a[1]..b[1]).contains(&p.at[1]);
        if indoors
            || buildings
                .iter()
                .any(|b| inside(std::slice::from_ref(b), at))
        {
            continue;
        }
        let model = match p.thing {
            Thing::Bollard => Model::Bollard,
            Thing::Bench if STONE_BENCHES.contains(&p.at) => Model::StoneBench,
            Thing::Bench => Model::Bench,
            Thing::Bin => Model::Bin,
            Thing::BikeRack => Model::Rack,
            Thing::Table => Model::Picnic,
            _ => continue,
        };
        let (_, facing) = beside(at, 0.0);
        // Seats and racks face the walk; posts any way.
        f(model, at, facing + 180.0);
    }
    for (outline, shade) in seating() {
        let model = if shade { Model::Patio } else { Model::Cafe };
        let along = bearing(outline[0].into(), outline[1].into());
        for p in fill(&outline, table_spacing(shade), TABLE_ROWS.2) {
            f(model, p, along);
        }
    }
    for &(model, at, facing) in super::paseo::PLACED {
        f(model, DVec2::from(at), facing);
    }
}

/// Points `spacing` m apart in rows along `outline`'s first side, inside
/// it and at least `inset` m from its edges.
fn fill(outline: &[DVec2], spacing: f64, inset: f64) -> Vec<DVec2> {
    let along = (outline[1] - outline[0]).normalize();
    let across = along.perp();
    let (lo, hi) = outline
        .iter()
        .fold((DVec2::MAX, DVec2::MIN), |(lo, hi), &p| {
            let q = DVec2::new(p.dot(along), p.dot(across));
            (lo.min(q), hi.max(q))
        });
    let clear = |p: DVec2| {
        (0..outline.len()).all(|k| {
            let (a, b) = (outline[k], outline[(k + 1) % outline.len()]);
            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
            p.distance(a + (b - a) * t) >= inset
        })
    };
    let mut out = Vec::new();
    let mut v = lo.y + inset;
    while v <= hi.y {
        let mut u = lo.x + inset;
        while u <= hi.x {
            let p = along * u + across * v;
            if inside(&[outline.to_vec()], p) && clear(p) {
                out.push(p);
            }
            u += spacing;
        }
        v += spacing;
    }
    out
}

/// Where a person can sit on what is drawn here: the middle of each seat in
/// world meters `[x, z]` (x east, z south of latitude 37.3350, longitude
/// -121.8900, as the plan's points are), on a seat 0.45 m over the ground,
/// and the yaw a person sitting there faces, in radians: 0 faces north and
/// more turns left, counter-clockwise seen from above, as the car's yaw.
pub fn seats() -> Vec<([f32; 2], f32)> {
    let mut out = Vec::new();
    each(&[], |model, at, facing| {
        // Seats in the model's frame, front to the north: [east, south] m,
        // and how far the sitter turns from the front, degrees.
        let local: &[([f64; 2], f64)] = match model {
            Model::Bench | Model::StoneBench => {
                &[([-0.55, 0.0], 0.0), ([0.0, 0.0], 0.0), ([0.55, 0.0], 0.0)]
            }
            Model::Picnic => &[
                ([-0.45, -0.62], 180.0),
                ([0.45, -0.62], 180.0),
                ([-0.45, 0.62], 0.0),
                ([0.45, 0.62], 0.0),
            ],
            Model::Patio | Model::Cafe => &[
                ([0.0, -CHAIR], 180.0),
                ([CHAIR, 0.0], 270.0),
                ([0.0, CHAIR], 0.0),
                ([-CHAIR, 0.0], 90.0),
            ],
            _ => &[],
        };
        for &([x, z], turn) in local {
            let p = at + dir(facing + 90.0) * x - dir(facing) * z;
            let yaw = -(facing + turn).to_radians();
            out.push(([p.x as f32, p.y as f32], yaw as f32));
        }
    });
    out.extend(super::monuments::seats());
    out
}

/// Points `spacing` m apart along `path`, from half a space in, each with
/// the bearing the path runs there.
fn stations_along(path: &[[f64; 2]], spacing: f64) -> Vec<([f64; 2], f64)> {
    let mut out = Vec::new();
    let mut next = spacing / 2.0;
    let mut gone = 0.0;
    for w in path.windows(2) {
        let (a, b) = (DVec2::from(w[0]), DVec2::from(w[1]));
        let length = a.distance(b);
        while next <= gone + length {
            let p = a + (b - a) * ((next - gone) / length);
            out.push(([p.x, p.y], bearing(w[0], w[1])));
            next += spacing;
        }
        gone += length;
    }
    out
}

/// The walk nearest `p`: how far its middle is, the nearest point of its
/// middle, which way it runs there and how wide it is.
fn nearest(p: DVec2) -> Option<(f64, DVec2, DVec2, f64)> {
    let mut best: Option<(f64, DVec2, DVec2, f64)> = None;
    for line in LINES.iter().filter(|l| l.stroke == Stroke::Path) {
        for w in line.path.windows(2) {
            let (a, b) = (point(w[0]), point(w[1]));
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let q = a + ab * t;
            let d = p.distance(q);
            if best.is_none_or(|(e, ..)| d < e) {
                best = Some((d, q, ab, f64::from(line.width)));
            }
        }
    }
    best
}

/// The nearest point on a walk's edge to `p` (`gap` m outside it, on `p`'s
/// side) and the bearing from there away from the walk, if a walk lies
/// within 12 m; else `p` facing north. With no gap, `p` stays put.
fn beside(p: DVec2, gap: f64) -> (DVec2, f64) {
    match nearest(p) {
        Some((d, q, ab, width)) if d < 12.0 => {
            let mut away = ab.perp().normalize_or(DVec2::Y);
            if away.dot(p - q) < 0.0 {
                away = -away;
            }
            let at = if gap > 0.0 {
                q + away * (width / 2.0 + gap)
            } else {
                p
            };
            (at, bearing([0.0, 0.0], [away.x, away.y]))
        }
        _ => (p, 0.0),
    }
}

/// The outlines of the campus's car parks, whose stalls the ground paints
/// from the start of each one's longest side.
pub fn lots() -> Vec<Vec<DVec2>> {
    let areas = super::PRECINCTS
        .iter()
        .flat_map(|p| p.areas.iter().chain(p.seen.iter().copied().flatten()));
    areas
        .filter(|a| a.cover == Cover::Lot)
        .map(|a| a.outline.iter().map(|&p| point(p)).collect())
        .collect()
}

/// The campus's buildings' outlines in `tile`.
fn outlines(tile: &Tile) -> Vec<Vec<DVec2>> {
    tile.buildings.iter().map(|b| b.footprint.clone()).collect()
}

/// Declares the posts of the things here that stop the car.
pub fn build(lot: &mut Lot) {
    let buildings = outlines(lot.tile);
    if lot.want != Want::Solids {
        return;
    }
    let (mut posts, mut walls) = (Vec::new(), Vec::new());
    each(&buildings, |model, at, facing| {
        let at32 = [at.x as f32, at.y as f32];
        if let Some(r) = model.post() {
            posts.push((at32, r));
        } else if model == Model::SeatWall {
            walls.push((at32, facing));
        }
    });
    for (at, r) in posts {
        if lot.owns(at) {
            let mut kit = lot.kit(at);
            kit.posts(&[[0.0, 0.0]], r);
            lot.keep(kit);
        }
    }
    for (at, facing) in walls {
        if lot.owns(at) {
            let mut kit = lot.kit(at);
            let [length, depth, _] = SEAT_WALL;
            kit.solid(&rect([0.0, 0.0], [length, depth], facing + 90.0));
            lot.keep(kit);
        }
    }
}

/// One thing in a tile: its foot relative to the tile's north-west corner,
/// and the bearing its front faces.
pub struct Placed {
    model: Model,
    at: Vec3,
    facing: f64,
}

/// The things standing in `tile`.
pub fn placed(tile: &Tile) -> Vec<Placed> {
    let c = corner((tile.tx, tile.tz));
    let mut out = Vec::new();
    each(&outlines(tile), |model, at, facing| {
        if tile_of(at.x, at.y) == (tile.tx, tile.tz) {
            let y = tile.terrain.sample(at.x - c.x, at.y - c.z);
            let at = DVec3::new(at.x - c.x, y, at.y - c.z).as_vec3();
            out.push(Placed { model, at, facing });
        }
    });
    out
}

/// Spawns `placed` under the tile's `root` once its meshes exist.
pub fn spawn(placed: Vec<Placed>, commands: &mut Commands, root: Entity, palette: &Palette) {
    if placed.is_empty() {
        return;
    }
    let material = palette.material(Part::Detail);
    commands.queue(move |world: &mut World| {
        let meshes = Meshes::get(world);
        let q = world.resource::<Graphics>().0;
        let parts: Vec<_> = placed
            .into_iter()
            .map(|p| {
                let k = MODELS.iter().position(|&m| m == p.model).unwrap_or(0);
                let band = p.model.band();
                (
                    Mesh3d(meshes.0[k].clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(p.at)
                        .with_rotation(Quat::from_rotation_y(-(p.facing.to_radians() as f32))),
                    (band, band.range(q), CampusObject),
                    ChildOf(root),
                )
            })
            .collect();
        world.spawn_batch(parts);
    });
}

/// For `firsts`: an object on each stand, drawn as they all are, every
/// model's mesh being made the same way.
pub fn sample(world: &mut World, stands: [Entity; 2]) -> bool {
    let material = world.resource::<Palette>().material(Part::Detail);
    let mesh = Meshes::get(world).0[0].clone();
    let band = MODELS[0].band();
    let range = band.range(world.resource::<Graphics>().0);
    for stand in stands {
        let object = (Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()));
        world.spawn((object, range.clone(), ChildOf(stand)));
    }
    true
}

/// One mesh per model, in the order of [`MODELS`].
#[derive(Resource, Clone)]
struct Meshes(Vec<Handle<Mesh>>);

impl Meshes {
    fn get(world: &mut World) -> Meshes {
        if let Some(meshes) = world.get_resource::<Meshes>() {
            return meshes.clone();
        }
        let mut assets = world.resource_mut::<Assets<Mesh>>();
        let meshes = Meshes(
            MODELS
                .iter()
                .map(|&m| assets.add(model(m).into_mesh().expect("every model has triangles")))
                .collect(),
        );
        world.insert_resource(meshes.clone());
        meshes
    }
}

/// A model's triangles, its foot at the origin, its front toward north.
fn model(m: Model) -> Geometry {
    let mut kit = Kit::new(DVec3::ZERO, DVec3::ZERO, None);
    match m {
        Model::Lantern => lantern(&mut kit, [GOLD, BLUE, PALE]),
        Model::BlueLantern => lantern(&mut kit, [BLUE, PALE, GOLD]),
        Model::Globe => globe(&mut kit),
        Model::Phone => phone(&mut kit),
        Model::Bollard => kit.body.cylinder([0.0, 0.0], 0.11, 0.0, 0.95, IRON, IRON),
        Model::Bench => bench(&mut kit),
        Model::StoneBench => {
            for x in [-0.65, 0.65] {
                kit.body.extrude(
                    &rect([x, 0.0], [0.3, 0.42], 90.0),
                    0.0,
                    0.38,
                    CONCRETE,
                    CONCRETE,
                );
            }
            kit.body.extrude(
                &rect([0.0, 0.0], [1.9, 0.5], 90.0),
                0.38,
                0.46,
                CONCRETE,
                CONCRETE,
            );
        }
        Model::Bin => bin(&mut kit),
        Model::Rack => rack(&mut kit),
        Model::Picnic => picnic(&mut kit),
        Model::Patio => cafe(&mut kit, true),
        Model::Cafe => cafe(&mut kit, false),
        Model::Pylon => pylon(&mut kit),
        Model::SteelBin => steel_bin(&mut kit),
        Model::SeatWall => {
            let [length, depth, height] = SEAT_WALL;
            let block = rect([0.0, 0.0], [length, depth], 90.0);
            kit.body.extrude(&block, 0.0, height, CAST, CAST);
        }
    }
    let mut g = Geometry::new(DVec3::ZERO);
    for shapes in [kit.body, kit.fine, kit.signature] {
        landmarks::merge(&mut g, shapes.geometry);
    }
    g
}

/// A black fluted post with a bell lantern on an arm to the north and a
/// banner on brackets to the south: `cloth` with discs of `ink` and
/// `light` on it.
fn lantern(kit: &mut Kit, [cloth_ink, ink, light]: [Finish; 3]) {
    let s = &mut kit.body;
    s.frustum([0.0, 0.0], [0.17, 0.12], [0.0, 0.25], 12, [IRON, IRON]);
    s.frustum([0.0, 0.0], [0.12, 0.085], [0.25, 1.1], 12, [IRON, IRON]);
    s.frustum([0.0, 0.0], [0.07, 0.055], [1.1, 4.7], 8, [IRON, IRON]);
    s.cone([0.0, 0.0], 0.06, 4.7, 0.25, 8, IRON);
    let f = &mut kit.fine;
    f.bar([0.0, 4.2, 0.0], [0.0, 4.2, -0.85], 0.045, IRON);
    f.bar([0.0, 3.85, 0.0], [0.0, 4.18, -0.55], 0.035, IRON);
    f.cylinder([0.0, -0.85], 0.025, 4.05, 4.2, IRON, IRON);
    f.frustum([0.0, -0.85], [0.3, 0.08], [3.75, 4.05], 10, [IRON, IRON]);
    f.cylinder([0.0, -0.85], 0.14, 3.66, 3.76, LIGHT, LIGHT);
    for y in [3.05, 4.35] {
        f.bar([0.0, y, 0.0], [0.0, y, 0.68], 0.03, IRON);
    }
    // The banner hangs across the walk, seen from along it.
    let middle = [0.0, 0.0, 0.38];
    let cloth = [[-0.28, 3.1], [0.28, 3.1], [0.28, 4.3], [-0.28, 4.3]];
    f.upright(&cloth, middle, 90.0, 0.02, cloth_ink);
    for (u, v, r, disc) in [
        (0.12, 4.08, 0.1, ink),
        (0.0, 3.7, 0.15, light),
        (-0.13, 3.3, 0.09, ink),
    ] {
        f.disc([0.0, v, 0.38 - u], 90.0, r, 0.03, disc);
    }
}

/// A black post with a white globe under a dark cap.
fn globe(kit: &mut Kit) {
    let s = &mut kit.body;
    s.frustum([0.0, 0.0], [0.15, 0.1], [0.0, 0.5], 10, [IRON, IRON]);
    s.frustum([0.0, 0.0], [0.065, 0.055], [0.5, 3.4], 8, [IRON, IRON]);
    s.frustum([0.0, 0.0], [0.07, 0.13], [3.4, 3.55], 8, [IRON, IRON]);
    let (r, foot) = (0.24, 0.12);
    let ball = Dome {
        center: [0.0, 0.0],
        radius: foot,
        base: 3.55,
        rise: r + (r * r - foot * foot).sqrt(),
    };
    kit.fine.dome(&ball, LIGHT);
    kit.fine
        .cone([0.0, 0.0], 0.16, 3.55 + ball.rise - 0.06, 0.1, 8, IRON);
}

/// A light blue post with a blue light on top and the phone's box on its
/// front.
fn phone(kit: &mut Kit) {
    let s = &mut kit.body;
    s.cylinder([0.0, 0.0], 0.13, 0.0, 2.75, SKY_BLUE, SKY_BLUE);
    s.cylinder([0.0, 0.0], 0.1, 2.75, 2.97, BEACON, BEACON);
    s.cylinder([0.0, 0.0], 0.14, 2.97, 3.03, SKY_BLUE, SKY_BLUE);
    let f = &mut kit.fine;
    f.extrude(
        &rect([0.0, -0.16], [0.26, 0.1], 90.0),
        1.1,
        1.5,
        STEEL,
        STEEL,
    );
    f.extrude(
        &rect([0.0, -0.215], [0.06, 0.02], 90.0),
        1.36,
        1.42,
        RED,
        RED,
    );
}

/// An iron-framed bench with a wooden seat and back, facing north.
fn bench(kit: &mut Kit) {
    let f = &mut kit.body;
    for x in [-0.82, 0.82] {
        f.bar([x, 0.0, -0.22], [x, 0.44, -0.22], 0.05, IRON);
        f.bar([x, 0.0, 0.2], [x, 0.86, 0.3], 0.05, IRON);
        f.bar([x, 0.42, -0.24], [x, 0.42, 0.24], 0.05, IRON);
        f.bar([x, 0.64, -0.25], [x, 0.64, 0.24], 0.05, IRON);
    }
    for z in [-0.2, -0.08, 0.04, 0.16] {
        f.extrude(&rect([0.0, z], [1.8, 0.09], 90.0), 0.42, 0.46, WOOD, WOOD);
    }
    for (y, z) in [(0.58, 0.25), (0.7, 0.275), (0.82, 0.3)] {
        f.bar([-0.88, y, z], [0.88, y, z], 0.08, WOOD);
    }
}

/// A square concrete bin with a brown panel in each face.
fn bin(kit: &mut Kit) {
    let block = rect([0.0, 0.0], [0.62, 0.62], 0.0);
    kit.body.extrude(&block, 0.0, 0.88, CONCRETE, CONCRETE);
    kit.body.extrude(
        &rect([0.0, 0.0], [0.42, 0.42], 0.0),
        0.88,
        0.885,
        DARK,
        DARK,
    );
    for facing in [0.0, 90.0, 180.0, 270.0] {
        let at = dir(facing) * 0.31;
        let panel = [[-0.16, 0.2], [0.16, 0.2], [0.16, 0.72], [-0.16, 0.72]];
        kit.fine
            .upright(&panel, [at.x, 0.0, at.y], facing, 0.03, PANEL);
    }
}

/// A square steel bin: grey perforated panels in a silver frame, under a
/// dark round lid.
fn steel_bin(kit: &mut Kit) {
    let block = rect([0.0, 0.0], [0.5, 0.5], 0.0);
    kit.body.extrude(&block, 0.0, 0.92, SILVER, SILVER);
    kit.body.cylinder([0.0, 0.0], 0.21, 0.92, 0.99, DARK, DARK);
    for facing in [0.0, 90.0, 180.0, 270.0] {
        let at = dir(facing) * 0.25;
        let panel = [[-0.17, 0.12], [0.17, 0.12], [0.17, 0.8], [-0.17, 0.8]];
        kit.fine
            .upright(&panel, [at.x, 0.0, at.y], facing, 0.02, PERFORATED);
    }
}

/// Five steel hoops in a row across the front, a bike in two of them.
fn rack(kit: &mut Kit) {
    let f = &mut kit.body;
    for k in 0..5 {
        let x = -1.8 + 0.9 * f64::from(k);
        f.bar([x, 0.0, -0.35], [x, 0.7, -0.35], 0.05, STEEL);
        f.bar([x, 0.0, 0.35], [x, 0.7, 0.35], 0.05, STEEL);
        f.bar([x, 0.7, -0.35], [x, 0.86, -0.2], 0.05, STEEL);
        f.bar([x, 0.7, 0.35], [x, 0.86, 0.2], 0.05, STEEL);
        f.bar([x, 0.86, -0.2], [x, 0.86, 0.2], 0.05, STEEL);
    }
    for (x, paint) in [(-1.35, BLUE), (0.45, RED)] {
        bike(&mut kit.fine, x, paint);
    }
}

/// A bike standing north to south across the rack, `x` m east.
fn bike(s: &mut Shapes, x: f64, paint: Finish) {
    let r = 0.34;
    for z in [-0.52, 0.52] {
        let rim: Vec<[f64; 3]> = (0..=8)
            .map(|k| {
                let a = std::f64::consts::TAU * f64::from(k) / 8.0;
                [x, r + r * a.cos(), z + r * a.sin()]
            })
            .collect();
        for w in rim.windows(2) {
            s.bar(w[0], w[1], 0.04, TIRE);
        }
    }
    let (back, front, crank) = ([x, r, 0.52], [x, r, -0.52], [x, 0.3, 0.05]);
    let (seat, head) = ([x, 0.9, 0.18], [x, 0.92, -0.38]);
    for (a, b) in [
        (back, crank),
        (back, seat),
        (crank, seat),
        (crank, head),
        (seat, head),
        (head, front),
    ] {
        s.bar(a, b, 0.035, paint);
    }
    s.bar([x - 0.25, 1.0, -0.42], [x + 0.25, 1.0, -0.42], 0.03, DARK);
    s.bar([x, 0.97, 0.12], [x, 0.97, 0.26], 0.07, DARK);
}

/// A cream directory pylon on a concrete foot, a maroon face front and
/// back with the university's name over the buildings' in white.
fn pylon(kit: &mut Kit) {
    let s = &mut kit.body;
    s.extrude(
        &rect([0.0, 0.0], [0.78, 0.42], 90.0),
        0.0,
        0.3,
        CONCRETE,
        CONCRETE,
    );
    s.extrude(
        &rect([0.0, 0.0], [0.62, 0.28], 90.0),
        0.3,
        2.55,
        CREAM,
        CREAM,
    );
    s.extrude(
        &rect([0.0, 0.0], [0.7, 0.36], 90.0),
        2.55,
        2.68,
        CREAM,
        CREAM,
    );
    let face = [[-0.25, 0.45], [0.25, 0.45], [0.25, 2.4], [-0.25, 2.4]];
    kit.fine.upright(&face, [0.0, 0.0, 0.0], 0.0, 0.3, MAROON);
    for facing in [0.0, 180.0] {
        let out = dir(facing) * 0.152;
        let mut line = |v: f64, text: &str, height: f64| {
            kit.fine
                .letters([out.x, v, out.y], facing, text, height, WHITE);
        };
        line(2.2, "SAN JOSE STATE", 0.045);
        for (k, name) in DIRECTORY.iter().enumerate() {
            line(1.95 - 0.12 * k as f64, name, 0.038);
        }
    }
}

/// A round metal café table with a chair on each side, and a blue
/// umbrella through its middle if `shade`.
fn cafe(kit: &mut Kit, shade: bool) {
    let s = &mut kit.body;
    s.cylinder([0.0, 0.0], 0.25, 0.0, 0.03, SILVER, SILVER);
    s.cylinder([0.0, 0.0], 0.04, 0.03, 0.72, SILVER, SILVER);
    s.cylinder([0.0, 0.0], 0.45, 0.72, 0.75, SILVER, SILVER);
    if shade {
        s.cylinder([0.0, 0.0], 0.025, 0.75, 2.4, SILVER, SILVER);
        s.frustum([0.0, 0.0], [1.1, 0.05], [2.0, 2.45], 8, [CANVAS, CANVAS]);
    }
    for k in 0..4 {
        let toward = f64::from(k) * 90.0;
        let (c, back) = (dir(toward) * CHAIR, dir(toward) * (CHAIR + 0.2));
        let seat = rect([c.x, c.y], [0.42, 0.42], toward);
        kit.fine.extrude(&seat, 0.43, 0.46, SILVER, SILVER);
        for (u, w) in [(-0.18, -0.18), (-0.18, 0.18), (0.18, -0.18), (0.18, 0.18)] {
            let leg = c + dir(toward) * u + dir(toward + 90.0) * w;
            kit.fine
                .bar([leg.x, 0.0, leg.y], [leg.x, 0.44, leg.y], 0.03, SILVER);
        }
        let side = dir(toward + 90.0) * 0.2;
        kit.fine.bar(
            [back.x - side.x, 0.85, back.y - side.y],
            [back.x + side.x, 0.85, back.y + side.y],
            0.08,
            SILVER,
        );
        for w in [-1.0, 1.0] {
            let post = back + side * w;
            kit.fine
                .bar([post.x, 0.45, post.y], [post.x, 0.88, post.y], 0.03, SILVER);
        }
    }
}

/// A wooden picnic table with its benches either side, along east and west.
fn picnic(kit: &mut Kit) {
    let f = &mut kit.body;
    f.extrude(&rect([0.0, 0.0], [1.8, 0.76], 90.0), 0.72, 0.77, WOOD, WOOD);
    for z in [-0.62, 0.62] {
        f.extrude(&rect([0.0, z], [1.8, 0.26], 90.0), 0.42, 0.46, WOOD, WOOD);
    }
    for x in [-0.7, 0.7] {
        f.bar([x, 0.0, -0.7], [x, 0.74, -0.1], 0.07, WOOD);
        f.bar([x, 0.0, 0.7], [x, 0.74, 0.1], 0.07, WOOD);
        f.bar([x, 0.42, -0.75], [x, 0.42, 0.75], 0.06, WOOD);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_has_triangles_and_stands_on_its_foot() {
        for m in MODELS {
            let g = model(m);
            assert!(!g.indices.is_empty(), "{m:?}");
            let top = g.positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
            assert!((0.4..6.0).contains(&top), "{m:?} {top}");
        }
    }

    #[test]
    fn phones_stand_beside_a_walk_not_on_it() {
        for &p in PHONES {
            let (at, _) = beside(DVec2::from(p), 0.7);
            assert!(at.distance(DVec2::from(p)) < 15.0, "{p:?}");
            let (d, _, _, width) = nearest(at).expect("a walk");
            assert!(d > width / 2.0 + 0.3, "{p:?} {d} {width}");
        }
    }

    #[test]
    fn seats_face_out_of_their_bench() {
        let seats = seats();
        assert!(seats.len() >= 3 * 8 + 4 * 11, "{}", seats.len());
        // Benches face the walk, so a step forward from their seats comes
        // nearer its middle; tables face it side on, half their seats so.
        let near = |p: DVec2| nearest(p).map(|n| n.0).unwrap_or(f64::MAX);
        let mut closer = 0;
        for &(p, yaw) in &seats {
            let p = DVec2::new(f64::from(p[0]), f64::from(p[1]));
            let ahead = p + dir(-f64::from(yaw).to_degrees()) * 0.5;
            closer += usize::from(near(ahead) < near(p));
        }
        assert!(closer * 2 > seats.len(), "{closer} of {}", seats.len());
    }

    #[test]
    fn every_seating_place_holds_rows_of_tables_clear_of_its_edges() {
        let places: Vec<_> = seating().collect();
        assert_eq!(places.len(), SEATING.len() + LIBRARY_PLAZA.len());
        for (outline, shade) in places {
            let tables = fill(&outline, table_spacing(shade), TABLE_ROWS.2);
            assert!((1..80).contains(&tables.len()), "{}", tables.len());
            for w in tables.windows(2) {
                assert!(w[0].distance(w[1]) >= 3.5);
            }
        }
    }

    #[test]
    fn paseo_lamps_stand_in_rows() {
        let mut lamps = Vec::new();
        each(&[], |m, at, _| {
            if matches!(m, Model::Lantern | Model::BlueLantern) {
                lamps.push(at);
            }
        });
        assert!(lamps.len() > 40, "{}", lamps.len());
        for w in lamps.windows(2) {
            let d = w[0].distance(w[1]);
            assert!(d > 8.0, "{d}");
        }
    }
}
