use include_dir::{include_dir, Dir};
use std::fs;
use std::path::PathBuf;

pub static ASSETS_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/assets");
pub static CONFIG_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/config");

/// Extracts embedded icons to cache directory so GTK IconTheme can load them as symbolic icons.
pub fn extract_embedded_icons() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let cache_dir = dirs::cache_dir()
        .ok_or("Could not find cache directory")?
        .join("hypremoji")
        .join("icons");

    fs::create_dir_all(&cache_dir)?;

    if let Some(icons_dir) = ASSETS_DIR.get_dir("icons") {
        for file in icons_dir.files() {
            if let Some(filename) = file.path().file_name() {
                let dest_path = cache_dir.join(filename);
                let contents = file.contents();
                let needs_write = match fs::read(&dest_path) {
                    Ok(existing) => existing != contents,
                    Err(_) => true,
                };
                if needs_write {
                    fs::write(&dest_path, contents)?;
                }
            }
        }
    }

    Ok(cache_dir)
}

pub fn get_embedded_asset_str(path: &str) -> Result<&'static str, Box<dyn std::error::Error>> {
    let file = ASSETS_DIR
        .get_file(path)
        .ok_or_else(|| format!("Embedded asset not found: {}", path))?;
    file.contents_utf8()
        .ok_or_else(|| format!("Embedded asset is not valid UTF-8: {}", path).into())
}

pub fn get_embedded_config_str(path: &str) -> Result<&'static str, Box<dyn std::error::Error>> {
    let file = CONFIG_DIR
        .get_file(path)
        .ok_or_else(|| format!("Embedded config not found: {}", path))?;
    file.contents_utf8()
        .ok_or_else(|| format!("Embedded config is not valid UTF-8: {}", path).into())
}
