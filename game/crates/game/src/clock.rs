//! World time, stepped with the simulation, so signal lamps and traffic read
//! one clock; and the time of day in San José, which the light follows.

use crate::step::Step;
use bevy::prelude::*;
use pitstop_core::geo::{ORIGIN_LAT, ORIGIN_LON};
use std::time::{SystemTime, UNIX_EPOCH};

/// Seconds of world time since the game started.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct WorldClock(pub f64);

/// The time of day, as San José has it now, or from `--time` on.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Daytime {
    /// Hours since midnight.
    pub hour: f32,
    /// The way to the sun, in the world's axes, and its degrees above the
    /// horizon.
    pub sun: Vec3,
    pub height: f32,
}

impl Daytime {
    /// `unix`: seconds since 1970, UTC.
    fn at(unix: f64) -> Self {
        let sun = sun(unix);
        Self {
            hour: (local(unix).rem_euclid(DAY) / 3600.0) as f32,
            sun,
            height: sun.y.asin().to_degrees(),
        }
    }

    /// How far the city's lamps are up, 0 by day to 1: they come on with
    /// sunset, a few at a time, and are all on in the dusk after it.
    pub fn lamps(&self) -> f32 {
        ((1.0 - self.height) / 5.0).clamp(0.0, 1.0)
    }
}

const DAY: f64 = 86_400.0;
/// Seconds between two places of the sun. It moves a fiftieth of a degree
/// in that time, too little to see, and shadows hold still between.
const STEP: f64 = 5.0;

/// Seconds the city's clock runs ahead of the Mac's.
#[derive(Resource, Default)]
struct Ahead(f64);

pub struct ClockPlugin;

impl Plugin for ClockPlugin {
    fn build(&self, app: &mut App) {
        let start = app.world().get_resource::<crate::Args>();
        let now = unix();
        let ahead = start
            .and_then(|args| args.time)
            .map_or(0.0, |hour| hour * 3600.0 - local(now).rem_euclid(DAY));
        app.init_resource::<WorldClock>()
            .insert_resource(Ahead(ahead))
            .insert_resource(Daytime::at(now + ahead))
            .add_systems(PreUpdate, tell)
            .add_systems(FixedUpdate, tick.in_set(Step::Clock));
    }
}

fn tick(mut clock: ResMut<WorldClock>, time: Res<Time>) {
    clock.0 += time.delta_secs_f64();
}

fn tell(ahead: Res<Ahead>, mut daytime: ResMut<Daytime>) {
    let now = ((unix() + ahead.0) / STEP).floor() * STEP;
    daytime.set_if_neq(Daytime::at(now));
}

fn unix() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

/// Seconds since 1970 on San José's clocks, whatever zone the Mac is in:
/// eight hours behind UTC, or seven from the second Sunday of March to the
/// first of November, changing at two in the morning.
fn local(unix: f64) -> f64 {
    let standard = unix - 8.0 * 3600.0;
    let day = (standard / DAY).floor() as i64;
    // The day 1 March falls on, so many years after 2000's, when years that
    // begin there end with their leap day.
    let march = |years: i64| 11_017 + years * 365 + years / 4 - years / 100 + years / 400;
    let mut years = (day - march(0)) / 365;
    while march(years) > day {
        years -= 1;
    }
    // Days after 1 March of the first Sunday from the `n`th on; 1970 began
    // on a Thursday.
    let sunday = |n: i64| n + (3 - march(years) - n).rem_euclid(7);
    let at = |n: i64, hour: f64| (march(years) + sunday(n)) as f64 * DAY + hour * 3600.0;
    // 8 March is 7 days on, and 1 November 245.
    let summer = (at(7, 2.0)..at(245, 1.0)).contains(&standard);
    standard + if summer { 3600.0 } else { 0.0 }
}

/// The way to the sun from downtown (the Astronomical Almanac's short
/// formula, good to a hundredth of a degree for decades around 2000).
fn sun(unix: f64) -> Vec3 {
    // Days since noon UTC on 1 January 2000.
    let n = unix / DAY - 10_957.5;
    let anomaly = (357.528 + 0.985_600_3 * n).to_radians();
    let longitude =
        (280.460 + 0.985_647_4 * n + 1.915 * anomaly.sin() + 0.020 * (2.0 * anomaly).sin())
            .to_radians();
    let tilt = (23.439 - 0.000_000_4 * n).to_radians();
    let ascension = (tilt.cos() * longitude.sin()).atan2(longitude.cos());
    let declination = (tilt.sin() * longitude.sin()).asin();
    let sidereal = (280.460_62 + 360.985_647_37 * n + ORIGIN_LON).to_radians();
    let (hour, lat) = (sidereal - ascension, ORIGIN_LAT.to_radians());
    let (up, north) = (
        lat.sin() * declination.sin() + lat.cos() * declination.cos() * hour.cos(),
        lat.cos() * declination.sin() - lat.sin() * declination.cos() * hour.cos(),
    );
    let east = -declination.cos() * hour.sin();
    Vec3::new(east as f32, up as f32, -north as f32).normalize()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seconds since 1970 at a UTC date and time.
    fn utc(day: f64, hour: f64, minute: f64) -> f64 {
        day * DAY + hour * 3600.0 + minute * 60.0
    }

    // Days since 1970.
    const MARCH_8_2026: f64 = 20_520.0;
    const NOVEMBER_1_2026: f64 = 20_758.0;
    const DECEMBER_22_2026: f64 = 20_809.0;
    const JUNE_21_2026: f64 = 20_625.0;

    #[test]
    fn clocks_go_forward_and_back_when_san_joses_do() {
        let hour = |unix| Daytime::at(unix).hour;
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.01, "{a} for {b}");
        near(hour(utc(DECEMBER_22_2026, 22.0, 20.0)), 14.333);
        near(hour(utc(JUNE_21_2026, 20.0, 0.0)), 13.0);
        // 01:59 is followed by 03:00 in March, and by 01:00 in November.
        near(hour(utc(MARCH_8_2026, 9.0, 59.0)), 1.983);
        near(hour(utc(MARCH_8_2026, 10.0, 0.0)), 3.0);
        near(hour(utc(NOVEMBER_1_2026, 8.0, 59.0)), 1.983);
        near(hour(utc(NOVEMBER_1_2026, 9.0, 0.0)), 1.0);
        // 1 January and 29 February lie in the count's last months.
        near(hour(utc(20_454.0, 20.0, 0.0)), 12.0);
        near(hour(utc(21_243.0, 20.0, 0.0)), 12.0);
    }

    #[test]
    fn the_sun_stands_where_it_does_over_san_jose() {
        let bearing = |d: Daytime| d.sun.x.atan2(-d.sun.z).to_degrees().rem_euclid(360.0);
        // The solstices' noons: 90° less the latitude, and the tilt either way.
        let winter = Daytime::at(utc(DECEMBER_22_2026, 20.0, 6.0));
        assert!((winter.height - 29.2).abs() < 0.2, "{winter:?}");
        assert!((bearing(winter) - 180.0).abs() < 0.7, "{}", bearing(winter));
        let summer = Daytime::at(utc(JUNE_21_2026, 20.0, 9.0));
        assert!((summer.height - 76.1).abs() < 0.2, "{summer:?}");
        // It rises at 7:18 and sets at 16:54 on 22 December, when its
        // center is 0.83° under the horizon; in the south-east and south-west.
        for (hour, minute, side) in [(15.0, 18.0, 118.5), (24.0, 54.0, 241.5)] {
            let edge = Daytime::at(utc(DECEMBER_22_2026, hour, minute));
            assert!((edge.height + 0.83).abs() < 0.3, "{edge:?}");
            assert!((bearing(edge) - side).abs() < 1.0, "{}", bearing(edge));
        }
    }
}
