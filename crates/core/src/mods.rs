//! Mod-Format: Tiere, Items (Accessoires, Futter, Spielzeug, Deko), Achievements.
//!
//! Eingebauter Standard kommt aus `builtin/builtin.toml`. Ein Mod ist ein
//! Unterordner im Mod-Ordner mit `mod.toml` (gleiches Format) und optional
//! `lang/<code>.toml`. Gleiche ID in einem Mod ueberschreibt den Standard.
//! Pfade in einem Mod sind relativ zu dessen Ordner (`base_dir`), beim
//! Standard relativ zum Asset-Ordner der App (`base_dir == None`).

use crate::collect::StatKind;
use crate::{Error, load_toml};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const BUILTIN: &str = include_str!("../builtin/builtin.toml");

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[serde(rename_all = "lowercase")]
pub enum Rarity {
    #[default]
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
    Exotic,
}

impl Rarity {
    pub const ALL: [Rarity; 6] =
        [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary, Rarity::Exotic];

    /// i18n-Schluessel, z. B. "rarity.epic"
    pub fn key(self) -> &'static str {
        match self {
            Rarity::Common => "rarity.common",
            Rarity::Uncommon => "rarity.uncommon",
            Rarity::Rare => "rarity.rare",
            Rarity::Epic => "rarity.epic",
            Rarity::Legendary => "rarity.legendary",
            Rarity::Exotic => "rarity.exotic",
        }
    }
}

/// Wo ein Accessoire sitzt.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Slot {
    Head,
    Eyes,
    Neck,
    Body,
}

/// Ankerpunkte (Pixel im 32x32-Frame) fuer Accessoires.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Anchors {
    pub head: Option<[i8; 2]>,
    pub eyes: Option<[i8; 2]>,
    pub neck: Option<[i8; 2]>,
    pub body: Option<[i8; 2]>,
}

impl Anchors {
    pub fn get(&self, slot: Slot) -> Option<[i8; 2]> {
        match slot {
            Slot::Head => self.head,
            Slot::Eyes => self.eyes,
            Slot::Neck => self.neck,
            Slot::Body => self.body,
        }
    }
}

/// Eine Animation = eine Zeile im Sprite-Sheet.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct AnimDef {
    pub row: u32,
    pub frames: u32,
    pub fps: f32,
    #[serde(rename = "loop")]
    pub looped: bool,
    /// Pro Frame. Kuerzer als `frames` = letzter Eintrag gilt weiter,
    /// leer = `default_anchors` des Tiers.
    pub anchors: Vec<Anchors>,
}

impl Default for AnimDef {
    fn default() -> Self {
        AnimDef { row: 0, frames: 1, fps: 6.0, looped: true, anchors: Vec::new() }
    }
}

impl AnimDef {
    /// Frame-Index zu einer Laufzeit in Sekunden.
    pub fn frame_at(&self, t: f32) -> u32 {
        let n = self.frames.max(1);
        let f = (t.max(0.0) * self.fps.max(0.0)) as u32;
        if self.looped { f % n } else { f.min(n - 1) }
    }
}

/// Standard-Layout der Sprite-Sheets: (Name, Zeile, Frames, fps, loop).
/// Fehlt eine Animation in einer Tier-Definition, wird sie hiermit ergaenzt.
pub const STANDARD_ANIMS: &[(&str, u32, u32, f32, bool)] = &[
    ("idle", 0, 4, 4.0, true),
    ("walk", 1, 4, 8.0, true),
    ("run", 2, 4, 12.0, true),
    ("sit", 3, 2, 2.0, true),
    ("sleep", 4, 2, 1.5, true),
    ("fall", 5, 2, 8.0, true),
    ("held", 6, 2, 6.0, true),
    ("climb", 7, 4, 8.0, true),
    ("ceiling", 8, 4, 8.0, true),
    ("eat", 9, 4, 6.0, false),
    ("happy", 10, 4, 8.0, true),
    ("angry", 11, 2, 6.0, true),
    ("bite", 12, 3, 10.0, false),
    ("play", 13, 4, 8.0, true),
    ("carry", 14, 4, 8.0, true),
    ("look", 15, 2, 3.0, true),
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct AnimalDef {
    pub id: String,
    /// Leer = "animal.<id>"
    pub name_key: String,
    pub sheet: String,
    pub frame_size: u32,
    /// Faktor auf die Laufgeschwindigkeit.
    pub speed: f32,
    pub default_anchors: Anchors,
    pub anims: BTreeMap<String, AnimDef>,
    /// Ereignis ("happy", "angry", ...) -> Sounddateien (eine wird zufaellig gewaehlt).
    pub sounds: BTreeMap<String, Vec<String>>,
    #[serde(skip)]
    pub base_dir: Option<PathBuf>,
}

impl Default for AnimalDef {
    fn default() -> Self {
        AnimalDef {
            id: String::new(),
            name_key: String::new(),
            sheet: String::new(),
            frame_size: 32,
            speed: 1.0,
            default_anchors: Anchors::default(),
            anims: BTreeMap::new(),
            sounds: BTreeMap::new(),
            base_dir: None,
        }
    }
}

impl AnimalDef {
    /// Animation nach Name, Fallback "idle".
    pub fn anim(&self, name: &str) -> Option<&AnimDef> {
        self.anims.get(name).or_else(|| self.anims.get("idle"))
    }

    /// Ankerpunkt fuer Slot in Animation/Frame.
    pub fn anchor(&self, anim: &str, frame: u32, slot: Slot) -> Option<[i8; 2]> {
        let a = self.anim(anim)?;
        a.anchors
            .get((frame as usize).min(a.anchors.len().saturating_sub(1)))
            .and_then(|f| f.get(slot))
            .or_else(|| self.default_anchors.get(slot))
    }

    fn fill_standard(&mut self) {
        if self.name_key.is_empty() {
            self.name_key = format!("animal.{}", self.id);
        }
        for &(name, row, frames, fps, looped) in STANDARD_ANIMS {
            self.anims
                .entry(name.to_string())
                .or_insert(AnimDef { row, frames, fps, looped, anchors: Vec::new() });
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    /// Skin/Accessoire (Hut, Brille ...). Nur ueber Geschenke.
    #[default]
    Accessory,
    Food,
    Toy,
    Decor,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ItemDef {
    pub id: String,
    pub kind: ItemKind,
    /// Pflicht bei Accessoires.
    pub slot: Option<Slot>,
    pub rarity: Rarity,
    pub sprite: String,
    /// Punkt im Item-Sprite, der auf den Anker des Tiers gelegt wird.
    pub pivot: [i8; 2],
    /// Shop-Preis. Accessoires haben nie einen Preis.
    pub price: Option<u32>,
    /// In Geschenken ziehbar. Default: nur Accessoires.
    pub gift: Option<bool>,
    /// Leer = "item.<id>"
    pub name_key: String,
    #[serde(skip)]
    pub base_dir: Option<PathBuf>,
}

impl ItemDef {
    pub fn in_gifts(&self) -> bool {
        self.gift.unwrap_or(self.kind == ItemKind::Accessory)
    }

    pub fn buyable(&self) -> bool {
        self.kind != ItemKind::Accessory && self.price.is_some()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AchievementDef {
    pub id: String,
    pub stat: StatKind,
    pub threshold: u64,
    #[serde(default)]
    pub name_key: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ModFile {
    animal: Vec<AnimalDef>,
    item: Vec<ItemDef>,
    achievement: Vec<AchievementDef>,
}

/// Alles, was Tiere/Items/Achievements beschreibt.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    pub animals: Vec<AnimalDef>,
    pub items: Vec<ItemDef>,
    pub achievements: Vec<AchievementDef>,
}

impl Catalog {
    pub fn builtin() -> Catalog {
        let f: ModFile = toml::from_str(BUILTIN).expect("builtin.toml ist kaputt");
        let mut c = Catalog::default();
        c.merge(f, None);
        c
    }

    /// Standard + alle Mods aus `mods_dir` (Unterordner mit mod.toml, alphabetisch).
    /// Kaputte Mods werden uebersprungen und als Warnung gemeldet.
    pub fn load(mods_dir: Option<&Path>) -> (Catalog, Vec<String>) {
        let mut c = Catalog::builtin();
        let mut warnings = Vec::new();
        for dir in mod_dirs(mods_dir) {
            match load_toml::<ModFile>(&dir.join("mod.toml")) {
                Ok(f) => warnings.extend(c.merge(f, Some(&dir))),
                Err(e) => warnings.push(e.to_string()),
            }
        }
        (c, warnings)
    }

    /// Mod aus TOML-Text einmischen (fuer Tests und eingebettete Mods).
    pub fn merge_str(&mut self, s: &str, base_dir: Option<&Path>) -> Result<Vec<String>, Error> {
        let f: ModFile = toml::from_str(s).map_err(|e| Error::Parse(e.to_string()))?;
        Ok(self.merge(f, base_dir))
    }

    fn merge(&mut self, f: ModFile, base: Option<&Path>) -> Vec<String> {
        let mut warn = Vec::new();
        for mut a in f.animal {
            if a.id.is_empty() {
                warn.push("Tier ohne id ignoriert".into());
                continue;
            }
            a.base_dir = base.map(Path::to_path_buf);
            a.fill_standard();
            upsert(&mut self.animals, a, |x| &x.id);
        }
        for mut it in f.item {
            if it.id.is_empty() {
                warn.push("Item ohne id ignoriert".into());
                continue;
            }
            if it.kind == ItemKind::Accessory {
                if it.slot.is_none() {
                    warn.push(format!("Accessoire {} ohne slot ignoriert", it.id));
                    continue;
                }
                // Skins gibt es nur ueber Geschenke.
                it.price = None;
            }
            if it.name_key.is_empty() {
                it.name_key = format!("item.{}", it.id);
            }
            it.base_dir = base.map(Path::to_path_buf);
            upsert(&mut self.items, it, |x| &x.id);
        }
        for mut ac in f.achievement {
            if ac.name_key.is_empty() {
                ac.name_key = format!("ach.{}", ac.id);
            }
            upsert(&mut self.achievements, ac, |x| &x.id);
        }
        warn
    }

    pub fn animal(&self, id: &str) -> Option<&AnimalDef> {
        self.animals.iter().find(|a| a.id == id)
    }

    pub fn item(&self, id: &str) -> Option<&ItemDef> {
        self.items.iter().find(|i| i.id == id)
    }

    pub fn shop(&self) -> impl Iterator<Item = &ItemDef> {
        self.items.iter().filter(|i| i.buyable())
    }
}

fn upsert<T>(v: &mut Vec<T>, x: T, id: impl Fn(&T) -> &String) {
    match v.iter().position(|e| id(e) == id(&x)) {
        Some(i) => v[i] = x,
        None => v.push(x),
    }
}

/// Unterordner eines Mod-Ordners, alphabetisch (deterministische Reihenfolge).
pub(crate) fn mod_dirs(mods_dir: Option<&Path>) -> Vec<PathBuf> {
    let Some(dir) = mods_dir else { return Vec::new() };
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect();
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_has_all_animals() {
        let c = Catalog::builtin();
        for id in ["alien", "duck", "crab", "claude", "cat", "frog", "penguin", "slime"] {
            let a = c.animal(id).unwrap_or_else(|| panic!("{id} fehlt"));
            for &(name, ..) in STANDARD_ANIMS {
                assert!(a.anims.contains_key(name), "{id} ohne {name}");
            }
            assert!(a.default_anchors.head.is_some(), "{id} ohne Kopf-Anker");
        }
        assert_eq!(c.animals.len(), 8);
    }

    #[test]
    fn builtin_items_valid() {
        let c = Catalog::builtin();
        for it in &c.items {
            if it.kind == ItemKind::Accessory {
                assert!(it.slot.is_some());
                assert!(!it.buyable());
                assert!(it.in_gifts());
            }
        }
        assert!(c.shop().any(|i| i.id == "snowglobe"));
        for r in Rarity::ALL {
            assert!(c.items.iter().any(|i| i.in_gifts() && i.rarity == r), "keine Geschenke mit {r:?}");
        }
    }

    #[test]
    fn mod_overrides_and_adds() {
        let mut c = Catalog::builtin();
        let w = c
            .merge_str(
                r#"
[[animal]]
id = "duck"
sheet = "my_duck.png"
[animal.anims.walk]
row = 3
frames = 6
fps = 10.0
anchors = [{ head = [10, 4] }, { head = [11, 4] }]

[[animal]]
id = "dragon"
sheet = "dragon.png"
default_anchors = { head = [16, 2] }

[[item]]
id = "cheat_hat"
slot = "head"
rarity = "exotic"
price = 1

[[item]]
id = "noslot"
"#,
                Some(Path::new("mods/x")),
            )
            .unwrap();
        assert_eq!(w.len(), 1);
        let d = c.animal("duck").unwrap();
        assert_eq!(d.sheet, "my_duck.png");
        assert_eq!(d.anims["walk"].frames, 6);
        assert_eq!(d.anchor("walk", 0, Slot::Head), Some([10, 4]));
        assert_eq!(d.anchor("walk", 5, Slot::Head), Some([11, 4]));
        assert_eq!(d.anchor("walk", 0, Slot::Eyes), d.default_anchors.eyes);
        assert_eq!(c.animals.len(), 9);
        assert_eq!(c.animal("dragon").unwrap().anchor("unknown_anim", 0, Slot::Head), Some([16, 2]));
        assert_eq!(c.item("cheat_hat").unwrap().price, None);
        assert!(c.item("noslot").is_none());
    }

    #[test]
    fn frame_at() {
        let a = AnimDef { frames: 4, fps: 10.0, looped: true, ..Default::default() };
        assert_eq!(a.frame_at(0.0), 0);
        assert_eq!(a.frame_at(0.45), 0);
        assert_eq!(a.frame_at(0.55), 1);
        let b = AnimDef { frames: 3, fps: 10.0, looped: false, ..Default::default() };
        assert_eq!(b.frame_at(5.0), 2);
    }
}
