//! Desktop notifications with Done / Snooze / Skip actions (notify-rust).
//! Keeps at most one live reminder notification: Plasma rate-limits bursts.
//!
//! Staleness guard: each notification shown gets a generation number, and its waiter
//! thread only acts if (id, generation) still matches the live notification. Closing
//! a notification from here clears the live entry first, so the `__closed` signal our
//! own close produces is ignored instead of being read as a dismissal. When the core
//! re-notifies, the live notification is replaced in place (same id) and its existing
//! waiter keeps listening; a second waiter on the same id would get the same click.
//!
//! Sound: with the setting on, a newly shown notification carries the `sound-name`
//! hint, so the notification server plays it and no audio code or library is needed
//! here. In-place replacements carry no hint and stay silent.

use std::sync::Mutex;
use std::thread;

use deskmate_core::reminder::{Posture, Reminder, Response};
use notify_rust::{Notification, Timeout};
use tauri::{AppHandle, Manager};

use crate::state::{AppState, with_scheduler};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Live {
    id: u32,
    generation: u64,
}

struct Tracker {
    generation: u64,
    live: Option<Live>,
}

/// freedesktop sound theme name for reminder notifications.
const SOUND_NAME: &str = "message-new-instant";

static TRACKER: Mutex<Tracker> = Mutex::new(Tracker {
    generation: 0,
    live: None,
});

fn tracker() -> std::sync::MutexGuard<'static, Tracker> {
    TRACKER.lock().unwrap_or_else(|e| e.into_inner())
}

/// Headline for a reminder, e.g. "Time to stand up and rest your eyes".
pub fn title(reminder: Reminder) -> &'static str {
    match (reminder.change_to, reminder.eye_break) {
        (Some(Posture::Standing), false) => "Time to stand up",
        (Some(Posture::Sitting), false) => "Time to sit down",
        (Some(Posture::Standing), true) => "Time to stand up and rest your eyes",
        (Some(Posture::Sitting), true) => "Time to sit down and rest your eyes",
        (None, _) => "Rest your eyes",
    }
}

/// Summary and body text for a reminder.
fn text(reminder: Reminder, break_seconds: u32) -> (String, String) {
    let body = if reminder.eye_break {
        format!("Look about 6 m away for {break_seconds} seconds and blink fully.")
    } else {
        String::new()
    };
    (title(reminder).into(), body)
}

/// Shows the reminder notification, or replaces the live one in place.
pub fn show(app: &AppHandle, reminder: Reminder) {
    let (break_seconds, sound) = {
        let state = app.state::<AppState>();
        let scheduler = state.scheduler();
        let settings = scheduler.settings();
        (settings.eyes.break_seconds, settings.reminders.sound)
    };
    let (summary, body) = text(reminder, break_seconds);

    let mut tracker = tracker();
    let mut notification = Notification::new();
    notification
        .appname("DeskMate")
        .summary(&summary)
        .body(&body)
        .action("done", "Done")
        .action("snooze", "Snooze")
        .action("skip", "Skip")
        // Never expire: an expiry would arrive as a close and count as a dismissal.
        .timeout(Timeout::Never);
    match tracker.live {
        Some(live) => {
            notification.id(live.id);
        }
        // Only a newly shown reminder plays the sound, not an update in place.
        // A themed sound name, played by the notification server (Plasma plays
        // it through libcanberra and honours its own "mute notification sounds").
        None if sound => {
            notification.sound_name(SOUND_NAME);
        }
        None => {}
    }
    let handle = match notification.show() {
        Ok(handle) => handle,
        Err(e) => {
            eprintln!("deskmate: failed to show notification: {e}");
            return;
        }
    };
    let id = handle.id();
    if tracker.live.is_some_and(|live| live.id == id) {
        // Replaced in place; the existing waiter still listens for this id.
        return;
    }
    tracker.generation += 1;
    let live = Live {
        id,
        generation: tracker.generation,
    };
    tracker.live = Some(live);
    drop(tracker);

    let app = app.clone();
    let spawned = thread::Builder::new()
        .name("deskmate-notification".into())
        .spawn(move || handle.wait_for_action(|action| on_action(&app, live, action)));
    if let Err(e) = spawned {
        eprintln!("deskmate: failed to spawn notification waiter: {e}");
    }
}

fn on_action(app: &AppHandle, from: Live, action: &str) {
    {
        let mut tracker = tracker();
        if tracker.live != Some(from) {
            // Closed or replaced by us since; not the user's answer to the current reminder.
            return;
        }
        tracker.live = None;
    }
    let response = match action {
        "done" => Response::Done,
        "snooze" => Response::Snooze,
        "skip" => Response::Skip,
        "__closed" => Response::Dismissed,
        other => {
            eprintln!("deskmate: ignoring unknown notification action {other:?}");
            return;
        }
    };
    with_scheduler(app, |s, now| ((), s.respond(now, response)));
}

/// Closes the live reminder notification, if any.
pub fn close() {
    // Clear first so the waiter ignores the `__closed` this close produces.
    let Some(live) = tracker().live.take() else {
        return;
    };
    if let Err(e) = close_by_id(live.id) {
        eprintln!("deskmate: failed to close notification {}: {e}", live.id);
    }
}

/// notify-rust's `wait_for_action` consumes the handle, so close via D-Bus directly.
fn close_by_id(id: u32) -> zbus::Result<()> {
    let conn = zbus::blocking::Connection::session()?;
    conn.call_method(
        Some("org.freedesktop.Notifications"),
        "/org/freedesktop/Notifications",
        Some("org.freedesktop.Notifications"),
        "CloseNotification",
        &(id,),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_covers_each_reminder_kind() {
        let stand = Reminder {
            change_to: Some(Posture::Standing),
            eye_break: false,
        };
        let sit_eyes = Reminder {
            change_to: Some(Posture::Sitting),
            eye_break: true,
        };
        let eyes = Reminder {
            change_to: None,
            eye_break: true,
        };
        assert_eq!(text(stand, 20).0, "Time to stand up");
        assert_eq!(text(sit_eyes, 20).0, "Time to sit down and rest your eyes");
        assert_eq!(text(eyes, 30).0, "Rest your eyes");
        assert!(text(eyes, 30).1.contains("30 seconds"));
    }
}
