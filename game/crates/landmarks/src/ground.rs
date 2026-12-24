//! What the ground shader (`world/ground.wesl` in the game) reads from a
//! vertex of the campus's ground.

use bevy_color::{Color, LinearRgba};

/// What a campus vertex's color holds: in red the surface, in green and
/// blue its slabs' length and width in meters (0 for none), in alpha a
/// number of its own that varies its slabs' tones.
pub fn campus(surface: Paving, [length, width]: [f64; 2], seed: f64) -> Color {
    Color::LinearRgba(LinearRgba::new(
        surface as u32 as f32,
        length as f32,
        width as f32,
        seed as f32,
    ))
}

/// The surfaces of the campus's ground. The numbers are the shader's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paving {
    /// Concrete, poured in slabs with tooled joints between if they have a
    /// size.
    Concrete = 0,
    /// Concrete pavers in running bond, as long as the slabs; the
    /// photograph they are drawn from sets the courses' width.
    Pavers = 1,
    /// Clay brick as pavers are.
    Brick = 2,
    Asphalt = 3,
    /// Mown lawn, striped along the campus's grid, inside a concrete mow
    /// curb where it meets paving: its corners carry their distances to
    /// those edges as a bed's do.
    Lawn = 4,
    /// A planting bed: low leafy groundcover inside a margin of mulch. Its
    /// corners carry, in place of a frame and slabs, their distances to the
    /// bed's edges near them (`campus/margin.rs`).
    Bed = 5,
    /// A sports court's colored acrylic.
    Court = 6,
    Water = 7,
    /// Pavers in rings round a plaza's middle: the slabs' length is a
    /// ring's width, their width a paver's length round it.
    Rings = 8,
    /// A sand court's raked sand.
    Sand = 9,
    /// Courts and pitches with their lines: the slabs' frame from the
    /// middle along the length, the slabs' size half the length and width.
    Tennis = 10,
    Basketball = 11,
    Soccer = 12,
    /// American football.
    Football = 13,
    /// A car park, its stalls in rows along its frame's length on the side
    /// the frame starts from.
    Lot = 14,
    /// A tree well of bark mulch in a concrete curb, square in its frame
    /// round the trunk at its origin, the slabs' length its side; one
    /// covered by an iron grate; and one of decomposed granite.
    Well = 15,
    Grate = 16,
    /// Ball diamonds, laid from home plate toward center field, the
    /// slabs' length the base path.
    Baseball = 17,
    Softball = 18,
    /// A tennis complex's green acrylic round its courts.
    Surround = 19,
    Granite = 20,
    /// A bank too steep to mow: clumps of shrubs and groundcover in bark
    /// mulch.
    Bank = 21,
}
