//! Inaktivitaet, grobe Tipp-Erkennung, Esc-Halten, Cursor. Kein Hook, kein Keylogger.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::POINT;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, VK_ESCAPE,
};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetCursorPos};

fn last_input_tick() -> Option<u32> {
    let mut li = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    unsafe { GetLastInputInfo(&mut li) }
        .as_bool()
        .then_some(li.dwTime)
}

/// Millisekunden seit der letzten Eingabe (Maus oder Tastatur, systemweit).
pub fn idle_ms() -> u32 {
    last_input_tick().map_or(0, |t| unsafe { GetTickCount() }.wrapping_sub(t))
}

/// Cursorposition in physischen Pixeln.
pub fn cursor_pos() -> (i32, i32) {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

/// Setzt den Cursor (fuer "Cursor klauen"). `false` bei Fehler, z. B. wenn ein
/// Admin-Fenster den Fokus hat oder der Sperrbildschirm aktiv ist.
pub fn set_cursor_pos(x: i32, y: i32) -> bool {
    unsafe { SetCursorPos(x, y) }.is_ok()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputActivity {
    pub idle_ms: u32,
    /// Seit dem letzten `poll` gab es Eingabe, aber die Maus stand still: vermutlich Tippen.
    /// Grob: Klicks/Mausrad ohne Bewegung zaehlen auch.
    pub typing: bool,
    /// Seit dem letzten `poll` hat sich die Maus bewegt.
    pub mouse_moved: bool,
}

/// Pro Tick (oder seltener, z. B. alle 250 ms) `poll` aufrufen.
#[derive(Debug, Default)]
pub struct InputWatcher {
    last_tick: Option<u32>,
    last_cursor: (i32, i32),
}

impl InputWatcher {
    pub fn new() -> Self {
        Self {
            last_tick: last_input_tick(),
            last_cursor: cursor_pos(),
        }
    }

    pub fn poll(&mut self) -> InputActivity {
        let tick = last_input_tick();
        let cur = cursor_pos();
        let input_changed = tick.is_some() && tick != self.last_tick;
        let mouse_moved = cur != self.last_cursor;
        self.last_tick = tick;
        self.last_cursor = cur;
        InputActivity {
            idle_ms: idle_ms(),
            typing: input_changed && !mouse_moved,
            mouse_moved,
        }
    }
}

/// Esc-gehalten-Erkennung. `tick` einmal pro Frame aufrufen, liefert die Haltedauer
/// (0, wenn nicht gedrueckt). Ein GetAsyncKeyState-Aufruf pro Tick.
#[derive(Debug, Default)]
pub struct EscHold {
    since: Option<Instant>,
}

impl EscHold {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&mut self) -> Duration {
        let down = unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) } as u16 & 0x8000 != 0;
        match (down, self.since) {
            (true, Some(t)) => t.elapsed(),
            (true, None) => {
                self.since = Some(Instant::now());
                Duration::ZERO
            }
            (false, _) => {
                self.since = None;
                Duration::ZERO
            }
        }
    }
}
