//! Sprite loading: decode the PNG, crop the first frame, upscale it by an integer factor
//! with nearest-neighbor on the CPU (gpui samples linearly) and store it once as a RenderImage.

use companion_core::{Catalog, Recolor};
use gpui::{Pixels, RenderImage, px};
use image::{Frame, RgbaImage};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone)]
pub struct Sprite {
    pub img: Arc<RenderImage>,
    /// Size in logical pixels (device pixels / scale), gives a 1:1 mapping.
    pub w: Pixels,
    pub h: Pixels,
}

#[derive(Default)]
pub struct Sprites {
    /// Animal ID -> large image (pets tab)
    pub animals: HashMap<String, Sprite>,
    /// Animal ID -> small image (achievements, wardrobe header)
    pub animals_small: HashMap<String, Sprite>,
    /// (animal ID, variant ID) -> image in that color variant (wardrobe color tiles)
    pub variants: HashMap<(String, String), Sprite>,
    /// (animal ID, variant ID) -> small image in that color variant (wardrobe header)
    pub variants_small: HashMap<(String, String), Sprite>,
    /// Item ID -> image (missing if there is no artwork yet)
    pub items: HashMap<String, Sprite>,
    /// App icon (monitor cat) for the title bar
    pub app_icon: Option<Sprite>,
}

/// Asset folder: next to the exe, otherwise the folder in the repo (development).
pub fn asset_dir() -> PathBuf {
    let mut c: Vec<PathBuf> = Vec::new();
    if let Some(d) = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) {
        c.push(d.join("assets"));
    }
    c.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("assets"));
    c.iter().find(|p| p.is_dir()).cloned().unwrap_or_else(|| c.remove(0))
}

fn decode(path: &Path, frame: u32) -> Option<RgbaImage> {
    let img = image::open(path).ok()?.into_rgba8();
    if frame == u32::MAX {
        return Some(img);
    }
    let f = frame.min(img.width()).min(img.height()).max(1);
    Some(image::imageops::crop_imm(&img, 0, 0, f, f).to_image())
}

/// Image in the colors of a variant (straight RGBA, exact).
fn recolor(src: &RgbaImage, rc: &Recolor) -> RgbaImage {
    let mut out = src.clone();
    if rc.is_empty() {
        return out;
    }
    for p in out.pixels_mut() {
        if p.0[3] != 0 {
            let (r, g, b) = rc.map(p.0[0], p.0[1], p.0[2]);
            p.0 = [r, g, b, p.0[3]];
        }
    }
    out
}

/// Upscale to the integer multiple that comes closest to `logical` at `scale`.
fn upscale(src: &RgbaImage, logical: f32, scale: f32) -> Sprite {
    let (w, h) = src.dimensions();
    let k = ((logical * scale) / w.max(h) as f32).round().max(1.0) as u32;
    let mut out = RgbaImage::new(w * k, h * k);
    for (x, y, p) in out.enumerate_pixels_mut() {
        let mut c = *src.get_pixel(x / k, y / k);
        c.0.swap(0, 2); // RGBA -> BGRA for gpui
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
            if let Some(img) = decode(&base.join(&a.sheet), a.frame_size) {
                // shown in the original colors (first variant)
                let orig = recolor(&img, &Recolor::new(a, "", None));
                s.animals.insert(a.id.clone(), upscale(&orig, 96.0, scale));
                s.animals_small.insert(a.id.clone(), upscale(&orig, 40.0, scale));
                for v in &a.variants {
                    let im = recolor(&img, &Recolor::new(a, &v.id, None));
                    s.variants.insert((a.id.clone(), v.id.clone()), upscale(&im, 48.0, scale));
                    s.variants_small.insert((a.id.clone(), v.id.clone()), upscale(&im, 40.0, scale));
                }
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
        s.app_icon = app_icon(scale);
        s
    }
}

/// PNG entry of the given edge length from an ICO file (all entries are PNG-compressed).
fn ico_png(ico: &[u8], size: u8) -> Option<&[u8]> {
    let n = u16::from_le_bytes(ico.get(4..6)?.try_into().ok()?) as usize;
    (0..n).find_map(|i| {
        let e = ico.get(6 + 16 * i..22 + 16 * i)?;
        let len = u32::from_le_bytes(e[8..12].try_into().ok()?) as usize;
        let off = u32::from_le_bytes(e[12..16].try_into().ok()?) as usize;
        (e[0] == size).then(|| ico.get(off..off + len)).flatten()
    })
}

/// Title bar icon, 32 logical px: the hand-drawn entry that fills the most device px with an integer
/// factor (exact entry at 100/125/150/200 %, otherwise a smaller one scaled up without blur).
fn app_icon(scale: f32) -> Option<Sprite> {
    const ICO: &[u8] = include_bytes!("../../../assets/icon/app.ico");
    let target = ((32.0 * scale).floor() as u32).max(16);
    let (src, k) = [64u32, 48, 40, 32, 24, 20, 16]
        .into_iter()
        .filter(|&e| e <= target)
        .map(|e| (e, target / e))
        .max_by_key(|&(e, k)| (e * k, e))?;
    let img = image::load_from_memory(ico_png(ICO, src as u8)?).ok()?.into_rgba8();
    Some(upscale(&img, (src * k) as f32 / scale, scale))
}
