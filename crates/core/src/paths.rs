//! Shared file paths for the pet process and the settings app.
//! Everything lives under `%APPDATA%\DesktopCompanions` (fallback: working directory).

use std::path::PathBuf;

pub const APP_DIR_NAME: &str = "DesktopCompanions";

/// Environment variable that overrides the app folder (tests, portable use).
pub const DIR_ENV: &str = "DESKTOP_COMPANIONS_DIR";

/// `%APPDATA%\DesktopCompanions` or `%DESKTOP_COMPANIONS_DIR%`.
pub fn app_dir() -> PathBuf {
    if let Some(d) = std::env::var_os(DIR_ENV).filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")).join(APP_DIR_NAME)
}

/// User config, written by the settings app, read (and watched) by the pet process.
pub fn config_file() -> PathBuf {
    app_dir().join("config.toml")
}

/// Save game (coins, items, stats, achievements).
pub fn save_file() -> PathBuf {
    app_dir().join("save.toml")
}

/// Mods folder (subfolders containing mod.toml).
pub fn mods_dir() -> PathBuf {
    app_dir().join("mods")
}

/// Default image folder for "bring memes" when `chaos.meme_folder` is empty.
pub fn memes_dir() -> PathBuf {
    app_dir().join("memes")
}
