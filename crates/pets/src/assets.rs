//! Asset access: embedded files (build.rs) for the defaults, mod folders from disk.

use std::borrow::Cow;
use std::path::Path;

use companion_core::AnimalDef;

use crate::gfx::{Image, Sheet};

include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

pub fn embedded(rel: &str) -> Option<&'static [u8]> {
    let rel = rel.trim_start_matches("./").replace('\\', "/");
    EMBEDDED.iter().find(|(n, _)| *n == rel).map(|(_, b)| *b)
}

/// File relative to `base` (mod folder) or to the embedded asset folder.
/// Without a match `.wav` is tried instead of `.ogg` (built-in sounds are WAV).
pub fn load(base: Option<&Path>, rel: &str) -> Option<Cow<'static, [u8]>> {
    let alt = rel.strip_suffix(".ogg").map(|s| format!("{s}.wav"));
    let tries = std::iter::once(rel).chain(alt.as_deref());
    for r in tries {
        let hit = match base {
            Some(dir) => {
                // Paths from mods must not point out of the mod folder.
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

/// Sprite sheet of a pet. Order: `sheet` from the definition, then the built-in
/// sheet with the same ID, then the duck's.
pub fn animal_sheet(def: &AnimalDef) -> Sheet {
    let fs = def.frame_size.max(1);
    let from = |base: Option<&Path>, rel: &str| load(base, rel).and_then(|b| Image::from_png(&b));
    let img = from(def.base_dir.as_deref(), &def.sheet)
        .or_else(|| from(None, &format!("animals/{}_sheet.png", def.id)))
        .or_else(|| from(None, "animals/duck_sheet.png"))
        .unwrap_or_else(|| {
            let mut i = Image::new(fs, fs);
            i.px.fill(0xFFFF00FF);
            i
        });
    Sheet::new(img, fs)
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
            assert_ne!(s.get(0, 0), 0xFFFF00FF, "{} has no image", a.id);
            assert!((0..s.h).any(|y| (0..s.w).any(|x| s.get(x, y) >> 24 != 0)), "{} leer", a.id);
            // paletted: well below 4 bytes per pixel
            assert!(s.pixel_bytes() < (s.w * s.h * 2) as usize, "{} not paletted", a.id);
        }
    }

    #[test]
    fn mod_paths_cannot_escape() {
        let dir = std::env::temp_dir();
        assert!(load(Some(&dir), "../x.png").is_none());
        assert!(load(Some(&dir), "C:/Windows/win.ini").is_none());
    }
}
