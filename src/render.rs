//! Rendering layer for type-tui.
//! Uses ratatui to draw the typing passage, live stats, results, history, and settings screens.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::app::{App, Mode, Screen};
use crate::config::Theme;

/// Maximum column width for the paragraph text block.
/// Leaves generous margins on either side of the centered text.
const MAX_P_WIDTH: u16 = 70;

/// Cursor background color - slightly lighter version of accent for visibility.
fn cursor_bg(theme: &Theme) -> Color {
    // Lighten the accent color slightly for the cursor background
    let r = theme.accent.r.saturating_add(20);
    let g = theme.accent.g.saturating_add(20);
    let b = theme.accent.b.saturating_add(20);
    Color::Rgb(r, g, b)
}

pub fn draw_screen(frame: &mut Frame, app: &App) {
    let theme = &app.settings.theme;
    // Single background fill — no duplication.
    let bg = Block::default().style(Style::default().bg(theme.bg.to_ratatui()));
    frame.render_widget(bg, frame.area());

    match app.screen {
        Screen::Typing => render_typing(frame, app, theme),
        Screen::Results => render_results(frame, app, theme),
        Screen::History => render_history(frame, app, theme),
        Screen::Settings => render_settings(frame, app, theme),
        Screen::Help => render_help(frame, theme),
    }
}

// ---------------------------------------------------------------------------
// Typing screen
// ---------------------------------------------------------------------------

fn render_typing(f: &mut Frame, app: &App, theme: &Theme) {
    let w = f.area();

    // ── Column layout for the passage ────────────────────────────────
    // We carve a centered block whose width never exceeds MAX_P_WIDTH.
    // Left margin grows as the terminal widens, keeping everything centred.
    let p_width = std::cmp::min(w.width.saturating_sub(4), MAX_P_WIDTH);
    let left_margin = (w.width.saturating_sub(p_width + 2)) / 2;
    let p_area = Rect::new(left_margin, 3, p_width, 8);

    // Build display lines with proper visual cursor feedback.
    let lines = build_passage_lines(app, theme);

    // Pass the wrapped text through Paragraph with explicit wrapping enabled
    // so ratatui won't produce a single overflowing line.
    let para_text = Text::from(lines.as_slice()).patch_style(
        Style::default()
            .fg(theme.text.to_ratatui())
            .bg(theme.bg.to_ratatui()),
    );

    f.render_widget(
        Paragraph::new(para_text)
            .alignment(Alignment::Left)
            .block(Block::default().borders(Borders::NONE)),
        p_area,
    );

    // ── Live WPM line beneath the passage ─────────────────────────────
    if app.settings.show_live_stats {
        let wpm_line = build_wpm_line(app);
        let wpm_area = Rect::new(left_margin, p_area.bottom().saturating_add(1), p_width, 1);
        f.render_widget(
            Paragraph::new(Line::from(vec![Span::styled(
                wpm_line,
                Style::default().fg(theme.untyped.to_ratatui()),
            )]))
            .alignment(Alignment::Left),
            wpm_area,
        );
    }

    // ── Bottom status hint ────────────────────────────────────────────
    let hint_y = if app.settings.show_live_stats {
        p_area.bottom().saturating_add(2)
    } else {
        p_area.bottom().saturating_add(1)
    };
    let hint_area = Rect::new(
        left_margin,
        w.height.saturating_sub(2).min(hint_y),
        p_width,
        1,
    );
    let hint = match &app.settings.mode {
        Mode::Time(s) => format!("Time: {}s  ·  Press Esc to quit  ·  R to restart", s),
        Mode::Words(_) => "Word mode  ·  Press Esc to quit  ·  R to restart".to_string(),
        Mode::Zen => "Zen mode  ·  Enter to finish  ·  Esc to quit  ·  R to restart".to_string(),
    };
    f.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            hint,
            Style::default().fg(Color::Rgb(60, 65, 75)),
        )]))
        .alignment(Alignment::Left),
        hint_area,
    );
}

/// Pre-wrap the active passage into per-line spans at word boundaries.
pub(crate) fn build_passage_lines(app: &App, theme: &Theme) -> Vec<Line<'static>> {
    let target = &app.engine.target;
    let chars: Vec<char> = target.chars().collect();
    let n = chars.len();
    let ci = app.engine.current_index;
    let statuses = &app.engine.statuses;

    let wrap_width: usize = std::cmp::min(MAX_P_WIDTH as usize, n.max(1));

    // Build word boundaries (char-index ranges) so we wrap at spaces.
    let mut words: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == ' ' {
            i += 1;
        } else {
            let start = i;
            while i < chars.len() && chars[i] != ' ' {
                i += 1;
            }
            words.push((start, i - start));
        }
    }

    // Group words into lines that fit within wrap_width.
    let mut lines: Vec<Line> = Vec::new();
    let mut line_start: usize = 0;
    let mut line_end: usize = 0;
    let mut in_line = false;

    for &(w_start, w_len) in &words {
        let word_end = w_start + w_len;
        if in_line && (word_end - line_start) > wrap_width {
            // Current line is full — emit it and start a new one at this word.
            let spans = build_line_spans(&chars, statuses, ci, line_start, line_end, theme);
            lines.push(Line::from(spans));
            line_start = w_start;
            line_end = word_end;
        } else {
            if !in_line {
                line_start = w_start;
                in_line = true;
            }
            line_end = word_end;
        }
    }
    if in_line {
        let spans = build_line_spans(&chars, statuses, ci, line_start, line_end, theme);
        lines.push(Line::from(spans));
    } else {
        lines.push(Line::from(vec![]));
    }

    lines
}

/// Build owned styled spans for a slice of characters [start, end).
fn build_line_spans(
    chars: &[char],
    statuses: &[crate::engine::CharStatus],
    ci: usize,
    start: usize,
    end: usize,
    theme: &Theme,
) -> Vec<Span<'static>> {
    use crate::engine::CharStatus;
    let mut spans: Vec<Span> = Vec::new();
    let cursor_bg_color = cursor_bg(theme);
    for global_idx in start..end.min(chars.len()) {
        let ch = chars[global_idx];
        let style = if global_idx < ci {
            match statuses[global_idx] {
                CharStatus::Correct => Style::default().fg(theme.text.to_ratatui()),
                CharStatus::Incorrect => Style::default().fg(theme.wrong.to_ratatui()),
                CharStatus::Untouched => Style::default().fg(theme.untyped.to_ratatui()),
            }
        } else if global_idx == ci {
            Style::default()
                .fg(theme.accent.to_ratatui())
                .bg(cursor_bg_color)
        } else {
            Style::default().fg(theme.untyped.to_ratatui())
        };
        spans.push(Span::styled(ch.to_string(), style));
    }
    spans
}

fn build_wpm_line(app: &App) -> String {
    if let Some(start) = app.test_start {
        let elapsed = start.elapsed().as_secs_f64();
        let elapsed_clamped = elapsed.max(0.1);
        let typed_str: String = app.engine.typed.iter().collect();
        let words_typed = typed_str.split_whitespace().count();
        // Monkeytype-style: (correct chars / 5) / minutes
        let corrected_chars = app
            .engine
            .statuses
            .iter()
            .filter(|&&s| s == crate::engine::CharStatus::Correct)
            .count();
        let wpm = if elapsed_clamped > 0.0 {
            (corrected_chars as f64 / 5.0) / (elapsed_clamped / 60.0)
        } else {
            0.0
        };
        let accuracy = if !app.engine.typed.is_empty() {
            let correct = corrected_chars;
            let total = app.engine.typed.len();
            (correct as f64 / total as f64) * 100.0
        } else {
            0.0
        };
        let remaining = match &app.settings.mode {
            Mode::Time(secs) => secs.saturating_sub(elapsed.ceil() as u32),
            Mode::Words(target) => {
                let rem = (*target as usize).saturating_sub(words_typed);
                rem as u32
            }
            Mode::Zen => 0, // Zen mode has no remaining count
        };
        format!(
            "WPM: {:>5.1}   Acc: {:>5.1}%   ·  {:>3}{}",
            wpm,
            accuracy,
            remaining,
            if matches!(app.settings.mode, Mode::Time(_)) {
                "s"
            } else {
                "w"
            }
        )
    } else {
        "Start typing…".to_string()
    }
}

// ---------------------------------------------------------------------------
// Results screen
// ---------------------------------------------------------------------------

fn render_results(f: &mut Frame, app: &App, theme: &Theme) {
    let w = f.area();
    if let Some(res) = &app.last_results {
        // Use accent color for the WPM number.
        let lines = vec![
            Line::from(vec![Span::styled(
                format!("\n      WPM: {:.1}\n", res.wpm),
                Style::default().fg(theme.accent.to_ratatui()),
            )]),
            Line::from(vec![Span::styled(
                format!("  Raw WPM: {:.1}\n", res.raw_wpm),
                Style::default().fg(theme.text.to_ratatui()),
            )]),
            Line::from(vec![Span::styled(
                format!("  Consistency: {:.1}%\n", res.consistency),
                Style::default().fg(theme.text.to_ratatui()),
            )]),
            Line::from(vec![Span::styled(
                format!("  Burst WPM: {:.1}\n", res.burst_wpm),
                Style::default().fg(theme.text.to_ratatui()),
            )]),
            Line::from(vec![Span::styled(
                format!("  Accuracy: {:.1}%\n", res.accuracy),
                Style::default().fg(theme.text.to_ratatui()),
            )]),
            Line::from(vec![Span::styled(
                "\n    Enter to restart  ·  Tab for history  ·  Esc to exit\n".to_string(),
                Style::default().fg(theme.untyped.to_ratatui()),
            )]),
        ];
        let para = Paragraph::new(lines).alignment(Alignment::Center);
        f.render_widget(para, w);
    } else {
        let text = "\n\n     No results yet.\n\n    Enter to restart\n".to_string();
        let para = Paragraph::new(text)
            .alignment(Alignment::Center)
            .style(Style::default().fg(theme.text.to_ratatui()));
        f.render_widget(para, w);
    }
}

// ---------------------------------------------------------------------------
// History screen
// ---------------------------------------------------------------------------

fn render_history(f: &mut Frame, app: &App, theme: &Theme) {
    let w = f.area();
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(vec![Span::styled(
        "\n  --- Personal Bests ---\n\n",
        Style::default().fg(theme.accent.to_ratatui()),
    )]));

    // Build a History struct so we can use the best_* methods.
    let hist = crate::history::History {
        entries: app.history.clone(),
    };

    if let Some(best) = hist.best_wpm_overall() {
        lines.push(Line::from(vec![Span::styled(
            format!("  Best WPM:       {:>5.1}\n", best),
            Style::default().fg(theme.text.to_ratatui()),
        )]));
    }
    if let Some(acc) = hist.best_accuracy_overall() {
        lines.push(Line::from(vec![Span::styled(
            format!("  Best Accuracy:  {:>5.1}%\n", acc),
            Style::default().fg(theme.text.to_ratatui()),
        )]));
    }

    // Per-duration / per-word-count bests
    let durations = hist.best_per_duration();
    if !durations.is_empty() {
        lines.push(Line::from(vec![Span::styled(
            "\n  By duration:\n",
            Style::default().fg(theme.accent.to_ratatui()),
        )]));
        let mut sorted: Vec<_> = durations.iter().collect();
        sorted.sort_by_key(|(k, _)| *k);
        for (dur, wpm) in sorted {
            lines.push(Line::from(vec![Span::styled(
                format!("  Time({:>3}s):    WPM {:>6.1}\n", dur, wpm),
                Style::default().fg(theme.untyped.to_ratatui()),
            )]));
        }
    }
    let words = hist.best_per_word();
    if !words.is_empty() {
        lines.push(Line::from(vec![Span::styled(
            "\n  By word count:\n",
            Style::default().fg(theme.accent.to_ratatui()),
        )]));
        let mut sorted: Vec<_> = words.iter().collect();
        sorted.sort_by_key(|(k, _)| *k);
        for (count, wpm) in sorted {
            lines.push(Line::from(vec![Span::styled(
                format!("  Words({:>3}):    WPM {:>6.1}\n", count, wpm),
                Style::default().fg(theme.untyped.to_ratatui()),
            )]));
        }
    }

    lines.push(Line::from(vec![Span::styled(
        "\n  --- Recent Tests ---\n\n",
        Style::default().fg(theme.accent.to_ratatui()),
    )]));
    if app.history.is_empty() {
        lines.push(Line::from(vec![Span::styled(
            "  No tests recorded yet.\n",
            Style::default().fg(theme.untyped.to_ratatui()),
        )]));
    } else {
        for entry in app.history.iter().rev().take(8) {
            let ts: String = entry.timestamp.chars().take(19).collect();
            lines.push(Line::from(vec![Span::styled(
                format!(
                    "  {:<20}  WPM: {:>5.1}   Acc: {:>5.1}%  {}\n",
                    ts, entry.wpm, entry.accuracy, entry.mode,
                ),
                Style::default().fg(theme.text.to_ratatui()),
            )]));
        }
    }
    lines.push(Line::from(vec![Span::styled(
        "\n  Tab to switch · Esc to return",
        Style::default().fg(theme.untyped.to_ratatui()),
    )]));

    let para = Paragraph::new(lines).alignment(Alignment::Left);
    f.render_widget(para, w);
}

// ---------------------------------------------------------------------------
// Settings screen
// ---------------------------------------------------------------------------

fn render_settings(f: &mut Frame, app: &App, theme: &Theme) {
    let w = f.area();

    let mode_str = match &app.settings.mode {
        Mode::Time(s) => format!("Time ({}s)", s),
        Mode::Words(wd) => format!("Words ({})", wd),
        Mode::Zen => "Zen (no timer)".to_string(),
    };

    let passage_source_str = match &app.settings.passage_source {
        crate::config::PassageSource::Bundled => "Bundled passages",
        crate::config::PassageSource::CustomFile => "Custom file",
        crate::config::PassageSource::RandomWords => "Random words",
    };

    let filters = &app.settings.char_filters;
    let filter_status = if filters.letters_only {
        "Letters only".to_string()
    } else {
        let mut parts = Vec::new();
        if filters.no_capitals {
            parts.push("no capitals");
        }
        if filters.no_punctuation {
            parts.push("no punctuation");
        }
        if filters.no_numbers {
            parts.push("no numbers");
        }
        if parts.is_empty() {
            "None".to_string()
        } else {
            parts.join(", ")
        }
    };

    let text = format!(
        "\
\n  --- Settings ---\n\
\n  Current mode: {}\
\n  Passage source: {}\
\n  Char filters: {}\
\n  Zen mode: {}\
\n  Punctuation mode: {}\
\n  Numbers mode: {}\
\n  Show live stats: {}\
\n  Smooth caret: {}\
\n  Sound: {}\
\n  Keyboard layout: {}\
\n\
\n  [1] 15s  ·  [2] 30s  ·  [3] 60s\
\n  [4] 25w  ·  [5] 50w  ·  [6] 100w  ·  [7] Zen\
\n  [8] Bundled  ·  [9] Custom  ·  [0] Random\
\n  [q] No caps  ·  [w] No punct  ·  [e] No nums  ·  [r] Letters only\
\n  [t] Zen  ·  [y] Punct  ·  [u] Numbers  ·  [i] Live stats\
\n  [o] Smooth  ·  [p] Sound\
\n\
\n  Tab to switch · Esc to return",
        mode_str,
        passage_source_str,
        filter_status,
        if app.settings.zen_mode { "ON" } else { "OFF" },
        if app.settings.punctuation_mode {
            "ON"
        } else {
            "OFF"
        },
        if app.settings.numbers_mode {
            "ON"
        } else {
            "OFF"
        },
        if app.settings.show_live_stats {
            "ON"
        } else {
            "OFF"
        },
        if app.settings.smooth_caret {
            "ON"
        } else {
            "OFF"
        },
        if app.settings.sound { "ON" } else { "OFF" },
        app.settings.keyboard_layout.to_uppercase(),
    );

    let para = Paragraph::new(text)
        .alignment(Alignment::Left)
        .style(Style::default().fg(theme.text.to_ratatui()));
    f.render_widget(para, w);
}

// ---------------------------------------------------------------------------
// Help screen
// ---------------------------------------------------------------------------

fn render_help(f: &mut Frame, theme: &Theme) {
    let w = f.area();
    let lines = vec![
        Line::from(vec![Span::styled(
            "\n  --- Help ---\n\n",
            Style::default().fg(theme.accent.to_ratatui()),
        )]),
        Line::from(vec![Span::styled(
            "  Key                  Action\n",
            Style::default().fg(theme.text.to_ratatui()),
        )]),
        Line::from(vec![Span::styled(
            "  ────────────────────────────────────────\n",
            Style::default().fg(theme.untyped.to_ratatui()),
        )]),
        Line::from(vec![Span::styled(
            "  A-Z a-z 0-9          Type characters\n",
            Style::default().fg(theme.text.to_ratatui()),
        )]),
        Line::from(vec![Span::styled(
            "  Backspace            Correct a mistake\n",
            Style::default().fg(theme.text.to_ratatui()),
        )]),
        Line::from(vec![Span::styled(
            "  Enter                Restart test (from Results)\n",
            Style::default().fg(theme.text.to_ratatui()),
        )]),
        Line::from(vec![Span::styled(
            "  Ctrl+R / Shift+R     Restart test (any screen)\n",
            Style::default().fg(theme.text.to_ratatui()),
        )]),
        Line::from(vec![Span::styled(
            "  Tab                  Cycle screens\n",
            Style::default().fg(theme.text.to_ratatui()),
        )]),
        Line::from(vec![Span::styled(
            "  Esc                  Exit (from Typing) / return to Typing (other screens)\n",
            Style::default().fg(theme.text.to_ratatui()),
        )]),
        Line::from(vec![Span::styled(
            "  Ctrl+C               Exit\n",
            Style::default().fg(theme.text.to_ratatui()),
        )]),
        Line::from(vec![Span::styled(
            "  F1                   Open Help\n",
            Style::default().fg(theme.text.to_ratatui()),
        )]),
        Line::from(vec![Span::styled(
            "  1 2 3                Time presets: 15s / 30s / 60s (Settings only)\n",
            Style::default().fg(theme.text.to_ratatui()),
        )]),
        Line::from(vec![Span::styled(
            "  4 5 6                Word presets: 25 / 50 / 100 (Settings only)\n",
            Style::default().fg(theme.text.to_ratatui()),
        )]),
        Line::from(vec![Span::styled(
            "\n  Press Esc to return to Typing\n",
            Style::default().fg(theme.untyped.to_ratatui()),
        )]),
    ];
    let para = Paragraph::new(lines).alignment(Alignment::Center);
    f.render_widget(para, w);
}
