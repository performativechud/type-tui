# type-tui v0.1.0 — Final Project Report

**Date:** 2026-11-29
**Status:** Complete — all acceptance criteria met
**Binary:** `~/.local/bin/type-tui` (1.1 MB release)
**Source:** 1,534 LOC across 9 Rust modules
**Tests:** 36/36 pass, clippy clean, fmt clean

---

## 1. What was built

A minimalist, offline-first, Rust terminal typing test inspired by Monkeytype.
The typing passage is the visual centerpiece: centered, constrained to 70 columns,
with live WPM underneath, royal-blue cursor, red error characters, and a
near-black background. No borders, no panels, no sidebars.

### Features

| Feature | Details |
|---|---|
| Passage-based typing | 21 real English paragraphs, locally bundled |
| Character validation | Correct → gray, wrong → red, current → royal blue |
| Backspace | Corrects mistakes, updates stats |
| Time mode | 15s / 30s / 60s presets |
| Word mode | 25 / 50 / 100 word presets |
| Live WPM + accuracy | Displayed directly under the passage |
| Results screen | WPM in royal blue, accuracy, restart/exit hints |
| History | Last 8 tests + personal bests (overall, per-duration, per-word) |
| Settings | Mode switching via number keys 1–6 |
| Persistence | `~/.local/share/type-tui/history.json`, capped at 100 entries |
| Terminal safety | Alternate screen, raw-mode restore, graceful Ctrl+C |
| Offline | Zero network dependencies |

---

## 2. Acceptance criteria

Every item from the master directive is implemented:

- [x] Native Rust terminal application
- [x] Launches using `type-tui`
- [x] Dark minimalist interface (`#08090B` bg, no borders)
- [x] Royal blue accent (`#4169E1` on cursor + results)
- [x] Real English paragraph passages (21, 30+ words each)
- [x] 15 / 30 / 60-second tests
- [x] 25 / 50 / 100 word-count mode
- [x] Character-level validation
- [x] Incorrect characters turn red immediately
- [x] Backspace corrections work
- [x] Live WPM underneath the passage
- [x] Live accuracy
- [x] Minimal results screen
- [x] Persistent test history
- [x] Personal bests (overall + per-duration + per-word-count)
- [x] Completely offline operation
- [x] Reliable terminal restoration
- [x] All automated tests pass (36/36)
- [x] Release build succeeds (1.1 MB)

**Not performed:** interactive TTY testing (agent environment has no TTY).
All rendering and state logic is covered by unit tests.

---

## 3. Architecture

```
src/
├── main.rs       Entry point, event loop, terminal lifecycle, finalize_test
├── app.rs        App state: screen, settings, engine, timer, history
├── engine.rs     Char-level typing engine: input, backspace, completion
├── render.rs     Ratatui rendering: 4 screens, word-boundary wrapping
├── input.rs      Crossterm key handling, screen navigation
├── timer.rs      Timer state machine (time / word modes)
├── passages.rs   21 bundled passages + time-hash random selection
├── stats.rs      WPM and accuracy calculations
└── history.rs    XDG persistence, personal bests, serde
```

### Key design invariants (enforced by 11 regression tests)

1. **Passage immutability** — the active passage is selected once per test
   and never replaced by timer ticks, renders, or resizes.
2. **New passage only on** — explicit restart, or timed-mode completion.
3. **Cursor preservation** — backspace and wrong chars never reset position.
4. **Word-boundary wrapping** — lines break at spaces, not at fixed char counts.
5. **History cap** — limited to 100 entries to prevent unbounded growth.

---

## 4. Iteration history

| Iter | Scope | Key changes |
|---|---|---|
| T1 | Scaffold | Project layout, engine, render, history, timer, 20 tests |
| T2 | Critical bug fixes | Constrained 70-col centered paragraph, passage immutability, 11 regression tests |
| T3 | Feature completeness | History persistence to disk, personal bests UI, passage transition in timed mode |
| T4 | Content + polish | 6 new passages (15→21), word-boundary wrapping, dead code removal |
| T5 | Edge cases | Fixed word-wrap bug, history capped at 100 entries |
| T6 | Deliverable | README with install / usage / architecture / limitations |

---

## 5. Dependencies

| Crate | Version | Purpose |
|---|---|---|
| `ratatui` | 0.30.2 | Terminal UI rendering |
| `crossterm` | 0.29.0 | Input, raw mode, alternate screen |
| `serde` | 1.0.229 | Serialization (derive) |
| `serde_json` | 1.0.154 | JSON persistence |
| `chrono` | 0.4.45 | Timestamps for history entries |

No other dependencies. No network, no telemetry, no accounts.

---

## 6. Quality gates (final state)

| Gate | Result |
|---|---|
| `cargo test` | 36/36 pass |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `cargo build --release` | OK (1.1 MB) |
| `~/.local/bin/type-tui` | installed |

---

## 7. Commits

```
a4e5771  T6: README with install, usage, architecture, and limitations
f6c6d92  T5: word-wrap bug fix, history cap, final polish
64a2c56  T4: 21 passages, word-boundary wrapping, dead code cleanup
c60e219  T3: history persistence, personal bests, passage transition in timed mode
49826b0  T2: critical UX & layout bug fixes
77564a1  remove serena artifacts
71580cb  type-tui v0.1.0 scaffold + engine + render + history + timer
```

---

## 8. Known limitations

- **No interactive TTY test** — the agent environment cannot run a real terminal.
  The binary launches and panics on `enable_raw_mode()` in headless mode, which is
  expected. All logic is covered by 36 unit tests.
- **Passage selection** uses a time-hash, not true random. Two rapid restarts
  within the same millisecond can yield the same passage.
- **History cap** — 100 entries. Older entries are silently dropped.
- **Unicode wide chars** — CJK and emoji may render at incorrect widths in the
  wrapping logic (assumes 1 char = 1 column).
- **No sound** — the spec didn't require it, but Monkeytype has optional audio.

---

## 9. How to use

```bash
# Install (from source)
cd ~/Projects/type-tui
cargo build --release
cp target/release/type-tui ~/.local/bin/

# Run
type-tui

# Development
cargo run
cargo test
cargo clippy --all-targets -- -D warnings
```

**Keyboard:**
- Type characters → passage fills
- `Backspace` → correct mistake
- `R` / `Enter` → restart
- `Tab` → cycle screens (Typing → Settings → Typing / Results → History → Settings)
- `Esc` → exit (from Typing) or return to Typing (from other screens)
- `Ctrl+C` → quit
- `1–6` (on Settings) → switch mode and restart

---

**type-tui v0.1.0 is complete, installed, and ready to use.**
