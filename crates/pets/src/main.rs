//! Tierprozess (M1 Technik-Prototyp).
//!
//! Ein Win32-Layered-Window pro Tier, gezeichnet per UpdateLayeredWindow aus einem
//! CPU-Puffer (premultiplied BGRA). Kein GPU-Kontext, kein Framework.
//! Schleife: GetMessageW + SetTimer. Laeuft das Tier nicht, ist kein Timer aktiv
//! ausser einem einzigen One-Shot-Timer fuer das Ende der Pause -> 0 % CPU.
#![windows_subsystem = "windows"]

mod sprite;

use std::cell::RefCell;
use std::process::{Child, Command};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use sprite::{Frames, SPRITE};

/// Pixel-Skalierung (nearest-neighbor). Spaeter einstellbar ("Groesse skalieren").
const SCALE: i32 = 3;
const W: i32 = SPRITE as i32 * SCALE;
const H: i32 = SPRITE as i32 * SCALE;
/// Leere Sprite-Zeilen unter den Fuessen (Ente: Zeile 31 ist leer).
const FOOT_PAD: i32 = SCALE;
/// Framerate-Limit fuer Bewegung (ms pro Tick, ~30 fps).
const TICK_MS: u32 = 33;
/// Animationsframe-Wechsel alle n Ticks.
const ANIM_TICKS: u32 = 6;

const TIMER_TICK: usize = 1;
const TIMER_RESUME: usize = 2;
const WM_TRAY: u32 = WM_APP + 1;
const ID_SETTINGS: usize = 100;
const ID_QUIT: usize = 101;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Walk,
    Sit,
    Drag,
    Fall,
}

struct State {
    hwnd: HWND,
    mem_dc: HDC,
    bits: *mut u32,
    frames: Frames,
    x: i32,
    y: f32,
    vy: f32,
    dir: i32,
    mode: Mode,
    tick: u32,
    frame: usize,
    drawn: Option<(usize, i32)>,
    grab: POINT,
    rng: u32,
    tray: NOTIFYICONDATAW,
    taskbar_created: u32,
    settings: Option<Child>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

impl State {
    fn rand(&mut self, n: u32) -> u32 {
        // xorshift32, reicht fuer Verhalten
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x % n
    }

    /// Arbeitsbereich (ohne Taskleiste) des Monitors, auf dem das Tier gerade ist.
    fn work_area(&self) -> RECT {
        unsafe {
            let pt = POINT {
                x: self.x + W / 2,
                y: self.y as i32 + H / 2,
            };
            let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(mon, &mut mi);
            mi.rcWork
        }
    }

    fn floor_y(&self) -> f32 {
        (self.work_area().bottom - H + FOOT_PAD) as f32
    }

    /// Zeichnet nur, wenn sich Frame oder Blickrichtung geaendert haben; sonst nur Position.
    fn present(&mut self) {
        let key = (self.frame, self.dir);
        unsafe {
            if self.drawn != Some(key) {
                let buf = std::slice::from_raw_parts_mut(self.bits, (W * H) as usize);
                self.frames
                    .blit(self.frame, self.dir < 0, SCALE as usize, buf);
                self.drawn = Some(key);
                let pt = POINT {
                    x: self.x,
                    y: self.y as i32,
                };
                let sz = SIZE { cx: W, cy: H };
                let src = POINT { x: 0, y: 0 };
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                UpdateLayeredWindow(
                    self.hwnd,
                    null_mut(),
                    &pt,
                    &sz,
                    self.mem_dc,
                    &src,
                    0,
                    &blend,
                    ULW_ALPHA,
                );
            } else {
                SetWindowPos(
                    self.hwnd,
                    null_mut(),
                    self.x,
                    self.y as i32,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
    }

    fn start_ticking(&mut self) {
        unsafe {
            KillTimer(self.hwnd, TIMER_RESUME);
            SetTimer(self.hwnd, TIMER_TICK, TICK_MS, None);
        }
    }

    /// Hinsetzen: Tick-Timer aus, ein einzelner Timer weckt spaeter wieder auf.
    fn sit(&mut self) {
        self.mode = Mode::Sit;
        self.frame = 0;
        self.present();
        let ms = 2000 + self.rand(4000);
        unsafe {
            KillTimer(self.hwnd, TIMER_TICK);
            SetTimer(self.hwnd, TIMER_RESUME, ms, None);
        }
    }

    fn on_tick(&mut self) {
        match self.mode {
            Mode::Walk => {
                let wa = self.work_area();
                self.x += self.dir;
                if self.x <= wa.left {
                    self.x = wa.left;
                    self.dir = 1;
                } else if self.x + W >= wa.right {
                    self.x = wa.right - W;
                    self.dir = -1;
                }
                self.y = self.floor_y();
                self.tick += 1;
                if self.tick.is_multiple_of(ANIM_TICKS) {
                    self.frame = (self.frame + 1) % self.frames.len();
                }
                self.present();
                if self.rand(400) == 0 {
                    self.sit();
                } else if self.rand(600) == 0 {
                    self.dir = -self.dir;
                }
            }
            Mode::Fall => {
                self.vy += 1.2;
                self.y += self.vy;
                let floor = self.floor_y();
                if self.y >= floor {
                    self.y = floor;
                    self.vy = 0.0;
                    self.mode = Mode::Walk;
                }
                self.present();
            }
            Mode::Sit | Mode::Drag => unsafe {
                KillTimer(self.hwnd, TIMER_TICK);
            },
        }
    }

    fn add_tray(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_ADD, &self.tray);
        }
    }

    fn open_settings(&mut self) {
        if let Some(c) = &mut self.settings
            && matches!(c.try_wait(), Ok(None)) {
                return; // laeuft schon
            }
        let exe = std::env::current_exe()
            .ok()
            .map(|p| p.with_file_name("companions-settings.exe"));
        self.settings = exe.and_then(|p| Command::new(p).spawn().ok());
        if let Some(c) = &self.settings {
            // Kindprozess darf sein Fenster in den Vordergrund holen
            unsafe { AllowSetForegroundWindow(c.id()) };
        }
    }
}

fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|s| s.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

fn show_menu(hwnd: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        AppendMenuW(menu, MF_STRING, ID_SETTINGS, wide("Einstellungen").as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, ID_QUIT, wide("Beenden").as_ptr());
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            null(),
        );
        DestroyMenu(menu);
        match cmd as usize {
            ID_SETTINGS => {
                with_state(|s| s.open_settings());
            }
            ID_QUIT => {
                DestroyWindow(hwnd);
            }
            _ => {}
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TIMER => {
                with_state(|s| match wp {
                    TIMER_TICK => s.on_tick(),
                    TIMER_RESUME => {
                        s.mode = Mode::Walk;
                        if s.rand(2) == 0 {
                            s.dir = -s.dir;
                        }
                        s.start_ticking();
                    }
                    _ => {}
                });
                0
            }
            WM_LBUTTONDOWN => {
                SetCapture(hwnd);
                with_state(|s| {
                    s.mode = Mode::Drag;
                    s.grab = POINT {
                        x: (lp & 0xFFFF) as i16 as i32,
                        y: ((lp >> 16) & 0xFFFF) as i16 as i32,
                    };
                    KillTimer(hwnd, TIMER_TICK);
                    KillTimer(hwnd, TIMER_RESUME);
                });
                0
            }
            WM_MOUSEMOVE => {
                with_state(|s| {
                    if s.mode == Mode::Drag {
                        let mut pt = POINT { x: 0, y: 0 };
                        GetCursorPos(&mut pt);
                        s.x = pt.x - s.grab.x;
                        s.y = (pt.y - s.grab.y) as f32;
                        s.present();
                    }
                });
                0
            }
            WM_LBUTTONUP | WM_CAPTURECHANGED => {
                if msg == WM_LBUTTONUP {
                    ReleaseCapture();
                }
                with_state(|s| {
                    if s.mode == Mode::Drag {
                        s.mode = Mode::Fall;
                        s.vy = 0.0;
                        s.start_ticking();
                    }
                });
                0
            }
            WM_RBUTTONUP => {
                show_menu(hwnd);
                0
            }
            WM_TRAY => {
                let ev = (lp & 0xFFFF) as u32;
                if ev == WM_RBUTTONUP || ev == WM_CONTEXTMENU {
                    show_menu(hwnd);
                } else if ev == WM_LBUTTONDBLCLK {
                    with_state(|s| s.open_settings());
                }
                0
            }
            WM_DESTROY => {
                with_state(|s| {
                    Shell_NotifyIconW(NIM_DELETE, &s.tray);
                });
                PostQuitMessage(0);
                0
            }
            _ => {
                let tb = with_state(|s| s.taskbar_created).unwrap_or(0);
                if tb != 0 && msg == tb {
                    with_state(|s| s.add_tray());
                    return 0;
                }
                DefWindowProcW(hwnd, msg, wp, lp)
            }
        }
    }
}

fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let hinst = GetModuleHandleW(null());
        let class = wide("DesktopCompanionsPet");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst,
            hCursor: LoadCursorW(null_mut(), IDC_HAND),
            lpszClassName: class.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassExW(&wc);
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            class.as_ptr(),
            wide("Desktop Companion").as_ptr(),
            WS_POPUP,
            0,
            0,
            W,
            H,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );

        // DIB-Section als Zeichenflaeche (top-down, 32 bpp, premultiplied BGRA)
        let screen = GetDC(null_mut());
        let mem_dc = CreateCompatibleDC(screen);
        ReleaseDC(null_mut(), screen);
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: W,
            biHeight: -H,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut bits: *mut core::ffi::c_void = null_mut();
        let dib = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        SelectObject(mem_dc, dib);

        let frames = Frames::new();

        // Tray-Icon aus dem Sprite
        let mut tray: NOTIFYICONDATAW = std::mem::zeroed();
        tray.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        tray.hWnd = hwnd;
        tray.uID = 1;
        tray.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        tray.uCallbackMessage = WM_TRAY;
        tray.hIcon = frames.make_icon();
        for (d, c) in tray
            .szTip
            .iter_mut()
            .zip("Desktop Companions".encode_utf16())
        {
            *d = c;
        }

        let mut st = State {
            hwnd,
            mem_dc,
            bits: bits as *mut u32,
            frames,
            x: 200,
            y: 0.0,
            vy: 0.0,
            dir: 1,
            mode: Mode::Walk,
            tick: 0,
            frame: 0,
            drawn: None,
            grab: POINT { x: 0, y: 0 },
            rng: GetTickCount64() as u32 | 1,
            tray,
            taskbar_created: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
            settings: None,
        };
        let wa = st.work_area();
        st.x = wa.left + 200;
        st.y = st.floor_y();
        st.add_tray();
        st.present();
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        st.start_ticking();
        STATE.with(|s| *s.borrow_mut() = Some(st));

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
