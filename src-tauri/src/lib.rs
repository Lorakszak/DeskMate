//! DeskMate app shell: wires the core scheduler to the desktop (tray, notifications,
//! break overlay, idle/lock detection, settings file) and exposes commands to the UI.

mod commands;
mod notifications;
mod overlay;
mod platform;
mod settings_store;
mod state;
mod tray;

use tauri::{Manager, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle();
            let settings = settings_store::load(handle);
            app.manage(state::init(handle, settings));
            tray::create(handle)?;
            state::spawn_tick_loop(handle.clone());
            platform::idle::spawn(handle.clone());
            platform::lock::spawn(handle.clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the main window hides it to the tray. Overlays close normally.
            if let WindowEvent::CloseRequested { api, .. } = event
                && window.label() == "main"
            {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_status,
            commands::start,
            commands::stop,
            commands::pause,
            commands::resume,
            commands::respond,
            commands::get_settings,
            commands::save_settings,
            commands::get_preset,
            commands::get_settings_path,
        ])
        .run(tauri::generate_context!())
        .expect("error while running DeskMate");
}
