//! Runs the bake tool on hand-written fixtures, never on the network.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use pitstop_bake::sources::dem_raster;
use pitstop_bake::Bbox;
use tiff::encoder::{colortype::Gray32Float, TiffEncoder};

const BBOX: Bbox = Bbox {
    s: 37.334,
    w: -121.891,
    n: 37.336,
    e: -121.889,
};

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// A cache holding every response for `BBOX`, and a scratch folder for `--out`.
fn warm_cache(test: &str) -> (PathBuf, PathBuf) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&root);
    let area = root.join("cache").join(BBOX.to_string());
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data"),
        &area,
    );
    fs::create_dir_all(area.join("usgs")).unwrap();
    for p in dem_raster(&BBOX).4 {
        let file = fs::File::create(area.join(&p.key)).unwrap();
        let heights = vec![26.0f32; p.w * p.h];
        TiffEncoder::new(file)
            .unwrap()
            .write_image::<Gray32Float>(p.w as u32, p.h as u32, &heights)
            .unwrap();
    }
    (root.join("cache"), root.join("out"))
}

fn bake(cache: &Path, out: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pitstop-bake"))
        .args([
            "--area",
            "downtown",
            "--bbox",
            &BBOX.to_string(),
            "--offline",
        ])
        .arg("--cache")
        .arg(cache)
        .arg("--out")
        .arg(out)
        .output()
        .unwrap()
}

#[test]
fn offline_uses_cache() {
    let (cache, out) = warm_cache("offline_uses_cache");
    let run = bake(&cache, &out);
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    for line in [
        "osm ways: 2",
        "osm signals: 1",
        "osm stops: 1",
        "osm crossings: 2",
        "city street segments: 3",
        "city signals: 2",
        "city light poles: 2",
        "city trees: 1",
        "county buildings: 2",
        "usgs elevation grid: 89 x 112 at 2 m",
        "osm ground cover and outlines: 4",
        "city land-use areas: 1",
        "city neighborhoods: 1",
        "left in lanes or intersections: 0",
        "in the way of a turn: 0 of the city's, left out, and 0 others",
    ] {
        assert!(stdout.contains(line), "missing {line:?} in\n{stdout}");
    }
    assert!(!String::from_utf8_lossy(&run.stderr).contains("downloading"));
}

#[test]
fn offline_without_cache_names_what_is_missing() {
    let (cache, out) = warm_cache("offline_without_cache");
    fs::remove_file(
        cache
            .join(BBOX.to_string())
            .join("county/buildings_000.json"),
    )
    .unwrap();
    let run = bake(&cache, &out);
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(!run.status.success());
    assert!(
        stderr.contains("county buildings") && stderr.contains("--offline"),
        "{stderr}"
    );
}

#[test]
fn fails_cleanly_on_partial_data() {
    let (cache, out) = warm_cache("fails_cleanly_on_partial_data");
    let overpass = cache.join(BBOX.to_string()).join("osm/overpass_0_0.json");
    let text = fs::read(&overpass).unwrap();
    fs::write(&overpass, &text[..text.len() / 2]).unwrap();
    let run = bake(&cache, &out);
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(!run.status.success());
    assert!(
        stderr.contains("osm (Overpass)") && stderr.contains("malformed"),
        "{stderr}"
    );
    assert!(!out.exists());
}
