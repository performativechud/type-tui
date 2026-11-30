# type-tui

A minimalist, offline-first, Rust-based terminal typing test inspired by Monkeytype.

## Features

- **Real English paragraphs** — 21 bundled passages, no random word generation
- **Character-level validation** — correct chars in gray, errors in red, cursor in royal blue
- **Live WPM & accuracy** — displayed directly under the passage
- **Time mode** — 15s / 30s / 60s presets
- **Word mode** — 25 / 50 / 100 word presets
- **Persistent history** — test results saved to `~/.local/share/type-tui/history.json`
- **Personal bests** — overall, per-duration, and per-word-count records
- **Completely offline** — no network, no telemetry, no accounts

## Installation

### One-liner (recommended)

```bash
curl -fsSL https://raw.githubusercontent.com/performativechud/type-tui/master/scripts/install.sh | bash
```

This clones the repo, builds the release binary, and installs to `~/.local/bin/type-tui`.

### From source

```bash
# Prerequisites: Rust toolchain (rustc, cargo)
# On Arch Linux:
sudo pacman -S rust

# Clone and build
cd ~/Projects/type-tui
cargo build --release

# Install to ~/.local/bin (ensure ~/.local/bin is in your PATH)
cp target/release/type-tui ~/.local/bin/type-tui

# Verify
type-tui
```

### Using cargo

```bash
cargo run --release
```

## Usage

Run `type-tui` from any terminal.

### Keyboard shortcuts

| Key | Action |
|-----|--------|
| `A-Z a-z 0-9` | Type characters |
| `Backspace` | Correct a mistake |
| `Enter` | Restart test (from Results) |
| `R` | Restart test |
| `Shift+R` | Restart test (any screen) |
| `Ctrl+R` | Restart test (any screen) |
| `Tab` | Cycle screens: Typing → Settings → Help → Typing / Results → History → Settings → Help → Typing |
| `Esc` | Exit (from Typing) or return to Typing (from other screens) |
| `Ctrl+C` | Exit |
| `F1` | Open Help |

### Screen navigation

```
Typing ──Tab──▶ Settings ──Tab──▶ Help
  │               │               │
  │               │               └──Esc/Tab──▶ Typing
  │               └──Esc──▶ Typing
  │
  └──Enter──▶ Results ──Tab──▶ History
                    │             │
                    │             └──Tab──▶ Settings ──Tab──▶ Help
                    │                                  │
                    └──Enter──▶ Typing                 └──Esc/Tab──▶ Typing
```

### Settings screen

Press `Tab` on the Typing screen to open Settings. Use number keys to switch mode:

| Key | Mode |
|-----|------|
| `1` | 15 seconds |
| `2` | 30 seconds |
| `3` | 60 seconds |
| `4` | 25 words |
| `5` | 50 words |
| `6` | 100 words |

Selecting a mode immediately restarts the test with that preset.

## Architecture

```
src/
├── main.rs      # Entry point, event loop, terminal lifecycle
├── app.rs       # Application state, screen enum, settings
├── engine.rs    # Character-level typing engine (validation, backspace, completion)
├── render.rs    # Ratatui rendering (all four screens, word-boundary wrapping)
├── input.rs     # Crossterm key handling, screen navigation
├── timer.rs     # Timer state machine (time/word modes)
├── passages.rs  # 21 bundled English passages, random selection
├── stats.rs     # WPM and accuracy calculations
└── history.rs   # XDG-based persistence, personal bests
```

### Key design decisions

- **Passage immutability** — the active passage is selected once per test and never replaced during typing. A new passage loads only on explicit restart or timed-mode completion.
- **Word-boundary wrapping** — lines wrap at spaces, not at fixed character counts. A 70-column constraint keeps the passage centered with generous margins.
- **Wall-clock timing** — the test timer starts on the first keystroke, not on app launch.
- **XDG persistence** — history lives in `~/.local/share/type-tui/history.json` (or `$XDG_DATA_HOME/type-tui/`).

## Dependencies

| Crate | Purpose |
|-------|---------|
| `ratatui` 0.30 | Terminal UI rendering |
| `crossterm` 0.29 | Terminal input and raw mode |
| `serde` 1.0 | History serialization |
| `serde_json` 1.0 | JSON persistence |
| `chrono` 0.4 | Timestamps for history entries |

## Development

```bash
cargo test              # 60 unit tests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo build --release
cp target/release/type-tui ~/.local/bin/
```

## Limitations

- No interactive TTY testing was performed in the development environment
- Passage selection is time-hash-based, not true random
- History is capped at 100 entries
- Unicode wide characters (CJK, emoji) may render at incorrect widths in the wrapping logic
