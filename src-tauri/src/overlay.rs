//! Fullscreen break overlay: one window per monitor, each placed with GTK's
//! fullscreen_on_monitor (plain fullscreen only covers one monitor on Wayland).
//!
//! Windows are labelled `overlay-{i}` and load the `/overlay` route. The page reads the
//! reminder from the core's status (fetched on mount, then `status` events), so an
//! overlay that is already open picks up a changed reminder without being recreated.
//! Windows opened together get the same tip seed (an initialization script), so every
//! monitor shows the same tip; `overlay-0` alone plays the optional sound.

use std::sync::mpsc;
use std::time::{SystemTime, UNIX_EPOCH};

use gtk::prelude::*;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const LABEL_PREFIX: &str = "overlay-";

/// Opens the overlay on every monitor; windows that already exist are kept.
/// Must not be called on the main thread (it waits for the main thread).
pub fn show(app: &AppHandle) {
    // Keep this main-thread round trip before the label checks below: destroy() from a
    // preceding Hide is queued on the main thread, so waiting here lets it finish and
    // a closing window is not mistaken for one to reuse.
    let monitors = match monitor_count(app) {
        Some(n) => n.max(1),
        None => {
            eprintln!("deskmate: could not count monitors; using one");
            1
        }
    };

    // A monitor may have gone away since the last overlay.
    for (label, window) in app.webview_windows() {
        let stale = label
            .strip_prefix(LABEL_PREFIX)
            .and_then(|i| i.parse::<i32>().ok())
            .is_some_and(|i| i >= monitors);
        if stale {
            let _ = window.destroy();
        }
    }

    // Same tip seed for every window opened now, so all monitors show the same tip.
    let tip_script = format!("window.__DESKMATE_TIP_SEED__ = {};", tip_seed());
    let mut created: Vec<(i32, WebviewWindow)> = Vec::new();
    for i in 0..monitors {
        let label = format!("{LABEL_PREFIX}{i}");
        if app.get_webview_window(&label).is_some() {
            continue;
        }
        let built = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("overlay".into()))
            .title("DeskMate break")
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .initialization_script(&tip_script)
            .build();
        match built {
            Ok(window) => created.push((i, window)),
            Err(e) => eprintln!("deskmate: failed to open overlay {label}: {e}"),
        }
    }
    if created.is_empty() {
        return;
    }

    // GTK calls must run on the main thread.
    let result = app.run_on_main_thread(move || {
        for (i, window) in created {
            match window.gtk_window() {
                Ok(gtk_window) => match WidgetExt::screen(&gtk_window) {
                    Some(screen) => gtk_window.fullscreen_on_monitor(&screen, i),
                    None => gtk_window.fullscreen(),
                },
                Err(e) => eprintln!("deskmate: no GTK window for overlay {i}: {e}"),
            }
        }
    });
    if let Err(e) = result {
        eprintln!("deskmate: failed to fullscreen overlays: {e}");
    }
}

/// Closes every overlay window.
pub fn close(app: &AppHandle) {
    for (label, window) in app.webview_windows() {
        if label.starts_with(LABEL_PREFIX)
            && let Err(e) = window.destroy()
        {
            eprintln!("deskmate: failed to close {label}: {e}");
        }
    }
}

/// Varies from break to break; the page picks its tip with it.
fn tip_seed() -> u32 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() ^ d.as_secs() as u32)
        .unwrap_or(0)
}

/// Number of monitors as GDK numbers them, which is what fullscreen_on_monitor takes.
fn monitor_count(app: &AppHandle) -> Option<i32> {
    let (tx, rx) = mpsc::channel();
    app.run_on_main_thread(move || {
        let count = gtk::gdk::Display::default().map(|d| d.n_monitors());
        let _ = tx.send(count);
    })
    .ok()?;
    rx.recv().ok().flatten()
}
