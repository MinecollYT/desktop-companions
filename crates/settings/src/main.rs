//! Einstellungsfenster (gpui). Eigener Prozess: wird vom Tierprozess nur bei Bedarf
//! gestartet und belegt nach dem Schliessen keinen RAM. M1: nur Baubarkeits-/Laufzeitcheck.
#![windows_subsystem = "windows"]

use gpui::{
    App, Bounds, Context, TitlebarOptions, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, rgb, size,
};
use gpui_platform::application;

struct SettingsWindow;

impl Render for SettingsWindow {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .size_full()
            .p_4()
            .bg(rgb(0x2b313b))
            .text_color(rgb(0xe8edf3))
            .font_family("Segoe UI")
            .child(div().text_xl().child("Desktop Companions"))
            .child("Einstellungen folgen (M1: gpui-Check)")
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(420.0), px(240.0)), cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Desktop Companions".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| SettingsWindow),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
