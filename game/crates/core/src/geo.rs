//! World coordinates are meters with X east, Y up and Z south.

use glam::DVec2;

pub const ORIGIN_LAT: f64 = 37.3350;
pub const ORIGIN_LON: f64 = -121.8900;

const METERS_PER_DEGREE: f64 = 6_371_008.8 * std::f64::consts::PI / 180.0;

// shortcut: flat projection, east-west distances are off by about 0.6% at
// 50 km north or south of the origin; switch to transverse Mercator before
// baking areas beyond San José.
/// The plane position of a point: `x` east, `y` south (world Z).
pub fn to_local(lat: f64, lon: f64) -> DVec2 {
    DVec2::new(
        (lon - ORIGIN_LON) * METERS_PER_DEGREE * ORIGIN_LAT.to_radians().cos(),
        -(lat - ORIGIN_LAT) * METERS_PER_DEGREE,
    )
}

/// The inverse of [`to_local`], as `(lat, lon)`.
pub fn to_latlon(p: DVec2) -> (f64, f64) {
    (
        ORIGIN_LAT - p.y / METERS_PER_DEGREE,
        ORIGIN_LON + p.x / (METERS_PER_DEGREE * ORIGIN_LAT.to_radians().cos()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_city_hall() {
        let (lat, lon) = to_latlon(to_local(37.3382, -121.8863));
        assert!((lat - 37.3382).abs() < 1e-7 && (lon + 121.8863).abs() < 1e-7);
    }

    #[test]
    fn north_is_negative_z_and_east_is_positive_x() {
        let p = to_local(ORIGIN_LAT + 0.001, ORIGIN_LON + 0.001);
        assert!(p.x > 0.0 && p.y < 0.0);
    }
}
