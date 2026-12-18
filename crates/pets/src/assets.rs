//! Asset-Zugriff: eingebettete Dateien (build.rs) fuer den Standard, Mod-Ordner von Platte.

use std::borrow::Cow;
use std::path::Path;

use companion_core::AnimalDef;
use companion_core::mods::ItemDef;

use crate::gfx::{Image, Sheet};

include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

pub fn embedded(rel: &str) -> Option<&'static [u8]> {
    let rel = rel.trim_start_matches("./").replace('\\', "/");
    EMBEDDED.iter().find(|(n, _)| *n == rel).map(|(_, b)| *b)
}

/// Datei relativ zu `base` (Mod-Ordner) oder zum eingebetteten Asset-Ordner.
/// Ohne Treffer wird `.wav` statt `.ogg` probiert (eingebaute Sounds sind WAV).
pub fn load(base: Option<&Path>, rel: &str) -> Option<Cow<'static, [u8]>> {
    let alt = rel.strip_suffix(".ogg").map(|s| format!("{s}.wav"));
    let tries = std::iter::once(rel).chain(alt.as_deref());
    for r in tries {
        let hit = match base {
            Some(dir) => {
                // Pfade aus Mods duerfen nicht aus dem Mod-Ordner heraus zeigen.
                if Path::new(r).components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::Prefix(_) | std::path::Component::RootDir)) {
                    None
                } else {
                    std::fs::read(dir.join(r)).ok().map(Cow::Owned)
                }
            }
            None => embedded(r).map(Cow::Borrowed),
        };
        if hit.is_some() {
            return hit;
        }
    }
    None
}

/// Deutsche Dateinamen der finalen Idle-Bilder (Fallback, solange es keine Sheets gibt).
fn idle_fallback(id: &str) -> &str {
    match id {
        "duck" => "ente",
        "cat" => "katze",
        "crab" => "krabbe",
        "frog" => "frosch",
        "penguin" => "pinguin",
        "slime" => "schleim",
        other => other,
    }
}

/// Sprite-Sheet eines Tiers. Reihenfolge: `sheet` aus der Definition, dann
/// `animals/<deutscher Name>.png` (1 Frame), dann irgendein eingebautes Tier.
pub fn animal_sheet(def: &AnimalDef) -> Sheet {
    let fs = def.frame_size.max(1);
    let from = |base: Option<&Path>, rel: &str| load(base, rel).and_then(|b| Image::from_png(&b));
    let img = from(def.base_dir.as_deref(), &def.sheet)
        .or_else(|| from(None, &format!("animals/{}.png", idle_fallback(&def.id))))
        .or_else(|| from(None, "animals/ente.png"))
        .unwrap_or_else(|| {
            let mut i = Image::new(fs, fs);
            i.px.fill(0xFFFF00FF);
            i
        });
    Sheet::new(img, fs)
}

/// Accessoire-Bild. `None`, wenn die Datei fehlt (Layer wird dann weggelassen).
pub fn item_image(it: &ItemDef) -> Option<Image> {
    load(it.base_dir.as_deref(), &it.sprite).and_then(|b| Image::from_png(&b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use companion_core::Catalog;

    #[test]
    fn every_builtin_animal_has_a_sheet() {
        let c = Catalog::builtin();
        for a in &c.animals {
            let s = animal_sheet(a);
            assert_ne!(s.img.px[0], 0xFFFF00FF, "{} ohne Bild", a.id);
            assert!(s.img.px.iter().any(|p| p >> 24 != 0), "{} leer", a.id);
        }
    }

    #[test]
    fn mod_paths_cannot_escape() {
        let dir = std::env::temp_dir();
        assert!(load(Some(&dir), "../x.png").is_none());
        assert!(load(Some(&dir), "C:/Windows/win.ini").is_none());
    }
}
