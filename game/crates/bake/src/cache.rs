//! Responses on disk, one file per request, so a bake can rerun offline.
//!
//! shortcut: entries never expire and their names ignore the query text;
//! delete the area's folder to download again after changing a request.

use std::fs;
use std::io;
use std::path::Path;

pub fn read(path: &Path) -> Option<Vec<u8>> {
    fs::read(path).ok()
}

/// Writes to a temporary name, then renames, so an interrupted run never
/// leaves a partial file under the real name.
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("part");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}
