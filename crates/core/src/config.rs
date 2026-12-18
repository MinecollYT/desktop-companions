//! User config (TOML). Every field has a default; missing fields
//! in the file are not an error.

use crate::mods::Rarity;
use crate::timers::{Alarm, Reminder};
use crate::{Error, load_toml, save_toml};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Config {
    /// "de" or "en"
    pub language: String,
    /// Pixel factor for the 32x32 sprites.
    pub scale: f32,
    pub autostart: bool,
    /// Hold Esc this long to quit. 0 = off.
    pub hold_esc_quit_secs: f32,
    pub hide_on_fullscreen: bool,
    pub multi_monitor: bool,
    /// Every pet gets its own slight color deviation (`PetConfig::tint`).
    pub color_jitter: bool,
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
    /// Pet ID from the catalog, e.g. "duck".
    pub animal: String,
    /// Optional custom name.
    pub name: String,
    /// Equipped accessory IDs (one per slot).
    pub accessories: Vec<String>,
    /// Color variant ID. Empty (configs from older versions) = the animal's original look.
    pub variant: String,
    /// Own slight color deviation (hue degrees, saturation, value), rolled once when the pet is
    /// created. Applied while `Config::color_jitter` is on.
    pub tint: [f32; 3],
}

impl PetConfig {
    /// New pet with a random color variant and tint.
    pub fn new_random(animal: &str, catalog: &crate::Catalog, rng: &mut crate::Rng) -> PetConfig {
        PetConfig {
            animal: animal.into(),
            variant: crate::variant::random_variant(catalog, animal, rng),
            tint: crate::variant::random_tint(rng),
            ..Default::default()
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct SoundCfg {
    pub animal_sounds: bool,
    /// 0.0 to 1.0
    pub volume: f32,
    pub muted: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct MovementCfg {
    pub walk: bool,
    /// Stand/sit/sleep on window edges and the taskbar.
    pub windows_and_taskbar: bool,
    pub climb: bool,
    /// Probability of climbing up at an edge instead of turning around.
    pub climb_chance: f32,
    pub ceiling: bool,
    pub gravity: bool,
    /// Pets that can jump hop onto reachable window edges (and back down).
    pub jump: bool,
    /// Walking speed in sprite pixels per second (multiplied by scale).
    pub walk_speed: f32,
    /// Gravity in sprite pixels per second^2 (multiplied by scale).
    pub gravity_strength: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct BehaviorCfg {
    pub react_typing: bool,
    pub sleep_when_idle: bool,
    pub sleep_after_secs: f32,
    /// Self-play (playing, sitting, looking around).
    pub self_play: bool,
    pub chase_cursor: bool,
    /// Get offended when the toy is taken away.
    pub sulk_on_toy_taken: bool,
    pub interact_pets: bool,
    /// Every species has its own temperament (`[animal.traits]`). Off = all decide alike.
    pub personalities: bool,
    /// Random naps in between (not only when you are away).
    pub naps: bool,
    /// Species actions (grooming, box, single file, hopping tongue, teleport ...).
    pub species_actions: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct MouseCfg {
    pub pet: bool,
    pub feed: bool,
    pub drag_throw: bool,
    pub steal_cursor: bool,
    pub bite: bool,
    /// This many clicks (provocation) in quick succession, then it bites.
    pub bite_after_pokes: u32,
    pub context_menu: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ChaosCfg {
    pub footprints: bool,
    pub footprint_fade_secs: f32,
    pub memes: bool,
    /// Folder with images for "bring memes". Empty = the app's default folder.
    pub meme_folder: String,
    pub notes: bool,
    pub drag_windows: bool,
    /// Claude drags in harmless fake error messages (a prank).
    pub errors: bool,
    /// Minimum gap between two pranks.
    pub prank_cooldown_secs: f32,
}

/// Relative frequencies of self-actions. 0 = never.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Weights {
    pub idle: u32,
    pub walk: u32,
    pub sit: u32,
    pub play: u32,
    pub chase: u32,
    pub prank: u32,
    /// Watch the screen from behind (only on window edge/taskbar, switch self_play).
    pub watch: u32,
    /// Random nap (switch `behavior.naps`).
    pub nap: u32,
    /// Jump onto a reachable edge (switch `movement.jump`, only species that can jump).
    pub jump: u32,
    /// One of the species' own actions (switch `behavior.species_actions`).
    pub special: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct FocusCfg {
    pub default_minutes: u32,
    /// Running Focus Mode until this time (Unix seconds). None = off.
    /// Set by the settings app (START/STOP); the pet process reads it via a file watch.
    pub until_unix: Option<i64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct GiftCfg {
    pub interval_minutes: f32,
    /// Draw weights per rarity.
    pub weights: RarityTable,
    /// Coins for a duplicate item per rarity.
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
            color_jitter: true,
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
        PetConfig { animal: "duck".into(), name: String::new(), accessories: Vec::new(), variant: String::new(), tint: [0.0; 3] }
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
            jump: true,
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
            personalities: true,
            naps: true,
            species_actions: true,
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
            errors: true,
            prank_cooldown_secs: 180.0,
        }
    }
}

impl Default for Weights {
    fn default() -> Self {
        Weights { idle: 30, walk: 40, sit: 15, play: 10, chase: 5, prank: 5, watch: 10, nap: 6, jump: 6, special: 14 }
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
    /// Missing file = defaults. Broken file = Err (caller decides).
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

    /// Clamp values to sensible limits.
    pub fn sanitize(&mut self) {
        // pet limit (user decision, see docs/benchmarks.md)
        self.pets.truncate(MAX_PETS);
        let fin = |v: f32, d: f32| if v.is_finite() { v } else { d };
        for p in &mut self.pets {
            for (t, m) in p.tint.iter_mut().zip(crate::variant::TINT_MAX) {
                *t = fin(*t, 0.0).clamp(-m, m);
            }
        }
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

    /// Volume that should actually be played.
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
        c.pets.push(PetConfig {
            animal: "crab".into(),
            name: "Kurt".into(),
            accessories: vec!["tophat".into()],
            variant: "blue".into(),
            tint: [1.5, -0.02, 0.03],
        });
        c.alarms.push(Alarm { label: "Pause".into(), at_unix: 1_700_000_000, repeat_daily: true, enabled: true });
        let s = c.to_toml();
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(c, back);
    }

    #[test]
    fn missing_fields_use_defaults() {
        let c = Config::from_toml("scale = 4.0\n[mouse]\nbite = false\n").unwrap();
        assert_eq!(c.scale, 4.0);
        assert!(c.behavior.personalities && c.behavior.naps && c.behavior.species_actions);
        assert!(c.movement.jump && c.chaos.errors);
        assert!(!c.mouse.bite);
        assert!(c.mouse.pet);
        assert_eq!(c.weights, Weights::default());
        assert_eq!(c.gifts, GiftCfg::default());
    }

    #[test]
    fn focus_until_roundtrip_and_old_files() {
        // old files without the field: None
        let c = Config::from_toml("[focus]\ndefault_minutes = 30\n").unwrap();
        assert_eq!(c.focus.until_unix, None);
        assert!(!c.to_toml().contains("until_unix"));
        let mut c = Config::default();
        c.focus.until_unix = Some(1_700_000_000);
        let back = Config::from_toml(&c.to_toml()).unwrap();
        assert_eq!(back.focus.until_unix, Some(1_700_000_000));
    }

    #[test]
    fn old_pets_without_variant_load() {
        let c = Config::from_toml("[[pets]]\nanimal = \"cat\"\naccessories = [\"tophat\"]\n").unwrap();
        assert_eq!(c.pets[0].variant, "");
        assert_eq!(c.pets[0].tint, [0.0; 3]);
        assert!(c.color_jitter);
        let c = Config::from_toml("[[pets]]\nanimal = \"cat\"\ntint = [500.0, -9.0, 0.01]\n").unwrap();
        assert_eq!(c.pets[0].tint, [30.0, -0.3, 0.01]);
    }

    #[test]
    fn new_random_pet_rolls_variant_and_tint() {
        let cat = crate::Catalog::builtin();
        let mut rng = crate::Rng::new(3);
        let p = PetConfig::new_random("duck", &cat, &mut rng);
        assert_eq!(p.animal, "duck");
        assert!(cat.animal("duck").unwrap().variants.iter().any(|v| v.id == p.variant));
        assert!(p.tint.iter().any(|t| *t != 0.0));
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
