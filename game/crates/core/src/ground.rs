//! What a car's wheels ask the world.

use glam::DVec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Asphalt,
    Sidewalk,
    Grass,
}

/// `near_y` picks the level where roads are stacked: the surface closest to it wins.
pub trait Ground {
    /// `None` where the world has no ground, such as outside the map.
    fn height(&self, x: f64, z: f64, near_y: f64) -> Option<f64>;
    fn normal(&self, x: f64, z: f64, near_y: f64) -> DVec3;
    fn surface(&self, x: f64, z: f64, near_y: f64) -> Surface;
}

/// An endless level asphalt plane at the given height, for tests.
pub struct FlatGround(pub f64);

impl Ground for FlatGround {
    fn height(&self, _: f64, _: f64, _: f64) -> Option<f64> {
        Some(self.0)
    }

    fn normal(&self, _: f64, _: f64, _: f64) -> DVec3 {
        DVec3::Y
    }

    fn surface(&self, _: f64, _: f64, _: f64) -> Surface {
        Surface::Asphalt
    }
}
