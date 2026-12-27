mod app;
mod config;
mod engine;
mod history;
mod input;
mod passages;
mod render;
mod stats;

use std::io;
use std::io::Write as _;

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
        stdout.flush().ok();
        terminal::disable_raw_mode().ok();
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        self.restore();
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse CLI args before entering the TUI. -h/-V print and exit.
    let cli = Cli::parse();

    let mut app = app::App::new();

    // Apply CLI overrides before touching the terminal so errors stay readable.
    if let Err(msg) = apply_cli_overrides(&mut app, &cli) {
        eprintln!("type-tui: {msg}");
        eprintln!("Run 'type-tui --help' for usage.");
        std::process::exit(2);
    }

    let data_dir = dirs::data_dir()
        .map(|d| d.join("type-tui"))
        .unwrap_or_else(|| std::path::PathBuf::from(".").join("type-tui"));
    match history::History::load(&data_dir) {
        Ok(h) => app.history = h,
        Err(e) => app.save_error = Some(e),
    }
    let _ = std::fs::create_dir_all(&data_dir);

    let mut guard = TerminalGuard::new();
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    'outer: loop {
        tick(&mut app, &data_dir);

        terminal.draw(|f| render::draw_screen(f, &app))?;

        // Full frame rate only while the clock is running; idle screens stay cheap.
        let active = matches!(app.screen, app::Screen::Typing) && app.test_start.is_some();
        let timeout = if active { 30 } else { 250 };
        if event::poll(std::time::Duration::from_millis(timeout))? {
            // Resize/focus/paste events only need a redraw, which happens next loop.
            if let event::Event::Key(key) = event::read()? {
                match input::handle_key(key, &mut app) {
                    input::Action::Quit => break 'outer,
                    input::Action::Restart => app.restart(),
                    _ => {}
                }
            }
        }
    }

    guard.restore();
    Ok(())
}

/// One frame of test state: start the clock, advance passages, finish the test.
fn tick(app: &mut app::App, data_dir: &std::path::Path) {
    if !matches!(app.screen, app::Screen::Typing) {
        return;
    }
    // Zen mode ends only on request (Enter), which input.rs only allows after typing.
    if app.finalize_requested {
        finalize_test(app, data_dir);
        return;
    }
    let Some(start) = app.test_start else {
        // First keystroke starts the wall-clock timer.
        if !app.engine.typed.is_empty() {
            app.test_start = Some(std::time::Instant::now());
        }
        return;
    };
    let elapsed = start.elapsed().as_secs_f64();
    match &app.settings.mode {
        app::Mode::Time(secs) => {
            if elapsed >= *secs as f64 {
                finalize_test(app, data_dir);
            } else if app.engine.is_complete() {
                // Passage finished early — load the next one, keep the clock running.
                app.retire_passage();
                app.engine = crate::engine::Engine::new(app.settings.fresh_passage());
            }
        }
        app::Mode::Words(target) => {
            let total_words = app.words_before_passage + app.words_done();
            if total_words >= *target as usize {
                finalize_test(app, data_dir);
            } else if app.engine.is_complete() {
                // Passage finished early — load the next one, keep counting.
                app.words_before_passage += app.words_done();
                app.retire_passage();
                app.engine = crate::engine::Engine::new(app.settings.fresh_passage());
            }
        }
        app::Mode::Zen => {
            if app.engine.is_complete() {
                // Passage finished — load the next one, keep the clock running.
                app.retire_passage();
                app.engine = crate::engine::Engine::new(app.settings.fresh_passage());
            }
        }
    }
}

fn finalize_test(app: &mut app::App, data_dir: &std::path::Path) {
    let correct = app.session_correct_chars();
    let total = app.keystrokes;
    let elapsed = app
        .test_start
        .map(|s| s.elapsed().as_secs_f64())
        .unwrap_or_else(|| app.engine.elapsed_seconds())
        .max(0.001); // avoid div-by-zero on instant completion
    let wpm = crate::stats::wpm(correct, elapsed);
    let raw_wpm = crate::stats::raw_wpm(total, elapsed);
    let consistency = crate::stats::consistency(&app.engine.keystroke_times);
    let burst_wpm = crate::stats::burst_wpm(&app.engine.keystroke_times);
    let accuracy = app.session_accuracy();
    let previous_best = app.history.best_wpm_overall().unwrap_or(0.0);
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
        is_pb: wpm > previous_best && total > 0,
    });
    use chrono::Local;
    app.history.entries.push(crate::history::HistoryEntry {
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
    if app.history.entries.len() > 100 {
        let drain_count = app.history.entries.len() - 100;
        app.history.entries.drain(0..drain_count);
    }
    if let Err(e) = app.history.save(data_dir) {
        app.save_error = Some(e);
    }
    // Clear the finished test so leaving the results screen starts a fresh one.
    app.reload_passage();
    app.screen = app::Screen::Results;
}

/// CLI argument parsing (manual, no extra deps).
///
/// Accepts both classic flags and short positional specs:
///   type-tui 30        -> time mode, 30 seconds
///   type-tui 50w       -> word mode, 50 words
///   type-tui zen       -> zen mode
///   type-tui -t30 -T nord
struct Cli {
    mode: Option<app::Mode>,
    theme: Option<String>,
    passage: Option<String>,
    help: bool,
    version: bool,
}

impl Cli {
    fn parse() -> Self {
        let cli = match Self::parse_args(std::env::args().skip(1)) {
            Ok(cli) => cli,
            Err(msg) => {
                eprintln!("type-tui: {msg}");
                eprintln!("Run 'type-tui --help' for usage.");
                std::process::exit(2);
            }
        };
        if cli.help {
            print_help();
            std::process::exit(0);
        }
        if cli.version {
            println!("type-tui {}", env!("CARGO_PKG_VERSION"));
            std::process::exit(0);
        }
        cli
    }

    fn parse_args(args: impl Iterator<Item = String>) -> Result<Self, String> {
        let args: Vec<String> = args.collect();
        let mut cli = Cli {
            mode: None,
            theme: None,
            passage: None,
            help: false,
            version: false,
        };
        let mut i = 0;
        let mut positional: Option<String> = None;
        while i < args.len() {
            let arg = args[i].as_str();
            match arg {
                "-h" | "--help" => cli.help = true,
                "-V" | "--version" => cli.version = true,
                "-z" | "--zen" => cli.mode = Some(app::Mode::Zen),
                "-t" | "--time" => {
                    let v = next_value(&args, &mut i, "--time")?;
                    cli.mode = Some(app::Mode::Time(parse_seconds(&v)?));
                }
                "-w" | "--words" => {
                    let v = next_value(&args, &mut i, "--words")?;
                    cli.mode = Some(app::Mode::Words(parse_words(&v)?));
                }
                "-T" | "--theme" => {
                    cli.theme = Some(next_value(&args, &mut i, "--theme")?);
                }
                "-p" | "--passage" => {
                    cli.passage = Some(next_value(&args, &mut i, "--passage")?);
                }
                _ if arg.starts_with("--time=") => {
                    cli.mode = Some(app::Mode::Time(parse_seconds(&arg[7..])?));
                }
                _ if arg.starts_with("--words=") => {
                    cli.mode = Some(app::Mode::Words(parse_words(&arg[8..])?));
                }
                _ if arg.starts_with("--theme=") => {
                    cli.theme = Some(arg[8..].to_string());
                }
                _ if arg.starts_with("--passage=") => {
                    cli.passage = Some(arg[10..].to_string());
                }
                // Attached short values: -t30, -w50, -Tnord, -pPATH
                _ if arg.len() > 2 && arg.starts_with("-t") && !arg.starts_with("--") => {
                    cli.mode = Some(app::Mode::Time(parse_seconds(&arg[2..])?));
                }
                _ if arg.len() > 2 && arg.starts_with("-w") && !arg.starts_with("--") => {
                    cli.mode = Some(app::Mode::Words(parse_words(&arg[2..])?));
                }
                _ if arg.len() > 2 && arg.starts_with("-T") => {
                    cli.theme = Some(arg[2..].to_string());
                }
                _ if arg.len() > 2 && arg.starts_with("-p") => {
                    cli.passage = Some(arg[2..].to_string());
                }
                _ if arg.starts_with('-') => return Err(format!("unknown option '{arg}'")),
                _ => {
                    if positional.is_some() {
                        return Err(format!("unexpected argument '{arg}'"));
                    }
                    positional = Some(arg.to_string());
                }
            }
            i += 1;
        }
        if let Some(spec) = positional {
            cli.mode = Some(parse_mode_spec(&spec)?);
        }
        if let Some(name) = &cli.theme
            && !crate::config::builtin_themes().contains_key(name)
        {
            return Err(format!(
                "unknown theme '{name}' (available: {})",
                crate::config::theme_names().join(", ")
            ));
        }
        Ok(cli)
    }
}

/// Consume the next CLI value for a flag that requires one.
fn next_value(args: &[String], i: &mut usize, flag: &str) -> Result<String, String> {
    *i += 1;
    args.get(*i)
        .cloned()
        .ok_or_else(|| format!("{flag} requires a value"))
}

fn parse_seconds(s: &str) -> Result<u32, String> {
    let n: u32 = s
        .trim_end_matches('s')
        .parse()
        .map_err(|_| format!("invalid seconds '{s}'"))?;
    Ok(n.clamp(15, 180))
}

fn parse_words(s: &str) -> Result<u32, String> {
    let n: u32 = s
        .trim_end_matches("words")
        .trim_end_matches('w')
        .parse()
        .map_err(|_| format!("invalid word count '{s}'"))?;
    Ok(n.clamp(10, 500))
}

/// `30`, `30s`, `50w`, `50words`, `zen`.
fn parse_mode_spec(spec: &str) -> Result<app::Mode, String> {
    if spec == "zen" {
        return Ok(app::Mode::Zen);
    }
    if let Some(n) = spec
        .strip_suffix('w')
        .or_else(|| spec.strip_suffix("words"))
    {
        return Ok(app::Mode::Words(parse_words(n)?));
    }
    Ok(app::Mode::Time(parse_seconds(spec)?))
}

fn print_help() {
    println!("type-tui - a fast, offline terminal typing test");
    println!();
    println!("USAGE:");
    println!("    type-tui [30|50w|zen] [OPTIONS]");
    println!();
    println!("MODES:");
    println!("    30, 30s            time mode (15-180 seconds)");
    println!("    50w                word mode (10-500 words)");
    println!("    zen                no timer; Enter finishes");
    println!();
    println!("OPTIONS:");
    println!("    -t, --time <SECS>      time mode duration");
    println!("    -w, --words <COUNT>    word mode word count");
    println!("    -z, --zen              zen mode");
    println!("    -T, --theme <NAME>     default, catppuccin, monokai, dracula, nord");
    println!("    -p, --passage <PATH>   custom passage file");
    println!("    -V, --version          print version");
    println!("    -h, --help             print help");
    println!();
    println!("EXAMPLES:");
    println!("    type-tui 60             # 60-second test");
    println!("    type-tui 25w            # 25 words");
    println!("    type-tui zen -T nord    # zen mode, nord theme");
}

fn apply_cli_overrides(app: &mut app::App, cli: &Cli) -> Result<(), String> {
    let mut reload_passage = false;

    if let Some(mode) = &cli.mode {
        app.settings.mode = mode.clone();
        reload_passage = true;
    }
    if let Some(theme) = &cli.theme {
        app.settings.theme_name = theme.clone();
        app.settings.theme = crate::config::get_theme(theme);
    }
    if let Some(path) = &cli.passage {
        if !std::path::Path::new(path).is_file() {
            return Err(format!("passage file not found: {path}"));
        }
        app.settings.custom_passage = path.clone();
        app.settings.passage_source = crate::config::PassageSource::CustomFile;
        reload_passage = true;
    }

    if reload_passage {
        app.restart();
    }
    Ok(())
}

#[cfg(test)]
mod cli_tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Cli, String> {
        Cli::parse_args(args.iter().map(|s| s.to_string()))
    }

    fn mode(args: &[&str]) -> app::Mode {
        parse(args).expect("args should parse").mode.expect("mode")
    }

    #[test]
    fn positional_seconds() {
        assert!(matches!(mode(&["30"]), app::Mode::Time(30)));
        assert!(matches!(mode(&["45s"]), app::Mode::Time(45)));
    }

    #[test]
    fn positional_words_and_zen() {
        assert!(matches!(mode(&["50w"]), app::Mode::Words(50)));
        assert!(matches!(mode(&["zen"]), app::Mode::Zen));
    }

    #[test]
    fn attached_and_long_flags() {
        assert!(matches!(mode(&["-t60"]), app::Mode::Time(60)));
        assert!(matches!(mode(&["-w25"]), app::Mode::Words(25)));
        assert!(matches!(mode(&["--time=90"]), app::Mode::Time(90)));
        assert!(matches!(mode(&["--words=100"]), app::Mode::Words(100)));
    }

    #[test]
    fn clamp_out_of_range() {
        assert!(matches!(mode(&["1"]), app::Mode::Time(15)));
        assert!(matches!(mode(&["999"]), app::Mode::Time(180)));
        assert!(matches!(mode(&["5w"]), app::Mode::Words(10)));
    }

    #[test]
    fn theme_and_passage_flags() {
        let cli = parse(&["-Tnord", "-p/custom.txt"]).expect("parse");
        assert_eq!(cli.theme.as_deref(), Some("nord"));
        assert_eq!(cli.passage.as_deref(), Some("/custom.txt"));
    }

    #[test]
    fn rejects_unknown_option_and_theme() {
        assert!(parse(&["--nope"]).is_err());
        assert!(parse(&["--theme", "solarized"]).is_err());
        assert!(parse(&["--time"]).is_err());
        assert!(parse(&["abc"]).is_err());
    }

    #[test]
    fn help_and_version_flags() {
        assert!(parse(&["-h"]).unwrap().help);
        assert!(parse(&["--version"]).unwrap().version);
    }
}

#[cfg(test)]
mod tick_tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use std::time::{Duration, Instant};

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("type-tui-tick-{name}"));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn app_in(mode: app::Mode) -> app::App {
        let mut app = app::App::new();
        app.settings.mode = mode;
        app.reload_passage();
        app
    }

    fn press(app: &mut app::App, code: KeyCode) {
        input::handle_key(KeyEvent::new(code, KeyModifiers::NONE), app);
    }

    #[test]
    fn time_limit_finalizes_once() {
        let dir = temp_dir("time");
        let mut app = app_in(app::Mode::Time(30));
        let ch = app.engine.target_chars()[0];
        app.engine.input(ch);
        app.test_start = Instant::now().checked_sub(Duration::from_secs(31));
        tick(&mut app, &dir);
        assert!(matches!(app.screen, app::Screen::Results));
        assert_eq!(app.history.entries.len(), 1);
        assert!(app.test_start.is_none());
        assert!(app.engine.typed.is_empty());

        // Leaving Results must not replay the finished test.
        app.screen = app::Screen::Typing;
        tick(&mut app, &dir);
        assert!(matches!(app.screen, app::Screen::Typing));
        assert_eq!(app.history.entries.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn word_mode_counts_completed_words_only() {
        let dir = temp_dir("words");
        let mut app = app_in(app::Mode::Words(2));
        app.engine.set_target("aa bb cc".to_string());
        app.test_start = Some(Instant::now());
        for ch in "aa b".chars() {
            app.engine.input(ch);
        }
        tick(&mut app, &dir);
        assert!(
            matches!(app.screen, app::Screen::Typing),
            "a partial word must not end the test"
        );
        for ch in "b c".chars() {
            app.engine.input(ch);
        }
        tick(&mut app, &dir);
        assert!(matches!(app.screen, app::Screen::Results));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn zen_enter_before_typing_does_not_finish() {
        let dir = temp_dir("zen-empty");
        let mut app = app_in(app::Mode::Zen);
        press(&mut app, KeyCode::Enter);
        assert!(!app.finalize_requested);
        tick(&mut app, &dir);
        assert!(matches!(app.screen, app::Screen::Typing));
        assert!(app.history.entries.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn zen_enter_after_typing_finishes() {
        let dir = temp_dir("zen-enter");
        let mut app = app_in(app::Mode::Zen);
        let ch = app.engine.target_chars()[0];
        press(&mut app, KeyCode::Char(ch));
        tick(&mut app, &dir);
        assert!(app.test_start.is_some());
        press(&mut app, KeyCode::Enter);
        assert!(app.finalize_requested);
        tick(&mut app, &dir);
        assert!(matches!(app.screen, app::Screen::Results));
        assert_eq!(app.history.entries.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
