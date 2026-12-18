//! Platform-independent core logic for DesktopCompanions.
//!
//! No Win32 dependency. Time, input and environment (segments) are
//! passed in from outside; outputs are plain data (actions).

// Tests deliberately build configs via Default + field assignment.
#![cfg_attr(test, allow(clippy::field_reassign_with_default))]

pub mod behavior;
pub mod collect;
pub mod config;
pub mod i18n;
pub mod mods;
pub mod paths;
pub mod physics;
pub mod rng;
pub mod timers;
pub mod traits;
pub mod variant;

pub use behavior::{Action, Anim, Goal, Input, MouseEvent, Nearby, Pet, SoundEvent, Spot, SpotKind, State};
pub use collect::{BuyError, GiftResult, SaveState, StatKind};
pub use config::Config;
pub use i18n::{I18n, Lang};
pub use mods::{AnimDef, AnimalDef, Catalog, ColorVariant, FootMode, FootprintDef, ItemDef, ItemKind, ParticleDef, ParticleKind, Rarity, Slot, View, ViewSprite, parse_color};
pub use physics::{Body, Contact, Owner, SegKind, Segment};
pub use rng::Rng;
pub use timers::{Alarm, EscHold, FocusTimer, Reminder};
pub use traits::{Persona, Special, Traits};
pub use variant::Recolor;

use std::{fmt, fs, io, path::Path};

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Parse(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "IO: {e}"),
            Error::Parse(e) => write!(f, "Parse: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

/// Reads a TOML file. If the file is missing, returns `T::default()`.
pub(crate) fn load_toml<T: serde::de::DeserializeOwned + Default>(path: &Path) -> Result<T, Error> {
    match fs::read_to_string(path) {
        Ok(s) => toml::from_str(&s).map_err(|e| Error::Parse(format!("{}: {e}", path.display()))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e.into()),
    }
}

/// Writes atomically (tmp + rename), creates parent directories.
pub(crate) fn save_toml<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), Error> {
    let s = toml::to_string_pretty(value).map_err(|e| Error::Parse(e.to_string()))?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, s)?;
    fs::rename(&tmp, path)?;
    Ok(())
}
