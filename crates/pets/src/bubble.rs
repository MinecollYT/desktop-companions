//! Speech bubbles: placement next to a pet and drawing of the pixel tail.
//! Pure (no Win32), so every placement scenario is unit tested.
//!
//! Placement rules:
//! - The tail tip touches the visible sprite (head on the floor, belly side on the
//!   ceiling, the free side on a wall), so the bubble sits directly at the pet.
//! - The bubble stays completely inside the work area of the pet's monitor. Near an edge the
//!   body slides along the edge and the tail moves inside the body instead.
//! - No room on the preferred side: try the next side (above, beside, below).
//! - Several bubbles at once: slide sideways next to the others, else stack outward.

use desktop::Rect;
use crate::gfx::Image;

/// Where the bubble body is relative to the pet (the tail points the opposite way).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Above,
    Below,
    Left,
    Right,
}

impl Side {
    fn horizontal(self) -> bool {
        matches!(self, Side::Above | Side::Below)
    }
}

/// How the pet currently hangs in the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Floor,
    /// Upside down on the ceiling.
    Ceiling,
    /// Climbing; `right` = wall to the right of the pet.
    Wall { right: bool },
    /// Held, thrown or falling.
    Air,
}

/// Smallest body edge in bubble pixels (tail base plus the corners on both sides).
pub const MIN_ART: i32 = 13;

/// Sizes in physical pixels derived from the pet's pixel factor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Metrics {
    /// One "art pixel" of the bubble (border, tail steps).
    pub unit: i32,
    /// Tail length from the body edge to the tip.
    pub tail: i32,
    /// Smallest distance from the tail center to a body corner.
    pub margin: i32,
    /// Free space between two bubbles.
    pub gap: i32,
}

impl Metrics {
    pub fn for_scale(s: u32) -> Metrics {
        let unit = (s as i32 + 1) / 2;
        let tail = 3 * unit;
        Metrics { unit, tail, margin: (MIN_ART / 2) * unit, gap: 2 * unit }
    }

    /// Smallest body length along the tail edge, so the tail always fits.
    pub fn min_len(&self) -> i32 {
        MIN_ART * self.unit
    }
}

pub struct Req {
    /// Visible sprite box on screen.
    pub pet: Rect,
    pub pose: Pose,
    pub facing: i8,
    /// Body size (without tail).
    pub w: i32,
    pub h: i32,
    pub m: Metrics,
    /// Work area of the pet's monitor.
    pub work: Rect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub side: Side,
    pub body: Rect,
    /// Window = body plus tail.
    pub win: Rect,
    /// Tail center along the edge: from body left (above/below) or body top (left/right).
    pub tail_at: i32,
    /// Tail tip on screen.
    pub tip: (i32, i32),
}

fn opposite(s: Side) -> Side {
    match s {
        Side::Above => Side::Below,
        Side::Below => Side::Above,
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}

fn order(pose: Pose, facing: i8) -> [Side; 4] {
    let front = if facing >= 0 { Side::Right } else { Side::Left };
    match pose {
        Pose::Floor | Pose::Air => [Side::Above, front, opposite(front), Side::Below],
        Pose::Ceiling => [Side::Below, front, opposite(front), Side::Above],
        Pose::Wall { right } => {
            let away = if right { Side::Left } else { Side::Right };
            [away, Side::Above, Side::Below, opposite(away)]
        }
    }
}

/// Point the tail aims at: top/bottom center or the head height on the side.
fn target(r: &Req, side: Side) -> (i32, i32) {
    let p = &r.pet;
    let hx = (p.left + p.right) / 2;
    let hy = match r.pose {
        Pose::Ceiling => p.bottom - p.height() / 3,
        _ => p.top + p.height() / 3,
    };
    match side {
        Side::Above => (hx, p.top),
        Side::Below => (hx, p.bottom),
        Side::Left => (p.left, hy),
        Side::Right => (p.right, hy),
    }
}

fn ideal(r: &Req, side: Side) -> Rect {
    let (tx, ty) = target(r, side);
    let (w, h, t) = (r.w, r.h, r.m.tail);
    match side {
        Side::Above => Rect::new(tx - w / 2, ty - t - h, tx - w / 2 + w, ty - t),
        Side::Below => Rect::new(tx - w / 2, ty + t, tx - w / 2 + w, ty + t + h),
        Side::Left => Rect::new(tx - t - w, ty - h / 2, tx - t, ty - h / 2 + h),
        Side::Right => Rect::new(tx + t, ty - h / 2, tx + t + w, ty - h / 2 + h),
    }
}

fn shift(b: Rect, dx: i32, dy: i32) -> Rect {
    Rect::new(b.left + dx, b.top + dy, b.right + dx, b.bottom + dy)
}

/// Cross-axis position (left or top) and length of a body.
fn cross(b: &Rect, side: Side) -> (i32, i32) {
    if side.horizontal() { (b.left, b.width()) } else { (b.top, b.height()) }
}

fn set_cross(b: Rect, side: Side, pos: i32) -> Rect {
    let (cur, _) = cross(&b, side);
    if side.horizontal() { shift(b, pos - cur, 0) } else { shift(b, 0, pos - cur) }
}

fn clamp_cross(b: Rect, side: Side, work: &Rect) -> Rect {
    let (lo, hi) = if side.horizontal() { (work.left, work.right) } else { (work.top, work.bottom) };
    let (pos, len) = cross(&b, side);
    set_cross(b, side, pos.clamp(lo, (hi - len).max(lo)))
}

/// Keeps the body from crossing the near work edge (pet outside the work area, e.g.
/// on the screen floor below the taskbar); moving away from the pet is fine.
fn clamp_near(b: Rect, side: Side, work: &Rect) -> Rect {
    match side {
        Side::Above if b.bottom > work.bottom => shift(b, 0, work.bottom - b.bottom),
        Side::Below if b.top < work.top => shift(b, 0, work.top - b.top),
        Side::Left if b.right > work.right => shift(b, work.right - b.right, 0),
        Side::Right if b.left < work.left => shift(b, work.left - b.left, 0),
        _ => b,
    }
}

fn inside(b: &Rect, work: &Rect) -> bool {
    b.left >= work.left && b.top >= work.top && b.right <= work.right && b.bottom <= work.bottom
}

fn hits(b: &Rect, taken: &[Rect], gap: i32) -> Option<Rect> {
    taken.iter().copied().find(|t| Rect::new(t.left - gap, t.top - gap, t.right + gap, t.bottom + gap).intersect(b).is_some())
}

/// Tail position within the body; `true` if the tail can reach the target exactly.
fn tail_for(b: &Rect, side: Side, aim: i32, m: &Metrics) -> (i32, bool) {
    let (pos, len) = cross(b, side);
    let want = aim - pos;
    let at = want.clamp(m.margin, (len - m.margin).max(m.margin));
    (at, at == want)
}

fn win_of(b: &Rect, side: Side, t: i32) -> Rect {
    match side {
        Side::Above => Rect::new(b.left, b.top, b.right, b.bottom + t),
        Side::Below => Rect::new(b.left, b.top - t, b.right, b.bottom),
        Side::Left => Rect::new(b.left, b.top, b.right + t, b.bottom),
        Side::Right => Rect::new(b.left - t, b.top, b.right, b.bottom),
    }
}

/// Tries one side. `None` if the body does not fit into the work area there or other
/// bubbles are in the way. `stack` = may move away from the pet past other bubbles.
fn try_side(r: &Req, side: Side, taken: &[Rect], stack: bool) -> Option<Rect> {
    let (tx, ty) = target(r, side);
    let aim = if side.horizontal() { tx } else { ty };
    let (gap, t) = (r.m.gap, r.m.tail);
    let free = |b: &Rect| hits(&win_of(b, side, t), taken, gap).is_none();
    let base = clamp_near(clamp_cross(ideal(r, side), side, &r.work), side, &r.work);
    if !inside(&base, &r.work) {
        return None;
    }
    if free(&base) {
        return Some(base);
    }
    if !stack {
        // Slide along the edge past the other bubbles, as long as the tail still reaches.
        let (p0, len) = cross(&base, side);
        let mut best: Option<(i32, Rect)> = None;
        for o in taken {
            let (tp, tl) = cross(o, side);
            for p in [tp - gap - len, tp + tl + gap] {
                let b = clamp_cross(set_cross(base, side, p), side, &r.work);
                if !free(&b) || !tail_for(&b, side, aim, &r.m).1 {
                    continue;
                }
                let d = (cross(&b, side).0 - p0).abs();
                if best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, b));
                }
            }
        }
        return best.map(|(_, b)| b);
    }
    // Stack outward (away from the pet) past every bubble in the way.
    let mut b = base;
    for _ in 0..=taken.len() {
        let Some(o) = hits(&win_of(&b, side, t), taken, gap) else { break };
        b = match side {
            Side::Above => shift(b, 0, o.top - gap - t - b.bottom),
            Side::Below => shift(b, 0, o.bottom + gap + t - b.top),
            Side::Left => shift(b, o.left - gap - t - b.right, 0),
            Side::Right => shift(b, o.right + gap + t - b.left, 0),
        };
    }
    (inside(&b, &r.work) && free(&b)).then_some(b)
}

fn finish(r: &Req, side: Side, body: Rect) -> Place {
    let (tx, ty) = target(r, side);
    let aim = if side.horizontal() { tx } else { ty };
    let (tail_at, _) = tail_for(&body, side, aim, &r.m);
    let t = r.m.tail;
    let tip = match side {
        Side::Above => (body.left + tail_at, body.bottom + t),
        Side::Below => (body.left + tail_at, body.top - t),
        Side::Left => (body.right + t, body.top + tail_at),
        Side::Right => (body.left - t, body.top + tail_at),
    };
    Place { side, body, win: win_of(&body, side, t), tail_at, tip }
}

/// Places a bubble of the requested size at the pet. `taken` = windows of bubbles placed before.
pub fn place(r: &Req, taken: &[Rect]) -> Place {
    let sides = order(r.pose, r.facing);
    // 1. touching the pet, 2. stacked past other bubbles, 3. overlapping, 4. just clamped.
    for (list, stack) in [(taken, false), (taken, true), (&[][..], false)] {
        for side in sides {
            if let Some(b) = try_side(r, side, list, stack) {
                return finish(r, side, b);
            }
        }
    }
    let side = sides[0];
    let b = ideal(r, side);
    let x = b.left.clamp(r.work.left, (r.work.right - r.w).max(r.work.left));
    let y = b.top.clamp(r.work.top, (r.work.bottom - r.h).max(r.work.top));
    finish(r, side, Rect::new(x, y, x + r.w, y + r.h))
}

/// Window size for a body on `side`.
pub fn win_size(body: &Image, side: Side, m: &Metrics) -> (i32, i32) {
    let (w, h) = (body.w as i32, body.h as i32);
    if side.horizontal() { (w, h + m.tail) } else { (w + m.tail, h) }
}

/// Draws body plus stepped pixel tail into `out` (size from `win_size`).
/// The tail opens the body border where it joins and ends in a one-unit tip.
pub fn draw(body: &Image, side: Side, tail_at: i32, m: &Metrics, border: u32, bg: u32, out: &mut [u32]) {
    let (bw, bh) = (body.w as i32, body.h as i32);
    let (ww, wh) = win_size(body, side, m);
    out.fill(0);
    let (ox, oy) = match side {
        Side::Below => (0, m.tail),
        Side::Right => (m.tail, 0),
        _ => (0, 0),
    };
    for y in 0..bh {
        let row = &body.px[(y * bw) as usize..((y + 1) * bw) as usize];
        let o = ((y + oy) * ww + ox) as usize;
        out[o..o + bw as usize].copy_from_slice(row);
    }
    let u = m.unit;
    let n = m.tail / u;
    // (along the edge, outward from the edge) -> window pixel
    let map = |a: i32, o: i32| -> (i32, i32) {
        match side {
            Side::Above => (a, bh + o),
            Side::Below => (a, m.tail - 1 - o),
            Side::Left => (bw + o, a),
            Side::Right => (m.tail - 1 - o, a),
        }
    };
    let c0 = tail_at - u / 2;
    for j in 0..=n {
        let hw = n - j;
        for k in -hw..=hw {
            let col = if j == n || (j > 0 && k.abs() == hw) || (j == 0 && k.abs() == hw) { border } else { bg };
            for da in 0..u {
                for dout in 0..u {
                    let (x, y) = map(c0 + k * u + da, (j - 1) * u + dout);
                    if x >= 0 && y >= 0 && x < ww && y < wh {
                        out[(y * ww + x) as usize] = col;
                    }
                }
            }
        }
    }
}

/// Body image: filled box with a one-unit border and cut pixel corners.
/// `text` is drawn by the caller; this only shapes the frame (also used for tests).
pub fn frame(w: i32, h: i32, u: i32, border: u32, bg: u32) -> Image {
    let mut img = Image::new(w.max(1) as u32, h.max(1) as u32);
    for y in 0..h {
        for x in 0..w {
            let cx = x < u || x >= w - u;
            let cy = y < u || y >= h - u;
            let corner = cx && cy;
            // Inner corner pixel makes the stepped round corner.
            let edge = (x >= u && x < 2 * u || x >= w - 2 * u && x < w - u) && (y >= u && y < 2 * u || y >= h - 2 * u && y < h - u);
            img.px[(y * w + x) as usize] = if corner {
                0
            } else if cx || cy || edge {
                border
            } else {
                bg
            };
        }
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::monitor_at;
    use desktop::{Monitor, MonitorId};

    const WORK: Rect = Rect::new(0, 0, 1920, 1040);

    /// Sprite box of a pet standing with its feet at (x, y), `s` = pixel factor (26x22 art pixels).
    fn pet_at(x: i32, y: i32, s: i32) -> Rect {
        Rect::new(x - 13 * s, y - 22 * s, x + 13 * s, y)
    }

    fn req(pet: Rect, pose: Pose, s: u32, work: Rect) -> Req {
        let m = Metrics::for_scale(s);
        Req { pet, pose, facing: 1, w: 120 * s as i32, h: 22 * s as i32, m, work }
    }

    fn check(p: &Place, r: &Req) {
        assert!(inside(&p.win, &r.work), "window {:?} outside work {:?}", p.win, r.work);
        assert!(p.tail_at >= r.m.margin && p.tail_at <= cross(&p.body, p.side).1 - r.m.margin, "tail inside body");
        assert!(p.body.intersect(&r.pet).is_none(), "body covers the pet");
    }

    /// Tip touches the sprite edge at the aimed point.
    fn touches(p: &Place, r: &Req) {
        let (tx, ty) = target(r, p.side);
        assert_eq!(p.tip, (tx, ty), "tail tip on the pet");
    }

    #[test]
    fn taskbar_middle_above_head() {
        let r = req(pet_at(960, 1040, 3), Pose::Floor, 3, WORK);
        let p = place(&r, &[]);
        assert_eq!(p.side, Side::Above);
        check(&p, &r);
        touches(&p, &r);
        assert_eq!(p.body.left + p.body.width() / 2, 960, "centered over the pet");
        assert_eq!(p.win.bottom, r.pet.top, "directly on the head, no gap");
    }

    #[test]
    fn screen_edges_slide_body_keep_tail() {
        for x in [5, 13 * 3, 1915, 1920 - 13 * 3] {
            let r = req(pet_at(x, 1040, 3), Pose::Floor, 3, WORK);
            let p = place(&r, &[]);
            assert_eq!(p.side, Side::Above);
            check(&p, &r);
            assert!(p.body.left == 0 || p.body.right == 1920, "slid to the edge");
            // Tail as close to the head as the corner allows, always over the sprite.
            assert!(p.tip.0 >= r.pet.left && p.tip.0 <= r.pet.right, "tip over the sprite at x={x}");
        }
    }

    #[test]
    fn ceiling_upside_down_below() {
        let pet = Rect::new(900, 0, 978, 66);
        let r = req(pet, Pose::Ceiling, 3, WORK);
        let p = place(&r, &[]);
        assert_eq!(p.side, Side::Below);
        check(&p, &r);
        touches(&p, &r);
        assert_eq!(p.win.top, pet.bottom);
    }

    #[test]
    fn wall_climbing_beside() {
        // Right screen edge: wall to the right, bubble goes left.
        let pet = Rect::new(1920 - 66, 500, 1920, 578);
        let r = req(pet, Pose::Wall { right: true }, 3, WORK);
        let p = place(&r, &[]);
        assert_eq!(p.side, Side::Left);
        check(&p, &r);
        touches(&p, &r);
        // Left window edge: wall to the left, bubble goes right.
        let pet = Rect::new(0, 500, 66, 578);
        let r = req(pet, Pose::Wall { right: false }, 3, WORK);
        let p = place(&r, &[]);
        assert_eq!(p.side, Side::Right);
        check(&p, &r);
        touches(&p, &r);
    }

    #[test]
    fn no_room_above_goes_beside() {
        // On a window edge right under the top of the screen.
        let r = req(pet_at(600, 70, 3), Pose::Floor, 3, WORK);
        let p = place(&r, &[]);
        assert_eq!(p.side, Side::Right, "facing right");
        check(&p, &r);
        touches(&p, &r);
        // Same in the top right corner: the facing side has no room, the other side does.
        let r = req(pet_at(1900, 70, 3), Pose::Floor, 3, WORK);
        let p = place(&r, &[]);
        assert_eq!(p.side, Side::Left);
        check(&p, &r);
        // Corner with a huge bubble: only below is left.
        let mut r = req(pet_at(960, 70, 3), Pose::Floor, 3, WORK);
        r.w = 950;
        let p = place(&r, &[]);
        assert_eq!(p.side, Side::Below);
        check(&p, &r);
    }

    fn mon(id: isize, b: Rect, work: Rect, dpi: u32) -> Monitor {
        Monitor { id: MonitorId(id), bounds: b, work, dpi, primary: id == 1 }
    }

    #[test]
    fn second_and_third_monitor_and_border() {
        let mons = [
            mon(1, Rect::new(0, 0, 1920, 1080), Rect::new(0, 0, 1920, 1040), 96),
            mon(2, Rect::new(1920, 0, 4480, 1440), Rect::new(1920, 0, 4480, 1440), 144),
            mon(3, Rect::new(-1280, -200, 0, 824), Rect::new(-1280, -200, 0, 824), 96),
        ];
        // (pet foot point, expected monitor)
        for (x, y, id) in [(3000, 1440, 2), (1925, 1440, 2), (1915, 1040, 1), (-640, 824, 3), (-10, 824, 3)] {
            let pet = pet_at(x, y, 3);
            let c = ((pet.left + pet.right) / 2, (pet.top + pet.bottom) / 2);
            let m = monitor_at(&mons, c.0, c.1).unwrap();
            assert_eq!(m.id, MonitorId(id));
            let r = req(pet, Pose::Floor, 3, m.work);
            let p = place(&r, &[]);
            check(&p, &r);
            assert!(inside(&p.win, &m.bounds), "not spread over two monitors");
        }
    }

    #[test]
    fn dpi_per_monitor_scales_sizes() {
        // Same pet on a 100 % and a 250 % monitor: everything grows by whole units.
        for s in [1u32, 2, 3, 5] {
            let m = Metrics::for_scale(s);
            assert_eq!(m.tail % m.unit, 0);
            assert!(m.min_len() > 2 * m.tail);
            let r = req(pet_at(2500, 1440, s as i32), Pose::Floor, s, Rect::new(1920, 0, 4480, 1440));
            let p = place(&r, &[]);
            check(&p, &r);
            touches(&p, &r);
        }
    }

    #[test]
    fn big_scale_4_to_6() {
        for s in 4..=6u32 {
            for x in [10, 960, 1910] {
                let r = req(pet_at(x, 1040, s as i32), Pose::Floor, s, WORK);
                let p = place(&r, &[]);
                assert_eq!(p.side, Side::Above);
                check(&p, &r);
            }
            // Ceiling at 6x: still below and inside.
            let pet = Rect::new(800, 0, 800 + 26 * s as i32, 22 * s as i32);
            let r = req(pet, Pose::Ceiling, s, WORK);
            let p = place(&r, &[]);
            assert_eq!(p.side, Side::Below);
            check(&p, &r);
        }
    }

    #[test]
    fn several_pets_do_not_overlap() {
        // Three pets close together on the taskbar, all talk at once.
        let mut taken: Vec<Rect> = Vec::new();
        let mut places = Vec::new();
        for x in [900, 960, 1020, 1080] {
            let r = req(pet_at(x, 1040, 3), Pose::Floor, 3, WORK);
            let p = place(&r, &taken);
            check(&p, &r);
            taken.push(p.win);
            places.push(p);
        }
        for (i, a) in taken.iter().enumerate() {
            for b in &taken[i + 1..] {
                assert!(a.intersect(b).is_none(), "{a:?} overlaps {b:?}");
            }
        }
        // First bubble keeps its ideal spot.
        assert_eq!(places[0].win.bottom, pet_at(900, 1040, 3).top);
    }

    #[test]
    fn pets_far_apart_keep_ideal_spots() {
        let a = req(pet_at(300, 1040, 3), Pose::Floor, 3, WORK);
        let b = req(pet_at(1500, 1040, 3), Pose::Floor, 3, WORK);
        let pa = place(&a, &[]);
        let pb = place(&b, &[pa.win]);
        touches(&pa, &a);
        touches(&pb, &b);
    }

    #[test]
    fn follows_held_and_thrown_pet() {
        let mut last = None;
        // Pet carried across the screen and thrown towards the top.
        for (x, y) in [(500, 900), (520, 700), (700, 400), (900, 100), (950, 40)] {
            let r = req(pet_at(x, y, 3), Pose::Air, 3, WORK);
            let p = place(&r, &[]);
            check(&p, &r);
            if p.side == Side::Above {
                touches(&p, &r);
            }
            assert_ne!(Some(p.body), last, "moves with the pet");
            last = Some(p.body);
        }
    }

    #[test]
    fn taskbar_left_or_top_work_area() {
        // Taskbar left: work area starts at x = 62.
        let work = Rect::new(62, 0, 1920, 1080);
        let r = req(pet_at(70, 1080, 3), Pose::Floor, 3, work);
        let p = place(&r, &[]);
        check(&p, &r);
        assert_eq!(p.body.left, 62);
        // Taskbar top: work area starts at y = 48; pet standing right below it.
        let work = Rect::new(0, 48, 1920, 1080);
        let r = req(pet_at(960, 48 + 70, 3), Pose::Floor, 3, work);
        let p = place(&r, &[]);
        check(&p, &r);
        assert_ne!(p.side, Side::Above);
        // Pet on the screen floor below a bottom taskbar (outside the work area).
        let r = req(pet_at(960, 1080, 3), Pose::Floor, 3, WORK);
        let p = place(&r, &[]);
        assert_eq!(p.side, Side::Above);
        check(&p, &r);
        assert!(p.body.bottom <= 1040);
    }

    #[test]
    fn tail_drawn_at_offset_with_tip() {
        let m = Metrics::for_scale(4);
        let body = frame(100, 40, m.unit, 0xFF000000, 0xFFFFFFFF);
        for side in [Side::Above, Side::Below, Side::Left, Side::Right] {
            let (w, h) = win_size(&body, side, &m);
            let mut out = vec![0u32; (w * h) as usize];
            let at = if side.horizontal() { 30 } else { 20 };
            draw(&body, side, at, &m, 0xFF000000, 0xFFFFFFFF, &mut out);
            let px = |x: i32, y: i32| out[(y * w + x) as usize];
            // Tip pixel: last unit of the tail, centered on `at`.
            let (tx, ty) = match side {
                Side::Above => (at, h - 1),
                Side::Below => (at, 0),
                Side::Left => (w - 1, at),
                Side::Right => (0, at),
            };
            assert_eq!(px(tx, ty), 0xFF000000, "{side:?} tip");
            // Next to the tip it's transparent (pointed, not a flat block).
            let (nx, ny) = if side.horizontal() { (tx + m.unit * 2, ty) } else { (tx, ty + m.unit * 2) };
            assert_eq!(px(nx, ny), 0, "{side:?} pointed");
            // Opening: the body border is replaced with fill where the tail joins.
            let (ox, oy) = match side {
                Side::Above => (at, 40 - 1),
                Side::Below => (at, m.tail),
                Side::Left => (100 - 1, at),
                Side::Right => (m.tail, at),
            };
            assert_eq!(px(ox, oy), 0xFFFFFFFF, "{side:?} open joint");
        }
    }

    #[test]
    fn frame_has_cut_corners() {
        let f = frame(20, 10, 2, 1, 2);
        assert_eq!(f.get(0, 0), 0);
        assert_eq!(f.get(2, 0), 1);
        assert_eq!(f.get(10, 5), 2);
        assert_eq!(f.get(2, 2), 1, "inner corner pixel");
    }
}
