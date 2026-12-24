//! What the ground plan is made of: areas, lines and points, in world
//! meters `[x, z]` (x east, z south). Names come from OpenStreetMap, or
//! are empty; they are for lettering signs and are not drawn yet.

/// An area on the ground, such as a lawn or a paved court.
pub struct Area {
    pub cover: Cover,
    #[allow(dead_code)]
    pub name: &'static str,
    /// A simple polygon, in either winding, without repeating its first point.
    pub outline: &'static [[f32; 2]],
}

/// What an area, or a path, is surfaced with.
#[allow(dead_code)] // Covers the map may hold but does not yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    Concrete,
    /// Concrete or clay pavers.
    Pavers,
    Brick,
    Asphalt,
    Lawn,
    /// A planting bed: mulch, shrubs and flowers.
    Bed,
    /// A sports court.
    Court,
    /// A sports field of grass.
    Field,
    /// A sand court, as for beach volleyball.
    Sand,
    /// Courts and pitches whose lines are painted.
    Tennis,
    Basketball,
    Soccer,
    /// American football.
    Football,
    /// A car park on the ground.
    Lot,
    /// The grounds' own paving, where it shows through planting.
    Grounds,
    /// A sports complex's grounds under its courts and pitches: mown turf,
    /// a tennis complex's green acrylic, a beach volleyball complex's sand.
    Turf,
    Surround,
    Beach,
    /// Ball diamonds, their infields and foul lines painted.
    Baseball,
    Softball,
    Pool,
    /// The basin of a fountain.
    Fountain,
    /// The footprint of a gate's post, which stands on it.
    Gatepost,
}

/// A line on the ground: a path, a flight of steps, a wall or a hedge.
pub struct Line {
    pub stroke: Stroke,
    /// What a path is surfaced with.
    pub cover: Cover,
    /// Meters across; 0 where it does not matter.
    pub width: f32,
    #[allow(dead_code)]
    pub name: &'static str,
    pub path: &'static [[f32; 2]],
}

#[allow(dead_code)] // Strokes the map may hold but does not yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stroke {
    Path,
    /// A flight of steps, drawn up its path.
    Steps,
    Wall,
    Hedge,
    Fence,
}

/// A thing standing at one point.
pub struct Point {
    pub thing: Thing,
    #[allow(dead_code)]
    pub name: &'static str,
    pub at: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Tree,
    Lamp,
    Bench,
    BikeRack,
    Bin,
    Table,
    Fountain,
    Bollard,
    Gate,
    Flagpole,
    Artwork,
}
