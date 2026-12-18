//! Color variants: a palette swap per pet (source color -> target color), plus an optional small
//! hue/saturation/value deviation ("tint") per pet.
//!
//! A variant only lists body colors. Eyes, cheeks, mouth, effects and props are never in the table,
//! so they keep their colors. The same table also recolors the footprint sprites and particle colors.
//! The app builds a [`Recolor`] once when a pet is created or its config changes; nothing of this runs
//! per frame.

use crate::mods::{AnimalDef, Catalog, parse_color};
use crate::rng::Rng;

/// Range of the random tint per pet: hue in degrees, saturation and value as a fraction.
pub const TINT_RANGE: [f32; 3] = [6.0, 0.06, 0.06];
/// Upper limit for hand-edited tints in the config.
pub const TINT_MAX: [f32; 3] = [30.0, 0.3, 0.3];

/// Compiled color table: sorted (source, target) as 0xRRGGBB.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recolor {
    pairs: Vec<(u32, u32)>,
}

fn rgb_of(s: &str) -> Option<u32> {
    parse_color(s).map(|[r, g, b, _]| (r as u32) << 16 | (g as u32) << 8 | b as u32)
}

impl Recolor {
    /// Table for a pet. `variant` empty or unknown = the animal's first variant. `tint` = the pet's
    /// stored deviation (None or all zero = exact variant colors). Animals without variants (old mods)
    /// get an empty table, i.e. their original colors.
    pub fn new(def: &AnimalDef, variant: &str, tint: Option<[f32; 3]>) -> Recolor {
        let Some(v) = def.variant(variant) else { return Recolor::default() };
        let tint = tint.filter(|t| t.iter().any(|x| *x != 0.0));
        let mut pairs: Vec<(u32, u32)> = v
            .colors
            .iter()
            .filter_map(|(s, t)| {
                let (s, t) = (rgb_of(s)?, rgb_of(t)?);
                Some((s, tint.map_or(t, |k| jitter(t, k))))
            })
            .filter(|&(s, t)| s != t)
            .collect();
        pairs.sort_unstable_by_key(|p| p.0);
        pairs.dedup_by_key(|p| p.0);
        Recolor { pairs }
    }

    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    /// Target color for 0xRRGGBB, `None` = unchanged.
    #[inline]
    pub fn get(&self, rgb: u32) -> Option<u32> {
        self.pairs.binary_search_by_key(&rgb, |p| p.0).ok().map(|i| self.pairs[i].1)
    }

    /// Map an RGB triple (unchanged if not in the table).
    #[inline]
    pub fn map(&self, r: u8, g: u8, b: u8) -> (u8, u8, u8) {
        match self.get((r as u32) << 16 | (g as u32) << 8 | b as u32) {
            Some(c) => ((c >> 16) as u8, (c >> 8) as u8, c as u8),
            None => (r, g, b),
        }
    }

    /// Stable key for caches (pets with the same table share their sprites).
    pub fn key(&self) -> u64 {
        // FNV-1a over the pairs
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for &(s, t) in &self.pairs {
            for b in s.to_le_bytes().into_iter().chain(t.to_le_bytes()) {
                h ^= b as u64;
                h = h.wrapping_mul(0x0100_0000_01b3);
            }
        }
        h
    }
}

/// Shift 0xRRGGBB in HSV: hue by `t[0]` degrees, saturation and value by the factors 1 + t[1] / 1 + t[2].
pub fn jitter(rgb: u32, t: [f32; 3]) -> u32 {
    let f = |s: u32| ((rgb >> s) & 0xFF) as f32 / 255.0;
    let (r, g, b) = (f(16), f(8), f(0));
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let mut h = if d == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    } * 60.0;
    let s = if max == 0.0 { 0.0 } else { d / max };
    h = (h + t[0]).rem_euclid(360.0);
    let s = (s * (1.0 + t[1])).clamp(0.0, 1.0);
    let v = (max * (1.0 + t[2])).clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    let q = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u32;
    q(r) << 16 | q(g) << 8 | q(b)
}

/// Random variant ID of an animal (empty if it has none).
pub fn random_variant(catalog: &Catalog, animal: &str, rng: &mut Rng) -> String {
    catalog
        .animal(animal)
        .filter(|a| !a.variants.is_empty())
        .map(|a| a.variants[rng.below(a.variants.len())].id.clone())
        .unwrap_or_default()
}

/// Random tint within [`TINT_RANGE`].
pub fn random_tint(rng: &mut Rng) -> [f32; 3] {
    // rounded so the config file stays readable
    TINT_RANGE.map(|r| (rng.range_f32(-r, r) * 1000.0).round() / 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jitter_zero_is_identity_and_small_tint_stays_close() {
        for c in [0x000000, 0xffffff, 0xf09448, 0x2c7d6c, 0x8566c4, 0x123456] {
            assert_eq!(jitter(c, [0.0, 0.0, 0.0]), c, "{c:06x}");
            let j = jitter(c, [6.0, 0.06, 0.06]);
            for s in [16, 8, 0] {
                let d = ((j >> s) & 0xFF) as i32 - ((c >> s) & 0xFF) as i32;
                assert!(d.abs() <= 40, "{c:06x} -> {j:06x}");
            }
        }
        // hue +120 degrees: red -> green
        assert_eq!(jitter(0xff0000, [120.0, 0.0, 0.0]), 0x00ff00);
    }

    #[test]
    fn builtin_variants_resolve() {
        let c = Catalog::builtin();
        for a in &c.animals {
            if a.id == "garfield" {
                // an individual: a single look with an empty table, so the tint changes nothing
                assert_eq!(a.variants.len(), 1);
                assert!(a.variants[0].colors.is_empty());
                assert!(Recolor::new(a, "", Some(TINT_RANGE)).is_empty());
                continue;
            }
            assert!(a.variants.len() >= 6, "{} has {} variants", a.id, a.variants.len());
            let first = Recolor::new(a, "", None);
            assert_eq!(first, Recolor::new(a, &a.variants[0].id, None));
            assert_eq!(first, Recolor::new(a, "does-not-exist", None));
            for v in &a.variants {
                assert!(v.colors.len() <= crate::mods::MAX_VARIANT_COLORS);
                let r = Recolor::new(a, &v.id, None);
                let t = Recolor::new(a, &v.id, Some([5.0, 0.05, -0.05]));
                assert!(!t.is_empty(), "{}/{}: tint changes nothing", a.id, v.id);
                assert_ne!(r.key(), t.key());
            }
            assert!(c.animals.iter().all(|a| a.variants.iter().all(|v| !v.name_key.is_empty())));
        }
        let cat = c.animal("cat").unwrap();
        assert_eq!(cat.variants.len(), 7);
        assert!(cat.variant("tortie").is_some());
        // eyes and cheeks are never recolored
        let eye = 0x2a2236;
        let cheek = 0xf7b9c6;
        for a in &c.animals {
            for v in &a.variants {
                let r = Recolor::new(a, &v.id, Some(TINT_RANGE));
                assert_eq!(r.get(eye), None, "{}/{}", a.id, v.id);
                assert_eq!(r.get(cheek), None, "{}/{}", a.id, v.id);
            }
        }
    }

    #[test]
    fn footprint_and_particle_colors_follow_the_variant() {
        let c = Catalog::builtin();
        // (animal, variant, footprint/particle color of the original)
        for (a, v, col) in [("alien", "violet", 0x8ddcb8), ("alien", "violet", 0xfff09a), ("claude", "rust", 0xc96a4a), ("slime", "green", 0x8566c4)] {
            let def = c.animal(a).unwrap();
            let r = Recolor::new(def, v, None);
            assert!(r.get(col).is_some_and(|t| t != col), "{a}/{v}: {col:06x}");
        }
        // water drops of the duck stay water
        let duck = c.animal("duck").unwrap();
        assert_eq!(Recolor::new(duck, "cayuga", None).get(0x9fd3ef), None);
    }

    #[test]
    fn every_variant_has_a_name_in_de_and_en() {
        let c = Catalog::builtin();
        for lang in [crate::Lang::De, crate::Lang::En] {
            let (i18n, _) = crate::I18n::load(lang, None);
            for a in &c.animals {
                for v in &a.variants {
                    assert_ne!(i18n.get(&v.name_key), v.name_key, "{lang:?}: {}", v.name_key);
                }
            }
        }
    }

    #[test]
    fn animal_without_variants_keeps_colors() {
        let a = AnimalDef { id: "modpet".into(), ..Default::default() };
        assert!(Recolor::new(&a, "", Some(TINT_RANGE)).is_empty());
        let c = Catalog::builtin();
        let mut rng = Rng::new(1);
        assert_eq!(random_variant(&c, "modpet", &mut rng), "");
    }

    #[test]
    fn random_values_in_range() {
        let c = Catalog::builtin();
        let mut rng = Rng::new(7);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..200 {
            let v = random_variant(&c, "cat", &mut rng);
            assert!(c.animal("cat").unwrap().variant(&v).is_some_and(|x| x.id == v));
            seen.insert(v);
            let t = random_tint(&mut rng);
            for (x, r) in t.iter().zip(TINT_RANGE) {
                assert!(x.abs() <= r);
            }
        }
        assert_eq!(seen.len(), 7, "all cat variants get rolled");
    }
}
