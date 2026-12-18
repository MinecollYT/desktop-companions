//! Update check of the pet process.
//!
//! All network, TLS and signature work happens in the helper process
//! `companions-update.exe` (crate `companion-updater`). This process only starts it,
//! at most once at start and once every 24 h, and reads one line from its stdout on
//! a short-lived thread. Between checks there is one idle Win32 timer and nothing
//! else: no thread, no socket, no extra memory.

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;

use companion_core::config::UpdateCfg;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

/// Timer id for the next check.
pub const T_UPDATE: usize = 20;
/// The helper asks this process to save and quit before it starts Setup. Same
/// value as `companion_updater::pets::WM_UPDATE_QUIT`.
pub const WM_UPDATE_QUIT: u32 = WM_APP + 2;
/// The check thread has a result.
pub const WM_UPDATE_RESULT: u32 = WM_APP + 3;
/// First check one minute after start, so login stays fast.
pub const FIRST_DELAY_MS: u32 = 60_000;
const INTERVAL_MS: u32 = 24 * 3600 * 1000;
/// Focus mode or a fullscreen app: try again later instead of disturbing.
const RETRY_MS: u32 = 30 * 60 * 1000;
/// Set by the helper on a pet process it started; see `--no-update` in the helper.
const NO_UPDATE_ARG: &str = "--no-update";
/// Never run a console window for the helper.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// What a check found.
#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    /// Newer release on GitHub, not downloaded (auto install off).
    Available(String),
    /// Newer release downloaded and verified, installs on quit.
    Ready(String),
}

#[derive(Default)]
pub struct Updater {
    rx: Option<mpsc::Receiver<String>>,
    pub found: Option<Found>,
    /// Version that already got a speech bubble in this run.
    announced: Option<String>,
    /// The helper asked us to quit; do not start another helper on exit.
    pub quit_for_update: bool,
}

fn helper() -> Option<PathBuf> {
    let p = std::env::current_exe().ok()?.with_file_name("companions-update.exe");
    p.is_file().then_some(p)
}

/// A build inside a cargo target folder never updates itself, so a dev build is
/// never replaced by a release.
fn dev_build() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(".cargo-lock").exists()))
        .unwrap_or(true)
}

/// Starts the helper detached, without waiting.
fn spawn_detached(args: &[&str]) -> bool {
    let Some(exe) = helper() else { return false };
    Command::new(exe)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

/// Called at the very start of `main`: a verified update that waits from the last
/// run (for example the PC was shut down) is installed now. `true` = quit at once,
/// the helper starts the new version.
pub fn apply_pending_on_start(cfg: &UpdateCfg) -> bool {
    if !cfg.check || !cfg.auto_install || dev_build() || std::env::args().any(|a| a == NO_UPDATE_ARG) {
        return false;
    }
    let Some(dir) = std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("DesktopCompanions").join("updates")) else {
        return false;
    };
    // Only a newer version counts: after an update the installer stays until the next
    // check deletes it, and must not trigger another restart.
    let current = version_triple(env!("CARGO_PKG_VERSION"));
    let waiting = std::fs::read_dir(dir).is_ok_and(|rd| {
        rd.flatten().any(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            let v = n.strip_prefix("DesktopCompanions-Setup-").and_then(|r| r.strip_suffix(".exe"));
            v.and_then(version_triple).is_some_and(|v| Some(v) > current)
        })
    });
    // The helper verifies signature and version again before anything runs.
    waiting && spawn_detached(&["apply", "--relaunch"])
}

/// `1.2.3` as numbers. Releases only use this form (see `scripts/release.ps1`).
fn version_triple(v: &str) -> Option<(u64, u64, u64)> {
    let mut it = v.split('.').map(|p| p.parse::<u64>().ok());
    let t = (it.next()??, it.next()??, it.next()??);
    it.next().is_none().then_some(t)
}

impl Updater {
    /// Timer fired. Starts a check if allowed and returns the delay to the next one.
    pub fn on_timer(&mut self, main: HWND, cfg: &UpdateCfg, busy: bool) -> u32 {
        if !cfg.check || dev_build() || matches!(self.found, Some(Found::Ready(_))) {
            return INTERVAL_MS;
        }
        if busy || self.rx.is_some() {
            return RETRY_MS;
        }
        let Some(exe) = helper() else { return INTERVAL_MS };
        let cmd = if cfg.auto_install { "download" } else { "check" };
        let (tx, rx) = mpsc::channel();
        let hwnd = main as usize;
        let started = std::thread::Builder::new()
            .name("update-check".into())
            .stack_size(64 * 1024)
            .spawn(move || {
                let line = Command::new(exe)
                    .arg(cmd)
                    .creation_flags(CREATE_NO_WINDOW)
                    .stdin(Stdio::null())
                    .stderr(Stdio::null())
                    .output()
                    .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                    .unwrap_or_default();
                let _ = tx.send(line);
                unsafe { PostMessageW(hwnd as HWND, WM_UPDATE_RESULT, 0, 0) };
            })
            .is_ok();
        if started {
            self.rx = Some(rx);
        }
        INTERVAL_MS
    }

    /// Reads the helper's answer. Returns the i18n key and version of a speech
    /// bubble to show, once per version and run.
    pub fn on_result(&mut self) -> Option<(&'static str, String)> {
        let line = self.rx.as_ref()?.try_recv().ok()?;
        self.rx = None;
        let (word, version) = line.split_once(' ').unwrap_or((line.as_str(), ""));
        let found = match word {
            "available" => Found::Available(version.to_string()),
            "ready" => Found::Ready(version.to_string()),
            _ => return None,
        };
        let key = match found {
            Found::Available(_) => "update.available",
            Found::Ready(_) => "update.ready",
        };
        self.found = Some(found);
        if self.announced.as_deref() == Some(version) {
            return None;
        }
        self.announced = Some(version.to_string());
        Some((key, version.to_string()))
    }

    /// Menu "Install update": the helper downloads, verifies, asks us to quit and
    /// starts Setup, which starts the new version (`/RELAUNCH=1`).
    pub fn install_now(&self) {
        let cmd = match self.found {
            Some(Found::Ready(_)) => "apply",
            _ => "install",
        };
        spawn_detached(&[cmd, "--relaunch"]);
    }

    /// On a normal quit: install a downloaded update now (rift does the same).
    pub fn on_exit(&self, cfg: &UpdateCfg) {
        if !self.quit_for_update && cfg.check && cfg.auto_install && matches!(self.found, Some(Found::Ready(_))) {
            spawn_detached(&["apply"]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::version_triple;

    #[test]
    fn triples() {
        assert_eq!(version_triple("1.2.3"), Some((1, 2, 3)));
        assert!(version_triple("0.10.0") > version_triple("0.9.9"));
        assert_eq!(version_triple("1.2"), None);
        assert_eq!(version_triple("1.2.3.4"), None);
        assert_eq!(version_triple("1.2.x"), None);
    }
}
