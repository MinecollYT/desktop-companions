//! Wecker, Erinnerungen, Focus-Timer, Esc-Halten. Reine Zeitlogik,
//! die Zeit kommt immer von aussen (Sekunden, f64 bzw. Unix-Sekunden).

use serde::{Deserialize, Serialize};

/// Wecker zu einem festen Zeitpunkt (Unix-Sekunden, lokale Umrechnung macht die App).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Alarm {
    pub label: String,
    pub at_unix: i64,
    pub repeat_daily: bool,
    pub enabled: bool,
}

impl Default for Alarm {
    fn default() -> Self {
        Alarm { label: String::new(), at_unix: 0, repeat_daily: false, enabled: true }
    }
}

/// Erinnerung alle N Minuten (z. B. "trink was").
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Reminder {
    pub label: String,
    pub every_minutes: f32,
    pub enabled: bool,
    #[serde(skip)]
    pub next_at: Option<f64>,
}

impl Default for Reminder {
    fn default() -> Self {
        Reminder { label: String::new(), every_minutes: 60.0, enabled: true, next_at: None }
    }
}

const DAY: i64 = 86_400;

/// Liefert die Indizes faelliger Wecker. Einmalige werden deaktiviert,
/// taegliche auf den naechsten Tag nach `now` geschoben (Config danach speichern).
pub fn due_alarms(alarms: &mut [Alarm], now_unix: i64) -> Vec<usize> {
    let mut fired = Vec::new();
    for (i, a) in alarms.iter_mut().enumerate() {
        if !a.enabled || now_unix < a.at_unix {
            continue;
        }
        fired.push(i);
        if a.repeat_daily {
            let days = (now_unix - a.at_unix) / DAY + 1;
            a.at_unix += days * DAY;
        } else {
            a.enabled = false;
        }
    }
    fired
}

/// Liefert die Indizes faelliger Erinnerungen. Erster Aufruf startet die Intervalle.
pub fn due_reminders(reminders: &mut [Reminder], now: f64) -> Vec<usize> {
    let mut fired = Vec::new();
    for (i, r) in reminders.iter_mut().enumerate() {
        let step = (r.every_minutes.max(0.5) as f64) * 60.0;
        if !r.enabled {
            r.next_at = None;
            continue;
        }
        match r.next_at {
            None => r.next_at = Some(now + step),
            Some(t) if now >= t => {
                fired.push(i);
                r.next_at = Some(now + step);
            }
            _ => {}
        }
    }
    fired
}

/// Focus Mode: ruhig, keine Streiche, laeuft bis zum Ende oder Stopp.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FocusTimer {
    ends_at: Option<f64>,
    total: f64,
}

impl FocusTimer {
    pub fn start(&mut self, now: f64, minutes: f32) {
        self.total = minutes.max(0.0) as f64 * 60.0;
        self.ends_at = Some(now + self.total);
    }

    pub fn stop(&mut self) {
        self.ends_at = None;
    }

    pub fn active(&self, now: f64) -> bool {
        self.ends_at.is_some_and(|e| now < e)
    }

    pub fn remaining_secs(&self, now: f64) -> f64 {
        self.ends_at.map_or(0.0, |e| (e - now).max(0.0))
    }

    /// 0.0 bis 1.0
    pub fn progress(&self, now: f64) -> f32 {
        if self.total <= 0.0 || self.ends_at.is_none() {
            return 0.0;
        }
        (1.0 - self.remaining_secs(now) / self.total) as f32
    }

    /// true genau einmal, wenn der Timer abgelaufen ist.
    pub fn tick(&mut self, now: f64) -> bool {
        match self.ends_at {
            Some(e) if now >= e => {
                self.ends_at = None;
                true
            }
            _ => false,
        }
    }
}

/// Esc halten = Beenden.
#[derive(Clone, Debug, Default)]
pub struct EscHold {
    since: Option<f64>,
}

impl EscHold {
    /// true, wenn lange genug gehalten wurde. `hold_secs <= 0` = Funktion aus.
    pub fn update(&mut self, now: f64, pressed: bool, hold_secs: f32) -> bool {
        if !pressed || hold_secs <= 0.0 {
            self.since = None;
            return false;
        }
        let since = *self.since.get_or_insert(now);
        now - since >= hold_secs as f64
    }

    /// Fortschritt 0..1 fuer eine Anzeige.
    pub fn progress(&self, now: f64, hold_secs: f32) -> f32 {
        match self.since {
            Some(s) if hold_secs > 0.0 => (((now - s) / hold_secs as f64) as f32).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alarm_once_and_daily() {
        let mut a = vec![
            Alarm { label: "a".into(), at_unix: 100, repeat_daily: false, enabled: true },
            Alarm { label: "b".into(), at_unix: 100, repeat_daily: true, enabled: true },
        ];
        assert!(due_alarms(&mut a, 99).is_empty());
        assert_eq!(due_alarms(&mut a, 100), vec![0, 1]);
        assert!(!a[0].enabled);
        assert_eq!(a[1].at_unix, 100 + DAY);
        assert!(due_alarms(&mut a, 200).is_empty());
        // Rechner war 3 Tage aus: einmal feuern, dann in die Zukunft
        assert_eq!(due_alarms(&mut a, 100 + 3 * DAY + 5), vec![1]);
        assert_eq!(a[1].at_unix, 100 + 4 * DAY);
    }

    #[test]
    fn reminders_interval() {
        let mut r = vec![Reminder { label: "x".into(), every_minutes: 1.0, ..Default::default() }];
        assert!(due_reminders(&mut r, 0.0).is_empty());
        assert!(due_reminders(&mut r, 59.0).is_empty());
        assert_eq!(due_reminders(&mut r, 60.0), vec![0]);
        assert!(due_reminders(&mut r, 61.0).is_empty());
        assert_eq!(due_reminders(&mut r, 120.0), vec![0]);
    }

    #[test]
    fn focus_timer() {
        let mut f = FocusTimer::default();
        assert!(!f.active(0.0));
        f.start(10.0, 1.0);
        assert!(f.active(10.0));
        assert_eq!(f.remaining_secs(40.0), 30.0);
        assert!((f.progress(40.0) - 0.5).abs() < 1e-6);
        assert!(!f.tick(69.0));
        assert!(f.tick(70.0));
        assert!(!f.tick(71.0));
        assert!(!f.active(71.0));
    }

    #[test]
    fn esc_hold() {
        let mut e = EscHold::default();
        assert!(!e.update(0.0, true, 2.0));
        assert!(!e.update(1.9, true, 2.0));
        assert!(e.update(2.0, true, 2.0));
        assert!(!e.update(2.1, false, 2.0));
        assert!(!e.update(3.0, true, 2.0));
        assert!(!e.update(10.0, true, 0.0));
    }
}
