//! `companions-update.exe`: the short-lived update helper.
//!
//! Started by the pet process or the settings window, prints exactly one line on
//! stdout and exits:
//!
//! - `companions-update check`: `none`, `available <version>`, `disabled` or
//!   `error <reason>`
//! - `companions-update download`: like `check`, but downloads and verifies a newer
//!   release into the update folder; `ready <version>` when done
//! - `companions-update install [--relaunch]`: download if needed, then install
//! - `companions-update apply [--relaunch]`: install the installer that waits in
//!   the update folder
//!
//! Installing asks the pet process to save and quit, verifies the installer once
//! more and starts it silently, like rift does when it quits. With `--relaunch`
//! Setup starts the pets again; if the installer cannot run, the helper starts the
//! old pets itself.
#![windows_subsystem = "windows"]

use std::io::Write;
use std::path::PathBuf;

use companion_updater::{self as up, Ready, Result, pets};

/// How long the pet process gets to save and quit.
const STOP_TIMEOUT_MS: u32 = 15_000;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let relaunch = args.iter().any(|a| a == "--relaunch");
    let line = match args.first().map(String::as_str) {
        Some("check") => cmd_check(),
        Some("download") => locked(cmd_download),
        Some("install") => locked(|| cmd_install(relaunch)),
        Some("apply") => locked(|| cmd_apply(relaunch)),
        _ => "error usage: companions-update check|download|install|apply [--relaunch]".to_string(),
    };
    log(&line);
    let mut out = std::io::stdout();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

/// Folder of the installed exes.
fn install_dir() -> Result<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .ok_or_else(|| "install folder unknown".to_string())
}

fn cmd_check() -> String {
    if !up::pubkey_configured() {
        return "disabled".into();
    }
    match up::check(up::CURRENT_VERSION) {
        Ok(Some(rel)) => format!("available {}", rel.version),
        Ok(None) => "none".into(),
        Err(e) => format!("error {e}"),
    }
}

/// The newest release as a verified package in the update folder, `None` if this
/// build is up to date.
fn fetch() -> Result<Option<Ready>> {
    let dir = up::cache_dir();
    let Some(rel) = up::check(up::CURRENT_VERSION)? else {
        // Up to date: leftovers of an installed update go.
        up::prune(&dir);
        return Ok(None);
    };
    if let Some(ready) = up::cached(&dir, &rel.version) {
        return Ok(Some(ready));
    }
    up::download_to(&dir, &rel).map(Some)
}

fn cmd_download() -> String {
    if !up::pubkey_configured() {
        return "disabled".into();
    }
    match fetch() {
        Ok(Some(ready)) => format!("ready {}", ready.version),
        Ok(None) => "none".into(),
        Err(e) => format!("error {e}"),
    }
}

fn cmd_install(relaunch: bool) -> String {
    if !up::pubkey_configured() {
        return "disabled".into();
    }
    match fetch() {
        Ok(Some(ready)) => install_ready(&ready, relaunch),
        Ok(None) => "none".into(),
        Err(e) => format!("error {e}"),
    }
}

fn cmd_apply(relaunch: bool) -> String {
    let dir = up::cache_dir();
    let result = match up::pending_version(&dir) {
        None => "none".to_string(),
        Some(v) if !up::is_newer(up::CURRENT_VERSION, &v) => {
            // Installed already or older than this build: never a downgrade.
            up::prune(&dir);
            "none".to_string()
        }
        Some(v) => match Ready::at(&dir, &v) {
            Ok(ready) => return install_ready(&ready, relaunch),
            Err(e) => format!("error {e}"),
        },
    };
    // Started by a pet process that quit for the update: bring it back.
    if relaunch && let Ok(d) = install_dir() {
        let _ = pets::launch(&d);
    }
    result
}

/// Stops the pet process and starts the verified installer. The installer stays in
/// the update folder while it runs; the next check deletes it.
fn install_ready(ready: &Ready, relaunch: bool) -> String {
    let dir = match install_dir() {
        Ok(d) => d,
        Err(e) => return format!("error {e}"),
    };
    // Cheap check first, so the pets are not stopped for a broken file.
    if let Err(e) = up::open_verified(ready, up::RELEASE_PUBKEY) {
        ready.discard();
        if relaunch {
            let _ = pets::launch(&dir);
        }
        return format!("error {e}");
    }
    if let Err(e) = pets::stop(&dir, STOP_TIMEOUT_MS) {
        // Still running: install nothing, keep the installer for the next try.
        return format!("error {e}");
    }
    // `launch` verifies again through a locked handle right before starting it.
    match up::launch(ready, relaunch) {
        Ok(()) => format!("installing {}", ready.version),
        Err(e) => {
            if relaunch {
                let _ = pets::launch(&dir);
            }
            format!("error {e}")
        }
    }
}

/// Runs `f` while no other helper downloads or installs.
fn locked(f: impl FnOnce() -> String) -> String {
    match single_instance() {
        Some(_guard) => f(),
        None => "error another update is running".into(),
    }
}

#[cfg(windows)]
struct Guard(windows_sys::Win32::Foundation::HANDLE);

#[cfg(windows)]
impl Drop for Guard {
    fn drop(&mut self) {
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
    }
}

#[cfg(windows)]
fn single_instance() -> Option<Guard> {
    use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    let name: Vec<u16> = "Local\\DesktopCompanionsUpdate".encode_utf16().chain(Some(0)).collect();
    let h = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if h.is_null() {
        return None;
    }
    let guard = Guard(h);
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return None;
    }
    Some(guard)
}

#[cfg(not(windows))]
fn single_instance() -> Option<()> {
    Some(())
}

/// Keeps the last result in `%LOCALAPPDATA%\DesktopCompanions\update.log` for
/// troubleshooting. Never leaves the machine.
fn log(line: &str) {
    let Some(dir) = up::cache_dir().parent().map(PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(&dir);
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let _ = std::fs::write(dir.join("update.log"), format!("{secs} v{} {line}\n", up::CURRENT_VERSION));
}
