//! Window content: navigation, tabs, 8-bit building blocks (box, ON/OFF, steps, button).

use crate::data::{self, Store};
use crate::images::{Sprite, Sprites};
use companion_core::config::{MAX_PETS, PetConfig};
use companion_core::{Alarm, Catalog, Config, ItemKind, Rarity, Reminder, Rng};
use gpui::{
    AnyElement, BoxShadow, ClickEvent, Context, Div, ElementId, FocusHandle, FontWeight, Hsla, KeyDownEvent,
    PathPromptOptions, Role, Rgba, ScrollHandle, SharedString, Stateful, Subscription, Toggled, Window,
    WindowControlArea, actions, div, img, point, prelude::*, px, rgb,
};

actions!(companions_settings, [FocusNext, FocusPrev]);

pub const WIN_W: f32 = 900.0;
pub const WIN_H: f32 = 640.0;
/// Content width on the right: window - frame - navigation - gaps
const MAIN_W: f32 = WIN_W - 8.0 - 204.0 - 18.0 - 24.0;
const HALF_W: f32 = (MAIN_W - 20.0) / 2.0;
/// Wardrobe tile width: five per row, wide enough that long German names (e.g. "Heiligenschein") stay on one line.
const TILE_W: f32 = 114.0;
/// Color tile width: four per row, so long variant names (e.g. "Schwedenente") stay on one line.
const COLOR_W: f32 = 140.0;

// Colors of the retro 8-bit style
const BG: u32 = 0x1d2142;
const PANEL: u32 = 0x2b3163;
const PANEL2: u32 = 0x3a4280;
const TEXT: u32 = 0xf4f1e6;
const SOFT: u32 = 0xb9bde0;
const YELLOW: u32 = 0xffd23f;
const CORAL: u32 = 0xff7a5c;
const GREEN: u32 = 0x7ee081;
const NAV: u32 = 0x151834;
const OFF: u32 = 0x555a86;
const SEL: u32 = 0x2d2a3e;
const BLACK: u32 = 0x000000;

const PIX: &str = "Pixelify Sans";
// Silkscreen only from 16 px up (integer grid): below that "C" is hard to tell from "O".
const SILK: &str = "Silkscreen";

fn c(hex: u32) -> Rgba {
    rgb(hex)
}

fn hsla(hex: u32) -> Hsla {
    rgb(hex).into()
}

fn rarity_color(r: Rarity) -> u32 {
    match r {
        Rarity::Common => 0xc9c9c9,
        Rarity::Uncommon => GREEN,
        Rarity::Rare => 0x59a6ff,
        Rarity::Epic => 0xff6fd0,
        Rarity::Legendary => 0xffa53a,
        Rarity::Exotic => 0x3ff2e0,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Pets,
    Wardrobe,
    Behavior,
    Focus,
    Sound,
    System,
    Achievements,
}

const TABS: [(Tab, &str); 7] = [
    (Tab::Pets, "ui.tab.pets"),
    (Tab::Wardrobe, "ui.tab.wardrobe"),
    (Tab::Behavior, "ui.tab.behavior"),
    (Tab::Focus, "ui.tab.focus"),
    (Tab::Sound, "ui.tab.sound"),
    (Tab::System, "ui.tab.system"),
    (Tab::Achievements, "ui.tab.achievements"),
];

/// Text field currently being edited.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    AlarmTime(usize),
    AlarmLabel(usize),
    RemMinutes(usize),
    RemLabel(usize),
}

type Flag = fn(&mut Config) -> &mut bool;

pub struct SettingsView {
    store: Store,
    sprites: Sprites,
    tab: Tab,
    root_focus: FocusHandle,
    edit_focus: FocusHandle,
    edit: Option<(Field, String)>,
    wardrobe_pet: usize,
    scroll: ScrollHandle,
    /// Whether the one-second tick for the remaining focus time is running (only while the focus tab is open and a timer is active).
    ticking: bool,
    /// Scroll values of the last render (height, max, offset), for the custom scrollbar.
    last_scroll: (f32, f32, f32),
    /// Result of "Check now" (one line of `companions-update.exe`), `None` = not asked.
    upd: Option<SharedString>,
    upd_busy: bool,
    /// Rolls the color variant and tint of new pets.
    rng: Rng,
    _subs: Vec<Subscription>,
}

impl SettingsView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let store = Store::load();
        let sprites = Sprites::load(&store.catalog, window.scale_factor());
        let root_focus = cx.focus_handle();
        let edit_focus = cx.focus_handle();
        window.focus(&root_focus, cx);
        let subs = vec![cx.on_blur(&edit_focus, window, |this, _, cx| {
            this.commit_edit();
            cx.notify();
        })];
        window.set_window_title(&store.t("ui.window_title"));
        SettingsView {
            store,
            sprites,
            tab: Tab::Pets,
            root_focus,
            edit_focus,
            edit: None,
            wardrobe_pet: 0,
            scroll: ScrollHandle::new(),
            ticking: false,
            last_scroll: (0.0, 0.0, 0.0),
            upd: None,
            upd_busy: false,
            rng: Rng::new(
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64),
            ),
            _subs: subs,
        }
    }

    fn t(&self, key: &str) -> SharedString {
        self.store.i18n.get(key).to_string().into()
    }

    fn tf(&self, key: &str, args: &[(&str, &str)]) -> SharedString {
        self.store.i18n.fmt(key, args).into()
    }

    // ---------- Building blocks ----------

    /// Focusable element, triggered by click/Enter/Space, with a visible focus state.
    fn button(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        cx: &mut Context<Self>,
        f: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .tab_index(0)
            .role(Role::Button)
            .aria_label(label)
            .cursor_pointer()
            .focus_visible(|s| s.border_color(c(YELLOW)).border_dashed())
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                f(this, window, cx);
                cx.notify();
            }))
    }

    /// Coral-colored button with a hard shadow.
    fn pbtn(
        &self,
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        bg: u32,
        cx: &mut Context<Self>,
        f: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let text = text.into();
        self.button(id, text.clone(), cx, f)
            .flex_none()
            .px(px(8.))
            .py(px(2.))
            .bg(c(bg))
            .text_color(c(0x1d0f0b))
            .border_3()
            .border_color(c(BLACK))
            .shadow(vec![BoxShadow::new(px(3.), px(3.), hsla(BLACK))])
            .active(|s| s.shadow(vec![]))
            .font_family(SILK)
            .text_size(px(16.))
            .child(text)
    }

    fn disabled_btn(&self, text: impl Into<SharedString>) -> Div {
        div()
            .flex_none()
            .px(px(8.))
            .py(px(2.))
            .bg(c(OFF))
            .text_color(c(0xe2e3f3))
            .border_3()
            .border_color(c(BLACK))
            .font_family(SILK)
            .text_size(px(16.))
            .child(text.into())
    }

    /// ON/OFF box.
    fn switch_box(
        &self,
        id: impl Into<ElementId>,
        label: SharedString,
        on: bool,
        cx: &mut Context<Self>,
        f: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let txt = if on { self.t("ui.on") } else { self.t("ui.off") };
        self.button(id, label, cx, f)
            .role(Role::Switch)
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .flex_none()
            .w(px(66.))
            .h(px(28.))
            .border_3()
            .border_color(c(BLACK))
            .bg(c(if on { GREEN } else { OFF }))
            .text_color(c(if on { 0x10301a } else { 0xffffff }))
            .flex()
            .items_center()
            .justify_center()
            .font_family(SILK)
            .text_size(px(16.))
            .child(txt)
    }

    /// Row: text + ON/OFF for a config switch.
    fn toggle(&mut self, id: &'static str, key: &str, flag: Flag, cx: &mut Context<Self>) -> Div {
        let on = *flag(&mut self.store.cfg);
        let label = self.t(key);
        let flip = move |this: &mut Self| {
            this.store.edit_cfg(|c| {
                let b = flag(c);
                *b = !*b;
            })
        };
        // The text is clickable like a <label> (not separately focusable, the box is)
        let text = div()
            .id(SharedString::from(format!("{id}-label")))
            .flex_1()
            .min_w_0()
            .cursor_pointer()
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                flip(this);
                cx.notify();
            }))
            .child(label.clone());
        self.opt_row().child(text).child(self.switch_box(id, label, on, cx, move |this, _, _| flip(this)))
    }

    fn opt_row(&self) -> Div {
        div().flex().items_center().gap(px(10.)).py(px(4.))
    }

    /// Box with a title on its edge.
    fn panel(&self, title: SharedString) -> Div {
        // Top edge as its own child: gpui paints the border over the children, so the title
        // on the edge would otherwise be struck through.
        div()
            .relative()
            .mt(px(16.))
            .mb(px(12.))
            .bg(c(PANEL))
            .border_l_3()
            .border_r_3()
            .border_b_3()
            .border_color(c(TEXT))
            .shadow(vec![BoxShadow::new(px(4.), px(4.), hsla(BLACK))])
            .px(px(12.))
            .pt(px(22.))
            .pb(px(10.))
            .child(div().absolute().top(px(0.)).left(px(-3.)).right(px(-3.)).h(px(3.)).bg(c(TEXT)))
            .child(
                div()
                    .absolute()
                    .top(px(-14.))
                    .left(px(8.))
                    .h(px(30.))
                    .flex()
                    .items_center()
                    .bg(c(BG))
                    .border_3()
                    .border_color(c(TEXT))
                    .px(px(6.))
                    .font_family(SILK)
                    .text_size(px(16.))
                    .child(title.to_uppercase()),
            )
    }

    fn h1(&self, text: SharedString) -> Div {
        div()
            .font_weight(FontWeight::BOLD)
            .text_size(px(28.))
            .text_color(c(YELLOW))
            .mb(px(6.))
            .child(text)
    }

    /// Step buttons (e.g. size 1x to 6x).
    fn step_btn(
        &self,
        id: impl Into<ElementId>,
        text: String,
        pressed: bool,
        aria: SharedString,
        cx: &mut Context<Self>,
        f: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        self.button(id, aria, cx, f)
            .role(Role::Button)
            .aria_toggled(if pressed { Toggled::True } else { Toggled::False })
            .w(px(38.))
            .h(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .border_3()
            .border_color(c(BLACK))
            .bg(c(if pressed { YELLOW } else { OFF }))
            .text_color(c(if pressed { BG } else { TEXT }))
            .child(text)
    }

    fn sprite(&self, s: &Sprite) -> AnyElement {
        img(s.img.clone()).w(s.w).h(s.h).flex_none().into_any_element()
    }

    /// Placeholder image while an item has no graphic yet.
    fn placeholder(&self, name: &str, size: f32) -> AnyElement {
        let letters: String = name.chars().take(2).collect::<String>().to_uppercase();
        div()
            .size(px(size))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .bg(c(PANEL2))
            .border_2()
            .border_color(c(BLACK))
            .font_family(SILK)
            .text_size(px(16.))
            .child(letters)
            .into_any_element()
    }

    fn item_image(&self, id: &str, name: &str, size: f32) -> AnyElement {
        match self.sprites.items.get(id) {
            Some(s) => self.sprite(s),
            None => self.placeholder(name, size),
        }
    }

    /// Redraw once per second while the focus timer is running and visible.
    fn tick(&mut self, cx: &mut Context<Self>) {
        if self.ticking {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(1)).await;
            this.update(cx, |this, cx| {
                this.ticking = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    // ---------- Text fields ----------

    fn start_edit(&mut self, f: Field, initial: String, window: &mut Window, cx: &mut Context<Self>) {
        self.commit_edit();
        self.edit = Some((f, initial));
        window.focus(&self.edit_focus, cx);
    }

    fn commit_edit(&mut self) {
        let Some((f, buf)) = self.edit.take() else { return };
        let buf = buf.trim().to_string();
        self.store.edit_cfg(|c| match f {
            Field::AlarmTime(i) => {
                if let (Some(a), Some((h, m))) = (c.alarms.get_mut(i), data::parse_hm(&buf)) {
                    a.at_unix = data::next_at(h, m);
                }
            }
            Field::AlarmLabel(i) => {
                if let Some(a) = c.alarms.get_mut(i).filter(|_| !buf.is_empty()) {
                    a.label = buf;
                }
            }
            Field::RemMinutes(i) => {
                if let (Some(r), Ok(m)) = (c.reminders.get_mut(i), buf.parse::<f32>()) {
                    r.every_minutes = m.clamp(1.0, 1440.0);
                }
            }
            Field::RemLabel(i) => {
                if let Some(r) = c.reminders.get_mut(i).filter(|_| !buf.is_empty()) {
                    r.label = buf;
                }
            }
        });
    }

    fn on_edit_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some((_, buf)) = self.edit.as_mut() else { return };
        let k = &ev.keystroke;
        match k.key.as_str() {
            "enter" => {
                self.commit_edit();
                window.focus(&self.root_focus, cx);
            }
            "escape" => {
                self.edit = None;
                window.focus(&self.root_focus, cx);
            }
            "backspace" => {
                buf.pop();
            }
            _ => {
                if let Some(ch) = k.key_char.as_deref()
                    && !k.modifiers.control
                    && buf.chars().count() < 60
                {
                    buf.push_str(ch);
                }
            }
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// Text field: shown as a button, editable after click/Enter.
    fn field(&self, f: Field, value: String, aria: SharedString, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let base = |d: Stateful<Div>| {
            d.w(px(width))
                .h(px(30.))
                .flex_none()
                .flex()
                .items_center()
                .px(px(6.))
                .bg(c(NAV))
                .text_color(c(TEXT))
                .border_3()
                .border_color(c(SOFT))
                .overflow_hidden()
                .whitespace_nowrap()
        };
        if let Some((ef, buf)) = &self.edit
            && *ef == f
        {
            return base(div().id(("edit", width as usize)))
                .track_focus(&self.edit_focus)
                .role(Role::TextInput)
                .aria_label(aria)
                .aria_description(self.t("ui.focus.edit_hint"))
                .border_color(c(YELLOW))
                .on_key_down(cx.listener(Self::on_edit_key))
                .child(format!("{buf}_"))
                .into_any_element();
        }
        let id: ElementId = match f {
            Field::AlarmTime(i) => ("at", i).into(),
            Field::AlarmLabel(i) => ("al", i).into(),
            Field::RemMinutes(i) => ("rm", i).into(),
            Field::RemLabel(i) => ("rl", i).into(),
        };
        let init = value.clone();
        base(self.button(id, aria, cx, move |this, window, cx| this.start_edit(f, init.clone(), window, cx)))
            .role(Role::TextInput)
            .child(value)
            .into_any_element()
    }

    // ---------- Window ----------

    fn titlebar(&self, scale: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let icon = self.sprites.app_icon.clone();
        // The controls must NOT sit inside the drag area: gpui's Windows hit test returns the
        // first registered control area under the cursor, and a parent registers before its
        // children, so a Drag parent would answer HTCAPTION over X/_ and swallow the click
        // in the native move loop.
        let ctl = |this: &Self, id: &'static str, glyph: &'static [&'static str; 7], aria: SharedString, area, hover: (u32, u32), cx: &mut Context<Self>| {
            this.button(id, aria, cx, move |_, window, _| match area {
                WindowControlArea::Close => window.remove_window(),
                _ => window.minimize_window(),
            })
            .group(id)
            .window_control_area(area)
            .size(px(32.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .border_2()
            .border_color(c(BG))
            .hover(move |s| s.bg(c(hover.0)).border_color(c(BLACK)))
            .active(|s| s.bg(c(BLACK)).border_color(c(BLACK)))
            .child(pixel_glyph(id, glyph, scale, hover.1))
        };
        div()
            .id("titlebar")
            .h(px(40.))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(4.))
            .pr(px(4.))
            .bg(c(YELLOW))
            .text_color(c(BG))
            .border_b_4()
            .border_color(c(BLACK))
            .child(
                div()
                    .id("titlebar-drag")
                    .window_control_area(WindowControlArea::Drag)
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .pl(px(6.))
                    .children(icon.map(|s| img(s.img.clone()).w(s.w).h(s.h).flex_none().into_any_element()))
                    .child(div().font_family(SILK).text_size(px(16.)).child(self.t("ui.window_title").to_uppercase())),
            )
            .child(ctl(self, "min", &GLYPH_MIN, self.t("ui.minimize"), WindowControlArea::Min, (BG, YELLOW), cx))
            .child(ctl(self, "close", &GLYPH_CLOSE, self.t("ui.close"), WindowControlArea::Close, (CORAL, BLACK), cx))
    }

    fn nav(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut nav = div()
            .id("nav")
            .role(Role::TabList)
            .aria_label(self.t("ui.menu"))
            .w(px(200.))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(2.))
            .px(px(10.))
            .py(px(14.))
            .bg(c(NAV))
            .border_r_4()
            .border_color(c(BLACK));
        for (i, (tab, key)) in TABS.iter().enumerate() {
            let sel = self.tab == *tab;
            let tab = *tab;
            let label = self.t(key);
            nav = nav.child(
                self.button(("tab", i), label.clone(), cx, move |this, _, _| {
                    this.commit_edit();
                    this.tab = tab;
                    this.scroll.set_offset(point(px(0.), px(0.)));
                    this.last_scroll = (-1.0, 0.0, 0.0);
                })
                .role(Role::Tab)
                .aria_selected(sel)
                .flex()
                .items_center()
                .gap(px(8.))
                .py(px(4.))
                .px(px(4.))
                .border_2()
                .border_color(c(NAV))
                .text_size(px(20.))
                .text_color(c(if sel { YELLOW } else { SOFT }))
                .hover(|s| s.text_color(c(if sel { YELLOW } else { TEXT })))
                .child(arrow(sel))
                .child(label),
            );
        }
        let coins = self.store.save.coins.to_string();
        nav = nav.child(div().flex_1()).child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .p(px(6.))
                .text_size(px(20.))
                .text_color(c(YELLOW))
                .child(coin())
                .child(div().id("coins").aria_label(self.tf("shop.coins", &[("coins", &coins)])).child(coins)),
        );
        let lang = self.store.cfg.language.clone();
        let mut row = div().id("lang").role(Role::Group).aria_label(self.t("settings.language")).flex().gap(px(6.)).p(px(6.));
        for code in ["de", "en"] {
            let on = lang == code;
            row = row.child(
                self.button(("lang", code.as_bytes()[0] as usize), code.to_uppercase(), cx, move |this, window, _| {
                    this.store.edit_cfg(|c| c.language = code.into());
                    this.store.reload_lang();
                    window.set_window_title(&this.store.t("ui.window_title"));
                })
                .role(Role::Button)
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .px(px(8.))
                .py(px(2.))
                .border_2()
                .border_color(c(SOFT))
                .bg(c(if on { SOFT } else { NAV }))
                .text_color(c(if on { NAV } else { SOFT }))
                .font_family(SILK)
                .text_size(px(16.))
                .child(code.to_uppercase()),
            );
        }
        nav.child(row)
    }

    // ---------- Tabs ----------

    fn tab_pets(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut grid = div().flex().flex_wrap().gap(px(10.));
        let ids: Vec<(String, String)> =
            self.store.catalog.animals.iter().map(|a| (a.id.clone(), a.name_key.clone())).collect();
        for (i, (id, key)) in ids.iter().enumerate() {
            let n = self.store.cfg.pets.iter().filter(|p| &p.animal == id).count();
            let on = n > 0;
            let name = self.t(key);
            let img_el = match self.sprites.animals.get(id) {
                Some(s) => self.sprite(s),
                None => self.placeholder(&name, 96.0),
            };
            let pid = id.clone();
            grid = grid.child(
                self.button(("pet", i), name.clone(), cx, move |this, _, _| {
                    let pid = pid.clone();
                    let rng = &mut this.rng;
                    this.store.edit_cfg_with(|c, cat| {
                        if c.pets.iter().any(|p| p.animal == pid) {
                            c.pets.retain(|p| p.animal != pid);
                        } else if c.pets.len() < MAX_PETS {
                            c.pets.push(PetConfig::new_random(&pid, cat, rng));
                        }
                    });
                })
                .role(Role::CheckBox)
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .w(px(152.))
                .flex()
                .flex_col()
                .items_center()
                .p(px(6.))
                .bg(c(if on { SEL } else { NAV }))
                .border_3()
                .border_color(c(if on { YELLOW } else { BLACK }))
                .child(div().opacity(if on { 1.0 } else { 0.35 }).child(img_el))
                .child(
                    div()
                        .text_size(px(17.))
                        .text_color(c(if on { TEXT } else { SOFT }))
                        .child(if n > 1 { format!("{name} x{n}") } else { name.to_string() }),
                ),
            );
        }

        let mut bx = self.panel(self.t("ui.pets.count_size"));
        let total = self.store.cfg.pets.len();
        if total >= MAX_PETS {
            bx = bx.child(self.opt_row().text_color(c(YELLOW)).child(self.t("ui.pets.max")));
        }
        let selected: Vec<(String, String)> =
            ids.iter().filter(|(id, _)| self.store.cfg.pets.iter().any(|p| &p.animal == id)).cloned().collect();
        if selected.is_empty() {
            bx = bx.child(self.opt_row().text_color(c(SOFT)).child(self.t("ui.pets.count_none")));
        }
        for (row, (id, key)) in selected.iter().enumerate() {
            let n = self.store.cfg.pets.iter().filter(|p| &p.animal == id).count();
            let label = self.tf("ui.pets.count", &[("name", self.store.i18n.get(key))]);
            let mut steps = div().id(("cnt", row)).role(Role::Group).aria_label(label.clone()).flex().flex_wrap().gap(px(4.));
            for k in 1..=5usize {
                let id = id.clone();
                steps = steps.child(self.step_btn(
                    ("cnt", row * 10 + k),
                    k.to_string(),
                    n == k,
                    format!("{label}: {k}").into(),
                    cx,
                    move |this, _, _| {
                        let id = id.clone();
                        let rng = &mut this.rng;
                        this.store.edit_cfg_with(|c, cat| set_count(c, &id, k, cat, rng));
                    },
                ));
            }
            bx = bx.child(self.opt_row().child(div().flex_1().min_w_0().child(label)).child(steps));
        }
        let scale = self.store.cfg.scale;
        let size_label = self.t("ui.pets.size");
        let mut steps = div().id("size").role(Role::Group).aria_label(size_label.clone()).flex().flex_wrap().gap(px(4.));
        for k in 1..=6u32 {
            steps = steps.child(self.step_btn(
                ("size", k as usize),
                format!("{k}x"),
                (scale - k as f32).abs() < 0.01,
                format!("{size_label}: {k}x").into(),
                cx,
                move |this, _, _| this.store.edit_cfg(|c| c.scale = k as f32),
            ));
        }
        bx = bx.child(self.opt_row().child(div().flex_1().min_w_0().child(size_label)).child(steps));
        bx = bx.child(self.toggle("jitter", "ui.pets.color_jitter", |c| &mut c.color_jitter, cx));

        vec![self.h1(self.t("ui.pets.title")).into_any_element(), grid.into_any_element(), div().h(px(8.)).into_any_element(), bx.into_any_element()]
    }

    fn tab_wardrobe(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = Vec::new();
        let pets = self.store.cfg.pets.clone();
        if pets.is_empty() {
            out.push(self.h1(self.t("ui.tab.wardrobe")).into_any_element());
            out.push(div().text_color(c(SOFT)).child(self.t("ui.wardrobe.no_pets")).into_any_element());
        } else {
            let idx = self.wardrobe_pet.min(pets.len() - 1);
            self.wardrobe_pet = idx;
            let pet = &pets[idx];
            let animal_name = self
                .store
                .catalog
                .animal(&pet.animal)
                .map(|a| self.store.i18n.get(&a.name_key).to_string())
                .unwrap_or_else(|| pet.animal.clone());
            let mut name = if pet.name.is_empty() { animal_name } else { pet.name.clone() };
            if pets.len() > 1 {
                name = format!("{name} {}/{}", idx + 1, pets.len());
            }
            let len = pets.len();
            // color variants of this pet (none for mod pets without variants)
            let variants: Vec<(String, String)> = self
                .store
                .catalog
                .animal(&pet.animal)
                .map(|a| a.variants.iter().map(|v| (v.id.clone(), v.name_key.clone())).collect())
                .unwrap_or_default();
            let cur = self
                .store
                .catalog
                .animal(&pet.animal)
                .and_then(|a| a.variant(&pet.variant))
                .map(|v| v.id.clone())
                .unwrap_or_default();
            let head_img = self
                .sprites
                .variants_small
                .get(&(pet.animal.clone(), cur.clone()))
                .or_else(|| self.sprites.animals_small.get(&pet.animal))
                .map(|s| self.sprite(s));
            let head = div()
                .flex()
                .items_center()
                .gap(px(10.))
                .children(head_img)
                .child(self.h1(self.tf("ui.wardrobe.title", &[("name", &name)])).flex_1())
                .when(len > 1, |d| {
                    d.child(self.pbtn("prev", "<", SOFT, cx, move |this, _, _| {
                        this.wardrobe_pet = (this.wardrobe_pet + len - 1) % len
                    }).aria_label(self.t("ui.wardrobe.prev")))
                    .child(self.pbtn("next", ">", SOFT, cx, move |this, _, _| {
                        this.wardrobe_pet = (this.wardrobe_pet + 1) % len
                    }).aria_label(self.t("ui.wardrobe.next")))
                });
            out.push(head.into_any_element());

            // a single look (Garfield) has nothing to choose
            if variants.len() > 1 {
                let label = self.t("ui.wardrobe.color");
                let mut grid = div().id("colors").role(Role::Group).aria_label(label.clone()).flex().flex_wrap().gap(px(8.));
                for (n, (vid, key)) in variants.into_iter().enumerate() {
                    let on = vid == cur;
                    let vname = self.t(&key);
                    let pic = match self.sprites.variants.get(&(pet.animal.clone(), vid.clone())) {
                        Some(s) => self.sprite(s),
                        None => self.placeholder(&vname, 40.0),
                    };
                    grid = grid.child(
                        self.button(("color", n), vname.clone(), cx, move |this, _, _| {
                            let i = this.wardrobe_pet;
                            let vid = vid.clone();
                            this.store.edit_cfg(|c| {
                                if let Some(p) = c.pets.get_mut(i) {
                                    p.variant = vid;
                                }
                            });
                        })
                        .aria_toggled(if on { Toggled::True } else { Toggled::False })
                        .w(px(COLOR_W))
                        .min_h(px(84.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(2.))
                        .p(px(4.))
                        .bg(c(if on { PANEL2 } else { NAV }))
                        .border_3()
                        .border_color(c(if on { YELLOW } else { BLACK }))
                        .text_size(px(14.))
                        .child(pic)
                        .child(div().text_center().text_color(c(if on { YELLOW } else { TEXT })).child(vname)),
                    );
                }
                out.push(
                    self.panel(label)
                        .child(grid)
                        .child(div().mt(px(10.)).text_size(px(15.)).text_color(c(SOFT)).child(self.t("ui.wardrobe.color_hint")))
                        .into_any_element(),
                );
            }

            let mut inv = div().flex().flex_wrap().gap(px(8.));
            let acc: Vec<_> = self
                .store
                .catalog
                .items
                .iter()
                .filter(|i| i.kind == ItemKind::Accessory)
                .map(|i| (i.id.clone(), i.name_key.clone(), i.rarity, i.slot))
                .collect();
            for (n, (id, key, rarity, slot)) in acc.into_iter().enumerate() {
                let owned = self.store.save.owns(&id);
                let worn = pet.accessories.contains(&id);
                let iname = self.t(&key);
                let rname = self.t(rarity.key());
                let pic = self.item_image(&id, &iname, 48.0);
                let mut slot_el = div()
                    .id(("inv", n))
                    .w(px(TILE_W))
                    .min_h(px(100.))
                    .relative()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(2.))
                    .p(px(4.))
                    .bg(c(if worn { PANEL2 } else { NAV }))
                    .border_3()
                    .border_color(c(if owned { rarity_color(rarity) } else { 0x6b6f94 }))
                    .text_size(px(14.))
                    .child(div().opacity(if owned { 1.0 } else { 0.25 }).child(pic))
                    .child(div().text_center().text_color(c(if owned { TEXT } else { SOFT })).child(iname.clone()))
                    .when(worn, |d| d.child(div().text_color(c(YELLOW)).text_size(px(13.)).child(self.t("ui.wardrobe.worn"))));
                if owned {
                    let id2 = id.clone();
                    let aria: SharedString = format!("{iname}, {rname}").into();
                    // one per slot: take off other accessories of the same slot
                    let same_slot: Vec<String> = self
                        .store
                        .catalog
                        .items
                        .iter()
                        .filter(|x| x.slot == slot && x.id != id)
                        .map(|x| x.id.clone())
                        .collect();
                    slot_el = self
                        .button(("inv", n), aria, cx, move |this, _, _| {
                            let i = this.wardrobe_pet;
                            let id = id2.clone();
                            let same_slot = same_slot.clone();
                            this.store.edit_cfg(|c| {
                                let Some(p) = c.pets.get_mut(i) else { return };
                                if p.accessories.contains(&id) {
                                    p.accessories.retain(|a| a != &id);
                                } else {
                                    p.accessories.retain(|a| !same_slot.contains(a));
                                    p.accessories.push(id);
                                }
                            });
                        })
                        .role(Role::Button)
                        .aria_toggled(if worn { Toggled::True } else { Toggled::False })
                        .w(px(TILE_W))
                        .min_h(px(100.))
                        .relative()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(2.))
                        .p(px(4.))
                        .bg(c(if worn { PANEL2 } else { NAV }))
                        .border_3()
                        .border_color(c(rarity_color(rarity)))
                        .text_size(px(14.))
                        .child(self.item_image(&id, &iname, 48.0))
                        .child(div().text_center().text_color(c(TEXT)).child(iname))
                        .when(worn, |d| d.child(div().text_color(c(YELLOW)).text_size(px(13.)).child(self.t("ui.wardrobe.worn"))));
                } else {
                    slot_el = slot_el
                        .aria_label(format!("{iname}, {rname}, {}", self.t("ui.wardrobe.locked")))
                        .child(lock());
                }
                inv = inv.child(slot_el);
            }
            out.push(
                self.panel(self.t("ui.wardrobe.inventory"))
                    .child(inv)
                    .child(div().mt(px(10.)).text_size(px(15.)).text_color(c(SOFT)).child(self.t("ui.wardrobe.legend")))
                    .into_any_element(),
            );
        }

        // Shop: food, toys, decor
        let coins = self.store.save.coins;
        let mut shop = self.panel(self.t("shop.title"));
        for (kind, key) in [(ItemKind::Food, "ui.wardrobe.food"), (ItemKind::Toy, "ui.wardrobe.toy"), (ItemKind::Decor, "ui.wardrobe.decor")] {
            shop = shop.child(div().mt(px(6.)).font_family(SILK).text_size(px(16.)).text_color(c(SOFT)).child(self.t(key).to_uppercase()));
            let items: Vec<_> = self
                .store
                .catalog
                .shop()
                .filter(|i| i.kind == kind)
                .map(|i| (i.id.clone(), i.name_key.clone(), i.price.unwrap_or(0)))
                .collect();
            for (id, nkey, price) in items {
                let name = self.t(&nkey);
                let have = self.store.save.owned.get(&id).copied().unwrap_or(0);
                let unique = kind != ItemKind::Food;
                let state: AnyElement = if unique && have > 0 {
                    self.disabled_btn(self.t("shop.owned").to_uppercase()).into_any_element()
                } else if (price as u64) > coins {
                    self.disabled_btn(self.t("shop.buy").to_uppercase())
                        .id(SharedString::from(format!("nb-{id}")))
                        .aria_label(format!("{name}: {}", self.t("shop.not_enough")))
                        .into_any_element()
                } else {
                    let id2 = id.clone();
                    self.pbtn(SharedString::from(format!("buy-{id}")), self.t("shop.buy").to_uppercase(), CORAL, cx, move |this, _, _| {
                        let id = id2.clone();
                        this.store.edit_save(|s, cat| s.buy(cat, &id).is_ok());
                    })
                    .aria_label(format!("{}: {name}, {price}", self.t("shop.buy")))
                    .into_any_element()
                };
                shop = shop.child(
                    self.opt_row()
                        .child(div().w(px(48.)).flex().justify_center().child(self.item_image(&id, &name, 40.0)))
                        .child(div().flex_1().min_w_0().child(name))
                        .when(!unique, |d| d.child(div().text_color(c(SOFT)).child(self.tf("ui.wardrobe.stock", &[("n", &have.to_string())]))))
                        .child(div().w(px(50.)).flex().justify_end().text_color(c(YELLOW)).child(price.to_string()))
                        .child(state),
                );
            }
        }
        out.push(shop.into_any_element());
        out
    }

    fn tab_behavior(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let movement = self
            .panel(self.t("settings.movement"))
            .w(px(HALF_W))
            .child(self.toggle("walk", "settings.walk", |c| &mut c.movement.walk, cx))
            .child(self.toggle("wnd", "settings.windows_and_taskbar", |c| &mut c.movement.windows_and_taskbar, cx))
            .child(self.toggle("climb", "settings.climb", |c| &mut c.movement.climb, cx))
            .child(self.toggle("ceil", "settings.ceiling", |c| &mut c.movement.ceiling, cx))
            .child(self.toggle("jump", "settings.jump", |c| &mut c.movement.jump, cx))
            .child(self.toggle("grav", "settings.gravity", |c| &mut c.movement.gravity, cx));
        let mood = self
            .panel(self.t("ui.behavior.mood"))
            .w(px(HALF_W))
            .child(self.toggle("type", "settings.react_typing", |c| &mut c.behavior.react_typing, cx))
            .child(self.toggle("sleep", "settings.sleep_when_idle", |c| &mut c.behavior.sleep_when_idle, cx))
            .child(self.toggle("self", "settings.self_play", |c| &mut c.behavior.self_play, cx))
            .child(self.toggle("chase", "settings.chase_cursor", |c| &mut c.behavior.chase_cursor, cx))
            .child(self.toggle("sulk", "settings.sulk_on_toy_taken", |c| &mut c.behavior.sulk_on_toy_taken, cx))
            .child(self.toggle("inter", "settings.interact_pets", |c| &mut c.behavior.interact_pets, cx))
            .child(self.toggle("persona", "settings.personalities", |c| &mut c.behavior.personalities, cx))
            .child(self.toggle("naps", "settings.naps", |c| &mut c.behavior.naps, cx))
            .child(self.toggle("species", "settings.species_actions", |c| &mut c.behavior.species_actions, cx));
        let mouse = self
            .panel(self.t("settings.mouse"))
            .w(px(HALF_W))
            .child(self.toggle("pet", "settings.pet_mouse", |c| &mut c.mouse.pet, cx))
            .child(self.toggle("feed", "settings.feed_mouse", |c| &mut c.mouse.feed, cx))
            .child(self.toggle("drag", "settings.drag_throw", |c| &mut c.mouse.drag_throw, cx))
            .child(self.toggle("steal", "settings.steal_cursor", |c| &mut c.mouse.steal_cursor, cx))
            .child(self.toggle("bite", "settings.bite", |c| &mut c.mouse.bite, cx))
            .child(self.toggle("ctx", "settings.context_menu", |c| &mut c.mouse.context_menu, cx));

        let folder = if self.store.cfg.chaos.meme_folder.is_empty() {
            self.t("ui.behavior.default_folder")
        } else {
            self.store.cfg.chaos.meme_folder.clone().into()
        };
        let memes = self.toggle("memes", "settings.memes", |c| &mut c.chaos.memes, cx);
        let memes_btn = self
            .pbtn("memefolder", self.t("ui.behavior.folder").to_uppercase(), CORAL, cx, |this, _, cx| this.pick_meme_folder(cx))
            .aria_label(self.t("settings.meme_folder"));
        let notes = self.toggle("notes", "settings.notes", |c| &mut c.chaos.notes, cx);
        let notes_btn = self
            .pbtn("notetexts", self.t("ui.behavior.texts").to_uppercase(), CORAL, cx, |this, _, cx| this.open_notes(cx))
            .aria_label(self.t("ui.behavior.texts"));
        let chaos = self
            .panel(self.t("settings.chaos"))
            .w(px(HALF_W))
            .child(self.toggle("foot", "settings.footprints", |c| &mut c.chaos.footprints, cx))
            .child(memes)
            .child(
                self.opt_row()
                    .text_size(px(14.))
                    .text_color(c(SOFT))
                    .child(div().flex_1().min_w_0().child(folder))
                    .child(memes_btn),
            )
            .child(notes)
            .child(self.opt_row().justify_end().child(notes_btn))
            .child(self.toggle("dragw", "settings.drag_windows", |c| &mut c.chaos.drag_windows, cx))
            .child(self.toggle("errors", "settings.errors", |c| &mut c.chaos.errors, cx));
        vec![
            self.h1(self.t("ui.tab.behavior")).into_any_element(),
            masonry(vec![(movement, 5), (mood, 8), (mouse, 6), (chaos, 8)]).into_any_element(),
        ]
    }

    fn pick_meme_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(self.t("settings.meme_folder")),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(p) = paths.into_iter().next()
            {
                this.update(cx, |this, cx| {
                    this.store.edit_cfg(|c| c.chaos.meme_folder = p.display().to_string());
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// Custom sayings live as a mod language file in the mod folder (core reads them).
    fn open_notes(&mut self, cx: &mut Context<Self>) {
        let lang = if self.store.cfg.language == "de" { "de" } else { "en" };
        let file = self.store.paths.mods.join("eigene_texte").join("lang").join(format!("{lang}.toml"));
        if !file.exists() {
            if let Some(d) = file.parent() {
                std::fs::create_dir_all(d).ok();
            }
            let tpl = format!("{}\nnotes = [\n#  \"...\",\n]\n", self.store.i18n.get("ui.behavior.notes_file"));
            std::fs::write(&file, tpl).ok();
        }
        cx.open_with_system(&file);
    }

    fn tab_focus(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mins = self.store.cfg.focus.default_minutes;
        let left = self.store.cfg.focus.until_unix.map(|t| t - data::now_unix()).filter(|&l| l > 0);
        let (clock, aria) = match left {
            Some(l) => (format!("{:02}:{:02}", l / 60, l % 60), self.tf("ui.focus.running", &[("time", &format!("{}:{:02}", l / 60, l % 60))])),
            None => (format!("{mins:02}:00"), format!("{mins} {}", self.t("ui.focus.minutes")).into()),
        };
        let mut row = self.opt_row().child(
            div()
                .id("focusmin")
                .role(Role::Label)
                .aria_label(aria)
                .flex_1()
                .text_size(px(44.)) // 44 px = 4 px per font pixel, sharp
                .text_color(c(if left.is_some() { GREEN } else { YELLOW }))
                .child(clock),
        );
        if left.is_some() {
            row = row.child(self.pbtn("fstop", self.t("ui.focus.stop").to_uppercase(), CORAL, cx, |this, _, _| {
                this.store.edit_cfg(|c| c.focus.until_unix = None)
            }));
        } else {
            row = row
                .child(self.pbtn("fminus", "- 5", CORAL, cx, |this, _, _| {
                    this.store.edit_cfg(|c| c.focus.default_minutes = c.focus.default_minutes.saturating_sub(5).max(5))
                }).aria_label(self.t("ui.focus.less")))
                .child(self.pbtn("fplus", "+ 5", CORAL, cx, |this, _, _| {
                    this.store.edit_cfg(|c| c.focus.default_minutes = (c.focus.default_minutes + 5).min(600))
                }).aria_label(self.t("ui.focus.more")))
                .child(self.pbtn("fstart", self.t("ui.focus.start").to_uppercase(), GREEN, cx, |this, _, cx| {
                    this.store.edit_cfg(|c| c.focus.until_unix = Some(data::now_unix() + c.focus.default_minutes as i64 * 60));
                    this.tick(cx);
                }));
        }
        let focus = self
            .panel(self.t("ui.focus.box"))
            .child(row)
            .child(div().text_size(px(15.)).text_color(c(SOFT)).child(self.t("ui.focus.hint")));
        if left.is_some() {
            self.tick(cx);
        }

        let mut alarms = self.panel(self.t("ui.focus.alarms"));
        let list = self.store.cfg.alarms.clone();
        for (i, a) in list.iter().enumerate() {
            let label = a.label.clone();
            alarms = alarms.child(
                self.opt_row()
                    .child(self.field(Field::AlarmTime(i), data::hm_string(a.at_unix), self.t("ui.focus.time"), 80.0, cx))
                    .child(div().flex_1().child(self.field(Field::AlarmLabel(i), label.clone(), self.t("ui.focus.label"), 250.0, cx)))
                    .child(div().text_size(px(15.)).child(self.t("ui.focus.daily")))
                    .child(self.switch_box(("ad", i), format!("{label}: {}", self.t("ui.focus.daily")).into(), a.repeat_daily, cx, move |this, _, _| {
                        this.store.edit_cfg(|c| if let Some(a) = c.alarms.get_mut(i) { a.repeat_daily = !a.repeat_daily })
                    }))
                    .child(self.switch_box(("ae", i), label.clone().into(), a.enabled, cx, move |this, _, _| {
                        this.store.edit_cfg(|c| if let Some(a) = c.alarms.get_mut(i) { a.enabled = !a.enabled })
                    }))
                    .child(self.pbtn(("adel", i), "X", CORAL, cx, move |this, _, _| {
                        this.edit = None;
                        this.store.edit_cfg(|c| if i < c.alarms.len() { c.alarms.remove(i); })
                    }).aria_label(format!("{}: {label}", self.t("ui.delete")))),
            );
        }
        alarms = alarms.child(self.opt_row().child(self.pbtn("newalarm", self.t("ui.focus.new_alarm").to_uppercase(), GREEN, cx, |this, window, cx| {
            let label = this.store.t("ui.focus.alarm_default");
            this.store.edit_cfg(|c| c.alarms.push(Alarm { label, at_unix: data::next_at(8, 0), repeat_daily: true, enabled: true }));
            let i = this.store.cfg.alarms.len() - 1;
            this.start_edit(Field::AlarmTime(i), "08:00".into(), window, cx);
        })));

        let mut rems = self.panel(self.t("ui.focus.reminders"));
        let list = self.store.cfg.reminders.clone();
        for (i, r) in list.iter().enumerate() {
            let label = r.label.clone();
            rems = rems.child(
                self.opt_row()
                    .child(div().text_size(px(15.)).child(self.t("ui.focus.every")))
                    .child(self.field(Field::RemMinutes(i), format!("{}", r.every_minutes.round() as u32), self.t("ui.focus.minutes"), 60.0, cx))
                    .child(div().text_size(px(15.)).child(self.t("ui.focus.min")))
                    .child(div().flex_1().child(self.field(Field::RemLabel(i), label.clone(), self.t("ui.focus.label"), 280.0, cx)))
                    .child(self.switch_box(("re", i), label.clone().into(), r.enabled, cx, move |this, _, _| {
                        this.store.edit_cfg(|c| if let Some(r) = c.reminders.get_mut(i) { r.enabled = !r.enabled })
                    }))
                    .child(self.pbtn(("rdel", i), "X", CORAL, cx, move |this, _, _| {
                        this.edit = None;
                        this.store.edit_cfg(|c| if i < c.reminders.len() { c.reminders.remove(i); })
                    }).aria_label(format!("{}: {label}", self.t("ui.delete")))),
            );
        }
        rems = rems.child(self.opt_row().child(self.pbtn("newrem", self.t("ui.focus.new_reminder").to_uppercase(), GREEN, cx, |this, window, cx| {
            let label = this.store.t("ui.focus.reminder_default");
            this.store.edit_cfg(|c| c.reminders.push(Reminder { label: label.clone(), ..Default::default() }));
            let i = this.store.cfg.reminders.len() - 1;
            this.start_edit(Field::RemLabel(i), label, window, cx);
        })));

        vec![self.h1(self.t("ui.tab.focus")).into_any_element(), focus.into_any_element(), alarms.into_any_element(), rems.into_any_element()]
    }

    fn tab_sound(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let vol = (self.store.cfg.sound.volume * 10.0).round() as u32;
        let mut bars = div()
            .id("vol")
            .role(Role::Meter)
            .aria_label(self.t("ui.sound.volume"))
            .aria_numeric_value(vol as f64)
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(10.0)
            .flex()
            .gap(px(3.));
        for k in 0..10 {
            bars = bars.child(div().w(px(16.)).h(px(24.)).border_2().border_color(c(BLACK)).bg(c(if k < vol { YELLOW } else { NAV })));
        }
        let bx = self
            .panel(self.t("ui.sound.volume"))
            .child(
                self.opt_row()
                    .child(self.pbtn("vdown", "-", CORAL, cx, |this, _, _| this.store.edit_cfg(|c| c.sound.volume = ((c.sound.volume * 10.0).round() - 1.0).max(0.0) / 10.0)).aria_label(self.t("ui.sound.quieter")))
                    .child(bars)
                    .child(self.pbtn("vup", "+", CORAL, cx, |this, _, _| this.store.edit_cfg(|c| c.sound.volume = ((c.sound.volume * 10.0).round() + 1.0).min(10.0) / 10.0)).aria_label(self.t("ui.sound.louder")))
                    .child(div().text_color(c(SOFT)).child(format!("{vol}/10"))),
            )
            .child(self.toggle("mute", "menu.mute", |c| &mut c.sound.muted, cx))
            .child(self.toggle("asnd", "settings.animal_sounds", |c| &mut c.sound.animal_sounds, cx));
        vec![self.h1(self.t("ui.tab.sound")).into_any_element(), bx.into_any_element()]
    }

    fn tab_system(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let win = self
            .panel(self.t("ui.system.windows"))
            .child(self.toggle("auto", "settings.autostart", |c| &mut c.autostart, cx))
            .child(self.toggle("multi", "settings.multi_monitor", |c| &mut c.multi_monitor, cx))
            .child(self.toggle("full", "settings.hide_on_fullscreen", |c| &mut c.hide_on_fullscreen, cx));
        let esc = self.store.cfg.hold_esc_quit_secs.round() as u32;
        let esc_label = self.t("ui.system.esc_label");
        let mut steps = div().id("esc").role(Role::Group).aria_label(esc_label.clone()).flex().flex_wrap().gap(px(4.));
        for k in [0u32, 1, 2, 3, 5] {
            steps = steps.child(self.step_btn(("esc", k as usize), k.to_string(), esc == k, format!("{esc_label}: {k}").into(), cx, move |this, _, _| {
                this.store.edit_cfg(|c| c.hold_esc_quit_secs = k as f32)
            }));
        }
        let info = if esc == 0 { self.t("ui.system.esc_off") } else { self.tf("ui.system.esc_info", &[("n", &esc.to_string())]) };
        let extras = self
            .panel(self.t("ui.system.extras"))
            .child(self.opt_row().child(div().flex_1().min_w_0().child(self.t("ui.system.mods"))).child(
                self.pbtn("mods", self.t("ui.system.open_folder").to_uppercase(), CORAL, cx, |this, _, cx| {
                    std::fs::create_dir_all(&this.store.paths.mods).ok();
                    cx.open_with_system(&this.store.paths.root);
                }),
            ))
            .child(div().flex().flex_col().gap(px(4.)).py(px(4.)).child(esc_label).child(steps))
            .child(div().py(px(4.)).text_color(c(SOFT)).child(info));
        let upd = self.update_panel(cx);
        vec![self.h1(self.t("ui.tab.system")).into_any_element(), masonry(vec![(win, 3), (extras, 5), (upd, 5)]).into_any_element()]
    }

    /// Updates: switches, "Check now" and install, all through `companions-update.exe`.
    fn update_panel(&mut self, cx: &mut Context<Self>) -> Div {
        let mut p = self
            .panel(self.t("ui.update.title"))
            .child(self.toggle("upd-check", "ui.update.check", |c| &mut c.updates.check, cx))
            .child(self.toggle("upd-auto", "ui.update.auto_install", |c| &mut c.updates.auto_install, cx));
        let check = if self.upd_busy {
            self.disabled_btn(self.t("ui.update.check_now").to_uppercase()).into_any_element()
        } else {
            self.pbtn("upd-now", self.t("ui.update.check_now").to_uppercase(), CORAL, cx, |this, _, cx| this.run_updater("check", cx))
                .into_any_element()
        };
        p = p.child(self.opt_row().child(check));
        let line = self.upd.clone().unwrap_or_default();
        let (word, ver) = line.split_once(' ').unwrap_or((line.as_ref(), ""));
        let v = [("version", ver)];
        let status = match word {
            _ if self.upd_busy => Some(self.t(if self.upd.is_some() { "ui.update.installing" } else { "ui.update.checking" })),
            "" => None,
            "none" => Some(self.tf("ui.update.none", &[("version", env!("CARGO_PKG_VERSION"))])),
            "available" => Some(self.tf("ui.update.available", &v)),
            "ready" => Some(self.tf("ui.update.ready", &v)),
            "installing" => Some(self.t("ui.update.installing")),
            "disabled" => Some(self.t("ui.update.disabled")),
            _ => Some(self.tf("ui.update.error", &[("error", ver)])),
        };
        if let Some(s) = status {
            p = p.child(div().id("upd-status").py(px(4.)).role(Role::Status).child(s));
        }
        if !self.upd_busy && matches!(word, "available" | "ready") {
            p = p.child(self.opt_row().child(self.pbtn("upd-install", self.t("ui.update.install").to_uppercase(), GREEN, cx, |this, _, cx| {
                this.run_updater("install", cx)
            })));
        }
        p.child(div().py(px(4.)).text_color(c(SOFT)).child(self.t("ui.update.privacy")))
    }

    /// Runs the update helper on a background thread and shows its one-line answer.
    /// `install` swaps the files and restarts the pets; this window keeps the old
    /// version until it is closed.
    fn run_updater(&mut self, cmd: &'static str, cx: &mut Context<Self>) {
        if self.upd_busy {
            return;
        }
        self.upd_busy = true;
        if cmd == "check" {
            self.upd = None;
        }
        cx.spawn(async move |this, cx| {
            let line = cx
                .background_executor()
                .spawn(async move {
                    use std::os::windows::process::CommandExt;
                    let Some(exe) = std::env::current_exe().ok().map(|p| p.with_file_name("companions-update.exe")) else {
                        return "error companions-update.exe missing".to_string();
                    };
                    let mut c = std::process::Command::new(exe);
                    c.arg(cmd).creation_flags(0x0800_0000);
                    if cmd == "install" {
                        c.arg("--relaunch");
                    }
                    match c.stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output() {
                        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
                        Err(e) => format!("error {e}"),
                    }
                })
                .await;
            this.update(cx, |this, cx| {
                this.upd_busy = false;
                this.upd = Some(line.into());
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn tab_achievements(&mut self) -> Vec<AnyElement> {
        let all = &self.store.catalog.achievements;
        let done = all.iter().filter(|a| self.store.save.achievements.contains(&a.id) || self.store.save.stat(a.stat) >= a.threshold).count();
        let mut bx = self.panel(self.t("ui.ach.progress"));
        for (i, a) in all.iter().enumerate() {
            let have = self.store.save.stat(a.stat).min(a.threshold);
            let fin = self.store.save.achievements.contains(&a.id) || have >= a.threshold;
            let frac = if a.threshold == 0 { 1.0 } else { have as f32 / a.threshold as f32 };
            let name = self.t(&a.name_key);
            let desc = self.t(&format!("{}_desc", a.name_key));
            let val: SharedString = if fin { self.t("ui.ach.done").to_uppercase().into() } else { format!("{have}/{}", a.threshold).into() };
            bx = bx.child(
                self.opt_row()
                    .child(div().w(px(230.)).flex().flex_col().child(name.clone()).child(div().text_size(px(13.)).text_color(c(SOFT)).child(desc)))
                    .child(
                        div()
                            .id(("ach", i))
                            .role(Role::ProgressIndicator)
                            .aria_label(format!("{name}: {val}"))
                            .aria_numeric_value(have as f64)
                            .aria_max_numeric_value(a.threshold as f64)
                            .flex_1()
                            .h(px(20.))
                            .border_3()
                            .border_color(c(BLACK))
                            .bg(c(NAV))
                            .child(div().h_full().w(gpui::relative(frac)).bg(c(if fin { YELLOW } else { GREEN }))),
                    )
                    .child(div().w(px(74.)).flex().justify_end().text_color(c(if fin { YELLOW } else { TEXT })).child(val)),
            );
        }
        let title = self.tf("ui.ach.title", &[("n", &done.to_string()), ("m", &all.len().to_string())]);
        vec![self.h1(title).into_any_element(), bx.into_any_element()]
    }
}

/// How many pets of a kind: fill up or remove from the end (accessories stay).
/// At most `MAX_PETS` in total.
/// New pets get a random color variant and tint.
fn set_count(c: &mut Config, id: &str, n: usize, cat: &Catalog, rng: &mut Rng) {
    let have = c.pets.iter().filter(|p| p.animal == id).count();
    let n = n.min(MAX_PETS.saturating_sub(c.pets.len() - have));
    if have < n {
        let acc = c.pets.iter().find(|p| p.animal == id).map(|p| p.accessories.clone()).unwrap_or_default();
        for _ in have..n {
            c.pets.push(PetConfig { accessories: acc.clone(), ..PetConfig::new_random(id, cat, rng) });
        }
    } else {
        let mut drop = have - n;
        let mut i = c.pets.len();
        while drop > 0 && i > 0 {
            i -= 1;
            if c.pets[i].animal == id {
                c.pets.remove(i);
                drop -= 1;
            }
        }
    }
}

/// Boxes without uniform rows: two columns, each box goes into the currently shorter
/// column (height estimated from the row count). The window has a fixed width.
fn masonry(boxes: Vec<(Div, usize)>) -> Div {
    let mut cols = [div().flex().flex_col().w(px(HALF_W)), div().flex().flex_col().w(px(HALF_W))];
    let mut h = [0usize; 2];
    for (b, rows) in boxes {
        let i = if h[1] < h[0] { 1 } else { 0 };
        h[i] += rows + 2;
        let col = std::mem::replace(&mut cols[i], div());
        cols[i] = col.child(b.w(px(HALF_W)));
    }
    let [a, b] = cols;
    div().flex().gap(px(20.)).items_start().child(a).child(b)
}

/// Pixel arrow in front of the selected tab.
fn arrow(show: bool) -> Div {
    let mut d = div().w(px(8.)).flex().flex_col().justify_center();
    for w in [2.0, 4.0, 6.0, 8.0, 6.0, 4.0, 2.0] {
        d = d.child(div().w(px(w)).h(px(2.)).when(show, |d| d.bg(c(YELLOW))));
    }
    d
}

/// Pixel coin.
fn coin() -> Div {
    div()
        .size(px(20.))
        .bg(c(YELLOW))
        .border_2()
        .border_color(c(0xa07800))
        .flex()
        .items_center()
        .justify_center()
        .child(div().w(px(4.)).h(px(10.)).bg(c(0xa07800)))
}

/// Pixel lock for locked accessories.
fn lock() -> Div {
    div()
        .absolute()
        .top(px(3.))
        .right(px(3.))
        .flex()
        .flex_col()
        .items_center()
        .child(div().w(px(8.)).h(px(6.)).border_2().border_b_0().border_color(c(SOFT)))
        .child(div().w(px(14.)).h(px(10.)).bg(c(SOFT)).flex().justify_center().pt(px(3.)).child(div().w(px(2.)).h(px(4.)).bg(c(NAV))))
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.tab {
            Tab::Pets => self.tab_pets(cx),
            Tab::Wardrobe => self.tab_wardrobe(cx),
            Tab::Behavior => self.tab_behavior(cx),
            Tab::Focus => self.tab_focus(cx),
            Tab::Sound => self.tab_sound(cx),
            Tab::System => self.tab_system(cx),
            Tab::Achievements => self.tab_achievements(),
        };
        let err = self.store.error.clone();

        // Custom scrollbar (gpui draws none)
        let vh = self.scroll.bounds().size.height;
        let max = self.scroll.max_offset().y;
        let thumb = if max > px(1.) && vh > px(0.) {
            let total = vh + max;
            let th = (vh * (vh / total)).max(px(30.));
            let top = (vh - th) * (-self.scroll.offset().y / max).clamp(0.0, 1.0);
            Some(div().absolute().right(px(0.)).top(px(0.)).w(px(12.)).h_full().bg(c(NAV)).child(
                div().absolute().top(top).left(px(0.)).w(px(12.)).h(th).bg(c(SOFT)).border_3().border_color(c(NAV)),
            ))
        } else {
            None
        };
        // Layout runs after render: if the values changed, catch up one frame later.
        let now = (f32::from(vh), f32::from(max), f32::from(self.scroll.offset().y));
        if now != self.last_scroll {
            self.last_scroll = now;
            window.request_animation_frame();
        }

        div()
            .id("root")
            .track_focus(&self.root_focus)
            .on_action(cx.listener(|_, _: &FocusNext, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &FocusPrev, window, cx| window.focus_prev(cx)))
            .size_full()
            .flex()
            .flex_col()
            .bg(c(BG))
            .text_color(c(TEXT))
            .font_family(PIX)
            .text_size(px(17.))
            .line_height(px(22.))
            .border_4()
            .border_color(c(BLACK))
            .child(self.titlebar(window.scale_factor(), cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.nav(cx))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .h_full()
                            .child(
                                div()
                                    .id("main")
                                    .size_full()
                                    .overflow_y_scroll()
                                    .track_scroll(&self.scroll)
                                    .on_scroll(cx.listener(|_, _, _, cx| cx.notify()))
                                    .pl(px(18.))
                                    .pr(px(24.))
                                    .py(px(16.))
                                    .children(err.map(|e| {
                                        div()
                                            .mb(px(8.))
                                            .p(px(6.))
                                            .bg(c(CORAL))
                                            .text_color(c(BLACK))
                                            .child(self.store.i18n.fmt("ui.error", &[("err", &e)]))
                                    }))
                                    .child(div().w(px(MAIN_W)).flex().flex_col().children(body)),
                            )
                            .children(thumb),
                    ),
            )
    }
}

/// 7x7 pixel glyphs for the window controls (odd size, so the centre is an exact pixel).
const GLYPH_CLOSE: [&str; 7] = ["#.....#", ".#...#.", "..#.#..", "...#...", "..#.#..", ".#...#.", "#.....#"];
const GLYPH_MIN: [&str; 7] = [".......", ".......", ".......", ".......", ".......", "#######", "......."];

/// Draws a pixel glyph from quads. One glyph pixel is a whole number of device pixels
/// (about 2 logical px), so the strokes stay crisp at any scale factor. Colors follow the
/// parent button's group: BG normally, `hover_fg` on hover, YELLOW while pressed.
fn pixel_glyph(group: &'static str, rows: &'static [&'static str; 7], scale: f32, hover_fg: u32) -> Div {
    let unit = px((2.0 * scale).round().max(1.0) / scale);
    let mut g = div().flex_none().flex().flex_col();
    for (y, row) in rows.iter().enumerate() {
        let mut r = div().flex().flex_none();
        for (x, ch) in row.chars().enumerate() {
            let mut p = div().id((group, y * 7 + x)).size(unit).flex_none();
            if ch == '#' {
                p = p
                    .bg(c(BG))
                    .group_hover(group, move |s| s.bg(c(hover_fg)))
                    .group_active(group, |s| s.bg(c(YELLOW)));
            }
            r = r.child(p);
        }
        g = g.child(r);
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_count_rolls_colors_and_keeps_accessories() {
        let cat = Catalog::builtin();
        let mut rng = Rng::new(11);
        let pets = vec![PetConfig { animal: "cat".into(), accessories: vec!["tophat".into()], ..Default::default() }];
        let mut c = Config { pets, ..Default::default() };
        set_count(&mut c, "cat", 4, &cat, &mut rng);
        assert_eq!(c.pets.len(), 4);
        assert_eq!(c.pets[0].variant, "", "existing pet untouched");
        for p in &c.pets[1..] {
            assert_eq!(p.accessories, vec!["tophat".to_string()]);
            assert!(cat.animal("cat").unwrap().variants.iter().any(|v| v.id == p.variant));
            assert!(p.tint.iter().any(|t| *t != 0.0));
        }
        set_count(&mut c, "cat", 1, &cat, &mut rng);
        assert_eq!(c.pets.len(), 1);
    }
}
