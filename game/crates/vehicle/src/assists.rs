//! Driver helpers.

use crate::spec::EngineSpec;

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
        race_shift: false,
    };
}

impl Default for Assists {
    fn default() -> Self {
        Self {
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
/// stays near the tire's `peak`.
pub fn traction(total: f64, slip: f64, peak: f64, dt: f64) -> (f64, f64) {
    let error = slip - peak;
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
