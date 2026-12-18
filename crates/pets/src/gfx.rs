//! Images: load PNG, premultiplied BGRA, frames from sheets, composite accessory layers,
//! nearest-neighbor scaling. Platform independent (testable).

use std::io::Cursor;
use std::rc::Rc;

use companion_core::Recolor;

/// Pixel as u32 = 0xAARRGGBB (in memory B, G, R, A), premultiplied.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u32>,
}

#[inline]
pub fn premul(r: u8, g: u8, b: u8, a: u8) -> u32 {
    let a32 = a as u32;
    let m = |c: u8| (c as u32 * a32 + 127) / 255;
    (a32 << 24) | (m(r) << 16) | (m(g) << 8) | m(b)
}

/// Source over destination (both premultiplied).
#[inline]
pub fn over(dst: u32, src: u32) -> u32 {
    let sa = src >> 24;
    if sa == 255 {
        return src;
    }
    if sa == 0 {
        return dst;
    }
    let inv = 255 - sa;
    let ch = |shift: u32| {
        let s = (src >> shift) & 0xFF;
        let d = (dst >> shift) & 0xFF;
        (s + (d * inv + 127) / 255).min(255) << shift
    };
    ch(24) | ch(16) | ch(8) | ch(0)
}

impl Image {
    pub fn new(w: u32, h: u32) -> Image {
        Image { w, h, px: vec![0; (w * h) as usize] }
    }

    pub fn get(&self, x: u32, y: u32) -> u32 {
        self.px[(y * self.w + x) as usize]
    }

    /// PNG (any color type, 8/16 bit) to premultiplied BGRA.
    pub fn from_png(bytes: &[u8]) -> Option<Image> {
        Self::from_png_recolored(bytes, &Recolor::default())
    }

    /// Like `from_png`, colors swapped before premultiplying (exact also for half-transparent pixels).
    pub fn from_png_recolored(bytes: &[u8], rc: &Recolor) -> Option<Image> {
        let pm = |r: u8, g: u8, b: u8, a: u8| {
            let (r, g, b) = if a == 0 || rc.is_empty() { (r, g, b) } else { rc.map(r, g, b) };
            premul(r, g, b, a)
        };
        let mut dec = png::Decoder::new(Cursor::new(bytes));
        dec.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = dec.read_info().ok()?;
        let mut buf = vec![0u8; reader.output_buffer_size()?];
        let info = reader.next_frame(&mut buf).ok()?;
        let (w, h) = (info.width, info.height);
        let n = (w * h) as usize;
        let data = &buf[..info.buffer_size()];
        let mut px = Vec::with_capacity(n);
        let stride = info.line_size;
        let bpp = match info.color_type {
            png::ColorType::Grayscale => 1,
            png::ColorType::GrayscaleAlpha => 2,
            png::ColorType::Rgb => 3,
            png::ColorType::Rgba => 4,
            png::ColorType::Indexed => return None, // impossible because of EXPAND
        };
        for y in 0..h as usize {
            let row = &data[y * stride..y * stride + w as usize * bpp];
            for p in row.chunks_exact(bpp) {
                px.push(match bpp {
                    1 => pm(p[0], p[0], p[0], 255),
                    2 => pm(p[0], p[0], p[0], p[1]),
                    3 => pm(p[0], p[1], p[2], 255),
                    _ => pm(p[0], p[1], p[2], p[3]),
                });
            }
        }
        Some(Image { w, h, px })
    }

    /// Empty (transparent) rows at the bottom of a section.
    pub fn empty_rows_bottom(&self, x0: u32, y0: u32, w: u32, h: u32) -> u32 {
        let mut n = 0;
        for y in (y0..y0 + h).rev() {
            if (x0..x0 + w).any(|x| self.get(x, y) >> 24 != 0) {
                break;
            }
            n += 1;
        }
        n.min(h)
    }
}

/// Pixel storage of a sheet: paletted (1 byte per pixel) with at most 256 colors.
/// The index data is shared between color variants; each variant only has its own palette.
#[derive(Clone, Debug)]
enum Pix {
    Pal { idx: Rc<[u8]>, pal: Vec<u32> },
    Full(Rc<[u32]>),
}

/// Swap the color of a premultiplied pixel (exact for opaque pixels, sheets have only 0/255 alpha).
fn recolor_px(p: u32, rc: &Recolor) -> u32 {
    let a = p >> 24;
    if a == 0 {
        return p;
    }
    let un = |s: u32| (((p >> s) & 0xFF) * 255 + a / 2) / a;
    let rgb = un(16).min(255) << 16 | un(8).min(255) << 8 | un(0).min(255);
    match rc.get(rgb) {
        Some(c) => premul((c >> 16) as u8, (c >> 8) as u8, c as u8, a as u8),
        None => p,
    }
}

/// Sprite sheet: row = animation, column = frame, square frames (`fs`).
#[derive(Clone, Debug)]
pub struct Sheet {
    pub w: u32,
    pub h: u32,
    pix: Pix,
    pub fs: u32,
    /// Empty pixel rows below the feet (from idle frame 0).
    pub foot: u32,
    /// Frames per row up to the first empty cell (0 = row empty).
    used: Rc<[u32]>,
    /// Per frame (row * cols + column): left and right occupied column in the frame.
    bbox: Rc<[(u8, u8)]>,
}

impl Sheet {
    pub fn new(img: Image, fs: u32) -> Sheet {
        let fs = fs.clamp(1, img.w.min(img.h).max(1));
        let foot = img.empty_rows_bottom(0, 0, fs, fs).min(fs - 1);
        let mut pal: Vec<u32> = Vec::new();
        let mut idx = Vec::with_capacity(img.px.len());
        let mut full = false;
        for &p in &img.px {
            let i = match pal.iter().position(|&c| c == p) {
                Some(i) => i,
                None => {
                    pal.push(p);
                    pal.len() - 1
                }
            };
            if i > 255 {
                full = true;
                break;
            }
            idx.push(i as u8);
        }
        let pix = if full { Pix::Full(img.px.into()) } else { Pix::Pal { idx: idx.into(), pal } };
        let mut s = Sheet { w: img.w, h: img.h, pix, fs, foot, used: Rc::from([]), bbox: Rc::from([]) };
        s.used = (0..s.rows()).map(|r| (0..s.cols()).take_while(|&c| s.col_has_content(r, c)).count() as u32).collect();
        let mut bbox = Vec::with_capacity((s.rows() * s.cols()) as usize);
        for r in 0..s.rows() {
            for c in 0..s.cols() {
                let (x0, y0) = (c * fs, r * fs);
                let has = |x: u32| (y0..y0 + fs).any(|y| s.get(x0 + x, y) >> 24 != 0);
                let l = (0..fs).find(|&x| has(x)).unwrap_or(0);
                let rr = (0..fs).rev().find(|&x| has(x)).unwrap_or(fs - 1);
                bbox.push((l as u8, rr as u8));
            }
        }
        s.bbox = bbox.into();
        s
    }

    /// Color variant of this sheet: for paletted sheets only a new palette (indices, frame data
    /// shared), otherwise a recolored copy. Called once per pet on creation/config change.
    pub fn recolored(&self, rc: &Recolor) -> Sheet {
        if rc.is_empty() {
            return self.clone();
        }
        let pix = match &self.pix {
            Pix::Pal { idx, pal } => Pix::Pal { idx: idx.clone(), pal: pal.iter().map(|&p| recolor_px(p, rc)).collect() },
            Pix::Full(px) => Pix::Full(px.iter().map(|&p| recolor_px(p, rc)).collect()),
        };
        Sheet { pix, ..self.clone() }
    }

    #[inline]
    pub fn get(&self, x: u32, y: u32) -> u32 {
        let i = (y * self.w + x) as usize;
        match &self.pix {
            Pix::Pal { idx, pal } => pal[idx[i] as usize],
            Pix::Full(px) => px[i],
        }
    }

    /// Bytes for the pixels (for tests/measurement).
    #[cfg(test)]
    pub fn pixel_bytes(&self) -> usize {
        match &self.pix {
            Pix::Pal { idx, pal } => idx.len() + pal.len() * 4,
            Pix::Full(px) => px.len() * 4,
        }
    }

    pub fn cols(&self) -> u32 {
        self.w / self.fs
    }

    pub fn rows(&self) -> u32 {
        self.h / self.fs
    }

    /// Frames actually present in a row (missing row = fallback to row 0, 1 frame).
    pub fn frames_in(&self, row: u32, wanted: u32) -> (u32, u32) {
        match self.used.get(row as usize) {
            Some(&n) if n > 0 => (row, wanted.clamp(1, n)),
            _ => (0, 1),
        }
    }

    /// Left/right occupied column of a frame (unmirrored).
    pub fn content_x(&self, row: u32, col: u32) -> (u32, u32) {
        let (l, r) = self.bbox.get((row * self.cols() + col) as usize).copied().unwrap_or((0, (self.fs - 1) as u8));
        (l as u32, r as u32)
    }

    fn col_has_content(&self, row: u32, col: u32) -> bool {
        let (x0, y0) = (col * self.fs, row * self.fs);
        (y0..y0 + self.fs).any(|y| (x0..x0 + self.fs).any(|x| self.get(x, y) >> 24 != 0))
    }
}

/// Accessory image plus pivot (point that lands on the pet's anchor).
#[derive(Clone, Debug)]
pub struct Layer<'a> {
    pub img: &'a Image,
    pub pivot: [i32; 2],
    /// Anchor in the frame (unmirrored).
    pub anchor: [i32; 2],
    /// Draw behind the pet (aura, side view cape).
    pub behind: bool,
}

/// Margin around the frame in the canvas (room for hats, auras).
pub fn pad(fs: u32) -> u32 {
    fs / 4
}

pub fn canvas_size(fs: u32) -> u32 {
    fs + 2 * pad(fs)
}

/// Draw frame (row, col) plus layers into `canvas` (size `canvas_size`).
/// `mirror` = flip horizontally (looking left), `flip` = upside down (ceiling).
pub fn compose(sheet: &Sheet, row: u32, col: u32, layers: &[Layer], mirror: bool, flip: bool, canvas: &mut Image) {
    let fs = sheet.fs as i32;
    let p = pad(sheet.fs) as i32;
    let cw = canvas.w as i32;
    canvas.px.fill(0);
    let (sx0, sy0) = ((col * sheet.fs) as i32, (row * sheet.fs) as i32);
    let put = |canvas: &mut Image, x: i32, y: i32, c: u32| {
        // Mirror around the canvas center so layers are mirrored too
        let x = if mirror { cw - 1 - x } else { x };
        let y = if flip { cw - 1 - y } else { y };
        if x >= 0 && y >= 0 && x < cw && y < cw && c >> 24 != 0 {
            let i = (y * cw + x) as usize;
            canvas.px[i] = over(canvas.px[i], c);
        }
    };
    let draw_layer = |canvas: &mut Image, l: &Layer| {
        let ox = p + l.anchor[0] - l.pivot[0];
        let oy = p + l.anchor[1] - l.pivot[1];
        for y in 0..l.img.h as i32 {
            for x in 0..l.img.w as i32 {
                put(canvas, ox + x, oy + y, l.img.get(x as u32, y as u32));
            }
        }
    };
    for l in layers.iter().filter(|l| l.behind) {
        draw_layer(canvas, l);
    }
    for y in 0..fs {
        for x in 0..fs {
            let c = sheet.get((sx0 + x) as u32, (sy0 + y) as u32);
            put(canvas, p + x, p + y, c);
        }
    }
    for l in layers.iter().filter(|l| !l.behind) {
        draw_layer(canvas, l);
    }
}

/// Box of all visible pixels: (left, top, right, bottom), right/bottom exclusive.
pub fn opaque_bbox(img: &Image) -> Option<(u32, u32, u32, u32)> {
    let (mut l, mut t, mut r, mut b) = (u32::MAX, u32::MAX, 0, 0);
    for y in 0..img.h {
        for x in 0..img.w {
            if img.get(x, y) >> 24 != 0 {
                l = l.min(x);
                t = t.min(y);
                r = r.max(x + 1);
                b = b.max(y + 1);
            }
        }
    }
    (r > 0).then_some((l, t, r, b))
}

/// Nearest-neighbor, integer. `dst` has width `src.w * s`.
pub fn scale_into(src: &Image, s: u32, dst: &mut [u32]) {
    let s = s as usize;
    let w = src.w as usize * s;
    for y in 0..src.h as usize {
        let row = &src.px[y * src.w as usize..(y + 1) * src.w as usize];
        let o = y * s * w;
        for (x, &p) in row.iter().enumerate() {
            dst[o + x * s..o + x * s + s].fill(p);
        }
        for dy in 1..s {
            dst.copy_within(o..o + w, o + dy * w);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_bytes(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(rgba).unwrap();
        out
    }

    #[test]
    fn decodes_and_premultiplies() {
        let img = Image::from_png(&png_bytes(2, 1, &[255, 0, 0, 255, 255, 255, 255, 128])).unwrap();
        assert_eq!((img.w, img.h), (2, 1));
        assert_eq!(img.px[0], 0xFFFF0000);
        assert_eq!(img.px[1], 0x80808080);
    }

    #[test]
    fn decodes_embedded_animals() {
        for (name, bytes) in crate::assets::EMBEDDED.iter().filter(|(n, _)| n.ends_with(".png")) {
            assert!(Image::from_png(bytes).is_some(), "{name}");
        }
    }

    #[test]
    fn recolor_swaps_palette_and_shares_indices() {
        let mut img = Image::new(2, 1);
        img.px = vec![0xFFF0_9448, 0xFF2A_2236];
        let s = Sheet::new(img, 1);
        let def = companion_core::AnimalDef {
            id: "t".into(),
            variants: vec![companion_core::ColorVariant {
                id: "v".into(),
                colors: [("#f09448".to_string(), "#9aa0ab".to_string())].into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let rc = Recolor::new(&def, "v", None);
        let v = s.recolored(&rc);
        assert_eq!(v.get(0, 0), 0xFF9A_A0AB);
        assert_eq!(v.get(1, 0), 0xFF2A_2236, "eye color stays");
        assert_eq!(s.get(0, 0), 0xFFF0_9448, "original untouched");
        match (&s.pix, &v.pix) {
            (Pix::Pal { idx: a, .. }, Pix::Pal { idx: b, .. }) => assert!(Rc::ptr_eq(a, b)),
            _ => panic!("not paletted"),
        }
        // half transparent PNG pixel: swapped before premultiplying
        let img = Image::from_png_recolored(&png_bytes(1, 1, &[0xf0, 0x94, 0x48, 128]), &rc).unwrap();
        assert_eq!(img.px[0], premul(0x9a, 0xa0, 0xab, 128));
    }

    #[test]
    fn over_blends() {
        assert_eq!(over(0xFF0000FF, 0x00000000), 0xFF0000FF);
        assert_eq!(over(0xFF0000FF, 0xFFFF0000), 0xFFFF0000);
        let half = over(0xFF0000FF, 0x80800000);
        assert_eq!(half >> 24, 0xFF);
        assert!((half >> 16) & 0xFF >= 0x7F && half & 0xFF >= 0x7E);
    }

    fn sheet_with(w: u32, h: u32, fs: u32, filled: &[(u32, u32)]) -> Sheet {
        let mut img = Image::new(w, h);
        for &(r, c) in filled {
            // one pixel per frame, plus free foot row
            img.px[((r * fs + 1) * w + c * fs + 1) as usize] = 0xFFFFFFFF;
        }
        Sheet::new(img, fs)
    }

    #[test]
    fn single_frame_fallback() {
        let s = sheet_with(32, 32, 32, &[(0, 0)]);
        assert_eq!(s.frames_in(0, 4), (0, 1));
        assert_eq!(s.frames_in(5, 2), (0, 1));
        assert_eq!(s.foot, 30);
    }

    #[test]
    fn full_sheet_rows() {
        let s = sheet_with(128, 64, 32, &[(0, 0), (0, 1), (0, 2), (0, 3), (1, 0), (1, 1)]);
        assert_eq!(s.frames_in(0, 4), (0, 4));
        assert_eq!(s.frames_in(1, 4), (1, 2));
        assert_eq!(s.frames_in(2, 4), (0, 1));
    }

    #[test]
    fn compose_with_layer_and_mirror() {
        let mut img = Image::new(4, 4);
        img.px[0] = 0xFF0000FF; // top left
        let s = Sheet::new(img, 4);
        let hat = Image { w: 1, h: 1, px: vec![0xFFFF0000] };
        let layers = [Layer { img: &hat, pivot: [0, 0], anchor: [3, 0], behind: false }];
        let mut c = Image::new(canvas_size(4), canvas_size(4));
        let p = pad(4);
        compose(&s, 0, 0, &layers, false, false, &mut c);
        assert_eq!(c.get(p, p), 0xFF0000FF);
        assert_eq!(c.get(p + 3, p), 0xFFFF0000);
        compose(&s, 0, 0, &layers, true, false, &mut c);
        let cw = c.w;
        assert_eq!(c.get(cw - 1 - p, p), 0xFF0000FF);
        assert_eq!(c.get(cw - 1 - p - 3, p), 0xFFFF0000);
        compose(&s, 0, 0, &[], false, true, &mut c);
        assert_eq!(c.get(p, cw - 1 - p), 0xFF0000FF);
    }

    #[test]
    fn behind_layer_under_frame_and_bbox() {
        let mut img = Image::new(4, 4);
        img.px[5] = 0xFF0000FF; // (1,1)
        img.px[6] = 0xFF0000FF; // (2,1)
        let s = Sheet::new(img, 4);
        assert_eq!(s.content_x(0, 0), (1, 2));
        let aura = Image { w: 1, h: 1, px: vec![0xFF00FF00] };
        let l = [Layer { img: &aura, pivot: [0, 0], anchor: [1, 1], behind: true }];
        let mut c = Image::new(canvas_size(4), canvas_size(4));
        compose(&s, 0, 0, &l, false, false, &mut c);
        assert_eq!(c.get(pad(4) + 1, pad(4) + 1), 0xFF0000FF);
    }

    #[test]
    fn bbox_of_visible_pixels() {
        let mut img = Image::new(6, 5);
        assert_eq!(opaque_bbox(&img), None);
        img.px[2 * 6 + 1] = 0xFF000000;
        img.px[3 * 6 + 4] = 0x80000000;
        assert_eq!(opaque_bbox(&img), Some((1, 2, 5, 4)));
    }

    #[test]
    fn scales_nearest() {
        let src = Image { w: 2, h: 1, px: vec![1, 2] };
        let mut dst = vec![0; 2 * 3 * 3];
        scale_into(&src, 3, &mut dst);
        assert_eq!(&dst[..6], &[1, 1, 1, 2, 2, 2]);
        assert_eq!(&dst[12..], &[1, 1, 1, 2, 2, 2]);
    }
}
