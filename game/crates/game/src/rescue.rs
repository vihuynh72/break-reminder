//! Puts the car down safely somewhere else: back on the road where it is,
//! or near any point of the map.

pub mod spot;

use crate::car::{drive, Lanes, Player};
use crate::ground::WorldGround;
use crate::route;
use crate::session::Spot;
use crate::world::Roads;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_core::ground::Ground;

/// Where the car is asked to go.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ask {
    /// The road nearest where it is.
    Road,
    /// The road nearest this ground point, `(x, z)`.
    Near(DVec2),
}

/// Ask it to move the car; it does so over the next moments, one move at a
/// time.
#[derive(Resource, Default)]
pub struct Rescue {
    ask: Option<Ask>,
    /// The car is held here until the ground under it has loaded.
    held: Option<Spot>,
}

#[allow(dead_code)]
impl Rescue {
    /// Puts the car back on the road near where it is.
    pub fn back_on_road(&mut self) {
        self.ask(Ask::Road);
    }

    /// Puts the car on the road nearest the ground point `at`, `(x, z)` in
    /// world meters, anywhere on the map.
    pub fn move_to(&mut self, at: DVec2) {
        self.ask(Ask::Near(at));
    }

    fn ask(&mut self, ask: Ask) {
        if !self.busy() {
            self.ask = Some(ask);
        }
    }

    /// Whether a move is under way: the car does not drive, and another
    /// move asked for is not begun.
    pub fn busy(&self) -> bool {
        self.ask.is_some() || self.held.is_some()
    }
}

pub struct RescuePlugin;

impl Plugin for RescuePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Rescue>()
            .add_systems(FixedUpdate, carry.before(drive));
    }
}

/// Holds the car on the lane nearest the place asked for, and lets it go
/// once there is ground under it.
fn carry(
    mut rescue: ResMut<Rescue>,
    mut player: ResMut<Player>,
    (world, lanes, roads): (Res<WorldGround>, Res<Lanes>, Res<Roads>),
) {
    if let Some(ask) = rescue.ask.take() {
        let at = match ask {
            Ask::Road => player.now.pos,
            Ask::Near(at) => DVec3::new(at.x, player.now.pos.y, at.y),
        };
        rescue.held = lanes.0.nearest(at, player.yaw()).map(|(lane, along)| {
            let path = &roads.0.lanes[lane as usize].path;
            let (pos, dir) = route::at(path, f64::from(along));
            let yaw = route::yaw_of(dir);
            Spot { pos, yaw }
        });
    }
    if let Some(Spot { pos, yaw }) = rescue.held {
        player.place(world.settle(pos), yaw);
        if world.ground.contact(pos.x, pos.z, pos.y).is_some() {
            rescue.held = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::{
        fixtures::grid_city,
        index::LaneIndex,
        tile::{HeightGrid, Tile},
    };
    use std::sync::Arc;

    #[test]
    fn a_move_holds_the_car_until_there_is_ground_under_it() {
        let graph = Arc::new(grid_city(3));
        let mut app = App::new();
        app.insert_resource(Lanes(LaneIndex::new(&graph)))
            .insert_resource(Player::new(DVec3::new(-150.0, 0.0, -178.0), 0.0))
            .insert_resource(WorldGround::new(graph.clone()))
            .insert_resource(Roads(graph))
            .init_resource::<Rescue>()
            .add_systems(Update, carry);
        let at = DVec2::new(-60.0, -120.0);
        app.world_mut().resource_mut::<Rescue>().move_to(at);
        app.world_mut().resource_mut::<Rescue>().back_on_road();
        app.update();
        let near = |app: &App| {
            let p = app.world().resource::<Player>().now.pos;
            DVec2::new(p.x, p.z).distance(at) < 5.0
        };
        assert!(near(&app), "the second ask is not begun");
        assert!(app.world().resource::<Rescue>().busy());
        app.world_mut().resource_mut::<WorldGround>().add(&Tile {
            tx: -1,
            tz: -1,
            terrain: HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![0.0; 4],
            },
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        });
        app.update();
        assert!(near(&app) && !app.world().resource::<Rescue>().busy());
    }
}
