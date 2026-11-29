mod app;
mod engine;
mod history;
mod input;
mod passages;
mod render;
mod stats;
mod timer;

use std::io;

use crossterm::{cursor, event, queue, terminal};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::sync::atomic::{AtomicBool, Ordering};

struct TerminalGuard {
    restored: AtomicBool,
}

impl TerminalGuard {
    fn new() -> Self {
        terminal::enable_raw_mode().expect("failed to enable raw mode");
        let mut stdout = io::stdout();
        queue!(stdout, terminal::EnterAlternateScreen, cursor::Hide)
            .expect("terminal setup failed");
        Self {
            restored: AtomicBool::new(false),
        }
    }

    fn restore(&mut self) {
        if self.restored.swap(true, Ordering::Relaxed) {
            return;
        }
        let mut stdout = io::stdout();
        queue!(stdout, terminal::LeaveAlternateScreen, cursor::Show,).ok();
        flush(&mut stdout).ok();
        terminal::disable_raw_mode().ok();
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        self.restore();
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut guard = TerminalGuard::new();
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    let mut app = app::App::new();
    let data_dir = std::env::var("XDG_DATA_HOME")
        .unwrap_or_else(|_| format!("{}/.local/share", std::env::var("HOME").unwrap_or_default()))
        + "/type-tui";
    app.history = history::History::load(data_dir.as_str())
        .unwrap_or_default()
        .entries;

    'outer: loop {
        let now = std::time::Instant::now();
        if let Some(ref start) = app.timer_start {
            let elapsed = now.duration_since(*start);
            // For word mode, estimate words typed as space-delimited chunks in typed buffer
            let words_typed = app
                .engine
                .typed
                .iter()
                .collect::<String>()
                .split_whitespace()
                .count();
            if app.timer.is_complete(elapsed, words_typed) {
                finalize_test(&mut app);
                app.screen = app::Screen::Results;
            }
        } else if matches!(app.screen, app::Screen::Typing) && !app.engine.typed.is_empty() {
            app.timer_start = Some(now);
            let elapsed = now.duration_since(now);
            app.timer.start(elapsed);
        }

        terminal.draw(|f| render::draw_screen(f, &app))?;

        if event::poll(std::time::Duration::from_millis(16))?
            && let event::Event::Key(key) = event::read()?
        {
            match input::handle_key(key, &mut app) {
                input::Action::Quit => break 'outer,
                input::Action::Restart => app.restart(),
                _ => {}
            }
            // If first real keypress during typing, start the timer
            if matches!(app.screen, app::Screen::Typing)
                && app.timer_start.is_none()
                && !app.engine.typed.is_empty()
            {
                app.timer_start = Some(std::time::Instant::now());
            }
        }
    }

    guard.restore();
    Ok(())
}

fn finalize_test(app: &mut app::App) {
    use crate::engine::CharStatus;
    let engine = &app.engine;
    let correct = engine
        .statuses
        .iter()
        .filter(|&&s| s == CharStatus::Correct)
        .count();
    let total = engine.typed.len();
    let elapsed = engine.elapsed_seconds();
    let wpm = crate::stats::wpm(correct, elapsed);
    let accuracy = crate::stats::accuracy(correct, total);
    let mode_str = match &app.settings.mode {
        app::Mode::Time(d) => format!("Time({d})"),
        app::Mode::Words(d) => format!("Words({d})"),
    };
    app.last_results = Some(crate::app::LastResults {
        wpm,
        accuracy,
        correct_chars: correct,
        total_typed: total,
    });
    use chrono::Local;
    app.history.push(crate::history::HistoryEntry {
        timestamp: Local::now().to_rfc3339(),
        wpm,
        accuracy,
        mode: mode_str,
        target: match &app.settings.mode {
            app::Mode::Time(d) => *d,
            app::Mode::Words(d) => *d,
        },
        correct_chars: correct,
        total_typed: total,
    });
}

fn flush(w: &mut impl io::Write) -> io::Result<()> {
    w.flush()
}
