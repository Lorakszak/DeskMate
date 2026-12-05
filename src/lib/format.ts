// Display helpers shared by the main window and the break overlay.
import type { Posture, Reminder } from "./types";

/** Seconds as mm:ss (minutes keep counting past 59). */
export function mmss(totalSeconds: number): string {
  const s = Math.max(0, Math.floor(totalSeconds));
  const minutes = Math.floor(s / 60);
  const seconds = s % 60;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}

export function postureLabel(posture: Posture): string {
  return posture === "sitting" ? "Sitting" : "Standing";
}

/** Headline for a reminder, e.g. "Time to stand up and rest your eyes". */
export function reminderTitle(reminder: Reminder): string {
  const move =
    reminder.change_to === "standing"
      ? "Time to stand up"
      : reminder.change_to === "sitting"
        ? "Time to sit down"
        : null;
  if (move && reminder.eye_break) return `${move} and rest your eyes`;
  return move ?? "Rest your eyes";
}

/** What a reminder is about, e.g. "Stand-up reminder". */
export function reminderKind(reminder: Reminder): string {
  const move =
    reminder.change_to === "standing"
      ? "Stand-up"
      : reminder.change_to === "sitting"
        ? "Sit-down"
        : null;
  if (move && reminder.eye_break) return `${move} and eye break reminder`;
  return move ? `${move} reminder` : "Eye break reminder";
}

export const EYE_TIP = "Look about 6 m away and blink fully.";
