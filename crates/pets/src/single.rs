//! Single instance per user and data folder: a named mutex in the session namespace (`Local\`).
//!
//! The name contains a hash of the app data folder, so a second start with the same folder
//! (double click in the start menu) exits, while test runs with their own
//! `DESKTOP_COMPANIONS_DIR` don't collide with the running app. The mutex is owned by the main
//! thread for the whole run. A second start waits a short time for it: after an update the helper
//! relaunches the app while the old process may still be shutting down. When the owner exits
//! (cleanly or not) the waiting process gets the mutex.

use std::ptr::null;

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};

use crate::layered::wide;

/// How long a second start waits for a quitting instance (relaunch after an update).
pub const WAIT_MS: u32 = 5000;

/// Owned instance lock. Released on drop (and by Windows when the process ends).
pub struct Instance(HANDLE);

impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            ReleaseMutex(self.0);
            CloseHandle(self.0);
        }
    }
}

/// Mutex name for an app data folder (case-insensitive, like Windows paths).
pub fn mutex_name(app_dir: &str) -> String {
    // FNV-1a 64: stable across builds and Rust versions (unlike DefaultHasher).
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in app_dir.to_lowercase().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("Local\\DesktopCompanions.Pets.{h:016x}")
}

/// Become the only instance for `name`. Waits up to `wait_ms` if another process holds it;
/// `None` = another instance keeps running, this process should exit.
pub fn acquire(name: &str, wait_ms: u32) -> Option<Instance> {
    let w = wide(name);
    unsafe {
        let h = CreateMutexW(null(), 1, w.as_ptr());
        if h.is_null() {
            // No mutex possible (should not happen): rather run than not start at all.
            return Some(Instance(h));
        }
        if GetLastError() != ERROR_ALREADY_EXISTS {
            return Some(Instance(h));
        }
        match WaitForSingleObject(h, wait_ms) {
            WAIT_OBJECT_0 | WAIT_ABANDONED => Some(Instance(h)),
            _ => {
                CloseHandle(h);
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::thread;

    #[test]
    fn name_depends_on_folder_not_case() {
        assert_eq!(mutex_name(r"C:\Users\A\AppData\Roaming\DesktopCompanions"), mutex_name(r"c:\users\a\appdata\roaming\desktopcompanions"));
        assert_ne!(mutex_name(r"C:\a"), mutex_name(r"C:\b"));
        assert!(mutex_name("x").starts_with("Local\\"));
    }

    #[test]
    fn second_start_exits_and_relaunch_waits() {
        let name = mutex_name(&format!("test-{}-{:?}", std::process::id(), thread::current().id()));
        // First instance (own thread = own owner, like another process).
        let (held_tx, held_rx) = mpsc::channel();
        let (quit_tx, quit_rx) = mpsc::channel::<()>();
        let n = name.clone();
        let first = thread::spawn(move || {
            let inst = acquire(&n, 0).expect("first start gets the lock");
            held_tx.send(()).unwrap();
            quit_rx.recv().unwrap();
            drop(inst);
        });
        held_rx.recv().unwrap();
        // Second start while the first runs: gives up.
        assert!(acquire(&name, 100).is_none());
        // Relaunch while the first is quitting: waits and gets the lock.
        let n = name.clone();
        let relaunch = thread::spawn(move || acquire(&n, WAIT_MS).is_some());
        thread::sleep(std::time::Duration::from_millis(200));
        quit_tx.send(()).unwrap();
        first.join().unwrap();
        assert!(relaunch.join().unwrap());
    }
}
