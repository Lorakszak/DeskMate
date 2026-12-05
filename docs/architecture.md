# Architecture

## Layers

| Layer | Where | Knows about |
|---|---|---|
| Core | `crates/deskmate-core` | Scheduling rules only. No clock, no OS, no UI. |
| Shell | `src-tauri` | Tray, notifications, overlay, idle/lock, settings file. Feeds the core and executes its actions. |
| UI | `src/` | Status, settings and about screens, break screen. Talks to the shell over Tauri IPC. |

The core never reads the clock: every call takes `now` (monotonic time since app start)
and returns `Action`s (`Notify`, `ShowOverlay`, `Hide`). The shell ticks it about once a
second. This keeps all rules unit-testable and lets mobile later pre-compute
notification times instead of ticking live.

## Scheduling rules (v1)

Each rule has a unit test in `crates/deskmate-core/src/scheduler.rs`.

**Start**
- Nothing counts down until the user starts and confirms sitting or standing.
- Eyes-only mode starts without a posture.

**Posture cycle**
- Sit (default 60 min), reminder to stand, stand (default 30 min), reminder to sit, repeat.
- The next phase starts when the user presses **Done**, not when the reminder fired.
- **Skip** keeps the current posture and restarts a full phase.
- **Snooze** asks again after the snooze time (default 5 min).

**Eye breaks**
- Separate mode (default): every 20 min, 20 s.
- Folded mode: no eye timer; every posture reminder also asks for an eye break.
- Reminders due within the merge window (default 2 min) of each other become one.
- A reminder falling due while another is open is folded into it.

**Reminder style**
- Notification: never covers the screen. Closing the notification counts as snooze.
- Escalating (default): notification, then fullscreen overlay on all monitors if not
  answered within 2 min. Closing the notification does not stop escalation.
- Overlay: fullscreen straight away.
- Every overlay waits for an answer. An eye-only overlay shows a countdown with only
  Skip available; Done appears when the countdown ends.

**Break screen**
- Shows the reminder, the eye instruction when it includes an eye break, and one short
  tip: eye tips for an eye-only break, sit-down or stand-up tips for a posture change.
  Tips live in `src/lib/tips.ts` and stay within `docs/health-evidence.md`.
- The shell gives every overlay window opened together the same tip seed, so all
  monitors show the same tip, and a new break usually shows a different one.

**Sound** (off by default)
- Played once when a reminder is first shown, not when it is updated in place. A
  reminder that comes back after snooze or pause is shown again, so it plays again.
- Notifications carry the freedesktop `sound-name` hint (`message-new-instant`); the
  notification server plays it from the user's sound theme. No audio library needed.
- With the overlay style there is no notification, so the break screen plays a bundled
  chime (`static/sounds/chime.wav`, made by `scripts/make-chime.py`), from `overlay-0`
  only so it is heard once, not once per monitor.
- Escalating style: the notification plays it; the break screen that follows does not.

**Pause** (tray): timers freeze; an open reminder is hidden and comes back after resume.

**Away** (idle or screen locked)
- No reminders fire while away.
- Short absence (under 5 min): nothing changes; time away counts as normal.
- Long absence (5 min or more): counts as a break. Eye timer restarts, and the app waits
  for the user to confirm sitting or standing again. In eyes-only mode it keeps running.

**Settings changes** apply to the running phase: shortening the sitting time can make
the stand-up reminder due immediately.
- Turning posture reminders on while running eyes-only asks for sitting or standing.
- An open or snoozed reminder that no longer fits is cleared and hidden: posture turned
  off while it includes a posture change; eyes turned off, or the eye break mode
  changed, while it includes an eye break. Anything still due fires again on the next
  tick. It is also cleared when the change means asking for the posture again.
- Other changes (e.g. snooze length) leave an open reminder as it is.

**Status** for the UI and tray says which stage an open reminder is in (notification,
break screen, snoozed) and, while snoozed, how long until it comes back.

## Permissions

- `capabilities/default.json` (main window and overlays): `core:default` only.
- `capabilities/main.json` (main window only): the opener plugin may open exactly
  `https://github.com/Lorakszak/DeskMate`, for the About tab's link. Nothing else.
