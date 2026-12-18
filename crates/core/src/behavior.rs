//! Behavior state machine per pet.
//!
//! Pro Frame: `Pet::update(&Input, &Config, &mut Rng, &mut Vec<Action>)`.
//! Inputs are plain data, outputs are actions for the platform.
//! The platform reads position/facing directly from `pet.body` / `pet.facing`.

use crate::collect::StatKind;
use crate::config::Config;
use crate::physics::{self, Body, Contact, Owner, PhysParams, SegKind, Segment, StepEvent};
use crate::rng::Rng;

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
    OpenMenu { x: f32, y: f32 },
    /// Pass on to `SaveState::record`.
    Stat(StatKind),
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
    /// Toy taken away.
    ToyTaken,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearby {
    pub id: u32,
    pub x: f32,
    pub y: f32,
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
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Idle,
    Walk,
    Sit,
    /// Sits with its back to the user on a window edge/taskbar and looks at the screen.
    Watch,
    Sleep,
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
}

/// Self-play variants with their duration range in seconds. Sneezing is a short one-shot.
const PASTIMES: [(State, f32, f32); 5] = [
    (State::Play, 4.0, 8.0),
    (State::Read, 6.0, 14.0),
    (State::Bounce, 3.0, 6.0),
    (State::Juggle, 3.0, 6.0),
    (State::Sneeze, 1.6, 1.6),
];
/// Relative weights of `PASTIMES` (sneezing is rarer).
const PASTIME_WEIGHTS: [u32; 5] = [3, 3, 2, 2, 1];

impl State {
    /// Self-play: generic play or one of the pastimes.
    pub fn is_pastime(self) -> bool {
        matches!(self, State::Play | State::Read | State::Bounce | State::Juggle | State::Sneeze)
    }

    fn is_prank(self) -> bool {
        matches!(
            self,
            State::StealCursor { .. } | State::DragWindow { .. } | State::BringMeme | State::BringNote
        )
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
    timer: f32,
    pokes: f32,
    /// Remaining time of the click window (rapid clicks count together).
    poke_window: f32,
    since_prank: f32,
    typing_cd: f32,
    greet_cd: f32,
    sound_cd: f32,
    foot_acc: f32,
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
            timer: 0.0,
            pokes: 0.0,
            poke_window: 0.0,
            since_prank: 0.0,
            typing_cd: 0.0,
            greet_cd: 0.0,
            sound_cd: 0.0,
            foot_acc: 0.0,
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

    pub fn update(&mut self, inp: &Input, cfg: &Config, rng: &mut Rng, out: &mut Vec<Action>) {
        // Timers may take large steps (the platform rarely wakes up when idle);
        // physics limits its own step to 0.1 s.
        let dt = inp.dt.clamp(0.0, 5.0);
        let pp = Pet::phys_params(cfg);
        self.timer -= dt;
        self.anim_time += dt;
        self.since_prank += dt;
        self.typing_cd -= dt;
        self.greet_cd -= dt;
        self.sound_cd -= dt;
        self.poke_window -= dt;
        if self.poke_window <= 0.0 {
            self.pokes = (self.pokes - dt * 0.5).max(0.0);
        }

        if let Some(ev) = inp.mouse {
            self.on_mouse(ev, inp, cfg, &pp, out);
        }
        if self.state != State::Held {
            self.triggers(inp, cfg, out);
            self.think(inp, cfg, rng, out);
            let x0 = self.body.x;
            let ev = self.body.step(dt, inp.segments, &pp);
            self.on_step(ev, inp, cfg, &pp, rng, out);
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

    fn speed(&self, cfg: &Config) -> f32 {
        cfg.movement.walk_speed * cfg.scale * self.speed_mul
    }

    fn on_mouse(&mut self, ev: MouseEvent, inp: &Input, cfg: &Config, pp: &PhysParams, out: &mut Vec<Action>) {
        let m = &cfg.mouse;
        match ev {
            MouseEvent::GrabStart if m.drag_throw => {
                self.body.grab();
                self.set(State::Held, f32::MAX);
            }
            MouseEvent::GrabStart => self.poke(inp, cfg, out),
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
            MouseEvent::Click => self.click(inp, cfg, out),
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

    /// Click on the pet: counts clicks within a window of `POKE_WINDOW` seconds. Few clicks =
    /// petting (if enabled), annoyed from 3 rapid clicks, bites from `bite_after_pokes`.
    fn click(&mut self, inp: &Input, cfg: &Config, out: &mut Vec<Action>) {
        if self.state == State::Held {
            return;
        }
        if self.poke_window <= 0.0 {
            self.pokes = 0.0;
            self.poke_window = POKE_WINDOW;
        }
        self.pokes += 1.0;
        let n = self.pokes.round() as u32;
        if cfg.mouse.bite && n >= cfg.mouse.bite_after_pokes {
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
        } else if self.state == State::Sleep {
            self.set(State::Idle, 1.0);
        }
    }

    fn poke(&mut self, inp: &Input, cfg: &Config, out: &mut Vec<Action>) {
        if self.state == State::Held {
            return;
        }
        self.pokes += 1.0;
        if cfg.mouse.bite && self.pokes.round() >= cfg.mouse.bite_after_pokes as f32 {
            self.pokes = 0.0;
            self.set(State::Bite, 1.0);
            out.push(Action::Stat(StatKind::Bitten));
            self.sound_cd = 0.0;
            self.sound(SoundEvent::Bite, inp, cfg, out);
        } else if self.pokes >= 2.0 {
            self.set(State::Annoyed, 0.8);
            self.sound(SoundEvent::Angry, inp, cfg, out);
        } else if self.state == State::Sleep {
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
    fn think(&mut self, inp: &Input, cfg: &Config, rng: &mut Rng, out: &mut Vec<Action>) {
        let speed = self.speed(cfg);
        let s = cfg.scale;
        if self.body.in_air() {
            if self.state != State::Fall {
                self.set(State::Fall, 0.0);
            }
            return;
        }
        let (mut vx, mut vy) = (0.0, 0.0);
        match self.state {
            State::Walk if cfg.movement.walk => vx = self.facing as f32 * speed,
            State::Walk => self.timer = 0.0,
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
            State::BringMeme | State::BringNote => vx = self.facing as f32 * speed,
            _ => {}
        }
        if !cfg.movement.walk && matches!(self.body.contact, Contact::Floor { .. }) {
            vx = 0.0;
        }
        self.body.vx = vx;
        self.body.vy = vy;

        if self.timer <= 0.0 {
            self.timer_done(inp, cfg, rng, out);
        }
    }

    fn timer_done(&mut self, inp: &Input, cfg: &Config, rng: &mut Rng, out: &mut Vec<Action>) {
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
            State::DragWindow { .. } => out.push(Action::Stat(StatKind::Prank)),
            _ => {}
        }
        match self.body.contact {
            Contact::Wall { .. } => {
                if matches!(self.state, State::Climb { up: false }) {
                    self.timer = 2.0;
                } else if cfg.movement.gravity {
                    self.body.detach();
                    self.set(State::Fall, 0.0);
                } else {
                    self.set(State::Climb { up: false }, 10.0);
                }
            }
            Contact::Ceiling { .. } => {
                if cfg.movement.gravity && self.state == State::CeilingWalk {
                    self.body.detach();
                    self.set(State::Fall, 0.0);
                } else {
                    self.set(State::CeilingWalk, rng.range_f32(3.0, 8.0));
                }
            }
            _ => self.choose_next(inp, cfg, rng, out),
        }
    }

    /// Weighted random pick of the next self-action, respecting the switches.
    fn choose_next(&mut self, inp: &Input, cfg: &Config, rng: &mut Rng, out: &mut Vec<Action>) {
        let w = &cfg.weights;
        let b = &cfg.behavior;
        let pranks = self.available_pranks(inp, cfg);
        let prank_ok = !inp.focus && !pranks.is_empty() && self.since_prank >= cfg.chaos.prank_cooldown_secs;
        let weights = [
            w.idle,
            if cfg.movement.walk { w.walk } else { 0 },
            if b.self_play { w.sit } else { 0 },
            if b.self_play { w.play } else { 0 },
            if b.chase_cursor && !inp.focus && cfg.movement.walk { w.chase } else { 0 },
            if prank_ok { w.prank } else { 0 },
            if b.self_play && self.on_window_or_taskbar(inp) { w.watch } else { 0 },
        ];
        match rng.weighted(&weights) {
            Some(1) => {
                if rng.chance(0.5) {
                    self.facing = -self.facing;
                }
                self.set(State::Walk, rng.range_f32(3.0, 8.0));
            }
            Some(2) => self.set(State::Sit, rng.range_f32(4.0, 10.0)),
            Some(3) => {
                let (st, lo, hi) = PASTIMES[rng.weighted(&PASTIME_WEIGHTS).unwrap_or(0)];
                self.set(st, if hi > lo { rng.range_f32(lo, hi) } else { lo });
            }
            Some(4) => self.set(State::Chase, rng.range_f32(4.0, 7.0)),
            Some(6) => self.set(State::Watch, rng.range_f32(6.0, 15.0)),
            Some(5) => {
                self.since_prank = 0.0;
                let p = pranks[rng.below(pranks.len())];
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
            _ => {
                self.set(State::Idle, rng.range_f32(2.0, 5.0));
                if rng.chance(0.15) {
                    self.sound(SoundEvent::Idle, inp, cfg, out);
                }
            }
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

    fn available_pranks(&self, inp: &Input, cfg: &Config) -> Vec<State> {
        let c = &cfg.chaos;
        let mut v = Vec::with_capacity(4);
        if !cfg.movement.walk {
            return v;
        }
        if c.memes {
            v.push(State::BringMeme);
        }
        if c.notes {
            v.push(State::BringNote);
        }
        if cfg.mouse.steal_cursor {
            v.push(State::StealCursor { carrying: false });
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
                v.push(State::DragWindow { window: *h });
            }
        }
        v
    }

    fn on_step(&mut self, ev: StepEvent, inp: &Input, cfg: &Config, pp: &PhysParams, rng: &mut Rng, out: &mut Vec<Action>) {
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
                        && self.state == State::Walk
                        && rng.chance(cfg.movement.climb_chance);
                    let wall = if climb { physics::wall_up_from(segs, self.body.x, self.body.y, pp) } else { None };
                    match wall {
                        Some(w) => {
                            self.body.attach(&w, dir);
                            self.set(State::Climb { up: true }, rng.range_f32(3.0, 8.0));
                        }
                        None if matches!(self.state, State::DragWindow { .. }) => self.set(State::Idle, 1.0),
                        None => self.facing = -dir,
                    }
                }
                Contact::Wall { .. } if dir < 0 => {
                    // reached the top
                    let wall = segs.iter().find(|s| Some(s.id) == self.body.contact_seg()).copied();
                    match wall.and_then(|w| physics::top_of_wall(segs, &w, cfg.movement.ceiling, pp)) {
                        Some(t) => {
                            self.body.attach(&t, 0);
                            self.facing = if t.x + t.len * 0.5 > self.body.x { 1 } else { -1 };
                            if t.kind == SegKind::Ceiling {
                                self.set(State::CeilingWalk, rng.range_f32(3.0, 8.0));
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
                    Some(w) if cfg.movement.climb => {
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

    /// May the pet currently leave footprints/particles (switch on, no focus, walking on the floor)?
    /// The platform queries this for contact frames.
    pub fn prints_allowed(&self, cfg: &Config, focus: bool) -> bool {
        cfg.chaos.footprints && !focus && self.body.on_ground() && self.state != State::Held && self.body.vx != 0.0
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
        let a = match self.state {
            State::Idle => Anim::Idle,
            State::Walk => Anim::Walk,
            State::Sit => Anim::Sit,
            State::Watch => Anim::Watch,
            State::Sleep => Anim::Sleep,
            State::Climb { .. } => Anim::Climb,
            State::CeilingWalk => Anim::Ceiling,
            State::Fall if self.body.vx == 0.0 && self.body.vy == 0.0 => Anim::Idle,
            State::Fall => Anim::Fall,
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
            State::StealCursor { carrying: true } | State::DragWindow { .. } | State::BringMeme | State::BringNote => {
                Anim::Carry
            }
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
    }

    impl Sim {
        fn new(cfg: Config, seed: u64) -> Sim {
            Sim { pet: Pet::new(1, 900.0, H - 200.0, 1.0), rng: Rng::new(seed), cfg, segs: world(), actions: Vec::new(), states: Vec::new() }
        }

        fn frame(&mut self, idle: f32, typing: bool, mouse: Option<MouseEvent>, focus: bool, nearby: &[Nearby]) {
            let inp = Input { dt: 1.0 / 30.0, idle_secs: idle, typing, cursor: [100.0, H - 20.0], mouse, nearby, focus, segments: &self.segs };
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
        cfg.weights = Weights { idle: 0, walk: 1, sit: 0, play: 0, chase: 0, prank: 0, watch: 0 };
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
        cfg.weights = Weights { idle: 0, walk: 1, sit: 0, play: 0, chase: 0, prank: 0, watch: 0 };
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
    fn bites_after_pokes() {        let mut s = Sim::new(Config::default(), 8);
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
        cfg.weights = Weights { idle: 0, walk: 0, sit: 0, play: 1, chase: 0, prank: 0, watch: 0 };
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
        cfg.weights = Weights { idle: 0, walk: 0, sit: 0, play: 1, chase: 0, prank: 0, watch: 0 };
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
        cfg.weights = Weights { idle: 1, walk: 0, sit: 0, play: 100, chase: 0, prank: 0, watch: 0 };
        cfg.behavior.self_play = false;
        let mut s = Sim::new(cfg, 22);
        s.run(600.0, false);
        assert!(!s.visited(|st| st.is_pastime()));
        assert!(!s.has(|a| matches!(a, Action::SetAnim(Anim::Play | Anim::Read | Anim::Bounce | Anim::Juggle | Anim::Sneeze))));
    }

    fn prank_cfg() -> Config {
        let mut cfg = Config::default();
        cfg.weights = Weights { idle: 1, walk: 0, sit: 0, play: 0, chase: 0, prank: 100, watch: 0 };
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
            Action::SpawnMeme { .. } | Action::SpawnNote { .. } | Action::SetCursor { .. } | Action::MoveWindow { .. } | Action::Footprint { .. } | Action::Land { .. } | Action::Sound(_)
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
        let near = [Nearby { id: 2, x: s.pet.body.x + 20.0, y: s.pet.body.y }];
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
        cfg.weights = Weights { idle: 1, walk: 0, sit: 0, play: 0, chase: 0, prank: 0, watch: 100 };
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
}
