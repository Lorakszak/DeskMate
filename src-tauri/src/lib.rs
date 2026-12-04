//! DeskMate app shell: wires the core scheduler to the desktop (tray, notifications,
//! break overlay, idle/lock detection, settings file) and exposes commands to the UI.

mod commands;
mod notifications;
mod overlay;
mod platform;
mod settings_store;
mod tray;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running DeskMate");
}
