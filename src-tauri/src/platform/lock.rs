//! Screen lock detection via the org.freedesktop.ScreenSaver ActiveChanged D-Bus signal.

use std::thread;

use tauri::AppHandle;
use zbus::blocking::{Connection, Proxy};

use crate::state::with_scheduler;

/// Starts the lock watcher. Failures (no session bus, no screensaver service) are
/// logged and the app carries on without lock detection.
pub fn spawn(app: AppHandle) {
    let spawned = thread::Builder::new()
        .name("deskmate-lock".into())
        .spawn(move || {
            if let Err(e) = run(&app) {
                eprintln!("deskmate: lock detection unavailable: {e}");
            }
        });
    if let Err(e) = spawned {
        eprintln!("deskmate: failed to spawn lock thread: {e}");
    }
}

fn run(app: &AppHandle) -> zbus::Result<()> {
    let conn = Connection::session()?;
    let proxy = Proxy::new(
        &conn,
        "org.freedesktop.ScreenSaver",
        "/org/freedesktop/ScreenSaver",
        "org.freedesktop.ScreenSaver",
    )?;
    for message in proxy.receive_signal("ActiveChanged")? {
        let locked: bool = match message.body().deserialize() {
            Ok(locked) => locked,
            Err(e) => {
                eprintln!("deskmate: unexpected ActiveChanged payload: {e}");
                continue;
            }
        };
        if locked {
            with_scheduler(app, |s, now| {
                s.away_started(now);
                ((), vec![])
            });
        } else {
            with_scheduler(app, |s, now| ((), s.away_ended(now)));
        }
    }
    Err(zbus::Error::Failure(
        "ActiveChanged signal stream ended".into(),
    ))
}
