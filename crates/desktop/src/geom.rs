//! Pure geometry (no Win32): compute walkable segments and climbable edges from
//! monitor work areas and windows in Z order.

use crate::{MonitorId, WindowId};

/// Rectangle in physical pixels, right/bottom exclusive.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }
    pub fn width(&self) -> i32 {
        self.right - self.left
    }
    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
    pub fn is_empty(&self) -> bool {
        self.right <= self.left || self.bottom <= self.top
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
    pub fn intersect(&self, o: &Rect) -> Option<Rect> {
        let r = Rect::new(
            self.left.max(o.left),
            self.top.max(o.top),
            self.right.min(o.right),
            self.bottom.min(o.bottom),
        );
        (!r.is_empty()).then_some(r)
    }
}

/// Kind of a horizontal surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HKind {
    /// Top edge of a foreign window (you stand on it).
    WindowTop,
    /// Bottom edge of the work area (usually the top edge of the taskbar).
    Floor,
    /// Top edge of the work area (you hang upside down from it).
    Ceiling,
}

/// Which side of the edge the solid is on. The pet climbs on the other side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// Horizontal segment `[x0, x1)` at height `y`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HSegment {
    pub y: i32,
    pub x0: i32,
    pub x1: i32,
    pub kind: HKind,
    /// Window the edge belongs to (only for `WindowTop`).
    pub window: Option<WindowId>,
    pub monitor: MonitorId,
}

/// Vertical edge `[y0, y1)` at `x`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VEdge {
    pub x: i32,
    pub y0: i32,
    pub y1: i32,
    pub solid: Side,
    /// `None` = screen edge (work area).
    pub window: Option<WindowId>,
    pub monitor: MonitorId,
}

#[derive(Clone, Debug, Default)]
pub struct Surfaces {
    pub horizontal: Vec<HSegment>,
    pub vertical: Vec<VEdge>,
}

/// Subtracts the intervals `cuts` from `[a, b)`. Result is sorted.
pub fn subtract_intervals(
    a: i32,
    b: i32,
    cuts: impl IntoIterator<Item = (i32, i32)>,
) -> Vec<(i32, i32)> {
    let mut out = vec![(a, b)];
    for (c0, c1) in cuts {
        if c1 <= c0 {
            continue;
        }
        let mut next = Vec::with_capacity(out.len() + 1);
        for (s0, s1) in out {
            if c1 <= s0 || c0 >= s1 {
                next.push((s0, s1));
                continue;
            }
            if c0 > s0 {
                next.push((s0, c0));
            }
            if c1 < s1 {
                next.push((c1, s1));
            }
        }
        out = next;
        if out.is_empty() {
            break;
        }
    }
    out
}

/// Computes all surfaces.
///
/// * `work_areas`: work area per monitor.
/// * `windows`: visible foreign windows, **topmost first** (Z order).
/// * `min_len`: shorter pieces are discarded (slivers).
///
/// Occlusion: an edge only counts where its pixel row/column is not covered by a
/// higher window. Window edges are clipped to work areas; top edges at ceiling height or above
/// (maximized) are dropped.
/// Screen walls are dropped where a neighboring monitor connects seamlessly.
pub fn compute_surfaces(
    work_areas: &[(MonitorId, Rect)],
    windows: &[(WindowId, Rect)],
    min_len: i32,
) -> Surfaces {
    let mut s = Surfaces::default();
    let min_len = min_len.max(1);

    // Screen: floor, ceiling, walls.
    for &(mon, w) in work_areas {
        if w.is_empty() {
            continue;
        }
        s.horizontal.push(HSegment {
            y: w.bottom,
            x0: w.left,
            x1: w.right,
            kind: HKind::Floor,
            window: None,
            monitor: mon,
        });
        s.horizontal.push(HSegment {
            y: w.top,
            x0: w.left,
            x1: w.right,
            kind: HKind::Ceiling,
            window: None,
            monitor: mon,
        });

        // Left wall at x = left, solid on the left. A neighbor with right == left cuts it out.
        let left_cuts = work_areas
            .iter()
            .filter(|(m, o)| *m != mon && o.right == w.left)
            .map(|(_, o)| (o.top, o.bottom));
        for (y0, y1) in subtract_intervals(w.top, w.bottom, left_cuts) {
            if y1 - y0 >= min_len {
                s.vertical.push(VEdge {
                    x: w.left,
                    y0,
                    y1,
                    solid: Side::Left,
                    window: None,
                    monitor: mon,
                });
            }
        }
        let right_cuts = work_areas
            .iter()
            .filter(|(m, o)| *m != mon && o.left == w.right)
            .map(|(_, o)| (o.top, o.bottom));
        for (y0, y1) in subtract_intervals(w.top, w.bottom, right_cuts) {
            if y1 - y0 >= min_len {
                s.vertical.push(VEdge {
                    x: w.right,
                    y0,
                    y1,
                    solid: Side::Right,
                    window: None,
                    monitor: mon,
                });
            }
        }
    }

    for (i, &(win, r)) in windows.iter().enumerate() {
        if r.is_empty() {
            continue;
        }
        let above = &windows[..i];

        // Top edge: pixel row r.top.
        let y = r.top;
        let cuts = above
            .iter()
            .filter(|(_, o)| o.top <= y && y < o.bottom)
            .map(|(_, o)| (o.left, o.right));
        let visible = subtract_intervals(r.left, r.right, cuts);
        for &(mon, w) in work_areas {
            if !(y > w.top && y < w.bottom) {
                continue;
            }
            for &(x0, x1) in &visible {
                let (x0, x1) = (x0.max(w.left), x1.min(w.right));
                if x1 - x0 >= min_len {
                    s.horizontal.push(HSegment {
                        y,
                        x0,
                        x1,
                        kind: HKind::WindowTop,
                        window: Some(win),
                        monitor: mon,
                    });
                }
            }
        }

        // Side edges: left pixel column r.left (solid on the right), right column r.right-1 (solid on the left).
        // Edges lying on the border of their work area (maximized, docked) are dropped:
        // there is no room to climb, the screen wall takes over.
        for (col, x, solid) in [
            (r.left, r.left, Side::Right),
            (r.right - 1, r.right, Side::Left),
        ] {
            let cuts = above
                .iter()
                .filter(|(_, o)| o.left <= col && col < o.right)
                .map(|(_, o)| (o.top, o.bottom));
            let visible = subtract_intervals(r.top, r.bottom, cuts);
            for &(mon, w) in work_areas {
                if !(col >= w.left && col < w.right && x > w.left && x < w.right) {
                    continue;
                }
                for &(y0, y1) in &visible {
                    let (y0, y1) = (y0.max(w.top), y1.min(w.bottom));
                    if y1 - y0 >= min_len {
                        s.vertical.push(VEdge {
                            x,
                            y0,
                            y1,
                            solid,
                            window: Some(win),
                            monitor: mon,
                        });
                    }
                }
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    const M1: MonitorId = MonitorId(1);
    const M2: MonitorId = MonitorId(2);
    const A: WindowId = WindowId(10);
    const B: WindowId = WindowId(11);
    const C: WindowId = WindowId(12);

    fn tops(s: &Surfaces, w: WindowId) -> Vec<(i32, i32, i32)> {
        let mut v: Vec<_> = s
            .horizontal
            .iter()
            .filter(|h| h.window == Some(w))
            .map(|h| (h.y, h.x0, h.x1))
            .collect();
        v.sort();
        v
    }
    fn sides(s: &Surfaces, w: WindowId, solid: Side) -> Vec<(i32, i32, i32)> {
        let mut v: Vec<_> = s
            .vertical
            .iter()
            .filter(|e| e.window == Some(w) && e.solid == solid)
            .map(|e| (e.x, e.y0, e.y1))
            .collect();
        v.sort();
        v
    }

    #[test]
    fn subtract_basic() {
        assert_eq!(subtract_intervals(0, 100, []), vec![(0, 100)]);
        assert_eq!(
            subtract_intervals(0, 100, [(20, 30)]),
            vec![(0, 20), (30, 100)]
        );
        assert_eq!(
            subtract_intervals(0, 100, [(-10, 10), (90, 200)]),
            vec![(10, 90)]
        );
        assert_eq!(subtract_intervals(0, 100, [(-10, 200)]), vec![]);
        assert_eq!(
            subtract_intervals(0, 100, [(20, 30), (25, 50), (60, 60)]),
            vec![(0, 20), (50, 100)]
        );
        assert_eq!(
            subtract_intervals(0, 100, [(100, 120), (-5, 0)]),
            vec![(0, 100)]
        );
    }

    #[test]
    fn single_window_unoccluded() {
        let work = [(M1, Rect::new(0, 0, 1920, 1040))];
        let s = compute_surfaces(&work, &[(A, Rect::new(100, 200, 600, 500))], 4);
        assert_eq!(tops(&s, A), vec![(200, 100, 600)]);
        assert_eq!(sides(&s, A, Side::Right), vec![(100, 200, 500)]);
        assert_eq!(sides(&s, A, Side::Left), vec![(600, 200, 500)]);
        // floor, ceiling, 2 walls
        assert!(
            s.horizontal
                .iter()
                .any(|h| h.kind == HKind::Floor && h.y == 1040 && h.x0 == 0 && h.x1 == 1920)
        );
        assert!(
            s.horizontal
                .iter()
                .any(|h| h.kind == HKind::Ceiling && h.y == 0)
        );
        assert_eq!(s.vertical.iter().filter(|e| e.window.is_none()).count(), 2);
    }

    #[test]
    fn top_edge_split_by_window_above() {
        let work = [(M1, Rect::new(0, 0, 1920, 1040))];
        // B is above A and covers the middle of A's top edge.
        let wins = [
            (B, Rect::new(300, 100, 400, 700)),
            (A, Rect::new(100, 200, 600, 500)),
        ];
        let s = compute_surfaces(&work, &wins, 4);
        assert_eq!(tops(&s, A), vec![(200, 100, 300), (200, 400, 600)]);
        // B itself is on top, uncovered.
        assert_eq!(tops(&s, B), vec![(100, 300, 400)]);
    }

    #[test]
    fn window_below_does_not_occlude() {
        let work = [(M1, Rect::new(0, 0, 1920, 1040))];
        let wins = [
            (A, Rect::new(100, 200, 600, 500)),
            (B, Rect::new(300, 100, 400, 700)),
        ];
        let s = compute_surfaces(&work, &wins, 4);
        assert_eq!(tops(&s, A), vec![(200, 100, 600)]);
        // B's top edge (y=100) is above A, so free.
        assert_eq!(tops(&s, B), vec![(100, 300, 400)]);
        // B's left edge x=300 lies in A's columns, y 200..500 covered.
        assert_eq!(
            sides(&s, B, Side::Right),
            vec![(300, 100, 200), (300, 500, 700)]
        );
    }

    #[test]
    fn fully_covered_window_has_no_edges() {
        let work = [(M1, Rect::new(0, 0, 1920, 1040))];
        let wins = [
            (B, Rect::new(0, 0, 1000, 1000)),
            (A, Rect::new(100, 200, 600, 500)),
        ];
        let s = compute_surfaces(&work, &wins, 4);
        assert!(tops(&s, A).is_empty());
        assert!(sides(&s, A, Side::Left).is_empty());
        assert!(sides(&s, A, Side::Right).is_empty());
    }

    #[test]
    fn multiple_occluders_and_min_len() {
        let work = [(M1, Rect::new(0, 0, 1920, 1040))];
        let wins = [
            (B, Rect::new(0, 150, 103, 300)),   // leaves 100..103 covered
            (C, Rect::new(105, 150, 300, 300)), // 103..105 stays free, only 2 px
            (A, Rect::new(100, 200, 600, 500)),
        ];
        let s = compute_surfaces(&work, &wins, 4);
        assert_eq!(tops(&s, A), vec![(200, 300, 600)]);
    }

    #[test]
    fn maximized_and_offscreen_tops_dropped() {
        let work = [(M1, Rect::new(0, 0, 1920, 1040))];
        let wins = [
            (A, Rect::new(0, 0, 1920, 1040)),
            (B, Rect::new(100, -50, 500, 300)),
        ];
        let s = compute_surfaces(&work, &wins, 4);
        assert!(tops(&s, A).is_empty());
        assert!(tops(&s, B).is_empty());
        // Maximized: side edges lie on the walls and are dropped.
        assert!(s.vertical.iter().all(|e| e.window != Some(A)));
        // B is below A: side edges completely covered.
        assert!(sides(&s, B, Side::Right).is_empty());
        // B alone sticks out at the top: side edge clipped to the work area.
        let s = compute_surfaces(&work, &[(B, Rect::new(100, -50, 500, 300))], 4);
        assert_eq!(sides(&s, B, Side::Right), vec![(100, 0, 300)]);
    }

    #[test]
    fn edge_on_monitor_border_dropped() {
        let work = [
            (M1, Rect::new(0, 0, 1920, 1040)),
            (M2, Rect::new(1920, 0, 3840, 1040)),
        ];
        // Left half of M2 docked.
        let s = compute_surfaces(&work, &[(A, Rect::new(1920, 0, 2880, 1040))], 4);
        assert!(sides(&s, A, Side::Right).is_empty());
        assert_eq!(sides(&s, A, Side::Left), vec![(2880, 0, 1040)]);
    }

    #[test]
    fn window_spanning_two_monitors_is_split() {
        let work = [
            (M1, Rect::new(0, 0, 1920, 1040)),
            (M2, Rect::new(1920, 0, 3840, 1040)),
        ];
        let s = compute_surfaces(&work, &[(A, Rect::new(1800, 300, 2100, 600))], 4);
        let mut v: Vec<_> = s
            .horizontal
            .iter()
            .filter(|h| h.window == Some(A))
            .map(|h| (h.monitor, h.x0, h.x1))
            .collect();
        v.sort_by_key(|t| t.1);
        assert_eq!(v, vec![(M1, 1800, 1920), (M2, 1920, 2100)]);
    }

    #[test]
    fn shared_monitor_wall_removed() {
        // M2 right of M1, but shorter (work area 0..800).
        let work = [
            (M1, Rect::new(0, 0, 1920, 1040)),
            (M2, Rect::new(1920, 0, 3000, 800)),
        ];
        let s = compute_surfaces(&work, &[], 4);
        let mut m1_right: Vec<_> = s
            .vertical
            .iter()
            .filter(|e| e.monitor == M1 && e.solid == Side::Right)
            .map(|e| (e.x, e.y0, e.y1))
            .collect();
        m1_right.sort();
        assert_eq!(m1_right, vec![(1920, 800, 1040)]);
        let m2_left: Vec<_> = s
            .vertical
            .iter()
            .filter(|e| e.monitor == M2 && e.solid == Side::Left)
            .collect();
        assert!(m2_left.is_empty());
        // Outer walls remain.
        assert!(
            s.vertical
                .iter()
                .any(|e| e.monitor == M1 && e.solid == Side::Left && e.x == 0)
        );
        assert!(
            s.vertical
                .iter()
                .any(|e| e.monitor == M2 && e.solid == Side::Right && e.x == 3000)
        );
    }

    #[test]
    fn rect_helpers() {
        let r = Rect::new(0, 0, 10, 10);
        assert!(r.contains(0, 0) && !r.contains(10, 5));
        assert_eq!(
            r.intersect(&Rect::new(5, 5, 20, 20)),
            Some(Rect::new(5, 5, 10, 10))
        );
        assert_eq!(r.intersect(&Rect::new(10, 0, 20, 10)), None);
    }
}
