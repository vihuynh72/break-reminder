//! Turns open map data into a Pit Stop map pack.

pub mod cache;
pub mod fetch;
pub mod sources;

use std::fmt;
use std::path::PathBuf;

use fetch::Fetcher;
use sources::{Building, CitySignal, Dem, Osm, Pole, Street, Tree};

pub const USAGE: &str = "usage: pitstop-bake --area downtown --out <dir> \
                         [--bbox s,w,n,e] [--cache <dir>] [--offline]";

/// Latitude and longitude bounds in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bbox {
    pub s: f64,
    pub w: f64,
    pub n: f64,
    pub e: f64,
}

pub const DOWNTOWN: Bbox = Bbox {
    s: 37.305,
    w: -121.945,
    n: 37.375,
    e: -121.845,
};

impl std::str::FromStr for Bbox {
    type Err = String;
    fn from_str(text: &str) -> Result<Bbox, String> {
        let v: Vec<f64> = text
            .split(',')
            .map(|p| p.trim().parse())
            .collect::<Result<_, _>>()
            .map_err(|_| format!("bad --bbox {text}"))?;
        match v[..] {
            [s, w, n, e] if s < n && w < e => Ok(Bbox { s, w, n, e }),
            _ => Err(format!(
                "--bbox needs south,west,north,east with south < north and west < east, got {text}"
            )),
        }
    }
}

/// The same `s,w,n,e` text `--bbox` takes; it also names the cache folder.
impl fmt::Display for Bbox {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{},{},{}", self.s, self.w, self.n, self.e)
    }
}

pub struct Args {
    pub area: String,
    pub out: PathBuf,
    pub bbox: Bbox,
    pub cache: PathBuf,
    pub offline: bool,
}

impl Args {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
        let (mut area, mut out, mut bbox, mut cache, mut offline) =
            (None, None, None, PathBuf::from("data/cache"), false);
        while let Some(flag) = args.next() {
            let mut value = || {
                args.next()
                    .ok_or_else(|| format!("{flag} needs a value\n{USAGE}"))
            };
            match flag.as_str() {
                "--area" => area = Some(value()?),
                "--out" => out = Some(PathBuf::from(value()?)),
                "--bbox" => bbox = Some(value()?.parse()?),
                "--cache" => cache = PathBuf::from(value()?),
                "--offline" => offline = true,
                _ => return Err(format!("unknown argument {flag}\n{USAGE}")),
            }
        }
        let area = area.ok_or_else(|| format!("--area is required\n{USAGE}"))?;
        if area != "downtown" {
            return Err(format!("unknown area {area}; the only area is downtown"));
        }
        let out = out.ok_or_else(|| format!("--out is required\n{USAGE}"))?;
        Ok(Args {
            area,
            out,
            bbox: bbox.unwrap_or(DOWNTOWN),
            cache,
            offline,
        })
    }
}

/// Every source, parsed, with positions in local meters.
pub struct Raw {
    pub osm: Osm,
    pub streets: Vec<Street>,
    pub signals: Vec<CitySignal>,
    pub lights: Vec<Pole>,
    pub trees: Vec<Tree>,
    pub buildings: Vec<Building>,
    pub dem: Dem,
}

/// Loads every source from the cache, downloading what is missing unless
/// `--offline`. The first source that fails stops the load.
pub fn load(args: &Args) -> Result<Raw, String> {
    let f = Fetcher::new(args.cache.join(args.bbox.to_string()), args.offline);
    let b = &args.bbox;
    Ok(Raw {
        osm: sources::osm(&f, b)?,
        streets: sources::streets(&f, b)?,
        signals: sources::signals(&f, b)?,
        lights: sources::lights(&f, b)?,
        trees: sources::trees(&f, b)?,
        buildings: sources::buildings(&f, b)?,
        dem: sources::dem(&f, b)?,
    })
}
