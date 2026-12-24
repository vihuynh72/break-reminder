//! A race and a chase together, as each has a say in the other.

use crate::{Ask, Best, CarId, Chase, Event, Race, Rules, Stage, Track};
use std::sync::Arc;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Play {
    pub race: Race,
    pub chase: Chase,
    asked: Option<Ask>,
}

impl Play {
    pub fn rules(&self) -> Rules {
        let chase = self.chase.on();
        Rules {
            roam: !chase && self.race.stage() == Stage::Free,
            chase,
            ..Rules::default()
        }
    }

    /// Whether the car stands on the grid with its brakes on.
    pub fn held(&self, _: CarId) -> bool {
        matches!(self.race.stage(), Stage::Count(_))
    }

    /// Takes no start while there is a race or a chase, and says so.
    pub fn ask(&mut self, ask: Ask) -> bool {
        let taken = !matches!(ask, Ask::Start(_)) || self.rules().roam;
        if taken {
            self.asked = Some(ask);
        }
        taken
    }

    pub fn asked(&self) -> Option<Ask> {
        self.asked
    }

    pub fn drop_ask(&mut self) {
        self.asked = None;
    }

    /// Whether a chase may begin.
    pub fn may_chase(&self) -> bool {
        self.race.stage() == Stage::Free && self.asked.is_none()
    }

    /// Begins an event with everything new. A chase ends with it.
    pub fn cut(&mut self, event: Arc<Event>, track: Track, best: Option<Best>) {
        *self = Self {
            race: Race::cut(event, track, best),
            ..Self::default()
        };
    }

    /// The police have the player.
    pub fn caught(&mut self) {
        self.chase = Chase::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_going_on_is_free_roam() {
        let play = Play::default();
        assert_eq!(play.rules(), Rules::default());
        assert!(!play.held(CarId(0)) && play.may_chase());
    }

    #[test]
    fn an_event_begins_once_and_ends_free() {
        let mut play = Play::default();
        assert!(play.ask(Ask::Start(0)) && !play.may_chase());
        play.cut(Arc::default(), Track::default(), None);
        assert_eq!((play.race.stage(), play.asked()), (Stage::Cut, None));
        assert!(!play.rules().roam && !play.ask(Ask::Start(1)) && play.ask(Ask::Leave));
        play.race.placed();
        assert!(play.held(CarId(0)) && play.held(CarId(3)));
        play.race.free();
        assert!(play.rules().roam && !play.held(CarId(0)));
    }
}
