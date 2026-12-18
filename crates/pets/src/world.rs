//! Umgebung: desktop-Flaechen -> core-Segmente mit stabilen IDs.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use companion_core::{Owner, SegKind, Segment};
use desktop::{HKind, Monitor, MonitorId, Side, Surfaces};

fn seg_id(parts: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    parts.hash(&mut h);
    h.finish()
}

/// Taskleiste liegt unten, wenn der Arbeitsbereich vor dem Bildschirmrand endet.
fn taskbar_bottom(m: &Monitor) -> bool {
    m.work.bottom < m.bounds.bottom
}

/// Wandelt Flaechen in Segmente. IDs: Art + Besitzer + laufende Nummer pro Besitzer,
/// damit ein Tier auf einem verschobenen Fenster dasselbe Segment behaelt.
/// Zusaetzlich: Bildschirmboden unter einer unteren Taskleiste (Owner::Screen), damit
/// Tiere bei abgeschaltetem "Fenster und Taskleiste" am Bildschirmrand laufen.
pub fn to_segments(s: &Surfaces, monitors: &[Monitor], out: &mut Vec<Segment>) {
    out.clear();
    let mut ord: HashMap<(u8, i64), u32> = HashMap::new();
    let mut next = |k: u8, owner: i64| {
        let n = ord.entry((k, owner)).or_insert(0);
        *n += 1;
        *n
    };
    for h in &s.horizontal {
        let mon = monitors.iter().find(|m| m.id == h.monitor);
        let (kind, owner) = match h.kind {
            HKind::WindowTop => (SegKind::Floor, Owner::Window(h.window.map_or(0, |w| w.0 as u64))),
            HKind::Floor if mon.is_some_and(taskbar_bottom) => (SegKind::Floor, Owner::Taskbar),
            HKind::Floor => (SegKind::Floor, Owner::Screen),
            HKind::Ceiling => (SegKind::Ceiling, Owner::Screen),
        };
        let key = h.window.map_or(h.monitor.0 as i64, |w| w.0 as i64);
        let k = h.kind as u8;
        let n = next(k, key);
        out.push(Segment { id: seg_id((k, key, n)), kind, owner, x: h.x0 as f32, y: h.y as f32, len: (h.x1 - h.x0) as f32 });
    }
    for v in &s.vertical {
        let owner = v.window.map_or(Owner::Screen, |w| Owner::Window(w.0 as u64));
        let key = v.window.map_or(v.monitor.0 as i64, |w| w.0 as i64);
        let k = 10 + matches!(v.solid, Side::Right) as u8;
        let n = next(k, key);
        out.push(Segment { id: seg_id((k, key, n)), kind: SegKind::Wall, owner, x: v.x as f32, y: v.y0 as f32, len: (v.y1 - v.y0) as f32 });
    }
    for m in monitors.iter().filter(|m| taskbar_bottom(m)) {
        out.push(Segment {
            id: seg_id((99u8, m.id.0 as i64)),
            kind: SegKind::Floor,
            owner: Owner::Screen,
            x: m.bounds.left as f32,
            y: m.bounds.bottom as f32,
            len: m.bounds.width() as f32,
        });
    }
}

/// Monitor, auf dem ein Punkt liegt (sonst der naechste).
pub fn monitor_at(monitors: &[Monitor], x: i32, y: i32) -> Option<&Monitor> {
    monitors.iter().find(|m| m.bounds.contains(x, y)).or_else(|| {
        monitors.iter().min_by_key(|m| {
            let dx = (m.bounds.left - x).max(x - m.bounds.right + 1).max(0) as i64;
            let dy = (m.bounds.top - y).max(y - m.bounds.bottom + 1).max(0) as i64;
            dx * dx + dy * dy
        })
    })
}

/// Nur den primaeren Monitor verwenden (Einstellung "Alle Monitore nutzen" aus).
pub fn filter_primary(monitors: &mut Vec<Monitor>) {
    if let Some(p) = monitors.iter().position(|m| m.primary) {
        let keep = monitors[p];
        monitors.clear();
        monitors.push(keep);
    } else {
        monitors.truncate(1);
    }
}

pub fn surfaces_for(monitors: &[Monitor], min_len: i32) -> Surfaces {
    let work: Vec<(MonitorId, desktop::Rect)> = monitors.iter().map(|m| (m.id, m.work)).collect();
    let wins: Vec<_> = desktop::visible_windows().into_iter().map(|w| (w.id, w.rect)).collect();
    desktop::compute_surfaces(&work, &wins, min_len)
}

#[cfg(test)]
mod tests {
    use super::*;
    use desktop::{Rect, WindowId};

    fn mon(id: isize, l: i32, work_bottom: i32) -> Monitor {
        Monitor { id: MonitorId(id), bounds: Rect::new(l, 0, l + 1920, 1080), work: Rect::new(l, 0, l + 1920, work_bottom), dpi: 96, primary: id == 1 }
    }

    #[test]
    fn ids_stable_when_window_moves_and_owners_mapped() {
        let mons = [mon(1, 0, 1040), mon(2, 1920, 1080)];
        let work: Vec<_> = mons.iter().map(|m| (m.id, m.work)).collect();
        let a = desktop::compute_surfaces(&work, &[(WindowId(7), Rect::new(100, 300, 600, 700))], 10);
        let b = desktop::compute_surfaces(&work, &[(WindowId(7), Rect::new(150, 280, 650, 680))], 10);
        let (mut sa, mut sb) = (Vec::new(), Vec::new());
        to_segments(&a, &mons, &mut sa);
        to_segments(&b, &mons, &mut sb);
        let top = |v: &[Segment]| *v.iter().find(|s| s.owner == Owner::Window(7) && s.kind == SegKind::Floor).unwrap();
        assert_eq!(top(&sa).id, top(&sb).id);
        assert_eq!(top(&sb).x, 150.0);
        assert!(sa.iter().any(|s| s.owner == Owner::Taskbar && s.y == 1040.0));
        assert!(sa.iter().any(|s| s.owner == Owner::Screen && s.kind == SegKind::Floor && s.y == 1080.0 && s.x == 0.0));
        // Monitor 2 ohne Taskleiste: Boden gehoert dem Bildschirm
        assert!(sa.iter().any(|s| s.owner == Owner::Screen && s.kind == SegKind::Floor && s.x == 1920.0 && s.y == 1080.0));
        let mut ids: Vec<u64> = sa.iter().map(|s| s.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), sa.len(), "IDs eindeutig");
    }

    #[test]
    fn monitor_lookup_nearest() {
        let mons = [mon(1, 0, 1040), mon(2, 1920, 1080)];
        assert_eq!(monitor_at(&mons, 2000, 10).unwrap().id, MonitorId(2));
        assert_eq!(monitor_at(&mons, -50, 500).unwrap().id, MonitorId(1));
        assert_eq!(monitor_at(&mons, 2500, 1080).unwrap().id, MonitorId(2));
    }
}
