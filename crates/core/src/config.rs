//! Benutzer-Config (TOML). Jedes Feld hat einen Default, fehlende Felder
//! in der Datei sind kein Fehler.

use crate::mods::Rarity;
use crate::timers::{Alarm, Reminder};
use crate::{Error, load_toml, save_toml};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Config {
    /// "de" oder "en"
    pub language: String,
    /// Pixel-Faktor fuer die 32x32-Sprites.
    pub scale: f32,
    pub autostart: bool,
    /// Esc so lange halten = Beenden. 0 = aus.
    pub hold_esc_quit_secs: f32,
    pub hide_on_fullscreen: bool,
    pub multi_monitor: bool,
    pub pets: Vec<PetConfig>,
    pub sound: SoundCfg,
    pub movement: MovementCfg,
    pub behavior: BehaviorCfg,
    pub mouse: MouseCfg,
    pub chaos: ChaosCfg,
    pub weights: Weights,
    pub focus: FocusCfg,
    pub gifts: GiftCfg,
    pub alarms: Vec<Alarm>,
    pub reminders: Vec<Reminder>,
    pub updates: UpdateCfg,
}

/// Signed updates from GitHub Releases (helper `companions-update.exe`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct UpdateCfg {
    /// Look for new versions (at start and every 24 h). Off = no network access at all.
    pub check: bool,
    /// Download and verify new versions in the background, install them on quit.
    pub auto_install: bool,
}

impl Default for UpdateCfg {
    fn default() -> Self {
        UpdateCfg { check: true, auto_install: true }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct PetConfig {
    /// Tier-ID aus dem Katalog, z. B. "duck".
    pub animal: String,
    /// Optionaler eigener Name.
    pub name: String,
    /// Angelegte Accessoire-IDs (eins pro Slot).
    pub accessories: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct SoundCfg {
    pub animal_sounds: bool,
    /// 0.0 bis 1.0
    pub volume: f32,
    pub muted: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct MovementCfg {
    pub walk: bool,
    /// Auf Fensterkanten und Taskleiste stehen/sitzen/schlafen.
    pub windows_and_taskbar: bool,
    pub climb: bool,
    /// Wahrscheinlichkeit, an einer Kante hochzuklettern statt umzudrehen.
    pub climb_chance: f32,
    pub ceiling: bool,
    pub gravity: bool,
    /// Laufgeschwindigkeit in Sprite-Pixeln pro Sekunde (wird mit scale multipliziert).
    pub walk_speed: f32,
    /// Schwerkraft in Sprite-Pixeln pro Sekunde^2 (wird mit scale multipliziert).
    pub gravity_strength: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct BehaviorCfg {
    pub react_typing: bool,
    pub sleep_when_idle: bool,
    pub sleep_after_secs: f32,
    /// Eigenbeschaeftigung (spielen, sitzen, rumgucken).
    pub self_play: bool,
    pub chase_cursor: bool,
    /// Beleidigt sein, wenn man das Spielzeug wegnimmt.
    pub sulk_on_toy_taken: bool,
    pub interact_pets: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct MouseCfg {
    pub pet: bool,
    pub feed: bool,
    pub drag_throw: bool,
    pub steal_cursor: bool,
    pub bite: bool,
    /// So viele Klicks (Provokation) kurz hintereinander, dann beisst es.
    pub bite_after_pokes: u32,
    pub context_menu: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ChaosCfg {
    pub footprints: bool,
    pub footprint_fade_secs: f32,
    pub memes: bool,
    /// Ordner mit Bildern fuer "Memes bringen". Leer = Standardordner der App.
    pub meme_folder: String,
    pub notes: bool,
    pub drag_windows: bool,
    /// Mindestabstand zwischen zwei Streichen.
    pub prank_cooldown_secs: f32,
}

/// Relative Haeufigkeiten der Eigenaktionen. 0 = nie.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Weights {
    pub idle: u32,
    pub walk: u32,
    pub sit: u32,
    pub play: u32,
    pub chase: u32,
    pub prank: u32,
    /// Von hinten auf den Bildschirm schauen (nur auf Fensterkante/Taskleiste, Schalter self_play).
    pub watch: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct FocusCfg {
    pub default_minutes: u32,
    /// Laufender Focus Mode bis zu diesem Zeitpunkt (Unix-Sekunden). None = aus.
    /// Gesetzt von den Einstellungen (START/STOP), der Tierprozess liest es per Datei-Watch.
    pub until_unix: Option<i64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct GiftCfg {
    pub interval_minutes: f32,
    /// Ziehungsgewichte pro Seltenheit.
    pub weights: RarityTable,
    /// Muenzen fuer ein doppeltes Item pro Seltenheit.
    pub duplicate_coins: RarityTable,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(default)]
pub struct RarityTable {
    pub common: u32,
    pub uncommon: u32,
    pub rare: u32,
    pub epic: u32,
    pub legendary: u32,
    pub exotic: u32,
}

impl RarityTable {
    pub fn get(&self, r: Rarity) -> u32 {
        match r {
            Rarity::Common => self.common,
            Rarity::Uncommon => self.uncommon,
            Rarity::Rare => self.rare,
            Rarity::Epic => self.epic,
            Rarity::Legendary => self.legendary,
            Rarity::Exotic => self.exotic,
        }
    }

    pub fn as_array(&self) -> [u32; 6] {
        Rarity::ALL.map(|r| self.get(r))
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            language: "de".into(),
            scale: 2.0,
            autostart: false,
            hold_esc_quit_secs: 2.0,
            hide_on_fullscreen: true,
            multi_monitor: true,
            pets: vec![PetConfig { animal: "duck".into(), ..Default::default() }],
            sound: SoundCfg::default(),
            movement: MovementCfg::default(),
            behavior: BehaviorCfg::default(),
            mouse: MouseCfg::default(),
            chaos: ChaosCfg::default(),
            weights: Weights::default(),
            focus: FocusCfg::default(),
            gifts: GiftCfg::default(),
            alarms: Vec::new(),
            reminders: Vec::new(),
            updates: UpdateCfg::default(),
        }
    }
}

impl Default for PetConfig {
    fn default() -> Self {
        PetConfig { animal: "duck".into(), name: String::new(), accessories: Vec::new() }
    }
}

impl Default for SoundCfg {
    fn default() -> Self {
        SoundCfg { animal_sounds: true, volume: 0.6, muted: false }
    }
}

impl Default for MovementCfg {
    fn default() -> Self {
        MovementCfg {
            walk: true,
            windows_and_taskbar: true,
            climb: true,
            climb_chance: 0.4,
            ceiling: true,
            gravity: true,
            walk_speed: 24.0,
            gravity_strength: 900.0,
        }
    }
}

impl Default for BehaviorCfg {
    fn default() -> Self {
        BehaviorCfg {
            react_typing: true,
            sleep_when_idle: true,
            sleep_after_secs: 300.0,
            self_play: true,
            chase_cursor: true,
            sulk_on_toy_taken: true,
            interact_pets: true,
        }
    }
}

impl Default for MouseCfg {
    fn default() -> Self {
        MouseCfg {
            pet: true,
            feed: true,
            drag_throw: true,
            steal_cursor: true,
            bite: true,
            bite_after_pokes: 5,
            context_menu: true,
        }
    }
}

impl Default for ChaosCfg {
    fn default() -> Self {
        ChaosCfg {
            footprints: true,
            footprint_fade_secs: 8.0,
            memes: true,
            meme_folder: String::new(),
            notes: true,
            drag_windows: false,
            prank_cooldown_secs: 180.0,
        }
    }
}

impl Default for Weights {
    fn default() -> Self {
        Weights { idle: 30, walk: 40, sit: 15, play: 10, chase: 5, prank: 5, watch: 10 }
    }
}

impl Default for FocusCfg {
    fn default() -> Self {
        FocusCfg { default_minutes: 25, until_unix: None }
    }
}

impl Default for GiftCfg {
    fn default() -> Self {
        GiftCfg {
            interval_minutes: 60.0,
            weights: RarityTable { common: 600, uncommon: 250, rare: 100, epic: 35, legendary: 12, exotic: 3 },
            duplicate_coins: RarityTable { common: 5, uncommon: 10, rare: 25, epic: 60, legendary: 150, exotic: 400 },
        }
    }
}

impl Config {
    /// Fehlende Datei = Defaults. Kaputte Datei = Err (Aufrufer entscheidet).
    pub fn load(path: &Path) -> Result<Config, Error> {
        let mut c: Config = load_toml(path)?;
        c.sanitize();
        Ok(c)
    }

    pub fn save(&self, path: &Path) -> Result<(), Error> {
        save_toml(path, self)
    }

    pub fn from_toml(s: &str) -> Result<Config, Error> {
        let mut c: Config = toml::from_str(s).map_err(|e| Error::Parse(e.to_string()))?;
        c.sanitize();
        Ok(c)
    }

    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).unwrap_or_default()
    }

    /// Werte in sinnvolle Grenzen bringen.
    pub fn sanitize(&mut self) {
        // pet limit (user decision, see SPEC "Stresstest")
        self.pets.truncate(MAX_PETS);
        let fin = |v: f32, d: f32| if v.is_finite() { v } else { d };
        self.scale = fin(self.scale, 2.0).clamp(0.5, 8.0);
        self.sound.volume = fin(self.sound.volume, 0.6).clamp(0.0, 1.0);
        self.hold_esc_quit_secs = fin(self.hold_esc_quit_secs, 2.0).clamp(0.0, 30.0);
        self.movement.climb_chance = fin(self.movement.climb_chance, 0.4).clamp(0.0, 1.0);
        self.movement.walk_speed = fin(self.movement.walk_speed, 24.0).clamp(1.0, 500.0);
        self.movement.gravity_strength = fin(self.movement.gravity_strength, 900.0).clamp(10.0, 10_000.0);
        self.behavior.sleep_after_secs = fin(self.behavior.sleep_after_secs, 300.0).max(5.0);
        self.chaos.footprint_fade_secs = fin(self.chaos.footprint_fade_secs, 8.0).clamp(0.5, 600.0);
        self.chaos.prank_cooldown_secs = fin(self.chaos.prank_cooldown_secs, 180.0).max(0.0);
        self.gifts.interval_minutes = fin(self.gifts.interval_minutes, 60.0).max(1.0);
        self.mouse.bite_after_pokes = self.mouse.bite_after_pokes.max(1);
        self.focus.default_minutes = self.focus.default_minutes.clamp(1, 600);
        if self.language != "de" && self.language != "en" {
            self.language = "en".into();
        }
    }

    /// Lautstaerke, die tatsaechlich abgespielt werden soll.
    pub fn effective_volume(&self) -> f32 {
        if self.sound.muted || !self.sound.animal_sounds { 0.0 } else { self.sound.volume }
    }
}

/// Maximum number of pets in total (all species together).
pub const MAX_PETS: usize = 100;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pets_capped_at_max() {
        let mut c = Config::default();
        c.pets = (0..250).map(|i| PetConfig { animal: if i % 2 == 0 { "duck" } else { "cat" }.into(), ..Default::default() }).collect();
        c.sanitize();
        assert_eq!(c.pets.len(), MAX_PETS);
        let toml = c.to_toml();
        assert_eq!(Config::from_toml(&toml).unwrap().pets.len(), MAX_PETS);
    }

    #[test]
    fn roundtrip() {
        let mut c = Config::default();
        c.language = "en".into();
        c.scale = 3.0;
        c.chaos.drag_windows = true;
        c.pets.push(PetConfig { animal: "crab".into(), name: "Kurt".into(), accessories: vec!["tophat".into()] });
        c.alarms.push(Alarm { label: "Pause".into(), at_unix: 1_700_000_000, repeat_daily: true, enabled: true });
        let s = c.to_toml();
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(c, back);
    }

    #[test]
    fn missing_fields_use_defaults() {
        let c = Config::from_toml("scale = 4.0\n[mouse]\nbite = false\n").unwrap();
        assert_eq!(c.scale, 4.0);
        assert!(!c.mouse.bite);
        assert!(c.mouse.pet);
        assert_eq!(c.weights, Weights::default());
        assert_eq!(c.gifts, GiftCfg::default());
    }

    #[test]
    fn focus_until_roundtrip_and_old_files() {
        // alte Dateien ohne das Feld: None
        let c = Config::from_toml("[focus]\ndefault_minutes = 30\n").unwrap();
        assert_eq!(c.focus.until_unix, None);
        assert!(!c.to_toml().contains("until_unix"));
        let mut c = Config::default();
        c.focus.until_unix = Some(1_700_000_000);
        let back = Config::from_toml(&c.to_toml()).unwrap();
        assert_eq!(back.focus.until_unix, Some(1_700_000_000));
    }

    #[test]
    fn empty_is_default() {
        assert_eq!(Config::from_toml("").unwrap(), Config::default());
    }

    #[test]
    fn sanitize_clamps() {
        let c = Config::from_toml("scale = 100.0\nlanguage = \"xx\"\n[sound]\nvolume = 5.0\n").unwrap();
        assert_eq!(c.scale, 8.0);
        assert_eq!(c.sound.volume, 1.0);
        assert_eq!(c.language, "en");
    }

    #[test]
    fn file_roundtrip_and_missing_file() {
        let dir = std::env::temp_dir().join(format!("dc_core_cfg_{}", std::process::id()));
        let path = dir.join("sub").join("config.toml");
        assert_eq!(Config::load(&path).unwrap(), Config::default());
        let mut c = Config::default();
        c.sound.muted = true;
        c.save(&path).unwrap();
        assert_eq!(Config::load(&path).unwrap(), c);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
