//! DE/EN texts from TOML files. Nested tables become
//! dotted keys ("menu.quit"). Fallback: selected language -> EN -> key.

use crate::Error;
use crate::mods::mod_dirs;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const BUILTIN_EN: &str = include_str!("../builtin/lang/en.toml");
const BUILTIN_DE: &str = include_str!("../builtin/lang/de.toml");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    De,
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::De => "de",
            Lang::En => "en",
        }
    }

    /// Unknown = EN
    pub fn from_code(s: &str) -> Lang {
        if s.eq_ignore_ascii_case("de") { Lang::De } else { Lang::En }
    }
}

#[derive(Clone, Debug, Default)]
pub struct I18n {
    main: HashMap<String, String>,
    en: HashMap<String, String>,
    notes: Vec<String>,
    errors: Vec<String>,
}

impl I18n {
    /// Built-in texts + `<mods_dir>/<mod>/lang/<code>.toml`. Errors in mod files
    /// are reported as warnings and skipped.
    pub fn load(lang: Lang, mods_dir: Option<&Path>) -> (I18n, Vec<String>) {
        let mut warn = Vec::new();
        let mut en = HashMap::new();
        flatten_into(&mut en, BUILTIN_EN).expect("builtin en.toml is broken");
        let mut main = HashMap::new();
        if lang == Lang::De {
            flatten_into(&mut main, BUILTIN_DE).expect("builtin de.toml is broken");
        }
        for dir in mod_dirs(mods_dir) {
            load_file(&mut en, &dir.join("lang").join("en.toml"), &mut warn);
            if lang == Lang::De {
                load_file(&mut main, &dir.join("lang").join("de.toml"), &mut warn);
            }
        }
        let mut i = I18n { main, en, notes: Vec::new(), errors: Vec::new() };
        i.collect_notes();
        (i, warn)
    }

    /// For tests: directly from strings.
    pub fn from_strs(main: &str, en: &str) -> Result<I18n, Error> {
        let mut i = I18n::default();
        flatten_into(&mut i.main, main)?;
        flatten_into(&mut i.en, en)?;
        i.collect_notes();
        Ok(i)
    }

    pub fn get<'a>(&'a self, key: &'a str) -> &'a str {
        self.main.get(key).or_else(|| self.en.get(key)).map_or(key, String::as_str)
    }

    /// Replace the `{name}` placeholder.
    pub fn fmt(&self, key: &str, args: &[(&str, &str)]) -> String {
        let mut s = self.get(key).to_string();
        for (k, v) in args {
            s = s.replace(&format!("{{{k}}}"), v);
        }
        s
    }

    /// Sticky-note text picked by a random number (from Action::SpawnNote).
    pub fn note(&self, seed: u32) -> &str {
        if self.notes.is_empty() {
            return "";
        }
        self.get(&self.notes[seed as usize % self.notes.len()])
    }

    /// Text of a fake error message (Claude's prank) picked by a random number.
    pub fn error_text(&self, seed: u32) -> &str {
        if self.errors.is_empty() {
            return "";
        }
        self.get(&self.errors[seed as usize % self.errors.len()])
    }

    /// Texts of the selected language, otherwise EN.
    fn collect_notes(&mut self) {
        let pick = |m: &HashMap<String, String>, prefix: &str| {
            let mut k: Vec<String> = m.keys().filter(|k| k.starts_with(prefix)).cloned().collect();
            k.sort();
            k
        };
        self.notes = pick(&self.main, "notes.");
        if self.notes.is_empty() {
            self.notes = pick(&self.en, "notes.");
        }
        self.errors = pick(&self.main, "errors.");
        if self.errors.is_empty() {
            self.errors = pick(&self.en, "errors.");
        }
    }
}

fn load_file(map: &mut HashMap<String, String>, p: &Path, warn: &mut Vec<String>) {
    match fs::read_to_string(p) {
        Ok(s) => {
            if let Err(e) = flatten_into(map, &s) {
                warn.push(format!("{}: {e}", p.display()));
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => warn.push(format!("{}: {e}", p.display())),
    }
}

fn flatten_into(map: &mut HashMap<String, String>, src: &str) -> Result<(), Error> {
    let t: toml::Table = toml::from_str(src).map_err(|e| Error::Parse(e.to_string()))?;
    fn walk(map: &mut HashMap<String, String>, prefix: &str, t: &toml::Table) {
        for (k, v) in t {
            let key = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
            match v {
                toml::Value::String(s) => {
                    map.insert(key, s.clone());
                }
                toml::Value::Table(sub) => walk(map, &key, sub),
                toml::Value::Array(arr) => {
                    for (i, item) in arr.iter().enumerate() {
                        if let toml::Value::String(s) = item {
                            map.insert(format!("{key}.{i:03}"), s.clone());
                        }
                    }
                }
                other => {
                    map.insert(key, other.to_string());
                }
            }
        }
    }
    walk(map, "", &t);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mods::Catalog;

    #[test]
    fn lookup_and_fallback() {
        let i = I18n::from_strs("[menu]\nquit = \"Beenden\"\n", "[menu]\nquit = \"Quit\"\nsettings = \"Settings\"\n").unwrap();
        assert_eq!(i.get("menu.quit"), "Beenden");
        assert_eq!(i.get("menu.settings"), "Settings");
        assert_eq!(i.get("menu.missing"), "menu.missing");
    }

    #[test]
    fn fmt_and_notes() {
        let i = I18n::from_strs("hello = \"Hallo {name}\"\nnotes = [\"a\", \"b\"]\n", "").unwrap();
        assert_eq!(i.fmt("hello", &[("name", "Kurt")]), "Hallo Kurt");
        assert_eq!(i.note(0), "a");
        assert_eq!(i.note(3), "b");
    }

    #[test]
    fn builtin_covers_catalog_in_both_langs() {
        let c = Catalog::builtin();
        for lang in [Lang::De, Lang::En] {
            let (i, w) = I18n::load(lang, None);
            assert!(w.is_empty());
            let mut keys: Vec<String> = c.animals.iter().map(|a| a.name_key.clone()).collect();
            keys.extend(c.items.iter().map(|x| x.name_key.clone()));
            keys.extend(c.achievements.iter().map(|x| x.name_key.clone()));
            keys.extend(c.achievements.iter().map(|x| format!("{}_desc", x.name_key)));
            keys.extend(crate::mods::Rarity::ALL.iter().map(|r| r.key().to_string()));
            for k in keys {
                assert_ne!(i.get(&k), k, "{lang:?}: {k} missing");
                if lang == Lang::De {
                    assert!(i.main.contains_key(&k), "DE: {k} missing (EN fallback only)");
                }
            }
            assert!(!i.note(0).is_empty());
            assert!(!i.error_text(0).is_empty());
        }
    }

    #[test]
    fn de_and_en_have_same_keys() {
        let mut de = HashMap::new();
        let mut en = HashMap::new();
        flatten_into(&mut de, BUILTIN_DE).unwrap();
        flatten_into(&mut en, BUILTIN_EN).unwrap();
        let mut missing: Vec<_> = en.keys().filter(|k| !de.contains_key(*k)).collect();
        missing.extend(de.keys().filter(|k| !en.contains_key(*k)));
        // Sticky notes and fake errors may differ in count per language
        missing.retain(|k| !k.starts_with("notes.") && !k.starts_with("errors."));
        assert!(missing.is_empty(), "{missing:?}");
    }
}
