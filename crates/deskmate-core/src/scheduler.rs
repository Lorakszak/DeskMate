//! The scheduler state machine: current posture, running timers, pending reminders.
//! Driven by `tick(now)` and user responses; merges reminders that fall close together.
