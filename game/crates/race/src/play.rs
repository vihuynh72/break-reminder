//! A race and a chase together, as each has a say in the other.

use crate::{Ask, Best, Call, CarId, Chase, Event, Facts, Race, Ran, Rules, Stage, Track};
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

    /// One step of the chase, after all cars have moved. No patrol asks in a
    /// race, nor for a while after its card.
    pub fn chased(&mut self, dt: f64, facts: &Facts) -> Option<Call> {
        if self.race.stage() != Stage::Free {
            self.chase.call_off();
            return None;
        }
        let may = facts.may && self.may_chase();
        self.chase.step(dt, &Facts { may, ..*facts })
    }

    /// The player gives up, or was put elsewhere: that counts as caught, if a
    /// patrol was after them.
    pub fn caught(&mut self) -> Option<Ran> {
        self.chase.catch()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Patrol;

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

    /// Steps of a tenth of a second, far over the limit with a patrol behind.
    fn chased(play: &mut Play, seconds: f64) -> Vec<Call> {
        let patrols = [Patrol {
            id: CarId(1),
            far: 20.0,
            sees: true,
        }];
        let facts = Facts {
            speed: 45.0,
            limit: 15.0,
            gas: true,
            shelter: false,
            may: true,
            patrols: &patrols,
        };
        let steps = 0..(seconds * 10.0) as u32;
        steps.filter_map(|_| play.chased(0.1, &facts)).collect()
    }

    #[test]
    fn no_patrol_asks_in_a_race_nor_for_two_minutes_after_its_card() {
        let mut play = Play::default();
        play.cut(Arc::default(), Track::default(), None);
        assert!(chased(&mut play, 200.0).is_empty());
        play.race.free();
        assert!(chased(&mut play, 119.0).is_empty());
        assert_eq!(chased(&mut play, 2.0), [Call::Asks(CarId(1))]);
        // Nor while a start waits.
        let mut play = Play::default();
        play.ask(Ask::Start(0));
        assert!(chased(&mut play, 10.0).is_empty());
    }

    #[test]
    fn giving_up_in_a_chase_counts_as_caught_and_ends_it() {
        let mut play = Play::default();
        assert_eq!(play.caught(), None);
        let calls = chased(&mut play, 10.0);
        assert_eq!(calls, [Call::Asks(CarId(1)), Call::Runs]);
        assert!(play.rules().chase && !play.rules().roam && !play.ask(Ask::Start(0)));
        let ran = play.caught().expect("a chase was on");
        assert!(ran.seconds > 5.0 && play.rules() == Rules::default());
        assert!(chased(&mut play, 170.0).is_empty());
    }
}
