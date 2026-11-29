use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

use crate::app::{App, Mode, Screen};

pub enum Action {
    None,
    Quit,
    Restart,
}

#[derive(Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum InputResult {
    Key(char),
    Backspace,
    SwitchMode,
    Restart,
    Exit,
    None,
}

#[allow(dead_code)]
pub fn handle_event(event: Event) -> Option<InputResult> {
    if let Event::Key(key) = event {
        let modifiers = key.modifiers;
        match key.code {
            KeyCode::Char('c') if modifiers == KeyModifiers::CONTROL => Some(InputResult::Exit),
            KeyCode::Esc => Some(InputResult::Exit),
            KeyCode::Tab => Some(InputResult::SwitchMode),
            KeyCode::Enter => Some(InputResult::Restart),
            KeyCode::Char('r') | KeyCode::Char('R') => Some(InputResult::Restart),
            KeyCode::Char(ch) if modifiers == KeyModifiers::NONE => Some(InputResult::Key(ch)),
            KeyCode::Backspace => Some(InputResult::Backspace),
            _ => None,
        }
    } else {
        None
    }
}

pub fn handle_key(key: KeyEvent, app: &mut App) -> Action {
    let modifiers = key.modifiers;
    match key.code {
        KeyCode::Char('c') if modifiers == KeyModifiers::CONTROL => Action::Quit,
        KeyCode::Esc => handle_esc(app),
        KeyCode::Tab => handle_tab(app),
        KeyCode::Enter => handle_enter(app),
        KeyCode::Char('r') | KeyCode::Char('R') => Action::Restart,
        KeyCode::Char(ch) if modifiers == KeyModifiers::NONE => {
            if matches!(app.screen, Screen::Typing) {
                app.engine.input(ch);
            }
            Action::None
        }
        KeyCode::Backspace => {
            if matches!(app.screen, Screen::Typing) {
                app.engine.backspace();
            }
            Action::None
        }
        _ => Action::None,
    }
}

fn handle_esc(app: &mut App) -> Action {
    match app.screen {
        Screen::Typing => Action::Quit,
        Screen::Results | Screen::History | Screen::Settings => {
            app.screen = Screen::Typing;
            Action::None
        }
    }
}

fn handle_tab(app: &mut App) -> Action {
    match app.screen {
        Screen::Typing => app.screen = Screen::Settings,
        Screen::Results => app.screen = Screen::History,
        Screen::History => app.screen = Screen::Settings,
        Screen::Settings => app.screen = Screen::Typing,
    }
    Action::None
}

fn handle_enter(app: &mut App) -> Action {
    match app.screen {
        Screen::Typing if app.engine.is_complete() => {
            finalize_test(app);
            app.screen = Screen::Results;
        }
        Screen::Results => {
            app.restart();
            app.screen = Screen::Typing;
        }
        _ => {}
    }
    Action::None
}

fn finalize_test(app: &mut App) {
    let engine = &app.engine;
    let correct = engine
        .statuses
        .iter()
        .filter(|&&s| s == crate::engine::CharStatus::Correct)
        .count();
    let total = engine.typed.len();
    let elapsed = engine.elapsed_seconds();
    let wpm = crate::stats::wpm(correct, elapsed);
    let accuracy = crate::stats::accuracy(correct, total);
    let mode_str = match app.settings.mode {
        Mode::Time(d) => format!("Time({d})"),
        Mode::Words(d) => format!("Words({d})"),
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
        target: match app.settings.mode {
            Mode::Time(d) => d,
            Mode::Words(d) => d,
        },
        correct_chars: correct,
        total_typed: total,
    });
}
