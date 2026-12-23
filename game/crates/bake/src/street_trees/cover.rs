//! The land cover: the National Land Cover Database's class of the ground
//! (USGS, public domain).

use glam::DVec2;
use pitstop_core::geo::to_latlon;

use crate::fetch::Fetcher;
use crate::Bbox;

const LAND_COVER: &str = "https://www.mrlc.gov/geoserver/mrlc_display/wcs";
/// Degrees to a pixel of the land cover, whose own are 30 m.
const PIXEL: f64 = 0.0003;

/// The class of the National Land Cover Database at each pixel of a box, row
/// by row from its north-west corner.
pub(super) struct Cover {
    pub(super) north: f64,
    pub(super) west: f64,
    pub(super) cols: usize,
    pub(super) classes: Vec<u8>,
}

pub(super) fn read(f: &Fetcher, b: &Bbox) -> Result<Cover, String> {
    let size = |degrees: f64| (degrees / PIXEL).round() as usize;
    let (cols, rows) = (size(b.e - b.w), size(b.n - b.s));
    let query = [
        ("service", "WCS".into()),
        ("version", "1.0.0".into()),
        ("request", "GetCoverage".into()),
        // The last before the fires of 2020.
        ("coverage", "NLCD_2019_Land_Cover_L48".into()),
        ("crs", "EPSG:4326".into()),
        ("bbox", format!("{},{},{},{}", b.w, b.s, b.e, b.n)),
        ("width", cols.to_string()),
        ("height", rows.to_string()),
        ("format", "GeoTIFF".into()),
    ];
    let (source, key) = ("usgs land cover", "usgs/land_cover.tif");
    let classes = f.get(source, key, LAND_COVER, &query, |bytes| {
        parse_classes(bytes, cols, rows)
    })?;
    let (north, west) = (b.n, b.w);
    Ok(Cover {
        north,
        west,
        cols,
        classes,
    })
}

pub(super) fn parse_classes(bytes: &[u8], cols: usize, rows: usize) -> Result<Vec<u8>, String> {
    use tiff::decoder::{Decoder, DecodingResult};
    let bad = |e: tiff::TiffError| format!("malformed TIFF: {e}");
    // The picture's numbers are the classes, with a color for each. The
    // reader knows no color tables, so it is told they are greys.
    let mut bytes = bytes.to_vec();
    let table = [1, 6, 0, 3, 0, 0, 0, 1, 0, 3];
    if let Some(at) = bytes.windows(table.len()).position(|w| w == table) {
        bytes[at + table.len() - 1] = 1;
    }
    let mut decoder = Decoder::new(std::io::Cursor::new(bytes)).map_err(bad)?;
    let size = decoder.dimensions().map_err(bad)?;
    if size != (cols as u32, rows as u32) {
        return Err(format!("image is {size:?}, expected {cols} x {rows}"));
    }
    match decoder.read_image().map_err(bad)? {
        DecodingResult::U8(classes) if classes.len() == cols * rows => Ok(classes),
        _ => Err("image is not one byte a pixel".into()),
    }
}

impl Cover {
    /// The class at `p`, 0 off the picture.
    pub(super) fn at(&self, p: DVec2) -> u8 {
        let (lat, lon) = to_latlon(p);
        let (row, col) = ((self.north - lat) / PIXEL, (lon - self.west) / PIXEL);
        if row < 0.0 || col < 0.0 || col as usize >= self.cols {
            return 0;
        }
        let at = row as usize * self.cols + col as usize;
        self.classes.get(at).copied().unwrap_or(0)
    }
}

/// How thick trees stand on a class of the national land cover, a street of
/// houses with lawns being 1.
pub(super) fn leafy(class: u8) -> f64 {
    match class {
        // Built on in part: under a fifth, half and four fifths, and all over.
        21 => 1.2,
        22 => 1.0,
        23 => 0.6,
        24 => 0.15,
        // Forests, and woody wetland.
        41..=43 | 90 => 1.5,
        52 => 0.6,
        // Grass and fields.
        71 | 81 | 82 => 0.3,
        // Water, bare rock, salt ponds and marsh.
        11 | 31 | 95 => 0.0,
        _ => 0.5,
    }
}
