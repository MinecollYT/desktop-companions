//! Sprites laden: PNG dekodieren, erstes Frame ausschneiden, per CPU nearest-neighbor
//! ganzzahlig hochskalieren (gpui sampelt linear) und einmal als RenderImage ablegen.

use companion_core::Catalog;
use gpui::{Pixels, RenderImage, px};
use image::{Frame, RgbaImage};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone)]
pub struct Sprite {
    pub img: Arc<RenderImage>,
    /// Groesse in logischen Pixeln (Geraetepixel / Skalierung), ergibt 1:1-Abbildung.
    pub w: Pixels,
    pub h: Pixels,
}

#[derive(Default)]
pub struct Sprites {
    /// Tier-ID -> grosses Bild (Tiere-Reiter)
    pub animals: HashMap<String, Sprite>,
    /// Tier-ID -> kleines Bild (Erfolge, Garderobe-Kopf)
    pub animals_small: HashMap<String, Sprite>,
    /// Item-ID -> Bild (fehlt, wenn es noch keine Grafik gibt)
    pub items: HashMap<String, Sprite>,
}

/// Asset-Ordner: neben der Exe, sonst der Ordner im Repo (Entwicklung).
pub fn asset_dir() -> PathBuf {
    let mut c: Vec<PathBuf> = Vec::new();
    if let Some(d) = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) {
        c.push(d.join("assets"));
    }
    c.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("assets"));
    c.iter().find(|p| p.is_dir()).cloned().unwrap_or_else(|| c.remove(0))
}

/// Alte (deutsche) Dateinamen, falls das Sheet aus builtin.toml noch fehlt.
fn legacy_name(id: &str) -> Option<&'static str> {
    Some(match id {
        "duck" => "ente",
        "crab" => "krabbe",
        "cat" => "katze",
        "frog" => "frosch",
        "penguin" => "pinguin",
        "slime" => "schleim",
        "alien" => "alien",
        "claude" => "claude",
        _ => return None,
    })
}

fn decode(path: &Path, frame: u32) -> Option<RgbaImage> {
    let img = image::open(path).ok()?.into_rgba8();
    if frame == u32::MAX {
        return Some(img);
    }
    let f = frame.min(img.width()).min(img.height()).max(1);
    Some(image::imageops::crop_imm(&img, 0, 0, f, f).to_image())
}

/// Hochskalieren auf ein ganzzahliges Vielfaches, das `logical` bei `scale` am naechsten kommt.
fn upscale(src: &RgbaImage, logical: f32, scale: f32) -> Sprite {
    let (w, h) = src.dimensions();
    let k = ((logical * scale) / w.max(h) as f32).round().max(1.0) as u32;
    let mut out = RgbaImage::new(w * k, h * k);
    for (x, y, p) in out.enumerate_pixels_mut() {
        let mut c = *src.get_pixel(x / k, y / k);
        c.0.swap(0, 2); // RGBA -> BGRA fuer gpui
        *p = c;
    }
    Sprite {
        img: Arc::new(RenderImage::new(vec![Frame::new(out)])),
        w: px((w * k) as f32 / scale),
        h: px((h * k) as f32 / scale),
    }
}

impl Sprites {
    pub fn load(catalog: &Catalog, scale: f32) -> Sprites {
        let assets = asset_dir();
        let mut s = Sprites::default();
        for a in &catalog.animals {
            let base = a.base_dir.clone().unwrap_or_else(|| assets.clone());
            let mut paths = vec![base.join(&a.sheet)];
            if let Some(n) = legacy_name(&a.id) {
                paths.push(assets.join("animals").join(format!("{n}.png")));
            }
            if let Some(img) = paths.iter().find_map(|p| decode(p, a.frame_size)) {
                s.animals.insert(a.id.clone(), upscale(&img, 96.0, scale));
                s.animals_small.insert(a.id.clone(), upscale(&img, 40.0, scale));
            }
        }
        for it in &catalog.items {
            if it.sprite.is_empty() {
                continue;
            }
            let base = it.base_dir.clone().unwrap_or_else(|| assets.clone());
            if let Some(img) = decode(&base.join(&it.sprite), u32::MAX) {
                s.items.insert(it.id.clone(), upscale(&img, 48.0, scale));
            }
        }
        s
    }
}
