//! The lane-level road graph, built from the map sources.
//!
//! Written by hand rather than with `osm2streets`: that crate builds, but
//! only from git, cannot use the city's curb widths, and its intersection
//! shapes overlapped at downtown's complex junctions.

mod geom;
mod intersections;
mod lanes;
mod topology;
mod ways;
