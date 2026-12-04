//! Tray icon and menu (Open, Pause/Resume, Quit). Closing the main window hides it to
//! the tray instead of quitting.

use deskmate_core::scheduler::State;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};

use crate::notifications;
use crate::state::with_scheduler;

/// The Pause/Resume item, kept so its label can follow the scheduler state.
struct TrayItems {
    pause: MenuItem<Wry>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open DeskMate", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Pause", false, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&open, &pause, &separator, &quit])?;

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("DeskMate")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main_window(app),
            "pause" => toggle_pause(app),
            "quit" => {
                notifications::close();
                app.exit(0);
            }
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    app.manage(TrayItems { pause });
    Ok(())
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn toggle_pause(app: &AppHandle) {
    with_scheduler(app, |s, now| {
        if s.status(now).state == State::Paused {
            s.resume(now);
            ((), vec![])
        } else {
            ((), s.pause(now))
        }
    });
}

/// Updates the Pause/Resume item for the scheduler's new state.
pub fn update_state(app: &AppHandle, state: State) {
    let Some(items) = app.try_state::<TrayItems>() else {
        return;
    };
    let label = if state == State::Paused {
        "Resume"
    } else {
        "Pause"
    };
    let enabled = matches!(state, State::Running | State::Paused);
    if let Err(e) = items
        .pause
        .set_text(label)
        .and_then(|()| items.pause.set_enabled(enabled))
    {
        eprintln!("deskmate: failed to update tray menu: {e}");
    }
}
