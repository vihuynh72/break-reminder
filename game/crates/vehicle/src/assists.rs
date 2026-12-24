//! Driver helpers.

use crate::spec::EngineSpec;
use serde::{Deserialize, Serialize};

/// ABS lets go below this speed, m/s, as real systems do.
pub const ABS_MIN_SPEED: f64 = 2.0;
/// How fast ABS moves per unit of slip error, per second.
const ABS_GAIN: f64 = 60.0;
/// Traction control's integral and proportional gains per unit of slip error.
const TC_GAIN: f64 = 15.0;
const TC_PROPORTION: f64 = 3.0;
/// The automatic clutch starts to bite this far above idle, rpm, and at full
/// throttle where the engine first makes this share of its peak torque, so a
/// hard launch holds the revs where that engine pulls rather than where a
/// small one would.
const BITE: f64 = 150.0;
const LAUNCH_TORQUE: f64 = 0.85;
/// While the engine runs faster than the gearbox, the automatic clutch
/// carries at most this share of its torque, slipping rather than dumping
/// the flywheel's speed into the tires.
const SLIP_SHARE: f64 = 0.85;
/// The throttle closes over this much rpm above the speed a slipping
/// automatic clutch should hold the engine at.
const HOLD_BAND: f64 = 100.0;
/// After a shift the automatic clutch closes over this long, s.
const CLOSE_TIME: f64 = 0.1;
/// Pulling away ends once the engine turns no more than this much faster
/// than the gearbox, rpm, so closing the clutch then does not jolt the car.
const MEET: f64 = 20.0;

/// Stability control starts when the yaw rate turns the nose this much
/// faster than the grip can turn the path, and gives this share of brake per
/// unit of excess.
const ESC_START: f64 = 1.05;
const ESC_GAIN: f64 = 3.0;
/// It leaves a slide of up to [`Assists::slide`] alone below the first of
/// these speeds, m/s, and less and less of one faster: from the second it
/// acts at once, as a slide there takes all of the road.
const LOOSE: [f64; 2] = [15.0, 25.0];
/// Traction control lets the driven wheels spin more for a slide that is
/// wanted, from the rear tires' peak slip angle to twice that, and less again
/// far out: from this many times the slide stability control acts in full at,
/// to half as much more.
const FAR: f64 = 1.5;

/// Each helper switches on its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Assists {
    pub abs: bool,
    pub traction_control: bool,
    pub auto_clutch: bool,
    pub auto_shift: bool,
    /// Keyboard steering that eases in, slower at speed, to a lock that
    /// narrows with speed to what the front tires can use.
    pub steering: bool,
    /// Letting go of the steering brings it back faster than it went out.
    pub self_centering: bool,
    /// The wheels turn toward the direction of travel when the rear slides.
    pub counter_steer: bool,
    /// Brakes a front wheel and eases the throttle against a sliding rear.
    pub stability: bool,
    /// The throttle and brake keys ramp their pedals.
    pub pedals: bool,
    /// The automatic keeps the engine ready to pull: the lowest gear of use
    /// while braking and a moment after, and with the throttle held down.
    pub race_shift: bool,
    /// Slip traction control lets the driven wheels reach, as a multiple of
    /// their tires' peak: with the rear in line, and in a slide the driver
    /// wants.
    pub wheelspin: [f64; 2],
    /// Slide of the rear axle, rad, that stability control starts to act at,
    /// and acts in full at, in town.
    pub slide: [f64; 2],
    /// The steering key held into a slide says the driver wants it, and still
    /// does this long after it is let go, s, so that taps hold a drift; then
    /// the wheels follow the slide and the car runs straight. With none, any
    /// slide is wanted, and the wheels follow only what is past the tires'
    /// peak.
    pub wanted: Option<f64>,
    /// With no key pressed the front wheels trail behind the car in a slide,
    /// as a real car's do with no hands on the wheel, and against a slide a key
    /// steers further by as much as it is past the tires' peak. For a driver
    /// who does without `counter_steer`.
    pub trail: bool,
    /// Sideways acceleration the steering lock aims for in town, m/s².
    pub town: f64,
    /// Time a held key takes to steer to the lock in town and on the
    /// highway, s.
    pub steer_time: [f64; 2],
}

impl Assists {
    pub const OFF: Self = Self {
        abs: false,
        traction_control: false,
        auto_clutch: false,
        auto_shift: false,
        steering: false,
        self_centering: false,
        counter_steer: false,
        stability: false,
        pedals: false,
        ..Self::CALM
    };

    /// For driving without hurry, as the self-driving car does.
    const CALM: Self = Self {
        abs: true,
        traction_control: true,
        auto_clutch: true,
        auto_shift: false,
        steering: true,
        self_centering: true,
        counter_steer: true,
        stability: true,
        pedals: true,
        race_shift: false,
        wheelspin: [1.0, 1.0],
        slide: [0.0, 0.0],
        wanted: None,
        trail: false,
        town: 3.0,
        steer_time: [0.3, 0.4],
    };

    /// The helpers of [`Assists::default`] with this gearbox, clutch and
    /// steering.
    pub fn calm(self) -> Self {
        Self {
            auto_clutch: self.auto_clutch,
            auto_shift: self.auto_shift,
            steering: self.steering,
            ..Self::CALM
        }
    }

    /// What of [`Assists::wheelspin`] traction control allows with the rear
    /// axle `slide` rad out, `peak` rad the slip angle its tires hold best at,
    /// and the slide `wanted` this much, 0 to 1.
    pub fn allowed(&self, slide: f64, peak: f64, wanted: f64) -> f64 {
        let [line, most] = self.wheelspin;
        let far = FAR * self.slide[1];
        let out = rise(slide, peak, 2.0 * peak) * (1.0 - rise(slide, far, 1.5 * far));
        line + (most - line) * wanted * out
    }

    /// How much of its share stability control takes with the rear axle
    /// `slide` rad out at `speed` m/s, 0 to 1.
    pub fn minds(&self, slide: f64, speed: f64) -> f64 {
        let loose = 1.0 - rise(speed, LOOSE[0], LOOSE[1]);
        rise(slide, self.slide[0] * loose, self.slide[1] * loose)
    }
}

/// How far `x` is from `a` to `b`, 0 to 1; there is no way to go if they are
/// the same.
fn rise(x: f64, a: f64, b: f64) -> f64 {
    if b > a {
        ((x - a) / (b - a)).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

impl Default for Assists {
    fn default() -> Self {
        Self::CALM
    }
}

/// How much the car helps its driver. The car itself is the same at each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// The tail steps out when asked and the car brings it back.
    #[default]
    Street,
    /// More of the same: quicker hands, longer slides.
    Sport,
    /// ABS, and steering that suits keys. The rest is up to the driver.
    Simulation,
}

impl Level {
    pub const ALL: [Self; 3] = [Self::Street, Self::Sport, Self::Simulation];

    /// The helpers of this level, with the automatic gearbox.
    pub fn assists(self) -> Assists {
        let street = Assists {
            auto_shift: true,
            race_shift: true,
            wheelspin: [1.5, 4.0],
            slide: [10.0_f64.to_radians(), 20.0_f64.to_radians()],
            wanted: Some(0.4),
            town: 6.0,
            ..Assists::CALM
        };
        let sport = Assists {
            wheelspin: [1.5, 5.0],
            slide: [15.0_f64.to_radians(), 30.0_f64.to_radians()],
            wanted: Some(0.5),
            town: 9.0,
            steer_time: [0.22, 0.35],
            ..street
        };
        match self {
            Self::Street => street,
            Self::Sport => sport,
            Self::Simulation => Assists {
                traction_control: false,
                stability: false,
                counter_steer: false,
                trail: true,
                ..sport
            },
        }
    }
}

/// ABS: the share of brake to let off, steered so the wheel's slip against
/// its travel (`slip`, negative when braking) stays near the tire's `peak`.
pub fn abs(release: f64, slip: f64, peak: f64, dt: f64) -> f64 {
    (release + ABS_GAIN * (-slip - peak) * dt).clamp(0.0, 1.0)
}

/// Traction control: from its running total and the driven wheels' slip,
/// the new total and the share of engine torque to cut, steered so the slip
/// stays near `allowed`.
pub fn traction(total: f64, slip: f64, allowed: f64, dt: f64) -> (f64, f64) {
    let error = slip - allowed;
    let total = (total + TC_GAIN * error * dt).clamp(0.0, 1.0);
    (total, (total + TC_PROPORTION * error).clamp(0.0, 1.0))
}

/// Automatic clutch: its engagement, and the throttle to use. Closed while
/// the car moves in gear, whatever the throttle, and eased in for
/// `since_shift` after a gear change. It slips only while `pulling_away`,
/// which starts when road speed would drop the engine below idle and ends
/// when the engine meets the gearbox: open near idle so the engine cannot
/// stall, slipping to hold the revs up as the driver presses the throttle.
/// While it slips it carries at most `grip`, the share of its torque the
/// driven tires can put down, and eases the throttle to hold the engine
/// where it bites, as a launch control does. `gearbox_rpm` is the speed the
/// engine would turn at with it closed.
pub fn auto_clutch(
    spec: &EngineSpec,
    rpm: f64,
    gearbox_rpm: f64,
    throttle: f64,
    since_shift: f64,
    grip: f64,
    pulling_away: &mut bool,
) -> (f64, f64) {
    let throttle = throttle.clamp(0.0, 1.0);
    let mut most = (since_shift / CLOSE_TIME).min(1.0);
    *pulling_away = gearbox_rpm < spec.idle_rpm || *pulling_away && rpm > gearbox_rpm + MEET;
    if !*pulling_away {
        // While the clutch closes after a shift the throttle waits for the
        // engine to meet the gearbox, so it does not flare on the slip.
        let held = if most < 1.0 {
            throttle.min(rev_match(rpm, gearbox_rpm))
        } else {
            throttle
        };
        return (most, held);
    }
    let bite = spec.idle_rpm + BITE;
    let lo = bite + (launch_rpm(spec) - bite).max(0.0) * throttle * throttle;
    let span = 500.0 + 2000.0 * throttle;
    let mut throttle = throttle;
    if rpm > gearbox_rpm + 100.0 {
        most = most.min(SLIP_SHARE).min(grip);
        // Aimed half a band high, so the engine settles where the clutch
        // carries all it may.
        let hold = lo + span * most + HOLD_BAND / 2.0;
        throttle = throttle.min((hold - rpm) / HOLD_BAND).max(0.0);
    }
    (((rpm - lo) / span).clamp(0.0, most), throttle)
}

/// Where the engine first makes `LAUNCH_TORQUE` of its peak torque, rpm.
fn launch_rpm(spec: &EngineSpec) -> f64 {
    let curve = &spec.torque_curve;
    let want = LAUNCH_TORQUE * curve.iter().map(|p| p.1).fold(0.0, f64::max);
    curve.windows(2).find(|w| w[1].1 >= want).map_or(0.0, |w| {
        let ((r0, t0), (r1, t1)) = (w[0], w[1]);
        r0 + (r1 - r0) * ((want - t0) / (t1 - t0)).clamp(0.0, 1.0)
    })
}

/// Stability control: its share, and the front wheel it brakes (0 left, 1
/// right). The tires can curve the car's path at most `grip` (m/s²), so at
/// `speed` (m/s) a `yaw_rate` (rad/s, positive left) beyond grip over speed
/// turns the nose faster than the path and the slide grows. It damps that
/// yaw: it brakes the front wheel on the outside, and lets off the others
/// and the throttle, by a share that grows with the excess.
pub fn stability(yaw_rate: f64, speed: f64, grip: f64) -> (f64, usize) {
    let over = yaw_rate.abs() * speed / grip - ESC_START;
    (
        (ESC_GAIN * over).clamp(0.0, 1.0),
        usize::from(yaw_rate > 0.0),
    )
}

/// Throttle that brings the engine to `target` rpm while the clutch is open.
pub fn rev_match(rpm: f64, target: f64) -> f64 {
    ((target - rpm) / 500.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slide_is_let_be_in_town_and_wheelspin_is_for_one_that_is_wanted() {
        let peak = 7.0_f64.to_radians();
        let calm = Assists::default();
        for deg in [0.0_f64, 5.0, 25.0, 90.0] {
            let slide = deg.to_radians();
            assert_eq!(calm.minds(slide, 10.0), 1.0);
            assert_eq!(calm.allowed(slide, peak, 1.0), 1.0);
        }
        let street = Level::Street.assists();
        let at = |deg: f64, speed: f64| street.minds(deg.to_radians(), speed);
        assert_eq!((at(8.0, 10.0), at(25.0, 10.0)), (0.0, 1.0));
        // On the highway it minds at once, and more the faster in between.
        assert_eq!(at(0.5, 30.0), 1.0);
        assert!(at(8.0, 20.0) > at(8.0, 16.0));
        let spin = |deg: f64, wanted: f64| street.allowed(deg.to_radians(), peak, wanted);
        let [line, most] = street.wheelspin;
        assert_eq!((spin(3.0, 1.0), spin(20.0, 1.0)), (line, most));
        assert_eq!((spin(20.0, 0.0), spin(60.0, 1.0)), (line, line));
    }
}
