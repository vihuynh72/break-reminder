//! A race from its grid to its result.

use crate::{Along, Best, Board, Event, News, Stage, Track};
use std::sync::Arc;

/// How long the cars stand on the grid, s.
const COUNT: f64 = 3.0;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Race {
    stage: Stage,
    event: Arc<Event>,
    track: Track,
    best: Option<Best>,
}

impl Race {
    pub(crate) fn cut(event: Arc<Event>, track: Track, best: Option<Best>) -> Self {
        Self {
            stage: Stage::Cut,
            event,
            track,
            best,
        }
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// All cars stand on the grid.
    pub fn placed(&mut self) {
        if self.stage == Stage::Cut {
            self.stage = Stage::Count(COUNT);
        }
    }

    /// Out of the race, whatever became of it.
    pub fn free(&mut self) {
        *self = Self::default();
    }

    /// Over for the player, without a time.
    pub fn lose(&mut self) {
        if self.stage == Stage::On {
            self.stage = Stage::Done;
        }
    }

    /// One fixed step, after all cars have moved.
    pub fn step(&mut self, _dt: f64, _cars: &[Along]) -> Vec<News> {
        Vec::new()
    }

    /// Fills in what the screen shows of it.
    pub fn tell(&self, board: &mut Board) {
        board.stage = self.stage;
        board.title.clone_from(&self.event.name);
        board.best = self.best.as_ref().map(|b| b.seconds);
        board.gate[1] = self.track.gates.len() as u32;
    }
}
