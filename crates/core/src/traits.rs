//! Personalities and abilities per species (`[animal.traits]` in the pet definition).
//!
//! Two kinds of values:
//! - Temperament (weights, nap length, cursor theft, speed, bite threshold, clinging, how much the
//!   pet likes each of its own actions). The switch `behavior.personalities` turns these off: every
//!   species then behaves the same (`Persona::neutral`).
//! - Abilities (jump height, climbing, ceiling, hopping, which own actions exist at all). These are
//!   physical and stay on; their own switches (`movement.jump`, `movement.climb`, ...) apply.
//!
//! Old mods without `[animal.traits]` get the defaults: no jumping, climbing and ceiling as before.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Species-specific actions. The key is used in `Traits::actions`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Special {
    /// Cleans itself (cats).
    Groom,
    /// Kneads with the front paws (cats).
    Knead,
    /// Swats decor/toys off a window edge (cats).
    Swat,
    /// Lies in a cardboard box (decor item "box").
    Box,
    /// Rolls onto its back.
    Belly,
    /// Eats a snack on its own.
    Snack,
    /// Walks in single file behind another pet.
    Follow,
    /// Splashes in a short-lived puddle.
    Splash,
    /// Slides on its belly along a long edge.
    Slide,
    /// Snuggles up to another pet.
    Cuddle,
    /// Catches a fly with its tongue.
    Tongue,
    /// Digs itself halfway into the sand.
    Dig,
    /// Carries a shell around.
    Shell,
    /// Beams itself to another place.
    Teleport,
    /// Pulls a sticky note or meme away with a tractor beam.
    Tractor,
    /// Drags in harmless fake error messages (a prank).
    Error,
    /// Thinks (dots above the head).
    Think,
    /// Drips from the ceiling.
    Drip,
    /// Eats a sticky note.
    EatNote,
}

pub const N_SPECIAL: usize = 19;

impl Special {
    pub const ALL: [Special; N_SPECIAL] = [
        Special::Groom,
        Special::Knead,
        Special::Swat,
        Special::Box,
        Special::Belly,
        Special::Snack,
        Special::Follow,
        Special::Splash,
        Special::Slide,
        Special::Cuddle,
        Special::Tongue,
        Special::Dig,
        Special::Shell,
        Special::Teleport,
        Special::Tractor,
        Special::Error,
        Special::Think,
        Special::Drip,
        Special::EatNote,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Special::Groom => "groom",
            Special::Knead => "knead",
            Special::Swat => "swat",
            Special::Box => "box",
            Special::Belly => "belly",
            Special::Snack => "snack",
            Special::Follow => "follow",
            Special::Splash => "splash",
            Special::Slide => "slide",
            Special::Cuddle => "cuddle",
            Special::Tongue => "tongue",
            Special::Dig => "dig",
            Special::Shell => "shell",
            Special::Teleport => "teleport",
            Special::Tractor => "tractor",
            Special::Error => "error",
            Special::Think => "think",
            Special::Drip => "drip",
            Special::EatNote => "eat_note",
        }
    }

    pub fn from_key(k: &str) -> Option<Special> {
        Special::ALL.into_iter().find(|s| s.key() == k)
    }

    pub fn idx(self) -> usize {
        self as usize
    }
}

/// Index of a decision bucket in `Persona::w` and the weight arrays of `Pet::choose_next`.
pub const W_IDLE: usize = 0;
pub const W_WALK: usize = 1;
pub const W_SIT: usize = 2;
pub const W_PLAY: usize = 3;
pub const W_CHASE: usize = 4;
pub const W_PRANK: usize = 5;
pub const W_WATCH: usize = 6;
pub const W_NAP: usize = 7;
pub const W_JUMP: usize = 8;
pub const W_SPECIAL: usize = 9;
pub const N_WEIGHTS: usize = 10;

/// Multipliers on the global self-action weights (`Config::weights`). 1 = unchanged.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct TraitWeights {
    pub idle: f32,
    pub walk: f32,
    pub sit: f32,
    pub play: f32,
    pub chase: f32,
    pub prank: f32,
    pub watch: f32,
    pub nap: f32,
    pub jump: f32,
    pub special: f32,
}

impl Default for TraitWeights {
    fn default() -> Self {
        TraitWeights { idle: 1.0, walk: 1.0, sit: 1.0, play: 1.0, chase: 1.0, prank: 1.0, watch: 1.0, nap: 1.0, jump: 1.0, special: 1.0 }
    }
}

impl TraitWeights {
    fn as_array(&self) -> [f32; N_WEIGHTS] {
        [self.idle, self.walk, self.sit, self.play, self.chase, self.prank, self.watch, self.nap, self.jump, self.special]
    }
}

/// Upper limits for trait numbers from mod files.
pub const MAX_MUL: f32 = 20.0;
pub const MAX_ACTION_WEIGHT: f32 = 100.0;
pub const MAX_JUMP: f32 = 400.0;
pub const MAX_ACTIONS: usize = 64;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Traits {
    // ---- temperament (switch `behavior.personalities`)
    pub weights: TraitWeights,
    /// Multiplier for the reading pastime among the pastimes.
    pub read: f32,
    /// Share of cursor theft among the pranks (0 = never).
    pub steal_cursor: f32,
    /// Length of a random nap in seconds (from, to).
    pub nap_secs: [f32; 2],
    /// Walking speed multiplier.
    pub speed: f32,
    /// Added to `mouse.bite_after_pokes` (negative = bites earlier).
    pub bite_offset: i32,
    /// Multiplier for the time on walls and the ceiling (and how rarely it lets go).
    pub cling: f32,
    /// Own actions with their relative weight (keys see `Special::key`). A missing key = the species
    /// can't do it at all (ability); with personalities off all present ones weigh the same.
    pub actions: BTreeMap<String, f32>,
    // ---- abilities
    /// Jump height in sprite pixels (0 = can't jump onto edges).
    pub jump: f32,
    /// Multiplier on the climb chance (0 = never climbs).
    pub climb: f32,
    /// Climbs up the side edges of windows from the floor.
    pub climb_windows: bool,
    /// May walk upside down on the ceiling.
    pub ceiling: bool,
    /// Moves by hopping instead of walking (frog).
    pub hop: bool,
}

impl Default for Traits {
    fn default() -> Self {
        Traits {
            weights: TraitWeights::default(),
            read: 1.0,
            steal_cursor: 1.0,
            nap_secs: [20.0, 60.0],
            speed: 1.0,
            bite_offset: 0,
            cling: 1.0,
            actions: BTreeMap::new(),
            jump: 0.0,
            climb: 1.0,
            climb_windows: false,
            ceiling: true,
            hop: false,
        }
    }
}

impl Traits {
    /// Clamp numbers from mod files (no NaN, no negative weights, no endless naps).
    pub fn sanitize(&mut self) {
        let fin = |v: f32, d: f32, lo: f32, hi: f32| if v.is_finite() { v.clamp(lo, hi) } else { d };
        let w = &mut self.weights;
        for v in [&mut w.idle, &mut w.walk, &mut w.sit, &mut w.play, &mut w.chase, &mut w.prank, &mut w.watch, &mut w.nap, &mut w.jump, &mut w.special] {
            *v = fin(*v, 1.0, 0.0, MAX_MUL);
        }
        self.read = fin(self.read, 1.0, 0.0, MAX_MUL);
        self.steal_cursor = fin(self.steal_cursor, 1.0, 0.0, MAX_MUL);
        let a = fin(self.nap_secs[0], 20.0, 1.0, 3600.0);
        let b = fin(self.nap_secs[1], 60.0, 1.0, 3600.0);
        self.nap_secs = [a.min(b), a.max(b)];
        self.speed = fin(self.speed, 1.0, 0.1, 5.0);
        self.bite_offset = self.bite_offset.clamp(-20, 20);
        self.cling = fin(self.cling, 1.0, 0.1, MAX_MUL);
        while self.actions.len() > MAX_ACTIONS {
            self.actions.pop_last();
        }
        for v in self.actions.values_mut() {
            *v = fin(*v, 0.0, 0.0, MAX_ACTION_WEIGHT);
        }
        self.jump = fin(self.jump, 0.0, 0.0, MAX_JUMP);
        self.climb = fin(self.climb, 1.0, 0.0, 10.0);
    }
}

/// Resolved traits of a pet (Copy, no allocation per frame).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Persona {
    /// Multipliers per decision bucket (`W_*`).
    pub w: [f32; N_WEIGHTS],
    pub read: f32,
    pub steal: f32,
    pub nap_secs: [f32; 2],
    pub speed: f32,
    pub bite_offset: i32,
    pub cling: f32,
    /// Weight per `Special` (0 = not available).
    pub actions: [f32; N_SPECIAL],
    pub jump: f32,
    pub climb: f32,
    pub climb_windows: bool,
    pub ceiling: bool,
    pub hop: bool,
}

impl Default for Persona {
    fn default() -> Self {
        Persona::from_traits(&Traits::default())
    }
}

impl Persona {
    pub fn from_traits(t: &Traits) -> Persona {
        let mut actions = [0.0; N_SPECIAL];
        for (k, v) in &t.actions {
            if let Some(s) = Special::from_key(k) {
                actions[s.idx()] = *v;
            }
        }
        Persona {
            w: t.weights.as_array(),
            read: t.read,
            steal: t.steal_cursor,
            nap_secs: t.nap_secs,
            speed: t.speed,
            bite_offset: t.bite_offset,
            cling: t.cling,
            actions,
            jump: t.jump,
            climb: t.climb,
            climb_windows: t.climb_windows,
            ceiling: t.ceiling,
            hop: t.hop,
        }
    }

    /// Same abilities and the same set of own actions, but neutral temperament (switch
    /// `behavior.personalities` off): all species then decide alike.
    pub fn neutral(&self) -> Persona {
        let d = Traits::default();
        let mut actions = self.actions;
        for a in &mut actions {
            *a = if *a > 0.0 { 1.0 } else { 0.0 };
        }
        Persona {
            w: [1.0; N_WEIGHTS],
            read: 1.0,
            steal: 1.0,
            nap_secs: d.nap_secs,
            speed: 1.0,
            bite_offset: 0,
            cling: 1.0,
            actions,
            ..*self
        }
    }

    pub fn can(&self, s: Special) -> bool {
        self.actions[s.idx()] > 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_roundtrip() {
        for s in Special::ALL {
            assert_eq!(Special::from_key(s.key()), Some(s));
            assert_eq!(Special::ALL[s.idx()], s);
        }
        assert_eq!(Special::from_key("nope"), None);
    }

    #[test]
    fn sanitize_clamps_mod_values() {
        let mut t: Traits = toml::from_str(
            r#"
weights = { nap = 1e30, chase = -3.0, walk = nan }
read = inf
steal_cursor = -1.0
nap_secs = [9999.0, -5.0]
speed = 0.0
bite_offset = -400
cling = 0.0
jump = 1e9
climb = -2.0
actions = { groom = 1e9, swat = -1.0, unknown = 3.0 }
"#,
        )
        .unwrap();
        t.sanitize();
        assert_eq!(t.weights.nap, MAX_MUL);
        assert_eq!(t.weights.chase, 0.0);
        assert_eq!(t.weights.walk, 1.0);
        assert_eq!(t.read, 1.0);
        assert_eq!(t.steal_cursor, 0.0);
        assert_eq!(t.nap_secs, [1.0, 3600.0]);
        assert_eq!(t.speed, 0.1);
        assert_eq!(t.bite_offset, -20);
        assert_eq!(t.cling, 0.1);
        assert_eq!(t.jump, MAX_JUMP);
        assert_eq!(t.climb, 0.0);
        assert_eq!(t.actions["groom"], MAX_ACTION_WEIGHT);
        assert_eq!(t.actions["swat"], 0.0);
        let p = Persona::from_traits(&t);
        assert!(p.can(Special::Groom));
        assert!(!p.can(Special::Swat));
    }

    #[test]
    fn neutral_keeps_abilities_and_action_set() {
        let mut t = Traits::default();
        t.weights.nap = 5.0;
        t.steal_cursor = 0.0;
        t.jump = 90.0;
        t.hop = true;
        t.actions.insert("box".into(), 7.0);
        let p = Persona::from_traits(&t);
        let n = p.neutral();
        assert_eq!(n.w, [1.0; N_WEIGHTS]);
        assert_eq!(n.steal, 1.0);
        assert_eq!(n.jump, 90.0);
        assert!(n.hop);
        assert_eq!(n.actions[Special::Box.idx()], 1.0);
        assert_eq!(n.actions[Special::Groom.idx()], 0.0);
    }
}
