//! What the screen shows of a race and a chase.

use crate::{CarId, Stage};
use glam::DVec3;
use std::f64::consts::TAU;
use std::sync::Arc;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Board {
    pub stage: Stage,
    pub title: String,
    /// Counts down after a pause, s.
    pub resume: Option<f64>,
    pub clock: f64,
    /// Against the best run at the last gate, s, and the best run's time.
    pub split: Option<f64>,
    pub best: Option<f64>,
    /// Each of how many.
    pub place: [u8; 2],
    pub lap: [u32; 2],
    pub gate: [u32; 2],
    /// Seconds to the car ahead and from the car behind.
    pub gaps: [Option<f64>; 2],
    pub say: Option<Say>,
    pub line: Arc<Vec<DVec3>>,
    /// The two posts of each gate.
    pub posts: Arc<Vec<[DVec3; 2]>>,
    /// Where the player is on the line, m.
    pub along: f64,
    pub cars: Vec<Mark>,
    pub offer: Option<Offer>,
    pub chase: Option<Heat>,
    pub outcome: Option<Outcome>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Say {
    WrongWay,
    Missed,
    LastLap,
}

/// Another car on the map and on the road.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    pub id: CarId,
    pub name: String,
    pub police: bool,
    pub place: u8,
    pub pos: DVec3,
    pub yaw: f64,
}

/// An event to begin here, and whether its course has loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offer {
    pub event: usize,
    pub ready: bool,
}

/// How a chase stands: how near the player is to being lost and to being
/// caught, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Heat {
    pub level: u8,
    pub seen: bool,
    pub hidden: f32,
    pub caught: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outcome {
    /// None without a finish.
    pub time: Option<f64>,
    pub place: u8,
    pub medal: Option<u8>,
    pub record: bool,
}

impl Board {
    /// A made-up race at that stage, to draw the screen from: four cars on a
    /// ring 600 m round about the world's origin, the player second.
    pub fn sample(stage: Stage) -> Board {
        let on = |along: f64| {
            let (z, x) = (along / 600.0 * TAU).sin_cos();
            DVec3::new(x, 0.0, z) * 600.0 / TAU
        };
        let line = (0..=60).map(|k| on(f64::from(k) * 10.0)).collect();
        let post = |k: i32| on(f64::from(k) * 100.0);
        let posts = (0..6).map(|k| [post(k) * 0.95, post(k) * 1.05]).collect();
        let car = |(k, name): (u8, &str)| {
            let along = [0.0, 340.0, 290.0, 270.0][usize::from(k)];
            Mark {
                id: CarId(k),
                name: name.into(),
                police: false,
                place: [2, 1, 3, 4][usize::from(k)],
                pos: on(along),
                yaw: -along / 600.0 * TAU - TAU / 2.0,
            }
        };
        let racing = matches!(stage, Stage::On | Stage::Done);
        Board {
            stage,
            title: "Sample Ring".into(),
            clock: if racing { 72.43 } else { 0.0 },
            split: racing.then_some(-0.42),
            best: Some(118.2),
            place: [2, 4],
            lap: [2, 3],
            gate: [3, 6],
            gaps: [Some(1.2), Some(0.8)],
            line: Arc::new(line),
            posts: Arc::new(posts),
            along: 300.0,
            cars: [(1, "Ana"), (2, "Ben"), (3, "Cleo")].map(car).to_vec(),
            offer: (stage == Stage::Free).then_some(Offer {
                event: 0,
                ready: true,
            }),
            outcome: (stage == Stage::Done).then_some(Outcome {
                time: Some(117.78),
                place: 2,
                medal: Some(1),
                record: true,
            }),
            ..Board::default()
        }
    }
}
