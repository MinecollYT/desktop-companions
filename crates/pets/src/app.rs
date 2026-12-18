//! State of the pet process: pets, popups, scheduling, config/save, actions.
//!
//! Scheduling (all timers on the invisible main window):
//! - T_TICK: 33 ms while something moves; otherwise less often (next animation frame,
//!   at most every 500 ms for input/Esc detection).
//! - T_POP: speech bubble end.
//! - T_FX: footprints/particles (`fx`): 30 fps while particles fly, otherwise 5 Hz, off without effects.
//! - T_SCHED: one-shot until the next alarm/reminder/gift/focus end.
//! - T_SAVE: delayed save of the game state. T_RELOAD: reload config after a file event.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::process::{Child, Command};
use std::rc::Rc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use companion_core::behavior::State;
use companion_core::mods::{AnimDef, Slot, View};
use companion_core::{
    Action, Anim, AnimalDef, Catalog, ParticleKind, Persona, Special, Spot, SpotKind, Rarity, Config, Contact, FootMode, ItemKind, Owner, SegKind, FocusTimer, I18n, Input, Lang, MouseEvent, Nearby, Pet, Rng, SaveState,
    Recolor, Segment, SoundEvent, StatKind, paths, timers,
};
use companion_core::config::PetConfig;
use desktop::{EscHold, Fullscreen, InputWatcher, Monitor, SurfaceWatcher, WindowId};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::fx::{self, Fx, FootFx, PartSpec, StepArgs};
use crate::gfx::{self, Image, Layer, Sheet};
use crate::layered::{Layered, TextBox, wide};
use crate::sound::Player;
use crate::text::{mmss, tr};
use crate::update::{self, Updater};
use crate::notice::{self, Icon, Notice, Tone};
use crate::{assets, bubble, errwin, world};

pub const T_TICK: usize = 1;
pub const T_POP: usize = 2;
pub const T_SCHED: usize = 3;
pub const T_SAVE: usize = 4;
pub const T_RELOAD: usize = 5;
pub const T_FX: usize = 6;
pub const WM_TRAY: u32 = WM_APP + 1;

const ACTIVE_MS: u32 = 33;
const STILL_MS: u32 = 500;
const AUTOSTART_NAME: &str = "DesktopCompanions";

pub fn unix_now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

struct Drag {
    /// Cursor minus foot point when grabbing.
    off: (i32, i32),
    start: (i32, i32),
    moved: bool,
}

/// Accessory with an image per view (front, side, back). `None` = invisible in that view.
/// Image, pivot, behind the pet.
type ViewImg = Option<(Rc<Image>, [i32; 2], bool)>;

struct ItemLayer {
    slot: Slot,
    views: [ViewImg; 3],
}

fn view_index(v: View) -> usize {
    match v {
        View::Front => 0,
        View::Side => 1,
        View::Back => 2,
    }
}

type DrawKey = (u32, u32, bool, bool, u32, u32);

pub struct PetRt {
    pub pet: Pet,
    pub animal: String,
    sheet: Rc<Sheet>,
    layers: Vec<ItemLayer>,
    layers_ver: u32,
    pub win: Layered,
    canvas: Image,
    drawn: Option<DrawKey>,
    scale: u32,
    mouse: VecDeque<MouseEvent>,
    drag: Option<Drag>,
    hidden: bool,
    move_acc: f32,
    last_tile: Option<(i32, i32)>,
    /// Footprint set of the species.
    foot: Rc<FootFx>,
    /// 0 = left, 1 = right foot next.
    foot_side: u8,
    foot_var: usize,
    trail_var: usize,
    /// Last seen animation frame (to detect contact frames).
    last_frame: Option<(Anim, u32)>,
    /// Own RNG per pet (decisions not in lockstep).
    rng: Rng,
    /// Own speed deviation (+-8 %).
    speed_jit: f32,
    /// Random animation phase, new on every animation change.
    phase: f32,
    phase_anim: companion_core::Anim,
    last_state: Option<State>,
    /// Typing arrives slightly delayed per pet (not all in the same frame).
    typing_at: Option<Instant>,
    /// Last own update (resting pets are not computed every tick).
    last_tick: Instant,
    /// A resting pet is only computed again from here on (next frame/decision, max 500 ms).
    due: Instant,
    /// Visible pixels of the last composed frame in the canvas (l, t, r, b), for speech bubbles.
    bbox: Option<(u32, u32, u32, u32)>,
}

impl PetRt {
    /// Animation time with own phase (loops only, so one-shot animations start at the beginning).
    fn anim_t(&self, looped: bool) -> f32 {
        // hopping moves in step with its animation (core), so no random phase there
        if looped && self.pet.anim != Anim::Hop { self.pet.anim_time + self.phase } else { self.pet.anim_time }
    }
}

/// Decor/toy on the desktop (from SaveState.decor), placeable by dragging.
struct Deco {
    item: String,
    toy: bool,
    img: Rc<Image>,
    win: Layered,
    /// Foot point (bottom center).
    x: f32,
    y: f32,
    scale: u32,
    drag: Option<(i32, i32)>,
    /// A pet is playing with it right now.
    played: bool,
    /// Swatted off its edge: (vx, vy, segment it still slides on) until it lands.
    fall: Option<(f32, f32, Option<u64>)>,
    /// Hidden while a pet sits in it (box; the pet sprite draws the box itself).
    hidden: bool,
}

/// Spot IDs of decor items (popups use their window handle).
const DECO_SPOT: u64 = 1 << 62;

/// A drop falling from the ceiling (slime), lands with the pet's particles.
struct Faller {
    win: Layered,
    x: f32,
    y: f32,
    vy: f32,
    s: u32,
    foot: Rc<FootFx>,
}

enum PopKind {
    Bubble { until: f64 },
    Note,
    Meme,
    Gift,
    /// Claude's fake error message (click closes).
    Error,
}

struct Popup {
    win: Layered,
    kind: PopKind,
    /// Pulled away by a tractor beam towards this pet.
    pull: Option<u32>,
    /// Speech bubble that sticks to its pet.
    bub: Option<Box<BubbleRt>>,
}

/// Speech bubble: rendered body (without tail), redrawn only when the tail moves or the scale changes.
struct BubbleRt {
    /// Pet ID (`None` = screen center).
    pet: Option<u32>,
    notice: Notice,
    scale: u32,
    body: Image,
    /// Last drawn tail (side, offset).
    drawn: Option<(bubble::Side, i32)>,
}

#[derive(Clone, Debug)]
pub enum Cmd {
    Stroke(u32),
    Feed(u32, String),
    ToggleAcc(u32, String),
    OpenGift,
    FocusStart,
    FocusStop,
    ToggleMute,
    TogglePause,
    AddPet(String),
    RemovePet(u32),
    Settings,
    /// Install the update the check found (see `update`).
    Update,
    Quit,
}

pub enum MenuReq {
    Tray,
    Pet(u32, i32, i32),
}

pub struct App {
    pub main: HWND,
    class: Vec<u16>,
    cfg_path: PathBuf,
    save_path: PathBuf,
    pub cfg: Config,
    cfg_text: String,
    cfgs: Vec<Config>,
    catalog: Catalog,
    i18n: I18n,
    lang: Lang,
    save: SaveState,
    save_text: String,
    rng: Rng,
    pub pets: Vec<PetRt>,
    next_id: u32,
    sheets: HashMap<String, Rc<Sheet>>,
    items: HashMap<String, Option<Rc<Image>>>,
    monitors: Vec<Monitor>,
    segs: Vec<Segment>,
    surf_dirty: bool,
    watcher: SurfaceWatcher,
    input: InputWatcher,
    esc: EscHold,
    fullscreen: Fullscreen,
    last_update: Instant,
    tick_ms: u32,
    pop_ms: u32,
    paused: bool,
    focus: FocusTimer,
    popups: Vec<Popup>,
    fx: Fx,
    fx_ms: u32,
    foots: HashMap<String, Rc<FootFx>>,
    decos: Vec<Deco>,
    sound: Player,
    actions: Vec<Action>,
    pending: Vec<(u32, Action)>,
    nearby: Vec<Nearby>,
    /// Decor and popups the pets can use (rebuilt per tick, no allocation after warm-up).
    spots: Vec<Spot>,
    fallers: Vec<Faller>,
    extras_t: Instant,
    tray: NOTIFYICONDATAW,
    pub taskbar_created: u32,
    settings: Option<Child>,
    pub menu_cmds: Vec<Cmd>,
    pub menu_req: Option<MenuReq>,
    /// State change log (only with DESKTOP_COMPANIONS_LOG=1), for tests.
    state_log: Option<std::fs::File>,
    started: Instant,
    prof: Option<Prof>,
    /// Window moves collected during one tick (BeginDeferWindowPos), null = immediate.
    defer: *mut core::ffi::c_void,
    pub upd: Updater,
    /// Scratch list for bubble layout (no allocation per tick).
    bub_taken: Vec<desktop::Rect>,
    /// Test aid (DESKTOP_COMPANIONS_BUBBLES=<secs>): every pet talks once shortly after the start.
    demo_bubbles: Option<f64>,
}

/// Timing per phase (only with DESKTOP_COMPANIONS_PROF=1), one line in prof.log every 10 s.
#[derive(Default)]
struct Prof {
    ticks: u64,
    total: f64,
    max: f64,
    behavior: f64,
    render: f64,
    composed: u64,
    fx: f64,
    scan: f64,
    since: Option<Instant>,
    file: Option<std::fs::File>,
}

impl Prof {
    fn dump(&mut self, pets: usize) {
        use std::io::Write;
        let since = *self.since.get_or_insert_with(Instant::now);
        if since.elapsed().as_secs_f64() < 10.0 || self.ticks == 0 {
            return;
        }
        let n = self.ticks as f64;
        let secs = since.elapsed().as_secs_f64();
        if let Some(f) = &mut self.file {
            let _ = writeln!(
                f,
                "pets={pets} ticks/s={:.1} tick_avg_us={:.0} tick_max_us={:.0} behavior_us={:.0} render_us={:.0} composes/s={:.0} fx_us={:.0} scan_us={:.0} busy%={:.2}",
                n / secs,
                self.total / n * 1e6,
                self.max * 1e6,
                self.behavior / n * 1e6,
                self.render / n * 1e6,
                self.composed as f64 / secs,
                self.fx / n * 1e6,
                self.scan / n * 1e6,
                self.total / secs * 100.0
            );
        }
        let file = self.file.take();
        *self = Prof { file, since: Some(Instant::now()), ..Prof::default() };
    }
}

fn is_moving_state(s: State) -> bool {
    matches!(
        s,
        State::Walk
            | State::Chase
            | State::Climb { .. }
            | State::CeilingWalk
            | State::StealCursor { .. }
            | State::DragWindow { .. }
            | State::BringMeme
            | State::BringNote
            | State::Held
            | State::BringError
            | State::GoTo { .. }
            | State::Follow { .. }
            | State::Slide
            | State::Shell
            | State::Jump
    )
}

/// Effective pixel factor on a monitor (config size times DPI, integer).
fn eff_scale(cfg: &Config, dpi: u32) -> u32 {
    ((cfg.scale * dpi as f32 / 96.0).round() as u32).clamp(1, 32)
}

/// Timing data of an animation (without anchors; copy without allocation in the frame path).
#[derive(Clone, Copy)]
struct AnimInfo {
    frames: u32,
    fps: f32,
    looped: bool,
}

impl AnimInfo {
    fn frame_at(&self, t: f32) -> u32 {
        let n = self.frames.max(1);
        let f = (t.max(0.0) * self.fps.max(0.0)) as u32;
        if self.looped { f % n } else { f.min(n - 1) }
    }
}

fn anim_frames(def: &AnimalDef, sheet: &Sheet, anim: &str) -> (u32, AnimInfo) {
    let (row, frames, fps, looped) = match def.anim(anim) {
        Some(a) => (a.row, a.frames, a.fps, a.looped),
        None => {
            let d = AnimDef::default();
            (d.row, d.frames, d.fps, d.looped)
        }
    };
    let (row, frames) = sheet.frames_in(row, frames);
    (row, AnimInfo { frames, fps, looped })
}

impl App {
    pub fn new(main: HWND, class: Vec<u16>) -> App {
        let cfg_path = paths::config_file();
        let save_path = paths::save_file();
        let _ = std::fs::create_dir_all(paths::app_dir());
        let cfg_text = std::fs::read_to_string(&cfg_path).unwrap_or_default();
        let cfg = Config::from_toml(&cfg_text).unwrap_or_default();
        let lang = Lang::from_code(&cfg.language);
        let mods = paths::mods_dir();
        let (catalog, _) = Catalog::load(Some(&mods));
        let (i18n, _) = I18n::load(lang, Some(&mods));
        let save_text = std::fs::read_to_string(&save_path).unwrap_or_default();
        let save: SaveState = toml_load_save(&save_path);
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        let mut tray: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        tray.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        tray.hWnd = main;
        tray.uID = 1;
        tray.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        tray.uCallbackMessage = WM_TRAY;
        for (d, c) in tray.szTip.iter_mut().zip("Desktop Companions".encode_utf16()) {
            *d = c;
        }
        let mut app = App {
            main,
            class,
            cfg_path,
            save_path,
            cfg: Config::default(),
            cfg_text: String::new(),
            cfgs: Vec::new(),
            catalog,
            i18n,
            lang,
            save,
            save_text,
            rng: Rng::new(seed),
            pets: Vec::new(),
            next_id: 1,
            sheets: HashMap::new(),
            items: HashMap::new(),
            monitors: Vec::new(),
            segs: Vec::new(),
            surf_dirty: true,
            watcher: SurfaceWatcher::install(),
            input: InputWatcher::new(),
            esc: EscHold::new(),
            fullscreen: Fullscreen::default(),
            last_update: Instant::now(),
            tick_ms: 0,
            pop_ms: 0,
            paused: false,
            focus: FocusTimer::default(),
            popups: Vec::new(),
            bub_taken: Vec::new(),
            demo_bubbles: std::env::var("DESKTOP_COMPANIONS_BUBBLES").ok().and_then(|v| v.parse().ok()),
            fx: Fx::new(seed ^ 0xF00D),
            fx_ms: 0,
            foots: HashMap::new(),
            decos: Vec::new(),
            sound: Player::default(),
            actions: Vec::with_capacity(16),
            pending: Vec::with_capacity(16),
            nearby: Vec::with_capacity(8),
            spots: Vec::with_capacity(16),
            fallers: Vec::new(),
            extras_t: Instant::now(),
            tray,
            taskbar_created: unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) },
            settings: None,
            menu_cmds: Vec::new(),
            menu_req: None,
            state_log: std::env::var_os("DESKTOP_COMPANIONS_LOG")
                .and_then(|_| std::fs::File::create(paths::app_dir().join("states.log")).ok()),
            started: Instant::now(),
            prof: std::env::var_os("DESKTOP_COMPANIONS_PROF")
                .and_then(|_| std::fs::File::create(paths::app_dir().join("prof.log")).ok())
                .map(|f| Prof { file: Some(f), ..Prof::default() }),
            defer: std::ptr::null_mut(),
            upd: Updater::default(),
        };
        app.refresh_monitors_raw(&cfg);
        app.apply_config(cfg, cfg_text, true);
        app.add_tray();
        unsafe { SetTimer(main, update::T_UPDATE, update::FIRST_DELAY_MS, None) };
        app
    }

    // ------------------------------------------------------------------ Config

    fn refresh_monitors_raw(&mut self, cfg: &Config) {
        self.monitors = desktop::monitors();
        if !cfg.multi_monitor {
            world::filter_primary(&mut self.monitors);
        }
        self.surf_dirty = true;
    }

    pub fn refresh_monitors(&mut self) {
        let cfg = self.cfg.clone();
        self.refresh_monitors_raw(&cfg);
        for p in &mut self.pets {
            p.drawn = None;
        }
        self.wake();
    }

    /// Apply a new config: language, catalog, reconcile pets, autostart.
    fn apply_config(&mut self, cfg: Config, text: String, first: bool) {
        let lang = Lang::from_code(&cfg.language);
        let mods = paths::mods_dir();
        if !first {
            let (c, _) = Catalog::load(Some(&mods));
            self.catalog = c;
            if lang != self.lang {
                self.i18n = I18n::load(lang, Some(&mods)).0;
            }
            self.sheets.clear();
            self.items.clear();
            self.foots.clear();
        }
        self.lang = lang;
        let mm_changed = cfg.multi_monitor != self.cfg.multi_monitor;
        self.cfg = cfg;
        self.cfg_text = text;
        self.cfgs.clear();
        self.fx.fade_secs = self.cfg.chaos.footprint_fade_secs;
        if !self.cfg.chaos.footprints {
            self.fx.clear();
        }
        if mm_changed && !first {
            let c = self.cfg.clone();
            self.refresh_monitors_raw(&c);
        }
        self.sync_autostart();
        self.sync_focus();
        self.reconcile_pets();
        self.update_tray_icon();
        let now = unix_now();
        timers::due_reminders(&mut self.cfg.reminders, now);
        self.surf_dirty = true;
        self.wake();
        self.reschedule();
    }

    fn sync_autostart(&self) {
        let have = desktop::autostart_command(AUTOSTART_NAME);
        if self.cfg.autostart {
            if let Some(cmd) = desktop::current_exe_command()
                && have.as_deref() != Some(cmd.as_str())
            {
                let _ = desktop::set_autostart(AUTOSTART_NAME, &cmd);
            }
        } else if have.is_some() {
            let _ = desktop::remove_autostart(AUTOSTART_NAME);
        }
    }

    /// After a file event: reload if config or save state really changed.
    pub fn reload_files(&mut self) {
        if let Ok(text) = std::fs::read_to_string(&self.cfg_path)
            && text != self.cfg_text
        {
            match Config::from_toml(&text) {
                Ok(c) => self.apply_config(c, text, false),
                Err(_) => self.cfg_text = text, // half written/broken: keep the old config
            }
        }
        if let Ok(text) = std::fs::read_to_string(&self.save_path)
            && text != self.save_text
            && let Ok(s) = SaveState::load(&self.save_path)
        {
            // e.g. purchase in the settings
            self.save = s;
            self.save_text = text;
            self.reconcile_pets();
            self.reschedule();
        }
    }

    /// Read the config fresh from disk, apply only our own part (`f(fresh, own)`),
    /// write atomically (core: tmp + rename). This way the pet process does not overwrite
    /// changes made by the settings.
    fn save_config(&mut self, f: impl FnOnce(&mut Config, &Config)) {
        let mut fresh = Config::load(&self.cfg_path).unwrap_or_else(|_| self.cfg.clone());
        f(&mut fresh, &self.cfg);
        if fresh.save(&self.cfg_path).is_ok() {
            self.cfg_text = std::fs::read_to_string(&self.cfg_path).unwrap_or_default();
        }
        // keep runtime values of the reminders
        let old = std::mem::take(&mut self.cfg.reminders);
        self.cfg = fresh;
        self.cfgs.clear();
        if self.cfg.reminders.len() == old.len() {
            for (n, o) in self.cfg.reminders.iter_mut().zip(old) {
                n.next_at = o.next_at;
            }
        }
    }

    /// Take over focus mode from `cfg.focus.until_unix` (set by the settings or the menu).
    fn sync_focus(&mut self) {
        let now = unix_now();
        match self.cfg.focus.until_unix {
            Some(t) if t as f64 > now => self.focus.start(now, ((t as f64 - now) / 60.0) as f32),
            _ => self.focus.stop(),
        }
    }

    fn set_focus(&mut self, until: Option<i64>) {
        self.cfg.focus.until_unix = until;
        self.save_config(|c, me| c.focus.until_unix = me.focus.until_unix);
        self.sync_focus();
        self.reschedule();
    }

    pub fn save_now(&mut self) {
        unsafe { KillTimer(self.main, T_SAVE) };
        if self.save.save(&self.save_path).is_ok() {
            self.save_text = std::fs::read_to_string(&self.save_path).unwrap_or_default();
        }
    }

    fn save_later(&self) {
        unsafe { SetTimer(self.main, T_SAVE, 3000, None) };
    }

    fn cfg_for(cfgs: &mut Vec<Config>, base: &Config, s: u32) -> usize {
        if let Some(i) = cfgs.iter().position(|c| c.scale == s as f32) {
            return i;
        }
        let mut c = base.clone();
        c.scale = s as f32;
        cfgs.push(c);
        cfgs.len() - 1
    }

    // ------------------------------------------------------------------ Pets

    fn sheet_for(&mut self, animal: &str) -> (Rc<Sheet>, String) {
        let id = if self.catalog.animal(animal).is_some() { animal.to_string() } else { self.catalog.animals.first().map(|a| a.id.clone()).unwrap_or_default() };
        if let Some(s) = self.sheets.get(&id) {
            return (s.clone(), id);
        }
        let s = Rc::new(match self.catalog.animal(&id) {
            Some(def) => assets::animal_sheet(def),
            None => assets::animal_sheet(&AnimalDef { id: "duck".into(), ..Default::default() }),
        });
        self.sheets.insert(id.clone(), s.clone());
        (s, id)
    }

    fn image(&mut self, base: Option<&std::path::Path>, path: &str) -> Option<Rc<Image>> {
        let key = format!("{}|{path}", base.map_or(String::new(), |b| b.display().to_string()));
        self.items.entry(key).or_insert_with(|| assets::load(base, path).and_then(|b| Image::from_png(&b)).map(Rc::new)).clone()
    }

    fn layers_for(&mut self, accessories: &[String]) -> Vec<ItemLayer> {
        let mut v = Vec::new();
        for id in accessories {
            let Some(it) = self.catalog.item(id).cloned() else { continue };
            let Some(slot) = it.slot else { continue };
            let mut views: [ViewImg; 3] = [None, None, None];
            for view in [View::Front, View::Side, View::Back] {
                if let Some((path, pivot, behind)) = it.view_sprite(view)
                    && let Some(img) = self.image(it.base_dir.as_deref(), path)
                {
                    views[view_index(view)] = Some((img, [pivot[0] as i32, pivot[1] as i32], behind));
                }
            }
            v.push(ItemLayer { slot, views });
        }
        v
    }

    fn spawn_pos(&self, i: usize, n: usize) -> (f32, f32) {
        let m = self.monitors.iter().find(|m| m.primary).or(self.monitors.first());
        let w = m.map_or(desktop::Rect::new(0, 0, 1920, 1040), |m| m.work);
        let x = w.left + (w.width() as usize * (i + 1) / (n + 1)) as i32;
        (x as f32, (w.top + w.height() / 3) as f32)
    }

    /// Color table of a pet: its variant (empty = original) plus its tint if color jitter is on.
    fn recolor_for(&self, id: &str, pc: &PetConfig) -> Recolor {
        let tint = self.cfg.color_jitter.then_some(pc.tint);
        self.catalog.animal(id).map(|a| Recolor::new(a, &pc.variant, tint)).unwrap_or_default()
    }

    /// Sheet in the pet's colors (palette swap once here, never in the frame path). Pets with the
    /// same colors share it; the frame data is shared with the species sheet anyway.
    fn pet_sheet(&mut self, id: &str, base: &Rc<Sheet>, rc: &Recolor) -> Rc<Sheet> {
        if rc.is_empty() {
            return base.clone();
        }
        let key = format!("{id}#{:x}", rc.key());
        if let Some(s) = self.sheets.get(&key) {
            return s.clone();
        }
        let s = Rc::new(base.recolored(rc));
        self.sheets.insert(key, s.clone());
        s
    }

    /// Footprint set of a species in the pet's colors (images, particles), resolved once per color table.
    fn foot_for(&mut self, id: &str, rc: &Recolor) -> Rc<FootFx> {
        let key = if rc.is_empty() { id.to_string() } else { format!("{id}#{:x}", rc.key()) };
        if let Some(f) = self.foots.get(&key) {
            return f.clone();
        }
        let def = self.catalog.animal(id).map(|a| (a.footprint.clone(), a.base_dir.clone()));
        let (fp, base) = def.unwrap_or_default();
        let mut sprites: Vec<Rc<Image>> = if rc.is_empty() {
            fp.sprites().iter().filter_map(|s| self.image(base.as_deref(), s)).collect()
        } else {
            fp.sprites()
                .iter()
                .filter_map(|s| assets::load(base.as_deref(), s).and_then(|b| Image::from_png_recolored(&b, rc)).map(Rc::new))
                .collect()
        };
        if sprites.is_empty()
            && let Some(img) = self.image(None, "items/footprint.png")
        {
            sprites.push(img);
        }
        let trail = fp.mode == FootMode::Trail;
        let drip = (trail && !fp.variants.is_empty())
            .then(|| sprites.iter().max_by_key(|i| i.h).map(|i| Rc::new(fx::drip_from(i))))
            .flatten();
        let parts = fp.particles.as_ref().map(|p| PartSpec { kind: p.kind, colors: fx::colors_recolored(&p.colors, rc), count: p.count });
        let f = Rc::new(FootFx { sprites, single: !fp.variants.is_empty(), trail, spacing: fp.spacing, parts, drip });
        self.foots.insert(key, f.clone());
        f
    }

    /// Reconcile running pets with `cfg.pets` (position stays if the pet stays the same).
    fn reconcile_pets(&mut self) {
        let want: Vec<_> = self.cfg.pets.clone();
        self.pets.truncate(want.len());
        for (i, pc) in want.iter().enumerate() {
            let (base, id) = self.sheet_for(&pc.animal);
            let rc = self.recolor_for(&id, pc);
            let sheet = self.pet_sheet(&id, &base, &rc);
            let layers = self.layers_for(&pc.accessories);
            let speed = self.catalog.animal(&id).map_or(1.0, |a| a.speed);
            let spacing = self.catalog.animal(&id).map_or(10.0, |a| a.footprint.spacing);
            let foot = self.foot_for(&id, &rc);
            let contacts = !foot.trail && self.catalog.animal(&id).is_some_and(|a| a.anims.get("walk").is_some_and(|w| !w.contact.is_empty()));
            let persona = self.catalog.animal(&id).map_or_else(Persona::default, |a| Persona::from_traits(&a.traits));
            if let Some(p) = self.pets.get_mut(i)
                && p.animal == id
            {
                p.pet.persona = persona;
                p.pet.foot_spacing = spacing;
                p.pet.foot_contacts = contacts;
                p.foot = foot;
                p.sheet = sheet;
                p.layers = layers;
                p.layers_ver += 1;
                p.pet.speed_mul = speed * p.speed_jit;
                p.drawn = None;
                continue;
            }
            let (x, y) = self.spawn_pos(i, want.len());
            // Own seed from start time, index and ID; staggered fall height = staggered start
            let seed = self.rng.next_u64() ^ ((i as u64 + 1) << 32) ^ self.next_id as u64;
            let mut prng = Rng::new(seed);
            let speed_jit = prng.range_f32(0.92, 1.08);
            let y = y - prng.range_f32(0.0, 450.0);
            let mut pet = Pet::new(self.next_id, x, y, speed * speed_jit);
            pet.foot_spacing = spacing;
            pet.foot_contacts = contacts;
            pet.persona = persona;
            pet.facing = if prng.chance(0.5) { 1 } else { -1 };
            let phase = prng.range_f32(0.0, 2.0);
            self.next_id += 1;
            let cs = gfx::canvas_size(sheet.fs);
            let rt = PetRt {
                pet,
                animal: id,
                win: Layered::new(&self.class, cs as i32, cs as i32, false),
                canvas: Image::new(cs, cs),
                sheet,
                layers,
                layers_ver: 0,
                drawn: None,
                scale: 1,
                mouse: VecDeque::new(),
                drag: None,
                hidden: false,
                move_acc: 0.0,
                last_tile: None,
                foot,
                foot_side: 0,
                foot_var: 0,
                trail_var: 1,
                last_frame: None,
                rng: prng,
                speed_jit,
                phase,
                phase_anim: companion_core::Anim::Idle,
                last_state: None,
                typing_at: None,
                last_tick: Instant::now(),
                due: Instant::now(),
                bbox: None,
            };
            if i < self.pets.len() {
                self.pets[i] = rt;
            } else {
                self.pets.push(rt);
            }
        }
        // drop color variants no pet uses any more (species sheets stay cached)
        self.sheets.retain(|k, v| !k.contains('#') || Rc::strong_count(v) > 1);
        self.foots.retain(|k, v| !k.contains('#') || Rc::strong_count(v) > 1);
        self.sync_decor();
        self.wake();
    }

    // ------------------------------------------------------------------ Decor/toys

    /// Bring owned toys/decor onto the desktop (new ones: onto the floor of the main monitor),
    /// Reconcile windows with `save.decor`.
    fn sync_decor(&mut self) {
        let mut changed = false;
        let owned: Vec<String> = self
            .catalog
            .items
            .iter()
            .filter(|it| matches!(it.kind, ItemKind::Toy | ItemKind::Decor) && self.save.owns(&it.id))
            .map(|it| it.id.clone())
            .collect();
        let before = self.save.decor.len();
        self.save.decor.retain(|d| owned.contains(&d.item));
        changed |= before != self.save.decor.len();
        for id in &owned {
            if !self.save.decor.iter().any(|d| &d.item == id) {
                let m = self.monitors.iter().find(|m| m.primary).or(self.monitors.first());
                let w = m.map_or(desktop::Rect::new(0, 0, 1920, 1040), |m| m.work);
                let x = w.left as f32 + self.rng.range_f32(0.15, 0.85) * w.width() as f32;
                self.save.decor.push(companion_core::collect::PlacedDecor { item: id.clone(), x, y: w.bottom as f32 });
                changed = true;
            }
        }
        if changed {
            self.save_later();
        }
        // rebuild windows when the list changed
        let same = self.decos.len() == self.save.decor.len()
            && self.decos.iter().zip(&self.save.decor).all(|(a, b)| a.item == b.item && a.x == b.x && a.y == b.y);
        if same {
            return;
        }
        self.decos.clear();
        let list = self.save.decor.clone();
        for d in list {
            let Some(it) = self.catalog.item(&d.item).cloned() else { continue };
            let Some(img) = self.image(it.base_dir.as_deref(), &it.sprite) else { continue };
            let win = Layered::new(&self.class, 1, 1, false);
            let mut deco = Deco { item: d.item, toy: it.kind == ItemKind::Toy, img, win, x: d.x, y: d.y, scale: 0, drag: None, played: false, fall: None, hidden: false };
            self.draw_deco(&mut deco, 0);
            self.decos.push(deco);
        }
    }

    fn draw_deco(&self, d: &mut Deco, lift: i32) {
        let s = world::monitor_at(&self.monitors, d.x as i32, d.y as i32 - 1).map_or(eff_scale(&self.cfg, 96), |m| eff_scale(&self.cfg, m.dpi));
        let (w, h) = (d.img.w as i32 * s as i32, d.img.h as i32 * s as i32);
        let empty = d.img.empty_rows_bottom(0, 0, d.img.w, d.img.h) as i32 * s as i32;
        let (x, y) = (d.x.round() as i32 - w / 2, d.y.round() as i32 - h + empty - lift);
        if s != d.scale {
            d.scale = s;
            d.win.resize(w, h);
            gfx::scale_into(&d.img, s, d.win.buf());
            d.win.present(x, y, 255);
        } else {
            d.win.move_to(x, y);
        }
    }

    pub fn deco_by_hwnd(&self, h: HWND) -> Option<usize> {
        self.decos.iter().position(|d| d.win.hwnd == h)
    }

    /// Dragging to place. Taking away a toy a pet is playing with = offended.
    pub fn deco_mouse(&mut self, i: usize, msg: u32) {
        let (cx, cy) = desktop::cursor_pos();
        match msg {
            WM_LBUTTONDOWN => {
                let d = &mut self.decos[i];
                unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::SetCapture(d.win.hwnd) };
                d.drag = Some((cx - d.x as i32, cy - d.y as i32));
                if d.toy {
                    let r = 60.0 * d.scale.max(1) as f32;
                    let (dx, dy) = (d.x, d.y);
                    for p in &mut self.pets {
                        if p.pet.state == State::Play && (p.pet.body.x - dx).abs() < r && (p.pet.body.y - dy).abs() < r {
                            p.mouse.push_back(MouseEvent::ToyTaken);
                        }
                    }
                    self.wake();
                }
            }
            WM_MOUSEMOVE => {
                if let Some(off) = self.decos[i].drag {
                    let mut deco = self.decos.remove(i);
                    deco.x = (cx - off.0) as f32;
                    deco.y = (cy - off.1) as f32;
                    self.draw_deco(&mut deco, 0);
                    self.decos.insert(i, deco);
                }
            }
            WM_LBUTTONUP | WM_CAPTURECHANGED => {
                if self.decos[i].drag.take().is_none() {
                    return;
                }
                if msg == WM_LBUTTONUP {
                    unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture() };
                }
                // drop onto the next floor below
                let (x, y) = (self.decos[i].x, self.decos[i].y);
                let floor = self
                    .segs
                    .iter()
                    .filter(|s| s.kind == SegKind::Floor && s.y >= y - 2.0 && x >= s.x && x <= s.x + s.len)
                    .filter(|s| self.cfg.movement.windows_and_taskbar || s.owner == Owner::Screen)
                    .map(|s| s.y)
                    .fold(f32::MAX, f32::min);
                let fy = if floor < f32::MAX { floor } else { self.work_at(x as i32, y as i32).bottom as f32 };
                let mut deco = self.decos.remove(i);
                deco.y = fy;
                self.draw_deco(&mut deco, 0);
                if let Some(pd) = self.save.decor.iter_mut().find(|p| p.item == deco.item) {
                    pd.x = deco.x;
                    pd.y = deco.y;
                }
                self.decos.insert(i, deco);
                self.save_later();
            }
            _ => {}
        }
    }

    /// Toy wobbles when a pet plays next to it; the pet looks at it.
    fn animate_toys(&mut self) {
        let t = self.last_update.elapsed().as_secs_f32() + unix_now().fract() as f32;
        for k in 0..self.decos.len() {
            if !self.decos[k].toy || self.decos[k].drag.is_some() {
                continue;
            }
            let (dx, dy, s) = (self.decos[k].x, self.decos[k].y, self.decos[k].scale.max(1) as f32);
            let mut playing = false;
            for p in &mut self.pets {
                if p.pet.state == State::Play && (p.pet.body.x - dx).abs() < 60.0 * s && (p.pet.body.y - dy).abs() < 20.0 * s {
                    playing = true;
                    p.pet.facing = if dx >= p.pet.body.x { 1 } else { -1 };
                }
            }
            if playing || self.decos[k].played {
                self.decos[k].played = playing;
                let lift = if playing { ((t * 9.0).sin().abs() * 4.0 * s) as i32 } else { 0 };
                let mut deco = self.decos.remove(k);
                self.draw_deco(&mut deco, lift);
                self.decos.insert(k, deco);
            }
        }
    }

    fn pet_index(&self, id: u32) -> Option<usize> {
        self.pets.iter().position(|p| p.pet.id == id)
    }

    pub fn pet_by_hwnd(&self, h: HWND) -> Option<usize> {
        self.pets.iter().position(|p| p.win.hwnd == h)
    }

    fn render(&mut self, i: usize) {
        let p = &mut self.pets[i];
        let Some(def) = self.catalog.animal(&p.animal) else { return };
        let mon = world::monitor_at(&self.monitors, p.pet.body.x as i32, p.pet.body.y as i32 - 1);
        let s = mon.map_or(eff_scale(&self.cfg, 96), |m| eff_scale(&self.cfg, m.dpi));
        let hide = self.cfg.hide_on_fullscreen && mon.is_some_and(|m| self.fullscreen.hides(m));
        if hide != p.hidden {
            p.hidden = hide;
            p.drawn = None;
            p.win.show(!hide);
        }
        if hide {
            return;
        }
        p.scale = s;
        let sheet = p.sheet.clone();
        let anim = p.pet.anim.as_str();
        let (row, ad) = anim_frames(def, &sheet, anim);
        let col = ad.frame_at(p.anim_t(ad.looped));
        let wall = match p.pet.body.contact {
            Contact::Wall { side, .. } => Some(side),
            _ => None,
        };
        // At the wall: belly to the wall (side view is drawn facing right)
        let mirror = wall.map_or(p.pet.facing < 0, |side| side < 0);
        let flip = matches!(p.pet.body.contact, Contact::Ceiling { .. });
        let fs = sheet.fs as i32;
        let pad = gfx::pad(sheet.fs) as i32;
        let cwc = gfx::canvas_size(sheet.fs) as i32;
        let cw = cwc * s as i32;
        let si = s as i32;
        let bx = p.pet.body.x.round() as i32;
        let x = match wall {
            Some(side) => {
                // foremost occupied column flush with the wall edge
                let (_, r) = sheet.content_x(row, 0);
                let front = pad + r as i32 + 1;
                if side > 0 { bx - front * si } else { bx - (cwc - front) * si }
            }
            None => bx - cw / 2,
        };
        let foot = sheet.foot as i32;
        let y = p.pet.body.y.round() as i32 - if flip { (pad + foot) * si } else { (pad + fs - foot) * si };
        let key = (row, col, mirror, flip, s, p.layers_ver);
        if p.drawn == Some(key) {
            self.defer = p.win.defer_move(self.defer, x, y);
            return;
        }
        let vi = view_index(def.view(anim));
        let layers: Vec<Layer> = p
            .layers
            .iter()
            .filter_map(|l| {
                let (img, pivot, behind) = l.views[vi].as_ref()?;
                def.anchor(anim, col, l.slot).map(|a| Layer { img, pivot: *pivot, anchor: [a[0] as i32, a[1] as i32], behind: *behind })
            })
            .collect();
        gfx::compose(&sheet, row, col, &layers, mirror, flip, &mut p.canvas);
        p.bbox = gfx::opaque_bbox(&p.canvas);
        p.win.resize(cw, cw);
        gfx::scale_into(&p.canvas, s, p.win.buf());
        p.win.present(x, y, 255);
        p.drawn = Some(key);
    }

    // ------------------------------------------------------------------ Tick

    /// Run a tick soon (e.g. after a mouse event or window movement).
    pub fn wake(&mut self) {
        self.set_tick(ACTIVE_MS);
    }

    fn set_tick(&mut self, ms: u32) {
        if ms == 0 {
            if self.tick_ms != 0 {
                unsafe { KillTimer(self.main, T_TICK) };
            }
        } else if ms != self.tick_ms {
            unsafe { SetTimer(self.main, T_TICK, ms, None) };
        }
        self.tick_ms = ms;
    }

    /// After each message round: did a WinEvent hook report window changes?
    pub fn check_surfaces(&mut self) {
        if self.watcher.take_dirty() {
            self.on_surfaces_dirty();
        }
    }

    pub fn on_surfaces_dirty(&mut self) {
        self.surf_dirty = true;
        if self.tick_ms != ACTIVE_MS && !self.paused {
            self.wake();
        }
    }

    fn rescan(&mut self) {
        self.surf_dirty = false;
        let min_len = (16.0 * self.cfg.scale) as i32;
        let surf = world::surfaces_for(&self.monitors, min_len);
        world::to_segments(&surf, &self.monitors, &mut self.segs);
        if self.cfg.hide_on_fullscreen {
            self.fullscreen = desktop::fullscreen_state();
        } else {
            self.fullscreen = Fullscreen::default();
        }
    }

    pub fn tick(&mut self) -> bool {
        let now = Instant::now();
        self.last_update = now;
        let hold = self.cfg.hold_esc_quit_secs;
        if hold > 0.0 && self.esc.tick().as_secs_f32() >= hold {
            return false;
        }
        if self.paused {
            self.set_tick(if hold > 0.0 { STILL_MS } else { 0 });
            return true;
        }
        let t0 = self.prof.is_some().then(Instant::now);
        let rescanned = self.surf_dirty;
        if rescanned {
            self.rescan();
        }
        if let (Some(pr), Some(t0)) = (&mut self.prof, t0) {
            pr.scan += t0.elapsed().as_secs_f64();
        }
        let act = self.input.poll();
        let (cx, cy) = desktop::cursor_pos();
        let focus = self.focus.active(unix_now());
        let idle_secs = act.idle_ms as f32 / 1000.0;
        let gravity = self.cfg.movement.gravity;
        let all_due = rescanned || act.typing;
        self.build_spots();
        self.defer = unsafe { BeginDeferWindowPos(self.pets.len() as i32) };
        for i in 0..self.pets.len() {
            {
                // Compute resting pets (no movement, no mouse) only at the next animation frame or
                // at their next own decision, not on every 30 fps tick.
                let p = &self.pets[i];
                if !all_due && now < p.due && !Self::pet_active(p, gravity) && p.typing_at.is_none_or(|t| t > now) {
                    continue;
                }
            }
            self.nearby.clear();
            for (j, o) in self.pets.iter().enumerate() {
                if j != i {
                    self.nearby.push(Nearby { id: o.pet.id, x: o.pet.body.x, y: o.pet.body.y, facing: o.pet.facing });
                }
            }
            let p = &mut self.pets[i];
            let dt = now.duration_since(p.last_tick).as_secs_f32();
            p.last_tick = now;
            let mouse = match &p.drag {
                Some(d) if d.moved && p.pet.state == State::Held => {
                    p.mouse.pop_front().or(Some(MouseEvent::GrabMove { x: (cx - d.off.0) as f32, y: (cy - d.off.1) as f32 }))
                }
                _ => p.mouse.pop_front(),
            };
            if act.typing && p.typing_at.is_none() {
                p.typing_at = Some(now + std::time::Duration::from_millis(p.rng.below(700) as u64));
            }
            let typing = p.typing_at.is_some_and(|t| t <= now);
            if typing {
                p.typing_at = None;
            }
            let ci = Self::cfg_for(&mut self.cfgs, &self.cfg, p.scale);
            let inp = Input {
                dt,
                idle_secs,
                typing,
                cursor: [cx as f32, cy as f32],
                mouse,
                nearby: &self.nearby,
                focus,
                segments: &self.segs,
                spots: &self.spots,
            };
            self.actions.clear();
            let tb = t0.map(|_| Instant::now());
            p.pet.update(&inp, &self.cfgs[ci], &mut p.rng, &mut self.actions);
            if let (Some(pr), Some(tb)) = (&mut self.prof, tb) {
                pr.behavior += tb.elapsed().as_secs_f64();
            }
            if p.last_state != Some(p.pet.state) {
                p.last_state = Some(p.pet.state);
            // duration per pet +-30 %, hold/fall excluded
                if !matches!(p.pet.state, State::Held | State::Fall) {
                    let k = p.rng.range_f32(0.7, 1.3);
                    p.pet.scale_timer(k);
                }
                if let Some(f) = &mut self.state_log {
                    use std::io::Write;
                    let _ = writeln!(f, "{:.3} {} {:?} y={:.0}", self.started.elapsed().as_secs_f64(), p.pet.id, p.pet.state, p.pet.body.y);
                }
            }
            if p.pet.anim != p.phase_anim {
                p.phase_anim = p.pet.anim;
                p.phase = p.rng.range_f32(0.0, 2.0);
            }
            let id = p.pet.id;
            self.pending.extend(self.actions.iter().map(|a| (id, *a)));
            let tr = t0.map(|_| Instant::now());
            let before = self.pets[i].drawn;
            self.render(i);
            if let (Some(pr), Some(tr)) = (&mut self.prof, tr) {
                pr.render += tr.elapsed().as_secs_f64();
                pr.composed += (self.pets[i].drawn != before) as u64;
            }
            let tf = t0.map(|_| Instant::now());
            self.check_contact(i, focus);
            if let (Some(pr), Some(tf)) = (&mut self.prof, tf) {
                pr.fx += tf.elapsed().as_secs_f64();
            }
            let ms = self.pet_wait_ms(i);
            self.pets[i].due = now + std::time::Duration::from_millis(ms as u64);
        }
        if !self.defer.is_null() {
            unsafe { EndDeferWindowPos(self.defer) };
            self.defer = std::ptr::null_mut();
        }
        if let Some(secs) = self.demo_bubbles
            && self.started.elapsed().as_secs_f32() > 1.5
        {
            self.demo_bubbles = None;
            for i in 0..self.pets.len() {
                let n = self.demo_notice(i);
                self.notify(Some(i), n, secs);
            }
        }
        self.layout_bubbles();
        let pending = std::mem::take(&mut self.pending);
        for &(id, a) in &pending {
            self.do_action(id, a);
        }
        self.pending = pending;
        self.pending.clear();
        self.animate_toys();
        let next = if self.step_extras() { ACTIVE_MS } else { self.next_interval() };
        self.set_tick(next);
        if let (Some(pr), Some(t0)) = (&mut self.prof, t0) {
            let d = t0.elapsed().as_secs_f64();
            pr.ticks += 1;
            pr.total += d;
            pr.max = pr.max.max(d);
            pr.dump(self.pets.len());
        }
        true
    }

    /// Foot touches down (contact frame of the walk animation reached): print and particles.
    fn check_contact(&mut self, i: usize, focus: bool) {
        let p = &mut self.pets[i];
        let Some(def) = self.catalog.animal(&p.animal) else { return };
        let Some(ad) = def.anims.get(p.pet.anim.as_str()) else { return };
        if ad.contact.is_empty() {
            p.last_frame = None;
            return;
        }
        let (_, frames) = p.sheet.frames_in(ad.row, ad.frames);
        let n = frames.max(1);
        let f = (p.anim_t(ad.looped).max(0.0) * ad.fps.max(0.0)) as u32;
        let col = if ad.looped { f % n } else { f.min(n - 1) };
        let key = (p.pet.anim, col);
        if p.last_frame == Some(key) {
            return;
        }
        p.last_frame = Some(key);
        if p.hidden || !ad.contact.contains(&col) || !p.pet.prints_allowed(&self.cfg, focus) {
            return;
        }
        let side = p.foot_side;
        p.foot_side ^= 1;
        let run = p.pet.anim == Anim::Run;
        let foot = p.foot.clone();
        let (x, edge, facing, s) = (p.pet.body.x, p.pet.body.y.round() as i32, p.pet.facing, p.scale.max(1) as i32);
        self.fx.step(StepArgs { foot: &foot, x, edge, facing, s, side, last_var: &mut p.foot_var, run });
        self.fx_soon();
    }

    /// New effects: draw at the next effect tick (all steps of a tick bundled).
    fn fx_soon(&mut self) {
        if self.fx_ms != fx::FLY_MS {
            unsafe { SetTimer(self.main, T_FX, fx::FLY_MS, None) };
            self.fx_ms = fx::FLY_MS;
        }
    }

    /// Draw effects now and set the effect timer (off when nothing lives any more).
    pub fn fx_tick(&mut self) {
        let t0 = self.prof.is_some().then(Instant::now);
        let next = self.fx.update(&self.class);
        if let (Some(pr), Some(t0)) = (&mut self.prof, t0) {
            let d = t0.elapsed().as_secs_f64();
            pr.fx += d;
            pr.total += d;
        }
        if std::mem::take(&mut self.fx.raised) {
            // put the effect windows below the pets (particles fly behind the pet)
            for p in &self.pets {
                unsafe { SetWindowPos(p.win.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
            }
        }
        let ms = next.unwrap_or(0);
        if ms != self.fx_ms {
            unsafe {
                if ms == 0 {
                    KillTimer(self.main, T_FX);
                } else {
                    SetTimer(self.main, T_FX, ms, None);
                }
            }
            self.fx_ms = ms;
        }
    }

    /// Is the pet moving or waiting for input (then compute every tick)?
    fn pet_active(p: &PetRt, gravity: bool) -> bool {
        let b = &p.pet.body;
        b.vx != 0.0
            || b.vy != 0.0
            || (b.in_air() && gravity && !p.hidden)
            || is_moving_state(p.pet.state)
            || p.drag.is_some()
            || !p.mouse.is_empty()
    }

    /// Wait time of a resting pet until the next animation frame, own decision or
    /// delayed typing (at most STILL_MS).
    fn pet_wait_ms(&self, i: usize) -> u32 {
        let p = &self.pets[i];
        let mut ms = STILL_MS;
        if let Some(t) = p.typing_at {
            ms = ms.min(t.saturating_duration_since(Instant::now()).as_millis() as u32 + 1);
        }
        let left = p.pet.timer_left();
        if left.is_finite() && left < STILL_MS as f32 / 1000.0 {
            ms = ms.min((left.max(0.0) * 1000.0).ceil() as u32 + 1);
        }
        if !p.hidden
            && let Some(def) = self.catalog.animal(&p.animal)
        {
            let (_, ad) = anim_frames(def, &p.sheet, p.pet.anim.as_str());
            let t = p.anim_t(ad.looped);
            let done = !ad.looped && ad.frame_at(t) + 1 >= ad.frames;
            if ad.frames > 1 && ad.fps > 0.0 && !done {
                let next = ((t * ad.fps).floor() + 1.0) / ad.fps - t;
                ms = ms.min((next * 1000.0).ceil() as u32 + 1);
            }
        }
        ms
    }

    fn next_interval(&self) -> u32 {
        let gravity = self.cfg.movement.gravity;
        let now = Instant::now();
        let mut ms = STILL_MS;
        for p in &self.pets {
            if Self::pet_active(p, gravity) {
                return ACTIVE_MS;
            }
            ms = ms.min(p.due.saturating_duration_since(now).as_millis() as u32 + 1);
        }
        ms.max(ACTIVE_MS)
    }

    // ------------------------------------------------------------------ Actions

    fn do_action(&mut self, id: u32, a: Action) {
        let Some(i) = self.pet_index(id) else { return };
        match a {
            Action::SetAnim(_) => {}
            Action::Sound(ev) => self.play_sound(i, ev),
            Action::Footprint { x, y, facing } => self.spawn_footprint(i, x, y, facing),
            Action::Land { x, y, .. } => {
                let p = &self.pets[i];
                if !p.hidden {
                    let foot = p.foot.clone();
                    let s = p.scale.max(1) as i32;
                    self.fx.land(&foot, x, y.round() as i32, s);
                    self.fx_soon();
                }
            }
            Action::MoveWindow { window, dx, .. } => {
                if self.cfg.chaos.drag_windows {
                    let p = &mut self.pets[i];
                    p.move_acc += dx;
                    let step = p.move_acc.trunc() as i32;
                    if step != 0 {
                        p.move_acc -= step as f32;
                        let _ = desktop::move_window(WindowId(window as isize), step, 0);
                    }
                }
            }
            Action::SetCursor { x, y } => {
                if self.cfg.mouse.steal_cursor {
                    desktop::set_cursor_pos(x as i32, y as i32);
                }
            }
            Action::SpawnMeme { x, y, seed } => self.spawn_meme(i, x, y, seed),
            Action::SpawnNote { x, y, seed } => {
                let text = self.i18n.note(seed).to_string();
                if !text.is_empty() {
                    self.spawn_text(i, x, y, &text, PopKind::Note);
                }
            }
            Action::SpawnError { x, y, seed } => {
                if self.cfg.chaos.errors {
                    self.spawn_error(i, x, y, seed);
                }
            }
            Action::Knock { spot, dir } => self.knock(i, spot, dir),
            Action::TakeNote { spot, tractor } => self.take_note(i, spot, tractor),
            Action::Drop { x, y } => self.spawn_drop(i, x, y),
            Action::Splash { x, y } => {
                let p = &self.pets[i];
                if !p.hidden {
                    let s = p.scale.max(1) as i32;
                    self.fx.puddle(x, y.round() as i32, s, 2.5);
                    self.fx.burst(ParticleKind::Drop, &fx::water(), 6, x, y.round() as i32, s);
                    self.fx_soon();
                }
            }
            Action::OpenMenu { x, y } => self.menu_req = Some(MenuReq::Pet(id, x as i32, y as i32)),
            Action::Stat(k) => self.stat(i, k),
        }
    }

    /// Decor and notes/memes as spots for the pets.
    fn build_spots(&mut self) {
        self.spots.clear();
        for (k, d) in self.decos.iter().enumerate() {
            if d.drag.is_some() || d.fall.is_some() {
                continue;
            }
            let kind = if d.item == "box" {
                SpotKind::Box
            } else if d.toy {
                SpotKind::Toy
            } else {
                SpotKind::Decor
            };
            let seg = self.segs.iter().find(|s| s.kind == SegKind::Floor && (s.y - d.y).abs() < 2.0 && d.x >= s.x && d.x <= s.x + s.len).map(|s| s.id);
            let r = 6.0 * d.scale.max(1) as f32;
            let busy = kind == SpotKind::Box
                && self.pets.iter().any(|p| p.pet.state == State::Act(Special::Box) && (p.pet.body.x - d.x).abs() < r && (p.pet.body.y - d.y).abs() < r);
            self.spots.push(Spot { id: DECO_SPOT | k as u64, kind, x: d.x, y: d.y, seg, busy });
        }
        for p in &self.popups {
            let kind = match p.kind {
                PopKind::Note => SpotKind::Note,
                PopKind::Meme => SpotKind::Meme,
                _ => continue,
            };
            if p.pull.is_some() {
                continue;
            }
            let (x, y) = ((p.win.pos.0 + p.win.w / 2) as f32, (p.win.pos.1 + p.win.h) as f32);
            self.spots.push(Spot { id: p.win.hwnd as usize as u64, kind, x, y, seg: None, busy: false });
        }
    }

    fn spawn_error(&mut self, i: usize, x: f32, y: f32, seed: u32) {
        let text = self.i18n.error_text(seed).to_string();
        if text.is_empty() {
            return;
        }
        // at most three at once: the oldest goes
        if self.popups.iter().filter(|p| matches!(p.kind, PopKind::Error)).count() >= 3
            && let Some(k) = self.popups.iter().position(|p| matches!(p.kind, PopKind::Error))
        {
            self.popups.remove(k);
        }
        let s = self.pet_scale(Some(i));
        let title = self.t("errwin.title");
        let mut win = match errwin::render_art(&title, &text) {
            Some(art) => {
                let mut win = Layered::new(&self.class, (art.w * s) as i32, (art.h * s) as i32, false);
                gfx::scale_into(&art, s, win.buf());
                win
            }
            None => self.text_box(&text, true, s).render(&self.class),
        };
        let (px, py) = self.place(win.w, win.h, x as i32 - win.w / 2, y as i32 - win.h);
        win.present(px, py, 255);
        self.popups.push(Popup { win, kind: PopKind::Error, bub: None, pull: None });
    }

    /// Cat swats a decor item: it slides off its edge and falls to the next floor below.
    fn knock(&mut self, i: usize, spot: u64, dir: i8) {
        if spot & DECO_SPOT == 0 {
            return;
        }
        let k = (spot & !DECO_SPOT) as usize;
        let s = self.pets[i].scale.max(1) as f32;
        let segs = &self.segs;
        let Some(d) = self.decos.get_mut(k) else { return };
        if d.drag.is_some() || d.fall.is_some() {
            return;
        }
        let seg = segs.iter().find(|g| g.kind == SegKind::Floor && (g.y - d.y).abs() < 2.0 && d.x >= g.x && d.x <= g.x + g.len).map(|g| g.id);
        d.fall = Some((dir as f32 * 150.0 * s, 0.0, seg));
        self.wake();
    }

    fn take_note(&mut self, i: usize, spot: u64, tractor: bool) {
        let Some(k) = self.popups.iter().position(|p| matches!(p.kind, PopKind::Note | PopKind::Meme) && p.win.hwnd as usize as u64 == spot) else { return };
        if tractor {
            self.popups[k].pull = Some(self.pets[i].pet.id);
            self.wake();
            return;
        }
        let p = self.popups.remove(k);
        let s = self.pets[i].scale.max(1) as i32;
        let (x, y) = ((p.win.pos.0 + p.win.w / 2) as f32, p.win.pos.1 + p.win.h);
        let paper = [gfx::premul(0xff, 0xf1, 0xa6, 255), gfx::premul(0xc9, 0xa9, 0x3e, 255)];
        self.fx.burst(ParticleKind::Crumb, &paper, 10, x, y, s);
        self.fx_soon();
    }

    /// Drop from the ceiling (slime): its own small window falls to the next floor.
    fn spawn_drop(&mut self, i: usize, x: f32, y: f32) {
        let p = &self.pets[i];
        if p.hidden || self.fallers.len() >= 8 {
            return;
        }
        let s = p.scale.max(1);
        let foot = p.foot.clone();
        let c = foot.parts.as_ref().and_then(|ps| ps.colors.first().copied()).unwrap_or(gfx::premul(0x9a, 0x7c, 0xe0, 255));
        const DROP: [&str; 5] = [".#.", ".#.", "###", "###", ".#."];
        let mut win = Layered::new(&self.class, 3 * s as i32, 5 * s as i32, true);
        let w = 3 * s as usize;
        let buf = win.buf();
        for (yy, row) in DROP.iter().enumerate() {
            for (xx, ch) in row.bytes().enumerate() {
                if ch == b'#' {
                    for dy in 0..s as usize {
                        for dx in 0..s as usize {
                            buf[(yy * s as usize + dy) * w + xx * s as usize + dx] = c;
                        }
                    }
                }
            }
        }
        win.present(x as i32 - w as i32 / 2, y as i32, 255);
        self.fallers.push(Faller { win, x, y, vy: 0.0, s, foot });
        self.wake();
    }

    /// Next floor below (x, y) that a falling thing lands on (windows only when allowed).
    fn floor_below(&self, x: f32, y0: f32, y1: f32, skip: Option<u64>) -> Option<f32> {
        self.segs
            .iter()
            .filter(|g| g.kind == SegKind::Floor && Some(g.id) != skip && g.y > y0 && g.y <= y1 && x >= g.x && x <= g.x + g.len)
            .filter(|g| self.cfg.movement.windows_and_taskbar || g.owner == Owner::Screen)
            .map(|g| g.y)
            .reduce(f32::min)
    }

    /// Falling decor, tractor-beamed notes, ceiling drops, pets in boxes. True = something still moves.
    fn step_extras(&mut self) -> bool {
        let now = Instant::now();
        let dt = now.duration_since(self.extras_t).as_secs_f32().min(0.1);
        self.extras_t = now;
        let mut busy = false;
        // boxes: hide the decor while a pet sits in it
        for k in 0..self.decos.len() {
            let d = &self.decos[k];
            if d.item != "box" {
                continue;
            }
            let r = 6.0 * d.scale.max(1) as f32;
            let occ = self.pets.iter().any(|p| p.pet.state == State::Act(Special::Box) && (p.pet.body.x - d.x).abs() < r && (p.pet.body.y - d.y).abs() < r);
            if occ != d.hidden {
                let d = &mut self.decos[k];
                d.hidden = occ;
                d.win.show(!occ);
            }
        }
        // swatted decor
        for k in 0..self.decos.len() {
            let Some((vx, vy, seg)) = self.decos[k].fall else { continue };
            busy = true;
            let s = self.decos[k].scale.max(1) as f32;
            let g = self.cfg.movement.gravity_strength.max(100.0) * s;
            let (x0, y0) = (self.decos[k].x, self.decos[k].y);
            let on = seg.and_then(|id| self.segs.iter().find(|q| q.id == id)).filter(|q| x0 >= q.x && x0 <= q.x + q.len);
            let (x, y, vy, seg) = match on {
                Some(q) => (x0 + vx * dt, q.y, 0.0, seg),
                None => (x0 + vx * 0.5 * dt, y0 + (vy + g * dt) * dt, vy + g * dt, None),
            };
            let bottom = self.work_at(x as i32, y0 as i32).bottom as f32;
            let land = if seg.is_none() { self.floor_below(x, y0, y, None).or((y >= bottom).then_some(bottom)) } else { None };
            let mut d = self.decos.remove(k);
            d.x = x;
            match land {
                Some(fy) => {
                    d.y = fy;
                    d.fall = None;
                    if let Some(pd) = self.save.decor.iter_mut().find(|p| p.item == d.item) {
                        pd.x = d.x;
                        pd.y = d.y;
                    }
                    self.save_later();
                }
                None => {
                    d.y = y;
                    d.fall = Some((vx, vy, seg));
                }
            }
            self.draw_deco(&mut d, 0);
            self.decos.insert(k, d);
        }
        // tractor beam: the note flies to the pet and fades
        let mut k = 0;
        while k < self.popups.len() {
            let Some(pid) = self.popups[k].pull else {
                k += 1;
                continue;
            };
            busy = true;
            let target = self.pet_index(pid).map(|i| {
                let p = &self.pets[i];
                (p.pet.body.x, p.pet.body.y - 24.0 * p.scale.max(1) as f32, p.scale.max(1) as f32)
            });
            let w = &mut self.popups[k].win;
            let (cx, cy) = ((w.pos.0 + w.w / 2) as f32, (w.pos.1 + w.h / 2) as f32);
            let Some((tx, ty, s)) = target else {
                self.popups.remove(k);
                continue;
            };
            let (dx, dy) = (tx - cx, ty - cy);
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 14.0 * s {
                self.popups.remove(k);
                continue;
            }
            let step = (260.0 * s * dt).min(dist);
            let (nx, ny) = (cx + dx / dist * step, cy + dy / dist * step);
            let alpha = (dist / (90.0 * s)).clamp(0.15, 1.0);
            w.present((nx - w.w as f32 / 2.0).round() as i32, (ny - w.h as f32 / 2.0).round() as i32, (alpha * 255.0) as u8);
            k += 1;
        }
        // ceiling drops
        let mut k = 0;
        while k < self.fallers.len() {
            busy = true;
            let f = &mut self.fallers[k];
            let g = self.cfg.movement.gravity_strength.max(100.0) * f.s as f32;
            f.vy = (f.vy + g * dt).min(1500.0 * f.s as f32);
            let (y0, y1, x) = (f.y, f.y + f.vy * dt, f.x);
            let bottom = self.work_at(x as i32, y0 as i32).bottom as f32;
            match self.floor_below(x, y0, y1, None).or((y1 >= bottom).then_some(bottom)) {
                Some(fy) => {
                    let f = self.fallers.remove(k);
                    self.fx.land(&f.foot, f.x, fy.round() as i32, f.s as i32);
                    self.fx_soon();
                }
                None => {
                    let f = &mut self.fallers[k];
                    f.y = y1;
                    let (wx, wy) = (f.x as i32 - f.win.w / 2, (f.y as i32) - f.win.h);
                    f.win.move_to(wx, wy);
                    k += 1;
                }
            }
        }
        busy
    }

    fn stat(&mut self, i: usize, k: StatKind) {
        self.save.record(k, 1);
        self.check_achievements(i);
    }

    fn check_achievements(&mut self, i: usize) {
        for ach in self.save.check_achievements(&self.catalog) {
            let key = self.catalog.achievements.iter().find(|a| a.id == ach).map_or(format!("ach.{ach}"), |a| a.name_key.clone());
            let name = tr(&self.i18n, self.lang, &key).to_string();
            let mut lines = vec![(Tone::Head, tr(&self.i18n, self.lang, "achievement.title").to_string()), (Tone::Body, name)];
            let desc_key = format!("{key}_desc");
            let desc = tr(&self.i18n, self.lang, &desc_key);
            if desc != desc_key {
                lines.push((Tone::Muted, desc.to_string()));
            }
            self.notify(Some(i), Notice { icon: Icon::Trophy, lines }, 8.0);
        }
        self.save_later();
    }

    fn play_sound(&mut self, i: usize, ev: SoundEvent) {
        let vol = self.cfg.effective_volume();
        if vol <= 0.0 {
            return;
        }
        let Some(def) = self.catalog.animal(&self.pets[i].animal) else { return };
        let Some(list) = def.sounds.get(ev.key()).filter(|l| !l.is_empty()) else { return };
        let path = &list[self.rng.below(list.len())];
        if let Some(wav) = assets::load(def.base_dir.as_deref(), path) {
            self.sound.play(&wav, vol);
        }
    }

    // ------------------------------------------------------------------ Popups

    fn pet_scale(&self, i: Option<usize>) -> u32 {
        i.and_then(|i| self.pets.get(i)).map_or_else(|| eff_scale(&self.cfg, 96), |p| p.scale.max(1))
    }

    fn work_at(&self, x: i32, y: i32) -> desktop::Rect {
        world::monitor_at(&self.monitors, x, y).map_or(desktop::Rect::new(0, 0, 1920, 1080), |m| m.work)
    }

    fn place(&self, w: i32, h: i32, x: i32, y: i32) -> (i32, i32) {
        let wa = self.work_at(x, y);
        (x.clamp(wa.left, (wa.right - w).max(wa.left)), y.clamp(wa.top, (wa.bottom - h).max(wa.top)))
    }

    /// Print by distance (slime trail or pets without contact frames).
    fn spawn_footprint(&mut self, i: usize, x: f32, y: f32, facing: i8) {
        let p = &mut self.pets[i];
        if p.hidden {
            return;
        }
        let s = p.scale.max(1) as i32;
        let foot = p.foot.clone();
        let edge = y.round() as i32;
        if foot.trail {
            self.fx.trail(&foot, x, edge, s, &mut p.trail_var, &mut p.last_tile);
        } else {
            let side = p.foot_side;
            p.foot_side ^= 1;
            self.fx.step(StepArgs { foot: &foot, x, edge, facing, s, side, last_var: &mut p.foot_var, run: false });
        }
        self.fx_soon();
    }

    fn text_box<'a>(&self, text: &'a str, note: bool, s: u32) -> TextBox<'a> {
        let px = |v: i32| v * s as i32 / 2;
        if note {
            TextBox { text, bg: 0xFFF1A6, fg: 0x3A3020, border: 0xC9A93E, max_w: px(200), font_px: px(14), pad: px(10), tail: false }
        } else {
            TextBox { text, bg: notice::FILL & 0xFF_FFFF, fg: notice::TEXT & 0xFF_FFFF, border: notice::RIM & 0xFF_FFFF, max_w: px(240), font_px: px(13), pad: px(8), tail: true }
        }
    }

    fn spawn_text(&mut self, i: usize, x: f32, y: f32, text: &str, kind: PopKind) {
        let s = self.pet_scale(Some(i));
        let mut win = self.text_box(text, true, s).render(&self.class);
        let (px, py) = self.place(win.w, win.h, x as i32 - win.w / 2, y as i32 - win.h);
        win.present(px, py, 255);
        self.popups.push(Popup { win, kind, bub: None, pull: None });
    }

    /// Speech bubble at a pet (or screen center) with icon and styled lines (alarm, gift,
    /// achievement, update). Disappears after `secs` or on click.
    pub fn notify(&mut self, i: Option<usize>, notice: Notice, secs: f64) {
        let s = self.pet_scale(i);
        let body = self.bubble_body(&notice, s);
        let win = Layered::new(&self.class, body.w as i32, body.h as i32, false);
        let pet = i.and_then(|i| self.pets.get(i)).map(|p| p.pet.id);
        let bub = BubbleRt { pet, notice, scale: s, body, drawn: None };
        self.popups.push(Popup { win, kind: PopKind::Bubble { until: unix_now() + secs }, bub: Some(Box::new(bub)), pull: None });
        self.layout_bubbles();
        self.schedule_popups();
    }

    /// Sample messages for DESKTOP_COMPANIONS_BUBBLES (one kind per pet).
    fn demo_notice(&mut self, i: usize) -> Notice {
        let t = |me: &Self, k: &str| tr(&me.i18n, me.lang, k).to_string();
        match i % 5 {
            0 => Notice::with(Icon::Bell, &self.i18n.fmt("alarm.ring", &[("label", "Teams-Meeting in fünf Minuten, Kaffee holen")])),
            1 => {
                let it = self.catalog.items.iter().find(|it| it.slot.is_some()).cloned();
                let icon = it.as_ref().and_then(|it| self.image(it.base_dir.as_deref(), &it.sprite)).map_or(Icon::Gift, Icon::Item);
                let name = it.map_or(String::new(), |it| t(self, &it.name_key));
                let rarity = Rarity::Epic;
                Notice {
                    icon,
                    lines: vec![(Tone::Muted, t(self, "gift.got_label")), (Tone::Body, name), (Tone::Color(notice::rarity_color(rarity)), t(self, rarity.key()))],
                }
            }
            2 => Notice {
                icon: Icon::Trophy,
                lines: vec![(Tone::Head, t(self, "achievement.title")), (Tone::Body, t(self, "ach.thrown_10")), (Tone::Muted, t(self, "ach.thrown_10_desc"))],
            },
            3 => Notice::with(Icon::Download, &self.i18n.fmt("update.available", &[("version", "0.2.0")])),
            _ => Notice::plain("Hallo!"),
        }
    }

    /// Pixel font body; text the pixel font can't show (e.g. CJK alarm labels) uses the system font.
    fn bubble_body(&self, n: &Notice, s: u32) -> Image {
        let m = bubble::Metrics::for_scale(s);
        if n.pixel_ok() {
            notice::render(n, m.unit)
        } else {
            let text = n.text();
            self.text_box(&text, false, s).render_body(&self.class, m.unit, m.min_len())
        }
    }

    /// Places all speech bubbles at their pets (in creation order, later ones avoid earlier
    /// ones). Runs after every tick, so bubbles follow walking, climbing, held or thrown pets.
    fn layout_bubbles(&mut self) {
        if !self.popups.iter().any(|p| p.bub.is_some()) {
            return;
        }
        let mut taken = std::mem::take(&mut self.bub_taken);
        taken.clear();
        for k in 0..self.popups.len() {
            let Some(b) = self.popups[k].bub.as_deref() else { continue };
            let pet = b.pet.and_then(|id| self.pet_index(id)).map(|i| &self.pets[i]);
            if pet.is_some_and(|p| p.hidden) {
                self.popups[k].win.show(false);
                continue;
            }
            // Sprite box on screen, pose and pixel factor; without a pet: center of the main screen.
            let (rect, pose, facing, s) = match pet {
                Some(p) => {
                    let s = p.scale.max(1) as i32;
                    let (x, y) = p.win.pos;
                    let (l, t, r, bt) = p.bbox.unwrap_or((0, 0, p.canvas.w, p.canvas.h));
                    let rect = desktop::Rect::new(x + l as i32 * s, y + t as i32 * s, x + r as i32 * s, y + bt as i32 * s);
                    let pose = match p.pet.body.contact {
                        Contact::Ceiling { .. } => bubble::Pose::Ceiling,
                        Contact::Wall { side, .. } => bubble::Pose::Wall { right: side > 0 },
                        Contact::Floor { .. } => bubble::Pose::Floor,
                        Contact::Air => bubble::Pose::Air,
                    };
                    (rect, pose, p.pet.facing, p.scale.max(1))
                }
                None => {
                    let wa = self.monitors.iter().find(|m| m.primary).or(self.monitors.first()).map_or(desktop::Rect::new(0, 0, 1920, 1080), |m| m.work);
                    let (cx, cy) = (wa.left + wa.width() / 2, wa.top + wa.height() / 2);
                    (desktop::Rect::new(cx, cy, cx, cy), bubble::Pose::Floor, 1, eff_scale(&self.cfg, 96))
                }
            };
            let work = self.work_at((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2);
            // Pet moved to a monitor with another DPI: render the body for the new pixel factor.
            if b.scale != s {
                let body = self.bubble_body(&b.notice.clone(), s);
                let b = self.popups[k].bub.as_deref_mut().expect("bubble");
                b.body = body;
                b.scale = s;
                b.drawn = None;
            }
            let pop = &mut self.popups[k];
            let b = pop.bub.as_deref_mut().expect("bubble");
            let m = bubble::Metrics::for_scale(s);
            let req = bubble::Req { pet: rect, pose, facing, w: b.body.w as i32, h: b.body.h as i32, m, work };
            let pl = bubble::place(&req, &taken);
            taken.push(pl.win);
            let key = (pl.side, pl.tail_at);
            if b.drawn != Some(key) || !pop.win.visible {
                let (w, h) = bubble::win_size(&b.body, pl.side, &m);
                pop.win.resize(w, h);
                bubble::draw(&b.body, pl.side, pl.tail_at, &m, notice::RIM, notice::FILL, pop.win.buf());
                pop.win.present(pl.win.left, pl.win.top, 255);
                b.drawn = Some(key);
            } else {
                pop.win.move_to(pl.win.left, pl.win.top);
            }
        }
        self.bub_taken = taken;
    }

    fn spawn_meme(&mut self, i: usize, x: f32, y: f32, seed: u32) {
        let dir = if self.cfg.chaos.meme_folder.is_empty() { paths::memes_dir() } else { PathBuf::from(&self.cfg.chaos.meme_folder) };
        let Ok(rd) = std::fs::read_dir(&dir) else { return };
        let mut files: Vec<PathBuf> = rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")))
            .collect();
        if files.is_empty() {
            return;
        }
        files.sort();
        let path = &files[seed as usize % files.len()];
        let Some(img) = std::fs::read(path).ok().and_then(|b| Image::from_png(&b)) else { return };
        let s = self.pet_scale(Some(i)) as f32;
        let max = 120.0 * s;
        let k = (max / img.w.max(img.h) as f32).min(s);
        let (w, h) = (((img.w as f32 * k) as i32).max(1), ((img.h as f32 * k) as i32).max(1));
        let mut win = Layered::new(&self.class, w, h, false);
        let buf = win.buf();
        for y in 0..h {
            let sy = ((y as f32 / k) as u32).min(img.h - 1);
            for x in 0..w {
                let sx = ((x as f32 / k) as u32).min(img.w - 1);
                buf[(y * w + x) as usize] = img.get(sx, sy);
            }
        }
        let (px, py) = self.place(w, h, x as i32 - w / 2, y as i32 - h);
        win.present(px, py, 255);
        self.popups.push(Popup { win, kind: PopKind::Meme, bub: None, pull: None });
    }

    fn spawn_gift(&mut self) {
        if self.popups.iter().any(|p| matches!(p.kind, PopKind::Gift)) {
            return;
        }
        // Gift appears next to a pet standing on the floor (otherwise try again later)
        let ground: Vec<usize> = (0..self.pets.len()).filter(|&i| self.pets[i].pet.body.on_ground() && !self.pets[i].hidden).collect();
        if ground.is_empty() {
            return;
        }
        const GIFT: [&str; 12] = [
            "...rr..rr...", "....rrrr....", "rrrrrrrrrrrr", "bbbbbrrbbbbb", "bbbbbrrbbbbb", "bbbbbrrbbbbb", //
            ".BBBBrrBBBB.", ".BBBBrrBBBB.", ".BBBBrrBBBB.", ".BBBBrrBBBB.", ".BBBBrrBBBB.", ".BBBBrrBBBB.",
        ];
        let i = ground[self.rng.below(ground.len())];
        let s = self.pets[i].scale.max(1) as i32;
        let (w, h) = (12 * s, 12 * s);
        let mut win = Layered::new(&self.class, w, h, false);
        let buf = win.buf();
        for (ry, row) in GIFT.iter().enumerate() {
            for (rx, c) in row.chars().enumerate() {
                let col = match c {
                    'r' => gfx::premul(0xE5, 0x4B, 0x4B, 255),
                    'b' => gfx::premul(0x5B, 0x8D, 0xEF, 255),
                    'B' => gfx::premul(0x45, 0x6F, 0xC8, 255),
                    _ => 0,
                };
                for dy in 0..s {
                    for dx in 0..s {
                        buf[((ry as i32 * s + dy) * w + rx as i32 * s + dx) as usize] = col;
                    }
                }
            }
        }
        let p = &self.pets[i].pet.body;
        let gx = p.x as i32 + if self.pets[i].pet.facing > 0 { 12 * s } else { -24 * s };
        let (px, py) = self.place(w, h, gx, p.y as i32 - h);
        win.present(px, py, 255);
        self.popups.push(Popup { win, kind: PopKind::Gift, bub: None, pull: None });
        let msg = tr(&self.i18n, self.lang, "gift.ready").to_string();
        self.notify(Some(i), Notice::with(Icon::Gift, &msg), 5.0);
    }

    fn open_gift(&mut self) {
        self.popups.retain(|p| !matches!(p.kind, PopKind::Gift));
        let now = unix_now() as i64;
        let res = self.save.open_gift(&self.catalog, &self.cfg.gifts, &mut self.rng, now);
        if let Some(r) = res {
            let def = self.catalog.item(&r.item).cloned();
            let item_key = def.as_ref().map_or(format!("item.{}", r.item), |it| it.name_key.clone());
            let item = tr(&self.i18n, self.lang, &item_key).to_string();
            let rarity = tr(&self.i18n, self.lang, r.rarity.key()).to_string();
            let icon = def.and_then(|it| self.image(it.base_dir.as_deref(), &it.sprite)).map_or(Icon::Gift, Icon::Item);
            let mut lines = vec![
                (Tone::Muted, tr(&self.i18n, self.lang, "gift.got_label").to_string()),
                (Tone::Body, item),
                (Tone::Color(notice::rarity_color(r.rarity)), rarity),
            ];
            if r.duplicate {
                lines.push((Tone::Muted, self.i18n.fmt("gift.duplicate", &[("coins", &r.coins.to_string())])));
            }
            let who = if self.pets.is_empty() { None } else { Some(0) };
            self.notify(who, Notice { icon, lines }, 8.0);
            if let Some(i) = who {
                self.play_sound(i, SoundEvent::Happy);
                self.check_achievements(i);
            }
            self.sync_decor();
            self.save_now();
        }
        self.reschedule();
    }

    pub fn popup_by_hwnd(&self, h: HWND) -> Option<usize> {
        self.popups.iter().position(|p| p.win.hwnd == h)
    }

    /// Click on a popup. Returns: event handled.
    pub fn popup_click(&mut self, idx: usize) {
        match self.popups[idx].kind {
            PopKind::Gift => self.open_gift(),
            _ => {
                self.popups.remove(idx);
                self.layout_bubbles();
            }
        }
    }

    pub fn popup_is_draggable(&self, idx: usize) -> bool {
        matches!(self.popups[idx].kind, PopKind::Note | PopKind::Meme)
    }

    pub fn close_popup(&mut self, idx: usize) {
        if !matches!(self.popups[idx].kind, PopKind::Gift) {
            self.popups.remove(idx);
        }
    }

    /// Fades and expiry times, then set the next popup timer.
    pub fn on_popup_timer(&mut self) {
        let now = unix_now();
        self.popups.retain(|p| match p.kind {
            PopKind::Bubble { until } => now < until,
            _ => true,
        });
        self.layout_bubbles();
        self.schedule_popups();
    }

    fn schedule_popups(&mut self) {
        let now = unix_now();
        let mut ms: Option<u32> = None;
        for p in &self.popups {
            let m = match p.kind {
                PopKind::Bubble { until } => (((until - now) * 1000.0).max(10.0)) as u32,
                _ => continue,
            };
            ms = Some(ms.map_or(m, |x: u32| x.min(m)));
        }
        match ms {
            Some(m) => {
                if m != self.pop_ms {
                    unsafe { SetTimer(self.main, T_POP, m, None) };
                    self.pop_ms = m;
                }
            }
            None => {
                unsafe { KillTimer(self.main, T_POP) };
                self.pop_ms = 0;
            }
        }
    }

    // ------------------------------------------------------------------ Schedule

    /// Alarm, reminders, gift, focus end.
    pub fn on_sched(&mut self) {
        let now = unix_now();
        let fired = timers::due_alarms(&mut self.cfg.alarms, now as i64);
        for &a in &fired {
            let label = self.cfg.alarms[a].label.clone();
            let msg = self.i18n.fmt("alarm.ring", &[("label", &label)]);
            self.alert(Notice::with(Icon::Bell, &msg));
        }
        if !fired.is_empty() {
            self.save_config(|c, me| c.alarms = me.alarms.clone());
        }
        for r in timers::due_reminders(&mut self.cfg.reminders, now) {
            let label = self.cfg.reminders[r].label.clone();
            let msg = self.i18n.fmt("alarm.reminder", &[("label", &label)]);
            self.alert(Notice::with(Icon::Bell, &msg));
        }
        let focus_over = self.cfg.focus.until_unix.is_some_and(|t| t as f64 <= now);
        if self.focus.tick(now) || focus_over {
            self.set_focus(None);
            let msg = tr(&self.i18n, self.lang, "focus.done").to_string();
            self.alert(Notice::with(Icon::Clock, &msg));
            if !self.pets.is_empty() {
                self.stat(0, StatKind::FocusDone);
            }
        }
        if self.save.gift_ready(now as i64, &self.cfg.gifts) {
            self.spawn_gift();
        }
        self.reschedule();
    }

    fn alert(&mut self, msg: Notice) {
        let who = if self.pets.is_empty() { None } else { Some(0) };
        self.notify(who, msg, 15.0);
        if let Some(i) = who
            && self.cfg.sound.animal_sounds
        {
            self.play_sound(i, SoundEvent::Happy);
        }
    }

    pub fn reschedule(&mut self) {
        let now = unix_now();
        let mut next = f64::MAX;
        for a in self.cfg.alarms.iter().filter(|a| a.enabled) {
            next = next.min(a.at_unix as f64);
        }
        for r in self.cfg.reminders.iter().filter(|r| r.enabled) {
            if let Some(t) = r.next_at {
                next = next.min(t);
            }
        }
        if self.focus.active(now) {
            next = next.min(now + self.focus.remaining_secs(now));
        }
        let gift_shown = self.popups.iter().any(|p| matches!(p.kind, PopKind::Gift));
        if !gift_shown {
            self.save.gift_ready(now as i64, &self.cfg.gifts);
            // Overdue (no pet on the floor): try again in 3 s
            next = next.min((self.save.next_gift_at as f64).max(now + 3.0));
        }
        let ms = ((next - now) * 1000.0).clamp(500.0, 6.0 * 3600.0 * 1000.0) as u32;
        unsafe { SetTimer(self.main, T_SCHED, ms, None) };
    }

    // ------------------------------------------------------------------ Mouse on pet

    pub fn pet_mouse(&mut self, i: usize, msg: u32) {
        let (cx, cy) = desktop::cursor_pos();
        let p = &mut self.pets[i];
        match msg {
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::SetCapture(p.win.hwnd) };
                let off = (cx - p.pet.body.x as i32, cy - p.pet.body.y as i32);
                p.drag = Some(Drag { off, start: (cx, cy), moved: false });
            }
            WM_MOUSEMOVE => {
                if let Some(d) = &mut p.drag {
                    let dist = (cx - d.start.0).abs().max((cy - d.start.1).abs());
                    if !d.moved && dist > 4 {
                        d.moved = true;
                        p.mouse.push_back(MouseEvent::GrabStart);
                        self.wake();
                    }
                }
                // Merely hovering does nothing: petting happens on click (MouseEvent::Click).
            }
            WM_LBUTTONUP => {
                unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture() };
                if let Some(d) = p.drag.take() {
                    if d.moved {
                        p.mouse.push_back(MouseEvent::GrabMove { x: (cx - d.off.0) as f32, y: (cy - d.off.1) as f32 });
                        p.mouse.push_back(MouseEvent::GrabEnd);
                    } else {
                        p.mouse.push_back(MouseEvent::Click);
                    }
                    self.wake();
                }
            }
            WM_CAPTURECHANGED => {
                if let Some(d) = p.drag.take()
                    && d.moved
                {
                    p.mouse.push_back(MouseEvent::GrabEnd);
                    self.wake();
                }
            }
            WM_RBUTTONUP
                if self.cfg.mouse.context_menu => {
                    p.mouse.push_back(MouseEvent::RightClick { x: cx as f32, y: cy as f32 });
                    self.wake();
                }
            _ => {}
        }
    }

    // ------------------------------------------------------------------ Menus

    fn t(&self, key: &'static str) -> String {
        tr(&self.i18n, self.lang, key).to_string()
    }

    fn add(&mut self, menu: HMENU, cmd: Cmd, label: &str, flags: u32) {
        self.menu_cmds.push(cmd);
        let id = 1000 + self.menu_cmds.len() - 1;
        unsafe { AppendMenuW(menu, MF_STRING | flags, id, wide(label).as_ptr()) };
    }

    fn sub(menu: HMENU, sub: HMENU, label: &str) {
        unsafe { AppendMenuW(menu, MF_POPUP, sub as usize, wide(label).as_ptr()) };
    }

    fn sep(menu: HMENU) {
        unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null()) };
    }

    fn name_of(&self, kind: &str, id: &str, key: &str) -> String {
        let k = if key.is_empty() { format!("{kind}.{id}") } else { key.to_string() };
        tr(&self.i18n, self.lang, &k).to_string()
    }

    fn common_items(&mut self, m: HMENU) {
        let now = unix_now();
        if self.focus.active(now) {
            let l = format!("{} ({})", self.t("menu.focus_stop"), mmss(self.focus.remaining_secs(now)));
            self.add(m, Cmd::FocusStop, &l, 0);
        } else {
            let l = self.t("menu.focus_start");
            self.add(m, Cmd::FocusStart, &l, 0);
        }
        let l = if self.cfg.sound.muted { self.t("menu.unmute") } else { self.t("menu.mute") };
        self.add(m, Cmd::ToggleMute, &l, 0);
        let upd = match &self.upd.found {
            Some(update::Found::Available(v)) => Some(("update.menu_install", v.clone())),
            Some(update::Found::Ready(v)) => Some(("update.menu_restart", v.clone())),
            None => None,
        };
        if let Some((key, v)) = upd {
            let l = self.i18n.fmt(key, &[("version", &v)]);
            self.add(m, Cmd::Update, &l, 0);
        }
    }

    // ------------------------------------------------------------------ Updates (logic in `update`)

    pub fn on_update_timer(&mut self) {
        let fs = desktop::fullscreen_state();
        let busy = self.focus.active(unix_now()) || fs.system_busy || fs.monitor.is_some();
        let next = self.upd.on_timer(self.main, &self.cfg.updates, busy);
        unsafe { SetTimer(self.main, update::T_UPDATE, next, None) };
    }

    pub fn on_update_result(&mut self) {
        let Some((key, v)) = self.upd.on_result() else { return };
        // No bubble during focus mode; the menu entry is there anyway.
        if !self.focus.active(unix_now()) {
            let msg = self.i18n.fmt(key, &[("version", &v)]);
            let who = if self.pets.is_empty() { None } else { Some(0) };
            self.notify(who, Notice::with(Icon::Download, &msg), 12.0);
        }
    }

    /// Builds the menu (inside the borrow), display happens outside (modal loop).
    pub fn build_menu(&mut self, req: &MenuReq) -> HMENU {
        self.menu_cmds.clear();
        let m = unsafe { CreatePopupMenu() };
        match *req {
            MenuReq::Pet(id, ..) => {
                let Some(i) = self.pet_index(id) else { return m };
                if self.cfg.mouse.pet {
                    let l = self.t("menu.pet");
                    self.add(m, Cmd::Stroke(id), &l, 0);
                }
                if self.cfg.mouse.feed {
                    let food = unsafe { CreatePopupMenu() };
                    let foods: Vec<_> = self
                        .catalog
                        .items
                        .iter()
                        .filter(|it| it.kind == companion_core::ItemKind::Food && self.save.owns(&it.id))
                        .map(|it| (it.id.clone(), it.name_key.clone()))
                        .collect();
                    if foods.is_empty() {
                        let l = self.t("menu.no_food");
                        unsafe { AppendMenuW(food, MF_STRING | MF_GRAYED, 0, wide(&l).as_ptr()) };
                    }
                    for (fid, key) in foods {
                        let l = format!("{} ({})", self.name_of("item", &fid, &key), self.save.owned.get(&fid).copied().unwrap_or(0));
                        self.add(food, Cmd::Feed(id, fid), &l, 0);
                    }
                    Self::sub(m, food, &self.t("menu.feed"));
                }
                let acc = unsafe { CreatePopupMenu() };
                let worn = self.cfg.pets.get(i).map(|p| p.accessories.clone()).unwrap_or_default();
                let owned: Vec<_> = self
                    .catalog
                    .items
                    .iter()
                    .filter(|it| it.kind == companion_core::ItemKind::Accessory && self.save.owns(&it.id))
                    .map(|it| (it.id.clone(), it.name_key.clone()))
                    .collect();
                if owned.is_empty() {
                    let l = self.t("menu.none");
                    unsafe { AppendMenuW(acc, MF_STRING | MF_GRAYED, 0, wide(&l).as_ptr()) };
                }
                for (aid, key) in owned {
                    let l = self.name_of("item", &aid, &key);
                    let flags = if worn.contains(&aid) { MF_CHECKED } else { 0 };
                    self.add(acc, Cmd::ToggleAcc(id, aid), &l, flags);
                }
                Self::sub(m, acc, &self.t("menu.accessories"));
                if self.popups.iter().any(|p| matches!(p.kind, PopKind::Gift)) {
                    let l = self.t("gift.open");
                    self.add(m, Cmd::OpenGift, &l, 0);
                }
                Self::sep(m);
                self.common_items(m);
                Self::sep(m);
                let l = self.t("menu.this_pet");
                self.add(m, Cmd::RemovePet(id), &l, 0);
                let l = self.t("menu.settings");
                self.add(m, Cmd::Settings, &l, 0);
            }
            MenuReq::Tray => {
                let addm = unsafe { CreatePopupMenu() };
                let animals: Vec<_> = self.catalog.animals.iter().map(|a| (a.id.clone(), a.name_key.clone())).collect();
                let full = self.cfg.pets.len() >= companion_core::config::MAX_PETS;
                for (aid, key) in animals {
                    let l = self.name_of("animal", &aid, &key);
                    self.add(addm, Cmd::AddPet(aid), &l, if full { MF_GRAYED } else { 0 });
                }
                let title = if full { self.t("menu.add_pet_full") } else { self.t("menu.add_pet") };
                Self::sub(m, addm, &title);
                let rem = unsafe { CreatePopupMenu() };
                let pets: Vec<_> = self.pets.iter().map(|p| (p.pet.id, p.animal.clone())).collect();
                for (n, (pid, aid)) in pets.into_iter().enumerate() {
                    let custom = self.cfg.pets.get(n).map(|c| c.name.clone()).unwrap_or_default();
                    let key = self.catalog.animal(&aid).map(|a| a.name_key.clone()).unwrap_or_default();
                    let l = if custom.is_empty() { format!("{} {}", self.name_of("animal", &aid, &key), n + 1) } else { custom };
                    self.add(rem, Cmd::RemovePet(pid), &l, 0);
                }
                Self::sub(m, rem, &self.t("menu.remove_pet"));
                Self::sep(m);
                let l = if self.paused { self.t("menu.resume") } else { self.t("menu.pause") };
                self.add(m, Cmd::TogglePause, &l, 0);
                self.common_items(m);
                if self.popups.iter().any(|p| matches!(p.kind, PopKind::Gift)) {
                    let l = self.t("gift.open");
                    self.add(m, Cmd::OpenGift, &l, 0);
                }
                Self::sep(m);
                let l = self.t("menu.settings");
                self.add(m, Cmd::Settings, &l, 0);
            }
        }
        let l = self.t("menu.quit");
        self.add(m, Cmd::Quit, &l, 0);
        m
    }

    /// Executes a menu command. `false` = quit.
    pub fn run_cmd(&mut self, id: usize) -> bool {
        let Some(cmd) = id.checked_sub(1000).and_then(|i| self.menu_cmds.get(i)).cloned() else { return true };
        match cmd {
            Cmd::Stroke(pid) => {
                if let Some(i) = self.pet_index(pid) {
                    self.pets[i].mouse.push_back(MouseEvent::Stroke);
                }
            }
            Cmd::Feed(pid, food) => {
                if let Some(i) = self.pet_index(pid)
                    && self.save.consume(&food)
                {
                    self.pets[i].mouse.push_back(MouseEvent::Feed);
                    self.save_later();
                }
            }
            Cmd::ToggleAcc(pid, item) => {
                if let (Some(i), Some(slot)) = (self.pet_index(pid), self.catalog.item(&item).and_then(|it| it.slot))
                    && let Some(pc) = self.cfg.pets.get_mut(i)
                {
                    let had = pc.accessories.contains(&item);
                    let cat = &self.catalog;
                    pc.accessories.retain(|a| cat.item(a).and_then(|it| it.slot) != Some(slot));
                    if !had {
                        pc.accessories.push(item);
                    }
                    self.save_config(|c, me| c.pets = me.pets.clone());
                    self.reconcile_pets();
                }
            }
            Cmd::OpenGift => self.open_gift(),
            Cmd::FocusStart => {
                let mins = self.cfg.focus.default_minutes as f32;
                self.set_focus(Some(unix_now() as i64 + (mins * 60.0) as i64));
                let msg = self.i18n.fmt("focus.active", &[("time", &mmss(mins as f64 * 60.0))]);
                let who = if self.pets.is_empty() { None } else { Some(0) };
                self.notify(who, Notice::with(Icon::Clock, &msg), 4.0);
            }
            Cmd::FocusStop => self.set_focus(None),
            Cmd::ToggleMute => {
                self.cfg.sound.muted = !self.cfg.sound.muted;
                self.cfgs.clear();
                if self.cfg.sound.muted {
                    self.sound.stop();
                }
                self.save_config(|c, me| c.sound.muted = me.sound.muted);
            }
            Cmd::TogglePause => {
                self.paused = !self.paused;
                self.last_update = Instant::now();
                self.wake();
            }
            Cmd::AddPet(_) if self.cfg.pets.len() >= companion_core::config::MAX_PETS => {}
            Cmd::AddPet(animal) => {
                let pc = PetConfig::new_random(&animal, &self.catalog, &mut self.rng);
                self.cfg.pets.push(pc);
                self.save_config(|c, me| c.pets = me.pets.clone());
                self.reconcile_pets();
            }
            Cmd::RemovePet(pid) => {
                if let Some(i) = self.pet_index(pid) {
                    self.pets.remove(i);
                    if i < self.cfg.pets.len() {
                        self.cfg.pets.remove(i);
                    }
                    self.save_config(|c, me| c.pets = me.pets.clone());
                    self.update_tray_icon();
                }
            }
            Cmd::Settings => self.open_settings(),
            Cmd::Update => self.upd.install_now(),
            Cmd::Quit => return false,
        }
        self.wake();
        true
    }

    pub fn open_settings(&mut self) {
        if let Some(c) = &mut self.settings
            && matches!(c.try_wait(), Ok(None))
        {
            return;
        }
        let exe = std::env::current_exe().ok().map(|p| p.with_file_name("companions-settings.exe"));
        self.settings = exe.and_then(|p| Command::new(p).spawn().ok());
        if let Some(c) = &self.settings {
            unsafe { AllowSetForegroundWindow(c.id()) };
        }
    }

    // ------------------------------------------------------------------ Tray

    pub fn add_tray(&mut self) {
        unsafe { Shell_NotifyIconW(NIM_ADD, &self.tray) };
    }

    /// Tray icon = app icon (resource 1, size matching the system DPI).
    fn update_tray_icon(&mut self) {
        if !self.tray.hIcon.is_null() {
            return;
        }
        let icon = unsafe {
            let hinst = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null());
            let cx = GetSystemMetrics(SM_CXSMICON);
            let cy = GetSystemMetrics(SM_CYSMICON);
            LoadImageW(hinst, std::ptr::without_provenance::<u16>(1), IMAGE_ICON, cx, cy, LR_DEFAULTCOLOR) as HICON
        };
        if icon.is_null() {
            return;
        }
        self.tray.hIcon = icon;
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &self.tray) };
    }

    pub fn shutdown(&mut self) {
        self.save_now();
        self.sound.stop();
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.tray);
        }
        self.popups.clear();
        self.fx.clear();
        self.pets.clear();
    }
}

fn toml_load_save(path: &std::path::Path) -> SaveState {
    SaveState::load(path).unwrap_or_default()
}
