//! Inactivity, rough typing detection, Esc hold, cursor. No hook, no keylogger.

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

/// Milliseconds since the last input (mouse or keyboard, system-wide).
pub fn idle_ms() -> u32 {
    last_input_tick().map_or(0, |t| unsafe { GetTickCount() }.wrapping_sub(t))
}

/// Cursor position in physical pixels.
pub fn cursor_pos() -> (i32, i32) {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

/// Sets the cursor (for "steal cursor"). `false` on failure, e.g. when an
/// admin window has focus or the lock screen is active.
pub fn set_cursor_pos(x: i32, y: i32) -> bool {
    unsafe { SetCursorPos(x, y) }.is_ok()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputActivity {
    pub idle_ms: u32,
    /// There was input since the last `poll` but the mouse stood still: probably typing.
    /// Rough: clicks/mouse wheel without movement count too.
    pub typing: bool,
    /// The mouse moved since the last `poll`.
    pub mouse_moved: bool,
}

/// Call `poll` once per tick (or less often, e.g. every 250 ms).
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

/// Esc-held detection. Call `tick` once per frame, returns the hold duration
/// (0 if not pressed). One GetAsyncKeyState call per tick.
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
