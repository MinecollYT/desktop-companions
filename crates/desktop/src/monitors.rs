use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
    SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    MONITORINFOF_PRIMARY, SPI_SETWORKAREA, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_SETTINGCHANGE,
};
use windows::core::BOOL;

use crate::{MonitorId, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Monitor {
    pub id: MonitorId,
    /// Gesamter Bildschirm.
    pub bounds: Rect,
    /// Ohne Taskleiste/AppBars.
    pub work: Rect,
    /// Effektive DPI (96 = 100 %).
    pub dpi: u32,
    pub primary: bool,
}

impl Monitor {
    pub fn scale(&self) -> f32 {
        self.dpi as f32 / 96.0
    }
}

pub(crate) fn rect(r: RECT) -> Rect {
    Rect::new(r.left, r.top, r.right, r.bottom)
}

/// Setzt Per-Monitor-V2. Muss vor dem ersten Fenster laufen. `false`, wenn schon gesetzt
/// (z. B. per Manifest) oder nicht moeglich.
pub fn enable_per_monitor_dpi() -> bool {
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2).is_ok() }
}

/// Alle Monitore, primaerer zuerst.
pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn cb(h: HMONITOR, _: HDC, _: *mut RECT, lp: LPARAM) -> BOOL {
        let out = unsafe { &mut *(lp.0 as *mut Vec<Monitor>) };
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if unsafe { GetMonitorInfoW(h, &mut mi) }.as_bool() {
            let (mut dx, mut dy) = (96u32, 96u32);
            let _ = unsafe { GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) };
            out.push(Monitor {
                id: MonitorId(h.0 as isize),
                bounds: rect(mi.rcMonitor),
                work: rect(mi.rcWork),
                dpi: dx,
                primary: mi.dwFlags & MONITORINFOF_PRIMARY != 0,
            });
        }
        true.into()
    }
    let mut v: Vec<Monitor> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(cb), LPARAM(&mut v as *mut _ as isize));
    }
    v.sort_by_key(|m| (!m.primary, m.bounds.left, m.bounds.top));
    v
}

/// `true`, wenn diese Fensternachricht bedeutet: Monitore/Arbeitsbereiche neu lesen.
/// Im WndProc des Tierfensters aufrufen (WM_DISPLAYCHANGE, WM_DPICHANGED,
/// WM_SETTINGCHANGE mit SPI_SETWORKAREA, z. B. Taskleiste verschoben).
pub fn is_display_change(msg: u32, wparam: usize) -> bool {
    msg == WM_DISPLAYCHANGE
        || msg == WM_DPICHANGED
        || (msg == WM_SETTINGCHANGE && wparam as u32 == SPI_SETWORKAREA.0)
}
