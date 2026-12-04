//! The scheduler state machine: current posture, running timers, pending reminders.
//! Driven by `tick(now)` and user responses; merges reminders that fall close together.
//!
//! The scheduler never reads a clock. Every method takes `now`, a monotonic time
//! (e.g. elapsed since app start), so tests can simulate a whole day instantly.
//! It returns [`Action`]s for the app shell to carry out.

use std::time::Duration;

use serde::Serialize;

use crate::activity::{self, Absence};
use crate::reminder::{Posture, Reminder, Response};
use crate::settings::{EyeBreakMode, ReminderStyle, Settings};

/// What the app shell should do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Show (or replace) the reminder notification.
    Notify(Reminder),
    /// Show the fullscreen break overlay (replacing any notification).
    ShowOverlay(Reminder),
    /// Remove any reminder notification or overlay.
    Hide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// Not started yet, or stopped by the user.
    Stopped,
    /// Waiting for the user to confirm sitting or standing (after a long absence).
    AwaitingPosture,
    Running,
    /// Paused by the user; time does not count.
    Paused,
    /// User idle or screen locked; no reminders fire.
    Away,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartError {
    /// Posture reminders are enabled, so the starting posture must be given.
    PostureRequired,
    /// Already running, paused or away.
    AlreadyStarted,
}

/// Where the open reminder is, so the UI can say what is on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingStage {
    /// Shown as a notification.
    Notified,
    /// Shown as the fullscreen break overlay.
    Overlay,
    /// Hidden until the snooze time is over.
    Snoozed,
}

/// Snapshot for the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Status {
    pub state: State,
    pub posture: Option<Posture>,
    pub next_posture_change_secs: Option<u64>,
    pub next_eye_break_secs: Option<u64>,
    pub pending: Option<Reminder>,
    /// Stage of the open reminder; `Some` exactly when `pending` is.
    pub pending_stage: Option<PendingStage>,
    /// Time until a snoozed reminder comes back; `Some` only while snoozed.
    pub snooze_remaining_secs: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Run {
    Stopped,
    AwaitingPosture,
    Running,
    Paused { at: Duration },
    Away { since: Duration },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Notified { at: Duration },
    Overlay { at: Duration },
    Snoozed { until: Duration },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pending {
    reminder: Reminder,
    stage: Stage,
}

#[derive(Debug, Clone)]
pub struct Scheduler {
    settings: Settings,
    run: Run,
    posture: Option<Posture>,
    /// When the current posture phase started.
    posture_since: Duration,
    /// When the current eye interval started.
    eye_since: Duration,
    pending: Option<Pending>,
}

impl Scheduler {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            run: Run::Stopped,
            posture: None,
            posture_since: Duration::ZERO,
            eye_since: Duration::ZERO,
            pending: None,
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Start timers. `posture` is required when posture reminders are enabled.
    pub fn start(&mut self, now: Duration, posture: Option<Posture>) -> Result<(), StartError> {
        if !matches!(self.run, Run::Stopped | Run::AwaitingPosture) {
            return Err(StartError::AlreadyStarted);
        }
        if self.settings.posture.enabled && posture.is_none() {
            return Err(StartError::PostureRequired);
        }
        self.posture = if self.settings.posture.enabled {
            posture
        } else {
            None
        };
        self.posture_since = now;
        self.eye_since = now;
        self.pending = None;
        self.run = Run::Running;
        Ok(())
    }

    pub fn stop(&mut self) -> Vec<Action> {
        self.run = Run::Stopped;
        self.posture = None;
        self.clear_pending()
    }

    /// Freeze all timers. Any visible reminder is hidden; if it was due it fires
    /// again right after resume.
    pub fn pause(&mut self, now: Duration) -> Vec<Action> {
        if self.run != Run::Running {
            return vec![];
        }
        self.run = Run::Paused { at: now };
        self.clear_pending()
    }

    pub fn resume(&mut self, now: Duration) {
        if let Run::Paused { at } = self.run {
            let paused_for = now.saturating_sub(at);
            self.posture_since += paused_for;
            self.eye_since += paused_for;
            self.run = Run::Running;
        }
    }

    /// The user went idle or locked the screen at `since`.
    pub fn away_started(&mut self, since: Duration) {
        if self.run == Run::Running {
            self.run = Run::Away { since };
        }
    }

    /// The user is back. A short absence changes nothing; a long one counts as a
    /// break and asks for the posture again.
    pub fn away_ended(&mut self, now: Duration) -> Vec<Action> {
        let Run::Away { since } = self.run else {
            return vec![];
        };
        match activity::classify(now.saturating_sub(since), self.settings.away_break()) {
            Absence::Short => {
                self.run = Run::Running;
                vec![]
            }
            Absence::Break => {
                self.eye_since = now;
                if self.settings.posture.enabled {
                    self.posture = None;
                    self.run = Run::AwaitingPosture;
                } else {
                    self.run = Run::Running;
                }
                self.clear_pending()
            }
        }
    }

    /// Replace settings. Running timers keep their start times, so a shorter
    /// interval can make a reminder due immediately.
    ///
    /// An open reminder that no longer fits the new settings is cleared (and hidden),
    /// as it is when the change means asking for the posture again. Anything still
    /// due fires again on the next tick.
    pub fn update_settings(&mut self, settings: Settings) -> Result<Vec<Action>, Vec<String>> {
        settings.validate()?;
        let old_eye_mode = self.settings.eyes.mode;
        self.settings = settings;
        let mut stale = false;
        if !self.settings.posture.enabled {
            self.posture = None;
        } else if self.posture.is_none() && self.run != Run::Stopped {
            self.run = Run::AwaitingPosture;
            stale = true;
        }
        if let Some(p) = self.pending {
            let eyes = &self.settings.eyes;
            if p.reminder.change_to.is_some() && !self.settings.posture.enabled {
                stale = true;
            }
            if p.reminder.eye_break && (!eyes.enabled || eyes.mode != old_eye_mode) {
                stale = true;
            }
        }
        Ok(if stale { self.clear_pending() } else { vec![] })
    }

    pub fn tick(&mut self, now: Duration) -> Vec<Action> {
        if self.run != Run::Running {
            return vec![];
        }
        match self.pending {
            Some(_) => self.advance_pending(now),
            None => self.fire_due(now),
        }
    }

    pub fn respond(&mut self, now: Duration, response: Response) -> Vec<Action> {
        let Some(pending) = self.pending else {
            return vec![];
        };
        match response {
            Response::Done => {
                if let Some(target) = pending.reminder.change_to {
                    self.posture = Some(target);
                    self.posture_since = now;
                }
                if pending.reminder.eye_break {
                    self.eye_since = now;
                }
                self.clear_pending()
            }
            Response::Skip => {
                if pending.reminder.change_to.is_some() {
                    self.posture_since = now;
                }
                if pending.reminder.eye_break {
                    self.eye_since = now;
                }
                self.clear_pending()
            }
            Response::Snooze => self.snooze(now),
            Response::Dismissed => match self.settings.reminders.style {
                // Nothing else will bring it back, so treat it as a snooze.
                ReminderStyle::Notification => self.snooze(now),
                // Escalation continues on schedule.
                ReminderStyle::Escalating | ReminderStyle::Overlay => vec![],
            },
        }
    }

    pub fn status(&self, now: Duration) -> Status {
        // While paused, time stands still at the pause moment.
        let at = match self.run {
            Run::Paused { at } => at,
            _ => now,
        };
        let counting = matches!(
            self.run,
            Run::Running | Run::Paused { .. } | Run::Away { .. }
        );
        let remaining = |due: Option<Duration>| {
            due.filter(|_| counting)
                .map(|d| d.saturating_sub(at).as_secs())
        };
        Status {
            state: match self.run {
                Run::Stopped => State::Stopped,
                Run::AwaitingPosture => State::AwaitingPosture,
                Run::Running => State::Running,
                Run::Paused { .. } => State::Paused,
                Run::Away { .. } => State::Away,
            },
            posture: self.posture,
            next_posture_change_secs: remaining(self.posture_due()),
            next_eye_break_secs: remaining(self.eye_due()),
            pending: self.pending.map(|p| p.reminder),
            pending_stage: self.pending.map(|p| match p.stage {
                Stage::Notified { .. } => PendingStage::Notified,
                Stage::Overlay { .. } => PendingStage::Overlay,
                Stage::Snoozed { .. } => PendingStage::Snoozed,
            }),
            snooze_remaining_secs: match self.pending.map(|p| p.stage) {
                Some(Stage::Snoozed { until }) => Some(until.saturating_sub(at).as_secs()),
                _ => None,
            },
        }
    }

    // ---- internals ----

    fn posture_due(&self) -> Option<Duration> {
        let posture = self.posture.filter(|_| self.settings.posture.enabled)?;
        let len = match posture {
            Posture::Sitting => self.settings.sit(),
            Posture::Standing => self.settings.stand(),
        };
        Some(self.posture_since + len)
    }

    fn eye_due(&self) -> Option<Duration> {
        let eyes = &self.settings.eyes;
        (eyes.enabled && eyes.mode == EyeBreakMode::Separate)
            .then(|| self.eye_since + self.settings.eye_interval())
    }

    fn eyes_folded(&self) -> bool {
        self.settings.eyes.enabled && self.settings.eyes.mode == EyeBreakMode::WithPostureChange
    }

    fn fire_due(&mut self, now: Duration) -> Vec<Action> {
        let posture_due = self.posture_due();
        let eye_due = self.eye_due();
        let any_due = posture_due.is_some_and(|d| d <= now) || eye_due.is_some_and(|d| d <= now);
        if !any_due {
            return vec![];
        }
        // Once something is due, pull in anything else due within the merge window.
        let horizon = now + self.settings.merge_window();
        let include_posture = posture_due.is_some_and(|d| d <= horizon);
        let reminder = Reminder {
            change_to: if include_posture {
                self.posture.map(Posture::other)
            } else {
                None
            },
            eye_break: eye_due.is_some_and(|d| d <= horizon)
                || (include_posture && self.eyes_folded()),
        };
        self.show(now, reminder)
    }

    fn advance_pending(&mut self, now: Duration) -> Vec<Action> {
        let Some(mut pending) = self.pending else {
            return vec![];
        };
        let mut actions = Vec::new();

        // Another track fell due while this reminder is open: fold it in.
        let mut grew = false;
        if pending.reminder.change_to.is_none() && self.posture_due().is_some_and(|d| d <= now) {
            pending.reminder.change_to = self.posture.map(Posture::other);
            pending.reminder.eye_break |= self.eyes_folded();
            grew = true;
        }
        if !pending.reminder.eye_break && self.eye_due().is_some_and(|d| d <= now) {
            pending.reminder.eye_break = true;
            grew = true;
        }
        self.pending = Some(pending);

        match pending.stage {
            Stage::Snoozed { until } if now >= until => return self.show(now, pending.reminder),
            Stage::Snoozed { .. } => {}
            Stage::Notified { at }
                if self.settings.reminders.style == ReminderStyle::Escalating
                    && now >= at + self.settings.escalate_after() =>
            {
                self.pending = Some(Pending {
                    stage: Stage::Overlay { at: now },
                    ..pending
                });
                return vec![Action::ShowOverlay(pending.reminder)];
            }
            Stage::Notified { .. } if grew => actions.push(Action::Notify(pending.reminder)),
            Stage::Overlay { at }
                if pending.reminder.is_eye_only() && now >= at + self.settings.eye_break() =>
            {
                // Eye-only overlay counts down and completes by itself.
                return self.respond(now, Response::Done);
            }
            Stage::Overlay { .. } if grew => actions.push(Action::ShowOverlay(pending.reminder)),
            _ => {}
        }
        actions
    }

    fn show(&mut self, now: Duration, reminder: Reminder) -> Vec<Action> {
        let (stage, action) = match self.settings.reminders.style {
            ReminderStyle::Overlay => (Stage::Overlay { at: now }, Action::ShowOverlay(reminder)),
            ReminderStyle::Notification | ReminderStyle::Escalating => {
                (Stage::Notified { at: now }, Action::Notify(reminder))
            }
        };
        self.pending = Some(Pending { reminder, stage });
        vec![action]
    }

    fn snooze(&mut self, now: Duration) -> Vec<Action> {
        if let Some(p) = self.pending.as_mut() {
            p.stage = Stage::Snoozed {
                until: now + self.settings.snooze(),
            };
        }
        vec![Action::Hide]
    }

    fn clear_pending(&mut self) -> Vec<Action> {
        if self.pending.take().is_some() {
            vec![Action::Hide]
        } else {
            vec![]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Preset;
    use Posture::*;

    fn m(minutes: u64) -> Duration {
        Duration::from_secs(minutes * 60)
    }
    fn s(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    const STAND_UP: Reminder = Reminder {
        change_to: Some(Standing),
        eye_break: false,
    };
    const SIT_DOWN: Reminder = Reminder {
        change_to: Some(Sitting),
        eye_break: false,
    };
    const EYES: Reminder = Reminder {
        change_to: None,
        eye_break: true,
    };
    const STAND_UP_EYES: Reminder = Reminder {
        change_to: Some(Standing),
        eye_break: true,
    };

    /// Posture only, eyes off, so tests isolate one track.
    fn posture_only() -> Settings {
        let mut st = Settings::default();
        st.eyes.enabled = false;
        st
    }

    fn started(settings: Settings, posture: Option<Posture>) -> Scheduler {
        let mut sch = Scheduler::new(settings);
        sch.start(Duration::ZERO, posture).unwrap();
        sch
    }

    /// Ticks every second over [from, to] and collects all actions.
    fn run(sch: &mut Scheduler, from: Duration, to: Duration) -> Vec<(u64, Action)> {
        let mut out = Vec::new();
        let mut t = from;
        while t <= to {
            for a in sch.tick(t) {
                out.push((t.as_secs(), a));
            }
            t += s(1);
        }
        out
    }

    // ---- starting ----

    #[test]
    fn nothing_happens_before_start() {
        let mut sch = Scheduler::new(Settings::default());
        assert!(run(&mut sch, Duration::ZERO, m(180)).is_empty());
        assert_eq!(sch.status(m(180)).state, State::Stopped);
    }

    #[test]
    fn start_requires_posture_when_posture_enabled() {
        let mut sch = Scheduler::new(Settings::default());
        assert_eq!(
            sch.start(Duration::ZERO, None),
            Err(StartError::PostureRequired)
        );
        assert!(sch.start(Duration::ZERO, Some(Sitting)).is_ok());
        assert_eq!(
            sch.start(Duration::ZERO, Some(Sitting)),
            Err(StartError::AlreadyStarted)
        );
    }

    #[test]
    fn eyes_only_starts_without_posture() {
        let mut sch = Scheduler::new(Settings::preset(Preset::EyesOnly));
        assert!(sch.start(Duration::ZERO, None).is_ok());
        assert_eq!(sch.status(Duration::ZERO).posture, None);
    }

    #[test]
    fn can_start_standing() {
        let mut sch = started(posture_only(), Some(Standing));
        assert!(run(&mut sch, Duration::ZERO, m(30) - s(1)).is_empty());
        assert_eq!(sch.tick(m(30)), vec![Action::Notify(SIT_DOWN)]);
    }

    // ---- posture cycle ----

    #[test]
    fn stand_up_reminder_after_sitting_period() {
        let mut sch = started(posture_only(), Some(Sitting));
        assert!(run(&mut sch, Duration::ZERO, m(60) - s(1)).is_empty());
        assert_eq!(sch.tick(m(60)), vec![Action::Notify(STAND_UP)]);
    }

    #[test]
    fn next_phase_starts_when_done_is_pressed() {
        let mut st = posture_only();
        st.reminders.style = ReminderStyle::Notification;
        let mut sch = started(st, Some(Sitting));
        sch.tick(m(60));
        // Ignored for 10 minutes, then Done.
        assert_eq!(sch.respond(m(70), Response::Done), vec![Action::Hide]);
        assert_eq!(sch.status(m(70)).posture, Some(Standing));
        // Full 30 minutes of standing counted from Done, not from the reminder.
        assert!(run(&mut sch, m(70), m(100) - s(1)).is_empty());
        assert_eq!(sch.tick(m(100)), vec![Action::Notify(SIT_DOWN)]);
    }

    #[test]
    fn skip_keeps_posture_and_restarts_phase() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.tick(m(60));
        sch.respond(m(61), Response::Skip);
        assert_eq!(sch.status(m(61)).posture, Some(Sitting));
        assert!(run(&mut sch, m(61), m(121) - s(1)).is_empty());
        assert_eq!(sch.tick(m(121)), vec![Action::Notify(STAND_UP)]);
    }

    #[test]
    fn snooze_asks_again_after_snooze_time() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.tick(m(60));
        assert_eq!(sch.respond(m(60), Response::Snooze), vec![Action::Hide]);
        assert!(run(&mut sch, m(60), m(65) - s(1)).is_empty());
        assert_eq!(sch.tick(m(65)), vec![Action::Notify(STAND_UP)]);
    }

    #[test]
    fn respond_without_pending_does_nothing() {
        let mut sch = started(posture_only(), Some(Sitting));
        assert!(sch.respond(m(1), Response::Done).is_empty());
        assert_eq!(sch.status(m(1)).posture, Some(Sitting));
    }

    // ---- reminder styles and escalation ----

    #[test]
    fn escalates_to_overlay_after_delay() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.tick(m(60));
        assert!(run(&mut sch, m(60) + s(1), m(62) - s(1)).is_empty());
        assert_eq!(sch.tick(m(62)), vec![Action::ShowOverlay(STAND_UP)]);
        // Posture overlay waits for an answer; it does not close by itself.
        assert!(run(&mut sch, m(62) + s(1), m(90)).is_empty());
        assert_eq!(sch.status(m(90)).pending, Some(STAND_UP));
    }

    #[test]
    fn notification_style_never_escalates() {
        let mut st = posture_only();
        st.reminders.style = ReminderStyle::Notification;
        let mut sch = started(st, Some(Sitting));
        sch.tick(m(60));
        assert!(run(&mut sch, m(60) + s(1), m(120)).is_empty());
    }

    #[test]
    fn overlay_style_shows_overlay_immediately() {
        let mut st = posture_only();
        st.reminders.style = ReminderStyle::Overlay;
        let mut sch = started(st, Some(Sitting));
        assert_eq!(sch.tick(m(60)), vec![Action::ShowOverlay(STAND_UP)]);
    }

    #[test]
    fn dismiss_in_notification_style_acts_as_snooze() {
        let mut st = posture_only();
        st.reminders.style = ReminderStyle::Notification;
        let mut sch = started(st, Some(Sitting));
        sch.tick(m(60));
        assert_eq!(sch.respond(m(60), Response::Dismissed), vec![Action::Hide]);
        assert_eq!(sch.tick(m(65)), vec![Action::Notify(STAND_UP)]);
    }

    #[test]
    fn dismiss_in_escalating_style_still_escalates() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.tick(m(60));
        assert!(sch.respond(m(60) + s(5), Response::Dismissed).is_empty());
        assert_eq!(sch.tick(m(62)), vec![Action::ShowOverlay(STAND_UP)]);
    }

    #[test]
    fn eye_only_overlay_completes_after_countdown() {
        let mut st = Settings::preset(Preset::EyesOnly);
        st.reminders.style = ReminderStyle::Overlay;
        let mut sch = started(st, None);
        assert_eq!(sch.tick(m(20)), vec![Action::ShowOverlay(EYES)]);
        assert!(run(&mut sch, m(20) + s(1), m(20) + s(19)).is_empty());
        assert_eq!(sch.tick(m(20) + s(20)), vec![Action::Hide]);
        // Next eye break 20 minutes after the break ended.
        assert!(run(&mut sch, m(20) + s(21), m(40) + s(19)).is_empty());
        assert_eq!(sch.tick(m(40) + s(20)), vec![Action::ShowOverlay(EYES)]);
    }

    // ---- eye breaks and merging ----

    #[test]
    fn separate_eye_breaks_and_merge_with_posture() {
        let mut st = Settings::default();
        st.reminders.style = ReminderStyle::Notification;
        let mut sch = started(st, Some(Sitting));
        assert_eq!(sch.tick(m(20)), vec![Action::Notify(EYES)]);
        sch.respond(m(20), Response::Done);
        assert_eq!(sch.tick(m(40)), vec![Action::Notify(EYES)]);
        sch.respond(m(40), Response::Done);
        // Eye break and stand-up both due at 60: one combined reminder.
        assert_eq!(sch.tick(m(60)), vec![Action::Notify(STAND_UP_EYES)]);
        sch.respond(m(60), Response::Done);
        let st = sch.status(m(60));
        assert_eq!(st.posture, Some(Standing));
        assert_eq!(st.next_eye_break_secs, Some(20 * 60));
    }

    #[test]
    fn posture_due_soon_is_pulled_into_eye_reminder() {
        let mut st = Settings::default();
        st.eyes.interval_minutes = 59;
        let mut sch = started(st, Some(Sitting));
        // Stand-up due at 60 is within the 2 minute merge window of the eye break at 59.
        assert_eq!(sch.tick(m(59)), vec![Action::Notify(STAND_UP_EYES)]);
    }

    #[test]
    fn reminder_due_while_another_is_open_is_folded_in() {
        let mut st = Settings::default();
        st.reminders.style = ReminderStyle::Notification;
        st.eyes.interval_minutes = 50;
        let mut sch = started(st, Some(Sitting));
        assert_eq!(sch.tick(m(50)), vec![Action::Notify(EYES)]);
        // Eye reminder left open; stand-up falls due at 60 and joins it.
        assert!(run(&mut sch, m(50) + s(1), m(60) - s(1)).is_empty());
        assert_eq!(sch.tick(m(60)), vec![Action::Notify(STAND_UP_EYES)]);
    }

    #[test]
    fn folded_mode_attaches_eye_break_to_posture_changes() {
        let mut st = Settings::preset(Preset::SitStand);
        st.reminders.style = ReminderStyle::Notification;
        let mut sch = started(st, Some(Sitting));
        // No separate eye reminders at 20 or 40.
        assert!(run(&mut sch, Duration::ZERO, m(60) - s(1)).is_empty());
        assert_eq!(sch.tick(m(60)), vec![Action::Notify(STAND_UP_EYES)]);
        assert_eq!(sch.status(m(60)).next_eye_break_secs, None);
    }

    // ---- pause ----

    #[test]
    fn pause_freezes_timers() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.pause(m(30));
        assert!(run(&mut sch, m(30), m(90)).is_empty());
        let st = sch.status(m(90));
        assert_eq!(st.state, State::Paused);
        assert_eq!(st.next_posture_change_secs, Some(30 * 60));
        sch.resume(m(90));
        assert!(run(&mut sch, m(90), m(120) - s(1)).is_empty());
        assert_eq!(sch.tick(m(120)), vec![Action::Notify(STAND_UP)]);
    }

    #[test]
    fn pause_hides_open_reminder_and_it_returns_after_resume() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.tick(m(60));
        assert_eq!(sch.pause(m(61)), vec![Action::Hide]);
        sch.resume(m(80));
        assert_eq!(sch.tick(m(80)), vec![Action::Notify(STAND_UP)]);
    }

    // ---- away (idle / lock) ----

    #[test]
    fn no_reminders_while_away() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.away_started(m(55));
        assert!(run(&mut sch, m(55), m(70)).is_empty());
        assert_eq!(sch.status(m(70)).state, State::Away);
    }

    #[test]
    fn short_absence_changes_nothing() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.away_started(m(30));
        assert!(sch.away_ended(m(34)).is_empty());
        assert_eq!(sch.status(m(34)).state, State::Running);
        // Time away still counted as sitting.
        assert_eq!(sch.tick(m(60)), vec![Action::Notify(STAND_UP)]);
    }

    #[test]
    fn short_absence_past_due_fires_on_return() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.away_started(m(58));
        sch.away_ended(m(61));
        assert_eq!(sch.tick(m(61)), vec![Action::Notify(STAND_UP)]);
    }

    #[test]
    fn long_absence_counts_as_break_and_asks_posture() {
        let mut sch = started(Settings::default(), Some(Sitting));
        sch.tick(m(20));
        sch.away_started(m(21));
        assert_eq!(sch.away_ended(m(26)), vec![Action::Hide]);
        let st = sch.status(m(26));
        assert_eq!(st.state, State::AwaitingPosture);
        assert_eq!(st.posture, None);
        assert_eq!(st.pending, None);
        // No countdown until the user confirms.
        assert!(run(&mut sch, m(26), m(120)).is_empty());
        sch.start(m(120), Some(Standing)).unwrap();
        assert_eq!(sch.status(m(120)).next_posture_change_secs, Some(30 * 60));
    }

    #[test]
    fn long_absence_in_eyes_only_keeps_running_with_fresh_eye_timer() {
        let mut sch = started(Settings::preset(Preset::EyesOnly), None);
        sch.away_started(m(10));
        sch.away_ended(m(16));
        let st = sch.status(m(16));
        assert_eq!(st.state, State::Running);
        assert_eq!(st.next_eye_break_secs, Some(20 * 60));
    }

    #[test]
    fn away_is_ignored_when_paused() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.pause(m(10));
        sch.away_started(m(11));
        assert_eq!(sch.status(m(11)).state, State::Paused);
    }

    // ---- stop and settings ----

    #[test]
    fn stop_clears_everything() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.tick(m(60));
        assert_eq!(sch.stop(), vec![Action::Hide]);
        let st = sch.status(m(60));
        assert_eq!(st.state, State::Stopped);
        assert_eq!(st.next_posture_change_secs, None);
        assert!(run(&mut sch, m(60), m(200)).is_empty());
    }

    #[test]
    fn invalid_settings_are_rejected() {
        let mut sch = Scheduler::new(Settings::default());
        let mut bad = Settings::default();
        bad.posture.sit_minutes = 0;
        assert!(sch.update_settings(bad).is_err());
        assert_eq!(sch.settings().posture.sit_minutes, 60);
    }

    #[test]
    fn shorter_interval_applies_to_running_phase() {
        let mut sch = started(posture_only(), Some(Sitting));
        let mut st = posture_only();
        st.posture.sit_minutes = 45;
        sch.update_settings(st).unwrap();
        assert_eq!(sch.tick(m(45)), vec![Action::Notify(STAND_UP)]);
    }

    #[test]
    fn enabling_posture_while_running_asks_for_posture() {
        let mut sch = started(Settings::preset(Preset::EyesOnly), None);
        assert!(sch.update_settings(Settings::default()).unwrap().is_empty());
        assert_eq!(sch.status(m(1)).state, State::AwaitingPosture);
    }

    #[test]
    fn enabling_posture_with_eye_reminder_open_clears_it() {
        let mut sch = started(Settings::preset(Preset::EyesOnly), None);
        sch.tick(m(20));
        assert_eq!(
            sch.update_settings(Settings::default()).unwrap(),
            vec![Action::Hide]
        );
        let st = sch.status(m(20));
        assert_eq!(st.state, State::AwaitingPosture);
        assert_eq!(st.pending, None);
        assert_eq!(st.pending_stage, None);
    }

    #[test]
    fn disabling_posture_clears_open_posture_reminder() {
        let mut sch = started(Settings::default(), Some(Sitting));
        sch.tick(m(20));
        sch.respond(m(20), Response::Done);
        sch.tick(m(40));
        sch.respond(m(40), Response::Done);
        assert_eq!(sch.tick(m(60)), vec![Action::Notify(STAND_UP_EYES)]);
        assert_eq!(
            sch.update_settings(Settings::preset(Preset::EyesOnly))
                .unwrap(),
            vec![Action::Hide]
        );
        let st = sch.status(m(60));
        assert_eq!(st.pending, None);
        assert_eq!(st.posture, None);
        assert_eq!(st.state, State::Running);
        // The eye break is still due and fires again on its own.
        assert_eq!(sch.tick(m(60) + s(1)), vec![Action::Notify(EYES)]);
    }

    #[test]
    fn disabling_eyes_clears_open_eye_reminder() {
        let mut sch = started(Settings::default(), Some(Sitting));
        assert_eq!(sch.tick(m(20)), vec![Action::Notify(EYES)]);
        assert_eq!(
            sch.update_settings(posture_only()).unwrap(),
            vec![Action::Hide]
        );
        assert_eq!(sch.status(m(20)).pending, None);
        assert!(run(&mut sch, m(20), m(60) - s(1)).is_empty());
        assert_eq!(sch.tick(m(60)), vec![Action::Notify(STAND_UP)]);
    }

    #[test]
    fn changing_eye_mode_clears_open_eye_reminder() {
        let mut sch = started(Settings::default(), Some(Sitting));
        assert_eq!(sch.tick(m(20)), vec![Action::Notify(EYES)]);
        assert_eq!(
            sch.update_settings(Settings::preset(Preset::SitStand))
                .unwrap(),
            vec![Action::Hide]
        );
        assert_eq!(sch.status(m(20)).pending, None);
        // Folded mode: no eye timer, so nothing until the stand-up reminder.
        assert!(run(&mut sch, m(20), m(60) - s(1)).is_empty());
        assert_eq!(sch.tick(m(60)), vec![Action::Notify(STAND_UP_EYES)]);
    }

    #[test]
    fn unrelated_settings_change_keeps_open_reminder() {
        let mut sch = started(Settings::default(), Some(Sitting));
        sch.tick(m(20));
        let mut st = Settings::default();
        st.reminders.snooze_minutes = 10;
        assert!(sch.update_settings(st).unwrap().is_empty());
        assert_eq!(sch.status(m(20)).pending, Some(EYES));
    }

    #[test]
    fn posture_reminder_survives_eye_change_when_it_has_no_eye_break() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.tick(m(60));
        let mut st = posture_only();
        st.eyes.mode = EyeBreakMode::WithPostureChange;
        assert!(sch.update_settings(st).unwrap().is_empty());
        assert_eq!(sch.status(m(60)).pending, Some(STAND_UP));
    }

    // ---- status for the UI ----

    #[test]
    fn status_reports_pending_stage() {
        let mut sch = started(posture_only(), Some(Sitting));
        let st = sch.status(m(1));
        assert_eq!(st.pending_stage, None);
        assert_eq!(st.snooze_remaining_secs, None);
        sch.tick(m(60));
        let st = sch.status(m(60));
        assert_eq!(st.pending_stage, Some(PendingStage::Notified));
        assert_eq!(st.snooze_remaining_secs, None);
        sch.tick(m(62));
        assert_eq!(sch.status(m(62)).pending_stage, Some(PendingStage::Overlay));
    }

    #[test]
    fn status_reports_snooze_countdown() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.tick(m(60));
        sch.respond(m(60), Response::Snooze);
        let st = sch.status(m(61));
        assert_eq!(st.pending, Some(STAND_UP));
        assert_eq!(st.pending_stage, Some(PendingStage::Snoozed));
        assert_eq!(st.snooze_remaining_secs, Some(4 * 60));
        // Back as a notification when the snooze ends.
        sch.tick(m(65));
        let st = sch.status(m(65));
        assert_eq!(st.pending_stage, Some(PendingStage::Notified));
        assert_eq!(st.snooze_remaining_secs, None);
    }

    #[test]
    fn snooze_countdown_keeps_running_while_away() {
        let mut sch = started(posture_only(), Some(Sitting));
        sch.tick(m(60));
        sch.respond(m(60), Response::Snooze);
        sch.away_started(m(61));
        let st = sch.status(m(62));
        assert_eq!(st.state, State::Away);
        assert_eq!(st.snooze_remaining_secs, Some(3 * 60));
    }
}
