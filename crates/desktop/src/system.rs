//! Vollbild-Erkennung und Autostart.

use windows::Win32::Foundation::RECT;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, HWND};
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONULL, MonitorFromWindow};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::UI::Shell::{
    QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowRect};
use windows::core::{HSTRING, PCWSTR, w};

use crate::MonitorId;
use crate::monitors::{Monitor, rect};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fullscreen {
    /// Windows meldet Vollbild/Praesentation/"Nicht stoeren"-artigen Zustand (QUNS).
    pub system_busy: bool,
    /// Monitor, den das Vordergrundfenster vollstaendig bedeckt (ohne Desktop/Shell).
    pub monitor: Option<MonitorId>,
}

impl Fullscreen {
    /// Soll das Tier auf diesem Monitor verschwinden?
    pub fn hides(&self, m: &Monitor) -> bool {
        self.monitor == Some(m.id) || (self.system_busy && self.monitor.is_none() && m.primary)
    }
}

/// Zwei Win32-Aufrufe plus ein Rechteck-Vergleich: billig genug fuer ein paar Mal pro Sekunde,
/// besser aber nur nach FOREGROUND-/LOCATIONCHANGE-Events (siehe `SurfaceWatcher`).
pub fn fullscreen_state() -> Fullscreen {
    let system_busy = matches!(
        unsafe { SHQueryUserNotificationState() },
        Ok(s) if s == QUNS_BUSY || s == QUNS_RUNNING_D3D_FULL_SCREEN || s == QUNS_PRESENTATION_MODE
    );
    Fullscreen {
        system_busy,
        monitor: foreground_fullscreen_monitor(),
    }
}

fn foreground_fullscreen_monitor() -> Option<MonitorId> {
    let fg: HWND = unsafe { GetForegroundWindow() };
    if fg.0.is_null() {
        return None;
    }
    let mut buf = [0u16; 32];
    let n = unsafe { windows::Win32::UI::WindowsAndMessaging::GetClassNameW(fg, &mut buf) };
    let class = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
    if matches!(
        class.as_str(),
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    ) {
        return None;
    }
    let hm = unsafe { MonitorFromWindow(fg, MONITOR_DEFAULTTONULL) };
    if hm.is_invalid() {
        return None;
    }
    let mut r = RECT::default();
    unsafe { GetWindowRect(fg, &mut r) }.ok()?;
    let r = rect(r);
    let id = MonitorId(hm.0 as isize);
    let mon = crate::monitors::monitors()
        .into_iter()
        .find(|m| m.id == id)?;
    let b = mon.bounds;
    (r.left <= b.left && r.top <= b.top && r.right >= b.right && r.bottom >= b.bottom).then_some(id)
}

// ---------------------------------------------------------------------------
// Autostart ueber HKCU\Software\Microsoft\Windows\CurrentVersion\Run

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");

/// Pfad der laufenden Exe in Anfuehrungszeichen, passend fuer `set_autostart`.
pub fn current_exe_command() -> Option<String> {
    std::env::current_exe()
        .ok()
        .map(|p| format!("\"{}\"", p.display()))
}

pub fn set_autostart(name: &str, command: &str) -> windows::core::Result<()> {
    let name = HSTRING::from(name);
    let data: Vec<u16> = command.encode_utf16().chain([0]).collect();
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            &name,
            REG_SZ.0,
            Some(data.as_ptr() as *const _),
            (data.len() * 2) as u32,
        )
        .ok()
    }
}

/// Entfernt den Eintrag. Kein Fehler, wenn er nicht existiert.
pub fn remove_autostart(name: &str) -> windows::core::Result<()> {
    let name = HSTRING::from(name);
    let e = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, &name) };
    if e == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        e.ok()
    }
}

/// Eingetragener Befehl oder `None`.
pub fn autostart_command(name: &str) -> Option<String> {
    let name = HSTRING::from(name);
    let mut buf = vec![0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let e = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            &name,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut _),
            Some(&mut size),
        )
    };
    if e.is_err() {
        return None;
    }
    let len = (size as usize / 2).saturating_sub(1);
    Some(String::from_utf16_lossy(&buf[..len]))
}
