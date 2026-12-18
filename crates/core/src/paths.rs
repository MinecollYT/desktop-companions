//! Gemeinsame Dateipfade von Tierprozess und Einstellungen.
//! Alles liegt unter `%APPDATA%\DesktopCompanions` (Fallback: Arbeitsordner).

use std::path::PathBuf;

pub const APP_DIR_NAME: &str = "DesktopCompanions";

/// Umgebungsvariable, die den App-Ordner ersetzt (Tests, portable Nutzung).
pub const DIR_ENV: &str = "DESKTOP_COMPANIONS_DIR";

/// `%APPDATA%\DesktopCompanions` oder `%DESKTOP_COMPANIONS_DIR%`.
pub fn app_dir() -> PathBuf {
    if let Some(d) = std::env::var_os(DIR_ENV).filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")).join(APP_DIR_NAME)
}

/// Benutzer-Config, geschrieben von den Einstellungen, gelesen (und beobachtet) vom Tierprozess.
pub fn config_file() -> PathBuf {
    app_dir().join("config.toml")
}

/// Spielstand (Muenzen, Items, Stats, Achievements).
pub fn save_file() -> PathBuf {
    app_dir().join("save.toml")
}

/// Mod-Ordner (Unterordner mit mod.toml).
pub fn mods_dir() -> PathBuf {
    app_dir().join("mods")
}

/// Standard-Bilderordner fuer "Memes bringen", wenn `chaos.meme_folder` leer ist.
pub fn memes_dir() -> PathBuf {
    app_dir().join("memes")
}
