//! Loads and saves settings as a file in ~/.config/deskmate/.
//!
//! A missing file means defaults. An unreadable, unparseable or invalid file is
//! logged and defaults are used, but the file is left alone until the user saves.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use deskmate_core::settings::Settings;
use tauri::{AppHandle, Manager};

const FILE_NAME: &str = "settings.toml";

/// `$XDG_CONFIG_HOME/deskmate/settings.toml` (usually `~/.config/deskmate/`).
pub fn path(app: &AppHandle) -> Option<PathBuf> {
    match app.path().config_dir() {
        Ok(dir) => Some(dir.join("deskmate").join(FILE_NAME)),
        Err(e) => {
            eprintln!("deskmate: no config directory: {e}");
            None
        }
    }
}

pub fn load(app: &AppHandle) -> Settings {
    path(app).map(|p| load_from(&p)).unwrap_or_default()
}

fn load_from(path: &Path) -> Settings {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Settings::default(),
        Err(e) => {
            eprintln!(
                "deskmate: cannot read {}: {e}; using defaults",
                path.display()
            );
            return Settings::default();
        }
    };
    let settings: Settings = match toml::from_str(&text) {
        Ok(s) => s,
        Err(e) => {
            eprintln!(
                "deskmate: cannot parse {}: {e}; using defaults",
                path.display()
            );
            return Settings::default();
        }
    };
    match settings.validate() {
        Ok(()) => settings,
        Err(errors) => {
            eprintln!(
                "deskmate: invalid settings in {}: {}; using defaults",
                path.display(),
                errors.join("; ")
            );
            Settings::default()
        }
    }
}

pub fn save(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let path = path(app).ok_or("No config directory found")?;
    save_to(&path, settings).map_err(|e| format!("Could not save {}: {e}", path.display()))
}

/// Writes to a temporary file next to the target, then renames it over the target.
fn save_to(path: &Path, settings: &Settings) -> io::Result<()> {
    let text = toml::to_string_pretty(settings).map_err(io::Error::other)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("deskmate-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = temp_dir("missing");
        assert_eq!(load_from(&dir.join(FILE_NAME)), Settings::default());
    }

    #[test]
    fn round_trips_and_keeps_bad_file() {
        let dir = temp_dir("roundtrip");
        let file = dir.join(FILE_NAME);
        let mut settings = Settings::default();
        settings.posture.sit_minutes = 45;
        save_to(&file, &settings).unwrap();
        assert_eq!(load_from(&file), settings);

        fs::write(&file, "posture = [not toml").unwrap();
        assert_eq!(load_from(&file), Settings::default());
        assert_eq!(fs::read_to_string(&file).unwrap(), "posture = [not toml");

        fs::write(&file, "[posture]\nsit_minutes = 0\n").unwrap();
        assert_eq!(load_from(&file), Settings::default());
        fs::remove_dir_all(&dir).unwrap();
    }
}
