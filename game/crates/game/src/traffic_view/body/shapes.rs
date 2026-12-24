//! The cars' and vans' outlines, lamps and trim, in meters, which `build`
//! lofts their bodies from.

use super::*;

/// What a body's roof carries.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Top {
    Plain,
    /// A short aerial fin.
    Fin,
    /// Rails along both sides.
    Rails,
}

/// Lenses, plates' pockets and vents laid on an end, the later over
/// the earlier, on both sides alike: each a skin and its columns, as triples
/// of how far out from the middle, round the corner, and between which
/// heights.
type Patches = &'static [(Skin, &'static [f32])];

/// A body's outline, in meters. Distances run back from the front, and
/// outlines are flat lists of pairs.
pub struct Shape {
    pub kind: Kind,
    /// Length and width.
    pub size: [f32; 2],
    pub wheel: f32,
    pub axles: [f32; 2],
    /// Height of the sills.
    pub clearance: f32,
    /// The front's and the back's corners' radius in plan, and how far its
    /// middle stands out past its sides.
    pub corner: [f32; 2],
    pub bow: [f32; 2],
    /// The front and the back from the side, from the foot of the valance
    /// over its top, the bumper's top, the ledge over it and the lamps' to
    /// the deck: how high each is, and how far in from the end.
    pub nose: [f32; 12],
    pub tail: [f32; 12],
    /// The top of the lower body between them, as distance and height.
    pub deck: &'static [f32],
    /// The top of the cabin, the same way; a height of 0 sits on the deck.
    /// The windshield is its first stretch and the rear window its last.
    pub roof: &'static [f32],
    /// The roof's half-width as a share of the body's, and how much of that
    /// the cabin loses towards its back.
    pub roof_width: f32,
    pub taper: f32,
    /// How far the middle of the windshield and of the rear window stand out.
    pub wrap: [f32; 2],
    /// The middle of each black pillar between side windows.
    pub pillars: &'static [f32],
    /// Where the side glass starts and ends.
    pub glass: [f32; 2],
    /// How far above the deck the rear window stops.
    pub backlight: f32,
    /// The open bed of a pickup.
    pub bed: Option<(f32, f32)>,
    /// Each door's front and back.
    pub doors: [(f32, f32); 2],
    /// The gap round the trunk, the tailgate or the rear doors: how far out
    /// from the middle, and between which heights.
    pub gate: [f32; 3],
    /// Black sills and arches.
    pub clad: bool,
    pub bumper: Skin,
    pub top: Top,
    pub front: Patches,
    pub back: Patches,
    /// The middles of the plates, front and back, up from the ground.
    pub plates: [f32; 2],
}

impl Shape {
    /// How much it is stretched across and along to fill its kind's box.
    // shortcut: the simulation has one box for each kind; drop this once a
    // vehicle has its own body's `size`.
    pub fn fit(&self) -> Vec3 {
        let (length, width) = self.kind.size();
        Vec3::new(width / self.size[1], 1.0, length / self.size[0])
    }
}

pub const SEDAN: Shape = Shape {
    kind: Kind::Sedan,
    size: [4.87, 1.86],
    wheel: 0.34,
    axles: [0.95, 3.8],
    clearance: 0.18,
    corner: [0.44, 0.38],
    bow: [0.14, 0.09],
    nose: [
        0.16, 0.1, 0.28, 0.01, 0.5, 0.0, 0.58, 0.02, 0.7, 0.09, 0.75, 0.16,
    ],
    tail: [
        0.2, 0.14, 0.36, 0.02, 0.62, 0.0, 0.69, 0.05, 0.98, 0.09, 1.06, 0.03,
    ],
    deck: &[
        0.25, 0.81, 0.8, 0.895, 1.45, 0.95, 4.1, 1.035, 4.6, 1.07, 4.8, 1.075,
    ],
    roof: &[
        1.45, 0.0, 2.35, 1.36, 2.65, 1.43, 3.1, 1.445, 3.5, 1.41, 3.66, 1.375, 4.5, 0.0,
    ],
    roof_width: 0.71,
    taper: 0.13,
    wrap: [0.14, 0.1],
    pillars: &[2.9, 3.74],
    glass: [1.66, 4.05],
    backlight: 0.04,
    bed: None,
    doors: [(1.6, 2.9), (2.9, 3.76)],
    gate: [0.53, 0.706, 1.02],
    clad: false,
    bumper: BODY,
    top: Top::Fin,
    front: &[
        (GRILLE, &[0.0, 0.32, 0.5, 0.42, 0.32, 0.5, 0.5, 0.36, 0.48]),
        (DARK, &[0.7, 0.3, 0.4, 0.95, 0.3, 0.47]),
        (HEAD, &[0.4, 0.6, 0.64, 0.8, 0.605, 0.69, 1.25, 0.65, 0.71]),
        (SIGNAL, &[1.25, 0.65, 0.71, 1.36, 0.67, 0.705]),
    ],
    back: &[
        (
            POCKET,
            &[0.0, 0.4, 0.595, 0.24, 0.4, 0.595, 0.28, 0.42, 0.575],
        ),
        (TAIL, &[0.0, 0.865, 0.9, 0.52, 0.86, 0.905]),
        (
            TAIL,
            &[0.54, 0.83, 0.92, 0.85, 0.805, 0.935, 1.3, 0.87, 0.925],
        ),
        (
            SIGNAL,
            &[0.56, 0.785, 0.815, 0.85, 0.765, 0.795, 1.05, 0.795, 0.825],
        ),
        (CLEAR, &[0.36, 0.815, 0.85, 0.5, 0.815, 0.85]),
        (RED, &[0.76, 0.42, 0.445, 1.04, 0.42, 0.445]),
        (CHROME, &[0.52, 0.22, 0.295, 0.71, 0.22, 0.295]),
        (DARK, &[0.54, 0.238, 0.277, 0.69, 0.238, 0.277]),
    ],
    plates: [0.4, 0.5],
};

pub const HATCHBACK: Shape = Shape {
    kind: Kind::Hatchback,
    size: [4.2, 1.78],
    wheel: 0.315,
    axles: [0.82, 3.42],
    clearance: 0.19,
    corner: [0.4, 0.34],
    bow: [0.12, 0.08],
    nose: [
        0.17, 0.09, 0.3, 0.01, 0.51, 0.0, 0.58, 0.02, 0.74, 0.11, 0.8, 0.19,
    ],
    tail: [
        0.21, 0.12, 0.38, 0.02, 0.6, 0.0, 0.66, 0.04, 0.99, 0.06, 1.04, 0.05,
    ],
    deck: &[0.2, 0.87, 0.6, 0.93, 1.15, 0.98, 3.9, 1.05, 4.1, 1.06],
    roof: &[
        1.15, 0.0, 1.98, 1.42, 2.25, 1.485, 2.7, 1.5, 3.2, 1.475, 3.48, 1.43, 3.56, 1.39, 4.08, 0.0,
    ],
    roof_width: 0.75,
    taper: 0.07,
    wrap: [0.12, 0.05],
    pillars: &[2.5, 3.32],
    glass: [1.35, 3.5],
    backlight: 0.05,
    bed: None,
    doors: [(1.28, 2.5), (2.5, 3.35)],
    gate: [0.52, 0.674, 1.05],
    clad: false,
    bumper: BODY,
    top: Top::Plain,
    front: &[
        (GRILLE, &[0.0, 0.6, 0.65, 0.42, 0.61, 0.66]),
        (
            GRILLE,
            &[0.0, 0.32, 0.48, 0.44, 0.32, 0.48, 0.56, 0.37, 0.46],
        ),
        (
            HEAD,
            &[0.46, 0.6, 0.71, 0.75, 0.6, 0.735, 1.05, 0.66, 0.745],
        ),
        (SIGNAL, &[0.66, 0.4, 0.44, 0.84, 0.4, 0.44]),
    ],
    back: &[
        (
            POCKET,
            &[0.0, 0.715, 0.905, 0.24, 0.715, 0.905, 0.28, 0.73, 0.89],
        ),
        (
            TAIL,
            &[0.535, 0.83, 0.985, 0.8, 0.8, 0.995, 1.02, 0.83, 0.98],
        ),
        (
            SIGNAL,
            &[0.535, 0.77, 0.815, 0.8, 0.74, 0.785, 0.96, 0.77, 0.815],
        ),
        (CLEAR, &[0.535, 0.715, 0.755, 0.8, 0.69, 0.725]),
        (RED, &[0.66, 0.42, 0.45, 0.9, 0.42, 0.45]),
    ],
    plates: [0.41, 0.81],
};

pub const SUV: Shape = Shape {
    kind: Kind::Suv,
    size: [5.08, 2.02],
    wheel: 0.405,
    axles: [0.97, 3.95],
    clearance: 0.29,
    corner: [0.3, 0.22],
    bow: [0.08, 0.05],
    nose: [
        0.3, 0.07, 0.48, 0.01, 0.71, 0.0, 0.79, 0.015, 1.05, 0.05, 1.11, 0.1,
    ],
    tail: [
        0.33, 0.1, 0.54, 0.01, 0.78, 0.0, 0.84, 0.035, 1.18, 0.045, 1.22, 0.04,
    ],
    deck: &[0.15, 1.16, 0.7, 1.2, 1.5, 1.22, 4.8, 1.25, 5.0, 1.25],
    roof: &[
        1.5, 0.0, 2.1, 1.78, 2.35, 1.855, 2.8, 1.88, 4.5, 1.87, 4.76, 1.845, 4.82, 1.805, 5.0, 0.0,
    ],
    roof_width: 0.82,
    taper: 0.03,
    wrap: [0.09, 0.03],
    pillars: &[2.93, 3.95],
    glass: [1.66, 4.68],
    backlight: 0.04,
    bed: None,
    doors: [(1.6, 2.93), (2.93, 3.98)],
    gate: [0.73, 0.856, 1.24],
    clad: true,
    bumper: BODY,
    top: Top::Rails,
    front: &[
        (CHROME, &[0.0, 0.77, 1.06, 0.55, 0.77, 1.06, 0.6, 0.8, 1.04]),
        (
            GRILLE,
            &[0.0, 0.79, 1.04, 0.53, 0.79, 1.04, 0.57, 0.82, 1.02],
        ),
        (BLACK, &[0.0, 0.5, 0.64, 0.6, 0.5, 0.64]),
        (
            HEAD,
            &[0.63, 0.86, 1.02, 0.85, 0.86, 1.03, 1.05, 0.89, 1.02],
        ),
        (SIGNAL, &[0.78, 0.55, 0.62, 0.98, 0.56, 0.63]),
    ],
    back: &[
        (
            POCKET,
            &[0.0, 0.89, 1.09, 0.25, 0.89, 1.09, 0.28, 0.905, 1.075],
        ),
        (TAIL, &[0.75, 1.0, 1.2, 0.95, 1.0, 1.205, 1.1, 1.01, 1.195]),
        (
            SIGNAL,
            &[0.75, 0.94, 0.99, 0.95, 0.94, 0.99, 1.08, 0.95, 0.995],
        ),
        (CLEAR, &[0.75, 0.88, 0.93, 0.95, 0.88, 0.93]),
        (RED, &[0.74, 0.6, 0.64, 0.98, 0.6, 0.64]),
        (CHROME, &[0.0, 1.12, 1.15, 0.45, 1.12, 1.15]),
        (DARK, &[0.62, 0.38, 0.45, 0.76, 0.38, 0.45]),
    ],
    plates: [0.57, 0.99],
};

pub const PICKUP: Shape = Shape {
    kind: Kind::Pickup,
    size: [5.75, 2.03],
    wheel: 0.42,
    axles: [0.97, 4.67],
    clearance: 0.36,
    corner: [0.28, 0.14],
    bow: [0.08, 0.03],
    nose: [
        0.38, 0.06, 0.55, 0.0, 0.76, 0.0, 0.82, 0.03, 1.11, 0.05, 1.18, 0.1,
    ],
    tail: [
        0.46, 0.12, 0.56, 0.0, 0.76, 0.0, 0.79, 0.07, 1.37, 0.07, 1.395, 0.065,
    ],
    deck: &[
        0.15, 1.225, 0.7, 1.265, 1.5, 1.285, 3.62, 1.3, 3.72, 1.39, 5.6, 1.405,
    ],
    roof: &[
        1.5, 0.0, 2.15, 1.86, 2.38, 1.92, 2.9, 1.935, 3.45, 1.905, 3.56, 1.87, 3.66, 0.0,
    ],
    roof_width: 0.8,
    taper: 0.0,
    wrap: [0.09, 0.02],
    pillars: &[2.7],
    glass: [1.68, 3.46],
    backlight: 0.13,
    bed: Some((3.75, 5.62)),
    doors: [(1.6, 2.7), (2.7, 3.56)],
    gate: [0.81, 0.8, 1.4],
    clad: true,
    bumper: CHROME,
    top: Top::Plain,
    front: &[
        (
            CHROME,
            &[0.0, 0.84, 1.13, 0.56, 0.84, 1.13, 0.6, 0.87, 1.11],
        ),
        (
            GRILLE,
            &[0.0, 0.86, 1.11, 0.54, 0.86, 1.11, 0.57, 0.89, 1.09],
        ),
        (CHROME, &[0.0, 0.965, 1.0, 0.56, 0.965, 1.0]),
        (HEAD, &[0.63, 0.88, 1.08, 0.9, 0.89, 1.09, 1.08, 0.92, 1.08]),
        (BLACK, &[0.0, 0.58, 0.72, 0.5, 0.58, 0.72]),
        (SIGNAL, &[0.7, 0.61, 0.67, 0.86, 0.61, 0.67]),
    ],
    back: &[
        (
            POCKET,
            &[0.0, 0.93, 1.16, 0.62, 0.93, 1.16, 0.66, 0.96, 1.13],
        ),
        (DARK, &[0.0, 1.235, 1.295, 0.13, 1.235, 1.295]),
        (
            TAIL,
            &[0.835, 1.09, 1.335, 0.98, 1.09, 1.34, 1.13, 1.1, 1.335],
        ),
        (
            CLEAR,
            &[0.835, 1.015, 1.08, 0.98, 1.015, 1.08, 1.1, 1.02, 1.085],
        ),
        (
            SIGNAL,
            &[0.835, 0.93, 1.005, 0.98, 0.93, 1.005, 1.12, 0.94, 1.01],
        ),
        (DARK, &[0.0, 0.565, 0.755, 0.22, 0.565, 0.755]),
        (BLACK, &[0.24, 0.735, 0.76, 0.86, 0.735, 0.76]),
        (DARK, &[0.0, 0.47, 0.545, 0.06, 0.47, 0.545]),
    ],
    plates: [0.65, 0.66],
};

pub const VAN: Shape = Shape {
    kind: Kind::Van,
    size: [5.4, 2.02],
    wheel: 0.35,
    axles: [0.95, 4.32],
    clearance: 0.27,
    corner: [0.35, 0.12],
    bow: [0.12, 0.02],
    nose: [
        0.28, 0.08, 0.45, 0.01, 0.7, 0.0, 0.79, 0.03, 1.06, 0.1, 1.13, 0.17,
    ],
    tail: [
        0.36, 0.08, 0.48, 0.0, 0.64, 0.0, 0.67, 0.04, 1.29, 0.04, 1.33, 0.04,
    ],
    deck: &[0.15, 1.2, 0.55, 1.29, 0.85, 1.33, 5.3, 1.35],
    roof: &[
        0.85, 0.0, 1.52, 1.79, 1.82, 1.92, 2.4, 1.975, 5.1, 1.975, 5.24, 1.95, 5.29, 1.91, 5.32,
        1.81, 5.36, 0.0,
    ],
    roof_width: 0.88,
    taper: 0.0,
    wrap: [0.14, 0.0],
    pillars: &[],
    glass: [1.02, 2.05],
    backlight: 0.1,
    bed: None,
    doors: [(1.08, 2.05), (2.6, 3.72)],
    gate: [0.88, 0.68, 1.92],
    clad: false,
    bumper: BLACK,
    top: Top::Plain,
    front: &[
        (GRILLE, &[0.0, 0.8, 0.98, 0.4, 0.82, 0.98]),
        (DARK, &[0.0, 0.5, 0.64, 0.55, 0.5, 0.64]),
        (HEAD, &[0.48, 0.82, 1.0, 0.8, 0.84, 1.05, 1.08, 0.92, 1.06]),
        (SIGNAL, &[1.08, 0.92, 1.06, 1.18, 0.95, 1.05]),
    ],
    back: &[
        (DARK, &[0.05, 1.02, 1.1, 0.15, 1.02, 1.1]),
        (TAIL, &[0.9, 1.0, 1.27, 1.0, 1.0, 1.27, 1.09, 1.0, 1.27]),
        (
            SIGNAL,
            &[0.9, 0.92, 0.99, 1.0, 0.92, 0.99, 1.09, 0.92, 0.99],
        ),
        (CLEAR, &[0.9, 0.84, 0.91, 1.0, 0.84, 0.91, 1.09, 0.84, 0.91]),
        (RED, &[0.7, 0.53, 0.57, 0.9, 0.53, 0.57]),
    ],
    plates: [0.57, 0.555],
};
