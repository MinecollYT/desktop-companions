//! Reine Geometrie (ohne Win32): begehbare Segmente und kletterbare Kanten aus
//! Monitor-Arbeitsbereichen und Fenstern in Z-Reihenfolge berechnen.

use crate::{MonitorId, WindowId};

/// Rechteck in physischen Pixeln, rechts/unten exklusiv.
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

/// Art einer horizontalen Flaeche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HKind {
    /// Oberkante eines fremden Fensters (man steht darauf).
    WindowTop,
    /// Unterkante des Arbeitsbereichs (meist Oberkante der Taskleiste).
    Floor,
    /// Oberkante des Arbeitsbereichs (man haengt kopfueber daran).
    Ceiling,
}

/// Auf welcher Seite der Kante das Feste liegt. Das Tier klettert auf der anderen Seite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// Horizontales Segment `[x0, x1)` auf Hoehe `y`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HSegment {
    pub y: i32,
    pub x0: i32,
    pub x1: i32,
    pub kind: HKind,
    /// Fenster, zu dem die Kante gehoert (nur bei `WindowTop`).
    pub window: Option<WindowId>,
    pub monitor: MonitorId,
}

/// Vertikale Kante `[y0, y1)` bei `x`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VEdge {
    pub x: i32,
    pub y0: i32,
    pub y1: i32,
    pub solid: Side,
    /// `None` = Bildschirmrand (Arbeitsbereich).
    pub window: Option<WindowId>,
    pub monitor: MonitorId,
}

#[derive(Clone, Debug, Default)]
pub struct Surfaces {
    pub horizontal: Vec<HSegment>,
    pub vertical: Vec<VEdge>,
}

/// Zieht die Intervalle `cuts` von `[a, b)` ab. Ergebnis sortiert.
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

/// Berechnet alle Flaechen.
///
/// * `work_areas`: Arbeitsbereich je Monitor.
/// * `windows`: sichtbare fremde Fenster, **oberstes zuerst** (Z-Reihenfolge).
/// * `min_len`: kuerzere Stuecke werden verworfen (Splitter).
///
/// Verdeckung: Eine Kante zaehlt nur dort, wo ihre Pixelzeile/-spalte nicht von einem
/// hoeher liegenden Fenster ueberdeckt wird. Fensterkanten werden auf Arbeitsbereiche
/// zugeschnitten; Oberkanten auf Hoehe der Decke oder darueber (maximiert) entfallen.
/// Bildschirmwaende entfallen dort, wo ein Nachbarmonitor nahtlos anschliesst.
pub fn compute_surfaces(
    work_areas: &[(MonitorId, Rect)],
    windows: &[(WindowId, Rect)],
    min_len: i32,
) -> Surfaces {
    let mut s = Surfaces::default();
    let min_len = min_len.max(1);

    // Bildschirm: Boden, Decke, Waende.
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

        // Linke Wand bei x = left, Feste links. Nachbar mit right == left schneidet raus.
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

        // Oberkante: Pixelzeile r.top.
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

        // Seitenkanten: linke Pixelspalte r.left (Feste rechts), rechte Spalte r.right-1 (Feste links).
        // Kanten, die auf dem Rand ihres Arbeitsbereichs liegen (maximiert, angedockt), entfallen:
        // dort gibt es keinen Platz zum Klettern, die Bildschirmwand uebernimmt.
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
        // Boden, Decke, 2 Waende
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
        // B liegt ueber A und ueberdeckt die Mitte von A's Oberkante.
        let wins = [
            (B, Rect::new(300, 100, 400, 700)),
            (A, Rect::new(100, 200, 600, 500)),
        ];
        let s = compute_surfaces(&work, &wins, 4);
        assert_eq!(tops(&s, A), vec![(200, 100, 300), (200, 400, 600)]);
        // B selbst ist oben, unverdeckt.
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
        // B's Oberkante (y=100) liegt ueber A, also frei.
        assert_eq!(tops(&s, B), vec![(100, 300, 400)]);
        // B's linke Kante x=300 liegt in A's Spalten, y 200..500 verdeckt.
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
            (B, Rect::new(0, 150, 103, 300)),   // laesst 100..103 verdeckt
            (C, Rect::new(105, 150, 300, 300)), // 103..105 bleibt frei, nur 2 px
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
        // Maximiert: Seitenkanten liegen auf den Waenden und entfallen.
        assert!(s.vertical.iter().all(|e| e.window != Some(A)));
        // B liegt unter A: Seitenkanten komplett verdeckt.
        assert!(sides(&s, B, Side::Right).is_empty());
        // Allein ragt B oben raus: Seitenkante auf den Arbeitsbereich gekuerzt.
        let s = compute_surfaces(&work, &[(B, Rect::new(100, -50, 500, 300))], 4);
        assert_eq!(sides(&s, B, Side::Right), vec![(100, 0, 300)]);
    }

    #[test]
    fn edge_on_monitor_border_dropped() {
        let work = [
            (M1, Rect::new(0, 0, 1920, 1040)),
            (M2, Rect::new(1920, 0, 3840, 1040)),
        ];
        // Linke Haelfte von M2 angedockt.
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
        // M2 rechts neben M1, aber kuerzer (Arbeitsbereich 0..800).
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
        // Aeussere Waende bleiben.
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
