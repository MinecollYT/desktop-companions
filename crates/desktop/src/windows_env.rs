//! Foreign windows: enumerate, evaluate as surfaces, watch, move.

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE,
    EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_SHOW, EVENT_OBJECT_UNCLOAKED,
    EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, EnumWindows,
    GA_ROOT, GWL_EXSTYLE, GWL_STYLE, GetAncestor, GetClassNameW, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, IsZoomed, OBJID_WINDOW,
    SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos,
    WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WS_CAPTION, WS_CHILD, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_POPUP, WS_THICKFRAME,
};
use windows::core::BOOL;

use crate::monitors::{monitors, rect};
use crate::{Rect, Surfaces, WindowId, compute_surfaces};

#[derive(Clone, Debug)]
pub struct WindowInfo {
    pub id: WindowId,
    /// Visible frame (DWMWA_EXTENDED_FRAME_BOUNDS, without invisible resize borders).
    pub rect: Rect,
    pub class: String,
    pub maximized: bool,
}

fn hwnd(id: WindowId) -> HWND {
    HWND(id.0 as *mut _)
}

fn class_name(h: HWND) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut buf) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

const SHELL_CLASSES: &[&str] = &[
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "Windows.UI.Core.CoreWindow",
    "XamlExplorerHostIslandWindow",
    "TopLevelWindowForOverflowXamlIsland",
];

fn is_cloaked(h: HWND) -> bool {
    let mut cloaked: u32 = 0;
    unsafe { DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as *mut _, 4) }.is_ok()
        && cloaked != 0
}

fn frame_rect(h: HWND) -> Option<Rect> {
    let mut r = RECT::default();
    let ok = unsafe {
        DwmGetWindowAttribute(
            h,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut _ as *mut _,
            size_of::<RECT>() as u32,
        )
    }
    .is_ok()
        || unsafe { GetWindowRect(h, &mut r) }.is_ok();
    ok.then(|| rect(r))
}

/// Visible frame of a window (e.g. to follow up after `move_window`).
pub fn window_rect(id: WindowId) -> Option<Rect> {
    frame_rect(hwnd(id))
}

fn own_pid() -> u32 {
    unsafe { GetCurrentProcessId() }
}

fn window_pid(h: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    pid
}

/// Visible top-level windows of other programs, **topmost first**.
/// Excluded: own process windows, invisible, minimized, cloaked (other virtual
/// desktops, background UWP), click-through overlays, tool windows, shell/desktop.
pub fn visible_windows() -> Vec<WindowInfo> {
    unsafe extern "system" fn cb(h: HWND, lp: LPARAM) -> BOOL {
        let st = unsafe { &mut *(lp.0 as *mut (u32, Vec<WindowInfo>)) };
        if let Some(w) = unsafe { inspect(h, st.0) } {
            st.1.push(w);
        }
        true.into()
    }
    unsafe fn inspect(h: HWND, me: u32) -> Option<WindowInfo> {
        unsafe {
            if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
                return None;
            }
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
            if ex & (WS_EX_TRANSPARENT.0 | WS_EX_TOOLWINDOW.0) != 0 {
                return None;
            }
            if window_pid(h) == me || is_cloaked(h) {
                return None;
            }
            let class = class_name(h);
            if SHELL_CLASSES.contains(&class.as_str()) {
                return None;
            }
            let rect = frame_rect(h)?;
            if rect.width() < 16 || rect.height() < 16 {
                return None;
            }
            Some(WindowInfo {
                id: WindowId(h.0 as isize),
                rect,
                class,
                maximized: IsZoomed(h).as_bool(),
            })
        }
    }
    let mut st = (own_pid(), Vec::new());
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut st as *mut _ as isize));
    }
    st.1
}

/// Reads monitors and windows and computes all surfaces (occlusion taken into account).
/// `min_len`: shorter pieces are dropped (e.g. pet width).
pub fn scan_surfaces(min_len: i32) -> Surfaces {
    let work: Vec<_> = monitors().into_iter().map(|m| (m.id, m.work)).collect();
    let wins: Vec<_> = visible_windows()
        .into_iter()
        .map(|w| (w.id, w.rect))
        .collect();
    compute_surfaces(&work, &wins, min_len)
}

// ---------------------------------------------------------------------------
// Watching via WinEvent hook (no polling).

static DIRTY: AtomicBool = AtomicBool::new(true);

unsafe extern "system" fn win_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    h: HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    // Whole windows only; cursor/caret/controls would fire LOCATIONCHANGE constantly otherwise.
    if h.0.is_null() || id_object != OBJID_WINDOW.0 || id_child != CHILDID_SELF as i32 {
        return;
    }
    if event == EVENT_OBJECT_LOCATIONCHANGE
        || event == EVENT_OBJECT_SHOW
        || event == EVENT_OBJECT_HIDE
    {
        // Top-level only, and only windows that `visible_windows` would also return.
        // Tool windows/overlays (e.g. Qt tooltips) otherwise fire ~10x per second.
        unsafe {
            if GetAncestor(h, GA_ROOT) != h {
                return;
            }
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
            if ex & (WS_EX_TRANSPARENT.0 | WS_EX_TOOLWINDOW.0) != 0 {
                return;
            }
            if event == EVENT_OBJECT_LOCATIONCHANGE && (!IsWindowVisible(h).as_bool()) {
                return;
            }
        }
    }
    DIRTY.store(true, Ordering::Relaxed);
}

/// Sets a dirty flag as soon as windows move, appear, disappear, change
/// focus or get minimized/restored. Out-of-context hook:
/// the thread that calls `install` needs a message loop.
/// The hooks are removed on drop.
pub struct SurfaceWatcher {
    hooks: Vec<HWINEVENTHOOK>,
}

impl SurfaceWatcher {
    pub fn install() -> Self {
        let ranges = [
            (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
            (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
            (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE), // DESTROY, SHOW, HIDE
            (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
            (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
        ];
        let hooks = ranges
            .iter()
            .map(|&(a, b)| unsafe {
                SetWinEventHook(
                    a,
                    b,
                    None,
                    Some(win_event),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                )
            })
            .filter(|h| !h.is_invalid())
            .collect();
        DIRTY.store(true, Ordering::Relaxed);
        Self { hooks }
    }

    /// `true` if something happened since the last call (resets).
    pub fn take_dirty(&self) -> bool {
        DIRTY.swap(false, Ordering::Relaxed)
    }

    /// Forces a recompute (e.g. after a display change).
    pub fn mark_dirty(&self) {
        DIRTY.store(true, Ordering::Relaxed);
    }

    pub fn hook_count(&self) -> usize {
        self.hooks.len()
    }
}

impl Drop for SurfaceWatcher {
    fn drop(&mut self) {
        for h in self.hooks.drain(..) {
            unsafe {
                let _ = UnhookWinEvent(h);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Moving foreign windows.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveError {
    /// No longer exists, invisible or minimized.
    Gone,
    /// Own window, child window, shell/desktop, tool/popup window without frame.
    NotAllowed,
    Maximized,
    /// SetWindowPos failed (e.g. target process runs as admin, UIPI).
    Failed,
}

/// Moves a foreign normal top-level window by `dx`/`dy` pixels.
/// Asynchronous (SWP_ASYNCWINDOWPOS), so it does not block on hanging programs;
/// activates nothing, does not change Z order.
pub fn move_window(id: WindowId, dx: i32, dy: i32) -> Result<(), MoveError> {
    let h = hwnd(id);
    unsafe {
        if h.0.is_null()
            || !IsWindow(Some(h)).as_bool()
            || !IsWindowVisible(h).as_bool()
            || IsIconic(h).as_bool()
        {
            return Err(MoveError::Gone);
        }
        if IsZoomed(h).as_bool() {
            return Err(MoveError::Maximized);
        }
        let style = GetWindowLongPtrW(h, GWL_STYLE) as u32;
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        let framed = style & (WS_CAPTION.0 | WS_THICKFRAME.0) != 0;
        if style & WS_CHILD.0 != 0
            || (style & WS_POPUP.0 != 0 && !framed)
            || ex & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0 | WS_EX_TRANSPARENT.0) != 0
            || GetAncestor(h, GA_ROOT) != h
            || window_pid(h) == own_pid()
            || SHELL_CLASSES.contains(&class_name(h).as_str())
        {
            return Err(MoveError::NotAllowed);
        }
        let mut r = RECT::default();
        GetWindowRect(h, &mut r).map_err(|_| MoveError::Gone)?;
        SetWindowPos(
            h,
            None,
            r.left + dx,
            r.top + dy,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
        )
        .map_err(|_| MoveError::Failed)
    }
}
