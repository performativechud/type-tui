mod app;
mod config;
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
        queue!(stdout, terminal::LeaveAlternateScreen, cursor::Show).ok();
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
    // Parse CLI args before entering TUI
    let cli = Cli::parse();

    if cli.version {
        println!("type-tui {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let mut guard = TerminalGuard::new();
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    let mut app = app::App::new();

    // Apply CLI overrides
    apply_cli_overrides(&mut app, &cli);

    let data_dir = dirs::data_dir()
        .map(|d| d.join("type-tui"))
        .unwrap_or_else(|| std::path::PathBuf::from(".").join("type-tui"));
    app.history = history::History::load(&data_dir)
        .unwrap_or_default()
        .entries;
    let _ = std::fs::create_dir_all(&data_dir);
    let custom_passage = app.settings.custom_passage.clone();
    let passage_source = app.settings.passage_source.clone();
    let char_filters = app.settings.char_filters.clone();
    let punctuation_mode = app.settings.punctuation_mode;
    let numbers_mode = app.settings.numbers_mode;
    let word_count = match &app.settings.mode {
        app::Mode::Words(w) => *w,
        _ => 50,
    };

    'outer: loop {
        // ── Timer / completion check (runs every frame, no state mutation except finalise) ──
        if matches!(app.screen, app::Screen::Typing) {
            if let Some(start) = app.test_start {
                let elapsed = start.elapsed().as_secs_f64();
                match &app.settings.mode {
                    app::Mode::Time(secs) => {
                        if elapsed >= *secs as f64 {
                            finalize_test(&mut app, &data_dir);
                            app.screen = app::Screen::Results;
                        } else if app.engine.is_complete() {
                            // Passage finished early — load the next one, keep the clock running.
                            app.engine = crate::engine::Engine::new(app::App::fresh_passage(
                                &custom_passage,
                                &passage_source,
                                &char_filters,
                                punctuation_mode,
                                numbers_mode,
                                word_count,
                            ));
                        }
                    }
                    app::Mode::Words(target) => {
                        let passage_words: usize = app
                            .engine
                            .typed
                            .iter()
                            .collect::<String>()
                            .split_whitespace()
                            .count();
                        let total_words = app.words_before_passage + passage_words;
                        if total_words >= *target as usize {
                            finalize_test(&mut app, &data_dir);
                            app.screen = app::Screen::Results;
                        } else if app.engine.is_complete() {
                            // Passage finished early — load the next one, keep counting.
                            app.words_before_passage += passage_words;
                            app.engine = crate::engine::Engine::new(app::App::fresh_passage(
                                &custom_passage,
                                &passage_source,
                                &char_filters,
                                punctuation_mode,
                                numbers_mode,
                                word_count,
                            ));
                        }
                    }
                    app::Mode::Zen => {
                        // Zen mode: no auto-completion. User manually ends with Enter.
                        if app.engine.is_complete() {
                            // Passage finished — load the next one, keep the clock running.
                            app.engine = crate::engine::Engine::new(app::App::fresh_passage(
                                &custom_passage,
                                &passage_source,
                                &char_filters,
                                punctuation_mode,
                                numbers_mode,
                                word_count,
                            ));
                        }
                        if app.finalize_requested {
                            finalize_test(&mut app, &data_dir);
                            app.screen = app::Screen::Results;
                            app.finalize_requested = false;
                        }
                    }
                }
            } else if !app.engine.typed.is_empty() {
                // First keystroke ever starts the wall-clock timer.
                app.test_start = Some(std::time::Instant::now());
            }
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
            // Re-start timer after restart if we just began typing again.
            if matches!(app.screen, app::Screen::Typing)
                && app.test_start.is_none()
                && !app.engine.typed.is_empty()
            {
                app.test_start = Some(std::time::Instant::now());
            }
        }
    }

    guard.restore();
    Ok(())
}

fn finalize_test(app: &mut app::App, data_dir: &std::path::Path) {
    use crate::engine::CharStatus;
    let engine = &app.engine;
    let correct = engine
        .statuses
        .iter()
        .filter(|&&s| s == CharStatus::Correct)
        .count();
    let total = engine.typed.len();
    let elapsed = app
        .test_start
        .map(|s| s.elapsed().as_secs_f64())
        .unwrap_or_else(|| engine.elapsed_seconds())
        .max(0.001); // avoid div-by-zero on instant completion
    let wpm = crate::stats::wpm(correct, elapsed);
    let raw_wpm = crate::stats::raw_wpm(total, elapsed);
    let consistency = crate::stats::consistency(&engine.keystroke_times);
    let burst_wpm = crate::stats::burst_wpm(&engine.keystroke_times);
    let accuracy = crate::stats::accuracy(correct, total);
    let mode_str = match &app.settings.mode {
        app::Mode::Time(d) => format!("Time({d})"),
        app::Mode::Words(d) => format!("Words({d})"),
        app::Mode::Zen => "Zen".to_string(),
    };
    app.last_results = Some(crate::app::LastResults {
        wpm,
        accuracy,
        raw_wpm,
        consistency,
        burst_wpm,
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
            app::Mode::Zen => 0,
        },
        correct_chars: correct,
        total_typed: total,
    });
    // Persist to disk so personal bests survive across launches.
    // Cap history at 100 entries to prevent unbounded growth.
    if app.history.len() > 100 {
        let drain_count = app.history.len() - 100;
        app.history.drain(0..drain_count);
    }
    let history = crate::history::History {
        entries: app.history.clone(),
    };
    let _ = history.save(data_dir);
}

fn flush(w: &mut impl io::Write) -> io::Result<()> {
    w.flush()
}

/// CLI argument parsing (manual, no extra deps).
struct Cli {
    time: Option<u32>,
    words: Option<u32>,
    zen: bool,
    theme: Option<String>,
    passage: Option<String>,
    version: bool,
}

impl Cli {
    fn parse() -> Self {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let mut cli = Cli {
            time: None,
            words: None,
            zen: false,
            theme: None,
            passage: None,
            version: false,
        };

        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "--time" | "-t" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            cli.time = Some(v);
                        }
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                "--words" | "-w" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            cli.words = Some(v);
                        }
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                "--zen" | "-z" => {
                    cli.zen = true;
                    i += 1;
                }
                "--theme" => {
                    if i + 1 < args.len() {
                        cli.theme = Some(args[i + 1].clone());
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                "--passage" | "-p" => {
                    if i + 1 < args.len() {
                        cli.passage = Some(args[i + 1].clone());
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                "--version" | "-V" => {
                    cli.version = true;
                    i += 1;
                }
                "--help" | "-h" => {
                    print_help();
                    std::process::exit(0);
                }
                _ => {
                    // Ignore unknown args
                    i += 1;
                }
            }
        }
        cli
    }
}

fn print_help() {
    println!("type-tui - A minimalist, offline-first, Rust-based terminal typing test");
    println!();
    println!("USAGE:");
    println!("    type-tui [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!("    -t, --time <SECONDS>     Time mode duration (15-180)");
    println!("    -w, --words <COUNT>      Word mode word count (10-500)");
    println!("    -z, --zen                Zen mode (no timer)");
    println!("    --theme <NAME>           Theme: default, catppuccin, monokai, dracula, nord");
    println!("    -p, --passage <PATH>     Custom passage file path");
    println!("    -V, --version            Print version");
    println!("    -h, --help               Print help");
}

fn apply_cli_overrides(app: &mut app::App, cli: &Cli) {
    // Time mode
    if let Some(secs) = cli.time {
        app.settings.mode = app::Mode::Time(secs.clamp(15, 180));
        app.settings.zen_mode = false;
    }
    // Word mode
    if let Some(count) = cli.words {
        app.settings.mode = app::Mode::Words(count.clamp(10, 500));
        app.settings.zen_mode = false;
    }
    // Zen mode (overrides time/words if set)
    if cli.zen {
        app.settings.mode = app::Mode::Zen;
        app.settings.zen_mode = true;
    }
    // Theme
    if let Some(theme) = &cli.theme
        && crate::config::builtin_themes().contains_key(theme)
    {
        app.settings.theme = crate::config::get_theme(theme);
    }
    // Custom passage file
    if let Some(path) = &cli.passage {
        app.settings.custom_passage = path.clone();
        app.settings.passage_source = crate::config::PassageSource::CustomFile;
    }

    // Recreate engine with new settings if any CLI overrides were applied
    if cli.time.is_some()
        || cli.words.is_some()
        || cli.zen
        || cli.theme.is_some()
        || cli.passage.is_some()
    {
        let custom_passage = app.settings.custom_passage.clone();
        let passage_source = app.settings.passage_source.clone();
        let char_filters = app.settings.char_filters.clone();
        let punctuation_mode = app.settings.punctuation_mode;
        let numbers_mode = app.settings.numbers_mode;
        let word_count = match &app.settings.mode {
            app::Mode::Words(w) => *w,
            _ => 50,
        };
        app.engine = app::App::new().engine; // This would lose the passage...
        // Actually rebuild properly:
        app.engine = crate::engine::Engine::new(app::App::fresh_passage(
            &custom_passage,
            &passage_source,
            &char_filters,
            punctuation_mode,
            numbers_mode,
            word_count,
        ));
        app.timer = crate::timer::Timer::new(app.settings.mode.clone());
        app.test_start = None;
        app.last_results = None;
        app.words_before_passage = 0;
        app.finalize_requested = false;
    }
}
