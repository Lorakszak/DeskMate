//! Shared app state: the core scheduler behind a mutex, the monotonic clock it is fed,
//! and the single executor thread that carries out the scheduler's actions.
//!
//! Every caller (tick loop, commands, tray, idle, lock, notification responses) goes
//! through [`with_scheduler`]. It sends the resulting actions to the executor while
//! still holding the scheduler lock, so actions run in the order the core produced
//! them. The executor never takes the scheduler lock while doing slow work (D-Bus,
//! window creation), so main-thread callers are never blocked behind it.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use deskmate_core::scheduler::{Action, Scheduler, Status};
use deskmate_core::settings::Settings;
use tauri::{AppHandle, Emitter, Manager};

use crate::{notifications, overlay, tray};

/// Tauri event carrying the core's [`Status`] to every window.
pub const STATUS_EVENT: &str = "status";

/// Work for the executor thread: actions to run, then the status after them.
struct Job {
    actions: Vec<Action>,
    status: Status,
}

pub struct AppState {
    scheduler: Mutex<Scheduler>,
    epoch: Instant,
    jobs: Sender<Job>,
}

impl AppState {
    /// Monotonic time since app start, as the core expects.
    pub fn now(&self) -> Duration {
        self.epoch.elapsed()
    }

    pub fn scheduler(&self) -> MutexGuard<'_, Scheduler> {
        // A panic while holding the lock leaves the scheduler usable; keep going.
        self.scheduler.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Creates the state and starts the executor thread.
pub fn init(app: &AppHandle, settings: Settings) -> AppState {
    let (tx, rx) = mpsc::channel();
    let handle = app.clone();
    thread::Builder::new()
        .name("deskmate-actions".into())
        .spawn(move || run_executor(handle, rx))
        .expect("failed to spawn action executor thread");
    AppState {
        scheduler: Mutex::new(Scheduler::new(settings)),
        epoch: Instant::now(),
        jobs: tx,
    }
}

/// Runs `f` on the scheduler, then queues its actions and the new status for the
/// executor. `f` gets the current monotonic time.
pub fn with_scheduler<R>(
    app: &AppHandle,
    f: impl FnOnce(&mut Scheduler, Duration) -> (R, Vec<Action>),
) -> R {
    let state = app.state::<AppState>();
    let mut scheduler = state.scheduler();
    let now = state.now();
    let (result, actions) = f(&mut scheduler, now);
    let status = scheduler.status(now);
    // Send while holding the lock so jobs reach the executor in scheduler order.
    if state.jobs.send(Job { actions, status }).is_err() {
        eprintln!("deskmate: action executor is gone; dropping actions");
    }
    result
}

/// Ticks the scheduler about once a second, forever.
pub fn spawn_tick_loop(app: AppHandle) {
    thread::Builder::new()
        .name("deskmate-tick".into())
        .spawn(move || {
            loop {
                with_scheduler(&app, |s, now| ((), s.tick(now)));
                thread::sleep(Duration::from_secs(1));
            }
        })
        .expect("failed to spawn tick thread");
}

fn run_executor(app: AppHandle, jobs: Receiver<Job>) {
    let mut last_status: Option<Status> = None;
    for job in jobs {
        for action in job.actions {
            execute(&app, action);
        }
        if last_status.as_ref() != Some(&job.status) {
            if job.status.pending.is_none() {
                // Guard: nothing is pending, so nothing should be on screen, even if
                // the core cleared a reminder without emitting Hide.
                notifications::close();
                overlay::close(&app);
            }
            if last_status.as_ref().map(|s| s.state) != Some(job.status.state) {
                tray::update_state(&app, job.status.state);
            }
            tray::update_status(&app, &job.status);
            if let Err(e) = app.emit(STATUS_EVENT, &job.status) {
                eprintln!("deskmate: failed to emit status: {e}");
            }
            last_status = Some(job.status);
        }
    }
}

fn execute(app: &AppHandle, action: Action) {
    match action {
        Action::Notify(reminder) => notifications::show(app, reminder),
        Action::ShowOverlay(_) => {
            notifications::close();
            // The overlay page reads the reminder from the status it fetches and
            // from status events, so nothing else needs passing here.
            overlay::show(app);
        }
        Action::Hide => {
            notifications::close();
            overlay::close(app);
        }
    }
}
