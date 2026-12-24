//! The order of a fixed step, and the cars as those who drive see them.

use crate::Args;
use bevy::{
    ecs::schedule::{LogLevel, ScheduleBuildSettings, ScheduleLabel, SingleThreadedExecutor},
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_race::CarId;

/// The parts of a step, in their order: the first five in `FixedUpdate`, the
/// others in `FixedPostUpdate`. A crash is so solved, judged and heard in
/// the step it happens in.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    /// The clocks, and what a car touched in the last step is forgotten.
    Clock,
    Player,
    /// The other real cars' drivers look round and say what they want.
    Drivers,
    /// The other real cars drive.
    Others,
    /// Real cars against each other.
    Touch,
    /// Real cars against the traffic, and the traffic drives.
    Traffic,
    People,
    /// The chase, then the race.
    Judge,
    /// What the cars did, for those who draw and sound it.
    Tell,
}

pub struct StepPlugin;

impl Plugin for StepPlugin {
    fn build(&self, app: &mut App) {
        order(app, app.world().resource::<Args>().strict);
    }
}

/// Puts the parts in their order. They run one after another anyway, so on
/// one thread, which also keeps a step from waiting for the renderer's work
/// in the engine's pool. With `strict`, two systems that touch the same
/// thing in no order end the game.
fn order(app: &mut App, strict: bool) {
    use Step::*;
    app.configure_sets(FixedUpdate, (Clock, Player, Drivers, Others, Touch).chain())
        .configure_sets(FixedPostUpdate, (Traffic, People, Judge, Tell).chain());
    for schedule in [FixedUpdate.intern(), FixedPostUpdate.intern()] {
        app.edit_schedule(schedule, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
            if strict {
                schedule.set_build_settings(ScheduleBuildSettings {
                    ambiguity_detection: LogLevel::Error,
                    ..default()
                });
            }
        });
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Who {
    Car(CarId),
    Traffic(u32),
}

/// A car by the middle of its box, at road height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    pub who: Who,
    pub pos: DVec3,
    pub vel: DVec3,
    pub yaw: f64,
    pub half: DVec2,
    /// How many times it was set down elsewhere.
    pub puts: u32,
}

/// All cars as the last step left them, real ones first. One that was just
/// set down is not among them.
#[derive(Resource, Debug, Clone, Default)]
pub struct Eyes(pub Vec<Seen>);

/// What a car touched; a post by its radius, m.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Against {
    Wall,
    Post(f64),
    Car(CarId),
    Traffic(u32),
    Person,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Ran(Vec<Step>);

    #[test]
    fn the_parts_of_a_step_run_in_their_order_however_they_were_added() {
        use Step::*;
        let mut app = App::new();
        app.init_resource::<Ran>();
        let ran = |step: Step| move |mut ran: ResMut<Ran>| ran.0.push(step);
        for step in [Tell, Judge, People, Traffic] {
            app.add_systems(FixedPostUpdate, ran(step).in_set(step));
        }
        for step in [Touch, Others, Drivers, Player, Clock] {
            app.add_systems(FixedUpdate, ran(step).in_set(step));
        }
        order(&mut app, true);
        app.world_mut().run_schedule(FixedUpdate);
        app.world_mut().run_schedule(FixedPostUpdate);
        let all = [
            Clock, Player, Drivers, Others, Touch, Traffic, People, Judge, Tell,
        ];
        assert_eq!(app.world().resource::<Ran>().0, all);
    }
}
