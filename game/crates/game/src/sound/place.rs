//! What a place sounds like besides its traffic, by where it is and the time
//! of day: counted from the trees, homes and shops the map has around it.

use super::dsp::smoothstep;
use super::outdoors::Air;
use crate::clock::Daytime;
use bevy::math::{DVec2, DVec3};
use pitstop_map::tile::{tile_of, BuildingKind, Tile};
use pitstop_vehicle::collide::Wall;
use std::collections::HashMap;
use std::sync::Arc;

/// How often the map around is looked at again, s.
const AGAIN: f64 = 0.5;
/// How far birds in the trees, people on the street and the music behind a
/// door are heard, m.
const TREES: f64 = 60.0;
const STREET: f64 = 80.0;
const DOOR: f64 = 90.0;
/// Above the valley floor's upper end the wind picks up, up to here, m.
const HILLS: [f32; 2] = [100.0, 240.0];
/// Rolling faster than this, m/s, the car drowns all of it.
const DROWNED: f64 = 14.0;
/// How many people are out through the day, hour by hour.
const OUT: [f32; 24] = [
    0.5, 0.35, 0.15, 0.0, 0.0, 0.0, 0.05, 0.15, 0.3, 0.35, 0.4, 0.55, 0.75, 0.65, 0.5, 0.45, 0.5,
    0.65, 0.85, 1.0, 1.0, 0.95, 0.85, 0.7,
];

/// The surroundings, as last counted.
pub struct Place {
    wait: f64,
    /// How green it is and how many people it draws, 0 to 1.
    green: f32,
    busy: f32,
    /// The nearest door with music behind it, and which tune.
    door: Option<(DVec2, u32)>,
    /// How warm its evenings are at this time of the year, 0 to 1.
    warm: f32,
}

impl Place {
    /// On a day of the year.
    pub fn new(day: f32) -> Self {
        Self {
            wait: 0.0,
            green: 0.0,
            busy: 0.0,
            door: None,
            warm: warm(day),
        }
    }

    /// Counts what is around `at`, every so often.
    pub fn look(&mut self, at: DVec3, tiles: &HashMap<(i32, i32), Arc<Tile>>, dt: f64) {
        self.wait -= dt;
        if self.wait > 0.0 {
            return;
        }
        self.wait = AGAIN;
        let here = DVec2::new(at.x, at.z);
        let near = |d: f64, reach: f64| (1.0 - d / reach).max(0.0).powi(2);
        let (mut leaves, mut homes, mut shops) = (0.0, 0.0, 0.0);
        let mut nearest = DOOR;
        self.door = None;
        let (lo, hi) = (
            tile_of(here.x - STREET, here.y - STREET),
            tile_of(here.x + STREET, here.y + STREET),
        );
        let around = (lo.0..=hi.0).flat_map(|x| (lo.1..=hi.1).map(move |z| (x, z)));
        for tile in around.filter_map(|id| tiles.get(&id)) {
            for tree in &tile.trees {
                let d = DVec2::new(tree.pos.x, tree.pos.z).distance(here);
                leaves += near(d, TREES) * f64::from(tree.crown).powi(2) / 40.0;
            }
            for b in &tile.buildings {
                let ends = b.footprint.iter().zip(b.footprint.iter().cycle().skip(1));
                let front = ends.map(|(&a, &b)| Wall::tall(a, b).nearest(here));
                let front = front.map(|p| (p.distance(here), p));
                let Some((d, front)) = front.min_by(|a, b| a.0.total_cmp(&b.0)) else {
                    continue;
                };
                match b.kind {
                    BuildingKind::House | BuildingKind::Apartments => homes += near(d, STREET),
                    BuildingKind::Retail | BuildingKind::Tower => shops += near(d, STREET),
                    BuildingKind::Office | BuildingKind::Civic => shops += near(d, STREET) / 2.0,
                    _ => {}
                }
                // Three shops in four have music.
                let own = b.footprint[0];
                let tune = (own.x * 7.0) as i64 as u32 ^ (own.y * 13.0) as i64 as u32;
                if b.kind == BuildingKind::Retail && !tune.is_multiple_of(4) && d < nearest {
                    nearest = d;
                    self.door = Some((front, tune));
                }
            }
        }
        // Only some towns' trees are on the map; homes have gardens anywhere.
        self.green = 1.0 - (-(leaves + homes / 2.0) as f32 / 4.0).exp();
        self.busy = 1.0 - (-shops as f32 / 1.5).exp();
    }

    /// What of it is heard at `at`, with right along `right`, rolling at
    /// `speed` m/s.
    pub fn heard(&self, day: &Daytime, (at, right): (DVec3, DVec3), speed: f64) -> Air {
        let quiet = (1.0 - speed / DROWNED).max(0.0).powi(2) as f32;
        let hour = day.hour.rem_euclid(24.0);
        let (h, part) = (hour as usize % 24, hour.fract());
        let out = OUT[h] + (OUT[(h + 1) % 24] - OUT[h]) * part;
        // Music from early evening until one or two at night.
        let since_noon = (hour + 12.0) % 24.0;
        let evening = smoothstep(4.8, 6.5, since_noon) * (1.0 - smoothstep(13.0, 14.0, since_noon));
        // The sea breeze comes up through the afternoon.
        let breeze = 0.35 + 0.65 * (1.0 - (hour - 16.0).abs() / 5.0).max(0.0);
        let light = smoothstep(-5.0, 3.0, day.height);
        let morning = smoothstep(4.5, 6.0, hour) * (1.0 - smoothstep(8.5, 11.0, hour));
        let high = smoothstep(HILLS[0], HILLS[1], at.y as f32);
        let (music, door, tune) = self.door.map_or((0.0, 0.0, 0), |(p, tune)| {
            let to = DVec3::new(p.x - at.x, 0.0, p.y - at.z);
            let gain = (1.0 - to.length() / DOOR).max(0.0).powi(2) as f32;
            let pan = to.normalize_or_zero().dot(right) as f32;
            (gain * evening * self.busy, pan, tune)
        });
        Air {
            birds: quiet * self.green * light * (0.45 + 0.55 * morning) * (1.0 - 0.5 * self.busy),
            crickets: quiet * self.green * smoothstep(2.0, -5.0, day.height) * self.warm,
            voices: quiet * self.busy * out,
            music: quiet * music,
            door,
            tune,
            wind: quiet * (high * (0.5 + 0.5 * breeze) + 0.06 * breeze),
            leaves: quiet * self.green * breeze,
            ..Air::default()
        }
    }
}

/// How warm the evenings are on a day of the year, 0 to 1: from May on, all
/// of summer, and over by the end of October.
fn warm(day: f32) -> f32 {
    let year = std::f32::consts::TAU / 365.2425;
    smoothstep(0.1, 0.6, ((day - 212.0) * year).cos())
}

/// How much of a freeway's traffic is on it at `hour`, as loudness.
pub fn traffic(hour: f32) -> f32 {
    let up = smoothstep(4.0, 7.0, hour);
    0.4 + 0.6 * up * (1.0 - 0.6 * smoothstep(19.0, 24.0, hour))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::Vec3;
    use pitstop_map::tile::{Building, HeightGrid, Tree, TreeKind, TILE_SIZE};

    /// A tile with trees along its street of shops or homes.
    fn street(kind: BuildingKind) -> HashMap<(i32, i32), Arc<Tile>> {
        let along = |k: usize| 200.0 + 10.0 * k as f64;
        let tile = Tile {
            tx: 0,
            tz: 0,
            terrain: HeightGrid {
                n: 2,
                cell: TILE_SIZE as f32,
                heights: vec![0.0; 4],
            },
            buildings: (0..10)
                .map(|k| Building {
                    footprint: [(0.0, 12.0), (9.0, 12.0), (9.0, 30.0), (0.0, 30.0)]
                        .map(|(x, z)| DVec2::new(along(k) + x, 100.0 + z))
                        .to_vec(),
                    base_y: 0.0,
                    height: 8.0,
                    kind,
                    name: None,
                })
                .collect(),
            trees: (0..10)
                .map(|k| Tree {
                    pos: DVec3::new(along(k), 0.0, 92.0),
                    height: 9.0,
                    crown: 6.0,
                    kind: TreeKind::Broadleaf,
                })
                .collect(),
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        };
        HashMap::from([((0, 0), Arc::new(tile))])
    }

    #[test]
    fn a_place_sounds_by_what_stands_there_the_hour_and_the_season() {
        let at = DVec3::new(250.0, 30.0, 100.0);
        let heard = |kind, hour: f32, height: f32, day: f32, speed: f64| {
            let mut place = Place::new(day);
            place.look(at, &street(kind), 1.0);
            let sun = Vec3::Y;
            place.heard(&Daytime { hour, sun, height }, (at, DVec3::X), speed)
        };
        use BuildingKind::{House, Retail};
        // Birds by day, crickets on a summer's night, neither in the dark of
        // winter.
        let (noon, summer) = (
            heard(House, 12.0, 60.0, 180.0, 0.0),
            heard(House, 22.0, -20.0, 220.0, 0.0),
        );
        let winter = heard(House, 22.0, -60.0, 355.0, 0.0);
        assert!(noon.birds > 0.3 && noon.crickets == 0.0, "{noon:?}");
        assert!(summer.birds == 0.0 && summer.crickets > 0.6, "{summer:?}");
        assert!(winter.birds == 0.0 && winter.crickets == 0.0, "{winter:?}");
        assert!(noon.voices == 0.0 && noon.music == 0.0);
        // People by day and more in the evening, and only then music.
        let (day, evening) = (
            heard(Retail, 10.0, 40.0, 0.0, 0.0),
            heard(Retail, 20.0, -30.0, 0.0, 0.0),
        );
        assert!(evening.voices > 2.0 * day.voices && day.voices > 0.1);
        assert!(evening.music > 0.1 && day.music == 0.0, "{evening:?}");
        // On the move the car drowns it.
        assert!(heard(Retail, 20.0, -30.0, 0.0, 15.0).voices == 0.0);
        // The wind blows on the hills.
        let place = Place::new(0.0);
        let (hour, sun, height) = (12.0, Vec3::Y, 60.0);
        let wind = |y: f64| {
            let day = Daytime { hour, sun, height };
            place.heard(&day, (DVec3::Y * y, DVec3::X), 0.0).wind
        };
        assert!(wind(250.0) > 10.0 * wind(30.0));
    }
}
