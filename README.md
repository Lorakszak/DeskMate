# DeskMate

Reminders to switch between sitting and standing, and to rest your eyes from the screen.
Free and open source (GPL-3.0). Linux first; Windows, macOS and mobile later.

Not medical advice.

## Project layout

DeskMate is a [Tauri 2](https://tauri.app) app: a Rust backend that opens a window
running a Svelte frontend. Tauri's standard layout keeps the frontend at the repo root
and the Rust app in `src-tauri/`.

```
DeskMate/
│
│  ── FRONTEND (Svelte + TypeScript, runs inside the window) ──
├── src/                   UI code
│   ├── routes/            pages: main window (+page.svelte), break screen (overlay/)
│   └── lib/               components, api.ts (calls into Rust), types.ts
├── static/                UI assets
├── package.json           frontend dependencies + npm scripts
├── vite.config.js         frontend build tool
├── svelte.config.js       frontend framework
├── tsconfig.json          TypeScript
│
│  ── BACKEND (Rust, native process) ──
├── src-tauri/             app shell: tray, notifications, break overlay,
│                          idle/lock detection, settings file, commands for the UI
├── crates/deskmate-core/  scheduling logic only: no UI, no OS calls, unit-tested
├── Cargo.toml             Rust workspace tying the two crates together
│
│  ── PROJECT ──
└── docs/                  architecture, health evidence, technical findings
```

The UI talks to Rust through `src/lib/api.ts` (calls) and Tauri events (Rust to UI).
The Rust side of that boundary is `src-tauri/src/commands.rs`.

## Development

Prerequisites (Fedora):

```
sudo dnf install webkit2gtk4.1-devel openssl-devel curl wget file \
  libappindicator-gtk3-devel librsvg2-devel libxdo-devel gtk3-devel
sudo dnf group install c-development
```

Plus [Rust](https://rustup.rs) and Node.js.

```
npm install
npm run tauri dev       # run the app with hot reload
cargo test --workspace  # run Rust tests
```
