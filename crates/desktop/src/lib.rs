//! Win32 environment for the desktop pets, independent of rendering.
//!
//! All coordinates are physical pixels. Call [`enable_per_monitor_dpi`] first
//! (or use a manifest with PerMonitorV2).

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

/// Window identifier (HWND as a number), so users get by without windows-rs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowId(pub isize);

/// Monitor identifier (HMONITOR as a number). Valid only until the next display change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MonitorId(pub isize);
