# DeskMate spike findings (2026-12-03)

Environment: Fedora 45, KDE Plasma 6.8.3 Wayland, 3 monitors, Rust 1.100.1, Tauri 2.13.0.

| Capability | Approach | Result |
|---|---|---|
| Tray icon + menu | Tauri `tray-icon` feature (libappindicator) | Works. Icon shows, menu events received. |
| Close window hides to tray | `CloseRequested` -> `prevent_close()` + `hide()` | Works. |
| Notification with actions | `notify-rust` 4 directly, `wait_for_action` on a thread | Works. Receives `done` / `snooze` / `skip`; dismiss via X arrives as `__closed`. |
| Fullscreen overlay, all monitors | One webview window per monitor, `gtk_window().fullscreen_on_monitor(screen, i)` on the main thread | Works on all 3 monitors. No layer-shell needed. |
| Idle detection | Wayland `ext-idle-notify-v1` on its own connection/thread (`wayland-client` 0.31, `wayland-protocols` 0.32 `staging`) | Works (idled/resumed). |
| Lock detection | D-Bus `org.freedesktop.ScreenSaver` `ActiveChanged` signal (`zbus` 5) | Works. |

## Gotchas
- `org.freedesktop.ScreenSaver.GetSessionIdleTime` is NOT supported on KWin Wayland. Use ext-idle-notify.
- Tauri `fullscreen(true)` only covers one monitor; Wayland apps cannot position windows. Use `fullscreen_on_monitor` per monitor.
- `gtk` crate version must match Tauri's (0.19 for Tauri 2.13), otherwise Cargo resolves an older, broken Tauri.
- GTK calls must run on the main thread (`app.run_on_main_thread`).
- Plasma rate-limits notifications (`ExcessNotificationGeneration`). Keep at most one live reminder notification; replace, don't stack.
- With two notifications open, one click was delivered to both `wait_for_action` handlers. Another reason to keep one at a time.
- Window capability globs (`overlay-*`) are needed for multi-window IPC.
- Notifications appear on the Plasma primary screen; that is a system setting, not app-controlled.
- Not tested: Flatpak sandbox behavior (tray icon path, notifications via portal, idle protocol access).
