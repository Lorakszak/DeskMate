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
    // GTK uses the program name as the Wayland app id, and KWin finds the window's
    // icon through the desktop entry with that exact name. The package installs
    // `DeskMate.desktop`, so the id must be "DeskMate" (the binary is `deskmate`).
    gtk::glib::set_prgname(Some("DeskMate"));
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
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
