<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="128" alt="DeskMate icon">

# DeskMate

**Reminders to switch between sitting and standing, and to rest your eyes.**

[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](LICENSE)
![Platform: Linux](https://img.shields.io/badge/platform-Linux-informational)
![Status: pre-release](https://img.shields.io/badge/status-pre--release-orange)

</div>

If you work at a desk for hours, the problem is not sitting or standing as such: it is
staying in one position for too long. DeskMate runs while you work and nudges you to
change position on a cycle you choose, and to look away from the screen now and then.

It is free, open source, has no accounts and sends no data anywhere.

<p align="center">
  <img src="docs/images/status.png" width="380" alt="DeskMate status: sitting, stand up in 59 minutes, eye break in 19 minutes">
  &nbsp;
  <img src="docs/images/settings.png" width="300" alt="DeskMate settings tab">
</p>

<p align="center">
  <img src="docs/images/break-screen.png" width="760" alt="Break screen: time to stand up and rest your eyes, with Done, Snooze and Skip">
  <br>
  <em>The break screen covers every monitor when a reminder goes unanswered.</em>
</p>

## Features

- **Sit/stand cycle.** Sit for 60 minutes, stand for 30, repeat. Every duration is adjustable.
- **Eye breaks.** A short break every 20 minutes, on its own timer or folded into each posture change.
- **You stay in control.** Nothing counts down until you confirm whether you are sitting or
  standing. Every reminder can be answered with **Done**, **Snooze** or **Skip**, and the next
  phase starts when you press Done, not when the reminder fired.
- **Escalating reminders.** A notification first, then a fullscreen break screen on every
  monitor if you do not respond. Or choose notifications only, or the break screen straight away.
- **Knows when you are away.** Timers pause while you are idle or the screen is locked. Away
  for 5 minutes or more counts as a break, and DeskMate asks for your position again when you return.
- **Clear status.** The window and the tray menu always say what is happening, in plain words.
- **Presets.** Full (posture and eyes), Sit/Stand, or Eyes only.
- **Lightweight.** A native Rust app using the system webview. It runs in the tray when its
  window is closed, and does not start automatically: you open it when you start working.

## Installation

DeskMate has not had its first release yet. Packages (`.rpm`, `.deb`, AppImage) will be
published on the [Releases](https://github.com/Lorakszak/DeskMate/releases) page. Until then,
you can [build it from source](#building-from-source).

## Usage

1. Open DeskMate and choose **Start sitting** or **Start standing**.
2. When a reminder appears, switch position (or rest your eyes) and press **Done**.
   **Snooze** asks again in a few minutes; **Skip** keeps your current position for another full period.
3. Close the window to keep DeskMate running in the tray. Use the tray menu to reopen it,
   pause, or quit.

## Configuration

Everything is adjustable in the **Settings** tab. Settings are stored in
`~/.config/deskmate/settings.toml` and can also be edited by hand; any setting left out
uses its default.

```toml
[posture]
enabled = true
sit_minutes = 60
stand_minutes = 30

[eyes]
enabled = true
mode = "separate"            # or "with_posture_change"
interval_minutes = 20
break_seconds = 20

[reminders]
style = "escalating"         # "notification", "escalating" or "overlay"
escalate_after_seconds = 120
snooze_minutes = 5
sound = false                # play a sound with reminders

[away]
break_after_minutes = 5
```

## Platform support

| Platform | Status |
|---|---|
| Linux, KDE Plasma (Wayland) | Supported and tested |
| Other Linux desktops | Expected to work; idle detection needs a compositor with the `ext-idle-notify-v1` Wayland protocol. Not yet tested |
| Windows, macOS | Planned |
| Android | Planned |

## About the health guidance

DeskMate's defaults and tips are based on a review of the research on breaks, posture
changes and eye strain. The evidence is more modest than popular rules suggest: for
example, the "20-20-20 rule" is a memory aid rather than a proven prescription. See
[docs/health-evidence.md](docs/health-evidence.md) for what the research does and does
not support.

**DeskMate is not medical advice.** If you have pain or vision problems, talk to a
health professional.

## Building from source

DeskMate is a [Tauri 2](https://tauri.app) app with a Rust backend and a Svelte frontend.

**Prerequisites (Fedora):**

```sh
sudo dnf install webkit2gtk4.1-devel openssl-devel curl wget file \
  libappindicator-gtk3-devel librsvg2-devel libxdo-devel gtk3-devel
sudo dnf group install c-development
```

For other distributions, see [Tauri's prerequisites](https://tauri.app/start/prerequisites/).
You also need [Rust](https://rustup.rs) and [Node.js](https://nodejs.org).

**Build and run:**

```sh
npm install
npm run tauri dev        # run with hot reload
npm run tauri build      # build release packages
```

**Checks:**

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
npm run check
```

### Project layout

```
DeskMate/
│
│  ── FRONTEND (Svelte + TypeScript, runs inside the window) ──
├── src/                   UI code
│   ├── routes/            pages: main window (+page.svelte), break screen (overlay/)
│   └── lib/               components, api.ts (calls into Rust), types.ts
├── static/                UI assets
├── package.json           frontend dependencies + npm scripts
│
│  ── BACKEND (Rust, native process) ──
├── src-tauri/             app shell: tray, notifications, break screen,
│                          idle/lock detection, settings file, commands for the UI
├── crates/deskmate-core/  scheduling logic only: no UI, no OS calls, unit-tested
├── Cargo.toml             Rust workspace tying the two crates together
│
│  ── PROJECT ──
└── docs/                  architecture, health evidence, technical notes
```

The scheduling rules live in a pure Rust crate with no clock, OS or UI dependencies, so
every rule is unit-tested and the same logic can later drive other platforms. See
[docs/architecture.md](docs/architecture.md) for the full set of rules.

## Contributing

Bug reports and ideas are welcome in [Issues](https://github.com/Lorakszak/DeskMate/issues).
For code changes, open an issue first for anything larger than a small fix, keep commits
focused, and make sure the checks above pass.

## License

DeskMate is free software, licensed under the [GNU General Public License v3.0](LICENSE).
