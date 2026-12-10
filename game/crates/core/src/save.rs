//! The player's saved state, written whenever the car is parked or the game exits.

use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveFile {
    pub version: u32,
    pub car: String,
    pub pos: [f64; 3],
    pub yaw: f64,
    pub gear: i8,
    pub odometer_m: f64,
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
            pos: [12.5, 26.0, -340.25],
            yaw: 1.25,
            gear: 0,
            odometer_m: 4321.0,
        };
        store(&path, &save).unwrap();
        assert_eq!(load(&path).unwrap(), Some(save));
        fs::remove_dir_all(dir).unwrap();
    }
}
