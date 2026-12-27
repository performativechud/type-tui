use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::io::Write;

use crate::app::{App, Mode, Screen};

#[derive(Debug, PartialEq)]
pub enum Action {
    None,
    Quit,
    Restart,
}

pub fn handle_key(key: KeyEvent, app: &mut App) -> Action {
    let modifiers = key.modifiers;
    match key.code {
        KeyCode::Char('c') if modifiers == KeyModifiers::CONTROL => Action::Quit,
        // Ctrl+R restarts — does not conflict with typing 'r'/'R'.
        KeyCode::Char('r') if modifiers == KeyModifiers::CONTROL => Action::Restart,
        // Shift+R restarts outside the Typing screen. Inside Typing it is a
        // normal capital letter, so passages with capitals stay typeable.
        KeyCode::Char('R')
            if modifiers == KeyModifiers::SHIFT && !matches!(app.screen, Screen::Typing) =>
        {
            Action::Restart
        }
        // F1 opens Help from any screen.
        KeyCode::F(1) => {
            app.screen = Screen::Help;
            Action::None
        }
        KeyCode::Esc => handle_esc(app),
        KeyCode::Tab => handle_tab(app),
        KeyCode::Enter => handle_enter(app),
        // Number keys in Settings switch test mode.
        KeyCode::Char('1')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.mode = Mode::Time(15);
            setting_changed(app)
        }
        KeyCode::Char('2')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.mode = Mode::Time(30);
            setting_changed(app)
        }
        KeyCode::Char('3')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.mode = Mode::Time(60);
            setting_changed(app)
        }
        KeyCode::Char('4')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.mode = Mode::Words(25);
            setting_changed(app)
        }
        KeyCode::Char('5')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.mode = Mode::Words(50);
            setting_changed(app)
        }
        KeyCode::Char('6')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.mode = Mode::Words(100);
            setting_changed(app)
        }
        KeyCode::Char('7')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.mode = Mode::Zen;
            setting_changed(app)
        }
        // Passage source keys
        KeyCode::Char('8')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.passage_source = crate::config::PassageSource::Bundled;
            setting_changed(app)
        }
        KeyCode::Char('9')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            // Without a path the app would show "custom file" but load bundled text.
            if !app.settings.custom_passage.is_empty() {
                app.settings.passage_source = crate::config::PassageSource::CustomFile;
                setting_changed(app)
            } else {
                Action::None
            }
        }
        KeyCode::Char('0')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.passage_source = crate::config::PassageSource::RandomWords;
            setting_changed(app)
        }
        // Character filter keys
        KeyCode::Char('q')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.char_filters.no_capitals = !app.settings.char_filters.no_capitals;
            // If letters_only is enabled, disable it
            if app.settings.char_filters.letters_only {
                app.settings.char_filters.letters_only = false;
            }
            setting_changed(app)
        }
        KeyCode::Char('w')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.char_filters.no_punctuation = !app.settings.char_filters.no_punctuation;
            if app.settings.char_filters.letters_only {
                app.settings.char_filters.letters_only = false;
            }
            setting_changed(app)
        }
        KeyCode::Char('e')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.char_filters.no_numbers = !app.settings.char_filters.no_numbers;
            if app.settings.char_filters.letters_only {
                app.settings.char_filters.letters_only = false;
            }
            setting_changed(app)
        }
        KeyCode::Char('r')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.char_filters.letters_only = !app.settings.char_filters.letters_only;
            if app.settings.char_filters.letters_only {
                // When letters_only is enabled, disable individual filters
                app.settings.char_filters.no_capitals = false;
                app.settings.char_filters.no_punctuation = false;
                app.settings.char_filters.no_numbers = false;
            }
            setting_changed(app)
        }
        // Toggle keys
        KeyCode::Char('t')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            let is_zen = matches!(app.settings.mode, Mode::Zen);
            if is_zen {
                app.settings.mode = Mode::Time(30);
            } else {
                app.settings.mode = Mode::Zen;
            }
            setting_changed(app)
        }
        KeyCode::Char('y')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.punctuation_mode = !app.settings.punctuation_mode;
            setting_changed(app)
        }
        KeyCode::Char('u')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.numbers_mode = !app.settings.numbers_mode;
            setting_changed(app)
        }
        KeyCode::Char('i')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.show_live_stats = !app.settings.show_live_stats;
            setting_changed(app)
        }
        KeyCode::Char('p')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.settings.sound = !app.settings.sound;
            setting_changed(app)
        }
        KeyCode::Char('c')
            if modifiers == KeyModifiers::NONE && matches!(app.screen, Screen::Settings) =>
        {
            app.cycle_theme();
            Action::None
        }
        // Printable characters: accept NONE or SHIFT modifiers only.
        // This lets Shift+A produce 'A', Shift+T produce 'T', etc.
        // Ctrl/Alt combinations fall through to the catch-all and are ignored.
        KeyCode::Char(ch)
            if modifiers == KeyModifiers::NONE || modifiers == KeyModifiers::SHIFT =>
        {
            // Some terminals report Shift+r as Char('r') + SHIFT rather than
            // Char('R'). Normalize so capital letters type correctly.
            let ch = if modifiers == KeyModifiers::SHIFT && ch.is_lowercase() {
                ch.to_ascii_uppercase()
            } else {
                ch
            };
            if matches!(app.screen, Screen::Typing) {
                if !app.engine.is_complete() {
                    app.keystrokes += 1;
                    if app.engine.expected() != Some(ch) {
                        app.errors += 1;
                    }
                }
                app.engine.input(ch);
                if app.settings.sound {
                    // Terminal bell
                    print!("\x07");
                    let _ = std::io::stdout().flush();
                }
            }
            Action::None
        }
        KeyCode::Backspace => {
            if matches!(app.screen, Screen::Typing) {
                app.engine.backspace();
                if app.settings.sound {
                    // Terminal bell
                    print!("\x07");
                    let _ = std::io::stdout().flush();
                }
            }
            Action::None
        }
        _ => Action::None,
    }
}

/// Apply a settings change: restart the test and save the config.
fn setting_changed(app: &mut App) -> Action {
    app.restart();
    app.save_config();
    Action::None
}

fn handle_esc(app: &mut App) -> Action {
    match app.screen {
        Screen::Typing => Action::Quit,
        Screen::Results | Screen::History | Screen::Settings | Screen::Help => {
            app.screen = Screen::Typing;
            Action::None
        }
    }
}

fn handle_tab(app: &mut App) -> Action {
    match app.screen {
        Screen::Typing => app.screen = Screen::Settings,
        Screen::Settings => app.screen = Screen::Help,
        Screen::Help => app.screen = Screen::Typing,
        Screen::Results => app.screen = Screen::History,
        Screen::History => app.screen = Screen::Settings,
    }
    Action::None
}

fn handle_enter(app: &mut App) -> Action {
    match app.screen {
        Screen::Typing => {
            // In Zen mode, Enter finalizes the test and shows results.
            // Empty tests are ignored so an early Enter cannot end the next try.
            if matches!(app.settings.mode, Mode::Zen) && !app.engine.typed.is_empty() {
                app.finalize_requested = true;
            }
            // If the engine is complete and the user presses Enter,
            // restart immediately (e.g., after completing a word-mode target
            // before the main loop has a chance to finalize on the next frame).
            else if app.engine.is_complete() {
                app.restart();
                app.screen = Screen::Typing;
            }
        }
        Screen::Results => {
            app.restart();
            app.save_config();
            app.screen = Screen::Typing;
        }
        _ => {}
    }
    Action::None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Screen;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn key(code: KeyCode, mods: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, mods)
    }

    // 1. Typing lowercase 'r' does not restart the test.
    #[test]
    fn lowercase_r_does_not_restart() {
        let mut app = App::new();
        let passage_before = app.engine.target.clone();
        let action = handle_key(key(KeyCode::Char('r'), KeyModifiers::NONE), &mut app);
        assert_eq!(action, Action::None, "lowercase r must not trigger restart");
        assert_eq!(
            app.engine.target, passage_before,
            "passage must not change after typing 'r'"
        );
        assert_eq!(app.engine.current_index, 1, "'r' must be passed to engine");
    }

    // 2. Shift+R now triggers restart (replaces uppercase R typing).
    // This test verifies the new behavior: Shift+R = restart, not typing.
    #[test]
    fn shift_r_now_restarts() {
        let mut app = App::new();
        app.screen = Screen::Results; // Outside Typing, Shift+R restarts
        let action = handle_key(key(KeyCode::Char('R'), KeyModifiers::SHIFT), &mut app);
        assert_eq!(action, Action::Restart, "Shift+R must trigger restart");
    }

    // 3. Typing a complete sentence containing multiple 'r' characters preserves the active passage.
    #[test]
    fn sentence_with_r_chars_preserves_passage() {
        let mut app = App::new();
        let passage_before = app.engine.target.clone();
        for ch in "rare earth resources require careful extraction".chars() {
            let mods = if ch.is_uppercase() {
                KeyModifiers::SHIFT
            } else {
                KeyModifiers::NONE
            };
            handle_key(key(KeyCode::Char(ch), mods), &mut app);
        }
        assert_eq!(
            app.engine.target, passage_before,
            "passage must remain unchanged after typing a full sentence with r's"
        );
        let typed: String = app.engine.typed.iter().collect();
        assert_eq!(typed, "rare earth resources require careful extraction");
    }

    // 4. Shift+A enters uppercase A.
    #[test]
    fn shift_a_enters_uppercase_a() {
        let mut app = App::new();
        app.engine.set_target("Aa".to_string());
        handle_key(key(KeyCode::Char('A'), KeyModifiers::SHIFT), &mut app);
        assert_eq!(
            app.engine.typed,
            vec!['A'],
            "Shift+A must produce uppercase A"
        );
        assert_eq!(
            app.engine.statuses[0],
            crate::engine::CharStatus::Correct,
            "correct uppercase A must be marked correct"
        );
    }

    // 5. Shift+T enters uppercase T.
    #[test]
    fn shift_t_enters_uppercase_t() {
        let mut app = App::new();
        app.engine.set_target("The quick brown fox".to_string());
        handle_key(key(KeyCode::Char('T'), KeyModifiers::SHIFT), &mut app);
        assert_eq!(
            app.engine.typed,
            vec!['T'],
            "Shift+T must produce uppercase T"
        );
        assert_eq!(
            app.engine.statuses[0],
            crate::engine::CharStatus::Correct,
            "correct uppercase T must be marked correct"
        );
    }

    // 6. Mixed-case sentences work.
    #[test]
    fn mixed_case_sentence_works() {
        let mut app = App::new();
        let target = "The Quick Brown Fox Jumps Over The Lazy Dog".to_string();
        app.engine.set_target(target.clone());
        for ch in target.chars() {
            let mods = if ch.is_uppercase() {
                KeyModifiers::SHIFT
            } else {
                KeyModifiers::NONE
            };
            handle_key(key(KeyCode::Char(ch), mods), &mut app);
        }
        assert!(
            app.engine.is_complete(),
            "full mixed-case sentence must complete"
        );
        assert_eq!(
            app.engine.typed.len(),
            target.len(),
            "all characters must be typed"
        );
    }

    // 7. Correct capitalization is validated correctly.
    #[test]
    fn correct_capitalization_validated() {
        let mut app = App::new();
        app.engine.set_target("Hello".to_string());
        handle_key(key(KeyCode::Char('H'), KeyModifiers::SHIFT), &mut app);
        handle_key(key(KeyCode::Char('e'), KeyModifiers::NONE), &mut app);
        assert_eq!(
            app.engine.statuses[0],
            crate::engine::CharStatus::Correct,
            "'H' must match target 'H'"
        );
        assert_eq!(
            app.engine.statuses[1],
            crate::engine::CharStatus::Correct,
            "'e' must match target 'e'"
        );
    }

    // 8. Incorrect capitalization is marked incorrect.
    #[test]
    fn incorrect_capitalization_marked_wrong() {
        let mut app = App::new();
        app.engine.set_target("Hello".to_string());
        // Type lowercase 'h' where uppercase 'H' is expected.
        handle_key(key(KeyCode::Char('h'), KeyModifiers::NONE), &mut app);
        assert_eq!(
            app.engine.statuses[0],
            crate::engine::CharStatus::Incorrect,
            "lowercase 'h' where 'H' expected must be marked incorrect"
        );
    }

    // 9. Backspace works after uppercase input.
    #[test]
    fn backspace_after_uppercase_input() {
        let mut app = App::new();
        app.engine.set_target("AB".to_string());
        handle_key(key(KeyCode::Char('A'), KeyModifiers::SHIFT), &mut app);
        handle_key(key(KeyCode::Char('B'), KeyModifiers::SHIFT), &mut app);
        assert_eq!(app.engine.current_index, 2);
        handle_key(key(KeyCode::Backspace, KeyModifiers::NONE), &mut app);
        assert_eq!(
            app.engine.current_index, 1,
            "backspace must decrement cursor"
        );
        assert_eq!(
            app.engine.typed,
            vec!['A'],
            "only 'A' should remain after backspace"
        );
    }

    // 10. Restart still works through Ctrl+R outside normal typing.
    #[test]
    fn ctrl_r_triggers_restart() {
        let mut app = App::new();
        app.screen = Screen::Results;
        let action = handle_key(key(KeyCode::Char('r'), KeyModifiers::CONTROL), &mut app);
        assert_eq!(action, Action::Restart, "Ctrl+R must trigger restart");
    }

    // 10b. Restart works through Shift+R outside normal typing.
    #[test]
    fn shift_r_triggers_restart() {
        let mut app = App::new();
        app.screen = Screen::Results;
        // Crossterm reports uppercase 'R' when Shift is held.
        let action = handle_key(key(KeyCode::Char('R'), KeyModifiers::SHIFT), &mut app);
        assert_eq!(action, Action::Restart, "Shift+R must trigger restart");
    }

    // 10c. Inside Typing, Shift+R is a capital R, not a restart.
    #[test]
    fn shift_r_types_capital_in_typing() {
        let mut app = App::new();
        app.engine.set_target("R".to_string());
        let action = handle_key(key(KeyCode::Char('R'), KeyModifiers::SHIFT), &mut app);
        assert_eq!(action, Action::None);
        assert_eq!(app.engine.typed, vec!['R']);
        assert_eq!(
            app.engine.statuses[0],
            crate::engine::CharStatus::Correct,
            "capital R must match the target"
        );
    }

    // 10d. Terminals that report Shift+r as lowercase 'r' + SHIFT still type 'R'.
    #[test]
    fn shift_lowercase_r_normalizes_to_capital() {
        let mut app = App::new();
        app.engine.set_target("R".to_string());
        handle_key(key(KeyCode::Char('r'), KeyModifiers::SHIFT), &mut app);
        assert_eq!(app.engine.typed, vec!['R']);
        assert_eq!(app.engine.statuses[0], crate::engine::CharStatus::Correct);
    }

    // 11. F1 opens Help from Typing screen.
    #[test]
    fn f1_opens_help_from_typing() {
        let mut app = App::new();
        let action = handle_key(key(KeyCode::F(1), KeyModifiers::NONE), &mut app);
        assert_eq!(action, Action::None);
        assert!(
            matches!(app.screen, Screen::Help),
            "F1 must open Help from Typing"
        );
    }

    // 12. F1 opens Help from Results screen.
    #[test]
    fn f1_opens_help_from_results() {
        let mut app = App::new();
        app.screen = Screen::Results;
        let action = handle_key(key(KeyCode::F(1), KeyModifiers::NONE), &mut app);
        assert_eq!(action, Action::None);
        assert!(
            matches!(app.screen, Screen::Help),
            "F1 must open Help from Results"
        );
    }

    // 13. F1 opens Help from History screen.
    #[test]
    fn f1_opens_help_from_history() {
        let mut app = App::new();
        app.screen = Screen::History;
        let action = handle_key(key(KeyCode::F(1), KeyModifiers::NONE), &mut app);
        assert_eq!(action, Action::None);
        assert!(
            matches!(app.screen, Screen::Help),
            "F1 must open Help from History"
        );
    }

    // 14. F1 opens Help from Settings screen.
    #[test]
    fn f1_opens_help_from_settings() {
        let mut app = App::new();
        app.screen = Screen::Settings;
        let action = handle_key(key(KeyCode::F(1), KeyModifiers::NONE), &mut app);
        assert_eq!(action, Action::None);
        assert!(
            matches!(app.screen, Screen::Help),
            "F1 must open Help from Settings"
        );
    }

    // 15. Esc from Help returns to Typing.
    #[test]
    fn esc_from_help_returns_to_typing() {
        let mut app = App::new();
        app.screen = Screen::Help;
        let action = handle_key(key(KeyCode::Esc, KeyModifiers::NONE), &mut app);
        assert_eq!(action, Action::None);
        assert!(
            matches!(app.screen, Screen::Typing),
            "Esc from Help must return to Typing"
        );
    }

    // 16. Tab cycle includes Help: Typing -> Settings -> Help -> Typing
    #[test]
    fn tab_cycle_includes_help() {
        let mut app = App::new();
        assert!(matches!(app.screen, Screen::Typing));
        handle_key(key(KeyCode::Tab, KeyModifiers::NONE), &mut app);
        assert!(
            matches!(app.screen, Screen::Settings),
            "Tab from Typing -> Settings"
        );
        handle_key(key(KeyCode::Tab, KeyModifiers::NONE), &mut app);
        assert!(
            matches!(app.screen, Screen::Help),
            "Tab from Settings -> Help"
        );
        handle_key(key(KeyCode::Tab, KeyModifiers::NONE), &mut app);
        assert!(
            matches!(app.screen, Screen::Typing),
            "Tab from Help -> Typing"
        );
    }

    // 17. Tab cycle from Results -> History -> Settings -> Help -> Typing
    #[test]
    fn tab_cycle_from_results_through_help() {
        let mut app = App::new();
        app.screen = Screen::Results;
        handle_key(key(KeyCode::Tab, KeyModifiers::NONE), &mut app);
        assert!(
            matches!(app.screen, Screen::History),
            "Tab from Results -> History"
        );
        handle_key(key(KeyCode::Tab, KeyModifiers::NONE), &mut app);
        assert!(
            matches!(app.screen, Screen::Settings),
            "Tab from History -> Settings"
        );
        handle_key(key(KeyCode::Tab, KeyModifiers::NONE), &mut app);
        assert!(
            matches!(app.screen, Screen::Help),
            "Tab from Settings -> Help"
        );
        handle_key(key(KeyCode::Tab, KeyModifiers::NONE), &mut app);
        assert!(
            matches!(app.screen, Screen::Typing),
            "Tab from Help -> Typing"
        );
    }
}
