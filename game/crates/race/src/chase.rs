//! A chase from the first siren to its end.

use crate::Board;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chase {}

impl Chase {
    pub fn on(&self) -> bool {
        false
    }

    /// Fills in what the screen shows of it.
    pub fn tell(&self, board: &mut Board) {
        board.chase = None;
    }
}
