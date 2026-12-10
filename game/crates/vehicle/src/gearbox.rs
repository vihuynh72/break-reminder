//! Six forward gears, reverse and neutral, and the time the lever takes between them.

use crate::spec::GearboxSpec;

/// Gear numbers: -1 reverse, 0 neutral, 1 to 6 forward.
#[derive(Debug, Clone, Default)]
pub struct Gearbox {
    gear: i8,
    shift: Option<Shift>,
}

#[derive(Debug, Clone, Copy)]
struct Shift {
    from: i8,
    elapsed: f64,
}

impl Gearbox {
    /// The gear engaged, or the one the lever is moving to.
    pub fn gear(&self) -> i8 {
        self.gear
    }

    pub fn shifting_from(&self) -> Option<i8> {
        self.shift.map(|s| s.from)
    }

    /// Engine turns per wheel turn in `gear`, final drive included; negative in reverse.
    pub fn ratio_of(spec: &GearboxSpec, gear: i8) -> f64 {
        spec.final_drive
            * match gear {
                -1 => -spec.reverse,
                0 => 0.0,
                g => spec.ratios[g as usize - 1],
            }
    }

    /// The ratio now: zero in neutral and while the lever moves.
    pub fn ratio(&self, spec: &GearboxSpec) -> f64 {
        match self.shift {
            Some(_) => 0.0,
            None => Self::ratio_of(spec, self.gear),
        }
    }

    /// 0 to 1 while the lever moves, 0 otherwise.
    pub fn progress(&self, spec: &GearboxSpec) -> f64 {
        self.shift
            .map_or(0.0, |s| (s.elapsed / spec.shift_time).min(1.0))
    }

    pub fn begin(&mut self, to: i8) {
        self.shift = Some(Shift {
            from: self.gear,
            elapsed: 0.0,
        });
        self.gear = to;
    }

    pub fn update(&mut self, spec: &GearboxSpec, dt: f64) {
        if let Some(s) = &mut self.shift {
            s.elapsed += dt;
            if s.elapsed >= spec.shift_time {
                self.shift = None;
            }
        }
    }
}
