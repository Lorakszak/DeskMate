//! DeskMate core: the scheduling logic, with no OS, UI or Tauri dependencies.
//!
//! The app shell feeds it time and activity events and asks what to remind next.
//! Keeping it pure makes it unit-testable and reusable on other platforms later
//! (on mobile it would compute notification times ahead instead of ticking live).

pub mod activity;
pub mod reminder;
pub mod scheduler;
pub mod settings;
