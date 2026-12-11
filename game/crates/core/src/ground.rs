//! What a car's wheels ask the world.

use glam::DVec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Asphalt,
    Sidewalk,
    Grass,
}

/// What the ground is like at one point, all from the same level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    pub height: f64,
    pub normal: DVec3,
    pub surface: Surface,
}

/// `near_y` picks the level where roads are stacked: the surface closest to it wins.
pub trait Ground {
    /// `None` where the world has no ground, such as outside the map.
    fn contact(&self, x: f64, z: f64, near_y: f64) -> Option<Contact>;
}

/// An endless level asphalt plane at the given height, for tests.
pub struct FlatGround(pub f64);

impl Ground for FlatGround {
    fn contact(&self, _: f64, _: f64, _: f64) -> Option<Contact> {
        Some(Contact {
            height: self.0,
            normal: DVec3::Y,
            surface: Surface::Asphalt,
        })
    }
}
