//! Sammeln: Geschenk-Timer, Seltenheits-Ziehung, Inventar, Muenzen, Shop,
//! Achievements. Alles lokal, Speicherstand als TOML.

use crate::config::GiftCfg;
use crate::mods::{Catalog, ItemDef, ItemKind, Rarity};
use crate::rng::Rng;
use crate::{Error, load_toml, save_toml};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Zaehler fuer Achievements.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum StatKind {
    Petted,
    Fed,
    Thrown,
    Bitten,
    CursorStolen,
    Prank,
    GiftOpened,
    LegendaryFound,
    ExoticFound,
    ItemBought,
    FocusDone,
    PetsMet,
    Sulked,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct PlacedDecor {
    pub item: String,
    pub x: f32,
    pub y: f32,
}

impl Default for PlacedDecor {
    fn default() -> Self {
        PlacedDecor { item: String::new(), x: 0.0, y: 0.0 }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct SaveState {
    pub coins: u64,
    /// Item-ID -> Anzahl. Einzigartige Items (Accessoire, Spielzeug, Deko) haben 1.
    pub owned: BTreeMap<String, u32>,
    pub stats: BTreeMap<StatKind, u64>,
    pub achievements: BTreeSet<String>,
    /// Unix-Sekunden. 0 = Timer noch nicht gestartet.
    pub next_gift_at: i64,
    pub decor: Vec<PlacedDecor>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GiftResult {
    pub item: String,
    pub rarity: Rarity,
    pub duplicate: bool,
    /// Muenzen fuer Doppelte (sonst 0).
    pub coins: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuyError {
    Unknown,
    NotForSale,
    AlreadyOwned,
    NotEnoughCoins,
}

fn is_unique(kind: ItemKind) -> bool {
    kind != ItemKind::Food
}

/// Seltenheit ziehen, dann gleichverteilt ein Item dieser Seltenheit.
/// Seltenheiten ohne Items im Pool fallen raus.
pub fn draw_gift<'a>(catalog: &'a Catalog, weights: &[u32; 6], rng: &mut Rng) -> Option<&'a ItemDef> {
    let pool = |r: Rarity| catalog.items.iter().filter(move |i| i.in_gifts() && i.rarity == r);
    let w: Vec<u32> =
        Rarity::ALL.iter().zip(weights).map(|(&r, &w)| if pool(r).next().is_some() { w } else { 0 }).collect();
    let r = Rarity::ALL[rng.weighted(&w)?];
    let n = pool(r).count();
    pool(r).nth(rng.below(n))
}

impl SaveState {
    pub fn load(path: &Path) -> Result<SaveState, Error> {
        load_toml(path)
    }

    pub fn save(&self, path: &Path) -> Result<(), Error> {
        save_toml(path, self)
    }

    pub fn owns(&self, id: &str) -> bool {
        self.owned.get(id).is_some_and(|&n| n > 0)
    }

    pub fn stat(&self, k: StatKind) -> u64 {
        self.stats.get(&k).copied().unwrap_or(0)
    }

    pub fn record(&mut self, k: StatKind, n: u64) {
        *self.stats.entry(k).or_insert(0) += n;
    }

    /// Startet den Timer beim ersten Aufruf.
    pub fn gift_ready(&mut self, now_unix: i64, cfg: &GiftCfg) -> bool {
        if self.next_gift_at == 0 {
            self.next_gift_at = now_unix + interval(cfg);
        }
        now_unix >= self.next_gift_at
    }

    pub fn secs_until_gift(&self, now_unix: i64) -> i64 {
        (self.next_gift_at - now_unix).max(0)
    }

    /// Oeffnet ein Geschenk, wenn faellig. Setzt den Timer neu.
    pub fn open_gift(&mut self, catalog: &Catalog, cfg: &GiftCfg, rng: &mut Rng, now_unix: i64) -> Option<GiftResult> {
        if !self.gift_ready(now_unix, cfg) {
            return None;
        }
        let item = draw_gift(catalog, &cfg.weights.as_array(), rng)?;
        self.next_gift_at = now_unix + interval(cfg);
        let res = self.grant(item, cfg);
        self.record(StatKind::GiftOpened, 1);
        match item.rarity {
            Rarity::Legendary => self.record(StatKind::LegendaryFound, 1),
            Rarity::Exotic => self.record(StatKind::ExoticFound, 1),
            _ => {}
        }
        Some(res)
    }

    /// Item gutschreiben; Doppelte einzigartiger Items werden zu Muenzen.
    pub fn grant(&mut self, item: &ItemDef, cfg: &GiftCfg) -> GiftResult {
        let duplicate = is_unique(item.kind) && self.owns(&item.id);
        let coins = if duplicate {
            let c = cfg.duplicate_coins.get(item.rarity);
            self.coins += c as u64;
            c
        } else {
            *self.owned.entry(item.id.clone()).or_insert(0) += 1;
            0
        };
        GiftResult { item: item.id.clone(), rarity: item.rarity, duplicate, coins }
    }

    pub fn buy(&mut self, catalog: &Catalog, id: &str) -> Result<(), BuyError> {
        let item = catalog.item(id).ok_or(BuyError::Unknown)?;
        if !item.buyable() {
            return Err(BuyError::NotForSale);
        }
        if is_unique(item.kind) && self.owns(id) {
            return Err(BuyError::AlreadyOwned);
        }
        let price = item.price.unwrap_or(0) as u64;
        if self.coins < price {
            return Err(BuyError::NotEnoughCoins);
        }
        self.coins -= price;
        *self.owned.entry(id.to_string()).or_insert(0) += 1;
        self.record(StatKind::ItemBought, 1);
        Ok(())
    }

    /// Futter verbrauchen. false, wenn keins da ist.
    pub fn consume(&mut self, id: &str) -> bool {
        match self.owned.get_mut(id) {
            Some(n) if *n > 0 => {
                *n -= 1;
                if *n == 0 {
                    self.owned.remove(id);
                }
                true
            }
            _ => false,
        }
    }

    /// Neu freigeschaltete Achievement-IDs.
    pub fn check_achievements(&mut self, catalog: &Catalog) -> Vec<String> {
        let mut new = Vec::new();
        for a in &catalog.achievements {
            if !self.achievements.contains(&a.id) && self.stat(a.stat) >= a.threshold {
                self.achievements.insert(a.id.clone());
                new.push(a.id.clone());
            }
        }
        new
    }
}

fn interval(cfg: &GiftCfg) -> i64 {
    (cfg.interval_minutes.max(1.0) * 60.0) as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::RarityTable;

    #[test]
    fn draw_distribution_follows_weights() {
        let c = Catalog::builtin();
        let w = [600, 250, 100, 35, 12, 3];
        let mut rng = Rng::new(123);
        let mut counts = [0u32; 6];
        let n = 100_000;
        for _ in 0..n {
            let it = draw_gift(&c, &w, &mut rng).unwrap();
            assert!(it.in_gifts());
            counts[Rarity::ALL.iter().position(|&r| r == it.rarity).unwrap()] += 1;
        }
        let total: u32 = w.iter().sum();
        for i in 0..6 {
            let expected = n as f64 * w[i] as f64 / total as f64;
            let got = counts[i] as f64;
            assert!((got - expected).abs() < expected * 0.15 + 30.0, "Rarity {i}: {got} vs {expected}");
        }
    }

    #[test]
    fn draw_skips_empty_rarities_and_zero_weights() {
        let c = Catalog::builtin();
        let mut rng = Rng::new(5);
        for _ in 0..500 {
            let it = draw_gift(&c, &[0, 0, 0, 0, 0, 1], &mut rng).unwrap();
            assert_eq!(it.rarity, Rarity::Exotic);
        }
        let mut empty = Catalog::builtin();
        empty.items.retain(|i| i.rarity != Rarity::Exotic);
        assert!(draw_gift(&empty, &[0, 0, 0, 0, 0, 1], &mut rng).is_none());
    }

    #[test]
    fn deterministic_draw() {
        let c = Catalog::builtin();
        let w = GiftCfg::default().weights.as_array();
        let a: Vec<_> = { let mut r = Rng::new(9); (0..20).map(|_| draw_gift(&c, &w, &mut r).unwrap().id.clone()).collect() };
        let b: Vec<_> = { let mut r = Rng::new(9); (0..20).map(|_| draw_gift(&c, &w, &mut r).unwrap().id.clone()).collect() };
        assert_eq!(a, b);
    }

    #[test]
    fn gift_timer_duplicates_and_achievements() {
        let c = Catalog::builtin();
        let mut cfg = GiftCfg::default();
        cfg.interval_minutes = 10.0;
        cfg.weights = RarityTable { legendary: 1, ..Default::default() };
        let mut s = SaveState::default();
        let mut rng = Rng::new(1);
        assert!(s.open_gift(&c, &cfg, &mut rng, 1000).is_none()); // startet Timer
        assert_eq!(s.secs_until_gift(1000), 600);
        assert!(s.open_gift(&c, &cfg, &mut rng, 1599).is_none());
        let g1 = s.open_gift(&c, &cfg, &mut rng, 1600).unwrap();
        assert_eq!(g1.rarity, Rarity::Legendary);
        assert!(!g1.duplicate);
        // Legendary-Pool: crown + gold_chain, irgendwann Doppelte
        let mut t = 1600;
        let mut dup = None;
        for _ in 0..50 {
            t += 600;
            let g = s.open_gift(&c, &cfg, &mut rng, t).unwrap();
            if g.duplicate {
                dup = Some(g);
                break;
            }
        }
        let dup = dup.expect("keine Doppelten gezogen");
        assert_eq!(dup.coins, cfg.duplicate_coins.legendary);
        assert!(s.coins >= cfg.duplicate_coins.legendary as u64);
        assert_eq!(s.stat(StatKind::LegendaryFound), s.stat(StatKind::GiftOpened));
        let unlocked = s.check_achievements(&c);
        assert!(unlocked.contains(&"legendary".to_string()));
        assert!(s.check_achievements(&c).is_empty());
    }

    #[test]
    fn shop() {
        let c = Catalog::builtin();
        let mut s = SaveState::default();
        assert_eq!(s.buy(&c, "snowglobe"), Err(BuyError::NotEnoughCoins));
        assert_eq!(s.buy(&c, "tophat"), Err(BuyError::NotForSale));
        assert_eq!(s.buy(&c, "nope"), Err(BuyError::Unknown));
        s.coins = 200;
        assert_eq!(s.buy(&c, "snowglobe"), Ok(()));
        assert_eq!(s.coins, 120);
        assert_eq!(s.buy(&c, "snowglobe"), Err(BuyError::AlreadyOwned));
        assert_eq!(s.buy(&c, "bread"), Ok(()));
        assert_eq!(s.buy(&c, "bread"), Ok(()));
        assert_eq!(s.owned["bread"], 2);
        assert!(s.consume("bread"));
        assert!(s.consume("bread"));
        assert!(!s.consume("bread"));
        assert_eq!(s.stat(StatKind::ItemBought), 3);
    }

    #[test]
    fn save_roundtrip() {
        let mut s = SaveState::default();
        s.coins = 42;
        s.owned.insert("crown".into(), 1);
        s.record(StatKind::Petted, 7);
        s.achievements.insert("first_pet".into());
        s.decor.push(PlacedDecor { item: "snowglobe".into(), x: 10.0, y: 20.0 });
        let txt = toml::to_string_pretty(&s).unwrap();
        let back: SaveState = toml::from_str(&txt).unwrap();
        assert_eq!(s, back);
    }
}
