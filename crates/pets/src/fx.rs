//! Footprints and particles: all effects of one edge (same ground y) in ONE layered window.
//!
//! - Prints sit directly on the edge (2-4 px high), alternate left/right foot, vary opacity, offset,
//!   cut-off and smears, and fade by fraying (per-pixel random threshold instead of uniform alpha).
//! - Particles splash up on foot contact, fall with gravity and rest briefly on the edge.
//! - One window per edge exists only while effects live there. Rate: 30 fps while particles fly,
//!   otherwise 5 Hz for fraying, no timer without effects.
//!
//! Rasterization (`Layer::draw`) is platform independent and tested.

use std::rc::Rc;

use companion_core::{ParticleKind, Rng};

use crate::gfx::{Image, over, premul};
use crate::layered::Layered;

/// Particle rate (flying) and fray rate (only resting effects), in ms.
pub const FLY_MS: u32 = 33;
pub const FADE_MS: u32 = 200;

/// Window height above/below the edge in sprite pixels (particles fly up to ~14 px).
const UP: i32 = 18;
const DOWN: i32 = 6;
/// Grid for the window width (fewer DIB reallocations while walking).
const GRID: i32 = 64;
/// Hard limits per edge (oldest are dropped), independent of mod values.
const MAX_PARTS: usize = 256;
const MAX_STAMPS: usize = 512;

/// Print set of an animal (from `FootprintDef`, resolved once per species).
pub struct FootFx {
    pub sprites: Vec<Rc<Image>>,
    /// New format (single flat feet) instead of the old whole print.
    pub single: bool,
    pub trail: bool,
    pub spacing: f32,
    pub parts: Option<PartSpec>,
    /// Drip below the slime trail (from the thickest tile).
    pub drip: Option<Rc<Image>>,
}

pub struct PartSpec {
    pub kind: ParticleKind,
    /// premultiplied 0xAARRGGBB
    pub colors: Vec<u32>,
    pub count: u32,
}

/// Flight behavior per kind (sprite pixels, seconds).
struct Params {
    vy: (f32, f32),
    vx: f32,
    grav: f32,
    /// Rest time on the edge (0 = vanishes on impact).
    rest: f32,
    /// Maximum flight time (dust/sparks fade in the air).
    air: f32,
    size: (i32, i32),
    glow: bool,
}

fn params(k: ParticleKind) -> Params {
    use ParticleKind::*;
    let p = |vy, vx, grav, rest, air, size, glow| Params { vy, vx, grav, rest, air, size, glow };
    match k {
        Drop => p((40.0, 70.0), 26.0, 420.0, 0.8, 2.0, (1, 1), false),
        Mud => p((30.0, 52.0), 18.0, 460.0, 1.5, 2.0, (1, 2), false),
        Dust => p((8.0, 22.0), 16.0, 25.0, 0.6, 0.8, (1, 2), false),
        Sand => p((26.0, 46.0), 22.0, 400.0, 1.1, 2.0, (1, 1), false),
        Slime => p((20.0, 40.0), 12.0, 360.0, 1.9, 2.0, (1, 2), false),
        Spark => p((16.0, 46.0), 30.0, 60.0, 0.0, 0.55, (1, 1), true),
        Crumb => p((30.0, 54.0), 20.0, 430.0, 1.4, 2.0, (1, 2), false),
    }
}

struct Stamp {
    img: Rc<Image>,
    /// top left, screen pixels
    x: i32,
    y: i32,
    s: i32,
    mirror: bool,
    flip: bool,
    alpha: f32,
    /// Columns dropped left/right (in the sprite), top row dropped.
    cut_l: u32,
    cut_r: u32,
    cut_top: bool,
    /// Smear: copies in sprite pixels backwards (sign = direction).
    smear: i32,
    seed: u32,
    born: f32,
    life: f32,
}

struct Particle {
    x: f32,
    /// bottom edge
    y: f32,
    vx: f32,
    vy: f32,
    ground: f32,
    color: u32,
    size: i32,
    s: i32,
    born: f32,
    rest_at: Option<f32>,
    p: Params,
}

impl Particle {
    /// Opacity 0..1 at time t, None = dead.
    fn alpha(&self, t: f32) -> Option<f32> {
        let age = t - self.born;
        match self.rest_at {
            Some(r) => {
                let k = (t - r) / self.p.rest.max(0.01);
                (k < 1.0).then_some(if k < 0.5 { 1.0 } else { 1.0 - (k - 0.5) * 2.0 })
            }
            None if age >= self.p.air => None,
            // dust/sparks fade in the air
            None if self.p.grav < 100.0 => Some(1.0 - age / self.p.air),
            None => Some(1.0),
        }
    }
}

/// All effects of one edge.
struct Layer {
    edge: i32,
    win: Option<Layered>,
    /// window rectangle (screen)
    x0: i32,
    x1: i32,
    smax: i32,
    stamps: Vec<Stamp>,
    parts: Vec<Particle>,
    /// Cached prints (redrawn every FADE_MS only), particles are drawn over it per frame.
    base: Vec<u32>,
    base_t: f32,
    base_dirty: bool,
    /// Ground at the edge is dark (sampled once on creation): brighter prints and particles,
    /// prints get a subtle light rim on top.
    dark: bool,
}

/// Lighten a premultiplied color towards white (k = 0..1), alpha unchanged.
#[inline]
fn lighten(c: u32, k: f32) -> u32 {
    let a = c >> 24;
    let k = (k.clamp(0.0, 1.0) * 256.0) as u32;
    let ch = |sh: u32| {
        let v = (c >> sh) & 0xFF;
        (v + ((a.saturating_sub(v) * k) >> 8)).min(a) << sh
    };
    (a << 24) | ch(16) | ch(8) | ch(0)
}

/// Raise the opacity of a premultiplied color by factor f (all channels scale together).
#[inline]
fn boost(c: u32, f: f32) -> u32 {
    let ch = |sh: u32| ((((c >> sh) & 0xFF) as f32 * f).min(255.0) as u32) << sh;
    ch(24) | ch(16) | ch(8) | ch(0)
}

/// Below this mean luminance (0..1) the ground counts as dark.
const DARK_LUMA: f32 = 0.35;

/// Pixel hash for the fray threshold (0..1).
#[inline]
fn hash01(seed: u32, x: u32, y: u32) -> f32 {
    let mut h = seed ^ x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

#[inline]
fn scale_alpha(c: u32, k: f32) -> u32 {
    let k = (k.clamp(0.0, 1.0) * 256.0) as u32;
    let ch = |sh: u32| ((((c >> sh) & 0xFF) * k) >> 8) << sh;
    ch(24) | ch(16) | ch(8) | ch(0)
}

impl Layer {
    fn push_stamp(&mut self, st: Stamp) {
        self.base_dirty = true;
        if self.stamps.len() >= MAX_STAMPS {
            self.stamps.remove(0);
        }
        self.stamps.push(st);
    }

    fn top(&self) -> i32 {
        self.edge - UP * self.smax
    }

    fn height(&self) -> i32 {
        (UP + DOWN) * self.smax
    }

    fn reserve(&mut self, x0: i32, x1: i32, s: i32) {
        let pad = 24 * s;
        let (a, b) = ((x0 - pad).div_euclid(GRID) * GRID, (x1 + pad + GRID - 1).div_euclid(GRID) * GRID);
        let old = (self.x0, self.x1, self.smax);
        if self.stamps.is_empty() && self.parts.is_empty() {
            self.x0 = a;
            self.x1 = b;
        } else {
            self.x0 = self.x0.min(a);
            self.x1 = self.x1.max(b);
        }
        self.smax = self.smax.max(s);
        self.base_dirty |= old != (self.x0, self.x1, self.smax);
    }

    /// Draw effects at time t into `buf` (width x1-x0, height `height`).
    #[cfg(test)]
    fn draw(&self, t: f32, buf: &mut [u32]) {
        buf.fill(0);
        self.draw_stamps(t, buf);
        self.draw_parts(t, buf);
    }

    /// Redraw prints into the cache when due (new, resized, fray rate).
    fn refresh_base(&mut self, t: f32) {
        let n = ((self.x1 - self.x0) * self.height()) as usize;
        if !self.base_dirty && self.base.len() == n && t - self.base_t < FADE_MS as f32 / 1000.0 {
            return;
        }
        let mut base = std::mem::take(&mut self.base);
        base.clear();
        base.resize(n, 0);
        self.draw_stamps(t, &mut base);
        self.base = base;
        self.base_t = t;
        self.base_dirty = false;
    }

    fn put_fn<'a>(&self, buf: &'a mut [u32]) -> impl FnMut(i32, i32, u32) + 'a {
        let w = self.x1 - self.x0;
        let h = self.height();
        let (x0, top) = (self.x0, self.top());
        move |x: i32, y: i32, c: u32| {
            let (lx, ly) = (x - x0, y - top);
            if lx >= 0 && ly >= 0 && lx < w && ly < h {
                let i = (ly * w + lx) as usize;
                buf[i] = over(buf[i], c);
            }
        }
    }

    fn draw_stamps(&self, t: f32, buf: &mut [u32]) {
        let w = self.x1 - self.x0;
        let h = self.height();
        let top = self.top();
        let mut put = |x: i32, y: i32, c: u32| {
            let (lx, ly) = (x - self.x0, y - top);
            if lx >= 0 && ly >= 0 && lx < w && ly < h {
                let i = (ly * w + lx) as usize;
                buf[i] = over(buf[i], c);
            }
        };
        for st in &self.stamps {
            let k = ((t - st.born) / st.life).clamp(0.0, 1.0);
            let (iw, ih) = (st.img.w, st.img.h);
            let s = st.s;
            for sy in 0..ih {
                if st.cut_top && sy == 0 {
                    continue;
                }
                for sx in st.cut_l..iw.saturating_sub(st.cut_r) {
                    let c = st.img.get(sx, sy);
                    if c >> 24 == 0 {
                        continue;
                    }
                    // border pixels go first: fray from the outside in
                    let edge = sx == st.cut_l || sx + 1 == iw - st.cut_r || sy == 0 || sy + 1 == ih;
                    let thr = hash01(st.seed, sx, sy) * if edge { 0.75 } else { 1.0 };
                    if thr < k {
                        continue;
                    }
                    let c = if self.dark { boost(lighten(c, 0.75), 1.5) } else { c };
                    let c = scale_alpha(c, st.alpha * (1.0 - 0.4 * k));
                    let dx = if st.mirror { iw - 1 - sx } else { sx } as i32;
                    let dy = if st.flip { ih - 1 - sy } else { sy } as i32;
                    // dark ground: 1 px light rim above the top of the print
                    let above = if st.flip { sy + 1 < ih && st.img.get(sx, sy + 1) >> 24 != 0 } else { sy > 0 && st.img.get(sx, sy - 1) >> 24 != 0 };
                    if self.dark && !above {
                        let rim = scale_alpha(0xFFFF_FFFF, 0.3 * st.alpha * (1.0 - k));
                        let (ox, oy) = (st.x + dx * s, st.y + (dy - 1) * s);
                        for yy in 0..s {
                            for xx in 0..s {
                                put(ox + xx, oy + yy, rim);
                            }
                        }
                    }
                    for (n, a) in std::iter::once((0, 1.0)).chain((1..=st.smear.abs()).map(|n| (n, 0.35 / n as f32))) {
                        let cc = if n == 0 { c } else { scale_alpha(c, a) };
                        let ox = st.x + (dx + n * st.smear.signum()) * s;
                        let oy = st.y + dy * s;
                        for yy in 0..s {
                            for xx in 0..s {
                                put(ox + xx, oy + yy, cc);
                            }
                        }
                    }
                }
            }
        }
    }

    fn draw_parts(&self, t: f32, buf: &mut [u32]) {
        let mut put = self.put_fn(buf);
        for p in &self.parts {
            let Some(a) = p.alpha(t) else { continue };
            let mut a = a;
            if p.p.glow {
                a *= 0.65 + 0.35 * hash01(p.born.to_bits(), (t * 24.0) as u32, 0);
            }
            let base = if self.dark && !p.p.glow { boost(lighten(p.color, 0.4), 1.3) } else { p.color };
            let c = scale_alpha(base, a);
            let sz = p.size;
            let (x, y) = (p.x.round() as i32, p.y.round() as i32 - sz);
            if p.p.glow {
                let halo = scale_alpha(p.color, a * 0.35);
                let g = p.s;
                for yy in -g..sz + g {
                    for xx in -g..sz + g {
                        let inner = (0..sz).contains(&yy) && (0..sz).contains(&xx);
                        let corner = !(0..sz).contains(&yy) && !(0..sz).contains(&xx);
                        if !inner && !corner {
                            put(x + xx, y + yy, halo);
                        }
                    }
                }
            }
            for yy in 0..sz {
                for xx in 0..sz {
                    put(x + xx, y + yy, c);
                }
            }
        }
    }

    /// Physics up to t, remove dead ones. Returns whether anything is still flying.
    fn advance(&mut self, t: f32, dt: f32) -> bool {
        let n = self.stamps.len();
        self.stamps.retain(|s| t - s.born < s.life);
        self.base_dirty |= n != self.stamps.len();
        let mut flying = false;
        for p in &mut self.parts {
            if p.rest_at.is_some() {
                continue;
            }
            let s = p.s as f32;
            p.vy += p.p.grav * s * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            if p.y >= p.ground && p.vy > 0.0 {
                p.y = p.ground;
                if p.p.rest > 0.0 {
                    p.rest_at = Some(t);
                    p.vx = 0.0;
                    p.vy = 0.0;
                } else {
                    p.born = f32::NEG_INFINITY; // dies
                }
            }
        }
        self.parts.retain(|p| p.born.is_finite() && p.alpha(t).is_some());
        for p in &self.parts {
            flying |= p.rest_at.is_none();
        }
        flying
    }
}

/// Mean luminance (0..1) of a screen rectangle (x, y, w, h), None = unknown.
pub type Sampler = fn(i32, i32, i32, i32) -> Option<f32>;

pub struct Fx {
    layers: Vec<Layer>,
    pub sampler: Sampler,
    rng: Rng,
    start: std::time::Instant,
    last: f32,
    pub fade_secs: f32,
    /// Caller must raise the pet windows again (new effect window).
    pub raised: bool,
}

/// How a print is placed.
pub struct StepArgs<'a> {
    pub foot: &'a FootFx,
    /// foot point, screen
    pub x: f32,
    pub edge: i32,
    pub facing: i8,
    pub s: i32,
    /// 0 = left (far) foot, 1 = right (near) foot
    pub side: u8,
    /// Index of the last variant (not repeated directly), gets updated.
    pub last_var: &'a mut usize,
    pub run: bool,
}

impl Fx {
    pub fn new(seed: u64) -> Fx {
        Fx { layers: Vec::new(), sampler: crate::layered::screen_luma, rng: Rng::new(seed), start: std::time::Instant::now(), last: 0.0, fade_secs: 8.0, raised: false }
    }

    fn now(&self) -> f32 {
        self.start.elapsed().as_secs_f32()
    }

    /// Effect layer of an edge; on creation the luminance at the edge is sampled once
    /// (small strip around `x`, no continuous sampling).
    fn layer(layers: &mut Vec<Layer>, edge: i32, x: i32, sampler: Sampler) -> &mut Layer {
        match layers.iter().position(|l| l.edge == edge) {
            Some(i) => &mut layers[i],
            None => {
                let dark = sampler(x - 48, edge - 3, 96, 4).is_some_and(|l| l < DARK_LUMA);
                layers.push(Layer { edge, win: None, x0: 0, x1: 0, smax: 1, stamps: Vec::new(), parts: Vec::new(), base: Vec::new(), base_t: 0.0, base_dirty: true, dark });
                layers.last_mut().unwrap()
            }
        }
    }

    /// A foot touches down: print (step mode) plus particles.
    pub fn step(&mut self, a: StepArgs) {
        let t = self.now();
        let StepArgs { foot, x, edge, facing, s, side, last_var, run } = a;
        let fade = self.fade_secs;
        let r = &mut self.rng;
        let mut stamp = None;
        if !foot.trail && !foot.sprites.is_empty() {
            let n = foot.sprites.len();
            let mut v = r.below(n);
            if n > 1 && v == *last_var {
                v = (v + 1 + r.below(n - 1)) % n;
            }
            *last_var = v;
            let img = foot.sprites[v].clone();
            let (iw, ih) = (img.w as i32, img.h as i32);
            let fx = x + facing as f32 * 2.0 * s as f32 + r.range_f32(-1.5, 1.5) * s as f32;
            let left = fx.round() as i32 - iw * s / 2;
            let (y, flip) = if foot.single {
                // far foot ends one row below the edge, near foot one further (flipped)
                let bottom = edge + (1 + side as i32) * s;
                (bottom - ih * s, side == 1)
            } else {
                let empty = img.empty_rows_bottom(0, 0, img.w, img.h) as i32;
                (edge - ih * s + empty * s, false)
            };
            let partial = foot.single && r.chance(0.3);
            let cut = if partial { 1 + r.below(2) as u32 } else { 0 };
            let heel = r.chance(0.5);
            stamp = Some(Stamp {
                img,
                x: left,
                y,
                s,
                mirror: facing < 0,
                flip,
                alpha: r.range_f32(0.75, 1.0),
                cut_l: if heel { cut } else { 0 },
                cut_r: if heel { 0 } else { cut },
                cut_top: foot.single && ih >= 3 && r.chance(0.15),
                smear: if foot.single && r.chance(0.12) { -(facing as i32) * (2 + r.below(2) as i32) } else { 0 },
                seed: r.next_u32(),
                born: t,
                life: fade * r.range_f32(0.8, 1.2),
            });
        }
        let parts = foot.parts.as_ref().map(|ps| {
            let c = ps.count.clamp(1, 16);
            let n = if run { c.saturating_add(r.below(3) as u32) } else { (c - 1).saturating_add(r.below(2) as u32) };
            (ps, n.max(1))
        });
        let fxx = x + facing as f32 * 2.0 * s as f32;
        let l = Self::layer(&mut self.layers, edge, fxx as i32, self.sampler);
        if let Some(st) = stamp {
            l.reserve(st.x, st.x + st.img.w as i32 * s, s);
            l.push_stamp(st);
        }
        if let Some((ps, n)) = parts {
            Self::spray(l, &mut self.rng, ps, n, fxx, edge, -facing as f32, s, t, false);
        }
    }

    /// Slime trail: one tile at a grid position (thickness wanders between neighbor variants).
    pub fn trail(&mut self, foot: &FootFx, x: f32, edge: i32, s: i32, var: &mut usize, last_tile: &mut Option<(i32, i32)>) {
        if foot.sprites.is_empty() {
            return;
        }
        let step = ((foot.spacing * s as f32).round() as i32).max(1);
        let left = (x.round() as i32).div_euclid(step) * step;
        if *last_tile == Some((left, edge)) {
            return;
        }
        *last_tile = Some((left, edge));
        let t = self.now();
        let fade = self.fade_secs;
        let r = &mut self.rng;
        let n = foot.sprites.len();
        let roll = r.below(3) as i32 - 1;
        *var = (*var as i32 + roll).clamp(0, n as i32 - 1) as usize;
        let img = foot.sprites[*var].clone();
        let st = Stamp {
            x: left,
            y: edge - s,
            s,
            mirror: false,
            flip: false,
            alpha: r.range_f32(0.75, 1.0),
            cut_l: 0,
            cut_r: 0,
            cut_top: false,
            smear: 0,
            seed: r.next_u32(),
            born: t,
            life: fade * r.range_f32(0.85, 1.15),
            img: img.clone(),
        };
        let drip = foot.drip.as_ref().filter(|_| r.chance(0.12)).map(|d| Stamp {
            img: d.clone(),
            x: left + r.below(img.w as usize) as i32 * s,
            y: edge - s + img.h as i32 * s,
            s,
            mirror: false,
            flip: false,
            alpha: r.range_f32(0.7, 1.0),
            cut_l: 0,
            cut_r: 0,
            cut_top: false,
            smear: 0,
            seed: r.next_u32(),
            born: t,
            life: fade * r.range_f32(0.9, 1.3),
        });
        let l = Self::layer(&mut self.layers, edge, left, self.sampler);
        l.reserve(left, left + img.w as i32 * s, s);
        l.push_stamp(st);
        if let Some(d) = drip {
            l.push_stamp(d);
        }
    }

    /// Landing after fall/throw: bigger cloud in both directions.
    pub fn land(&mut self, foot: &FootFx, x: f32, edge: i32, s: i32) {
        let Some(ps) = foot.parts.as_ref() else { return };
        let t = self.now();
        let n = ps.count.clamp(1, 16).saturating_mul(3);
        let l = Self::layer(&mut self.layers, edge, x as i32, self.sampler);
        Self::spray(l, &mut self.rng, ps, n, x, edge, 0.0, s, t, true);
    }

    /// Short burst of particles of one kind and color set (puddle splash, crumbs of an eaten note).
    pub fn burst(&mut self, kind: ParticleKind, colors: &[u32], n: u32, x: f32, edge: i32, s: i32) {
        let ps = PartSpec { kind, colors: colors.to_vec(), count: n };
        let t = self.now();
        let l = Self::layer(&mut self.layers, edge, x as i32, self.sampler);
        Self::spray(l, &mut self.rng, &ps, n, x, edge, 0.0, s, t, true);
    }

    /// Short-lived puddle (flat water stamp) on the edge, `life` in seconds.
    pub fn puddle(&mut self, x: f32, edge: i32, s: i32, life: f32) {
        let img = Rc::new(puddle_img());
        let t = self.now();
        let left = x.round() as i32 - img.w as i32 * s / 2;
        let st = Stamp {
            x: left,
            y: edge - s,
            s,
            mirror: false,
            flip: false,
            alpha: 0.9,
            cut_l: 0,
            cut_r: 0,
            cut_top: false,
            smear: 0,
            seed: self.rng.next_u32(),
            born: t,
            life,
            img: img.clone(),
        };
        let l = Self::layer(&mut self.layers, edge, left, self.sampler);
        l.reserve(left, left + img.w as i32 * s, s);
        l.push_stamp(st);
    }

    #[allow(clippy::too_many_arguments)]
    fn spray(l: &mut Layer, r: &mut Rng, ps: &PartSpec, n: u32, x: f32, edge: i32, back: f32, s: i32, t: f32, big: bool) {
        if ps.colors.is_empty() {
            return;
        }
        let sf = s as f32;
        l.reserve(x as i32 - 20 * s, x as i32 + 20 * s, s);
        let n = (n as usize).min(MAX_PARTS);
        let over = (l.parts.len() + n).saturating_sub(MAX_PARTS);
        l.parts.drain(..over.min(l.parts.len()));
        for _ in 0..n {
            let p = params(ps.kind);
            // landing: cloud under the whole body, flies outwards (otherwise the pet hides it)
            let off = if big { r.range_f32(-10.0, 10.0) } else { r.range_f32(-2.0, 2.0) };
            let vx = if big {
                off.signum() * r.range_f32(0.4, 1.5) * p.vx
            } else {
                back * r.range_f32(0.3, 1.0) * p.vx + r.range_f32(-0.3, 0.3) * p.vx
            };
            let vy = -r.range_f32(p.vy.0, p.vy.1) * if big { 1.15 } else { 1.0 };
            let size = (p.size.0 + r.below((p.size.1 - p.size.0 + 1) as usize) as i32) * s;
            l.parts.push(Particle {
                x: x + off * sf,
                y: edge as f32,
                vx: vx * sf,
                vy: vy * sf,
                ground: edge as f32,
                color: ps.colors[r.below(ps.colors.len())],
                size,
                s,
                born: t - r.range_f32(0.0, 0.03),
                rest_at: None,
                p: Params { rest: p.rest * r.range_f32(0.7, 1.3), ..p },
            });
        }
    }

    /// Simulate and redraw all windows. Returns the next interval in ms, None = no effects left
    /// (all windows gone).
    pub fn update(&mut self, class: &[u16]) -> Option<u32> {
        let t = self.now();
        let dt = (t - self.last).clamp(0.0, 0.1);
        self.last = t;
        let mut flying = false;
        let mut raised = false;
        self.layers.retain_mut(|l| {
            flying |= l.advance(t, dt);
            if l.stamps.is_empty() && l.parts.is_empty() {
                return false;
            }
            let (w, h) = (l.x1 - l.x0, l.height());
            let mut win = l.win.take().unwrap_or_else(|| {
                raised = true;
                Layered::new(class, w, h, true)
            });
            win.resize(w, h);
            l.refresh_base(t);
            let buf = win.buf();
            buf.copy_from_slice(&l.base);
            l.draw_parts(t, buf);
            win.present(l.x0, l.top(), 255);
            l.win = Some(win);
            true
        });
        self.raised |= raised;
        if self.layers.is_empty() {
            None
        } else if flying {
            Some(FLY_MS)
        } else {
            Some(FADE_MS)
        }
    }

    /// Remove everything now (footprints off, focus, quit).
    pub fn clear(&mut self) {
        self.layers.clear();
    }
}

/// Water puddle, 18 x 3 sprite pixels.
fn puddle_img() -> Image {
    const ROWS: [&str; 3] = ["...aabbbbbbbbaa...", ".abbbccbbbbbbbbba.", "aabbbbbbbbbbccbbaa"];
    let mut img = Image::new(18, 3);
    for (y, row) in ROWS.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            let c = match ch {
                b'a' => premul(0x7f, 0xb8, 0xdc, 200),
                b'b' => premul(0x9f, 0xd3, 0xef, 230),
                b'c' => premul(0xe4, 0xf4, 0xfc, 255),
                _ => 0,
            };
            img.px[y * 18 + x] = c;
        }
    }
    img
}

/// Water drop colors (splash), premultiplied.
pub fn water() -> [u32; 3] {
    [premul(0x9f, 0xd3, 0xef, 255), premul(0xc9, 0xe8, 0xf8, 255), premul(0x7f, 0xb8, 0xdc, 255)]
}

/// Colors from the mod definition (invalid ones are ignored).
#[cfg(test)]
pub fn colors(list: &[String]) -> Vec<u32> {
    colors_recolored(list, &companion_core::Recolor::default())
}

/// Colors from the mod definition in the pet's color variant (invalid ones are ignored).
pub fn colors_recolored(list: &[String], rc: &companion_core::Recolor) -> Vec<u32> {
    list.iter()
        .filter_map(|c| companion_core::parse_color(c))
        .map(|[r, g, b, a]| {
            let (r, g, b) = rc.map(r, g, b);
            premul(r, g, b, a)
        })
        .collect()
}

/// Drip for the slime trail: 1x2 in the color of the bottom row of the thickest tile.
pub fn drip_from(tile: &Image) -> Image {
    let y = tile.h - 1;
    let c = (0..tile.w).map(|x| tile.get(x, y)).find(|c| c >> 24 != 0).unwrap_or(0x9080_60C0);
    Image { w: 1, h: 2, px: vec![c, scale_alpha(c, 0.6)] }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn foot(single: bool) -> FootFx {
        let img = Rc::new(Image { w: 4, h: 2, px: vec![0xFF00_0000; 8] });
        FootFx {
            sprites: vec![img.clone(), img.clone(), img],
            single,
            trail: false,
            spacing: 4.0,
            parts: Some(PartSpec { kind: ParticleKind::Sand, colors: vec![0xFFFF_FFFF], count: 4 }),
            drip: None,
        }
    }

    fn layer() -> Layer {
        Layer { edge: 100, win: None, x0: 0, x1: 0, smax: 1, stamps: Vec::new(), parts: Vec::new(), base: Vec::new(), base_t: 0.0, base_dirty: true, dark: false }
    }

    #[test]
    fn stamp_sits_on_edge_and_frays() {
        let mut fx = Fx::new(1);
        let f = foot(true);
        let mut lv = 0;
        fx.step(StepArgs { foot: &f, x: 200.0, edge: 100, facing: 1, s: 1, side: 0, last_var: &mut lv, run: false });
        let l = &fx.layers[0];
        let st = &l.stamps[0];
        // far foot: bottom one row below the edge, i.e. on the edge
        assert_eq!(st.y + 2, 101);
        assert!(!l.parts.is_empty() && l.parts.len() <= 4);
        // fraying: visible pixel count drops monotonically, not all at once
        let (w, h) = ((l.x1 - l.x0) as usize, l.height() as usize);
        let mut buf = vec![0u32; w * h];
        let mut l2 = layer();
        l2.x0 = l.x0;
        l2.x1 = l.x1;
        l2.stamps.push(Stamp { life: 10.0, born: 0.0, ..clone_stamp(st) });
        let mut last = usize::MAX;
        let mut counts = Vec::new();
        for k in 0..=10 {
            l2.draw(k as f32, &mut buf);
            let n = buf.iter().filter(|&&c| c >> 24 != 0).count();
            assert!(n <= last);
            last = n;
            counts.push(n);
        }
        assert!(counts[0] > 0 && counts[10] == 0);
        assert!(counts[5] > 0 && counts[5] < counts[0], "{counts:?}");
    }

    fn clone_stamp(s: &Stamp) -> Stamp {
        Stamp { img: s.img.clone(), smear: 0, cut_top: false, cut_l: 0, cut_r: 0, alpha: 1.0, ..*s }
    }

    #[test]
    fn particles_fall_rest_and_die() {
        let mut l = layer();
        let mut r = Rng::new(3);
        let ps = PartSpec { kind: ParticleKind::Drop, colors: vec![0xFFFF_FFFF], count: 4 };
        Fx::spray(&mut l, &mut r, &ps, 4, 50.0, 100, -1.0, 2, 0.0, false);
        assert_eq!(l.parts.len(), 4);
        let mut t = 0.0;
        let mut flew_up = false;
        while t < 0.5 {
            t += 0.033;
            l.advance(t, 0.033);
            flew_up |= l.parts.iter().any(|p| p.y < 99.0);
        }
        assert!(flew_up);
        assert!(l.parts.iter().all(|p| p.rest_at.is_some() && p.y == 100.0));
        while t < 5.0 {
            t += 0.2;
            l.advance(t, 0.1);
        }
        assert!(l.parts.is_empty());
    }

    #[test]
    fn particle_cap() {
        let mut l = layer();
        let mut r = Rng::new(5);
        let ps = PartSpec { kind: ParticleKind::Dust, colors: vec![0xFFFF_FFFF], count: u32::MAX };
        for _ in 0..10 {
            Fx::spray(&mut l, &mut r, &ps, u32::MAX, 50.0, 100, 1.0, 1, 0.0, true);
        }
        assert!(l.parts.len() <= MAX_PARTS);
        let mut fx = Fx::new(1);
        let f = FootFx { parts: Some(ps), ..foot(true) };
        fx.land(&f, 10.0, 100, 1);
        let mut lv = 0;
        fx.step(StepArgs { foot: &f, x: 0.0, edge: 100, facing: 1, s: 1, side: 0, last_var: &mut lv, run: true });
        assert!(fx.layers[0].parts.len() <= MAX_PARTS);
    }

    #[test]
    fn sparks_never_rest() {
        let mut l = layer();
        let mut r = Rng::new(4);
        let ps = PartSpec { kind: ParticleKind::Spark, colors: vec![0xFFFF_FFFF], count: 4 };
        Fx::spray(&mut l, &mut r, &ps, 6, 50.0, 100, 1.0, 1, 0.0, true);
        let mut t = 0.0;
        while t < 1.0 {
            t += 0.033;
            l.advance(t, 0.033);
            assert!(l.parts.iter().all(|p| p.rest_at.is_none()));
        }
        assert!(l.parts.is_empty());
    }

    #[test]
    fn variants_alternate_and_vary() {
        let mut fx = Fx::new(9);
        let f = foot(true);
        let mut lv = 0;
        let mut prev = usize::MAX;
        for i in 0..40 {
            fx.step(StepArgs { foot: &f, x: 200.0 + i as f32 * 7.0, edge: 100, facing: -1, s: 2, side: (i % 2) as u8, last_var: &mut lv, run: true });
            assert_ne!(lv, prev);
            prev = lv;
        }
        let st = &fx.layers[0].stamps;
        assert!(st.iter().any(|s| s.flip) && st.iter().any(|s| !s.flip));
        assert!(st.iter().all(|s| s.mirror));
        assert!(st.iter().any(|s| s.cut_l + s.cut_r > 0));
        let a0 = st[0].alpha;
        assert!(st.iter().any(|s| (s.alpha - a0).abs() > 0.05));
    }

    #[test]
    fn dark_ground_lightens_once() {
        fn dark(_: i32, _: i32, _: i32, _: i32) -> Option<f32> {
            Some(0.1)
        }
        fn light(_: i32, _: i32, _: i32, _: i32) -> Option<f32> {
            Some(0.9)
        }
        let f = foot(true);
        let mut lv = 0;
        let mut sums = Vec::new();
        for smp in [light as Sampler, dark as Sampler] {
            let mut fx = Fx::new(2);
            fx.sampler = smp;
            fx.step(StepArgs { foot: &f, x: 200.0, edge: 100, facing: 1, s: 1, side: 0, last_var: &mut lv, run: false });
            let l = &mut fx.layers[0];
            l.parts.clear();
            let mut buf = vec![0u32; ((l.x1 - l.x0) * l.height()) as usize];
            l.draw(0.0, &mut buf);
            sums.push(buf.iter().map(|&c| (c & 0xFF) as u64).sum::<u64>());
        }
        assert!(sums[1] > sums[0], "{sums:?}");
        assert_eq!(lighten(0xFF00_0000, 1.0), 0xFFFF_FFFF);
        assert_eq!(lighten(0x8000_0000, 0.0), 0x8000_0000);
    }

    #[test]
    fn color_parse() {
        assert_eq!(colors(&["#ffffff".into(), "bad".into()]), vec![0xFFFF_FFFF]);
    }
}
