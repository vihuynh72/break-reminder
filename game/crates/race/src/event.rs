//! What there is to race for, and what the player has done there.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A race as its file has it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Event {
    pub id: String,
    pub name: String,
    /// The course's file.
    pub course: String,
    /// Goes up when a new map moves the course.
    pub rev: u32,
    /// Fenced off, without traffic; else an open road.
    pub closed: bool,
    pub rivals: Vec<Rival>,
    /// The player's seconds on the grid after the start.
    pub leaves: f64,
    pub win: Win,
    /// So many times the usual traffic.
    pub traffic: f64,
    pub hour: Option<f32>,
    /// Whether the police may come into it.
    pub hot: bool,
    /// Seconds for the third medal, the second and the first.
    pub medals: Option<[f64; 3]>,
}

impl Event {
    /// Tells runs apart that cannot be compared: by the text of the course's
    /// file and by what of the event makes it faster or slower.
    pub fn mark(&self, course: &str) -> u64 {
        let own = format!(
            "{} {} {} {:?}",
            self.rev, self.closed, self.traffic, self.win
        );
        // FNV-1a, the same on every Mac and in every version of the game.
        let bytes = course.bytes().chain(own.bytes());
        bytes.fold(0xcbf2_9ce4_8422_2325, |hash, b| {
            (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Rival {
    pub name: String,
    pub car: String,
    pub paint: usize,
    /// The share of the tires' grip they use.
    pub skill: f64,
    /// Their seconds on the grid after the start.
    pub leaves: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Win {
    /// First over the line.
    #[default]
    First,
    /// So many seconds ahead.
    Gap(f64),
}

/// The player's best run of an event in one car.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Best {
    pub mark: u64,
    pub seconds: f64,
    /// The time at each gate, s.
    pub splits: Vec<f64>,
    /// When, in seconds since 1970.
    pub at: u64,
}

/// By event, then by car.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    pub version: u32,
    pub bests: BTreeMap<String, BTreeMap<String, Best>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_names_only_what_is_special() {
        let text = r#"{"id": "a", "win": {"gap": 5.0}, "rivals": [{"name": "Ana", "skill": 0.8}]}"#;
        let event: Event = serde_json::from_str(text).unwrap();
        assert_eq!((event.win, event.rivals[0].skill), (Win::Gap(5.0), 0.8));
        assert!(!event.closed && event.medals.is_none());
    }

    #[test]
    fn a_changed_course_has_another_mark() {
        let event = Event::default();
        let mark = event.mark("gates");
        assert_eq!(mark, event.clone().mark("gates"));
        assert_ne!(mark, event.mark("gate s"));
        let newer = Event { rev: 1, ..event };
        assert_ne!(mark, newer.mark("gates"));
    }
}
