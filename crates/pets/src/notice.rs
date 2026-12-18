//! Speech bubble content in the "minimal" style: opaque dark pill with a light pixel rim,
//! optional icon on the left, lines in the own pixel font. Pure (no Win32).
//!
//! Contrast against the fill #1A1E27 (WCAG): text 15.4:1, muted 8.2:1, gold 11.6:1,
//! rarity colors 8.0 to 10.6:1. The light rim (13.8:1 against black) separates the pill
//! from dark desktops, the dark fill (16.7:1 against white) from light ones.

use std::rc::Rc;

use companion_core::Rarity;

use crate::gfx::{Image, scale_into};
use crate::{bubble, pixfont};

pub const FILL: u32 = 0xFF1A_1E27;
pub const RIM: u32 = 0xFFE6_EAF2;
pub const TEXT: u32 = 0xFFF4_F6FA;
pub const MUTED: u32 = 0xFFAE_B6C4;
pub const GOLD: u32 = 0xFFFF_D25A;

/// Space around the content in art pixels (inside the 1 px rim). The font cell already
/// has 2 free rows above (capital accents) and below (descenders).
const PAD_X: i32 = 4;
const PAD_Y: i32 = 2;
const ICON_GAP: i32 = 4;
/// Longest line before wrapping, in art pixels.
pub const MAX_TEXT_W: i32 = 140;
const MAX_ICON: u32 = 16;

pub fn rarity_color(r: Rarity) -> u32 {
    match r {
        Rarity::Common => 0xFFC9_CED8,
        Rarity::Uncommon => 0xFF6E_E07A,
        Rarity::Rare => 0xFF72_B8FF,
        Rarity::Epic => 0xFFD7_9BFF,
        Rarity::Legendary => 0xFFFF_B547,
        Rarity::Exotic => 0xFF4F_E3D6,
    }
}

#[derive(Clone)]
pub enum Icon {
    None,
    Bell,
    Trophy,
    Download,
    Gift,
    Clock,
    Item(Rc<Image>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Small header (achievement unlocked), gold.
    Head,
    Body,
    Muted,
    Color(u32),
}

impl Tone {
    fn color(self) -> u32 {
        match self {
            Tone::Head => GOLD,
            Tone::Body => TEXT,
            Tone::Muted => MUTED,
            Tone::Color(c) => c,
        }
    }
}

#[derive(Clone)]
pub struct Notice {
    pub icon: Icon,
    pub lines: Vec<(Tone, String)>,
}

impl Notice {
    pub fn plain(text: &str) -> Notice {
        Notice { icon: Icon::None, lines: vec![(Tone::Body, text.to_string())] }
    }

    pub fn with(icon: Icon, text: &str) -> Notice {
        Notice { icon, lines: vec![(Tone::Body, text.to_string())] }
    }

    /// All text on one string (system font fallback).
    pub fn text(&self) -> String {
        self.lines.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n")
    }

    /// The pixel font has every character (else the caller uses the system font).
    pub fn pixel_ok(&self) -> bool {
        self.lines.iter().all(|(_, t)| pixfont::covers(t))
    }
}

fn icon_px(icon: &Icon) -> Option<Image> {
    let rows: &[&str] = match icon {
        Icon::None => return None,
        Icon::Item(img) => {
            // Large sprites shrink by whole factors so they stay pixel art.
            let k = img.w.max(img.h).div_ceil(MAX_ICON).max(1);
            let (w, h) = (img.w.div_ceil(k), img.h.div_ceil(k));
            let mut out = Image::new(w, h);
            for y in 0..h {
                for x in 0..w {
                    out.px[(y * w + x) as usize] = img.get((x * k).min(img.w - 1), (y * k).min(img.h - 1));
                }
            }
            return Some(out);
        }
        Icon::Bell => &["....y....", "...yyy...", "..yyyyy..", "..yyyyy..", "..yyyyy..", ".yyyyyyy.", "yyyyyyyyy", ".........", "....o...."],
        Icon::Trophy => &["y.yyyyy.y", "y.yyyyy.y", ".yyyyyyy.", "..yyyyy..", "...yyy...", "....y....", "....y....", "..ooooo..", "..ooooo.."],
        Icon::Download => &["....g....", "....g....", "....g....", "..ggggg..", "...ggg...", "....g....", ".........", "m.......m", "mmmmmmmmm"],
        Icon::Gift => &["..y...y..", "...yyy...", "rrrryrrrr", "rrrryrrrr", ".RRRyRRR.", ".RRRyRRR.", ".RRRyRRR.", ".RRRyRRR.", ".RRRyRRR."],
        Icon::Clock => &["..bbbbb..", ".b.....b.", "b...w...b", "b...w...b", "b...www.b", "b.......b", "b.......b", ".b.....b.", "..bbbbb.."],
    };
    let (w, h) = (rows[0].len() as u32, rows.len() as u32);
    let mut out = Image::new(w, h);
    for (y, r) in rows.iter().enumerate() {
        for (x, c) in r.chars().enumerate() {
            out.px[y * w as usize + x] = match c {
                'y' => GOLD,
                'o' => 0xFFC9_8E1E,
                'g' => 0xFF6E_E07A,
                'm' => MUTED,
                'r' => 0xFFFF_6B6B,
                'R' => 0xFFD9_4C4C,
                'b' => 0xFF72_B8FF,
                'w' => TEXT,
                _ => 0,
            };
        }
    }
    Some(out)
}

/// Wrapped lines with their tone.
fn layout(n: &Notice) -> Vec<(Tone, String)> {
    n.lines.iter().flat_map(|(tone, t)| pixfont::wrap(t, MAX_TEXT_W).into_iter().map(move |l| (*tone, l))).collect()
}

/// Body in art pixels (1 art pixel = 1 image pixel), without tail.
pub fn render_art(n: &Notice) -> Image {
    let lines = layout(n);
    let icon = icon_px(&n.icon);
    let text_w = lines.iter().map(|(_, l)| pixfont::width(l)).max().unwrap_or(0);
    let text_h = lines.len() as i32 * pixfont::LINE_H - 1;
    let (iw, ih) = icon.as_ref().map_or((0, 0), |i| (i.w as i32, i.h as i32));
    let icon_col = if iw > 0 { iw + ICON_GAP } else { 0 };
    let content_h = text_h.max(ih);
    let w = (2 + 2 * PAD_X + icon_col + text_w).max(bubble::MIN_ART);
    let h = (2 + 2 * PAD_Y + content_h).max(bubble::MIN_ART);
    let mut img = bubble::frame(w, h, 1, RIM, FILL);
    let top = 1 + PAD_Y + (h - 2 - 2 * PAD_Y - content_h) / 2;
    let text_y = top + (content_h - text_h) / 2;
    if let Some(ic) = &icon {
        // Small icons sit on the first line (cap row), large ones are centered.
        let iy = if ih <= pixfont::CELL_H { text_y + 1 } else { top + (content_h - ih) / 2 };
        let ix = 1 + PAD_X;
        for y in 0..ic.h as i32 {
            for x in 0..ic.w as i32 {
                let c = ic.get(x as u32, y as u32);
                if c >> 24 != 0 {
                    let i = ((iy + y) * w + ix + x) as usize;
                    img.px[i] = crate::gfx::over(img.px[i], c);
                }
            }
        }
    }
    let tx = 1 + PAD_X + icon_col;
    for (k, (tone, l)) in lines.iter().enumerate() {
        pixfont::draw(l, tx, text_y + k as i32 * pixfont::LINE_H, tone.color(), &mut img.px, w, h);
    }
    img
}

/// Body scaled to screen pixels (`unit` = whole pixel factor of the bubble).
pub fn render(n: &Notice, unit: i32) -> Image {
    let art = render_art(n);
    let u = unit.max(1) as u32;
    let mut out = Image::new(art.w * u, art.h * u);
    scale_into(&art, u, &mut out.px);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(c: u32) -> f64 {
        let ch = |s: u32| {
            let v = ((c >> s) & 0xFF) as f64 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(16) + 0.7152 * ch(8) + 0.0722 * ch(0)
    }

    fn contrast(a: u32, b: u32) -> f64 {
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn text_colors_meet_wcag_aa() {
        let mut all = vec![TEXT, MUTED, GOLD];
        all.extend(Rarity::ALL.iter().map(|&r| rarity_color(r)));
        for c in all {
            assert!(contrast(c, FILL) >= 4.5, "{c:08X}: {:.2}", contrast(c, FILL));
        }
        // Pill stands out on white, rim on black.
        assert!(contrast(FILL, 0xFFFFFFFF) >= 3.0);
        assert!(contrast(RIM, 0xFF000000) >= 3.0);
    }

    #[test]
    fn body_is_opaque_and_scaled_whole() {
        let n = Notice { icon: Icon::Trophy, lines: vec![(Tone::Head, "ACHIEVEMENT".into()), (Tone::Body, "Vielflieger".into())] };
        let a = render_art(&n);
        let b = render(&n, 3);
        assert_eq!((b.w, b.h), (a.w * 3, a.h * 3));
        // Inside the rim everything is opaque (no see-through pill).
        for y in 1..a.h - 1 {
            for x in 1..a.w - 1 {
                assert_eq!(a.get(x, y) >> 24, 0xFF, "{x},{y}");
            }
        }
        assert!(a.px.contains(&GOLD) && a.px.contains(&TEXT));
    }

    #[test]
    fn long_text_wraps_to_max_width() {
        let n = Notice::plain("Wecker: Teams-Meeting mit dem ganzen Team in fünf Minuten, Kaffee holen nicht vergessen");
        let a = render_art(&n);
        assert!(a.w as i32 <= 2 + 2 * PAD_X + MAX_TEXT_W);
        assert!(a.h as i32 > 3 * pixfont::LINE_H);
    }

    #[test]
    fn big_items_shrink_by_whole_factors() {
        let big = Rc::new(Image::new(40, 20));
        let i = icon_px(&Icon::Item(big)).unwrap();
        assert_eq!((i.w, i.h), (14, 7));
    }
}
