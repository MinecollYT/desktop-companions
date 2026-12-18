//! Pet process `companions.exe`.
//!
//! One Win32 layered window per pet, drawn with UpdateLayeredWindow from a
//! DIB section (premultiplied BGRA). No GPU context, no framework, one thread.
//! Loop: MsgWaitForMultipleObjectsEx on window messages and the
//! file change notification of the config folder (no polling). Logic in `app`.
#![windows_subsystem = "windows"]

mod app;
mod assets;
mod bubble;
mod errwin;
mod fx;
mod gfx;
mod layered;
mod notice;
mod pixfont;
#[cfg(test)]
mod preview;
mod single;
mod sound;
mod text;
mod update;
mod world;

use std::cell::RefCell;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Storage::FileSystem::{
    FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FindCloseChangeNotification, FindFirstChangeNotificationW,
    FindNextChangeNotification,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::INFINITE;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use app::{App, MenuReq};
use layered::wide;

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Access to the state. `None` on reentrancy (e.g. messages during DestroyWindow).
fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

fn quit() {
    unsafe { PostQuitMessage(0) };
}

/// Show menu: build inside the borrow, TrackPopupMenu (modal) without the borrow, command inside the borrow again.
fn show_menu(owner: HWND, req: MenuReq) {
    let Some(menu) = with_app(|a| a.build_menu(&req)) else { return };
    let (x, y) = match req {
        MenuReq::Pet(_, x, y) => (x, y),
        MenuReq::Tray => desktop::cursor_pos(),
    };
    let cmd = unsafe {
        SetForegroundWindow(owner);
        let c = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, x, y, 0, owner, null());
        DestroyMenu(menu);
        PostMessageW(owner, WM_NULL, 0, 0);
        c
    };
    if cmd != 0 && with_app(|a| a.run_cmd(cmd as usize)) == Some(false) {
        quit();
    }
}

fn pending_menu(owner: HWND) {
    if let Some(Some(req)) = with_app(|a| a.menu_req.take()) {
        show_menu(owner, req);
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let def = || unsafe { DefWindowProcW(hwnd, msg, wp, lp) };
    let main = with_app(|a| a.main);
    let Some(main) = main else { return def() };
    if hwnd == main {
        return main_proc(hwnd, msg, wp, lp).unwrap_or_else(def);
    }
    // Pet windows
    if let Some(Some(i)) = with_app(|a| a.pet_by_hwnd(hwnd)) {
        match msg {
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_LBUTTONUP | WM_MOUSEMOVE | WM_CAPTURECHANGED | WM_RBUTTONUP => {
                with_app(|a| a.pet_mouse(i, msg));
                return 0;
            }
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            WM_SETCURSOR => {
                unsafe { SetCursor(LoadCursorW(null_mut(), IDC_HAND)) };
                return 1;
            }
            _ => return def(),
        }
    }
    // Decor/toys
    if let Some(Some(i)) = with_app(|a| a.deco_by_hwnd(hwnd)) {
        match msg {
            WM_LBUTTONDOWN | WM_MOUSEMOVE | WM_LBUTTONUP | WM_CAPTURECHANGED => {
                with_app(|a| a.deco_mouse(i, msg));
                return 0;
            }
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            WM_SETCURSOR => {
                unsafe { SetCursor(LoadCursorW(null_mut(), IDC_SIZEALL)) };
                return 1;
            }
            _ => return def(),
        }
    }
    // Popups (speech bubble, note, meme, gift)
    if let Some(Some(i)) = with_app(|a| a.popup_by_hwnd(hwnd)) {
        match msg {
            WM_NCHITTEST => {
                // Notes/memes movable via title bar trick
                if with_app(|a| a.popup_is_draggable(i)) == Some(true) {
                    return HTCAPTION as LRESULT;
                }
                return HTCLIENT as LRESULT;
            }
            WM_LBUTTONUP => {
                with_app(|a| a.popup_click(i));
                return 0;
            }
            WM_NCLBUTTONDBLCLK | WM_NCRBUTTONUP | WM_RBUTTONUP => {
                with_app(|a| a.close_popup(i));
                return 0;
            }
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            _ => return def(),
        }
    }
    def()
}

fn main_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    match msg {
        WM_TIMER => {
            let alive = with_app(|a| match wp {
                app::T_TICK => a.tick(),
                app::T_POP => {
                    a.on_popup_timer();
                    true
                }
                app::T_SCHED => {
                    a.on_sched();
                    true
                }
                app::T_FX => {
                    a.fx_tick();
                    true
                }
                app::T_SAVE => {
                    a.save_now();
                    true
                }
                update::T_UPDATE => {
                    a.on_update_timer();
                    true
                }
                app::T_RELOAD => {
                    unsafe { KillTimer(hwnd, app::T_RELOAD) };
                    a.reload_files();
                    true
                }
                _ => true,
            });
            if alive == Some(false) {
                quit();
            }
            pending_menu(hwnd);
            Some(0)
        }
        update::WM_UPDATE_RESULT => {
            with_app(|a| a.on_update_result());
            Some(0)
        }
        update::WM_UPDATE_QUIT => {
            // The update helper is about to start the installer: save and quit.
            with_app(|a| a.upd.quit_for_update = true);
            quit();
            Some(0)
        }
        app::WM_TRAY => {
            let ev = (lp & 0xFFFF) as u32;
            if ev == WM_RBUTTONUP || ev == WM_CONTEXTMENU {
                show_menu(hwnd, MenuReq::Tray);
            } else if ev == WM_LBUTTONDBLCLK {
                with_app(|a| a.open_settings());
            }
            Some(0)
        }
        WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE if desktop::is_display_change(msg, wp) => {
            with_app(|a| a.refresh_monitors());
            None
        }
        WM_ENDSESSION if wp != 0 => {
            with_app(|a| a.shutdown());
            Some(0)
        }
        _ => {
            if with_app(|a| a.taskbar_created) == Some(msg) && msg != 0 {
                with_app(|a| a.add_tray());
                return Some(0);
            }
            None
        }
    }
}

fn main() {
    // Only one pet process per user and data folder. A second start exits without a window;
    // a relaunch after an update waits briefly for the old process to finish.
    let app_dir = companion_core::paths::app_dir();
    let Some(_instance) = single::acquire(&single::mutex_name(&app_dir.to_string_lossy()), single::WAIT_MS) else {
        return;
    };
    // A verified update from the last run waits: let the helper install it first.
    let cfg = companion_core::Config::load(&companion_core::paths::config_file()).unwrap_or_default();
    if update::apply_pending_on_start(&cfg.updates) {
        return;
    }
    drop(cfg);
    desktop::enable_per_monitor_dpi();
    unsafe {
        let hinst = GetModuleHandleW(null());
        let class = wide("DesktopCompanions");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: class.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassExW(&wc);
        // Invisible top-level window (no HWND_MESSAGE, so broadcasts like
        // WM_DISPLAYCHANGE and TaskbarCreated arrive) for timers and tray.
        let main = CreateWindowExW(WS_EX_TOOLWINDOW, class.as_ptr(), wide("Desktop Companions").as_ptr(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), hinst, null());
        let app = App::new(main, class);
        APP.with(|a| *a.borrow_mut() = Some(app));

        // Watch the config folder (settings save -> reload)
        let dir = wide(&companion_core::paths::app_dir().to_string_lossy());
        let change = FindFirstChangeNotificationW(dir.as_ptr(), 0, FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_FILE_NAME);
        let handles = [change];
        let n = if change == INVALID_HANDLE_VALUE { 0 } else { 1 };

        let mut msg: MSG = std::mem::zeroed();
        'outer: loop {
            let r = MsgWaitForMultipleObjectsEx(n, handles.as_ptr(), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            if n == 1 && r == WAIT_OBJECT_0 {
                FindNextChangeNotification(change);
                // Debounce: saving = write tmp + rename = several events
                SetTimer(main, app::T_RELOAD, 150, None);
            }
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    break 'outer;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            // WinEvent hooks only set a flag; evaluate here (window moved, foreground ...)
            with_app(|a| a.check_surfaces());
        }
        if n == 1 {
            FindCloseChangeNotification(change);
        }
        with_app(|a| {
            a.upd.on_exit(&a.cfg.updates);
            a.shutdown();
        });
        let app = APP.with(|a| a.borrow_mut().take());
        drop(app);
        DestroyWindow(main);
    }
}
