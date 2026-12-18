//! Preview sheet of the speech bubbles, rendered with the real code (pixel font, notice
//! layout, placement, tail). Run on demand:
//! `DC_PREVIEW_OUT=<file.png> cargo test -p pets preview -- --ignored`

use std::rc::Rc;

use companion_core::{Catalog, I18n, Lang, Rarity};
use desktop::Rect;

use crate::bubble::{self, Metrics, Pose};
use crate::gfx::{self, Image, over};
use crate::notice::{self, Icon, Notice, Tone};
use crate::{assets, pixfont};

const S: u32 = 3;
const SW: i32 = 520;
const SH: i32 = 310;
const BAR: i32 = 36;
const PAGE: u32 = 0xFF12_141B;

struct Ctx {
    cat: Catalog,
    de: I18n,
    en: I18n,
}

impl Ctx {
    fn t(&self, en: bool, k: &str) -> String {
        (if en { self.en.get(k) } else { self.de.get(k) }).to_string()
    }

    fn item(&self, id: &str) -> Option<Rc<Image>> {
        let it = self.cat.item(id)?;
        assets::load(it.base_dir.as_deref(), &it.sprite).and_then(|b| Image::from_png(&b)).map(Rc::new)
    }

    fn gift(&self, en: bool, id: &str, dup: bool) -> Notice {
        let it = self.cat.item(id).expect("item");
        let mut lines = vec![(Tone::Muted, self.t(en, "gift.got_label")), (Tone::Body, self.t(en, &it.name_key)), (Tone::Color(notice::rarity_color(it.rarity)), self.t(en, it.rarity.key()))];
        if dup {
            let i = if en { &self.en } else { &self.de };
            lines.push((Tone::Muted, i.fmt("gift.duplicate", &[("coins", "25")])));
        }
        Notice { icon: self.item(id).map_or(Icon::Gift, Icon::Item), lines }
    }

    fn ach(&self, en: bool, id: &str) -> Notice {
        let lines = vec![(Tone::Head, self.t(en, "achievement.title")), (Tone::Body, self.t(en, &format!("ach.{id}"))), (Tone::Muted, self.t(en, &format!("ach.{id}_desc")))];
        Notice { icon: Icon::Trophy, lines }
    }

    fn fmt(&self, en: bool, k: &str, args: &[(&str, &str)]) -> String {
        if en { self.en.fmt(k, args) } else { self.de.fmt(k, args) }
    }
}

fn put(dst: &mut Image, x0: i32, y0: i32, src: &Image) {
    for y in 0..src.h as i32 {
        for x in 0..src.w as i32 {
            let (dx, dy) = (x0 + x, y0 + y);
            if dx >= 0 && dy >= 0 && dx < dst.w as i32 && dy < dst.h as i32 {
                let i = (dy as u32 * dst.w + dx as u32) as usize;
                dst.px[i] = over(dst.px[i], src.get(x as u32, y as u32));
            }
        }
    }
}

fn fill(dst: &mut Image, r: Rect, c: u32) {
    for y in r.top.max(0)..r.bottom.min(dst.h as i32) {
        for x in r.left.max(0)..r.right.min(dst.w as i32) {
            dst.px[(y as u32 * dst.w + x as u32) as usize] = c;
        }
    }
}

fn text(dst: &mut Image, s: &str, x: i32, y: i32, c: u32, k: u32) {
    let w = pixfont::width(s).max(1);
    let mut tmp = Image::new(w as u32, pixfont::CELL_H as u32);
    pixfont::draw(s, 0, 0, c, &mut tmp.px, w, pixfont::CELL_H);
    let mut big = Image::new(tmp.w * k, tmp.h * k);
    gfx::scale_into(&tmp, k, &mut big.px);
    put(dst, x, y, &big);
}

enum Spot {
    Floor(i32),
    Ceiling(i32),
}

/// One desktop scene: background, pet, bubble placed by the real placement code.
fn scene(cx: &Ctx, dark: bool, animal: &str, spot: Spot, n: &Notice) -> Image {
    let mut img = Image::new(SW as u32, SH as u32);
    let (bg, win, line, bar) = if dark { (0xFF1E_2230, 0xFF2A_2F3D, 0xFF3A_4050, 0xFF14_161D) } else { (0xFFD6_DCE6, 0xFFFF_FFFF, 0xFFC4_CCD8, 0xFFEE_F1F5) };
    fill(&mut img, Rect::new(0, 0, SW, SH), bg);
    fill(&mut img, Rect::new(24, 26, 230, 200), win);
    for k in 0..5 {
        fill(&mut img, Rect::new(40, 50 + k * 22, 200 - k * 17, 56 + k * 22), line);
    }
    fill(&mut img, Rect::new(0, SH - BAR, SW, SH), bar);
    let def = cx.cat.animal(animal).expect("animal");
    let sheet = assets::animal_sheet(def);
    let cs = gfx::canvas_size(sheet.fs);
    let mut canvas = Image::new(cs, cs);
    let flip = matches!(spot, Spot::Ceiling(_));
    gfx::compose(&sheet, 0, 0, &[], false, flip, &mut canvas);
    let mut pet = Image::new(cs * S, cs * S);
    gfx::scale_into(&canvas, S, &mut pet.px);
    let (l, t, r, b) = gfx::opaque_bbox(&canvas).expect("sprite");
    let si = S as i32;
    let (px, py) = match spot {
        Spot::Floor(x) => (x - (cs * S) as i32 / 2, SH - BAR - b as i32 * si),
        Spot::Ceiling(x) => (x - (cs * S) as i32 / 2, -(t as i32) * si),
    };
    put(&mut img, px, py, &pet);
    let prect = Rect::new(px + l as i32 * si, py + t as i32 * si, px + r as i32 * si, py + b as i32 * si);
    let m = Metrics::for_scale(S);
    let body = notice::render(n, m.unit);
    let pose = if flip { Pose::Ceiling } else { Pose::Floor };
    let req = bubble::Req { pet: prect, pose, facing: 1, w: body.w as i32, h: body.h as i32, m, work: Rect::new(0, 0, SW, SH - BAR) };
    let pl = bubble::place(&req, &[]);
    let (w, h) = bubble::win_size(&body, pl.side, &m);
    let mut win_img = Image::new(w as u32, h as u32);
    bubble::draw(&body, pl.side, pl.tail_at, &m, notice::RIM, notice::FILL, &mut win_img.px);
    put(&mut img, pl.win.left, pl.win.top, &win_img);
    img
}

#[test]
#[ignore]
fn preview() {
    let out = std::env::var("DC_PREVIEW_OUT").expect("DC_PREVIEW_OUT");
    let (cat, _) = Catalog::load(None);
    let cx = Ctx { cat, de: I18n::load(Lang::De, None).0, en: I18n::load(Lang::En, None).0 };
    let bell = |en: bool, k: &str, label: &str| Notice::with(Icon::Bell, &cx.fmt(en, k, &[("label", label)]));
    let upd = |en: bool| Notice::with(Icon::Download, &cx.fmt(en, "update.available", &[("version", "0.2.0")]));
    let scenes: Vec<(&str, Image)> = vec![
        ("Wecker, hell, DE", scene(&cx, false, "cat", Spot::Floor(150), &bell(false, "alarm.ring", "Pause machen"))),
        ("Geschenk Selten, hell, DE", scene(&cx, false, "cat", Spot::Floor(300), &cx.gift(false, "tophat", false))),
        ("Achievement, hell, DE", scene(&cx, false, "cat", Spot::Floor(260), &cx.ach(false, "thrown_10"))),
        ("Erinnerung, dunkel, EN", scene(&cx, true, "duck", Spot::Floor(200), &bell(true, "alarm.reminder", "Stand-up meeting"))),
        ("Geschenk doppelt, dunkel, EN", scene(&cx, true, "duck", Spot::Floor(300), &cx.gift(true, "crown", true))),
        ("Achievement, dunkel, EN", scene(&cx, true, "duck", Spot::Floor(260), &cx.ach(true, "first_pet"))),
        ("Update, hell, DE (Umbruch)", scene(&cx, false, "cat", Spot::Floor(330), &upd(false))),
        ("Update, dunkel, EN", scene(&cx, true, "penguin", Spot::Floor(200), &upd(true))),
        ("Rechter Rand: Spitze verschoben, hell, DE", scene(&cx, false, "claude", Spot::Floor(495), &Notice::plain("Dieser Zettel ist ein Geschenk. Kein Umtausch."))),
        ("Decke, kopfueber, Blase unten, dunkel, DE", scene(&cx, true, "penguin", Spot::Ceiling(220), &cx.gift(false, "halo", false))),
        ("Linker Rand, dunkel, EN", scene(&cx, true, "cat", Spot::Floor(22), &Notice::plain("Have you tried turning it off and on again?"))),
        ("Langes Wort, hell, DE", scene(&cx, false, "duck", Spot::Floor(260), &bell(false, "alarm.reminder", "Steuererklärungsunterlagen zusammensuchen"))),
    ];
    let m = Metrics::for_scale(S);
    let rar = |en: bool| -> Vec<Image> {
        Rarity::ALL
            .iter()
            .filter_map(|&r| cx.cat.items.iter().find(|it| it.rarity == r && it.slot.is_some()).map(|it| notice::render(&cx.gift(en, &it.id, false), m.unit)))
            .collect()
    };
    let rows = [(false, rar(false)), (true, rar(true))];
    let cols = 3;
    let (gap, label) = (24, 30);
    let grid_h = (scenes.len() as i32 + cols - 1) / cols * (SH + label + gap);
    let row_h = rows.iter().map(|(_, v)| v.iter().map(|i| i.h as i32).max().unwrap_or(0)).max().unwrap_or(0) + 40;
    let total_w = cols * SW + (cols + 1) * gap;
    let mut page = Image::new(total_w as u32, (60 + grid_h + 2 * (row_h + label + gap)) as u32);
    let ph = page.h as i32;
    fill(&mut page, Rect::new(0, 0, total_w, ph), PAGE);
    text(&mut page, "10b MINIMAL: dunkle Pille, helle Kante, eigene Pixel-Schrift, Akzentfarben nur auf Dunkel", gap, 18, notice::GOLD, 2);
    for (k, (name, img)) in scenes.iter().enumerate() {
        let (c, r) = (k as i32 % cols, k as i32 / cols);
        let (x, y) = (gap + c * (SW + gap), 60 + r * (SH + label + gap));
        put(&mut page, x, y, img);
        text(&mut page, name, x, y + SH + 6, notice::MUTED, 2);
    }
    let mut y = 60 + grid_h;
    for (dark, imgs) in &rows {
        let bg = if *dark { 0xFF1E_2230 } else { 0xFFD6_DCE6 };
        fill(&mut page, Rect::new(gap, y, total_w - gap, y + row_h), bg);
        let mut x = gap + 16;
        for i in imgs {
            put(&mut page, x, y + 20, i);
            x += i.w as i32 + 16;
        }
        text(&mut page, if *dark { "Alle Seltenheiten, dunkel, EN" } else { "Alle Seltenheiten, hell, DE" }, gap, y + row_h + 6, notice::MUTED, 2);
        y += row_h + label + gap;
    }
    let mut buf = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut buf, page.w, page.h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let data: Vec<u8> = page.px.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8, 255]).collect();
        enc.write_header().unwrap().write_image_data(&data).unwrap();
    }
    std::fs::write(out, buf).unwrap();
}
