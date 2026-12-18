//! `cargo run --example probe [-- --watch] [-- --autostart-test]`
//! Gibt Monitore, Fenster, Flaechen, Vollbildstatus und Idle-Zeit aus.

use desktop::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    println!("Per-Monitor-V2 gesetzt: {}", enable_per_monitor_dpi());

    println!("\n== Monitore");
    for m in monitors() {
        println!(
            "  {:?} primary={} bounds={:?} work={:?} dpi={} ({:.0} %)",
            m.id,
            m.primary,
            m.bounds,
            m.work,
            m.dpi,
            m.scale() * 100.0
        );
    }

    println!("\n== Fenster (oberstes zuerst)");
    for w in visible_windows() {
        println!(
            "  {:?} {:<32} {:?}{}",
            w.id,
            w.class,
            w.rect,
            if w.maximized { " MAX" } else { "" }
        );
    }

    let t = std::time::Instant::now();
    let s = scan_surfaces(8);
    let dt = t.elapsed();
    println!(
        "\n== Horizontale Segmente ({}, berechnet in {:?})",
        s.horizontal.len(),
        dt
    );
    for h in &s.horizontal {
        println!(
            "  {:?} y={} x={}..{} win={:?} mon={:?}",
            h.kind, h.y, h.x0, h.x1, h.window, h.monitor
        );
    }
    println!("\n== Vertikale Kanten ({})", s.vertical.len());
    for v in &s.vertical {
        println!(
            "  x={} y={}..{} solid={:?} win={:?}",
            v.x, v.y0, v.y1, v.solid, v.window
        );
    }

    let fs = fullscreen_state();
    println!("\n== Vollbild: {fs:?}");
    for m in monitors() {
        println!("  {:?} ausblenden={}", m.id, fs.hides(&m));
    }
    println!("\n== Idle: {} ms, Cursor: {:?}", idle_ms(), cursor_pos());
    println!(
        "== Autostart 'DesktopCompanions': {:?}",
        autostart_command("DesktopCompanions")
    );

    if args.iter().any(|a| a == "--autostart-test") {
        let name = "DesktopCompanionsProbeTest";
        let cmd = current_exe_command().unwrap();
        set_autostart(name, &cmd).unwrap();
        let got = autostart_command(name);
        remove_autostart(name).unwrap();
        let after = autostart_command(name);
        println!(
            "\n== Autostart-Test: gesetzt={got:?} nach_entfernen={after:?} ok={}",
            got.as_deref() == Some(&cmd) && after.is_none()
        );
        remove_autostart(name).unwrap(); // zweimal entfernen darf nicht fehlschlagen
    }

    // --move <hwnd>: Fenster 40 px nach rechts und zurueck.
    if let Some(i) = args.iter().position(|a| a == "--move") {
        let id = WindowId(args[i + 1].parse().expect("hwnd als Zahl"));
        let before = window_rect(id);
        let r1 = move_window(id, 40, 0);
        std::thread::sleep(std::time::Duration::from_millis(300));
        let mid = window_rect(id);
        let r2 = move_window(id, -40, 0);
        std::thread::sleep(std::time::Duration::from_millis(300));
        println!(
            "\n== Move: {r1:?}/{r2:?} vorher={before:?} verschoben={mid:?} zurueck={:?}",
            window_rect(id)
        );
    }

    if args.iter().any(|a| a == "--watch") {
        watch();
    }
}

/// 10 s Nachrichtenschleife: zeigt, wann der Hook ein Neuberechnen ausloest.
fn watch() {
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
    };
    let w = SurfaceWatcher::install();
    println!(
        "\n== Watch 10 s, Hooks aktiv: {} (Fenster bewegen, Esc halten, tippen)",
        w.hook_count()
    );
    let mut input = InputWatcher::new();
    let mut esc = EscHold::new();
    let start = std::time::Instant::now();
    let mut rescans = 0;
    while start.elapsed().as_secs() < 10 {
        let mut msg = MSG::default();
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if w.take_dirty() {
            rescans += 1;
            let s = scan_surfaces(8);
            println!(
                "  dirty -> {} Segmente, {} Kanten",
                s.horizontal.len(),
                s.vertical.len()
            );
        }
        let a = input.poll();
        if a.typing {
            println!("  tippen erkannt (idle {} ms)", a.idle_ms);
        }
        let held = esc.tick();
        if !held.is_zero() {
            println!("  Esc gehalten: {:?}", held);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    println!("  Neuberechnungen: {rescans}");
}
