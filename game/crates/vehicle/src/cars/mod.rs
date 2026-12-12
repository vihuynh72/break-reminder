//! Every car the player can drive: the catalogue in `assets/cars/cars.json`,
//! which the menu-bar app reads too, and each car's spec. A new car is an
//! entry there, a module here and an arm in [`spec`] (see
//! `assets/cars/README.md`).

pub mod coupe90;
pub mod fixture;
pub mod gt99;
pub mod roadster90;
pub mod wedge91;

use crate::spec::CarSpec;
use serde::Deserialize;
use std::sync::OnceLock;

/// One car in the catalogue.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Entry {
    pub id: String,
    /// The name the player sees.
    pub name: String,
    /// The engine's sound.
    pub voice: String,
    /// The body colors the player can choose, the first the default.
    pub paints: Vec<Paint>,
    /// A test car the player never sees.
    #[serde(default)]
    pub fixture: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Paint {
    pub name: String,
    /// sRGB, `#rrggbb`.
    pub color: String,
}

impl Entry {
    pub fn spec(&self) -> CarSpec {
        spec(&self.id).unwrap_or_else(|| panic!("no spec for the car {}", self.id))
    }
}

/// The catalogue, in the order the player sees it.
pub fn catalogue() -> &'static [Entry] {
    static CARS: OnceLock<Vec<Entry>> = OnceLock::new();
    CARS.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../../assets/cars/cars.json"))
            .expect("assets/cars/cars.json lists the cars")
    })
}

pub fn entry(id: &str) -> Option<&'static Entry> {
    catalogue().iter().find(|e| e.id == id)
}

/// The car a player starts with.
pub fn first() -> &'static Entry {
    catalogue()
        .iter()
        .find(|e| !e.fixture)
        .expect("a car the player can drive")
}

fn spec(id: &str) -> Option<CarSpec> {
    Some(match id {
        "coupe90" => coupe90::spec(),
        "fixture" => fixture::spec(),
        "gt99" => gt99::spec(),
        "roadster90" => roadster90::spec(),
        "wedge91" => wedge91::spec(),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{DT, GROUND};
    use crate::{Assists, Car, Controls};
    use glam::DVec3;

    #[test]
    fn every_car_pulls_away_and_stops() {
        let mph = 0.44704;
        for entry in catalogue() {
            let mut car = Car::new(entry.spec(), DVec3::ZERO, 0.0);
            let mut drive = |c: Controls, seconds: f64| {
                for _ in 0..(seconds / DT) as usize {
                    car.step(DT, &c, &Assists::default(), &GROUND);
                }
                car.telemetry().speed
            };
            let go = Controls {
                throttle: 1.0,
                ..Default::default()
            };
            let speed = drive(go, 8.0);
            assert!(speed > 30.0 * mph, "{}: {} mph", entry.id, speed / mph);
            let stop = Controls {
                brake: 1.0,
                ..Default::default()
            };
            assert!(drive(stop, 5.0) < 0.1, "{} did not stop", entry.id);
        }
    }

    #[test]
    fn every_entry_has_its_spec_and_paints() {
        let cars = catalogue();
        assert_eq!(first().id, "coupe90");
        for (i, car) in cars.iter().enumerate() {
            let id = &car.id;
            assert!(id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()));
            assert!(cars[..i].iter().all(|other| other.id != *id), "{id} twice");
            assert_eq!(car.spec().id, id);
            assert!(!car.name.is_empty() && !car.voice.is_empty(), "{id}");
            assert!(!car.paints.is_empty(), "{id} has no paint");
            for paint in &car.paints {
                let hex = paint.color.strip_prefix('#').unwrap_or_default();
                let valid = hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit());
                assert!(valid, "{id}: {}", paint.color);
            }
        }
    }
}
