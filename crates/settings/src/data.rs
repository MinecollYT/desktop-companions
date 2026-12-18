//! Data: paths, loading and saving Config/SaveState (via companion-core), local time.
//!
//! Before every change the file is re-read from disk so that changes made by the pet
//! process (gifts, alarms, tray) are not overwritten. Saving is atomic and done by core
//! (tmp + rename); the pet process reloads through a file watch.

use companion_core::{Catalog, Config, I18n, Lang, SaveState};
use std::path::PathBuf;

pub struct Paths {
    pub root: PathBuf,
    pub config: PathBuf,
    pub save: PathBuf,
    pub mods: PathBuf,
}

impl Paths {
    /// Same paths as the pet process (companion_core::paths, Env DESKTOP_COMPANIONS_DIR).
    pub fn new() -> Paths {
        use companion_core::paths;
        Paths { root: paths::app_dir(), config: paths::config_file(), save: paths::save_file(), mods: paths::mods_dir() }
    }
}

pub struct Store {
    pub paths: Paths,
    pub cfg: Config,
    pub save: SaveState,
    pub catalog: Catalog,
    pub i18n: I18n,
    /// Last error while saving/loading, shown in the window.
    pub error: Option<String>,
}

impl Store {
    pub fn load() -> Store {
        let paths = Paths::new();
        let mut error = None;
        let cfg = Config::load(&paths.config).unwrap_or_else(|e| {
            error = Some(e.to_string());
            Config::default()
        });
        let save = SaveState::load(&paths.save).unwrap_or_else(|e| {
            error = Some(e.to_string());
            SaveState::default()
        });
        let (catalog, _) = Catalog::load(Some(&paths.mods));
        let (i18n, _) = I18n::load(Lang::from_code(&cfg.language), Some(&paths.mods));
        Store { paths, cfg, save, catalog, i18n, error }
    }

    pub fn t(&self, key: &str) -> String {
        self.i18n.get(key).to_string()
    }

    pub fn reload_lang(&mut self) {
        self.i18n = I18n::load(Lang::from_code(&self.cfg.language), Some(&self.paths.mods)).0;
    }

    /// Re-read the config, modify it, save it.
    pub fn edit_cfg(&mut self, f: impl FnOnce(&mut Config)) {
        self.edit_cfg_with(|c, _| f(c));
    }

    /// Like `edit_cfg`, with the catalog (e.g. to roll the color variant of a new pet).
    pub fn edit_cfg_with(&mut self, f: impl FnOnce(&mut Config, &Catalog)) {
        let mut c = Config::load(&self.paths.config).unwrap_or_else(|_| self.cfg.clone());
        f(&mut c, &self.catalog);
        c.sanitize();
        self.error = c.save(&self.paths.config).err().map(|e| e.to_string());
        self.cfg = c;
    }

    /// Re-read the SaveState, modify it, save it (only if `f` returns true).
    pub fn edit_save(&mut self, f: impl FnOnce(&mut SaveState, &Catalog) -> bool) {
        let mut s = SaveState::load(&self.paths.save).unwrap_or_else(|_| self.save.clone());
        if f(&mut s, &self.catalog) {
            self.error = s.save(&self.paths.save).err().map(|e| e.to_string());
        }
        self.save = s;
    }
}

// ---------- Local time (Win32, respects daylight saving time) ----------

use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows_sys::Win32::System::Time::{
    FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime, TzSpecificLocalTimeToSystemTime,
};

const EPOCH_DIFF: i64 = 116_444_736_000_000_000;

pub fn now_unix() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn zero_st() -> SYSTEMTIME {
    SYSTEMTIME {
        wYear: 0,
        wMonth: 0,
        wDayOfWeek: 0,
        wDay: 0,
        wHour: 0,
        wMinute: 0,
        wSecond: 0,
        wMilliseconds: 0,
    }
}

fn unix_to_local(t: i64) -> Option<SYSTEMTIME> {
    let v = (t * 10_000_000 + EPOCH_DIFF) as u64;
    let ft = FILETIME { dwLowDateTime: v as u32, dwHighDateTime: (v >> 32) as u32 };
    let mut utc = zero_st();
    let mut local = zero_st();
    // SAFETY: pointers to valid local structs; a null time zone means the current one.
    unsafe {
        if FileTimeToSystemTime(&ft, &mut utc) == 0
            || SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut local) == 0
        {
            return None;
        }
    }
    Some(local)
}

fn local_to_unix(local: &SYSTEMTIME) -> Option<i64> {
    let mut utc = zero_st();
    let mut ft = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    // SAFETY: same as above.
    unsafe {
        if TzSpecificLocalTimeToSystemTime(std::ptr::null(), local, &mut utc) == 0
            || SystemTimeToFileTime(&utc, &mut ft) == 0
        {
            return None;
        }
    }
    let v = ((ft.dwHighDateTime as u64) << 32 | ft.dwLowDateTime as u64) as i64;
    Some((v - EPOCH_DIFF) / 10_000_000)
}

/// Unix time as local time of day "HH:MM".
pub fn hm_string(t: i64) -> String {
    match unix_to_local(t) {
        Some(s) => format!("{:02}:{:02}", s.wHour, s.wMinute),
        None => "--:--".into(),
    }
}

/// Next point in time (from now) with local time of day h:m.
pub fn next_at(h: u16, m: u16) -> i64 {
    let now = now_unix();
    let Some(mut st) = unix_to_local(now) else { return now };
    st.wHour = h;
    st.wMinute = m;
    st.wSecond = 0;
    st.wMilliseconds = 0;
    let t = local_to_unix(&st).unwrap_or(now);
    if t <= now { t + 86_400 } else { t }
}

/// "7:5", "07:05", "0705" etc. to (h, m).
pub fn parse_hm(s: &str) -> Option<(u16, u16)> {
    let s = s.trim();
    let (h, m) = match s.split_once(':') {
        Some((h, m)) => (h, m),
        None if s.len() == 4 => s.split_at(2),
        None => (s, "0"),
    };
    let h: u16 = h.trim().parse().ok()?;
    let m: u16 = m.trim().parse().ok()?;
    (h < 24 && m < 60).then_some((h, m))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse() {
        assert_eq!(parse_hm("7:05"), Some((7, 5)));
        assert_eq!(parse_hm("1730"), Some((17, 30)));
        assert_eq!(parse_hm("9"), Some((9, 0)));
        assert_eq!(parse_hm("24:00"), None);
        assert_eq!(parse_hm("ab"), None);
    }

    #[test]
    fn next_at_roundtrip() {
        let t = next_at(6, 45);
        assert!(t > now_unix() && t <= now_unix() + 86_400 + 3600);
        assert_eq!(hm_string(t), "06:45");
    }
}
