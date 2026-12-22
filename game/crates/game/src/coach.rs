//! Who speaks: one thing at a time. Whatever wants to put words over the view
//! asks for the [`Floor`] each frame and shows only when it is given it,
//! which is when nothing above it in this list is asking:
//!
//! 1. the break is over;
//! 2. how to get back on the road;
//! 3. the next turn;
//! 4. the arrival;
//! 5. the offer of a place to drive to.

use bevy::prelude::*;

/// What can speak, the most important first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    BreakOver,
    Stuck,
    Turn,
    Arrival,
    Offer,
}

/// Who is asking to speak.
#[derive(Resource, Default)]
pub struct Floor(u8);

impl Floor {
    /// Says whether `voice` has something to say, and whether it may.
    pub fn ask(&mut self, voice: Voice, wants: bool) -> bool {
        let bit = 1 << voice as u8;
        if wants {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
        wants && self.0 & (bit - 1) == 0
    }
}

pub struct CoachPlugin;

impl Plugin for CoachPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Floor>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_voice_has_the_floor() {
        let mut floor = Floor::default();
        assert!(floor.ask(Voice::Offer, true));
        assert!(floor.ask(Voice::Turn, true));
        assert!(!floor.ask(Voice::Offer, true));
        assert!(floor.ask(Voice::Stuck, true) && !floor.ask(Voice::Turn, true));
        assert!(floor.ask(Voice::BreakOver, true) && !floor.ask(Voice::Stuck, true));
        assert!(!floor.ask(Voice::Stuck, false));
        assert!(!floor.ask(Voice::Turn, true) && !floor.ask(Voice::Arrival, true));
        assert!(!floor.ask(Voice::BreakOver, false));
        assert!(floor.ask(Voice::Turn, true));
    }
}
