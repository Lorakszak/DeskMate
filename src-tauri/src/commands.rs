//! IPC commands the Svelte UI calls: get/save settings, current status, pause/resume,
//! respond to a reminder.

use deskmate_core::reminder::{Posture, Response};
use deskmate_core::scheduler::{StartError, Status};
use deskmate_core::settings::Settings;
use tauri::{AppHandle, State};

use crate::settings_store;
use crate::state::{AppState, with_scheduler};

#[tauri::command]
pub fn get_status(state: State<'_, AppState>) -> Status {
    state.scheduler().status(state.now())
}

#[tauri::command]
pub fn start(app: AppHandle, posture: Option<Posture>) -> Result<(), String> {
    with_scheduler(&app, |s, now| (s.start(now, posture), vec![])).map_err(|e| match e {
        StartError::PostureRequired => "Choose sitting or standing to start".to_string(),
        StartError::AlreadyStarted => "Already started".to_string(),
    })
}

#[tauri::command]
pub fn stop(app: AppHandle) {
    with_scheduler(&app, |s, _| ((), s.stop()));
}

#[tauri::command]
pub fn pause(app: AppHandle) {
    with_scheduler(&app, |s, now| ((), s.pause(now)));
}

#[tauri::command]
pub fn resume(app: AppHandle) {
    with_scheduler(&app, |s, now| {
        s.resume(now);
        ((), vec![])
    });
}

#[tauri::command]
pub fn respond(app: AppHandle, response: Response) {
    with_scheduler(&app, |s, now| ((), s.respond(now, response)));
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    state.scheduler().settings().clone()
}

/// Validates and applies the settings, then writes them to the settings file.
#[tauri::command]
pub fn save_settings(app: AppHandle, settings: Settings) -> Result<(), Vec<String>> {
    with_scheduler(&app, |s, _| (s.update_settings(settings.clone()), vec![]))?;
    settings_store::save(&app, &settings).map_err(|e| vec![e])
}
