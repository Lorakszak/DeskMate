// Short tips for the break screen, one per break. Kept to what the evidence summary in
// docs/health-evidence.md supports: gentle suggestions, no health claims or promises.
// Not included on purpose: palming or eye exercises, blue light, hydration.
import type { Reminder } from "./types";

export const EYE_TIPS: readonly string[] = [
  "Try a few slow, full blinks. Blinks tend to get rarer and shorter at a screen.",
  "Let your eyes rest on the farthest thing you can see, like a window or a far wall.",
  "Close your eyes for a moment and let them relax.",
  "If there is a window nearby, look outside and let your gaze settle on the distance.",
  "Keep your eyes off the screen for the whole break, even if it feels short.",
];

/** For any posture change. */
const POSTURE_TIPS: readonly string[] = [
  "The aim is to change position often, not to stand more.",
  "If you have a few minutes, a short, easy walk is a nice way to break up sitting.",
  "Now and then, take a longer break away from the desk, not just a quick switch.",
];

export const STAND_UP_TIPS: readonly string[] = [
  ...POSTURE_TIPS,
  "Take a few steps around the room before you settle in at the standing desk.",
  "While you stand, shift your weight and move your feet now and then.",
];

export const SIT_DOWN_TIPS: readonly string[] = [
  ...POSTURE_TIPS,
  "Take a few steps before you sit down.",
  "Changing position is the point, so a spell of sitting is part of the routine.",
];

/** Tips that fit a reminder: posture tips if it includes a posture change, else eye tips. */
export function tipsFor(reminder: Reminder): readonly string[] {
  if (reminder.change_to === "standing") return STAND_UP_TIPS;
  if (reminder.change_to === "sitting") return SIT_DOWN_TIPS;
  return EYE_TIPS;
}

/** One tip for a reminder. The same seed always gives the same tip. */
export function pickTip(reminder: Reminder, seed: number): string {
  const tips = tipsFor(reminder);
  const i = Math.abs(Math.trunc(seed)) % tips.length;
  return tips[i];
}
