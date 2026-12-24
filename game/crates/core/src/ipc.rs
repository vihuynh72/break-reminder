//! Messages between the menu-bar app and the game: one JSON object per line
//! on the game's standard input and output.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Break,
    Free,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrafficLevel {
    None,
    Light,
    #[default]
    Real,
    Heavy,
}

/// How much the picture costs to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    Low,
    Medium,
    #[default]
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gearbox {
    #[default]
    Automatic,
    Manual,
}

/// How much the car helps its driver. The car itself is the same at each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// The tail steps out when asked and the car brings it back.
    #[default]
    Street,
    /// More of the same: quicker hands, longer slides.
    Sport,
    /// ABS, and steering that suits keys. The rest is up to the driver.
    Simulation,
}

impl Level {
    pub const ALL: [Self; 3] = [Self::Street, Self::Sport, Self::Simulation];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameSettings {
    pub traffic: TrafficLevel,
    pub volume: f32,
    pub abs: bool,
    pub traction_control: bool,
    pub steer_assist: bool,
    pub auto_clutch: bool,
    /// Missing from apps that predate it.
    #[serde(default)]
    pub quality: Quality,
    /// Missing from apps that predate it.
    #[serde(default)]
    pub gearbox: Gearbox,
    /// The car the player picked in the app, by its catalogue id; none
    /// until they pick one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub car: Option<String>,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            traffic: TrafficLevel::Real,
            volume: 1.0,
            abs: true,
            traction_control: true,
            steer_assist: true,
            auto_clutch: true,
            quality: Quality::default(),
            gearbox: Gearbox::default(),
            car: None,
        }
    }
}

/// Where the window goes, in macOS global points: the origin is the bottom
/// left of the main display and y grows up, as in `NSScreen.frame`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// The frame is a whole display, to cover above its menu bar and Dock.
    /// Otherwise it is an ordinary window's.
    pub cover: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ToGame {
    Show {
        mode: Mode,
        break_seconds: u32,
        grace_seconds: u32,
        /// Missing from apps that predate it: the window stays as it is.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        place: Option<Place>,
    },
    Settings(GameSettings),
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParkReason {
    Player,
    Autopilot,
    Quit,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FromGame {
    /// How far loading has come, 0 to 1.
    Loading {
        done: f32,
    },
    Ready,
    Parked {
        reason: ParkReason,
    },
    Exiting,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_round_trip() {
        for line in [
            r#"{"type":"show","mode":"break","break_seconds":300,"grace_seconds":300}"#,
            r#"{"type":"show","mode":"break","break_seconds":300,"grace_seconds":300,"place":{"x":-1512.0,"y":0.0,"width":1512.0,"height":982.0,"cover":true}}"#,
            r#"{"type":"quit"}"#,
        ] {
            let message: ToGame = serde_json::from_str(line).unwrap();
            assert_eq!(serde_json::to_string(&message).unwrap(), line);
        }
        for line in [
            r#"{"type":"loading","done":0.25}"#,
            r#"{"type":"ready"}"#,
            r#"{"type":"parked","reason":"player"}"#,
            r#"{"type":"exiting"}"#,
        ] {
            let message: FromGame = serde_json::from_str(line).unwrap();
            assert_eq!(serde_json::to_string(&message).unwrap(), line);
        }
    }

    #[test]
    fn settings_line_round_trips() {
        let message = ToGame::Settings(GameSettings::default());
        let line = serde_json::to_string(&message).unwrap();
        assert!(line.starts_with(r#"{"type":"settings","traffic":"real""#));
        assert_eq!(serde_json::from_str::<ToGame>(&line).unwrap(), message);
    }

    #[test]
    fn settings_without_quality_still_parse() {
        let line = r#"{"type":"settings","traffic":"light","volume":0.5,"abs":true,"traction_control":false,"steer_assist":true,"auto_clutch":true}"#;
        let ToGame::Settings(s) = serde_json::from_str::<ToGame>(line).unwrap() else {
            panic!("not settings");
        };
        assert_eq!((s.traffic, s.quality), (TrafficLevel::Light, Quality::High));
        let line = line.replace('}', r#","quality":"low"}"#);
        let ToGame::Settings(s) = serde_json::from_str::<ToGame>(&line).unwrap() else {
            panic!("not settings");
        };
        assert_eq!(s.quality, Quality::Low);
        assert_eq!((s.gearbox, s.car), (Gearbox::Automatic, None));
    }

    #[test]
    fn reads_the_gearbox_and_car_as_the_app_writes_them() {
        let line = r#"{"abs":true,"auto_clutch":true,"car":"coupe90","gearbox":"manual","quality":"medium","steer_assist":true,"traction_control":true,"traffic":"real","type":"settings","volume":1}"#;
        let ToGame::Settings(s) = serde_json::from_str::<ToGame>(line).unwrap() else {
            panic!("not settings");
        };
        assert_eq!(
            (s.gearbox, s.car.as_deref()),
            (Gearbox::Manual, Some("coupe90"))
        );
    }

    #[test]
    fn accepts_keys_in_any_order() {
        let line = r#"{"break_seconds":300,"grace_seconds":60,"mode":"free","type":"show"}"#;
        let expected = ToGame::Show {
            mode: Mode::Free,
            break_seconds: 300,
            grace_seconds: 60,
            place: None,
        };
        assert_eq!(serde_json::from_str::<ToGame>(line).unwrap(), expected);
    }

    #[test]
    fn reads_the_place_as_the_app_writes_it() {
        // Swift's JSONSerialization writes whole numbers without a point.
        let line = r#"{"break_seconds":20,"grace_seconds":10,"mode":"break","place":{"cover":false,"height":800,"width":1280,"x":116,"y":91},"type":"show"}"#;
        let ToGame::Show { place, .. } = serde_json::from_str::<ToGame>(line).unwrap() else {
            panic!("not show");
        };
        let place = place.unwrap();
        assert_eq!((place.x, place.width, place.cover), (116.0, 1280.0, false));
    }
}
