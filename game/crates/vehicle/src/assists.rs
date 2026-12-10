//! Driver helpers.

/// Each helper switches on its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Assists {
    pub abs: bool,
    pub traction_control: bool,
    pub auto_clutch: bool,
    pub auto_shift: bool,
    /// Keyboard steering that eases in and narrows with speed.
    pub steering: bool,
}

impl Assists {
    pub const OFF: Self = Self {
        abs: false,
        traction_control: false,
        auto_clutch: false,
        auto_shift: false,
        steering: false,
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
        }
    }
}
