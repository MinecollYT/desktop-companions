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

/// Ansicht einer Animation. Seitenansicht ist nach rechts gezeichnet (links spiegelt die App),
/// Rueckansicht zeigt das Tier von hinten (schaut auf den Bildschirm).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum View {
    #[default]
    Front,
    Side,
    Back,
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
    /// Ansicht (front, side, back). Bestimmt, welche Accessoire-Variante gezeichnet wird.
    pub view: View,
    /// Pro Frame. Kuerzer als `frames` = letzter Eintrag gilt weiter,
    /// leer = `default_anchors` des Tiers.
    pub anchors: Vec<Anchors>,
    /// Frames, in denen ein Fuss aufsetzt (walk/run): Fussabdruck und Partikel genau dann.
    /// Leer = Abdruecke nach Laufstrecke (`footprint.spacing`).
    pub contact: Vec<u32>,
}

impl Default for AnimDef {
    fn default() -> Self {
        AnimDef { row: 0, frames: 1, fps: 6.0, looped: true, view: View::Front, anchors: Vec::new(), contact: Vec::new() }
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
/// Fehlt eine Animation in einer Tier-Definition, wird sie hiermit ergaenzt (Ansicht dann front).
/// Neue Animationen nur anhaengen, damit bestehende Zeilen gueltig bleiben.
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
];

/// Wie die Fussspur gelegt wird.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "lowercase")]
pub enum FootMode {
    /// Einzelne Abdruecke im Abstand `spacing`.
    #[default]
    Step,
    /// Durchgehende Spur: Kachel alle `spacing` px aneinandergereiht (spacing = Kachelbreite).
    Trail,
}

/// Obergrenzen fuer Zahlen aus Mod-Dateien (siehe `AnimalDef::sanitize`).
pub const MAX_FRAME_SIZE: u32 = 256;
pub const MAX_FRAMES: u32 = 64;
pub const MAX_ROWS: u32 = 256;
pub const MAX_VARIANTS: usize = 16;
pub const MAX_PARTICLES_PER_STEP: u32 = 16;

/// Fussspur eines Tiers. Sprite nach rechts gezeichnet (links spiegelt die App), x-Mitte auf der
/// Tierposition.
///
/// - Ohne `variants` (alte Mods): `sprite` ist ein ganzer Abdruck, Unterkante auf dem Boden.
/// - Mit `variants` (eingebaut): je Variante ein einzelner, flacher Fuss (2-4 px hoch, Boden von
///   schraeg vorne). Die App legt ihn direkt auf die Kante, wechselt linker/rechter Fuss (rechts =
///   vertikal gespiegelt, eine Reihe naeher) und variiert Deckkraft, Versatz, Anschnitt und Schmierer.
///   Bei `trail` sind die Varianten Kacheln (Breite = `spacing`), nach Dicke sortiert; die App
///   wechselt zwischen Nachbarn, damit die Dicke weich schwankt.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct FootprintDef {
    pub sprite: String,
    pub variants: Vec<String>,
    pub mode: FootMode,
    /// Abstand in Sprite-Pixeln (wird mit der Groesse skaliert). Bei Kontakt-Frames (`AnimDef::contact`)
    /// nur noch fuer `trail` genutzt.
    pub spacing: f32,
    /// Partikel beim Aufsetzen eines Fusses und bei der Landung. Fehlt = keine.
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
    /// Sprites, aus denen ein Abdruck gewaehlt wird (Varianten, sonst `sprite`).
    pub fn sprites(&self) -> &[String] {
        if self.variants.is_empty() { std::slice::from_ref(&self.sprite) } else { &self.variants }
    }
}

/// Art der Partikel (bestimmt Flugbahn, Liegenbleiben, Leuchten).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "lowercase")]
pub enum ParticleKind {
    /// Wassertropfen: spritzen hoch, fallen schnell, kurz liegen.
    #[default]
    Drop,
    /// Matsch: schwerer, flacher, bleibt laenger liegen.
    Mud,
    /// Staub: leicht, treibt nach hinten, verblasst in der Luft.
    Dust,
    /// Sand: kleine Koerner, fallen und liegen kurz.
    Sand,
    /// Schleimtropfen: zaeh, bleiben am laengsten liegen.
    Slime,
    /// Funken: leuchten, kaum Schwerkraft, verloeschen ohne Liegenbleiben.
    Spark,
    /// Kruemel: kleine Brocken, liegen kurz.
    Crumb,
}

/// Partikel einer Fussspur. Farben als "#rrggbb" oder "#rrggbbaa".
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ParticleDef {
    pub kind: ParticleKind,
    pub colors: Vec<String>,
    /// Partikel pro Schritt (Gehen etwa so viele, Rennen etwas mehr, Landung dreimal so viele).
    pub count: u32,
}

impl Default for ParticleDef {
    fn default() -> Self {
        ParticleDef { kind: ParticleKind::Drop, colors: Vec::new(), count: 4 }
    }
}

/// "#rrggbb" oder "#rrggbbaa" nach [r, g, b, a].
pub fn parse_color(s: &str) -> Option<[u8; 4]> {
    let h = s.strip_prefix('#')?;
    if !(h.len() == 6 || h.len() == 8) || !h.is_ascii() {
        return None;
    }
    let b = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some([b(0)?, b(2)?, b(4)?, if h.len() == 8 { b(6)? } else { 255 }])
}

/// Nach dem urspruenglichen Layout angehaengte Animationen und ihr Ersatz, falls eine
/// Tier-Definition sie nicht nennt (alte Mods haben die Zeile nicht im Sheet).
pub const LATE_ANIMS: &[(&str, &str)] = &[("watch", "sit")];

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
    /// Fussspur. Fehlt = generische `items/footprint.png`.
    pub footprint: FootprintDef,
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

    /// Ansicht einer Animation (Fallback wie `anim`).
    pub fn view(&self, anim: &str) -> View {
        self.anim(anim).map(|a| a.view).unwrap_or_default()
    }

    /// Zahlen aus Mod-Dateien in sichere Grenzen bringen (keine Division durch 0, keine riesigen
    /// Schleifen/Allokationen, kein NaN). Wird nach jedem Laden aufgerufen.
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
    }

    fn fill_standard(&mut self) {
        self.sanitize();
        if self.name_key.is_empty() {
            self.name_key = format!("animal.{}", self.id);
        }
        // Spaeter angehaengte Animationen: fehlen sie, nimmt ein altes Sheet (ohne diese Zeile)
        // die Ersatz-Animation statt einer leeren Zeile.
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
    /// Skin/Accessoire (Hut, Brille ...). Nur ueber Geschenke.
    #[default]
    Accessory,
    Food,
    Toy,
    Decor,
}

/// Accessoire-Variante fuer eine Ansicht. `sprite` leer = in dieser Ansicht unsichtbar
/// (z. B. Brille von hinten).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ViewSprite {
    pub sprite: String,
    pub pivot: [i8; 2],
    /// Hinter das Tier zeichnen (z. B. Umhang von der Seite).
    pub behind: bool,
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
    /// Frontal hinter das Tier zeichnen (z. B. Aura).
    pub behind: bool,
    /// Seitenansicht (nach rechts). Fehlt = frontales Sprite.
    pub side: Option<ViewSprite>,
    /// Rueckansicht. Fehlt = frontales Sprite.
    pub back: Option<ViewSprite>,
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

    /// Sprite fuer eine Ansicht: (Pfad, Pivot, hinter dem Tier). `None` = in dieser Ansicht
    /// unsichtbar. Fehlt die Variante, gilt das frontale Sprite.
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
    fn builtin_views_and_watch() {
        let c = Catalog::builtin();
        for a in &c.animals {
            assert_eq!(a.view("idle"), View::Front, "{}", a.id);
            // Krabbe laeuft frontal seitwaerts (User-Entscheidung)
            let want = if a.id == "crab" { View::Front } else { View::Side };
            for side in ["walk", "run", "fall", "climb", "ceiling", "carry"] {
                assert_eq!(a.view(side), want, "{} {side}", a.id);
            }
            let w = &a.anims["watch"];
            assert_eq!(w.view, View::Back);
            assert_eq!(w.row, 16);
            assert_eq!(w.anchors.len() as u32, w.frames);
            assert!(!a.footprint.sprite.is_empty());
            // Fussspuren: mind. 3 Varianten, Partikel, Kontakt-Frames fuer walk/run
            assert!(a.footprint.variants.len() >= 3, "{}", a.id);
            let p = a.footprint.particles.as_ref().unwrap_or_else(|| panic!("{} ohne Partikel", a.id));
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
    fn accessory_views() {
        let c = Catalog::builtin();
        for it in c.items.iter().filter(|i| i.kind == ItemKind::Accessory) {
            assert!(it.side.is_some() && it.back.is_some(), "{} ohne side/back", it.id);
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
        // alte Sheets haben keine watch-Zeile: Ersatz = sit
        assert_eq!(a.anims["watch"], a.anims["sit"]);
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
