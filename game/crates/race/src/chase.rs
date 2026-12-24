//! A chase from the first siren to its end.
//!
//! A patrol that sees the player far over the limit lights up and asks: let go
//! of the gas, or run. A player who lets go is only followed, until they are no
//! longer so fast. One who does not is chased, after a while by one more patrol,
//! until nobody has seen them for so long, or until they stand with a patrol
//! beside them.

use crate::{Board, CarId, Heat};

/// A patrol takes notice of a car this near, m, and this much over the limit,
/// m/s: 25 mph.
pub const NOTICES: f64 = 120.0;
pub const OVER: f64 = 11.176;
/// The player runs by keeping their foot down for so long, s: from when they
/// are asked, with time to read that, and later, after letting go.
const ANSWERS: f64 = 3.0;
const RUNS: f64 = 2.0;
/// One more patrol comes after so long a chase, s, and how many there are at
/// most.
const JOINS: f64 = 45.0;
const MOST: u8 = 2;
/// The player is lost once nobody has seen them for so long, s, with one patrol
/// after them and with two. A glimpse shorter than this, s, does not count.
const HIDDEN: [f64; 2] = [8.0, 12.0];
const GLIMPSE: f64 = 0.4;
/// Slower than this, m/s, which is 5 mph, with a patrol this near, m, for so
/// long, s, the player is caught.
const STANDS: f64 = 2.235;
const BESIDE: f64 = 6.0;
const HOLDS: f64 = 4.0;
/// Nobody asks for so long, s, after a chase, after a question that led to
/// none, and after a race.
const RESTS: [f64; 3] = [180.0, 60.0, 120.0];
/// The first follows this far behind the player, m, and the next as far behind
/// that.
const FOLLOWS: f64 = 12.0;

/// What a patrol is to do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Order {
    /// After the player, with so many meters between the two cars.
    Follow(f64),
    /// To where the player was last seen, and on down the streets from there.
    Search,
    /// Off, no longer after anybody.
    Leave,
}

/// A patrol in a step: how far it is from the player, bumper to bumper, m, and
/// whether it sees them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Patrol {
    pub id: CarId,
    pub far: f64,
    pub sees: bool,
}

/// What a chase goes by in a step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Facts<'a> {
    /// How fast the player goes, and may go there, m/s.
    pub speed: f64,
    pub limit: f64,
    /// Whether the player's foot is down.
    pub gas: bool,
    /// The player is where no patrol follows, among people on foot. The patrols
    /// wait outside, and the clock of the hiding stands still.
    pub shelter: bool,
    /// Whether a patrol may ask here and now.
    pub may: bool,
    pub patrols: &'a [Patrol],
}

/// What came of a step, for those who draw and sound it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Call {
    /// This one has lit up behind the player, and asks.
    Asks(CarId),
    /// The player is no longer so fast, and it leaves.
    Slowed,
    /// The player runs.
    Runs,
    /// One more patrol is wanted, out of the player's sight.
    Joins,
    Lost(Ran),
    Caught(Ran),
}

/// A chase that is over: how long it took, s, how many patrols were in it, and
/// how fast the player was at worst where so much was allowed, m/s.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Ran {
    pub seconds: f64,
    pub cars: u8,
    pub speed: f64,
    pub limit: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum State {
    #[default]
    Watched,
    /// Nobody asks for so many seconds.
    Rests(f64),
    /// The player is asked, and runs by keeping their foot down for so long, s.
    Asked(f64),
    Runs,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chase {
    state: State,
    ran: Ran,
    /// Seconds nobody has seen the player, and since then somebody has again;
    /// and for which they have stood with a patrol beside them.
    hidden: f64,
    seen: f64,
    held: f64,
}

impl Chase {
    /// The player runs, with patrols after them.
    pub fn on(&self) -> bool {
        self.state == State::Runs
    }

    /// No patrol belongs near the player for a while.
    pub fn rests(&self) -> bool {
        matches!(self.state, State::Rests(_))
    }

    /// What the patrol of that number is to do, the first of them 0.
    pub fn order(&self, number: u8) -> Order {
        match self.state {
            State::Runs if self.hidden > 0.0 => Order::Search,
            State::Asked(_) | State::Runs => Order::Follow(FOLLOWS * f64::from(number + 1)),
            State::Rests(_) | State::Watched => Order::Leave,
        }
    }

    /// One fixed step, after all cars have moved.
    pub fn step(&mut self, dt: f64, facts: &Facts) -> Option<Call> {
        let amber = facts.speed - facts.limit > OVER;
        match &mut self.state {
            State::Rests(left) => {
                *left -= dt;
                if *left <= 0.0 {
                    self.state = State::Watched;
                }
                None
            }
            State::Watched => {
                let near = facts.patrols.iter().filter(|p| p.sees && p.far < NOTICES);
                let by = near.min_by(|a, b| a.far.total_cmp(&b.far))?;
                if !facts.may || !amber {
                    return None;
                }
                self.state = State::Asked(ANSWERS);
                self.worst(facts);
                Some(Call::Asks(by.id))
            }
            State::Asked(left) => {
                *left = if facts.gas { *left - dt } else { RUNS };
                let runs = *left <= 0.0;
                self.worst(facts);
                if !facts.may || !amber {
                    self.end(RESTS[1]);
                    return Some(Call::Slowed);
                }
                if runs {
                    (self.state, self.ran.cars) = (State::Runs, 1);
                }
                runs.then_some(Call::Runs)
            }
            State::Runs => self.run(dt, facts),
        }
    }

    fn run(&mut self, dt: f64, facts: &Facts) -> Option<Call> {
        self.ran.seconds += dt;
        self.worst(facts);
        // In a chase they see as far as they can.
        let seen = facts.patrols.iter().any(|p| p.sees);
        self.seen = if seen { self.seen + dt } else { 0.0 };
        if self.seen > GLIMPSE {
            self.hidden = 0.0;
        } else if !facts.shelter {
            self.hidden += dt;
        }
        let beside = facts.patrols.iter().any(|p| p.far < BESIDE);
        let holds = facts.speed < STANDS && beside;
        self.held = (self.held + if holds { dt } else { -dt }).max(0.0);
        if self.held >= HOLDS {
            return Some(Call::Caught(self.end(RESTS[0])));
        }
        if self.hidden >= self.hides() {
            return Some(Call::Lost(self.end(RESTS[0])));
        }
        let cars = self.ran.cars;
        let joins = cars < MOST && self.ran.seconds >= JOINS * f64::from(cars);
        self.ran.cars += u8::from(joins);
        joins.then_some(Call::Joins)
    }

    /// How long the player has to be out of sight, s.
    fn hides(&self) -> f64 {
        HIDDEN[usize::from(self.ran.cars > 1)]
    }

    /// Notes how far over the limit the player was at worst.
    fn worst(&mut self, facts: &Facts) {
        if facts.speed - facts.limit > self.ran.speed - self.ran.limit {
            (self.ran.speed, self.ran.limit) = (facts.speed, facts.limit);
        }
    }

    /// Over, with nobody asking for so long, s.
    fn end(&mut self, rests: f64) -> Ran {
        let ran = self.ran;
        *self = Self {
            state: State::Rests(rests),
            ..Self::default()
        };
        ran
    }

    /// The player gives up, or was put elsewhere: that counts as caught.
    /// Nothing, if nobody was after them.
    pub fn catch(&mut self) -> Option<Ran> {
        match self.state {
            State::Runs => Some(self.end(RESTS[0])),
            State::Asked(_) => {
                self.end(RESTS[1]);
                None
            }
            State::Rests(_) | State::Watched => None,
        }
    }

    /// The patrols turn away, whatever the player did: there is to be no police,
    /// or a race is on.
    pub fn call_off(&mut self) {
        self.end(RESTS[2]);
    }

    /// Fills in what the screen shows of it: at level 0 the player is asked,
    /// else so many are after them.
    pub fn tell(&self, board: &mut Board) {
        let share = |now: f64, of: f64| (now / of).min(1.0) as f32;
        board.chase = match self.state {
            State::Rests(_) | State::Watched => None,
            State::Asked(_) => Some(Heat {
                level: 0,
                seen: true,
                hidden: 0.0,
                caught: 0.0,
            }),
            State::Runs => Some(Heat {
                level: self.ran.cars,
                seen: self.hidden == 0.0,
                hidden: share(self.hidden, self.hides()),
                caught: share(self.held, HOLDS),
            }),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;
    const LIMIT: f64 = 15.6;
    const FAST: f64 = LIMIT + 15.0;
    const SEEN: [(f64, bool); 1] = [(20.0, true)];
    const AWAY: [(f64, bool); 1] = [(90.0, false)];

    /// A chase told as a list of facts, and all that came of it, and when, s.
    struct Tale {
        chase: Chase,
        time: f64,
        calls: Vec<(f64, Call)>,
        gas: bool,
        shelter: bool,
    }

    impl Tale {
        fn new() -> Self {
            Tale {
                chase: Chase::default(),
                time: 0.0,
                calls: Vec::new(),
                gas: true,
                shelter: false,
            }
        }

        /// For so many seconds the player goes so fast, with patrols so far away
        /// that see them or not.
        fn goes(mut self, seconds: f64, speed: f64, patrols: &[(f64, bool)]) -> Self {
            let patrol = |(k, &(far, sees)): (usize, &(f64, bool))| Patrol {
                id: CarId(k as u8 + 1),
                far,
                sees,
            };
            let patrols: Vec<Patrol> = patrols.iter().enumerate().map(patrol).collect();
            for _ in 0..(seconds / DT).round() as u32 {
                self.time += DT;
                let facts = Facts {
                    speed,
                    limit: LIMIT,
                    gas: self.gas,
                    shelter: self.shelter,
                    may: true,
                    patrols: &patrols,
                };
                let call = self.chase.step(DT, &facts);
                self.calls.extend(call.map(|c| (self.time, c)));
            }
            self
        }

        fn gas(self, gas: bool) -> Self {
            Tale { gas, ..self }
        }

        fn shelter(self, shelter: bool) -> Self {
            Tale { shelter, ..self }
        }

        fn last(&self) -> (f64, Call) {
            *self.calls.last().expect("something came of it")
        }

        fn heat(&self) -> Option<Heat> {
            let mut board = Board::default();
            self.chase.tell(&mut board);
            board.chase
        }
    }

    /// Asked, and gone.
    fn runs() -> Tale {
        let tale = Tale::new().goes(ANSWERS + 0.1, FAST, &SEEN);
        assert_eq!(tale.last().1, Call::Runs);
        tale
    }

    #[test]
    fn nobody_minds_a_car_a_little_over_the_limit_or_out_of_sight() {
        let calm = Tale::new()
            .goes(20.0, LIMIT + OVER - 0.5, &SEEN)
            .goes(20.0, FAST, &[(NOTICES + 5.0, true)])
            .goes(20.0, FAST, &AWAY);
        assert!(calm.calls.is_empty() && calm.heat().is_none());
    }

    #[test]
    fn a_player_who_lets_go_is_only_followed_until_they_are_slower() {
        let tale = Tale::new().goes(2.0, FAST, &SEEN);
        assert_eq!(tale.last().1, Call::Asks(CarId(1)));
        // Lets go, rolls on as fast for long, and gives a little gas.
        let tale = tale
            .gas(false)
            .goes(30.0, FAST, &SEEN)
            .gas(true)
            .goes(RUNS - 0.5, FAST, &SEEN)
            .gas(false)
            .goes(5.0, FAST, &SEEN);
        assert_eq!(tale.calls.len(), 1);
        assert!(matches!(tale.chase.order(0), Order::Follow(_)));
        assert_eq!(tale.heat().unwrap().level, 0);
        let tale = tale.goes(1.0, LIMIT + OVER - 0.5, &SEEN);
        assert_eq!(tale.last().1, Call::Slowed);
        assert!(!tale.chase.on() && tale.chase.order(0) == Order::Leave);
        // And left alone for a while.
        let tale = tale.goes(RESTS[1] - 2.0, FAST, &SEEN);
        assert_eq!(tale.calls.len(), 2);
        let tale = tale.gas(true).goes(6.0, FAST, &SEEN);
        assert_eq!(tale.last().1, Call::Runs);
    }

    #[test]
    fn a_foot_kept_down_runs_at_once_or_later() {
        let at = |tale: &Tale| tale.last().0 - tale.calls[0].0;
        assert!((at(&runs()) - ANSWERS).abs() < 0.05);
        let tale = Tale::new()
            .goes(1.0, FAST, &SEEN)
            .gas(false)
            .goes(4.0, FAST, &SEEN)
            .gas(true)
            .goes(RUNS + 0.1, FAST, &SEEN);
        assert!(tale.chase.on() && (at(&tale) - 5.0 - RUNS).abs() < 0.1);
    }

    #[test]
    fn the_player_is_lost_once_nobody_has_seen_them_for_long_enough() {
        let tale = runs();
        let began = tale.time;
        // Out of sight, a glimpse, and on: the glimpse does not count.
        let tale = tale
            .goes(20.0, 40.0, &SEEN)
            .goes(5.0, 30.0, &AWAY)
            .goes(0.2, 30.0, &SEEN);
        let heat = tale.heat().unwrap();
        assert!(!heat.seen && heat.hidden > 0.6 && heat.level == 1);
        let tale = tale.goes(4.0, 30.0, &AWAY);
        let (time, Call::Lost(ran)) = tale.last() else {
            panic!("{:?}", tale.calls);
        };
        assert!((time - began - 20.0 - HIDDEN[0]).abs() < 0.2, "{time}");
        assert!((ran.seconds - time + began).abs() < 0.2 && ran.cars == 1);
        // The worst of it is what counts.
        assert_eq!((ran.speed, ran.limit), (40.0, LIMIT));
        assert!(tale.heat().is_none() && tale.chase.rests());
    }

    #[test]
    fn seen_again_the_player_hides_anew_and_in_shelter_the_clock_stands() {
        let tale = runs()
            .goes(5.0, 30.0, &AWAY)
            .goes(1.0, 30.0, &SEEN)
            .goes(HIDDEN[0] - 1.0, 30.0, &AWAY)
            .shelter(true)
            .goes(25.0, 10.0, &AWAY);
        assert!(tale.chase.on() && !tale.heat().unwrap().seen);
        let tale = tale.shelter(false).goes(1.1, 30.0, &AWAY);
        assert!(matches!(tale.last().1, Call::Lost(_)));
    }

    #[test]
    fn while_nobody_sees_the_player_all_of_them_search() {
        let tale = runs().goes(JOINS + 1.0, 30.0, &SEEN);
        assert_eq!(tale.chase.order(0), Order::Follow(FOLLOWS));
        assert_eq!(tale.chase.order(1), Order::Follow(2.0 * FOLLOWS));
        let tale = tale.goes(1.0, 30.0, &AWAY);
        assert_eq!([0, 1].map(|k| tale.chase.order(k)), [Order::Search; 2]);
        // A glimpse calls them all off the search as little as it counts.
        let tale = tale.goes(GLIMPSE - 0.1, 30.0, &SEEN);
        assert_eq!(tale.chase.order(0), Order::Search);
        let tale = tale.goes(0.3, 30.0, &SEEN);
        assert_eq!(tale.chase.order(0), Order::Follow(FOLLOWS));
        let tale = tale.goes(HIDDEN[1] + 0.1, 30.0, &AWAY);
        assert_eq!(tale.chase.order(0), Order::Leave);
    }

    #[test]
    fn one_more_joins_and_hiding_takes_longer() {
        let tale = runs().goes(JOINS + 1.0, 30.0, &SEEN);
        assert_eq!(tale.last().1, Call::Joins);
        // No third.
        let tale = tale.goes(100.0, 30.0, &[(20.0, true), (200.0, false)]);
        assert_eq!(tale.last().1, Call::Joins);
        assert_eq!(tale.heat().unwrap().level, 2);
        let away = [(90.0, false), (200.0, false)];
        // One of them is enough to see the player.
        let tale =
            tale.goes(HIDDEN[0] + 1.0, 30.0, &away)
                .goes(1.0, 30.0, &[(90.0, false), (60.0, true)]);
        assert!(tale.heat().unwrap().seen);
        let tale = tale.goes(HIDDEN[1] + 0.1, 30.0, &away);
        assert!(matches!(tale.last().1, Call::Lost(ran) if ran.cars == 2));
    }

    #[test]
    fn the_player_is_caught_standing_beside_a_patrol_and_not_before() {
        // Slow for a moment only, or with nobody near.
        let tale = runs()
            .goes(HOLDS - 1.0, 0.0, &[(3.0, true)])
            .goes(HOLDS, 10.0, &[(3.0, true)])
            .goes(HOLDS + 5.0, 0.0, &[(BESIDE + 2.0, true)]);
        assert!(tale.chase.on() && tale.heat().unwrap().caught == 0.0);
        let tale = tale.goes(HOLDS + 0.1, 1.0, &[(3.0, false)]);
        let (_, Call::Caught(ran)) = tale.last() else {
            panic!("{:?}", tale.calls);
        };
        assert_eq!(ran.speed, FAST);
        assert!(!tale.chase.on() && tale.chase.rests());
    }

    #[test]
    fn giving_up_counts_as_caught_but_not_before_running() {
        assert_eq!(Chase::default().catch(), None);
        let mut asked = Tale::new().goes(1.0, FAST, &SEEN);
        assert_eq!(asked.chase.catch(), None);
        assert!(asked.chase.rests() && !asked.chase.on());
        let mut tale = runs().goes(10.0, 50.0, &SEEN);
        let ran = tale.chase.catch().expect("a chase was on");
        assert!((ran.seconds - 10.1).abs() < 0.1 && ran.speed == 50.0);
        assert_eq!(tale.chase.catch(), None);
    }
}
