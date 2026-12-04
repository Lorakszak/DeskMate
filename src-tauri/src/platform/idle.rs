//! Idle detection via the Wayland ext-idle-notify-v1 protocol (KWin does not support
//! org.freedesktop.ScreenSaver.GetSessionIdleTime).
//!
//! Runs on its own thread with its own Wayland connection, separate from GTK's.
//! Uses `get_idle_notification`, which respects idle inhibitors: watching a video
//! that inhibits idle does not count as being away.

use std::thread;
use std::time::Duration;

use tauri::AppHandle;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols::ext::idle_notify::v1::client::{
    ext_idle_notification_v1::{self, ExtIdleNotificationV1},
    ext_idle_notifier_v1::ExtIdleNotifierV1,
};

use crate::state::with_scheduler;

/// No input for this long counts as idle.
const IDLE_TIMEOUT: Duration = Duration::from_secs(60);

/// Starts the idle watcher. Failures (no Wayland, protocol unsupported) are logged
/// and the app carries on without idle detection.
pub fn spawn(app: AppHandle) {
    let spawned = thread::Builder::new()
        .name("deskmate-idle".into())
        .spawn(move || {
            if let Err(e) = run(app) {
                eprintln!("deskmate: idle detection unavailable: {e}");
            }
        });
    if let Err(e) = spawned {
        eprintln!("deskmate: failed to spawn idle thread: {e}");
    }
}

struct Watcher {
    app: AppHandle,
}

fn run(app: AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let conn = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<Watcher>(&conn)?;
    let qh = queue.handle();
    let seat: wl_seat::WlSeat = globals.bind(&qh, 1..=1, ())?;
    let notifier: ExtIdleNotifierV1 = globals.bind(&qh, 1..=1, ())?;
    let timeout_ms = u32::try_from(IDLE_TIMEOUT.as_millis())?;
    let _notification = notifier.get_idle_notification(timeout_ms, &seat, &qh, ());
    let mut watcher = Watcher { app };
    loop {
        queue.blocking_dispatch(&mut watcher)?;
    }
}

impl Dispatch<ExtIdleNotificationV1, ()> for Watcher {
    fn event(
        state: &mut Self,
        _: &ExtIdleNotificationV1,
        event: ext_idle_notification_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_idle_notification_v1::Event::Idled => {
                // The user actually left when input stopped, a timeout ago.
                with_scheduler(&state.app, |s, now| {
                    s.away_started(now.saturating_sub(IDLE_TIMEOUT));
                    ((), vec![])
                });
            }
            ext_idle_notification_v1::Event::Resumed => {
                with_scheduler(&state.app, |s, now| ((), s.away_ended(now)));
            }
            _ => {}
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Watcher {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for Watcher {
    fn event(
        _: &mut Self,
        _: &wl_seat::WlSeat,
        _: wl_seat::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtIdleNotifierV1, ()> for Watcher {
    fn event(
        _: &mut Self,
        _: &ExtIdleNotifierV1,
        _: <ExtIdleNotifierV1 as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
