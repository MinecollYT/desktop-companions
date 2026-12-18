//! Behavior state machine per pet.
//!
//! Pro Frame: `Pet::update(&Input, &Config, &mut Rng, &mut Vec<Action>)`.
//! Inputs are plain data, outputs are actions for the platform.
//! The platform reads position/facing directly from `pet.body` / `pet.facing`.

use crate::collect::StatKind;
use crate::config::Config;
use crate::physics::{self, Body, Contact, Owner, PhysParams, SegKind, Segment, StepEvent};
use crate::rng::Rng;
use crate::traits::{N_SPECIAL, N_WEIGHTS, Persona, Special, W_CHASE, W_IDLE, W_JUMP, W_NAP, W_PLAY, W_PRANK, W_SIT, W_SPECIAL, W_WALK, W_WATCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anim {
    Idle,
    Walk,
    Run,
    Sit,
    Sleep,
    Fall,
    Held,
    Climb,
    Ceiling,
    Eat,
    Happy,
    Angry,
    Bite,
    Play,
    Carry,
    Look,
    /// From behind: sits on a window edge/taskbar and looks at the screen.
    Watch,
    /// Pastimes (self-play variants).
    Read,
    Bounce,
    Juggle,
    Sneeze,
    /// Species actions (see `Special`), jump and hop.
    Groom,
    Knead,
    Swat,
    InBox,
    Belly,
    Splash,
    Slide,
    Cuddle,
    Hop,
    Tongue,
    Dig,
    Shell,
    BeamOut,
    BeamIn,
    Tractor,
    Think,
    Drip,
    Jump,
}

impl Anim {
    /// Name as in the pet definition (mods::STANDARD_ANIMS).
    pub fn as_str(self) -> &'static str {
        match self {
            Anim::Idle => "idle",
            Anim::Walk => "walk",
            Anim::Run => "run",
            Anim::Sit => "sit",
            Anim::Sleep => "sleep",
            Anim::Fall => "fall",
            Anim::Held => "held",
            Anim::Climb => "climb",
            Anim::Ceiling => "ceiling",
            Anim::Eat => "eat",
            Anim::Happy => "happy",
            Anim::Angry => "angry",
            Anim::Bite => "bite",
            Anim::Play => "play",
            Anim::Carry => "carry",
            Anim::Look => "look",
            Anim::Watch => "watch",
            Anim::Read => "read",
            Anim::Bounce => "bounce",
            Anim::Juggle => "juggle",
            Anim::Sneeze => "sneeze",
            Anim::Groom => "groom",
            Anim::Knead => "knead",
            Anim::Swat => "swat",
            Anim::InBox => "box",
            Anim::Belly => "belly",
            Anim::Splash => "splash",
            Anim::Slide => "slide",
            Anim::Cuddle => "cuddle",
            Anim::Hop => "hop",
            Anim::Tongue => "tongue",
            Anim::Dig => "dig",
            Anim::Shell => "shell",
            Anim::BeamOut => "beam_out",
            Anim::BeamIn => "beam_in",
            Anim::Tractor => "tractor",
            Anim::Think => "think",
            Anim::Drip => "drip",
            Anim::Jump => "jump",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundEvent {
    Idle,
    Happy,
    Angry,
    Eat,
    Bite,
    Sleep,
    Land,
}

impl SoundEvent {
    /// Key in `AnimalDef::sounds`.
    pub fn key(self) -> &'static str {
        match self {
            SoundEvent::Idle => "idle",
            SoundEvent::Happy => "happy",
            SoundEvent::Angry => "angry",
            SoundEvent::Eat => "eat",
            SoundEvent::Bite => "bite",
            SoundEvent::Sleep => "sleep",
            SoundEvent::Land => "land",
        }
    }
}

/// Seconds in which rapid clicks on the pet are counted together (provocation/bite).
pub const POKE_WINDOW: f32 = 2.0;

/// Hop cycle of hopping species (anim `hop`: 6 frames at 8 fps). In the air (frames 2 to 4) the pet
/// moves forward, on the ground it crouches and lands in place.
pub const HOP_PERIOD: f32 = 0.75;
const HOP_AIR: (f32, f32) = (0.25, 0.625);
const HOP_BOOST: f32 = 2.4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    SetAnim(Anim),
    Sound(SoundEvent),
    Footprint { x: f32, y: f32, facing: i8 },
    /// Hard landing (fall/throw) on a floor with footprints on: dust cloud/splash. `impact` in px/s.
    Land { x: f32, y: f32, impact: f32 },
    /// Move a foreign window (Owner::Window ID).
    MoveWindow { window: u64, dx: f32, dy: f32 },
    SetCursor { x: f32, y: f32 },
    /// Image from the meme folder, picked by seed.
    SpawnMeme { x: f32, y: f32, seed: u32 },
    /// Sticky note, text via `I18n::note(seed)`.
    SpawnNote { x: f32, y: f32, seed: u32 },
    /// Harmless fake error message in the own pixel style, text via `I18n::error_text(seed)`.
    SpawnError { x: f32, y: f32, seed: u32 },
    OpenMenu { x: f32, y: f32 },
    /// Pass on to `SaveState::record`.
    Stat(StatKind),
    /// Swat a decor/toy (`Spot::id`) off its edge in direction `dir` (+1 right, -1 left).
    Knock { spot: u64, dir: i8 },
    /// Take a sticky note/meme (`Spot::id`) away: eaten, or pulled in with a tractor beam.
    TakeNote { spot: u64, tractor: bool },
    /// A drop falls from (x, y) down to the next floor (slime on the ceiling).
    Drop { x: f32, y: f32 },
    /// Short-lived puddle with splashes at the foot point (duck).
    Splash { x: f32, y: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MouseEvent {
    /// Short click on the pet (provocation).
    Click,
    GrabStart,
    /// New mouse position while holding (foot-point coordinates).
    GrabMove { x: f32, y: f32 },
    GrabEnd,
    /// Mouse strokes over the pet.
    Stroke,
    RightClick { x: f32, y: f32 },
    /// Food dragged onto the pet (the platform deducts it from the inventory).
    Feed,
    /// Toy taken away (also: the box the pet lies in was moved).
    ToyTaken,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearby {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub facing: i8,
}

/// Kind of a place/thing on the desktop a pet can go to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpotKind {
    /// Cardboard box (decor item "box").
    Box,
    Toy,
    Decor,
    Note,
    Meme,
}

/// Decor, toy, sticky note or meme on the desktop. `x` = center, `y` = bottom edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub id: u64,
    pub kind: SpotKind,
    pub x: f32,
    pub y: f32,
    /// Floor segment it stands on (decor/toys).
    pub seg: Option<u64>,
    /// A pet is already in it (box).
    pub busy: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    pub dt: f32,
    /// Seconds since the user's last keyboard/mouse input.
    pub idle_secs: f32,
    /// Typing happened in this frame.
    pub typing: bool,
    pub cursor: [f32; 2],
    pub mouse: Option<MouseEvent>,
    /// Other pets (excluding this one).
    pub nearby: &'a [Nearby],
    pub focus: bool,
    pub segments: &'a [Segment],
    /// Decor, toys, sticky notes and memes.
    pub spots: &'a [Spot],
}

/// Target of a walk (`State::GoTo`): what happens on arrival.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    /// Lie down in the box (`Spot::id`).
    Box(u64),
    /// Swat the decor/toy off the edge in direction `dir`.
    Swat { spot: u64, dir: i8 },
    /// Eat the sticky note.
    Note(u64),
    /// Pull the note/meme in with a tractor beam.
    Tractor(u64),
    /// Snuggle up to the pet with this ID.
    Cuddle(u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Idle,
    Walk,
    Sit,
    /// Sits with its back to the user on a window edge/taskbar and looks at the screen.
    Watch,
    Sleep,
    /// Random nap in between (ends by itself or on a click, not on input).
    Nap,
    Climb { up: bool },
    CeilingWalk,
    Fall,
    Held,
    Chase,
    /// Generic self-play (also the state in which a pet plays with a toy next to it).
    Play,
    /// Pastimes, picked at random instead of `Play` (switch `behavior.self_play`).
    Read,
    Bounce,
    Juggle,
    Sneeze,
    Sulk,
    Annoyed,
    ReactTyping,
    Petted,
    Eat,
    Bite,
    Greet,
    StealCursor { carrying: bool },
    DragWindow { window: u64 },
    BringMeme,
    BringNote,
    /// Prank: drags in a fake error message (Claude).
    BringError,
    /// A species action in place.
    Act(Special),
    /// Walks to `x`, then does what `to` says.
    GoTo { to: Goal, x: f32 },
    /// Walks in single file behind another pet.
    Follow { leader: u32 },
    /// Slides on its belly along the edge.
    Slide,
    /// Carries a shell around.
    Shell,
    /// Beams away (`out`) or arrives.
    Teleport { out: bool },
    /// Jumps onto an edge (or down from one).
    Jump,
}

/// Self-play variants with their duration range in seconds. Sneezing is a short one-shot.
const PASTIMES: [(State, f32, f32); 5] = [
    (State::Play, 4.0, 8.0),
    (State::Read, 6.0, 14.0),
    (State::Bounce, 3.0, 6.0),
    (State::Juggle, 3.0, 6.0),
    (State::Sneeze, 1.6, 1.6),
];
/// Relative weights of `PASTIMES` (sneezing is rarer). Index 1 = reading (trait `read`).
const PASTIME_WEIGHTS: [u32; 5] = [3, 3, 2, 2, 1];

impl State {
    /// Self-play: generic play or one of the pastimes.
    pub fn is_pastime(self) -> bool {
        matches!(self, State::Play | State::Read | State::Bounce | State::Juggle | State::Sneeze)
    }

    fn is_prank(self) -> bool {
        matches!(
            self,
            State::StealCursor { .. } | State::DragWindow { .. } | State::BringMeme | State::BringNote | State::BringError
        )
    }

    /// Sleeping or napping (a click wakes it).
    pub fn is_resting(self) -> bool {
        matches!(self, State::Sleep | State::Nap | State::Act(Special::Box))
    }
}

#[derive(Clone, Debug)]
pub struct Pet {
    pub id: u32,
    pub body: Body,
    /// +1 right, -1 left
    pub facing: i8,
    pub state: State,
    pub anim: Anim,
    /// Seconds since the current animation started (for AnimDef::frame_at).
    pub anim_time: f32,
    /// Factor from AnimalDef::speed.
    pub speed_mul: f32,
    /// Footprint spacing in sprite pixels (AnimalDef::footprint.spacing), default 10.
    pub foot_spacing: f32,
    /// The platform places footprints itself on the contact frames of the walk animation
    /// (`AnimDef::contact`); then no distance-based footprints.
    pub foot_contacts: bool,
    /// Personality and abilities of the species (`AnimalDef::traits`).
    pub persona: Persona,
    timer: f32,
    pokes: f32,
    /// Remaining time of the click window (rapid clicks count together).
    poke_window: f32,
    since_prank: f32,
    typing_cd: f32,
    greet_cd: f32,
    sound_cd: f32,
    foot_acc: f32,
    /// Sub-timer of the current state (e.g. next splash).
    aux: f32,
    /// On the way (GoTo/Follow): walk animation instead of idle.
    en_route: bool,
}

impl Pet {
    pub fn new(id: u32, x: f32, y: f32, speed_mul: f32) -> Pet {
        Pet {
            id,
            body: Body::new(x, y),
            facing: 1,
            state: State::Fall,
            anim: Anim::Idle,
            anim_time: 0.0,
            speed_mul,
            foot_spacing: 10.0,
            foot_contacts: false,
            persona: Persona::default(),
            timer: 0.0,
            pokes: 0.0,
            poke_window: 0.0,
            since_prank: 0.0,
            typing_cd: 0.0,
            greet_cd: 0.0,
            sound_cd: 0.0,
            foot_acc: 0.0,
            aux: 0.0,
            en_route: false,
        }
    }

    pub fn phys_params(cfg: &Config) -> PhysParams {
        let s = cfg.scale;
        PhysParams {
            gravity: cfg.movement.gravity.then_some(cfg.movement.gravity_strength * s),
            max_fall: 1500.0 * s,
            bounce: 0.4,
            height: 32.0 * s,
            max_throw: 2500.0 * s,
            use_windows: cfg.movement.windows_and_taskbar,
        }
    }

    /// Seconds until the next own decision (state timer). The platform wakes
    /// at exactly that moment when idle, instead of putting all pets' decisions on one tick.
    pub fn timer_left(&self) -> f32 {
        self.timer
    }

    /// Stretch/shrink the remaining duration of the current state by a factor (platform: jitter
    /// per pet so several pets don't switch in lockstep). Endless states are unchanged.
    pub fn scale_timer(&mut self, k: f32) {
        if self.timer.is_finite() && self.timer < 1.0e6 && k.is_finite() && k > 0.0 {
            self.timer *= k;
        }
    }

    /// Effective persona: the species' temperament, or neutral with personalities switched off.
    pub fn effective_persona(&self, cfg: &Config) -> Persona {
        if cfg.behavior.personalities { self.persona } else { self.persona.neutral() }
    }

    pub fn update(&mut self, inp: &Input, cfg: &Config, rng: &mut Rng, out: &mut Vec<Action>) {
        // Timers may take large steps (the platform rarely wakes up when idle);
        // physics limits its own step to 0.1 s.
        let dt = inp.dt.clamp(0.0, 5.0);
        let pp = Pet::phys_params(cfg);
        let ps = self.effective_persona(cfg);
        self.timer -= dt;
        self.anim_time += dt;
        self.since_prank += dt;
        self.typing_cd -= dt;
        self.greet_cd -= dt;
        self.sound_cd -= dt;
        self.aux -= dt;
        self.poke_window -= dt;
        if self.poke_window <= 0.0 {
            self.pokes = (self.pokes - dt * 0.5).max(0.0);
        }

        if let Some(ev) = inp.mouse {
            self.on_mouse(ev, inp, cfg, &ps, &pp, out);
        }
        if self.state != State::Held {
            self.triggers(inp, cfg, out);
            self.think(inp, cfg, &ps, &pp, rng, out);
            let x0 = self.body.x;
            let ev = self.body.step(dt, inp.segments, &pp);
            self.on_step(ev, inp, cfg, &ps, &pp, rng, out);
            let dx = self.body.x - x0;
            if let State::DragWindow { window } = self.state
                && dx != 0.0
            {
                out.push(Action::MoveWindow { window, dx, dy: 0.0 });
            }
            if let State::StealCursor { carrying: true } = self.state {
                let s = cfg.scale;
                out.push(Action::SetCursor { x: self.body.x + self.facing as f32 * 10.0 * s, y: self.body.y - 12.0 * s });
            }
            self.footprints(dx, inp, cfg, out);
        }
        self.emit_anim(out);
    }

    fn set(&mut self, st: State, secs: f32) {
        self.state = st;
        self.timer = secs;
    }

    fn sound(&mut self, ev: SoundEvent, inp: &Input, cfg: &Config, out: &mut Vec<Action>) {
        if cfg.sound.animal_sounds && !cfg.sound.muted && !inp.focus && self.sound_cd <= 0.0 {
            out.push(Action::Sound(ev));
            self.sound_cd = 1.0;
        }
    }

    fn speed(&self, cfg: &Config, ps: &Persona) -> f32 {
        cfg.movement.walk_speed * cfg.scale * self.speed_mul * ps.speed
    }

    /// Forward factor of hopping species over the hop cycle (0 on the ground, boost in the air).
    fn hop_factor(&self, ps: &Persona) -> f32 {
        if !ps.hop {
            return 1.0;
        }
        let t = self.anim_time.rem_euclid(HOP_PERIOD) / HOP_PERIOD;
        if t >= HOP_AIR.0 && t < HOP_AIR.1 { HOP_BOOST } else { 0.0 }
    }

    fn on_mouse(&mut self, ev: MouseEvent, inp: &Input, cfg: &Config, ps: &Persona, pp: &PhysParams, out: &mut Vec<Action>) {
        let m = &cfg.mouse;
        match ev {
            MouseEvent::GrabStart if m.drag_throw => {
                self.body.grab();
                self.set(State::Held, f32::MAX);
            }
            MouseEvent::GrabStart => self.poke(inp, cfg, ps, out),
            MouseEvent::GrabMove { x, y } if self.state == State::Held => self.body.drag_to(x, y, inp.dt),
            MouseEvent::GrabEnd if self.state == State::Held => {
                self.body.release(pp);
                if self.body.throw_speed() > 200.0 * cfg.scale {
                    out.push(Action::Stat(StatKind::Thrown));
                }
                // The fall animation is a side view: face the direction of flight.
                if self.body.vx.abs() > 50.0 * cfg.scale {
                    self.facing = if self.body.vx > 0.0 { 1 } else { -1 };
                }
                self.set(State::Fall, 0.0);
            }
            // A single click = petting. Only rapid repeated clicking provokes (poke).
            MouseEvent::Click => self.click(inp, cfg, ps, out),
            MouseEvent::Stroke if m.pet && self.state != State::Held => self.pet_me(inp, cfg, out),
            MouseEvent::RightClick { x, y } if m.context_menu => out.push(Action::OpenMenu { x, y }),
            MouseEvent::Feed if m.feed && self.state != State::Held => {
                self.set(State::Eat, 2.0);
                out.push(Action::Stat(StatKind::Fed));
                self.sound(SoundEvent::Eat, inp, cfg, out);
            }
            MouseEvent::ToyTaken if self.state == State::Play => {
                if cfg.behavior.sulk_on_toy_taken {
                    self.set(State::Sulk, 6.0);
                    out.push(Action::Stat(StatKind::Sulked));
                    self.sound(SoundEvent::Angry, inp, cfg, out);
                } else {
                    self.set(State::Idle, 1.0);
                }
            }
            // The box it lies in was picked up.
            MouseEvent::ToyTaken if self.state == State::Act(Special::Box) => self.set(State::Idle, 1.0),
            _ => {}
        }
    }

    fn pet_me(&mut self, inp: &Input, cfg: &Config, out: &mut Vec<Action>) {
        if self.state != State::Petted {
            out.push(Action::Stat(StatKind::Petted));
            self.sound(SoundEvent::Happy, inp, cfg, out);
        }
        self.set(State::Petted, 1.5);
    }

    /// Clicks after which it bites (trait `bite_offset`, at least 1).
    fn bite_after(cfg: &Config, ps: &Persona) -> u32 {
        (cfg.mouse.bite_after_pokes as i64 + ps.bite_offset as i64).max(1) as u32
    }

    /// Click on the pet: counts clicks within a window of `POKE_WINDOW` seconds. Few clicks =
    /// petting (if enabled), annoyed from 3 rapid clicks, bites from `bite_after_pokes`.
    fn click(&mut self, inp: &Input, cfg: &Config, ps: &Persona, out: &mut Vec<Action>) {
        if self.state == State::Held {
            return;
        }
        if self.poke_window <= 0.0 {
            self.pokes = 0.0;
            self.poke_window = POKE_WINDOW;
        }
        self.pokes += 1.0;
        let n = self.pokes.round() as u32;
        if cfg.mouse.bite && n >= Self::bite_after(cfg, ps) {
            self.pokes = 0.0;
            self.poke_window = 0.0;
            self.set(State::Bite, 1.0);
            out.push(Action::Stat(StatKind::Bitten));
            self.sound_cd = 0.0;
            self.sound(SoundEvent::Bite, inp, cfg, out);
        } else if n >= 3 {
            self.set(State::Annoyed, 0.8);
            self.sound(SoundEvent::Angry, inp, cfg, out);
        } else if cfg.mouse.pet {
            self.pet_me(inp, cfg, out);
        } else if self.state.is_resting() {
            self.set(State::Idle, 1.0);
        }
    }

    fn poke(&mut self, inp: &Input, cfg: &Config, ps: &Persona, out: &mut Vec<Action>) {
        if self.state == State::Held {
            return;
        }
        self.pokes += 1.0;
        if cfg.mouse.bite && self.pokes.round() >= Self::bite_after(cfg, ps) as f32 {
            self.pokes = 0.0;
            self.set(State::Bite, 1.0);
            out.push(Action::Stat(StatKind::Bitten));
            self.sound_cd = 0.0;
            self.sound(SoundEvent::Bite, inp, cfg, out);
        } else if self.pokes >= 2.0 {
            self.set(State::Annoyed, 0.8);
            self.sound(SoundEvent::Angry, inp, cfg, out);
        } else if self.state.is_resting() {
            self.set(State::Idle, 1.0);
        }
    }

    /// Automatic transitions: sleeping, typing, other pets, focus.
    fn triggers(&mut self, inp: &Input, cfg: &Config, out: &mut Vec<Action>) {
        let b = &cfg.behavior;
        let calm = (matches!(self.state, State::Idle | State::Walk | State::Sit | State::Watch)
            || self.state.is_pastime())
            && self.body.on_ground();

        if inp.focus && (self.state.is_prank() || self.state == State::Chase) {
            self.set(State::Idle, 2.0);
        }

        if self.state == State::Sleep {
            if !b.sleep_when_idle || inp.idle_secs < 1.0 {
                self.set(State::Idle, 2.0);
            }
            return;
        }
        if calm && b.sleep_when_idle && inp.idle_secs >= b.sleep_after_secs {
            self.set(State::Sleep, f32::MAX);
            self.sound(SoundEvent::Sleep, inp, cfg, out);
            return;
        }
        if calm && inp.typing && b.react_typing && self.typing_cd <= 0.0 {
            self.typing_cd = 8.0;
            self.set(State::ReactTyping, 1.5);
            return;
        }
        if calm && b.interact_pets && self.greet_cd <= 0.0 {
            let r = 40.0 * cfg.scale;
            if let Some(o) = inp.nearby.iter().find(|o| (o.x - self.body.x).abs() < r && (o.y - self.body.y).abs() < r) {
                self.greet_cd = 30.0;
                self.facing = if o.x >= self.body.x { 1 } else { -1 };
                self.set(State::Greet, 2.0);
                if self.id < o.id {
                    out.push(Action::Stat(StatKind::PetsMet));
                }
                self.sound(SoundEvent::Happy, inp, cfg, out);
            }
        }
    }

    /// Set speed, handle timer expiry.
    fn think(&mut self, inp: &Input, cfg: &Config, ps: &Persona, pp: &PhysParams, rng: &mut Rng, out: &mut Vec<Action>) {
        let speed = self.speed(cfg, ps);
        let s = cfg.scale;
        if self.body.in_air() {
            if !matches!(self.state, State::Fall | State::Jump) {
                self.set(State::Fall, 0.0);
            }
            return;
        }
        let (mut vx, mut vy) = (0.0, 0.0);
        self.en_route = false;
        match self.state {
            State::Walk if cfg.movement.walk => {
                vx = self.facing as f32 * speed * self.hop_factor(ps);
                if ps.climb_windows && self.climb_window(inp, cfg, ps, rng) {
                    return;
                }
            }
            State::Walk => self.timer = 0.0,
            State::Shell if cfg.movement.walk => vx = self.facing as f32 * speed,
            State::Slide => vx = self.facing as f32 * speed * 3.0,
            State::GoTo { to, x } => {
                let dx = x - self.body.x;
                let reach = (3.0 * s).max(speed * HOP_BOOST * 1.3 * inp.dt.clamp(0.0, 0.1));
                if dx.abs() <= reach || !cfg.movement.walk {
                    self.arrive(to, inp, cfg, ps, rng, out);
                } else {
                    self.facing = if dx > 0.0 { 1 } else { -1 };
                    self.en_route = true;
                    vx = self.facing as f32 * speed * 1.3 * self.hop_factor(ps);
                }
            }
            State::Follow { leader } => match inp.nearby.iter().find(|o| o.id == leader) {
                Some(l) if cfg.movement.walk && (l.y - self.body.y).abs() <= 6.0 * s => {
                    let tx = l.x - l.facing as f32 * 20.0 * s;
                    let dx = tx - self.body.x;
                    if dx.abs() > 4.0 * s {
                        self.facing = if dx > 0.0 { 1 } else { -1 };
                        self.en_route = true;
                        vx = self.facing as f32 * speed * (0.8 + dx.abs() / (30.0 * s)).min(2.0) * self.hop_factor(ps);
                    } else {
                        self.facing = l.facing;
                    }
                }
                _ => self.set(State::Idle, 1.0),
            },
            State::Climb { up } => vy = if up { -speed * 0.7 } else { speed * 0.7 },
            State::CeilingWalk => vx = self.facing as f32 * speed * 0.8,
            State::Chase => {
                let dx = inp.cursor[0] - self.body.x;
                if dx.abs() < 6.0 * s {
                    self.set(State::Petted, 1.0);
                } else {
                    self.facing = if dx > 0.0 { 1 } else { -1 };
                    vx = self.facing as f32 * speed * 2.0;
                }
            }
            State::StealCursor { carrying: false } => {
                let dx = inp.cursor[0] - self.body.x;
                let dy = inp.cursor[1] - (self.body.y - 16.0 * s);
                if dx.abs() < 8.0 * s && dy.abs() < 40.0 * s {
                    self.set(State::StealCursor { carrying: true }, 3.0);
                    self.facing = if rng.chance(0.5) { 1 } else { -1 };
                    out.push(Action::Stat(StatKind::CursorStolen));
                    out.push(Action::Stat(StatKind::Prank));
                    self.sound(SoundEvent::Happy, inp, cfg, out);
                } else {
                    self.facing = if dx > 0.0 { 1 } else { -1 };
                    vx = self.facing as f32 * speed * 2.0;
                }
            }
            State::StealCursor { carrying: true } => vx = self.facing as f32 * speed * 1.5,
            State::DragWindow { .. } => vx = self.facing as f32 * speed * 0.8,
            State::BringMeme | State::BringNote | State::BringError => vx = self.facing as f32 * speed,
            State::Act(Special::Splash) if self.aux <= 0.0 => {
                self.aux = 1.2;
                if !inp.focus {
                    out.push(Action::Splash { x: self.body.x, y: self.body.y });
                }
            }
            _ => {}
        }
        if !cfg.movement.walk && matches!(self.body.contact, Contact::Floor { .. }) {
            vx = 0.0;
        }
        self.body.vx = vx;
        self.body.vy = vy;

        if self.timer <= 0.0 {
            self.timer_done(inp, cfg, ps, pp, rng, out);
        }
    }

    /// Walking along the floor past the side edge of a window that reaches down to the floor:
    /// climb up it (cats, crabs, slime). Only when coming from outside the window.
    fn climb_window(&mut self, inp: &Input, cfg: &Config, ps: &Persona, rng: &mut Rng) -> bool {
        if !cfg.movement.climb || !cfg.movement.windows_and_taskbar || ps.climb <= 0.0 {
            return false;
        }
        if !self.body.on_ground() {
            return false;
        }
        let s = cfg.scale;
        let x0 = self.body.x;
        let x1 = x0 + self.facing as f32 * self.speed(cfg, ps) * HOP_BOOST * inp.dt.clamp(0.0, 0.1);
        let (lo, hi) = if x1 >= x0 { (x0, x1) } else { (x1, x0) };
        let segs = inp.segments;
        let wall = segs.iter().find(|w| {
            if w.kind != SegKind::Wall || !matches!(w.owner, Owner::Window(_)) || w.x < lo || w.x > hi {
                return false;
            }
            if (w.y + w.len - self.body.y).abs() > 3.0 || w.len < 20.0 * s {
                return false;
            }
            let floor_of = |f: &&Segment| f.kind == SegKind::Floor && f.owner == w.owner;
            let left_edge = segs.iter().filter(floor_of).any(|f| (f.x - w.x).abs() < 2.0);
            let right_edge = segs.iter().filter(floor_of).any(|f| (f.x + f.len - w.x).abs() < 2.0);
            (left_edge && self.facing > 0 && x0 <= w.x) || (right_edge && self.facing < 0 && x0 >= w.x)
        });
        let Some(w) = wall.copied() else { return false };
        if !rng.chance((cfg.movement.climb_chance * ps.climb).min(1.0)) {
            return false;
        }
        self.body.y = w.y + w.len;
        self.body.attach(&w, self.facing);
        self.set(State::Climb { up: true }, rng.range_f32(3.0, 8.0) * ps.cling);
        true
    }

    fn timer_done(&mut self, inp: &Input, cfg: &Config, ps: &Persona, pp: &PhysParams, rng: &mut Rng, out: &mut Vec<Action>) {
        let (x, y) = (self.body.x, self.body.y);
        match self.state {
            State::BringMeme => {
                out.push(Action::SpawnMeme { x, y, seed: rng.next_u32() });
                out.push(Action::Stat(StatKind::Prank));
            }
            State::BringNote => {
                out.push(Action::SpawnNote { x, y, seed: rng.next_u32() });
                out.push(Action::Stat(StatKind::Prank));
            }
            State::BringError => {
                out.push(Action::SpawnError { x, y, seed: rng.next_u32() });
                out.push(Action::Stat(StatKind::Prank));
            }
            State::DragWindow { .. } => out.push(Action::Stat(StatKind::Prank)),
            State::Teleport { out: true } => {
                self.teleport(inp, cfg, pp, rng);
                self.set(State::Teleport { out: false }, 0.65);
                return;
            }
            State::Teleport { out: false } => {
                // look around after arriving instead of beaming on right away
                self.set(State::Idle, rng.range_f32(2.0, 5.0));
                return;
            }
            _ => {}
        }
        let s = cfg.scale;
        match self.body.contact {
            Contact::Wall { .. } => {
                if matches!(self.state, State::Climb { up: false }) {
                    self.timer = 2.0;
                } else if cfg.movement.gravity && (ps.cling <= 1.0 || rng.chance(1.0 / ps.cling)) {
                    self.body.detach();
                    self.set(State::Fall, 0.0);
                } else if cfg.movement.gravity {
                    // clings on (slime): keep crawling
                    self.set(State::Climb { up: rng.chance(0.5) }, rng.range_f32(3.0, 8.0) * ps.cling);
                } else {
                    self.set(State::Climb { up: false }, 10.0);
                }
            }
            Contact::Ceiling { .. } => {
                if self.state == State::Act(Special::Drip) {
                    if !inp.focus {
                        out.push(Action::Drop { x, y: y + 14.0 * s });
                    }
                    self.set(State::CeilingWalk, rng.range_f32(3.0, 8.0) * ps.cling);
                } else if cfg.behavior.species_actions && ps.can(Special::Drip) && rng.chance(0.4) {
                    self.set(State::Act(Special::Drip), 1.0);
                } else if cfg.movement.gravity && self.state == State::CeilingWalk && (ps.cling <= 1.0 || rng.chance(1.0 / ps.cling)) {
                    self.body.detach();
                    self.set(State::Fall, 0.0);
                } else {
                    self.set(State::CeilingWalk, rng.range_f32(3.0, 8.0) * ps.cling);
                }
            }
            _ => self.choose_next(inp, cfg, ps, rng, out),
        }
    }

    /// Weighted random pick of the next self-action, respecting the switches and the persona.
    fn choose_next(&mut self, inp: &Input, cfg: &Config, ps: &Persona, rng: &mut Rng, out: &mut Vec<Action>) {
        let w = &cfg.weights;
        let b = &cfg.behavior;
        let m = &cfg.movement;
        let pranks = self.available_pranks(inp, cfg, ps);
        let prank_total: u32 = pranks.iter().map(|p| p.1).sum();
        let prank_ok = !inp.focus && prank_total > 0 && self.since_prank >= cfg.chaos.prank_cooldown_secs;
        let ground = self.body.on_ground();
        let jump = if w.jump > 0 && m.jump && m.gravity && m.walk && ps.jump > 0.0 && ground { self.jump_plan(inp, cfg, ps) } else { None };
        let base = [
            w.idle,
            if m.walk { w.walk } else { 0 },
            if b.self_play { w.sit } else { 0 },
            if b.self_play { w.play } else { 0 },
            if b.chase_cursor && !inp.focus && m.walk { w.chase } else { 0 },
            if prank_ok { w.prank } else { 0 },
            if b.self_play && self.on_window_or_taskbar(inp) { w.watch } else { 0 },
            if b.naps && ground { w.nap } else { 0 },
            if jump.is_some() { w.jump } else { 0 },
            if b.species_actions && ground { w.special } else { 0 },
        ];
        let mut ws = [0u32; N_WEIGHTS];
        for (i, v) in ws.iter_mut().enumerate() {
            *v = (base[i] as f32 * ps.w[i] * 10.0).round() as u32;
        }
        let mut plans: [Option<State>; N_SPECIAL] = [None; N_SPECIAL];
        let mut sw = [0u32; N_SPECIAL];
        if ws[W_SPECIAL] > 0 {
            for sp in Special::ALL {
                let a = ps.actions[sp.idx()];
                if a > 0.0
                    && let Some(st) = self.special_plan(sp, inp, cfg)
                {
                    plans[sp.idx()] = Some(st);
                    sw[sp.idx()] = ((a * 100.0).round() as u32).max(1);
                }
            }
            if sw.iter().all(|&v| v == 0) {
                ws[W_SPECIAL] = 0;
            }
        }
        match rng.weighted(&ws) {
            Some(W_WALK) => {
                if rng.chance(0.5) {
                    self.facing = -self.facing;
                }
                self.set(State::Walk, rng.range_f32(3.0, 8.0));
            }
            Some(W_SIT) => self.set(State::Sit, rng.range_f32(4.0, 10.0)),
            Some(W_PLAY) => {
                let mut pw = PASTIME_WEIGHTS.map(|v| v * 10);
                pw[1] = (PASTIME_WEIGHTS[1] as f32 * 10.0 * ps.read).round() as u32;
                let (st, lo, hi) = PASTIMES[rng.weighted(&pw).unwrap_or(0)];
                self.set(st, if hi > lo { rng.range_f32(lo, hi) } else { lo });
            }
            Some(W_CHASE) => self.set(State::Chase, rng.range_f32(4.0, 7.0)),
            Some(W_WATCH) => self.set(State::Watch, rng.range_f32(6.0, 15.0)),
            Some(W_PRANK) => {
                self.since_prank = 0.0;
                let pw: Vec<u32> = pranks.iter().map(|p| p.1).collect();
                let p = pranks[rng.weighted(&pw).unwrap_or(0)].0;
                if rng.chance(0.5) {
                    self.facing = -self.facing;
                }
                if let State::DragWindow { window } = p {
                    // walk away from the window and drag it along
                    let wall = inp.segments.iter().find(|s| s.owner == Owner::Window(window) && s.kind == SegKind::Wall);
                    if let Some(wl) = wall {
                        self.facing = if wl.x > self.body.x { -1 } else { 1 };
                    }
                }
                let secs = match p {
                    State::StealCursor { .. } => 6.0,
                    State::DragWindow { .. } => rng.range_f32(2.0, 4.0),
                    _ => rng.range_f32(3.0, 5.0),
                };
                self.set(p, secs);
            }
            Some(W_NAP) => {
                let [lo, hi] = ps.nap_secs;
                self.set(State::Nap, rng.range_f32(lo, hi));
                self.sound(SoundEvent::Sleep, inp, cfg, out);
            }
            Some(W_JUMP) => {
                if let Some((seg, tx)) = jump {
                    self.start_jump((tx, seg.y), cfg);
                }
            }
            Some(W_SPECIAL) => {
                let k = rng.weighted(&sw).unwrap_or(0);
                if let Some(st) = plans[k] {
                    self.start_special(st, inp, cfg, ps, rng, out);
                }
            }
            Some(W_IDLE) | Some(_) | None => {
                self.set(State::Idle, rng.range_f32(2.0, 5.0));
                if rng.chance(0.15) {
                    self.sound(SoundEvent::Idle, inp, cfg, out);
                }
            }
        }
    }

    /// Reachable edge above the pet for a jump (height from the trait, in sprite pixels).
    fn jump_plan(&self, inp: &Input, cfg: &Config, ps: &Persona) -> Option<(Segment, f32)> {
        let s = cfg.scale;
        let pp = Pet::phys_params(cfg);
        let h = ps.jump * s;
        physics::jump_target(inp.segments, self.body.x, self.body.y, self.body.contact_seg(), 8.0 * s, h, h * 0.9 + 10.0 * s, 14.0 * s, &pp)
    }

    /// Take off on an arc that comes down onto `to` (foot point).
    fn start_jump(&mut self, to: (f32, f32), cfg: &Config) {
        let s = cfg.scale;
        let g = cfg.movement.gravity_strength * s;
        let (vx, vy) = physics::launch(g, (self.body.x, self.body.y), to, 8.0 * s);
        if to.0 != self.body.x {
            self.facing = if to.0 > self.body.x { 1 } else { -1 };
        }
        self.body.detach();
        self.body.vx = vx;
        self.body.vy = vy;
        self.body.through = true;
        self.set(State::Jump, 0.0);
    }

    fn spot(inp: &Input, id: u64) -> Option<Spot> {
        inp.spots.iter().find(|s| s.id == id).copied()
    }

    /// The floor segment the pet stands on.
    fn floor_seg(&self, inp: &Input) -> Option<Segment> {
        let Contact::Floor { seg, .. } = self.body.contact else { return None };
        inp.segments.iter().find(|s| s.id == seg).copied()
    }

    /// Can the species action start now, and how? `None` = not possible here (no target, not on the floor ...).
    fn special_plan(&self, sp: Special, inp: &Input, cfg: &Config) -> Option<State> {
        let s = cfg.scale;
        let (x, y) = (self.body.x, self.body.y);
        let walk = cfg.movement.walk;
        let seg = self.floor_seg(inp)?;
        let on_seg = |sx: f32| sx >= seg.x && sx <= seg.x + seg.len;
        match sp {
            Special::Groom | Special::Knead | Special::Belly | Special::Snack | Special::Think | Special::Tongue | Special::Dig | Special::Splash => {
                Some(State::Act(sp))
            }
            // the prank and the ceiling action are picked elsewhere
            Special::Error | Special::Drip => None,
            Special::Shell if walk => Some(State::Shell),
            Special::Teleport => Some(State::Teleport { out: true }),
            Special::Slide if walk => {
                let room = (seg.x + seg.len - x).max(x - seg.x);
                (room >= 160.0 * s).then_some(State::Slide)
            }
            Special::Box => inp
                .spots
                .iter()
                .filter(|p| p.kind == SpotKind::Box && !p.busy && p.seg == Some(seg.id) && (p.x - x).abs() < 800.0 * s)
                .filter(|p| walk || (p.x - x).abs() <= 3.0 * s)
                .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
                .map(|p| State::GoTo { to: Goal::Box(p.id), x: p.x }),
            Special::Swat if walk && matches!(seg.owner, Owner::Window(_)) => inp
                .spots
                .iter()
                .filter(|p| matches!(p.kind, SpotKind::Toy | SpotKind::Decor | SpotKind::Box) && !p.busy && p.seg == Some(seg.id))
                .filter_map(|p| {
                    let (left, right) = (p.x - seg.x, seg.x + seg.len - p.x);
                    let dir: i8 = if right <= left { 1 } else { -1 };
                    (left.min(right) < 48.0 * s).then_some((p, dir))
                })
                .map(|(p, dir)| (p.id, dir, (p.x - dir as f32 * 12.0 * s).clamp(seg.x, seg.x + seg.len)))
                .find(|&(_, _, sx)| (sx - x).abs() < 500.0 * s)
                .map(|(id, dir, sx)| State::GoTo { to: Goal::Swat { spot: id, dir }, x: sx }),
            Special::EatNote if walk => inp
                .spots
                .iter()
                .filter(|p| p.kind == SpotKind::Note && (p.y - y).abs() < 24.0 * s && on_seg(p.x) && (p.x - x).abs() < 600.0 * s)
                .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
                .map(|p| State::GoTo { to: Goal::Note(p.id), x: p.x }),
            Special::Tractor => inp
                .spots
                .iter()
                .filter(|p| matches!(p.kind, SpotKind::Note | SpotKind::Meme) && (p.x - x).abs() < 600.0 * s)
                .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
                .map(|p| State::GoTo { to: Goal::Tractor(p.id), x }),
            Special::Follow if walk => inp
                .nearby
                .iter()
                .filter(|o| (o.y - y).abs() <= 6.0 * s && (o.x - x).abs() > 24.0 * s && (o.x - x).abs() < 400.0 * s && on_seg(o.x))
                .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
                .map(|o| State::Follow { leader: o.id }),
            Special::Cuddle if walk => inp
                .nearby
                .iter()
                .filter(|o| (o.y - y).abs() <= 6.0 * s && (o.x - x).abs() < 300.0 * s && on_seg(o.x))
                .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
                .map(|o| {
                    let side = if o.x >= x { -1.0 } else { 1.0 };
                    State::GoTo { to: Goal::Cuddle(o.id), x: (o.x + side * 14.0 * s).clamp(seg.x, seg.x + seg.len) }
                }),
            _ => None,
        }
    }

    /// Duration of a species action in place.
    fn act_secs(sp: Special, ps: &Persona, rng: &mut Rng) -> f32 {
        match sp {
            Special::Groom | Special::Think => rng.range_f32(4.0, 8.0),
            Special::Knead | Special::Belly => rng.range_f32(4.0, 7.0),
            Special::Swat => 0.6,
            Special::Box => {
                let [lo, hi] = ps.nap_secs;
                rng.range_f32(lo, hi * 1.5)
            }
            Special::Snack | Special::Splash => rng.range_f32(3.0, 5.0),
            Special::Cuddle => rng.range_f32(6.0, 12.0),
            Special::Tongue => 1.4,
            Special::Dig => rng.range_f32(8.0, 16.0),
            Special::Tractor => 2.2,
            Special::Drip => 1.0,
            Special::EatNote => 2.0,
            _ => rng.range_f32(3.0, 6.0),
        }
    }

    fn start_special(&mut self, st: State, inp: &Input, cfg: &Config, ps: &Persona, rng: &mut Rng, out: &mut Vec<Action>) {
        match st {
            State::Act(sp) => {
                let secs = Self::act_secs(sp, ps, rng);
                self.set(st, secs);
                self.aux = 0.0;
                if sp == Special::Snack {
                    self.sound(SoundEvent::Eat, inp, cfg, out);
                }
            }
            State::Slide => {
                if let Some(seg) = self.floor_seg(inp) {
                    self.facing = if seg.x + seg.len - self.body.x >= self.body.x - seg.x { 1 } else { -1 };
                }
                self.set(st, rng.range_f32(1.5, 3.0));
            }
            State::Shell => {
                if rng.chance(0.5) {
                    self.facing = -self.facing;
                }
                self.set(st, rng.range_f32(5.0, 10.0));
            }
            State::Follow { .. } => self.set(st, rng.range_f32(12.0, 25.0)),
            State::Teleport { .. } => self.set(st, 0.65),
            // walk there; give up after a while
            _ => self.set(st, 15.0),
        }
    }

    /// Reached the target of `GoTo`.
    fn arrive(&mut self, to: Goal, inp: &Input, cfg: &Config, ps: &Persona, rng: &mut Rng, out: &mut Vec<Action>) {
        let face = |me: &mut Pet, tx: f32| {
            if tx != me.body.x {
                me.facing = if tx > me.body.x { 1 } else { -1 };
            }
        };
        match to {
            Goal::Box(id) => match Self::spot(inp, id) {
                Some(p) if !p.busy => {
                    self.body.x = p.x;
                    let secs = Self::act_secs(Special::Box, ps, rng);
                    self.set(State::Act(Special::Box), secs);
                    self.sound(SoundEvent::Happy, inp, cfg, out);
                }
                _ => self.set(State::Idle, 1.0),
            },
            Goal::Swat { spot, dir } => {
                if Self::spot(inp, spot).is_some() {
                    self.facing = dir;
                    self.set(State::Act(Special::Swat), Self::act_secs(Special::Swat, ps, rng));
                    out.push(Action::Knock { spot, dir });
                } else {
                    self.set(State::Idle, 1.0);
                }
            }
            Goal::Note(id) => {
                if Self::spot(inp, id).is_some() {
                    self.set(State::Act(Special::EatNote), Self::act_secs(Special::EatNote, ps, rng));
                    out.push(Action::TakeNote { spot: id, tractor: false });
                    self.sound(SoundEvent::Eat, inp, cfg, out);
                } else {
                    self.set(State::Idle, 1.0);
                }
            }
            Goal::Tractor(id) => match Self::spot(inp, id) {
                Some(p) => {
                    face(self, p.x);
                    self.set(State::Act(Special::Tractor), Self::act_secs(Special::Tractor, ps, rng));
                    out.push(Action::TakeNote { spot: id, tractor: true });
                }
                None => self.set(State::Idle, 1.0),
            },
            Goal::Cuddle(pid) => match inp.nearby.iter().find(|o| o.id == pid) {
                Some(o) => {
                    let ox = o.x;
                    face(self, ox);
                    self.set(State::Act(Special::Cuddle), Self::act_secs(Special::Cuddle, ps, rng));
                    self.sound(SoundEvent::Happy, inp, cfg, out);
                }
                None => self.set(State::Idle, 1.0),
            },
        }
    }

    /// Beam to a random floor nearby (same or other segment).
    fn teleport(&mut self, inp: &Input, cfg: &Config, pp: &PhysParams, rng: &mut Rng) {
        let s = cfg.scale;
        let x = self.body.x;
        let ok = |t: &&Segment| {
            t.kind == SegKind::Floor
                && (pp.use_windows || t.owner == Owner::Screen)
                && t.len >= 48.0 * s
                && (t.x + t.len * 0.5 - x).abs() < 1200.0 * s
        };
        let n = inp.segments.iter().filter(ok).count();
        if n == 0 {
            return;
        }
        let k = rng.below(n);
        if let Some(t) = inp.segments.iter().filter(ok).nth(k).copied() {
            self.body.x = rng.range_f32(t.x + 16.0 * s, t.x + t.len - 16.0 * s);
            self.body.attach(&t, 0);
        }
    }

    /// Stands on a window edge or the taskbar (not on the screen floor).
    fn on_window_or_taskbar(&self, inp: &Input) -> bool {
        let Contact::Floor { seg, .. } = self.body.contact else { return false };
        inp.segments
            .iter()
            .find(|s| s.id == seg)
            .is_some_and(|s| matches!(s.owner, Owner::Taskbar | Owner::Window(_)))
    }

    /// Possible pranks with their weight (cursor theft per trait, Claude's error messages).
    fn available_pranks(&self, inp: &Input, cfg: &Config, ps: &Persona) -> Vec<(State, u32)> {
        let c = &cfg.chaos;
        let mut v = Vec::with_capacity(5);
        if !cfg.movement.walk {
            return v;
        }
        if c.memes {
            v.push((State::BringMeme, 10));
        }
        if c.notes {
            v.push((State::BringNote, 10));
        }
        if cfg.mouse.steal_cursor {
            let w = (10.0 * ps.steal).round() as u32;
            if w > 0 {
                v.push((State::StealCursor { carrying: false }, w));
            }
        }
        if c.errors && ps.can(Special::Error) {
            v.push((State::BringError, ((10.0 * ps.actions[Special::Error.idx()]).round() as u32).max(1)));
        }
        if c.drag_windows {
            let s = cfg.scale;
            let standing_on = self.body.contact_seg().and_then(|id| inp.segments.iter().find(|x| x.id == id)).map(|x| x.owner);
            let wall = inp.segments.iter().find(|w| {
                matches!(w.owner, Owner::Window(_))
                    && w.kind == SegKind::Wall
                    && Some(w.owner) != standing_on
                    && (w.x - self.body.x).abs() < 60.0 * s
                    && self.body.y >= w.y - 2.0
                    && self.body.y <= w.y + w.len + 2.0
            });
            if let Some(Segment { owner: Owner::Window(h), .. }) = wall {
                v.push((State::DragWindow { window: *h }, 10));
            }
        }
        v
    }

    #[allow(clippy::too_many_arguments)]
    fn on_step(&mut self, ev: StepEvent, inp: &Input, cfg: &Config, ps: &Persona, pp: &PhysParams, rng: &mut Rng, out: &mut Vec<Action>) {
        let segs = inp.segments;
        match ev {
            StepEvent::None => {}
            StepEvent::LostSupport => self.set(State::Fall, 0.0),
            StepEvent::Landed(v) => {
                if v > 300.0 * cfg.scale {
                    self.sound_cd = 0.0;
                    self.sound(SoundEvent::Land, inp, cfg, out);
                    if cfg.chaos.footprints && !inp.focus {
                        out.push(Action::Land { x: self.body.x, y: self.body.y, impact: v });
                    }
                }
                self.set(State::Idle, rng.range_f32(0.5, 1.5));
            }
            StepEvent::AtEnd(dir) => match self.body.contact {
                Contact::Floor { .. } => {
                    let climb = cfg.movement.climb
                        && ps.climb > 0.0
                        && self.state == State::Walk
                        && rng.chance((cfg.movement.climb_chance * ps.climb).min(1.0));
                    let wall = if climb { physics::wall_up_from(segs, self.body.x, self.body.y, pp) } else { None };
                    match wall {
                        Some(w) => {
                            self.body.attach(&w, dir);
                            self.set(State::Climb { up: true }, rng.range_f32(3.0, 8.0) * ps.cling);
                        }
                        None if matches!(self.state, State::DragWindow { .. } | State::Slide | State::GoTo { .. } | State::Follow { .. }) => {
                            self.set(State::Idle, 1.0)
                        }
                        None if self.can_hop_down(inp, cfg, ps) && rng.chance(0.4) => self.hop_down(dir, cfg, ps),
                        None => self.facing = -dir,
                    }
                }
                Contact::Wall { .. } if dir < 0 => {
                    // reached the top
                    let wall = segs.iter().find(|s| Some(s.id) == self.body.contact_seg()).copied();
                    match wall.and_then(|w| physics::top_of_wall(segs, &w, cfg.movement.ceiling && ps.ceiling, pp)) {
                        Some(t) => {
                            self.body.attach(&t, 0);
                            self.facing = if t.x + t.len * 0.5 > self.body.x { 1 } else { -1 };
                            if t.kind == SegKind::Ceiling {
                                self.set(State::CeilingWalk, rng.range_f32(3.0, 8.0) * ps.cling);
                            } else {
                                self.set(State::Walk, rng.range_f32(2.0, 5.0));
                            }
                        }
                        None => self.set(State::Climb { up: false }, 10.0),
                    }
                }
                Contact::Wall { .. } => {
                    // reached the bottom: look for the floor
                    let (x, y) = (self.body.x, self.body.y);
                    let floor = segs.iter().find(|s| {
                        s.kind == SegKind::Floor
                            && (s.y - y).abs() <= 3.0
                            && x >= s.x - 3.0
                            && x <= s.x + s.len + 3.0
                            && (cfg.movement.windows_and_taskbar || s.owner == Owner::Screen)
                    });
                    match floor.copied() {
                        Some(f) => {
                            self.body.attach(&f, 0);
                            self.facing = if f.x + f.len * 0.5 > x { 1 } else { -1 };
                            self.set(State::Idle, 1.0);
                        }
                        None => {
                            self.body.detach();
                            self.set(State::Fall, 0.0);
                        }
                    }
                }
                Contact::Ceiling { .. } => match physics::wall_down_from(segs, self.body.x, self.body.y, pp) {
                    Some(w) if cfg.movement.climb && ps.climb > 0.0 => {
                        self.body.attach(&w, dir);
                        self.set(State::Climb { up: false }, 10.0);
                    }
                    _ if cfg.movement.gravity => {
                        self.body.detach();
                        self.set(State::Fall, 0.0);
                    }
                    _ => self.facing = -dir,
                },
                Contact::Air => {}
            },
        }
    }

    /// At the end of a window edge, a jumper may hop down instead of turning around.
    fn can_hop_down(&self, inp: &Input, cfg: &Config, ps: &Persona) -> bool {
        let m = &cfg.movement;
        m.jump
            && m.gravity
            && ps.jump > 0.0
            && cfg.weights.jump > 0
            && matches!(self.state, State::Walk | State::Shell)
            && self.floor_seg(inp).is_some_and(|s| matches!(s.owner, Owner::Window(_)))
    }

    fn hop_down(&mut self, dir: i8, cfg: &Config, ps: &Persona) {
        let s = cfg.scale;
        let g = cfg.movement.gravity_strength * s;
        self.facing = dir;
        self.body.detach();
        self.body.vx = dir as f32 * (40.0 * s).max(self.speed(cfg, ps) * 1.5);
        self.body.vy = -(2.0 * g * 6.0 * s).sqrt();
        self.set(State::Jump, 0.0);
    }

    /// May the pet currently leave footprints/particles (switch on, no focus, walking on the floor)?
    /// The platform queries this for contact frames.
    pub fn prints_allowed(&self, cfg: &Config, focus: bool) -> bool {
        cfg.chaos.footprints
            && !focus
            && self.body.on_ground()
            && self.state != State::Held
            && (self.body.vx != 0.0 || self.anim == Anim::Hop)
    }

    fn footprints(&mut self, dx: f32, inp: &Input, cfg: &Config, out: &mut Vec<Action>) {
        if self.foot_contacts || !cfg.chaos.footprints || inp.focus || !self.body.on_ground() || dx == 0.0 {
            return;
        }
        self.foot_acc += dx.abs();
        if self.foot_acc >= self.foot_spacing.max(1.0) * cfg.scale {
            self.foot_acc = 0.0;
            out.push(Action::Footprint { x: self.body.x, y: self.body.y, facing: self.facing });
        }
    }

    fn emit_anim(&mut self, out: &mut Vec<Action>) {
        let walk = if self.persona.hop { Anim::Hop } else { Anim::Walk };
        let a = match self.state {
            State::Idle => Anim::Idle,
            State::Walk => walk,
            State::Sit => Anim::Sit,
            State::Watch => Anim::Watch,
            State::Sleep | State::Nap => Anim::Sleep,
            State::Climb { .. } => Anim::Climb,
            State::CeilingWalk => Anim::Ceiling,
            State::Fall if self.body.vx == 0.0 && self.body.vy == 0.0 => Anim::Idle,
            State::Fall => Anim::Fall,
            State::Jump => Anim::Jump,
            State::Held => Anim::Held,
            State::Chase | State::StealCursor { carrying: false } => Anim::Run,
            State::Play => Anim::Play,
            State::Read => Anim::Read,
            State::Bounce => Anim::Bounce,
            State::Juggle => Anim::Juggle,
            State::Sneeze => Anim::Sneeze,
            State::Sulk | State::Annoyed => Anim::Angry,
            State::ReactTyping => Anim::Look,
            State::Petted | State::Greet => Anim::Happy,
            State::Eat => Anim::Eat,
            State::Bite => Anim::Bite,
            State::StealCursor { carrying: true }
            | State::DragWindow { .. }
            | State::BringMeme
            | State::BringNote
            | State::BringError => Anim::Carry,
            State::GoTo { .. } | State::Follow { .. } => {
                if self.en_route {
                    walk
                } else {
                    Anim::Idle
                }
            }
            State::Slide => Anim::Slide,
            State::Shell => Anim::Shell,
            State::Teleport { out: true } => Anim::BeamOut,
            State::Teleport { out: false } => Anim::BeamIn,
            State::Act(sp) => match sp {
                Special::Groom => Anim::Groom,
                Special::Knead => Anim::Knead,
                Special::Swat => Anim::Swat,
                Special::Box => Anim::InBox,
                Special::Belly => Anim::Belly,
                Special::Snack | Special::EatNote => Anim::Eat,
                Special::Splash => Anim::Splash,
                Special::Cuddle => Anim::Cuddle,
                Special::Tongue => Anim::Tongue,
                Special::Dig => Anim::Dig,
                Special::Tractor => Anim::Tractor,
                Special::Think => Anim::Think,
                Special::Drip => Anim::Drip,
                Special::Slide => Anim::Slide,
                Special::Shell => Anim::Shell,
                Special::Teleport => Anim::BeamIn,
                Special::Follow => walk,
                Special::Error => Anim::Carry,
            },
        };
        if a != self.anim {
            self.anim = a;
            self.anim_time = 0.0;
            out.push(Action::SetAnim(a));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Weights;

    const W: f32 = 1920.0;
    const H: f32 = 1040.0;

    fn world() -> Vec<Segment> {
        vec![
            Segment { id: 1, kind: SegKind::Floor, owner: Owner::Screen, x: 0.0, y: H, len: W },
            Segment { id: 2, kind: SegKind::Wall, owner: Owner::Screen, x: 0.0, y: 0.0, len: H },
            Segment { id: 3, kind: SegKind::Wall, owner: Owner::Screen, x: W, y: 0.0, len: H },
            Segment { id: 4, kind: SegKind::Ceiling, owner: Owner::Screen, x: 0.0, y: 0.0, len: W },
        ]
    }

    struct Sim {
        pet: Pet,
        rng: Rng,
        cfg: Config,
        segs: Vec<Segment>,
        actions: Vec<Action>,
        states: Vec<State>,
        spots: Vec<Spot>,
    }

    impl Sim {
        fn new(cfg: Config, seed: u64) -> Sim {
            Sim { pet: Pet::new(1, 900.0, H - 200.0, 1.0), rng: Rng::new(seed), cfg, segs: world(), actions: Vec::new(), states: Vec::new(), spots: Vec::new() }
        }

        fn frame(&mut self, idle: f32, typing: bool, mouse: Option<MouseEvent>, focus: bool, nearby: &[Nearby]) {
            let inp = Input { dt: 1.0 / 30.0, idle_secs: idle, typing, cursor: [100.0, H - 20.0], mouse, nearby, focus, segments: &self.segs, spots: &self.spots };
            self.pet.update(&inp, &self.cfg, &mut self.rng, &mut self.actions);
            if self.states.last() != Some(&self.pet.state) {
                self.states.push(self.pet.state);
            }
        }

        fn run(&mut self, secs: f32, focus: bool) {
            for _ in 0..(secs * 30.0) as usize {
                self.frame(0.0, false, None, focus, &[]);
            }
        }

        fn has(&self, f: impl Fn(&Action) -> bool) -> bool {
            self.actions.iter().any(f)
        }

        fn visited(&self, f: impl Fn(&State) -> bool) -> bool {
            self.states.iter().any(f)
        }
    }

    #[test]
    fn falls_lands_then_acts() {
        let mut s = Sim::new(Config::default(), 1);
        s.run(2.0, false);
        assert!(s.pet.body.on_ground());
        assert_eq!(s.pet.body.y, H);
        assert!(s.has(|a| *a == Action::SetAnim(Anim::Fall)));
    }

    #[test]
    fn deterministic_with_seed() {
        let mut a = Sim::new(Config::default(), 77);
        let mut b = Sim::new(Config::default(), 77);
        a.run(120.0, false);
        b.run(120.0, false);
        assert_eq!(a.actions, b.actions);
        assert_eq!(a.pet.body.x, b.pet.body.x);
    }

    #[test]
    fn walk_switch_off_never_walks() {
        let mut cfg = Config::default();
        cfg.movement.walk = false;
        let mut s = Sim::new(cfg, 3);
        s.run(5.0, false);
        let x = s.pet.body.x;
        s.run(300.0, false);
        assert!(!s.visited(|st| matches!(st, State::Walk | State::Chase)));
        assert!(!s.visited(|st| st.is_prank()));
        assert_eq!(s.pet.body.x, x);
    }

    #[test]
    fn walks_and_leaves_footprints() {
        let mut cfg = Config::default();
        cfg.weights = Weights { idle: 0, walk: 1, sit: 0, play: 0, chase: 0, prank: 0, watch: 0, nap: 0, jump: 0, special: 0 };
        cfg.movement.climb = false;
        let mut s = Sim::new(cfg.clone(), 4);
        s.run(30.0, false);
        assert!(s.visited(|st| *st == State::Walk));
        assert!(s.has(|a| matches!(a, Action::Footprint { .. })));
        cfg.chaos.footprints = false;
        let mut s = Sim::new(cfg, 4);
        s.run(30.0, false);
        assert!(!s.has(|a| matches!(a, Action::Footprint { .. })));
    }

    #[test]
    fn climbs_wall_and_reaches_ceiling() {
        let mut cfg = Config::default();
        cfg.weights = Weights { idle: 0, walk: 1, sit: 0, play: 0, chase: 0, prank: 0, watch: 0, nap: 0, jump: 0, special: 0 };
        cfg.movement.climb_chance = 1.0;
        cfg.movement.walk_speed = 200.0;
        let mut s = Sim::new(cfg.clone(), 5);
        s.run(60.0, false);
        assert!(s.visited(|st| matches!(st, State::Climb { up: true })));
        assert!(s.visited(|st| *st == State::CeilingWalk));

        cfg.movement.climb = false;
        let mut s = Sim::new(cfg, 5);
        s.run(60.0, false);
        assert!(!s.visited(|st| matches!(st, State::Climb { .. })));
    }

    #[test]
    fn sleeps_when_idle_and_wakes() {
        let mut s = Sim::new(Config::default(), 6);
        s.run(2.0, false);
        for _ in 0..30 {
            s.frame(400.0, false, None, false, &[]);
        }
        assert_eq!(s.pet.state, State::Sleep);
        s.frame(0.0, false, None, false, &[]);
        assert_ne!(s.pet.state, State::Sleep);

        let mut cfg = Config::default();
        cfg.behavior.sleep_when_idle = false;
        let mut s = Sim::new(cfg, 6);
        s.run(2.0, false);
        for _ in 0..300 {
            s.frame(10_000.0, false, None, false, &[]);
        }
        assert!(!s.visited(|st| *st == State::Sleep));
    }

    #[test]
    fn reacts_to_typing_also_in_focus() {
        for (on, focus, expect) in [(true, false, true), (false, false, false), (true, true, true), (false, true, false)] {
            let mut cfg = Config::default();
            cfg.behavior.react_typing = on;
            let mut s = Sim::new(cfg, 7);
            s.run(2.0, false);
            s.frame(0.0, true, None, focus, &[]);
            assert_eq!(s.pet.state == State::ReactTyping, expect, "on={on} focus={focus}");
        }
    }

    #[test]
    fn click_pets_slow_clicks_never_bite() {
        let mut s = Sim::new(Config::default(), 8);
        s.run(2.0, false);
        s.frame(0.0, false, Some(MouseEvent::Click), false, &[]);
        assert_eq!(s.pet.state, State::Petted);
        assert!(s.has(|a| *a == Action::Stat(StatKind::Petted)));
        // slow petting (every 1.2 s) never leads to a bite
        for _ in 0..12 {
            s.run(1.2, false);
            s.frame(0.0, false, Some(MouseEvent::Click), false, &[]);
            assert!(!matches!(s.pet.state, State::Bite | State::Annoyed), "{:?}", s.pet.state);
        }
        assert!(!s.visited(|st| *st == State::Bite));
    }

    #[test]
    fn bites_after_pokes() {
        let mut s = Sim::new(Config::default(), 8);
        s.run(2.0, false);
        for _ in 0..5 {
            s.frame(0.0, false, Some(MouseEvent::Click), false, &[]);
        }
        assert_eq!(s.pet.state, State::Bite);
        assert!(s.has(|a| *a == Action::Stat(StatKind::Bitten)));
        assert!(s.has(|a| *a == Action::Sound(SoundEvent::Bite)));

        let mut cfg = Config::default();
        cfg.mouse.bite = false;
        let mut s = Sim::new(cfg, 8);
        s.run(2.0, false);
        for _ in 0..20 {
            s.frame(0.0, false, Some(MouseEvent::Click), false, &[]);
        }
        assert!(!s.visited(|st| *st == State::Bite));
        assert_eq!(s.pet.state, State::Annoyed);
    }

    #[test]
    fn grab_and_throw() {
        let mut s = Sim::new(Config::default(), 9);
        s.run(2.0, false);
        s.frame(0.0, false, Some(MouseEvent::GrabStart), false, &[]);
        assert_eq!(s.pet.state, State::Held);
        let (mut x, mut y) = (s.pet.body.x, s.pet.body.y);
        for _ in 0..5 {
            x += 30.0;
            y -= 40.0;
            s.frame(0.0, false, Some(MouseEvent::GrabMove { x, y }), false, &[]);
        }
        assert_eq!((s.pet.body.x, s.pet.body.y), (x, y));
        s.frame(0.0, false, Some(MouseEvent::GrabEnd), false, &[]);
        assert!(s.has(|a| *a == Action::Stat(StatKind::Thrown)));
        assert!(s.pet.body.in_air());
        s.run(5.0, false);
        assert!(s.pet.body.on_ground());

        let mut cfg = Config::default();
        cfg.mouse.drag_throw = false;
        let mut s = Sim::new(cfg, 9);
        s.run(2.0, false);
        s.frame(0.0, false, Some(MouseEvent::GrabStart), false, &[]);
        assert_ne!(s.pet.state, State::Held);
    }

    #[test]
    fn pet_feed_menu_switches() {
        let mut s = Sim::new(Config::default(), 10);
        s.run(2.0, false);
        s.frame(0.0, false, Some(MouseEvent::Stroke), false, &[]);
        assert_eq!(s.pet.state, State::Petted);
        s.frame(0.0, false, Some(MouseEvent::Feed), false, &[]);
        assert_eq!(s.pet.state, State::Eat);
        s.frame(0.0, false, Some(MouseEvent::RightClick { x: 1.0, y: 2.0 }), false, &[]);
        assert!(s.has(|a| *a == Action::OpenMenu { x: 1.0, y: 2.0 }));

        let mut cfg = Config::default();
        cfg.mouse.pet = false;
        cfg.mouse.feed = false;
        cfg.mouse.context_menu = false;
        let mut s = Sim::new(cfg, 10);
        s.run(2.0, false);
        s.frame(0.0, false, Some(MouseEvent::Stroke), false, &[]);
        s.frame(0.0, false, Some(MouseEvent::Feed), false, &[]);
        s.frame(0.0, false, Some(MouseEvent::RightClick { x: 1.0, y: 2.0 }), false, &[]);
        assert!(!s.visited(|st| matches!(st, State::Petted | State::Eat)));
        assert!(!s.has(|a| matches!(a, Action::OpenMenu { .. })));
    }

    #[test]
    fn toy_taken_sulks() {
        let mut cfg = Config::default();
        cfg.weights = Weights { idle: 0, walk: 0, sit: 0, play: 1, chase: 0, prank: 0, watch: 0, nap: 0, jump: 0, special: 0 };
        // Self-play picks among the pastimes; wait for the generic play (toy) variant.
        let until_play = |s: &mut Sim| {
            for _ in 0..3000 {
                if s.pet.state == State::Play {
                    return;
                }
                s.frame(0.0, false, None, false, &[]);
            }
            panic!("never played");
        };
        let mut s = Sim::new(cfg.clone(), 11);
        until_play(&mut s);
        s.frame(0.0, false, Some(MouseEvent::ToyTaken), false, &[]);
        assert_eq!(s.pet.state, State::Sulk);

        cfg.behavior.sulk_on_toy_taken = false;
        let mut s = Sim::new(cfg, 11);
        until_play(&mut s);
        s.frame(0.0, false, Some(MouseEvent::ToyTaken), false, &[]);
        assert_ne!(s.pet.state, State::Sulk);
    }

    #[test]
    fn all_pastimes_reachable() {
        let mut cfg = Config::default();
        cfg.weights = Weights { idle: 0, walk: 0, sit: 0, play: 1, chase: 0, prank: 0, watch: 0, nap: 0, jump: 0, special: 0 };
        let mut s = Sim::new(cfg, 21);
        s.run(600.0, false);
        let pairs = [
            (State::Play, Anim::Play),
            (State::Read, Anim::Read),
            (State::Bounce, Anim::Bounce),
            (State::Juggle, Anim::Juggle),
            (State::Sneeze, Anim::Sneeze),
        ];
        for (st, an) in pairs {
            assert!(s.visited(|x| *x == st), "{st:?} never chosen");
            assert!(s.has(|a| *a == Action::SetAnim(an)), "{an:?} never shown");
        }
        // Sneezing stays the rarest variant.
        let n = |st: State| s.states.iter().filter(|x| **x == st).count();
        assert!(n(State::Sneeze) < n(State::Read), "sneeze {} read {}", n(State::Sneeze), n(State::Read));
    }

    #[test]
    fn self_play_off_means_no_pastimes() {
        let mut cfg = Config::default();
        cfg.weights = Weights { idle: 1, walk: 0, sit: 0, play: 100, chase: 0, prank: 0, watch: 0, nap: 0, jump: 0, special: 0 };
        cfg.behavior.self_play = false;
        let mut s = Sim::new(cfg, 22);
        s.run(600.0, false);
        assert!(!s.visited(|st| st.is_pastime()));
        assert!(!s.has(|a| matches!(a, Action::SetAnim(Anim::Play | Anim::Read | Anim::Bounce | Anim::Juggle | Anim::Sneeze))));
    }

    fn prank_cfg() -> Config {
        let mut cfg = Config::default();
        cfg.weights = Weights { idle: 1, walk: 0, sit: 0, play: 0, chase: 0, prank: 100, watch: 0, nap: 0, jump: 0, special: 0 };
        cfg.chaos.prank_cooldown_secs = 0.0;
        cfg
    }

    #[test]
    fn pranks_happen_without_focus() {
        let mut s = Sim::new(prank_cfg(), 12);
        s.run(120.0, false);
        assert!(s.has(|a| matches!(a, Action::SpawnMeme { .. })));
        assert!(s.has(|a| matches!(a, Action::SpawnNote { .. })));
        assert!(s.has(|a| matches!(a, Action::SetCursor { .. })));
    }

    #[test]
    fn focus_suppresses_pranks_and_sounds() {
        let mut s = Sim::new(prank_cfg(), 12);
        s.run(300.0, true);
        assert!(!s.has(|a| matches!(
            a,
            Action::SpawnMeme { .. } | Action::SpawnNote { .. } | Action::SpawnError { .. } | Action::Drop { .. } | Action::Splash { .. } | Action::SetCursor { .. } | Action::MoveWindow { .. } | Action::Footprint { .. } | Action::Land { .. } | Action::Sound(_)
        )));
    }

    #[test]
    fn prank_switches_off() {
        let mut cfg = prank_cfg();
        cfg.chaos.memes = false;
        cfg.chaos.notes = false;
        cfg.mouse.steal_cursor = false;
        let mut s = Sim::new(cfg, 13);
        s.run(300.0, false);
        assert!(!s.visited(|st| st.is_prank()));
    }

    #[test]
    fn drags_window() {
        let mut cfg = prank_cfg();
        cfg.chaos.memes = false;
        cfg.chaos.notes = false;
        cfg.mouse.steal_cursor = false;
        cfg.chaos.drag_windows = true;
        let mut s = Sim::new(cfg, 14);
        // Window whose left edge reaches the floor, right next to the pet
        s.segs.push(Segment { id: 50, kind: SegKind::Wall, owner: Owner::Window(0xABC), x: 950.0, y: 600.0, len: H - 600.0 });
        s.segs.push(Segment { id: 51, kind: SegKind::Floor, owner: Owner::Window(0xABC), x: 950.0, y: 600.0, len: 400.0 });
        s.run(30.0, false);
        assert!(s.has(|a| matches!(a, Action::MoveWindow { window: 0xABC, .. })));
    }

    #[test]
    fn greets_nearby_pet() {
        let mut s = Sim::new(Config::default(), 15);
        s.run(2.0, false);
        let near = [Nearby { id: 2, x: s.pet.body.x + 20.0, y: s.pet.body.y, facing: 1 }];
        s.pet.state = State::Idle;
        s.frame(0.0, false, None, false, &near);
        assert_eq!(s.pet.state, State::Greet);
        assert!(s.has(|a| *a == Action::Stat(StatKind::PetsMet)));

        let mut cfg = Config::default();
        cfg.behavior.interact_pets = false;
        let mut s = Sim::new(cfg, 15);
        s.run(2.0, false);
        for _ in 0..100 {
            s.frame(0.0, false, None, false, &near);
        }
        assert!(!s.visited(|st| *st == State::Greet));
    }

    #[test]
    fn falls_when_window_vanishes() {
        let mut s = Sim::new(Config::default(), 16);
        s.segs.push(Segment { id: 60, kind: SegKind::Floor, owner: Owner::Window(1), x: 800.0, y: 500.0, len: 300.0 });
        s.pet.body = Body::new(900.0, 400.0);
        s.run(1.0, false);
        assert_eq!(s.pet.body.contact_seg(), Some(60));
        s.segs.pop();
        s.run(3.0, false);
        assert_eq!(s.pet.body.contact_seg(), Some(1));
    }

    #[test]
    fn watches_only_on_window_or_taskbar() {
        let mut cfg = Config::default();
        cfg.weights = Weights { idle: 1, walk: 0, sit: 0, play: 0, chase: 0, prank: 0, watch: 100, nap: 0, jump: 0, special: 0 };
        // Screen floor: never
        let mut s = Sim::new(cfg.clone(), 8);
        s.run(120.0, false);
        assert!(!s.visited(|st| *st == State::Watch));
        // Taskbar: yes, with back view
        let mut s = Sim::new(cfg.clone(), 8);
        s.segs.push(Segment { id: 9, kind: SegKind::Floor, owner: Owner::Taskbar, x: 0.0, y: H - 40.0, len: W });
        s.run(120.0, false);
        assert!(s.visited(|st| *st == State::Watch));
        assert!(s.has(|a| *a == Action::SetAnim(Anim::Watch)));
        // Self-play switch off: never
        cfg.behavior.self_play = false;
        let mut s = Sim::new(cfg, 8);
        s.segs.push(Segment { id: 9, kind: SegKind::Floor, owner: Owner::Taskbar, x: 0.0, y: H - 40.0, len: W });
        s.run(120.0, false);
        assert!(!s.visited(|st| *st == State::Watch));
    }

    #[test]
    fn throw_faces_flight_direction() {
        let mut s = Sim::new(Config::default(), 2);
        s.run(2.0, false);
        s.pet.facing = 1;
        s.frame(0.0, false, Some(MouseEvent::GrabStart), false, &[]);
        let (x, y) = (s.pet.body.x, s.pet.body.y);
        for k in 1..4 {
            s.frame(0.0, false, Some(MouseEvent::GrabMove { x: x - 40.0 * k as f32, y: y - 100.0 }), false, &[]);
        }
        s.frame(0.0, false, Some(MouseEvent::GrabEnd), false, &[]);
        assert_eq!(s.pet.facing, -1);
    }

    #[test]
    fn muted_emits_no_sound() {
        let mut cfg = Config::default();
        cfg.sound.muted = true;
        let mut s = Sim::new(cfg, 17);
        s.run(2.0, false);
        for _ in 0..10 {
            s.frame(0.0, false, Some(MouseEvent::Click), false, &[]);
        }
        assert!(!s.has(|a| matches!(a, Action::Sound(_))));
    }

    // ---- Personalities, naps, jumping ----

    fn persona(id: &str) -> Persona {
        let cat = crate::mods::Catalog::builtin();
        Persona::from_traits(&cat.animal(id).unwrap_or_else(|| panic!("{id}")).traits)
    }

    fn sim_as(cfg: Config, seed: u64, id: &str) -> Sim {
        let mut s = Sim::new(cfg, seed);
        s.pet.persona = persona(id);
        s
    }

    /// Share of frames spent napping over `secs` simulated seconds, summed over a few seeds.
    fn nap_share(id: &str, cfg: &Config) -> f32 {
        let (mut nap, mut all) = (0u32, 0u32);
        for seed in 0..6 {
            let mut s = sim_as(cfg.clone(), 100 + seed, id);
            for _ in 0..(1500.0 * 30.0) as usize {
                s.frame(0.0, false, None, false, &[]);
                s.actions.clear();
                nap += (s.pet.state == State::Nap) as u32;
                all += 1;
            }
        }
        nap as f32 / all as f32
    }

    #[test]
    fn builtin_traits_present() {
        let ids = ["alien", "duck", "crab", "claude", "cat", "garfield", "frog", "penguin", "slime"];
        for id in ids {
            let p = persona(id);
            assert!(p.actions.iter().any(|w| *w > 0.0), "{id} has own actions");
        }
        assert_eq!(persona("claude").steal, 0.0);
        assert!(persona("garfield").w[crate::traits::W_NAP] > persona("cat").w[crate::traits::W_NAP]);
        assert!(persona("cat").w[crate::traits::W_NAP] > 1.0);
        assert!(persona("frog").hop);
        assert_eq!(persona("duck").climb, 0.0);
        assert_eq!(persona("penguin").climb, 0.0);
        assert!(persona("slime").ceiling && !persona("cat").ceiling);
        let jumps: Vec<f32> = ["cat", "frog", "alien", "duck", "penguin"].iter().map(|i| persona(i).jump).collect();
        assert!(jumps[0] > jumps[3] && jumps[1] > jumps[3] && jumps[2] > jumps[4]);
    }

    #[test]
    fn claude_never_steals_cursor_cat_does() {
        let steals = |id: &str| {
            let mut n = 0;
            for seed in 0..4 {
                let mut s = sim_as(prank_cfg(), 200 + seed, id);
                s.run(600.0, false);
                n += s.states.iter().filter(|st| matches!(st, State::StealCursor { .. })).count();
            }
            n
        };
        assert_eq!(steals("claude"), 0);
        assert!(steals("cat") > 0);
        // Claude brings error messages instead
        let mut s = sim_as(prank_cfg(), 7, "claude");
        s.run(600.0, false);
        assert!(s.has(|a| matches!(a, Action::SpawnError { .. })));
        let mut cfg = prank_cfg();
        cfg.chaos.errors = false;
        let mut s = sim_as(cfg, 7, "claude");
        s.run(600.0, false);
        assert!(!s.has(|a| matches!(a, Action::SpawnError { .. })));
    }

    #[test]
    fn nap_order_garfield_cat_rest() {
        let cfg = Config::default();
        let g = nap_share("garfield", &cfg);
        let c = nap_share("cat", &cfg);
        let rest = ["duck", "penguin", "frog", "alien", "claude", "crab", "slime"].map(|i| nap_share(i, &cfg));
        let max_rest = rest.iter().cloned().fold(0.0, f32::max);
        assert!(g > c && c > max_rest, "garfield {g}, cat {c}, rest {rest:?}");
        assert!(rest.iter().all(|r| *r > 0.0), "everyone naps sometimes: {rest:?}");
        // switch off: no naps at all
        let mut off = Config::default();
        off.behavior.naps = false;
        assert_eq!(nap_share("garfield", &off), 0.0);
    }

    #[test]
    fn personalities_off_all_alike() {
        let mut cfg = Config::default();
        cfg.behavior.personalities = false;
        cfg.behavior.species_actions = false;
        cfg.movement.jump = false;
        cfg.movement.climb = false;
        let mut a = sim_as(cfg.clone(), 9, "cat");
        let mut b = sim_as(cfg.clone(), 9, "penguin");
        a.run(900.0, false);
        b.run(900.0, false);
        assert_eq!(a.actions, b.actions);
        // and with personalities on they differ
        cfg.behavior.personalities = true;
        let mut a = sim_as(cfg.clone(), 9, "cat");
        let mut b = sim_as(cfg, 9, "penguin");
        a.run(900.0, false);
        b.run(900.0, false);
        assert_ne!(a.actions, b.actions);
    }

    fn window_world(dy: f32) -> Vec<Segment> {
        let mut w = world();
        let (x0, len, top) = (1000.0, 500.0, H - dy);
        w.push(Segment { id: 10, kind: SegKind::Floor, owner: Owner::Window(77), x: x0, y: top, len });
        w.push(Segment { id: 11, kind: SegKind::Wall, owner: Owner::Window(77), x: x0, y: top, len: dy });
        w.push(Segment { id: 12, kind: SegKind::Wall, owner: Owner::Window(77), x: x0 + len, y: top, len: dy });
        w
    }

    fn reaches_window(id: &str, dy: f32, cfg: &Config) -> bool {
        (0..4).any(|seed| {
            let mut s = sim_as(cfg.clone(), 300 + seed, id);
            s.segs = window_world(dy);
            s.pet.body.x = 960.0;
            for _ in 0..(300.0 * 30.0) as usize {
                s.frame(0.0, false, None, false, &[]);
                s.actions.clear();
                if matches!(s.pet.body.contact, Contact::Floor { seg: 10, .. }) {
                    return true;
                }
            }
            false
        })
    }

    #[test]
    fn jump_range_per_species() {
        let mut cfg = Config::default();
        cfg.weights = Weights { idle: 2, walk: 1, sit: 0, play: 0, chase: 0, prank: 0, watch: 0, nap: 0, jump: 6, special: 0 };
        cfg.movement.climb = false;
        assert!(reaches_window("cat", 60.0, &cfg));
        assert!(reaches_window("frog", 60.0, &cfg));
        assert!(!reaches_window("duck", 60.0, &cfg));
        assert!(!reaches_window("slime", 60.0, &cfg));
        assert!(!reaches_window("cat", 200.0, &cfg), "too high for a cat");
        cfg.movement.jump = false;
        assert!(!reaches_window("cat", 60.0, &cfg));
    }

    #[test]
    fn climbing_abilities() {
        let mut cfg = Config::default();
        cfg.weights = Weights { idle: 0, walk: 1, sit: 0, play: 0, chase: 0, prank: 0, watch: 0, nap: 0, jump: 0, special: 0 };
        cfg.movement.climb_chance = 1.0;
        cfg.movement.walk_speed = 200.0;
        let run = |id: &str| {
            let mut s = sim_as(cfg.clone(), 5, id);
            s.run(120.0, false);
            s
        };
        let duck = run("duck");
        assert!(!duck.visited(|st| matches!(st, State::Climb { .. })));
        let slime = run("slime");
        assert!(slime.visited(|st| *st == State::CeilingWalk));
        let cat = run("cat");
        assert!(cat.visited(|st| matches!(st, State::Climb { up: true })));
        assert!(!cat.visited(|st| *st == State::CeilingWalk));
    }

    #[test]
    fn frog_hops_instead_of_walking() {
        let mut cfg = Config::default();
        cfg.weights = Weights { idle: 0, walk: 1, sit: 0, play: 0, chase: 0, prank: 0, watch: 0, nap: 0, jump: 0, special: 0 };
        cfg.movement.climb = false;
        let mut s = sim_as(cfg, 4, "frog");
        s.run(30.0, false);
        assert!(s.has(|a| *a == Action::SetAnim(Anim::Hop)));
        assert!(!s.has(|a| *a == Action::SetAnim(Anim::Walk)));
    }

    #[test]
    fn species_actions_happen_and_switch_off() {
        let mut cfg = Config::default();
        cfg.weights = Weights { idle: 1, walk: 0, sit: 0, play: 0, chase: 0, prank: 0, watch: 0, nap: 0, jump: 0, special: 10 };
        let mut s = sim_as(cfg.clone(), 11, "cat");
        s.run(300.0, false);
        assert!(s.visited(|st| matches!(st, State::Act(Special::Groom | Special::Knead))));
        cfg.behavior.species_actions = false;
        let mut s = sim_as(cfg, 11, "cat");
        s.run(300.0, false);
        assert!(!s.visited(|st| matches!(st, State::Act(_))));
    }

    #[test]
    fn cat_goes_into_box() {
        let mut cfg = Config::default();
        cfg.weights = Weights { idle: 1, walk: 0, sit: 0, play: 0, chase: 0, prank: 0, watch: 0, nap: 0, jump: 0, special: 10 };
        let mut s = sim_as(cfg, 12, "garfield");
        s.spots.push(Spot { id: 5, kind: SpotKind::Box, x: 1300.0, y: H, seg: Some(1), busy: false });
        s.run(600.0, false);
        assert!(s.visited(|st| *st == State::Act(Special::Box)));
    }
}
