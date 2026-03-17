# usagemon

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Platform](https://img.shields.io/badge/platform-Windows-blue.svg)
![Tauri](https://img.shields.io/badge/Tauri-2.x-24C8D8.svg)
![Svelte](https://img.shields.io/badge/Svelte-5-FF3E00.svg)
![Rust](https://img.shields.io/badge/Rust-stable-CE422B.svg)

A Windows system tray app to monitor your Claude.ai usage limits in real time.

[![日本語](https://img.shields.io/badge/lang-日本語-blue?style=flat-square)](README-ja.md)

## Features

- **5h / 7d window** usage bars with reset countdown
- **History chart** (1h / 24h / 7d / 30d range tabs) powered by Chart.js
- **Two themes** — Default dark and EVA (Evangelion-inspired)
- **Auto-refresh** with configurable poll interval (5 / 15 / 30 / 60 min)
- **Launch on startup** option
- **System tray** integration — left-click to toggle window visibility
- Uses existing **Claude Code credentials** — no separate login required

## Requirements

- Windows 10/11
- [Claude Code](https://claude.ai/claude-code) installed and authenticated

## Installation

### Build from source

```bash
# Prerequisites: Node.js 18+, Rust stable, Visual Studio Build Tools

git clone https://github.com/misty-rc/usagemon.git
cd usagemon
npm install
npm run tauri build
```

Installer: `src-tauri/target/release/bundle/msi/*.msi`

### Development

```bash
npm run tauri dev
```

## Usage

1. Launch usagemon — the window appears and the tray icon is added
2. Usage data loads automatically from your Claude Code session
3. Left-click the tray icon to show/hide the window
4. Right-click the tray icon for quick refresh or quit
5. Click ⚙ to open Settings (poll interval, startup, theme)

## Tech Stack

| Layer    | Technology |
|----------|-----------|
| Frontend | Svelte 5, TypeScript, SvelteKit (adapter-static) |
| Backend  | Rust, Tauri 2 |
| Charts   | Chart.js |
| Auth     | Claude Code OAuth credentials (`~/.claude/.credentials.json`) |

## Acknowledgements

This project was inspired by and references the following works:

- **[claude-usage-bar](https://github.com/Blimp-Labs/claude-usage-bar)** by Blimp-Labs — macOS menu bar app for Claude usage monitoring. OAuth flow, API endpoint design, and field names were referenced from this project.
- **[ews-concept-new](https://github.com/bagusindrayana/ews-concept-new)** by bagusindrayana — Evangelion-inspired UI concept. Color palette and aesthetic design of the EVA theme were inspired by this project.

## License

[MIT](LICENSE) © misty
