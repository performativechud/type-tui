# type-tui

A minimalist, offline-first, Rust-based terminal typing test inspired by Monkeytype.

## Features

- **Real English paragraphs** — 21 bundled passages, no random word generation
- **Character-level validation** — correct chars bright, errors in red, inverted cursor in the accent color
- **Live WPM, accuracy, raw WPM** — displayed directly under the passage (toggleable)
- **Count-up/count-down header** — timer or word progress always visible
- **Compact CLI** — `type-tui 30`, `type-tui 50w`, `type-tui zen`
- **Time mode** — 15s / 30s / 60s presets
- **Word mode** — 25 / 50 / 100 word presets
- **Zen mode** — no timer, type until you press Enter to finish
- **Passage sources** — Bundled passages, custom file, or random words
- **Character filters** — No capitals, no punctuation, no numbers, letters only
- **Punctuation mode** — Add punctuation to random word passages
- **Numbers mode** — Include numbers in random word passages
- **Sound** — Terminal bell on keystroke (toggleable)
- **Persistent history** — test results saved to `~/.local/share/type-tui/history.json`
- **Personal bests** — overall, per-duration, and per-word-count records
- **5 themes** — Default, Catppuccin Mocha, Monokai, Dracula, Nord; cycle with `c`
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

Run `type-tui` from any terminal. Pick a mode inline:

```bash
type-tui            # last saved mode (default 30s)
type-tui 60         # 60-second test
type-tui 25w        # 25-word test
type-tui zen        # no timer; press Enter to finish
type-tui 30 -T nord # 30 seconds, Nord theme
type-tui --help     # all options
```

Classic flags still work: `-t/--time`, `-w/--words`, `-z/--zen`,
`-T/--theme`, `-p/--passage`. Attached values like `-t60` and `-w100` are accepted.

### Keyboard shortcuts

#### Global (all screens)

| Key | Action |
|-----|--------|
| `A-Z a-z 0-9` | Type characters |
| `Backspace` | Correct a mistake |
| `Enter` | Restart test (from Results) / Finish test (Zen mode) |
| `Ctrl+R` | Restart test (any screen) |
| `Shift+R` | Restart test (outside Typing; inside Typing it types `R`) |
| `Tab` | Cycle screens: Typing → Settings → Help → Typing / Results → History → Settings → Help → Typing |
| `Esc` | Exit (from Typing) or return to Typing (from other screens) |
| `Ctrl+C` | Exit |
| `F1` | Open Help |

#### Settings screen only

| Key | Action |
|-----|--------|
| `1` | 15 seconds |
| `2` | 30 seconds |
| `3` | 60 seconds |
| `4` | 25 words |
| `5` | 50 words |
| `6` | 100 words |
| `7` | Zen mode (no timer) |
| `8` | Passage source: Bundled passages |
| `9` | Passage source: Custom file |
| `0` | Passage source: Random words |
| `q` | Toggle: No capitals |
| `w` | Toggle: No punctuation |
| `e` | Toggle: No numbers |
| `r` | Toggle: Letters only (a-z, overrides q/w/e) |
| `t` | Toggle: Zen mode |
| `y` | Toggle: Punctuation mode (random words) |
| `u` | Toggle: Numbers mode (random words) |
| `i` | Toggle: Show live WPM/accuracy |
| `p` | Toggle: Sound (terminal bell) |
| `c` | Cycle theme (Default → Catppuccin → Monokai → Dracula → Nord) |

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

Press `Tab` on the Typing screen to open Settings. The screen shows current values for all options. Press the indicated keys to toggle or change settings — changes take effect immediately and are saved to the config file.

#### Mode presets (1–7)

- **1 / 2 / 3** — Time mode: 15s, 30s, 60s
- **4 / 5 / 6** — Word mode: 25, 50, 100 words
- **7** — Zen mode: no timer, press Enter to finish and see results

#### Passage source (8 / 9 / 0)

- **8** — Bundled: 21 curated English prose passages
- **9** — Custom file: uses the full `custom_passage` file. The path comes from the config or `-p`; with no path set, key 9 does nothing.
- **0** — Random words: generates a passage from common English words (count = word mode target, or 50 default)

#### Character filters (q / w / e / r)

- **q** — No capitals: convert all letters to lowercase
- **w** — No punctuation: strip `.,!?;:"'()[]{}...` etc.
- **e** — No numbers: strip digits 0-9
- **r** — Letters only: keep only a-z and spaces (overrides q/w/e)

Filters apply to bundled passages, random words, and custom files.

#### Other toggles (t / y / u / i / p / c)

- **t** — Zen mode: same as pressing 7, but as a toggle
- **y** — Punctuation mode: when using Random Words, occasionally insert punctuation
- **u** — Numbers mode: when using Random Words, occasionally insert numbers
- **i** — Show live stats: toggle the WPM/accuracy line under the passage
- **p** — Sound: play terminal bell (ASCII BEL) on each keystroke
- **c** — Cycle the color theme; the choice is saved

### Configuration file

Settings are persisted to the XDG config directory:

```
~/.config/type-tui/config.toml
```

Example:

```toml
mode = "time"
duration = 30
word_count = 50
theme = "catppuccin"
passage_source = "bundled"
custom_passage = ""
char_filters = { no_capitals = false, no_punctuation = false, no_numbers = false, letters_only = false }
punctuation_mode = false
numbers_mode = false
show_live_stats = true
sound = false
```

### Custom passages

Use `type-tui -p /path/to/file.txt`, or set `passage_source = "custom_file"` and
`custom_passage = "/path/to/file.txt"` in the config. The whole file is read and
joined into one passage. Character filters are applied to the custom text as well.

### Themes

Press `Tab` from Typing to reach Settings and press `c` to cycle themes.
You can also set the `theme` field in the config file, or pass `-T <name>`:

- `default` — dark blue-gray with royal blue accent
- `catppuccin` — Catppuccin Mocha
- `monokai` — classic Monokai
- `dracula` — Dracula theme
- `nord` — Nord theme

### History

Test results are saved to:

```
~/.local/share/type-tui/history.json
```

The History screen (`Tab` from Results) shows:
- Personal bests: overall best WPM and accuracy
- Best WPM per duration (Time mode) and per word count (Word mode)
- A WPM sparkline plus recent tests (last 8, capped at 100 total entries)

### Zen mode

Zen mode (`7` or `t` in Settings) removes the timer entirely. Type at your own pace — press `Enter` when you want to finish and see your results. The test continues with new passages until you press Enter.

## Architecture

```
src/
├── main.rs      # Entry point, event loop, terminal lifecycle
├── app.rs       # Application state, screen enum, settings
├── engine.rs    # Character-level typing engine (validation, backspace, completion)
├── render.rs    # Ratatui rendering (all five screens, word-boundary wrapping)
├── input.rs     # Crossterm key handling, screen navigation
├── passages.rs  # 21 bundled passages, filtering, random word generation
├── stats.rs     # WPM, raw WPM, consistency, burst WPM, accuracy calculations
├── history.rs   # XDG-based persistence, personal bests
└── config.rs    # TOML config, themes, passage sources, character filters
```

### Key design decisions

- **Passage immutability** — the active passage is selected once per test and never replaced during typing. A new passage loads only on explicit restart or timed-mode completion.
- **Word-boundary wrapping** — lines wrap at spaces, not at fixed character counts. A 76-column constraint keeps the passage centered with generous margins.
- **Wall-clock timing** — the test timer starts on the first keystroke, not on app launch.
- **Honest accuracy** — accuracy counts every keystroke, including mistakes you later backspace over.
- **Cached passage chars** — the passage is collected once per test, not on every keystroke.
- **XDG persistence** — config in `~/.config/type-tui/config.toml`, history in `~/.local/share/type-tui/history.json` (or `$XDG_CONFIG_HOME`/`$XDG_DATA_HOME`).
- **Filters applied at load time** — character filters transform the passage once when loaded, so the engine sees the filtered text.

## Dependencies

| Crate | Purpose |
|-------|---------|
| `ratatui` 0.30 | Terminal UI rendering |
| `crossterm` 0.29 | Terminal input and raw mode |
| `serde` 1.0 | History/config serialization |
| `serde_json` 1.0 | JSON persistence |
| `toml` 0.8 | TOML config parsing |
| `chrono` 0.4 | Timestamps for history entries |
| `rand` 0.8 | Random passage/word selection |
| `dirs` 5.0 | XDG directory resolution |

## Development

```bash
cargo test              # 82 tests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo build --release
cp target/release/type-tui ~/.local/bin/
```

## Limitations

- No interactive TTY testing was performed in the development environment
- Passage selection is time-hash-based, not cryptographically random
- History is capped at 100 entries
- Unicode wide characters (CJK, emoji) may render at incorrect widths in the wrapping logic
- Consistency and burst metrics cover the current passage, not earlier passages in a long test

## License

MIT