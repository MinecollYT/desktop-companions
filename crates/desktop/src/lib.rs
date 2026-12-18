//! Win32-Umgebung fuer die Desktop-Tiere, unabhaengig vom Rendering.
//!
//! Alle Koordinaten sind physische Pixel. Dafuer zuerst [`enable_per_monitor_dpi`] aufrufen
//! (oder Manifest mit PerMonitorV2).

mod geom;
mod input;
mod monitors;
mod system;
mod windows_env;

pub use geom::{
    HKind, HSegment, Rect, Side, Surfaces, VEdge, compute_surfaces, subtract_intervals,
};
pub use input::{EscHold, InputActivity, InputWatcher, cursor_pos, idle_ms, set_cursor_pos};
pub use monitors::{Monitor, enable_per_monitor_dpi, is_display_change, monitors};
pub use system::{
    Fullscreen, autostart_command, current_exe_command, fullscreen_state, remove_autostart,
    set_autostart,
};
pub use windows_env::{
    MoveError, SurfaceWatcher, WindowInfo, move_window, scan_surfaces, visible_windows, window_rect,
};

/// Fensterkennung (HWND als Zahl), damit Nutzer ohne windows-rs auskommen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowId(pub isize);

/// Monitorkennung (HMONITOR als Zahl). Nur bis zur naechsten Anzeigeaenderung gueltig.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MonitorId(pub isize);
