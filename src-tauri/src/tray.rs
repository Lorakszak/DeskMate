//! Tray icon and menu (status line, Open, Pause/Resume, Quit). Closing the main window
//! hides it to the tray instead of quitting.
//!
//! The status line is a disabled first menu item, not a tooltip: with Tauri's default
//! Linux tray backend (libappindicator) `set_tooltip` does nothing.

use std::sync::Mutex;

use deskmate_core::reminder::{Posture, Reminder};
use deskmate_core::scheduler::{PendingStage, State, Status};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};

use crate::notifications;
use crate::state::with_scheduler;

const INITIAL_STATUS: &str = "Not running";

/// Menu items whose text follows the scheduler.
struct TrayItems {
    status: MenuItem<Wry>,
    /// Text currently shown in `status`, so the menu is only touched on a change.
    status_text: Mutex<String>,
    pause: MenuItem<Wry>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "status", INITIAL_STATUS, false, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", "Open DeskMate", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Pause", false, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let separator2 = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(
        app,
        &[&status, &separator, &open, &pause, &separator2, &quit],
    )?;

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
    app.manage(TrayItems {
        status,
        status_text: Mutex::new(INITIAL_STATUS.into()),
        pause,
    });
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

/// Updates the status line, only when its text changes (minute resolution, so at
/// most about once a minute while counting down).
pub fn update_status(app: &AppHandle, status: &Status) {
    let Some(items) = app.try_state::<TrayItems>() else {
        return;
    };
    let text = status_line(status);
    let mut shown = items.status_text.lock().unwrap_or_else(|e| e.into_inner());
    if *shown == text {
        return;
    }
    match items.status.set_text(&text) {
        Ok(()) => *shown = text,
        Err(e) => eprintln!("deskmate: failed to update tray status: {e}"),
    }
}

/// One plain line saying what is happening, e.g. "Sitting, stand up in 42 min".
fn status_line(status: &Status) -> String {
    match status.state {
        State::Stopped => INITIAL_STATUS.into(),
        State::AwaitingPosture => "Welcome back, sitting or standing?".into(),
        State::Paused => "Paused, timers frozen".into(),
        State::Away => "Away, reminders wait until you are back".into(),
        State::Running => match (status.pending, status.pending_stage) {
            (Some(reminder), Some(PendingStage::Snoozed)) => format!(
                "{} snoozed, back in {}",
                reminder_kind(reminder),
                minutes(status.snooze_remaining_secs.unwrap_or(0))
            ),
            (Some(reminder), Some(PendingStage::Overlay)) => {
                format!("Break screen: {}", notifications::title(reminder))
            }
            (Some(reminder), _) => notifications::title(reminder).into(),
            (None, _) => running_line(status),
        },
    }
}

fn running_line(status: &Status) -> String {
    let mut parts = Vec::new();
    if let Some(posture) = status.posture {
        parts.push(
            match posture {
                Posture::Sitting => "Sitting",
                Posture::Standing => "Standing",
            }
            .to_string(),
        );
        if let Some(secs) = status.next_posture_change_secs {
            let verb = match posture {
                Posture::Sitting => "stand up",
                Posture::Standing => "sit down",
            };
            parts.push(format!("{verb} in {}", minutes(secs)));
        }
    }
    if let Some(secs) = status.next_eye_break_secs {
        let label = if parts.is_empty() {
            "Eye break"
        } else {
            "eye break"
        };
        parts.push(format!("{label} in {}", minutes(secs)));
    }
    if parts.is_empty() {
        "Running".into()
    } else {
        parts.join(", ")
    }
}

/// What a snoozed reminder is about, e.g. "Stand-up reminder".
fn reminder_kind(reminder: Reminder) -> &'static str {
    match (reminder.change_to, reminder.eye_break) {
        (Some(Posture::Standing), false) => "Stand-up reminder",
        (Some(Posture::Sitting), false) => "Sit-down reminder",
        (Some(Posture::Standing), true) => "Stand-up and eye break reminder",
        (Some(Posture::Sitting), true) => "Sit-down and eye break reminder",
        (None, _) => "Eye break reminder",
    }
}

/// Whole minutes left, rounded down, e.g. "42 min" or "under 1 min".
fn minutes(secs: u64) -> String {
    if secs < 60 {
        "under 1 min".into()
    } else {
        format!("{} min", secs / 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn running(posture: Option<Posture>, change: Option<u64>, eyes: Option<u64>) -> Status {
        Status {
            state: State::Running,
            posture,
            next_posture_change_secs: change,
            next_eye_break_secs: eyes,
            pending: None,
            pending_stage: None,
            snooze_remaining_secs: None,
        }
    }

    #[test]
    fn running_lines() {
        assert_eq!(
            status_line(&running(Some(Posture::Sitting), Some(42 * 60 + 59), None)),
            "Sitting, stand up in 42 min"
        );
        assert_eq!(
            status_line(&running(Some(Posture::Standing), Some(59), Some(600))),
            "Standing, sit down in under 1 min, eye break in 10 min"
        );
        assert_eq!(
            status_line(&running(None, None, Some(125))),
            "Eye break in 2 min"
        );
    }

    #[test]
    fn pending_lines() {
        let stand = Reminder {
            change_to: Some(Posture::Standing),
            eye_break: false,
        };
        let mut st = running(Some(Posture::Sitting), Some(0), None);
        st.pending = Some(stand);
        st.pending_stage = Some(PendingStage::Notified);
        assert_eq!(status_line(&st), "Time to stand up");
        st.pending_stage = Some(PendingStage::Overlay);
        assert_eq!(status_line(&st), "Break screen: Time to stand up");
        st.pending_stage = Some(PendingStage::Snoozed);
        st.snooze_remaining_secs = Some(240);
        assert_eq!(status_line(&st), "Stand-up reminder snoozed, back in 4 min");
    }

    #[test]
    fn other_states() {
        let mut st = running(None, None, None);
        st.state = State::Paused;
        assert_eq!(status_line(&st), "Paused, timers frozen");
        st.state = State::Stopped;
        assert_eq!(status_line(&st), "Not running");
    }
}
