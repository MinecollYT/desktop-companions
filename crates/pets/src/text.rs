//! Texts: i18n from core, with built-in fallback texts for keys that are (still) missing.

use companion_core::{I18n, Lang};

const FALLBACK: &[(&str, &str, &str)] = &[
    ("menu.pause", "Pausieren", "Pause"),
    ("menu.resume", "Fortsetzen", "Resume"),
    ("menu.no_food", "Kein Futter (Shop)", "No food (shop)"),
    ("menu.none", "Keine", "None"),
    ("menu.this_pet", "Diesen Begleiter entfernen", "Remove this companion"),
];

pub fn tr<'a>(i18n: &'a I18n, lang: Lang, key: &'a str) -> &'a str {
    let s = i18n.get(key);
    if s != key {
        return s;
    }
    FALLBACK
        .iter()
        .find(|(k, ..)| *k == key)
        .map_or(s, |(_, de, en)| if lang == Lang::De { de } else { en })
}

/// mm:ss
pub fn mmss(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_and_builtin() {
        let (de, _) = I18n::load(Lang::De, None);
        assert_eq!(tr(&de, Lang::De, "menu.quit"), "Beenden");
        assert_eq!(tr(&de, Lang::De, "menu.pause"), "Pausieren");
        assert_eq!(tr(&de, Lang::En, "x.unknown"), "x.unknown");
        assert_eq!(mmss(1500.0), "25:00");
    }
}
