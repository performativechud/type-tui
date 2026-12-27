//! Rendering layer for type-tui.
//! Uses ratatui to draw the typing passage, live stats, results, history, and settings screens.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Paragraph};

use crate::app::{App, Mode, Screen};
use crate::config::Theme;

/// Maximum column width for the passage text block.
const MAX_P_WIDTH: u16 = 76;

fn dim(theme: &Theme) -> Color {
    theme.untyped.to_ratatui()
}

/// A muted color derived from the theme, for hints and separators.
fn faint(theme: &Theme) -> Color {
    let c = &theme.untyped;
    Color::Rgb(
        c.r.saturating_sub(20),
        c.g.saturating_sub(20),
        c.b.saturating_sub(20),
    )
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

/// Center a fixed-width column inside the terminal.
fn centered(area: Rect, max_width: u16) -> Rect {
    let width = area.width.saturating_sub(4).min(max_width).max(1);
    let x = area.x + (area.width.saturating_sub(width)) / 2;
    Rect::new(x, area.y, width, area.height)
}

// ---------------------------------------------------------------------------
// Typing screen
// ---------------------------------------------------------------------------

fn render_typing(f: &mut Frame, app: &App, theme: &Theme) {
    let area = f.area();
    let col = centered(area, MAX_P_WIDTH);

    let lines = build_passage_lines(app, theme, col.width as usize);
    let passage_h = lines.len() as u16;

    // Header: mode on the left, clock/progress on the right.
    let header = Rect::new(col.x, area.y + 1, col.width, 1);
    let (left, right) = mode_header(app);
    f.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            left,
            Style::default().fg(dim(theme)),
        )]))
        .alignment(Alignment::Left),
        header,
    );
    f.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            right,
            Style::default().fg(dim(theme)),
        )]))
        .alignment(Alignment::Right),
        header,
    );

    // Vertically center the passage between header and footer.
    let reserved = 5u16;
    let top_limit = area.y.saturating_add(3);
    let bottom_limit = area
        .y
        .saturating_add(area.height)
        .saturating_sub(passage_h + reserved);
    let passage_y = ((area.y + area.height / 2).saturating_sub(passage_h / 2))
        .clamp(top_limit.min(bottom_limit), bottom_limit.max(top_limit));
    let p_area = Rect::new(col.x, passage_y, col.width, passage_h.max(1));

    let para_text = Text::from(lines.as_slice()).patch_style(
        Style::default()
            .fg(theme.text.to_ratatui())
            .bg(theme.bg.to_ratatui()),
    );
    f.render_widget(Paragraph::new(para_text), p_area);

    // Live stats, directly under the passage.
    if app.settings.show_live_stats {
        let stats_area = Rect::new(col.x, p_area.bottom().saturating_add(1), col.width, 1);
        f.render_widget(
            Paragraph::new(Line::from(build_live_spans(app, theme))).alignment(Alignment::Left),
            stats_area,
        );
    }

    // Footer hint, pinned to the bottom.
    let footer = Rect::new(col.x, area.y + area.height.saturating_sub(2), col.width, 1);
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "ctrl+r restart   ·   tab settings   ·   esc quit",
            Style::default().fg(faint(theme)),
        )))
        .alignment(Alignment::Center),
        footer,
    );
}

fn mode_header(app: &App) -> (String, String) {
    let elapsed = app
        .test_start
        .map(|s| s.elapsed().as_secs_f64())
        .unwrap_or(0.0);
    match &app.settings.mode {
        Mode::Time(secs) => {
            let left = format!("time · {}s", secs);
            let remaining = (*secs as f64 - elapsed).max(0.0).ceil() as u32;
            (left, format!("{remaining}s"))
        }
        Mode::Words(target) => {
            let done = (app.words_before_passage + app.words_done()).min(*target as usize);
            (format!("words · {target}"), format!("{done}/{target}"))
        }
        Mode::Zen => ("zen · no timer".to_string(), String::new()),
    }
}

/// Pre-wrap the active passage into per-line spans at word boundaries.
pub(crate) fn build_passage_lines(
    app: &App,
    theme: &Theme,
    wrap_width: usize,
) -> Vec<Line<'static>> {
    let chars = app.engine.target_chars();
    let ci = app.engine.current_index;
    let statuses = &app.engine.statuses;
    let wrap_width = wrap_width.max(1);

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
            // Include the trailing space so the cursor stays visible at a line break.
            let spans = build_line_spans(chars, statuses, ci, line_start, w_start, theme);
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
        let spans = build_line_spans(chars, statuses, ci, line_start, line_end, theme);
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
    for global_idx in start..end.min(chars.len()) {
        let ch = chars[global_idx];
        let style = if global_idx == ci {
            // Inverted cursor: dark glyph on the accent block, always visible.
            Style::default()
                .fg(theme.bg.to_ratatui())
                .bg(theme.accent.to_ratatui())
        } else if global_idx < ci {
            match statuses[global_idx] {
                CharStatus::Correct => Style::default().fg(theme.text.to_ratatui()),
                CharStatus::Incorrect => Style::default().fg(theme.wrong.to_ratatui()),
                CharStatus::Untouched => Style::default().fg(dim(theme)),
            }
        } else {
            Style::default().fg(dim(theme))
        };
        spans.push(Span::styled(ch.to_string(), style));
    }
    spans
}

fn build_live_spans(app: &App, theme: &Theme) -> Vec<Span<'static>> {
    let Some(start) = app.test_start else {
        return vec![Span::styled(
            "start typing",
            Style::default().fg(faint(theme)),
        )];
    };
    let elapsed = start.elapsed().as_secs_f64().max(0.1);
    let wpm = crate::stats::wpm(app.session_correct_chars(), elapsed);
    let raw = crate::stats::raw_wpm(app.keystrokes, elapsed);
    let acc = app.session_accuracy();
    vec![
        Span::styled(
            format!("{wpm:.0}"),
            Style::default()
                .fg(theme.accent.to_ratatui())
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" wpm   ", Style::default().fg(dim(theme))),
        Span::styled(
            format!("{acc:.1}%"),
            Style::default().fg(if acc >= 95.0 {
                theme.text.to_ratatui()
            } else {
                theme.wrong.to_ratatui()
            }),
        ),
        Span::styled(" acc   ", Style::default().fg(dim(theme))),
        Span::styled(format!("{raw:.0} raw"), Style::default().fg(dim(theme))),
    ]
}

// ---------------------------------------------------------------------------
// Results screen
// ---------------------------------------------------------------------------

fn render_results(f: &mut Frame, app: &App, theme: &Theme) {
    let area = f.area();
    let Some(res) = &app.last_results else {
        let text = match &app.save_error {
            Some(err) => format!("warning: {err}"),
            None => "no results yet — enter to start".to_string(),
        };
        let para = Paragraph::new(text)
            .alignment(Alignment::Center)
            .style(Style::default().fg(dim(theme)));
        f.render_widget(para, area);
        return;
    };

    let mut lines = vec![
        Line::from(Span::styled(
            format!("{:.0}", res.wpm),
            Style::default()
                .fg(theme.accent.to_ratatui())
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled("wpm", Style::default().fg(dim(theme)))),
        Line::from(""),
        Line::from(Span::styled(
            format!(
                "accuracy {:.1}%   raw {:.0}   consistency {:.0}%   burst {:.0}",
                res.accuracy, res.raw_wpm, res.consistency, res.burst_wpm
            ),
            Style::default().fg(theme.text.to_ratatui()),
        )),
        Line::from(Span::styled(
            format!("{} / {} chars", res.correct_chars, res.total_typed),
            Style::default().fg(dim(theme)),
        )),
    ];
    if res.is_pb {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "new personal best",
            Style::default()
                .fg(theme.accent.to_ratatui())
                .add_modifier(Modifier::BOLD),
        )));
    }
    if let Some(err) = &app.save_error {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!("warning: {err}"),
            Style::default().fg(theme.wrong.to_ratatui()),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "enter restart   ·   tab history   ·   esc exit",
        Style::default().fg(faint(theme)),
    )));

    let height = lines.len() as u16;
    let col = centered(area, MAX_P_WIDTH);
    let y = area.y + area.height.saturating_sub(height) / 2;
    let rect = Rect::new(col.x, y, col.width, height.min(area.height));
    f.render_widget(Paragraph::new(lines).alignment(Alignment::Center), rect);
}

// ---------------------------------------------------------------------------
// History screen
// ---------------------------------------------------------------------------

fn render_history(f: &mut Frame, app: &App, theme: &Theme) {
    let area = f.area();
    let mut lines: Vec<Line> = Vec::new();
    let title = Style::default()
        .fg(theme.accent.to_ratatui())
        .add_modifier(Modifier::BOLD);

    lines.push(Line::from(Span::styled("personal bests", title)));
    lines.push(Line::from(""));

    let hist = &app.history;

    if let Some(best) = hist.best_wpm_overall() {
        lines.push(Line::from(Span::styled(
            format!("{best:>6.1} wpm"),
            Style::default().fg(theme.text.to_ratatui()),
        )));
    }
    if let Some(acc) = hist.best_accuracy_overall() {
        lines.push(Line::from(Span::styled(
            format!("{acc:>6.1}% accuracy"),
            Style::default().fg(dim(theme)),
        )));
    }

    let mut per_mode: Vec<(String, f64)> = hist
        .best_per_duration()
        .into_iter()
        .map(|(d, w)| (format!("{d}s"), w))
        .chain(
            hist.best_per_word()
                .into_iter()
                .map(|(w, wpm)| (format!("{w}w"), wpm)),
        )
        .collect();
    per_mode.sort_by(|a, b| a.0.cmp(&b.0));
    if !per_mode.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            per_mode
                .iter()
                .map(|(k, v)| format!("{k} {v:.0}"))
                .collect::<Vec<_>>()
                .join("   ·   "),
            Style::default().fg(dim(theme)),
        )));
    }

    // Recent tests, newest first, with a compact WPM trend.
    lines.push(Line::from(""));
    let mut recent: Vec<&crate::history::HistoryEntry> =
        app.history.entries.iter().rev().take(8).collect();
    let sparkline = sparkline(&recent);
    let mut heading = vec![Span::styled("recent", title)];
    if !sparkline.is_empty() {
        heading.push(Span::styled("   ", Style::default()));
        heading.push(Span::styled(
            sparkline,
            Style::default().fg(theme.accent.to_ratatui()),
        ));
    }
    lines.push(Line::from(heading));
    lines.push(Line::from(""));

    if recent.is_empty() {
        lines.push(Line::from(Span::styled(
            "no tests recorded yet",
            Style::default().fg(dim(theme)),
        )));
    } else {
        recent.reverse(); // render oldest of the recent window first
        for entry in recent {
            let ts = entry
                .timestamp
                .get(..16)
                .unwrap_or(&entry.timestamp)
                .replace('T', " ");
            lines.push(Line::from(vec![
                Span::styled(format!("{ts}  "), Style::default().fg(faint(theme))),
                Span::styled(
                    format!("{:>5.1} wpm", entry.wpm),
                    Style::default().fg(theme.text.to_ratatui()),
                ),
                Span::styled(
                    format!("   {:>5.1}%", entry.accuracy),
                    Style::default().fg(dim(theme)),
                ),
                Span::styled(
                    format!("   {}", entry.mode),
                    Style::default().fg(faint(theme)),
                ),
            ]));
        }
    }

    if let Some(err) = &app.save_error {
        lines.push(Line::from(Span::styled(
            format!("warning: {err}"),
            Style::default().fg(theme.wrong.to_ratatui()),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "tab settings   ·   esc back",
        Style::default().fg(faint(theme)),
    )));

    let height = lines.len() as u16;
    let col = centered(area, MAX_P_WIDTH);
    let rect = Rect::new(
        col.x,
        area.y + 1,
        col.width,
        height.min(area.height.saturating_sub(2)),
    );
    f.render_widget(Paragraph::new(lines), rect);
}

/// Eight-level WPM sparkline, newest entries on the right.
fn sparkline(entries: &[&crate::history::HistoryEntry]) -> String {
    if entries.len() < 2 {
        return String::new();
    }
    let values: Vec<f64> = entries.iter().rev().map(|e| e.wpm).collect();
    let min = values.iter().cloned().fold(f64::MAX, f64::min);
    let max = values.iter().cloned().fold(f64::MIN, f64::max);
    let range = (max - min).max(0.001);
    let blocks = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    values
        .iter()
        .map(|v| {
            let idx = ((v - min) / range * (blocks.len() - 1) as f64).round() as usize;
            blocks[idx.min(blocks.len() - 1)]
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Settings screen
// ---------------------------------------------------------------------------

fn render_settings(f: &mut Frame, app: &App, theme: &Theme) {
    let area = f.area();
    let s = &app.settings;

    let mode = match &s.mode {
        Mode::Time(secs) => format!("time · {secs}s"),
        Mode::Words(w) => format!("words · {w}"),
        Mode::Zen => "zen · no timer".to_string(),
    };
    let source = match s.passage_source {
        crate::config::PassageSource::Bundled => "bundled passages".to_string(),
        crate::config::PassageSource::CustomFile => {
            if s.custom_passage.is_empty() {
                "custom file (no path set)".to_string()
            } else {
                format!("custom file ({})", s.custom_passage)
            }
        }
        crate::config::PassageSource::RandomWords => "random words".to_string(),
    };
    let filters = if s.char_filters.letters_only {
        "letters only".to_string()
    } else {
        let mut parts = Vec::new();
        if s.char_filters.no_capitals {
            parts.push("no caps");
        }
        if s.char_filters.no_punctuation {
            parts.push("no punct");
        }
        if s.char_filters.no_numbers {
            parts.push("no nums");
        }
        if parts.is_empty() {
            "none".to_string()
        } else {
            parts.join(", ")
        }
    };
    let on_off = |b: bool| if b { "on" } else { "off" };

    let heading = Style::default()
        .fg(theme.accent.to_ratatui())
        .add_modifier(Modifier::BOLD);
    let key = Style::default().fg(theme.text.to_ratatui());
    let value = Style::default().fg(dim(theme));
    let hint = Style::default().fg(faint(theme));

    let row = |k: &str, v: &str| {
        Line::from(vec![
            Span::styled(format!("{k:<18}"), value),
            Span::styled(v.to_string(), key),
        ])
    };

    let lines = vec![
        Line::from(Span::styled("settings", heading)),
        Line::from(""),
        row("mode", &mode),
        row("source", &source),
        row("filters", &filters),
        row("punctuation", on_off(s.punctuation_mode)),
        row("numbers", on_off(s.numbers_mode)),
        row("live stats", on_off(s.show_live_stats)),
        row("sound", on_off(s.sound)),
        row("theme", &s.theme_name),
        Line::from(""),
        Line::from(Span::styled("mode", heading)),
        Line::from(Span::styled(
            "[1] 15s   [2] 30s   [3] 60s   [4] 25w   [5] 50w   [6] 100w   [7] zen",
            key,
        )),
        Line::from(Span::styled("source", heading)),
        Line::from(Span::styled(
            "[8] bundled   [9] custom   [0] random words",
            key,
        )),
        Line::from(Span::styled("filters", heading)),
        Line::from(Span::styled(
            "[q] no caps   [w] no punct   [e] no nums   [r] letters only",
            key,
        )),
        Line::from(Span::styled("toggles", heading)),
        Line::from(Span::styled(
            "[t] zen   [y] punctuation   [u] numbers   [i] live stats   [p] sound",
            key,
        )),
        Line::from(Span::styled("[c] cycle theme", key)),
        Line::from(""),
        Line::from(Span::styled("tab help   ·   esc back", hint)),
    ];

    let height = lines.len() as u16;
    let col = centered(area, MAX_P_WIDTH);
    let rect = Rect::new(
        col.x,
        area.y + 1,
        col.width,
        height.min(area.height.saturating_sub(2)),
    );
    f.render_widget(Paragraph::new(lines), rect);
}

// ---------------------------------------------------------------------------
// Help screen
// ---------------------------------------------------------------------------

fn render_help(f: &mut Frame, theme: &Theme) {
    let area = f.area();
    let heading = Style::default()
        .fg(theme.accent.to_ratatui())
        .add_modifier(Modifier::BOLD);
    let key = Style::default().fg(theme.text.to_ratatui());
    let hint = Style::default().fg(faint(theme));

    let rows = [
        ("type", "a-z 0-9 and symbols"),
        ("backspace", "correct a mistake"),
        ("enter", "restart (results) / finish (zen)"),
        ("ctrl+r", "restart test"),
        ("tab", "cycle screens"),
        ("esc", "quit typing / back to typing"),
        ("ctrl+c", "quit"),
        ("f1", "open help"),
        ("1-7", "time / words / zen presets (settings)"),
        ("8 9 0", "passage source (settings)"),
        ("q w e r", "character filters (settings)"),
        ("c", "cycle theme (settings)"),
    ];

    let mut lines = vec![Line::from(Span::styled("keys", heading)), Line::from("")];
    for (k, v) in rows {
        lines.push(Line::from(vec![
            Span::styled(format!("{k:<12}"), key),
            Span::styled(v, hint),
        ]));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "cli:  type-tui 30    type-tui 50w    type-tui zen",
        hint,
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled("tab next   ·   esc back", hint)));

    let height = lines.len() as u16;
    let col = centered(area, MAX_P_WIDTH);
    let rect = Rect::new(
        col.x,
        area.y + 1,
        col.width,
        height.min(area.height.saturating_sub(2)),
    );
    f.render_widget(Paragraph::new(lines), rect);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::HistoryEntry;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn draw(app: &App) {
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).expect("terminal");
        terminal
            .draw(|f| draw_screen(f, app))
            .expect("render must not panic");
    }

    fn entry(wpm: f64) -> HistoryEntry {
        HistoryEntry {
            timestamp: "2026-12-19T10:11:00+00:00".into(),
            wpm,
            accuracy: 97.0,
            mode: "Time(30)".into(),
            target: 30,
            correct_chars: 150,
            total_typed: 155,
        }
    }

    #[test]
    fn every_screen_renders() {
        let mut app = App::new();
        app.history.entries = (1..=10).map(|i| entry(50.0 + i as f64)).collect();
        for screen in [
            Screen::Typing,
            Screen::Results,
            Screen::History,
            Screen::Settings,
            Screen::Help,
        ] {
            app.screen = screen;
            draw(&app);
        }
    }

    #[test]
    fn typing_renders_after_input() {
        let mut app = App::new();
        let chars: Vec<char> = app.engine.target_chars().iter().take(20).copied().collect();
        for ch in chars {
            app.engine.input(ch);
        }
        draw(&app);
    }

    #[test]
    fn history_sparkline_has_one_mark_per_entry() {
        let entries: Vec<HistoryEntry> = (1..=8).map(|i| entry(40.0 + i as f64)).collect();
        let refs: Vec<&HistoryEntry> = entries.iter().collect();
        let spark = sparkline(&refs);
        assert_eq!(spark.chars().count(), 8);
        assert!(spark.chars().all(|c| "▁▂▃▄▅▆▇█".contains(c)));
    }

    #[test]
    fn sparkline_needs_two_points() {
        let entries = [entry(50.0)];
        let refs: Vec<&HistoryEntry> = entries.iter().collect();
        assert!(sparkline(&refs).is_empty());
    }
}
