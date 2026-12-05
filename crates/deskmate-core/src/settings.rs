//! User settings: posture cycle (sit/stand durations), eye break interval and length,
//! eye break mode (separate timer or folded into posture changes), reminder style
//! (notification, escalating, overlay), snooze length, reminder sound. Presets and
//! defaults live here.
//!
//! Every field has a default, so a partial settings file still loads.

use std::time::Duration;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Settings {
    pub posture: PostureSettings,
    pub eyes: EyeSettings,
    pub reminders: ReminderSettings,
    pub away: AwaySettings,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PostureSettings {
    pub enabled: bool,
    pub sit_minutes: u32,
    pub stand_minutes: u32,
}

impl Default for PostureSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            sit_minutes: 60,
            stand_minutes: 30,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EyeBreakMode {
    /// Eye breaks run on their own timer.
    Separate,
    /// No eye timer: every posture change reminder also asks for an eye break.
    WithPostureChange,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EyeSettings {
    pub enabled: bool,
    pub mode: EyeBreakMode,
    pub interval_minutes: u32,
    pub break_seconds: u32,
}

impl Default for EyeSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: EyeBreakMode::Separate,
            interval_minutes: 20,
            break_seconds: 20,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReminderStyle {
    /// Notifications only; never covers the screen.
    Notification,
    /// Notification first, fullscreen overlay if not answered in time.
    Escalating,
    /// Fullscreen overlay straight away.
    Overlay,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReminderSettings {
    pub style: ReminderStyle,
    pub escalate_after_seconds: u32,
    pub snooze_minutes: u32,
    /// Reminders due within this window of each other are shown as one.
    pub merge_window_seconds: u32,
    /// Play a sound when a reminder is first shown. Off by default.
    pub sound: bool,
}

impl Default for ReminderSettings {
    fn default() -> Self {
        Self {
            style: ReminderStyle::Escalating,
            escalate_after_seconds: 120,
            snooze_minutes: 5,
            merge_window_seconds: 120,
            sound: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AwaySettings {
    /// Being away (idle or locked) at least this long counts as a break.
    pub break_after_minutes: u32,
}

impl Default for AwaySettings {
    fn default() -> Self {
        Self {
            break_after_minutes: 5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    /// Posture cycle plus separate eye breaks.
    Full,
    /// Posture cycle; eye break folded into each posture change.
    SitStand,
    /// Eye breaks only.
    EyesOnly,
}

fn mins(m: u32) -> Duration {
    Duration::from_secs(u64::from(m) * 60)
}

fn secs(s: u32) -> Duration {
    Duration::from_secs(u64::from(s))
}

impl Settings {
    pub fn preset(preset: Preset) -> Self {
        let mut s = Self::default();
        match preset {
            Preset::Full => {}
            Preset::SitStand => s.eyes.mode = EyeBreakMode::WithPostureChange,
            Preset::EyesOnly => s.posture.enabled = false,
        }
        s
    }

    /// Returns every problem found, so the UI can show them all at once.
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        let mut range = |name: &str, value: u32, min: u32, max: u32| {
            if !(min..=max).contains(&value) {
                errors.push(format!("{name} must be between {min} and {max}"));
            }
        };
        range("Sitting minutes", self.posture.sit_minutes, 1, 480);
        range("Standing minutes", self.posture.stand_minutes, 1, 480);
        range(
            "Eye break interval minutes",
            self.eyes.interval_minutes,
            1,
            240,
        );
        range("Eye break seconds", self.eyes.break_seconds, 5, 600);
        range(
            "Escalate after seconds",
            self.reminders.escalate_after_seconds,
            10,
            3600,
        );
        range("Snooze minutes", self.reminders.snooze_minutes, 1, 120);
        range(
            "Merge window seconds",
            self.reminders.merge_window_seconds,
            0,
            600,
        );
        range("Away break minutes", self.away.break_after_minutes, 1, 120);

        if !self.posture.enabled && !self.eyes.enabled {
            errors.push("Enable at least one of posture or eye reminders".into());
        }
        if !self.posture.enabled
            && self.eyes.enabled
            && self.eyes.mode == EyeBreakMode::WithPostureChange
        {
            errors.push("Eye breaks with posture changes need posture reminders enabled".into());
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    pub fn sit(&self) -> Duration {
        mins(self.posture.sit_minutes)
    }
    pub fn stand(&self) -> Duration {
        mins(self.posture.stand_minutes)
    }
    pub fn eye_interval(&self) -> Duration {
        mins(self.eyes.interval_minutes)
    }
    pub fn eye_break(&self) -> Duration {
        secs(self.eyes.break_seconds)
    }
    pub fn escalate_after(&self) -> Duration {
        secs(self.reminders.escalate_after_seconds)
    }
    pub fn snooze(&self) -> Duration {
        mins(self.reminders.snooze_minutes)
    }
    pub fn merge_window(&self) -> Duration {
        secs(self.reminders.merge_window_seconds)
    }
    pub fn away_break(&self) -> Duration {
        mins(self.away.break_after_minutes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_agreed_v1_values() {
        let s = Settings::default();
        assert_eq!(s.posture.sit_minutes, 60);
        assert_eq!(s.posture.stand_minutes, 30);
        assert_eq!(s.eyes.mode, EyeBreakMode::Separate);
        assert_eq!(s.eyes.interval_minutes, 20);
        assert_eq!(s.eyes.break_seconds, 20);
        assert_eq!(s.reminders.style, ReminderStyle::Escalating);
        assert_eq!(s.reminders.escalate_after_seconds, 120);
        assert_eq!(s.away.break_after_minutes, 5);
        assert!(!s.reminders.sound);
        assert!(s.validate().is_ok());
    }

    #[test]
    fn presets_are_valid() {
        for p in [Preset::Full, Preset::SitStand, Preset::EyesOnly] {
            assert!(Settings::preset(p).validate().is_ok(), "{p:?}");
        }
        assert!(!Settings::preset(Preset::EyesOnly).posture.enabled);
        assert_eq!(
            Settings::preset(Preset::SitStand).eyes.mode,
            EyeBreakMode::WithPostureChange
        );
    }

    #[test]
    fn validation_reports_all_errors() {
        let mut s = Settings::default();
        s.posture.sit_minutes = 0;
        s.eyes.break_seconds = 1;
        let errors = s.validate().unwrap_err();
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn nothing_enabled_is_invalid() {
        let mut s = Settings::default();
        s.posture.enabled = false;
        s.eyes.enabled = false;
        assert!(s.validate().is_err());
    }

    #[test]
    fn folded_eye_breaks_need_posture() {
        let mut s = Settings::preset(Preset::SitStand);
        s.posture.enabled = false;
        assert!(s.validate().is_err());
    }

    #[test]
    fn partial_input_fills_defaults() {
        let s: Settings = serde_json::from_str(
            r#"{"posture":{"sit_minutes":45},"eyes":{"mode":"with_posture_change"}}"#,
        )
        .unwrap();
        assert_eq!(s.posture.sit_minutes, 45);
        assert_eq!(s.posture.stand_minutes, 30);
        assert!(s.posture.enabled);
        assert_eq!(s.eyes.mode, EyeBreakMode::WithPostureChange);
        assert_eq!(s.reminders, ReminderSettings::default());
    }

    #[test]
    fn file_without_sound_loads_with_sound_off() {
        // A reminders section written before the sound option existed.
        let s: Settings = serde_json::from_str(
            r#"{"reminders":{"style":"overlay","escalate_after_seconds":60,"snooze_minutes":10,"merge_window_seconds":30}}"#,
        )
        .unwrap();
        assert_eq!(s.reminders.style, ReminderStyle::Overlay);
        assert_eq!(s.reminders.snooze_minutes, 10);
        assert!(!s.reminders.sound);
    }
}
