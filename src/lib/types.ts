// TypeScript mirrors of the Rust core types (Settings, Status, Reminder).
// Field names and enum values match the core's serde output (snake_case).

export type Posture = "sitting" | "standing";

export type Response = "done" | "snooze" | "skip" | "dismissed";

export interface Reminder {
  /** The posture to switch to, if this reminder includes a posture change. */
  change_to: Posture | null;
  eye_break: boolean;
}

export type SchedulerState =
  | "stopped"
  | "awaiting_posture"
  | "running"
  | "paused"
  | "away";

export interface Status {
  state: SchedulerState;
  posture: Posture | null;
  next_posture_change_secs: number | null;
  next_eye_break_secs: number | null;
  pending: Reminder | null;
}

export type EyeBreakMode = "separate" | "with_posture_change";

export type ReminderStyle = "notification" | "escalating" | "overlay";

export interface Settings {
  posture: {
    enabled: boolean;
    sit_minutes: number;
    stand_minutes: number;
  };
  eyes: {
    enabled: boolean;
    mode: EyeBreakMode;
    interval_minutes: number;
    break_seconds: number;
  };
  reminders: {
    style: ReminderStyle;
    escalate_after_seconds: number;
    snooze_minutes: number;
    merge_window_seconds: number;
  };
  away: {
    break_after_minutes: number;
  };
}
