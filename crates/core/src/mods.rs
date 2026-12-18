//! Mod format: pets, items (accessories, food, toys, decorations), achievements.
//!
//! The built-in default comes from `builtin/builtin.toml`. A mod is a
//! subfolder of the mods folder with `mod.toml` (same format) and optionally
//! `lang/<code>.toml`. The same ID in a mod overrides the default.
//! Paths in a mod are relative to its folder (`base_dir`); for the
//! default, relative to the app's asset folder (`base_dir == None`).

use crate::collect::StatKind;
use crate::traits::Traits;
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

    /// i18n key, e.g. "rarity.epic"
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

/// Where an accessory sits.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Slot {
    Head,
    Eyes,
    Neck,
    Body,
}

/// Anchor points (pixels in the 32x32 frame) for accessories.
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

/// View of an animation. The side view is drawn facing right (the app mirrors it for left),
/// the back view shows the pet from behind (looking at the screen).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum View {
    #[default]
    Front,
    Side,
    Back,
}

/// One animation = one row in the sprite sheet.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct AnimDef {
    pub row: u32,
    pub frames: u32,
    pub fps: f32,
    #[serde(rename = "loop")]
    pub looped: bool,
    /// View (front, side, back). Determines which accessory variant is drawn.
    pub view: View,
    /// Per frame. Shorter than `frames` = the last entry continues to apply;
    /// empty = the pet's `default_anchors`.
    pub anchors: Vec<Anchors>,
    /// Frames in which a foot lands (walk/run): footprint and particles exactly then.
    /// Empty = footprints by walked distance (`footprint.spacing`).
    pub contact: Vec<u32>,
}

impl Default for AnimDef {
    fn default() -> Self {
        AnimDef { row: 0, frames: 1, fps: 6.0, looped: true, view: View::Front, anchors: Vec::new(), contact: Vec::new() }
    }
}

impl AnimDef {
    /// Frame index for a runtime in seconds.
    pub fn frame_at(&self, t: f32) -> u32 {
        let n = self.frames.max(1);
        let f = (t.max(0.0) * self.fps.max(0.0)) as u32;
        if self.looped { f % n } else { f.min(n - 1) }
    }
}

/// Default layout of the sprite sheets: (name, row, frames, fps, loop).
/// If an animation is missing in a pet definition, it is filled in from this (view then front).
/// Only append new animations so existing rows stay valid.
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
    ("watch", 16, 8, 2.0, true),
    // Pastimes (self-play variants)
    ("read", 17, 8, 3.0, true),
    ("bounce", 18, 4, 8.0, true),
    ("juggle", 19, 6, 8.0, true),
    ("sneeze", 20, 6, 6.0, false),
    // Species actions, jump, hop (personalities)
    ("groom", 21, 6, 4.0, true),
    ("knead", 22, 4, 4.0, true),
    ("swat", 23, 4, 8.0, false),
    ("box", 24, 4, 2.0, true),
    ("belly", 25, 4, 3.0, true),
    ("splash", 26, 4, 8.0, true),
    ("slide", 27, 2, 6.0, true),
    ("cuddle", 28, 4, 3.0, true),
    ("hop", 29, 6, 8.0, true),
    ("tongue", 30, 8, 6.0, false),
    ("dig", 31, 6, 4.0, false),
    ("shell", 32, 4, 8.0, true),
    ("beam_out", 33, 6, 10.0, false),
    ("beam_in", 34, 6, 10.0, false),
    ("tractor", 35, 4, 8.0, true),
    ("think", 36, 6, 3.0, true),
    ("drip", 37, 4, 4.0, false),
    ("jump", 38, 2, 8.0, true),
];

/// How the footprint trail is laid.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "lowercase")]
pub enum FootMode {
    /// Single footprints at distance `spacing`.
    #[default]
    Step,
    /// Continuous trail: a tile every `spacing` px, laid end to end (spacing = tile width).
    Trail,
}

/// Upper limits for numbers from mod files (see `AnimalDef::sanitize`).
pub const MAX_FRAME_SIZE: u32 = 256;
pub const MAX_FRAMES: u32 = 64;
pub const MAX_ROWS: u32 = 256;
pub const MAX_VARIANTS: usize = 16;
pub const MAX_PARTICLES_PER_STEP: u32 = 16;
/// Color variants per pet and colors per variant (palette of a sheet has at most 256 entries).
pub const MAX_COLOR_VARIANTS: usize = 32;
pub const MAX_VARIANT_COLORS: usize = 256;

/// Color variant of a pet: palette swap of the sheet (see `variant::Recolor`).
/// The first variant of a pet is its original look.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ColorVariant {
    pub id: String,
    /// Empty = "variant.<animal>.<id>"
    pub name_key: String,
    /// Source color -> target color ("#rrggbb"). Applies to the sheet, the footprint sprites and the
    /// particle colors. Colors not listed (eyes, cheeks, props ...) stay as they are.
    pub colors: BTreeMap<String, String>,
}

/// Footprint trail of a pet. Sprite drawn facing right (the app mirrors it for left), x-center on the
/// pet position.
///
/// - Without `variants` (old mods): `sprite` is a whole footprint, bottom edge on the floor.
/// - With `variants` (built-in): one single, flat foot per variant (2-4 px tall, floor seen from
///   the front at an angle). The app places it directly on the edge, alternates left/right foot (right =
///   vertically mirrored, one row closer) and varies opacity, offset, cropping and smears.
///   For `trail` the variants are tiles (width = `spacing`) sorted by thickness; the app
///   switches between neighbors so the thickness varies smoothly.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct FootprintDef {
    pub sprite: String,
    pub variants: Vec<String>,
    pub mode: FootMode,
    /// Spacing in sprite pixels (scaled with the size). With contact frames (`AnimDef::contact`)
    /// only used for `trail`.
    pub spacing: f32,
    /// Particles when a foot lands and on landing. Missing = none.
    pub particles: Option<ParticleDef>,
}

impl Default for FootprintDef {
    fn default() -> Self {
        FootprintDef {
            sprite: "items/footprint.png".into(),
            variants: Vec::new(),
            mode: FootMode::Step,
            spacing: 10.0,
            particles: None,
        }
    }
}

impl FootprintDef {
    /// Sprites from which a footprint is chosen (variants, otherwise `sprite`).
    pub fn sprites(&self) -> &[String] {
        if self.variants.is_empty() { std::slice::from_ref(&self.sprite) } else { &self.variants }
    }
}

/// Particle kind (determines trajectory, lingering, glow).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "lowercase")]
pub enum ParticleKind {
    /// Water drops: splash up, fall fast, linger briefly.
    #[default]
    Drop,
    /// Mud: heavier, flatter, lingers longer.
    Mud,
    /// Dust: light, drifts backwards, fades in the air.
    Dust,
    /// Sand: small grains, fall and linger briefly.
    Sand,
    /// Slime drops: viscous, linger the longest.
    Slime,
    /// Sparks: glow, almost no gravity, go out without lingering.
    Spark,
    /// Crumbs: small chunks, linger briefly.
    Crumb,
}

/// Particles of a footprint trail. Colors as "#rrggbb" or "#rrggbbaa".
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ParticleDef {
    pub kind: ParticleKind,
    pub colors: Vec<String>,
    /// Particles per step (walking about this many, running a bit more, landing three times as many).
    pub count: u32,
}

impl Default for ParticleDef {
    fn default() -> Self {
        ParticleDef { kind: ParticleKind::Drop, colors: Vec::new(), count: 4 }
    }
}

/// "#rrggbb" or "#rrggbbaa" to [r, g, b, a].
pub fn parse_color(s: &str) -> Option<[u8; 4]> {
    let h = s.strip_prefix('#')?;
    if !(h.len() == 6 || h.len() == 8) || !h.is_ascii() {
        return None;
    }
    let b = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some([b(0)?, b(2)?, b(4)?, if h.len() == 8 { b(6)? } else { 255 }])
}

/// Animations appended after the original layout and their fallback, if a
/// pet definition doesn't name them (old mods don't have the row in the sheet).
pub const LATE_ANIMS: &[(&str, &str)] = &[
    ("watch", "sit"),
    ("read", "play"),
    ("bounce", "play"),
    ("juggle", "play"),
    ("sneeze", "play"),
    ("groom", "sit"),
    ("knead", "sit"),
    ("swat", "bite"),
    ("box", "sit"),
    ("belly", "happy"),
    ("splash", "happy"),
    ("slide", "walk"),
    ("cuddle", "happy"),
    ("hop", "walk"),
    ("tongue", "eat"),
    ("dig", "sit"),
    ("shell", "carry"),
    ("beam_out", "idle"),
    ("beam_in", "idle"),
    ("tractor", "play"),
    ("think", "look"),
    ("drip", "ceiling"),
    ("jump", "fall"),
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct AnimalDef {
    pub id: String,
    /// Empty = "animal.<id>"
    pub name_key: String,
    pub sheet: String,
    pub frame_size: u32,
    /// Factor on the walking speed.
    pub speed: f32,
    pub default_anchors: Anchors,
    pub anims: BTreeMap<String, AnimDef>,
    /// Event ("happy", "angry", ...) -> sound files (one is chosen at random).
    pub sounds: BTreeMap<String, Vec<String>>,
    /// Footprint trail. Missing = generic `items/footprint.png`.
    pub footprint: FootprintDef,
    /// Color variants (`[[animal.variant]]`). Empty = only the colors of the sheet.
    #[serde(rename = "variant")]
    pub variants: Vec<ColorVariant>,
    /// Personality and abilities (`[animal.traits]`). Missing = defaults (no jumping, climbing as before).
    pub traits: Traits,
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
            footprint: FootprintDef::default(),
            variants: Vec::new(),
            traits: Traits::default(),
            base_dir: None,
        }
    }
}

impl AnimalDef {
    /// Animation by name, fallback "idle".
    pub fn anim(&self, name: &str) -> Option<&AnimDef> {
        self.anims.get(name).or_else(|| self.anims.get("idle"))
    }

    /// Anchor point for a slot in an animation/frame.
    pub fn anchor(&self, anim: &str, frame: u32, slot: Slot) -> Option<[i8; 2]> {
        let a = self.anim(anim)?;
        a.anchors
            .get((frame as usize).min(a.anchors.len().saturating_sub(1)))
            .and_then(|f| f.get(slot))
            .or_else(|| self.default_anchors.get(slot))
    }

    /// Color variant by ID, fallback: the first one (original look). `None` without variants.
    pub fn variant(&self, id: &str) -> Option<&ColorVariant> {
        self.variants.iter().find(|v| v.id == id).or(self.variants.first())
    }

    /// View of an animation (fallback like `anim`).
    pub fn view(&self, anim: &str) -> View {
        self.anim(anim).map(|a| a.view).unwrap_or_default()
    }

    /// Clamp numbers from mod files to safe limits (no division by 0, no huge
    /// loops/allocations, no NaN). Called after every load.
    fn sanitize(&mut self) {
        let fin = |v: f32, d: f32, lo: f32, hi: f32| if v.is_finite() { v.clamp(lo, hi) } else { d };
        self.frame_size = self.frame_size.clamp(1, MAX_FRAME_SIZE);
        self.speed = fin(self.speed, 1.0, 0.1, 5.0);
        for a in self.anims.values_mut() {
            a.row = a.row.min(MAX_ROWS);
            a.frames = a.frames.clamp(1, MAX_FRAMES);
            a.fps = fin(a.fps, 6.0, 0.0, 60.0);
            a.anchors.truncate(MAX_FRAMES as usize);
            let n = a.frames;
            a.contact.retain(|&c| c < n);
            a.contact.sort_unstable();
            a.contact.dedup();
        }
        let fp = &mut self.footprint;
        fp.spacing = fin(fp.spacing, 10.0, 1.0, 256.0);
        fp.variants.truncate(MAX_VARIANTS);
        if let Some(p) = &mut fp.particles {
            p.count = p.count.clamp(1, MAX_PARTICLES_PER_STEP);
            p.colors.truncate(MAX_VARIANTS);
        }
        for list in self.sounds.values_mut() {
            list.truncate(MAX_VARIANTS);
        }
        self.traits.sanitize();
        self.variants.retain(|v| !v.id.is_empty());
        self.variants.truncate(MAX_COLOR_VARIANTS);
        for v in &mut self.variants {
            while v.colors.len() > MAX_VARIANT_COLORS {
                v.colors.pop_last();
            }
        }
    }

    fn fill_standard(&mut self) {
        self.sanitize();
        if self.name_key.is_empty() {
            self.name_key = format!("animal.{}", self.id);
        }
        for v in &mut self.variants {
            if v.name_key.is_empty() {
                v.name_key = format!("variant.{}.{}", self.id, v.id);
            }
        }
        // Later-appended animations: if missing, an old sheet (without this row) uses
        // the fallback animation instead of an empty row.
        for &(name, substitute) in LATE_ANIMS {
            if !self.anims.contains_key(name)
                && let Some(a) = self.anims.get(substitute).cloned()
            {
                self.anims.insert(name.to_string(), a);
            }
        }
        for &(name, row, frames, fps, looped) in STANDARD_ANIMS {
            self.anims.entry(name.to_string()).or_insert(AnimDef {
                row,
                frames,
                fps,
                looped,
                view: View::Front,
                anchors: Vec::new(),
                contact: Vec::new(),
            });
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    /// Skin/accessory (hat, glasses ...). Gifts only.
    #[default]
    Accessory,
    Food,
    Toy,
    Decor,
}

/// Accessory variant for a view. Empty `sprite` = invisible in this view
/// (e.g. glasses from behind).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ViewSprite {
    pub sprite: String,
    pub pivot: [i8; 2],
    /// Draw behind the pet (e.g. cape from the side).
    pub behind: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ItemDef {
    pub id: String,
    pub kind: ItemKind,
    /// Required for accessories.
    pub slot: Option<Slot>,
    pub rarity: Rarity,
    pub sprite: String,
    /// Point in the item sprite that is placed on the pet's anchor.
    pub pivot: [i8; 2],
    /// Draw behind the pet in the front view (e.g. aura).
    pub behind: bool,
    /// Side view (facing right). Missing = front sprite.
    pub side: Option<ViewSprite>,
    /// Back view. Missing = front sprite.
    pub back: Option<ViewSprite>,
    /// Shop price. Accessories never have a price.
    pub price: Option<u32>,
    /// Can be drawn from gifts. Default: accessories only.
    pub gift: Option<bool>,
    /// Empty = "item.<id>"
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

    /// Sprite for a view: (path, pivot, behind the pet). `None` = invisible in this
    /// view. If the variant is missing, the front sprite applies.
    pub fn view_sprite(&self, view: View) -> Option<(&str, [i8; 2], bool)> {
        let v = match view {
            View::Front => None,
            View::Side => self.side.as_ref(),
            View::Back => self.back.as_ref(),
        };
        let (s, p, b) = match v {
            Some(v) => (v.sprite.as_str(), v.pivot, v.behind),
            None => (self.sprite.as_str(), self.pivot, self.behind),
        };
        (!s.is_empty()).then_some((s, p, b))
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

/// Everything that describes pets/items/achievements.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    pub animals: Vec<AnimalDef>,
    pub items: Vec<ItemDef>,
    pub achievements: Vec<AchievementDef>,
}

impl Catalog {
    pub fn builtin() -> Catalog {
        let f: ModFile = toml::from_str(BUILTIN).expect("builtin.toml is broken");
        let mut c = Catalog::default();
        c.merge(f, None);
        c
    }

    /// Default + all mods from `mods_dir` (subfolders with mod.toml, alphabetical).
    /// Broken mods are skipped and reported as a warning.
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

    /// Merge a mod from TOML text (for tests and embedded mods).
    pub fn merge_str(&mut self, s: &str, base_dir: Option<&Path>) -> Result<Vec<String>, Error> {
        let f: ModFile = toml::from_str(s).map_err(|e| Error::Parse(e.to_string()))?;
        Ok(self.merge(f, base_dir))
    }

    fn merge(&mut self, f: ModFile, base: Option<&Path>) -> Vec<String> {
        let mut warn = Vec::new();
        for mut a in f.animal {
            if a.id.is_empty() {
                warn.push("Pet without id ignored".into());
                continue;
            }
            a.base_dir = base.map(Path::to_path_buf);
            a.fill_standard();
            upsert(&mut self.animals, a, |x| &x.id);
        }
        for mut it in f.item {
            if it.id.is_empty() {
                warn.push("Item without id ignored".into());
                continue;
            }
            if it.kind == ItemKind::Accessory {
                if it.slot.is_none() {
                    warn.push(format!("Accessory {} without slot ignored", it.id));
                    continue;
                }
                // Skins are only available via gifts.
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

/// Subfolders of a mods folder, alphabetical (deterministic order).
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
        for id in ["alien", "duck", "crab", "claude", "cat", "garfield", "frog", "penguin", "slime"] {
            let a = c.animal(id).unwrap_or_else(|| panic!("{id} missing"));
            for &(name, ..) in STANDARD_ANIMS {
                assert!(a.anims.contains_key(name), "{id} lacks {name}");
            }
            assert!(a.default_anchors.head.is_some(), "{id} lacks head anchor");
        }
        assert_eq!(c.animals.len(), 9);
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
            assert!(c.items.iter().any(|i| i.in_gifts() && i.rarity == r), "no gifts with {r:?}");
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
        assert_eq!(c.animals.len(), 10);
        assert_eq!(c.animal("dragon").unwrap().anchor("unknown_anim", 0, Slot::Head), Some([16, 2]));
        assert_eq!(c.item("cheat_hat").unwrap().price, None);
        assert!(c.item("noslot").is_none());
    }

    #[test]
    fn builtin_views_and_watch() {
        let c = Catalog::builtin();
        for a in &c.animals {
            assert_eq!(a.view("idle"), View::Front, "{}", a.id);
            // The crab walks sideways in front view (user decision)
            let want = if a.id == "crab" { View::Front } else { View::Side };
            for side in ["walk", "run", "fall", "climb", "ceiling", "carry"] {
                assert_eq!(a.view(side), want, "{} {side}", a.id);
            }
            let w = &a.anims["watch"];
            assert_eq!(w.view, View::Back);
            assert_eq!(w.row, 16);
            assert_eq!(w.anchors.len() as u32, w.frames);
            assert!(!a.footprint.sprite.is_empty());
            // Footprints: at least 3 variants, particles, contact frames for walk/run
            assert!(a.footprint.variants.len() >= 3, "{}", a.id);
            let p = a.footprint.particles.as_ref().unwrap_or_else(|| panic!("{} lacks particles", a.id));
            assert!(p.count > 0 && !p.colors.is_empty() && p.colors.iter().all(|c| parse_color(c).is_some()), "{}", a.id);
            for m in ["walk", "run"] {
                let an = &a.anims[m];
                assert!(!an.contact.is_empty() && an.contact.iter().all(|&f| f < an.frames), "{} {m}", a.id);
            }
        }
        assert_eq!(c.animal("alien").unwrap().footprint.particles.as_ref().unwrap().kind, ParticleKind::Spark);
        assert_eq!(c.animal("slime").unwrap().footprint.mode, FootMode::Trail);
        assert_eq!(c.animal("cat").unwrap().footprint.mode, FootMode::Step);
    }

    #[test]
    fn builtin_pastimes() {
        let c = Catalog::builtin();
        for a in &c.animals {
            for (name, row) in [("read", 17), ("bounce", 18), ("juggle", 19), ("sneeze", 20)] {
                let an = &a.anims[name];
                assert_eq!(an.row, row, "{} {name}", a.id);
                assert_eq!(an.view, View::Front, "{} {name}", a.id);
                assert_eq!(an.anchors.len() as u32, an.frames, "{} {name}", a.id);
            }
            assert!(!a.anims["sneeze"].looped, "{}", a.id);
        }
    }

    #[test]
    fn accessory_views() {
        let c = Catalog::builtin();
        for it in c.items.iter().filter(|i| i.kind == ItemKind::Accessory) {
            assert!(it.side.is_some() && it.back.is_some(), "{} lacks side/back", it.id);
            assert!(it.view_sprite(View::Front).is_some());
        }
        let g = c.item("nerd_glasses").unwrap();
        assert!(g.view_sprite(View::Back).is_none());
        assert_eq!(g.view_sprite(View::Side).unwrap().0, "accessories/nerd_glasses_side.png");
        assert!(c.item("rainbow_aura").unwrap().view_sprite(View::Front).unwrap().2);
        assert!(c.item("cape").unwrap().view_sprite(View::Side).unwrap().2);
    }

    #[test]
    fn old_mods_stay_valid() {
        let mut c = Catalog::builtin();
        c.merge_str(
            r#"
[[animal]]
id = "old"
sheet = "old.png"
[animal.anims.sit]
row = 3
frames = 2
fps = 2.0
[animal.anims.play]
row = 13
frames = 3
fps = 5.0

[[item]]
id = "plain_hat"
slot = "head"
sprite = "hat.png"
pivot = [4, 7]
"#,
            None,
        )
        .unwrap();
        let a = c.animal("old").unwrap();
        // old sheets have no watch row: fallback = sit
        assert_eq!(a.anims["watch"], a.anims["sit"]);
        // ... and no pastime rows: fallback = play
        for name in ["read", "bounce", "juggle", "sneeze"] {
            assert_eq!(a.anims[name], a.anims["play"], "{name}");
        }
        assert_eq!(a.view("walk"), View::Front);
        assert_eq!(a.footprint, FootprintDef::default());
        assert_eq!(a.footprint.sprites(), &["items/footprint.png".to_string()]);
        assert!(a.anims["walk"].contact.is_empty());
        let h = c.item("plain_hat").unwrap();
        for v in [View::Front, View::Side, View::Back] {
            assert_eq!(h.view_sprite(v), Some(("hat.png", [4, 7], false)));
        }
    }

    #[test]
    fn mod_numbers_are_clamped() {
        let mut c = Catalog::builtin();
        c.merge_str(
            r##"
[[animal]]
id = "evil"
sheet = "e.png"
frame_size = 0
speed = 1e30
footprint = { sprite = "a.png", spacing = 0.0, particles = { kind = "dust", colors = ["#ffffff"], count = 4294967295 } }
[animal.anims.walk]
row = 4000000000
frames = 0
fps = -5.0
contact = [7, 0, 0, 99]
"##,
            None,
        )
        .unwrap();
        let a = c.animal("evil").unwrap();
        assert_eq!(a.frame_size, 1);
        assert_eq!(a.speed, 5.0);
        assert_eq!(a.footprint.spacing, 1.0);
        assert_eq!(a.footprint.particles.as_ref().unwrap().count, MAX_PARTICLES_PER_STEP);
        let w = &a.anims["walk"];
        assert_eq!((w.row, w.frames, w.fps), (MAX_ROWS, 1, 0.0));
        assert_eq!(w.contact, vec![0]);
    }

    #[test]
    fn colors_and_new_footprint_format() {
        assert_eq!(parse_color("#a0b1c2"), Some([0xa0, 0xb1, 0xc2, 255]));
        assert_eq!(parse_color("#a0b1c280"), Some([0xa0, 0xb1, 0xc2, 0x80]));
        assert_eq!(parse_color("a0b1c2"), None);
        assert_eq!(parse_color("#zzzzzz"), None);
        let mut c = Catalog::builtin();
        c.merge_str(
            r##"
[[animal]]
id = "neu"
sheet = "neu.png"
footprint = { sprite = "a.png", variants = ["a.png", "b.png"], mode = "step", spacing = 9.0, particles = { kind = "dust", colors = ["#ffffff"], count = 3 } }
[animal.anims.walk]
row = 1
frames = 4
contact = [0, 2]
"##,
            None,
        )
        .unwrap();
        let a = c.animal("neu").unwrap();
        assert_eq!(a.footprint.sprites().len(), 2);
        assert_eq!(a.footprint.particles.as_ref().unwrap().kind, ParticleKind::Dust);
        assert_eq!(a.anims["walk"].contact, vec![0, 2]);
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
