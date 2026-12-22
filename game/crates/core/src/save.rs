//! The player's saved state, written whenever the car is parked or the game exits.

use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SaveFile {
    pub version: u32,
    /// The car driven, by its catalogue id, and its paint from the catalogue's list.
    pub car: String,
    #[serde(default)]
    pub paint: usize,
    /// The car the app last asked for and got: the app's choice wins once,
    /// then a choice made in the game stands until the app asks for another.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_car: Option<String>,
    pub pos: [f64; 3],
    pub yaw: f64,
    pub gear: i8,
    pub odometer_m: f64,
    /// Whether the player last drove from the driver's seat rather than the
    /// chase view.
    #[serde(default)]
    pub cockpit: bool,
}

/// Returns `None` when no save exists yet.
pub fn load(path: &Path) -> io::Result<Option<SaveFile>> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(io::Error::other),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Writes to a temporary file first, so a crash never leaves half a save.
pub fn store(path: &Path, save: &SaveFile) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(
        &tmp,
        serde_json::to_vec_pretty(save).map_err(io::Error::other)?,
    )?;
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_and_loads() {
        let dir = std::env::temp_dir().join(format!("pitstop-save-{}", std::process::id()));
        let path = dir.join("save.json");
        assert_eq!(load(&path).unwrap(), None);

        let save = SaveFile {
            version: 1,
            car: "coupe90".into(),
            paint: 2,
            app_car: Some("coupe90".into()),
            pos: [12.5, 26.0, -340.25],
            yaw: 1.25,
            gear: 0,
            odometer_m: 4321.0,
            cockpit: true,
        };
        store(&path, &save).unwrap();
        assert_eq!(load(&path).unwrap(), Some(save));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn old_saves_still_load() {
        let old = r#"{"version":1,"car":"coupe90","pos":[1.0,2.0,3.0],"yaw":0.5,"gear":0,"odometer_m":10.0}"#;
        let save: SaveFile = serde_json::from_str(old).unwrap();
        assert_eq!(
            (save.car.as_str(), save.paint, save.app_car, save.cockpit),
            ("coupe90", 0, None, false)
        );
    }
}
