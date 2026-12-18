//! Claude's fake error messages: a small window in the own 8-bit look (pixel frame, pixel font, a
//! pixel bug), deliberately nothing like a real system dialog (no title bar buttons, no system icons).

use crate::gfx::Image;
use crate::pixfont;

const INK: u32 = 0xFF2B_2D36;
const PAPER: u32 = 0xFFF4_EEDC;
const SHADE: u32 = 0xFFC9_BFA4;
const HEAD: u32 = 0xFFE0_525A;
const HEAD_HI: u32 = 0xFFF0_8A8E;
const HEAD_TEXT: u32 = 0xFFFF_F6E8;
const BUTTON: u32 = 0xFFFF_D25A;
const MAX_TEXT_W: i32 = 120;
const PAD: i32 = 5;

/// Bug in the header, 7 x 6.
const BUG: [&str; 6] = [".#...#.", "..###..", "#.###.#", ".#####.", "#.###.#", "..#.#.."];

/// Body in art pixels; `None` if the pixel font cannot draw the text (caller falls back).
pub fn render_art(title: &str, text: &str) -> Option<Image> {
    if !pixfont::covers(title) || !pixfont::covers(text) {
        return None;
    }
    let lines = pixfont::wrap(text, MAX_TEXT_W);
    let text_w = lines.iter().map(|l| pixfont::width(l)).max().unwrap_or(0);
    let head_w = 7 + 4 + pixfont::width(title);
    let ok_w = pixfont::width("OK") + 8;
    let inner_w = text_w.max(head_w).max(ok_w);
    let w = inner_w + 2 * PAD + 4;
    let head_h = pixfont::LINE_H + 3;
    let body_h = lines.len() as i32 * pixfont::LINE_H + PAD + 4 + pixfont::LINE_H + 2;
    let h = 2 + head_h + body_h + 2 + 2;
    let mut img = Image::new(w as u32, h as u32);
    let mut rect = |x: i32, y: i32, rw: i32, rh: i32, c: u32| {
        for yy in y..y + rh {
            for xx in x..x + rw {
                if xx >= 0 && yy >= 0 && xx < w && yy < h {
                    img.px[(yy * w + xx) as usize] = c;
                }
            }
        }
    };
    // drop shadow (2 px, bottom right), then the window; corners cut for the pixel look
    rect(2, 2, w - 2, h - 2, 0x8020_1C18);
    let (ww, wh) = (w - 2, h - 2);
    rect(1, 0, ww - 2, wh, INK);
    rect(0, 1, ww, wh - 2, INK);
    rect(1, 1, ww - 2, wh - 2, PAPER);
    rect(1, 1, ww - 2, head_h, HEAD);
    rect(1, 1, ww - 2, 1, HEAD_HI);
    rect(1, 1 + head_h, ww - 2, 1, INK);
    rect(1, wh - 2, ww - 2, 1, SHADE);
    for (y, row) in BUG.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            if ch == b'#' {
                rect(1 + PAD + x as i32, 1 + (head_h - 6) / 2 + y as i32, 1, 1, HEAD_TEXT);
            }
        }
    }
    let ty = 2 + head_h + PAD - 2;
    let bx = w - 2 - 1 - PAD - ok_w;
    let by = ty + lines.len() as i32 * pixfont::LINE_H + 3;
    rect(bx, by, ok_w, pixfont::LINE_H + 1, INK);
    rect(bx + 1, by + 1, ok_w - 2, pixfont::LINE_H - 1, BUTTON);
    let buf = &mut img.px;
    pixfont::draw(title, 1 + PAD + 7 + 4, 1 + (head_h - pixfont::LINE_H) / 2 + 1, HEAD_TEXT, buf, w, h);
    for (k, l) in lines.iter().enumerate() {
        pixfont::draw(l, 1 + PAD, ty + k as i32 * pixfont::LINE_H, INK, buf, w, h);
    }
    pixfont::draw("OK", bx + 4, by + 1, INK, buf, w, h);
    Some(img)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_known_texts() {
        let img = render_art("FEHLER", "Error 418: Ich bin eine Teekanne.").expect("covered");
        assert!(img.w > 40 && img.h > 30);
        assert!(img.px.contains(&HEAD) && img.px.contains(&INK));
        assert!(render_art("ERROR", "会議").is_none());
    }
}
