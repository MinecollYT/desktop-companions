//! Simple 2D physics in screen pixels (y down).
//! Position = foot point (bottom center) of the sprite.
//!
//! The environment comes as a list of segments (from the desktop crate):
//! Floor = top edge to stand on (window top, taskbar, screen floor),
//! Ceiling = bottom edge to hang from (top of the screen),
//! Wall = vertical edge (window sides, screen borders).
//! Segment IDs must be stable across frames so pets ride along on windows.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegKind {
    Floor,
    Ceiling,
    Wall,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Screen,
    Taskbar,
    /// Window handle or similar, for "drag windows around".
    Window(u64),
}

/// Horizontal: from (x, y) to (x + len, y). Vertical (Wall): from (x, y) to (x, y + len).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub id: u64,
    pub kind: SegKind,
    pub owner: Owner,
    pub x: f32,
    pub y: f32,
    pub len: f32,
}

impl Segment {
    fn spans_x(&self, x: f32) -> bool {
        x >= self.x - EPS && x <= self.x + self.len + EPS
    }

    fn spans_y(&self, y: f32) -> bool {
        y >= self.y - EPS && y <= self.y + self.len + EPS
    }
}

const EPS: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Contact {
    Air,
    Floor { seg: u64, last: [f32; 2] },
    Ceiling { seg: u64, last: [f32; 2] },
    /// side = +1: wall to the right of the pet, -1: left.
    Wall { seg: u64, side: i8, last: [f32; 2] },
}

#[derive(Clone, Copy, Debug)]
pub struct PhysParams {
    /// Pixels/s^2. None = gravity off (pets float after being thrown).
    pub gravity: Option<f32>,
    pub max_fall: f32,
    /// Energy retained when bouncing off walls (0..1).
    pub bounce: f32,
    /// Sprite height in pixels (for ceiling collision).
    pub height: f32,
    /// Max. throw speed in pixels/s.
    pub max_throw: f32,
    /// false = use only screen segments (windows/taskbar off).
    pub use_windows: bool,
}

impl PhysParams {
    fn usable(&self, s: &Segment) -> bool {
        self.use_windows || s.owner == Owner::Screen
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StepEvent {
    None,
    /// Landed on a floor while airborne. Value = impact speed.
    Landed(f32),
    /// Segment gone or became too short: falls.
    LostSupport,
    /// End of the segment reached. -1 = start (left/top), +1 = end (right/bottom).
    AtEnd(i8),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub contact: Contact,
    pub held: bool,
    /// Jump in flight: passes walls and ceilings and lands only on a floor (cleared on contact).
    pub through: bool,
}

impl Body {
    pub fn new(x: f32, y: f32) -> Body {
        Body { x, y, vx: 0.0, vy: 0.0, contact: Contact::Air, held: false, through: false }
    }

    pub fn on_ground(&self) -> bool {
        matches!(self.contact, Contact::Floor { .. })
    }

    pub fn in_air(&self) -> bool {
        matches!(self.contact, Contact::Air)
    }

    pub fn contact_seg(&self) -> Option<u64> {
        match self.contact {
            Contact::Air => None,
            Contact::Floor { seg, .. } | Contact::Ceiling { seg, .. } | Contact::Wall { seg, .. } => Some(seg),
        }
    }

    pub fn attach(&mut self, s: &Segment, side: i8) {
        self.through = false;
        self.vx = 0.0;
        self.vy = 0.0;
        let last = [s.x, s.y];
        match s.kind {
            SegKind::Floor => {
                self.y = s.y;
                self.x = self.x.clamp(s.x, s.x + s.len);
                self.contact = Contact::Floor { seg: s.id, last };
            }
            SegKind::Ceiling => {
                self.y = s.y;
                self.x = self.x.clamp(s.x, s.x + s.len);
                self.contact = Contact::Ceiling { seg: s.id, last };
            }
            SegKind::Wall => {
                self.x = s.x;
                self.y = self.y.clamp(s.y, s.y + s.len);
                self.contact = Contact::Wall { seg: s.id, side, last };
            }
        }
    }

    pub fn detach(&mut self) {
        self.contact = Contact::Air;
    }

    pub fn grab(&mut self) {
        self.held = true;
        self.through = false;
        self.contact = Contact::Air;
        self.vx = 0.0;
        self.vy = 0.0;
    }

    /// While held: set position, estimate velocity for the throw.
    pub fn drag_to(&mut self, x: f32, y: f32, dt: f32) {
        if dt > 0.0 {
            let (nvx, nvy) = ((x - self.x) / dt, (y - self.y) / dt);
            self.vx = self.vx * 0.5 + nvx * 0.5;
            self.vy = self.vy * 0.5 + nvy * 0.5;
        }
        self.x = x;
        self.y = y;
    }

    /// Release = throw with the estimated momentum.
    pub fn release(&mut self, p: &PhysParams) {
        self.held = false;
        self.contact = Contact::Air;
        let speed = (self.vx * self.vx + self.vy * self.vy).sqrt();
        if speed > p.max_throw && speed > 0.0 {
            let k = p.max_throw / speed;
            self.vx *= k;
            self.vy *= k;
        }
    }

    pub fn throw_speed(&self) -> f32 {
        (self.vx * self.vx + self.vy * self.vy).sqrt()
    }

    pub fn step(&mut self, dt: f32, segs: &[Segment], p: &PhysParams) -> StepEvent {
        if self.held {
            return StepEvent::None;
        }
        let dt = dt.clamp(0.0, 0.1);
        let find = |id: u64| segs.iter().find(|s| s.id == id && p.usable(s));
        match self.contact {
            Contact::Air => self.step_air(dt, segs, p),
            Contact::Floor { seg, last } | Contact::Ceiling { seg, last } => {
                let Some(s) = find(seg) else { return self.fall() };
                self.x += s.x - last[0];
                self.y = s.y;
                if !s.spans_x(self.x) {
                    return self.fall();
                }
                let last = [s.x, s.y];
                self.contact = match self.contact {
                    Contact::Floor { .. } => Contact::Floor { seg, last },
                    _ => Contact::Ceiling { seg, last },
                };
                self.x += self.vx * dt;
                if self.x < s.x {
                    self.x = s.x;
                    StepEvent::AtEnd(-1)
                } else if self.x > s.x + s.len {
                    self.x = s.x + s.len;
                    StepEvent::AtEnd(1)
                } else {
                    StepEvent::None
                }
            }
            Contact::Wall { seg, side, last } => {
                let Some(s) = find(seg) else { return self.fall() };
                self.x = s.x;
                self.y += s.y - last[1];
                if !s.spans_y(self.y) {
                    return self.fall();
                }
                self.contact = Contact::Wall { seg, side, last: [s.x, s.y] };
                self.y += self.vy * dt;
                if self.y < s.y {
                    self.y = s.y;
                    StepEvent::AtEnd(-1)
                } else if self.y > s.y + s.len {
                    self.y = s.y + s.len;
                    StepEvent::AtEnd(1)
                } else {
                    StepEvent::None
                }
            }
        }
    }

    fn fall(&mut self) -> StepEvent {
        self.contact = Contact::Air;
        self.vy = self.vy.max(0.0);
        StepEvent::LostSupport
    }

    fn step_air(&mut self, dt: f32, segs: &[Segment], p: &PhysParams) -> StepEvent {
        match p.gravity {
            Some(g) => self.vy = (self.vy + g * dt).min(p.max_fall),
            None => {
                let k = (-3.0 * dt).exp();
                self.vx *= k;
                self.vy *= k;
                if self.vx.abs() < 1.0 && self.vy.abs() < 1.0 {
                    self.vx = 0.0;
                    self.vy = 0.0;
                }
            }
        }
        let (ox, oy) = (self.x, self.y);
        let (mut nx, mut ny) = (ox + self.vx * dt, oy + self.vy * dt);

        // Walls: bounce off (not during a jump onto an edge)
        let mid = (oy + ny) * 0.5 - p.height * 0.5;
        for s in segs.iter().filter(|s| !self.through && s.kind == SegKind::Wall && p.usable(s)) {
            let crosses = (ox < s.x && nx >= s.x) || (ox > s.x && nx <= s.x);
            if crosses && s.spans_y(mid) {
                nx = s.x - (nx - ox).signum() * EPS;
                self.vx = -self.vx * p.bounce;
            }
        }

        // Ceiling: head bumps
        if self.vy < 0.0 && !self.through {
            for s in segs.iter().filter(|s| s.kind == SegKind::Ceiling && p.usable(s)) {
                let (oh, nh) = (oy - p.height, ny - p.height);
                if oh >= s.y - EPS && nh <= s.y && s.spans_x(nx) {
                    ny = s.y + p.height;
                    self.vy = 0.0;
                }
            }
        }

        // Floor: the nearest crossed floor wins
        if self.vy >= 0.0 {
            let mut best: Option<&Segment> = None;
            for s in segs.iter().filter(|s| s.kind == SegKind::Floor && p.usable(s)) {
                if oy <= s.y + 0.01 && ny >= s.y {
                    let t = if ny > oy { (s.y - oy) / (ny - oy) } else { 0.0 };
                    let xi = ox + (nx - ox) * t.clamp(0.0, 1.0);
                    if s.spans_x(xi) && best.is_none_or(|b| s.y < b.y) {
                        best = Some(s);
                    }
                }
            }
            if let Some(s) = best {
                let impact = self.vy;
                self.x = nx;
                self.y = s.y;
                self.attach(s, 0);
                return StepEvent::Landed(impact);
            }
        }

        self.x = nx;
        self.y = ny;
        StepEvent::None
    }
}

/// Wall that starts at or contains point (x, y) and continues upward.
pub fn wall_up_from(segs: &[Segment], x: f32, y: f32, p: &PhysParams) -> Option<Segment> {
    segs.iter()
        .filter(|s| s.kind == SegKind::Wall && p.usable(s))
        .find(|s| (s.x - x).abs() <= 3.0 && s.spans_y(y) && s.y < y - 4.0)
        .copied()
}

/// What joins at the top of a wall: ceiling (preferred, if allowed) or floor.
pub fn top_of_wall(segs: &[Segment], wall: &Segment, ceiling_ok: bool, p: &PhysParams) -> Option<Segment> {
    let near = |s: &&Segment| (s.y - wall.y).abs() <= 3.0 && s.spans_x(wall.x) && p.usable(s);
    let ceil = segs.iter().filter(|s| s.kind == SegKind::Ceiling).find(near);
    let floor = segs.iter().filter(|s| s.kind == SegKind::Floor).find(near);
    if ceiling_ok { ceil.or(floor) } else { floor }.copied()
}

/// Reachable floor for a jump from the foot point (x, y): higher by `min_h..=max_h`, horizontally at most
/// `max_dx` away (gap to the nearest end), not the current segment, at least `2 * inset` long.
/// Returns the segment and the landing x (`inset` away from its ends). The nearest wins.
#[allow(clippy::too_many_arguments)]
pub fn jump_target(segs: &[Segment], x: f32, y: f32, cur: Option<u64>, min_h: f32, max_h: f32, max_dx: f32, inset: f32, p: &PhysParams) -> Option<(Segment, f32)> {
    let mut best: Option<(f32, Segment)> = None;
    for s in segs.iter().filter(|s| s.kind == SegKind::Floor && p.usable(s) && Some(s.id) != cur) {
        let h = y - s.y;
        if h < min_h || h > max_h || s.len < 2.0 * inset {
            continue;
        }
        let gap = if x < s.x { s.x - x } else if x > s.x + s.len { x - s.x - s.len } else { 0.0 };
        if gap > max_dx {
            continue;
        }
        let score = gap + h * 0.25;
        if best.as_ref().is_none_or(|(b, _)| score < *b) {
            best = Some((score, *s));
        }
    }
    best.map(|(_, s)| (s, x.clamp(s.x + inset, s.x + s.len - inset)))
}

/// Launch velocity for a jump from `from` to `to` (foot points, y down) under gravity `g`: the arc
/// peaks `margin` above the higher of both points and comes down onto `to`.
pub fn launch(g: f32, from: (f32, f32), to: (f32, f32), margin: f32) -> (f32, f32) {
    let g = g.max(1.0);
    let rise = (from.1 - to.1).max(0.0) + margin.max(1.0);
    let drop = rise - (from.1 - to.1);
    let vy = -(2.0 * g * rise).sqrt();
    let t = (2.0 * rise / g).sqrt() + (2.0 * drop.max(0.0) / g).sqrt();
    ((to.0 - from.0) / t.max(0.01), vy)
}

/// Wall at the end of a ceiling (for climbing down).
pub fn wall_down_from(segs: &[Segment], x: f32, y: f32, p: &PhysParams) -> Option<Segment> {
    segs.iter()
        .filter(|s| s.kind == SegKind::Wall && p.usable(s))
        .find(|s| (s.x - x).abs() <= 3.0 && (s.y - y).abs() <= 3.0 && s.len > 4.0)
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> PhysParams {
        PhysParams { gravity: Some(1000.0), max_fall: 2000.0, bounce: 0.5, height: 64.0, max_throw: 3000.0, use_windows: true }
    }

    fn floor(id: u64, x: f32, y: f32, len: f32) -> Segment {
        Segment { id, kind: SegKind::Floor, owner: Owner::Screen, x, y, len }
    }

    fn run(b: &mut Body, segs: &[Segment], p: &PhysParams, secs: f32) -> Vec<StepEvent> {
        let mut ev = Vec::new();
        let n = (secs / 0.016) as usize;
        for _ in 0..n {
            let e = b.step(0.016, segs, p);
            if e != StepEvent::None {
                ev.push(e);
            }
        }
        ev
    }

    #[test]
    fn falls_and_lands() {
        let segs = [floor(1, 0.0, 1000.0, 1920.0)];
        let mut b = Body::new(500.0, 100.0);
        let ev = run(&mut b, &segs, &params(), 3.0);
        assert!(matches!(ev[0], StepEvent::Landed(v) if v > 0.0));
        assert_eq!(b.y, 1000.0);
        assert!(b.on_ground());
    }

    #[test]
    fn lands_on_highest_crossed_floor_no_tunneling() {
        // Very fast, crossed two floors in one step
        let segs = [floor(1, 0.0, 1000.0, 1920.0), floor(2, 400.0, 500.0, 200.0)];
        let mut b = Body::new(500.0, 400.0);
        b.vy = 1900.0;
        let mut p = params();
        p.max_fall = 100_000.0;
        let e = b.step(0.1, &segs, &p);
        assert!(matches!(e, StepEvent::Landed(_)));
        assert_eq!(b.contact_seg(), Some(2));
    }

    #[test]
    fn misses_floor_outside_range() {
        let segs = [floor(1, 0.0, 1000.0, 1920.0), floor(2, 0.0, 500.0, 100.0)];
        let mut b = Body::new(500.0, 400.0);
        run(&mut b, &segs, &params(), 3.0);
        assert_eq!(b.contact_seg(), Some(1));
    }

    #[test]
    fn falls_when_segment_disappears() {
        let ground = floor(1, 0.0, 1000.0, 1920.0);
        let win = Segment { id: 7, kind: SegKind::Floor, owner: Owner::Window(42), x: 400.0, y: 500.0, len: 300.0 };
        let mut b = Body::new(500.0, 500.0);
        b.attach(&win, 0);
        let p = params();
        assert_eq!(b.step(0.016, &[ground, win], &p), StepEvent::None);
        assert_eq!(b.step(0.016, &[ground], &p), StepEvent::LostSupport);
        assert!(b.in_air());
        run(&mut b, &[ground], &p, 3.0);
        assert_eq!(b.contact_seg(), Some(1));
    }

    #[test]
    fn windows_off_ignores_window_segments() {
        let ground = floor(1, 0.0, 1000.0, 1920.0);
        let win = Segment { id: 7, kind: SegKind::Floor, owner: Owner::Window(42), x: 400.0, y: 500.0, len: 300.0 };
        let mut p = params();
        p.use_windows = false;
        let mut b = Body::new(500.0, 100.0);
        run(&mut b, &[ground, win], &p, 3.0);
        assert_eq!(b.contact_seg(), Some(1));
    }

    #[test]
    fn rides_moving_window() {
        let mut win = Segment { id: 7, kind: SegKind::Floor, owner: Owner::Window(42), x: 400.0, y: 500.0, len: 300.0 };
        let mut b = Body::new(500.0, 500.0);
        b.attach(&win, 0);
        let p = params();
        win.x += 50.0;
        win.y -= 20.0;
        b.step(0.016, &[win], &p);
        assert_eq!((b.x, b.y), (550.0, 480.0));
    }

    #[test]
    fn walking_reaches_end() {
        let segs = [floor(1, 0.0, 1000.0, 100.0)];
        let mut b = Body::new(90.0, 1000.0);
        b.attach(&segs[0], 0);
        b.vx = 100.0;
        let ev = run(&mut b, &segs, &params(), 0.5);
        assert_eq!(ev[0], StepEvent::AtEnd(1));
        assert_eq!(b.x, 100.0);
    }

    #[test]
    fn throw_bounces_off_wall_and_lands() {
        let wall = Segment { id: 2, kind: SegKind::Wall, owner: Owner::Screen, x: 1920.0, y: 0.0, len: 1000.0 };
        let segs = [floor(1, 0.0, 1000.0, 1920.0), wall];
        let p = params();
        let mut b = Body::new(1800.0, 600.0);
        b.grab();
        b.drag_to(1810.0, 590.0, 0.01);
        b.drag_to(1830.0, 570.0, 0.01);
        b.release(&p);
        assert!(b.vx > 0.0 && b.vy < 0.0);
        run(&mut b, &segs, &p, 4.0);
        assert!(b.x < 1920.0);
        assert_eq!(b.contact_seg(), Some(1));
    }

    #[test]
    fn throw_speed_clamped() {
        let p = params();
        let mut b = Body::new(0.0, 0.0);
        b.grab();
        b.drag_to(1000.0, 0.0, 0.001);
        b.release(&p);
        assert!((b.throw_speed() - p.max_throw).abs() < 1.0);
    }

    #[test]
    fn no_gravity_floats_and_stops() {
        let segs = [floor(1, 0.0, 1000.0, 1920.0)];
        let mut p = params();
        p.gravity = None;
        let mut b = Body::new(500.0, 100.0);
        b.vx = 200.0;
        run(&mut b, &segs, &p, 5.0);
        assert!(b.in_air());
        assert_eq!((b.vx, b.vy), (0.0, 0.0));
        assert_eq!(b.y, 100.0);
    }

    #[test]
    fn wall_climb_reaches_top() {
        let wall = Segment { id: 2, kind: SegKind::Wall, owner: Owner::Screen, x: 1920.0, y: 0.0, len: 1000.0 };
        let mut b = Body::new(1920.0, 1000.0);
        b.attach(&wall, 1);
        b.vy = -500.0;
        let ev = run(&mut b, &[wall], &params(), 3.0);
        assert_eq!(ev[0], StepEvent::AtEnd(-1));
        assert_eq!(b.y, 0.0);
    }

    #[test]
    fn jump_lands_on_target_over_window_wall() {
        // Window 400..700, top at 900, side walls down to the floor at 1000; pet on the floor left of it.
        let ground = floor(1, 0.0, 1000.0, 1920.0);
        let top = Segment { id: 7, kind: SegKind::Floor, owner: Owner::Window(42), x: 400.0, y: 900.0, len: 300.0 };
        let wall = Segment { id: 8, kind: SegKind::Wall, owner: Owner::Window(42), x: 400.0, y: 900.0, len: 100.0 };
        let segs = [ground, top, wall];
        let p = params();
        let (t, tx) = jump_target(&segs, 350.0, 1000.0, Some(1), 8.0, 150.0, 120.0, 20.0, &p).unwrap();
        assert_eq!(t.id, 7);
        assert_eq!(tx, 420.0);
        let mut b = Body::new(350.0, 1000.0);
        b.attach(&ground, 0);
        b.detach();
        let (vx, vy) = launch(1000.0, (350.0, 1000.0), (tx, t.y), 12.0);
        b.vx = vx;
        b.vy = vy;
        b.through = true;
        let ev = run(&mut b, &segs, &p, 3.0);
        assert!(matches!(ev[0], StepEvent::Landed(_)), "{ev:?}");
        assert_eq!(b.contact_seg(), Some(7));
        assert!((b.x - tx).abs() < 4.0, "{}", b.x);
        assert!(!b.through);
        // too high / too far: nothing
        assert!(jump_target(&segs, 350.0, 1000.0, Some(1), 8.0, 90.0, 120.0, 20.0, &p).is_none());
        assert!(jump_target(&segs, 100.0, 1000.0, Some(1), 8.0, 150.0, 120.0, 20.0, &p).is_none());
    }

    #[test]
    fn ceiling_bump() {
        let ceil = Segment { id: 3, kind: SegKind::Ceiling, owner: Owner::Screen, x: 0.0, y: 0.0, len: 1920.0 };
        let segs = [floor(1, 0.0, 1000.0, 1920.0), ceil];
        let mut b = Body::new(500.0, 200.0);
        b.vy = -3000.0;
        let p = params();
        b.step(0.1, &segs, &p);
        assert_eq!(b.y, p.height);
        assert_eq!(b.vy, 0.0);
    }
}
