//! Einstellungsfenster (gpui) im Stil von Prototyp 04 "Retro 8-bit".
//! Eigener Prozess: wird vom Tierprozess nur bei Bedarf gestartet und belegt nach dem
//! Schliessen keinen RAM. Kommunikation nur ueber Config/SaveState-Dateien (companion-core).
#![windows_subsystem = "windows"]

mod data;
mod images;
mod ui;

use gpui::{App, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;
use std::borrow::Cow;

fn main() {
    application().run(|cx: &mut App| {
        let fonts: Vec<Cow<'static, [u8]>> = vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/pixelify-sans-latin-400-normal.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/pixelify-sans-latin-700-normal.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/silkscreen-latin-400-normal.ttf")),
        ];
        cx.text_system().add_fonts(fonts).ok();
        cx.bind_keys([
            KeyBinding::new("tab", ui::FocusNext, None),
            KeyBinding::new("shift-tab", ui::FocusPrev, None),
        ]);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(ui::WIN_W), px(ui::WIN_H)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Desktop Companions".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                is_resizable: false,
                window_min_size: Some(size(px(ui::WIN_W), px(ui::WIN_H))),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| ui::SettingsView::new(window, cx)),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
