//! Stops and starts the pet process around an install.

use std::path::Path;

/// Window class of `companions.exe`. Pet windows share it, so the title picks the
/// hidden main window.
pub const PETS_CLASS: &str = "DesktopCompanions";
pub const PETS_TITLE: &str = "Desktop Companions";
/// Message that asks the pet process to save and quit (`WM_APP + 2`). The pet
/// process defines the same value.
pub const WM_UPDATE_QUIT: u32 = 0x8000 + 2;
/// Argument for a pet process started by the updater: it then does not start a
/// waiting update itself, so a package that cannot be installed never loops.
pub const NO_UPDATE_ARG: &str = "--no-update";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Asks the pet process that runs from `dir` to quit and waits until it is gone.
/// Pet processes started from other folders (a dev build) are left alone.
/// `Ok(true)` if one was running. An error if it does not quit in time; then
/// Setup must not run.
#[cfg(windows)]
pub fn stop(dir: &Path, timeout_ms: u32) -> Result<bool, String> {
    use windows_sys::Win32::Foundation::{CloseHandle, HWND, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, QueryFullProcessImageNameW,
        WaitForSingleObject,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowThreadProcessId, PostMessageW};

    let class = wide(PETS_CLASS);
    let title = wide(PETS_TITLE);
    let ours = dir.join("companions.exe").to_string_lossy().to_lowercase();
    let mut was_running = false;
    let mut after: HWND = std::ptr::null_mut();
    loop {
        let hwnd = unsafe { FindWindowExW(std::ptr::null_mut(), after, class.as_ptr(), title.as_ptr()) };
        if hwnd.is_null() {
            return Ok(was_running);
        }
        after = hwnd;
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        let proc = unsafe { OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if proc.is_null() {
            continue;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = unsafe { QueryFullProcessImageNameW(proc, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len) } != 0;
        let image = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
        if !ok || image != ours {
            unsafe { CloseHandle(proc) };
            continue;
        }
        was_running = true;
        unsafe { PostMessageW(hwnd, WM_UPDATE_QUIT, 0, 0) };
        let r = unsafe { WaitForSingleObject(proc, timeout_ms) };
        unsafe { CloseHandle(proc) };
        if r != WAIT_OBJECT_0 {
            return Err("companions.exe did not quit".into());
        }
        // Its windows are gone; search from the start again.
        after = std::ptr::null_mut();
    }
}

#[cfg(not(windows))]
pub fn stop(_dir: &Path, _timeout_ms: u32) -> Result<bool, String> {
    Ok(false)
}

/// Starts `companions.exe` from `dir`, as the same (never elevated) user.
pub fn launch(dir: &Path) -> Result<(), String> {
    std::process::Command::new(dir.join("companions.exe"))
        .arg(NO_UPDATE_ARG)
        .current_dir(dir)
        // Never hand our stdout pipe on: whoever reads our one line would wait for
        // the pets to exit.
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("could not start companions.exe: {e}"))
}
