use crate::{
    config::{Config, get_theme},
    engine::Engine,
};
use std::time::Instant;

#[derive(Clone, Debug)]
pub enum Screen {
    Typing,
    Results,
    History,
    Settings,
    Help,
}

#[derive(Clone, Debug)]
pub enum Mode {
    Time(u32),
    Words(u32),
    Zen,
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub mode: Mode,
    /// Optional path to a custom passage file. Empty = use bundled passages.
    pub custom_passage: String,
    /// Current color theme
    pub theme: crate::config::Theme,
    /// Name of the current theme (persisted to disk)
    pub theme_name: String,
    /// Passage source
    pub passage_source: crate::config::PassageSource,
    /// Character filters
    pub char_filters: crate::config::CharFilters,
    /// Punctuation mode
    pub punctuation_mode: bool,
    /// Numbers mode
    pub numbers_mode: bool,
    /// Show live stats
    pub show_live_stats: bool,
    /// Sound enabled
    pub sound: bool,
}

#[derive(Debug)]
pub struct App {
    pub screen: Screen,
    pub settings: Settings,
    pub engine: Engine,
    /// Wall-clock instant when the test started; None while idle/not-started.
    pub test_start: Option<Instant>,
    pub last_results: Option<LastResults>,
    pub history: crate::history::History,
    /// Cumulative word count across passages in word mode (for auto-advance)
    pub words_before_passage: usize,
    /// Correct chars from passages already completed in this test.
    pub correct_before_passage: usize,
    /// Flag to request test finalization (used in Zen mode)
    pub finalize_requested: bool,
    /// Session-wide keystroke totals. Backspaces do not erase past mistakes.
    pub keystrokes: usize,
    pub errors: usize,
    /// Last failure to write config or history, shown on screen.
    pub save_error: Option<String>,
}

#[derive(Debug)]
pub struct LastResults {
    pub wpm: f64,
    pub accuracy: f64,
    pub raw_wpm: f64,
    pub consistency: f64,
    pub burst_wpm: f64,
    pub correct_chars: usize,
    pub total_typed: usize,
    /// True when this run beat the previous best WPM.
    pub is_pb: bool,
}

impl App {
    pub fn new() -> Self {
        // Tests must not depend on the developer's real config file.
        let cfg = if cfg!(test) {
            Config::default()
        } else {
            Config::load()
        };
        let mode = cfg.get_mode();
        let theme_name = cfg.theme.clone();
        let theme = get_theme(&theme_name);
        let settings = Settings {
            mode,
            custom_passage: cfg.custom_passage.clone(),
            theme,
            theme_name,
            passage_source: cfg.get_passage_source().clone(),
            char_filters: cfg.get_char_filters().clone(),
            punctuation_mode: cfg.is_punctuation_mode(),
            numbers_mode: cfg.is_numbers_mode(),
            show_live_stats: cfg.show_live_stats(),
            sound: cfg.sound_enabled(),
        };
        Self {
            screen: Screen::Typing,
            engine: Engine::new(settings.fresh_passage()),
            settings,
            test_start: None,
            last_results: None,
            history: crate::history::History::default(),
            words_before_passage: 0,
            finalize_requested: false,
            keystrokes: 0,
            correct_before_passage: 0,
            errors: 0,
            save_error: None,
        }
    }

    /// Reset the whole session, including the results screen.
    pub fn restart(&mut self) {
        self.last_results = None;
        self.save_error = None;
        self.reload_passage();
    }

    /// Start a clean test with a new passage, keeping results and history.
    pub fn reload_passage(&mut self) {
        self.engine = Engine::new(self.settings.fresh_passage());
        self.test_start = None;
        self.words_before_passage = 0;
        self.finalize_requested = false;
        self.keystrokes = 0;
        self.correct_before_passage = 0;
        self.errors = 0;
    }

    /// Words finished in the current passage. A word counts when its last
    /// character is typed, not when its first one is.
    pub fn words_done(&self) -> usize {
        let spaces = self.engine.typed.iter().filter(|&&c| c == ' ').count();
        let at_word_end = self.engine.expected().is_none_or(|c| c == ' ');
        let mid_word = self.engine.typed.last().is_some_and(|&c| c != ' ');
        spaces + usize::from(at_word_end && mid_word)
    }

    /// Cycle through the built-in themes and persist the choice.
    pub fn cycle_theme(&mut self) {
        let names = crate::config::theme_names();
        let next = names
            .iter()
            .position(|n| *n == self.settings.theme_name)
            .map(|i| (i + 1) % names.len())
            .unwrap_or(0);
        self.settings.theme_name = names[next].to_string();
        self.settings.theme = crate::config::get_theme(&self.settings.theme_name);
        self.save_config();
    }

    /// Accuracy from all keystrokes in this session, not just current cursor state.
    pub fn session_accuracy(&self) -> f64 {
        crate::stats::accuracy(self.keystrokes.saturating_sub(self.errors), self.keystrokes)
    }

    /// Correct characters in the final text across every passage in the test.
    pub fn session_correct_chars(&self) -> usize {
        self.correct_before_passage
            + self
                .engine
                .statuses
                .iter()
                .filter(|&&s| s == crate::engine::CharStatus::Correct)
                .count()
    }

    /// Fold the finished passage into the session counters before replacing it.
    pub fn retire_passage(&mut self) {
        self.correct_before_passage += self
            .engine
            .statuses
            .iter()
            .filter(|&&s| s == crate::engine::CharStatus::Correct)
            .count();
    }

    /// Persist current settings to the config file on disk.
    pub fn save_config(&mut self) {
        let (mode_str, duration, word_count) = match &self.settings.mode {
            Mode::Time(d) => ("time", *d, 0),
            Mode::Words(w) => ("words", 0, *w),
            Mode::Zen => ("zen", 0, 0),
        };
        let cfg = Config {
            mode: mode_str.to_string(),
            duration,
            word_count,
            theme: self.settings.theme_name.clone(),
            passage_source: self.settings.passage_source.clone(),
            custom_passage: self.settings.custom_passage.clone(),
            char_filters: self.settings.char_filters.clone(),
            punctuation_mode: self.settings.punctuation_mode,
            numbers_mode: self.settings.numbers_mode,
            show_live_stats: self.settings.show_live_stats,
            sound: self.settings.sound,
        };
        if let Err(e) = cfg.save() {
            self.save_error = Some(format!("config not saved: {e}"));
        }
    }

    pub fn fresh_passage(
        custom_passage: &str,
        passage_source: &crate::config::PassageSource,
        char_filters: &crate::config::CharFilters,
        punctuation_mode: bool,
        numbers_mode: bool,
        word_count: u32,
    ) -> String {
        let text = match passage_source {
            crate::config::PassageSource::Bundled => {
                crate::passages::pick_passage_with_filters(char_filters)
            }
            crate::config::PassageSource::CustomFile => std::fs::read_to_string(custom_passage)
                .ok()
                .map(|t| crate::passages::apply_filters(t.trim(), char_filters))
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| crate::passages::pick_passage_with_filters(char_filters)),
            crate::config::PassageSource::RandomWords => crate::passages::generate_random_words(
                word_count as usize,
                char_filters,
                punctuation_mode,
                numbers_mode,
            ),
        };
        // A filter set can strip every character; an empty target would leave
        // the typing screen unable to start. Fall back to unfiltered bundled text.
        if text.trim().is_empty() {
            return crate::passages::pick_passage_with_filters(
                &crate::config::CharFilters::default(),
            );
        }
        text
    }
}

impl Settings {
    /// Build a fresh passage from the current settings.
    pub fn fresh_passage(&self) -> String {
        App::fresh_passage(
            &self.custom_passage,
            &self.passage_source,
            &self.char_filters,
            self.punctuation_mode,
            self.numbers_mode,
            match &self.mode {
                Mode::Words(w) => *w,
                _ => 50,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_new_engine_has_valid_target() {
        let app = App::new();
        assert!(!app.engine.target.is_empty());
        assert_eq!(app.engine.statuses.len(), app.engine.target_chars().len());
    }

    #[test]
    fn app_typing_does_not_change_passage() {
        let mut app = App::new();
        let target = app.engine.target.clone();
        // Type 5 chars
        for ch in target.chars().take(5) {
            app.engine.input(ch);
        }
        assert_eq!(
            app.engine.target, target,
            "passage must not change while typing"
        );
        assert_eq!(app.engine.current_index, 5);
    }

    #[test]
    fn app_backspace_does_not_change_passage() {
        let mut app = App::new();
        let target = app.engine.target.clone();
        for ch in target.chars().take(5) {
            app.engine.input(ch);
        }
        app.engine.backspace();
        app.engine.backspace();
        assert_eq!(
            app.engine.target, target,
            "passage must not change on backspace"
        );
        assert_eq!(app.engine.current_index, 3);
    }

    #[test]
    fn words_done_counts_only_finished_words() {
        let mut app = App::new();
        app.engine.set_target("aa bb cc".to_string());
        for ch in "aa b".chars() {
            app.engine.input(ch);
        }
        assert_eq!(app.words_done(), 1, "a partial word must not count");
        app.engine.input('b');
        assert_eq!(
            app.words_done(),
            2,
            "word counts once its last char is typed"
        );
        app.engine.input(' ');
        assert_eq!(
            app.words_done(),
            2,
            "typing the space must not double count"
        );
    }

    #[test]
    fn fresh_passage_is_never_empty() {
        let text = App::fresh_passage(
            "",
            &crate::config::PassageSource::RandomWords,
            &crate::config::CharFilters::default(),
            false,
            false,
            0,
        );
        assert!(!text.trim().is_empty());
    }

    #[test]
    fn app_restart_resets_engine_state() {
        let mut app = App::new();
        let _ = app.engine.target.clone();
        // Type a few chars to build engine state
        for ch in app
            .engine
            .target_chars()
            .iter()
            .take(5)
            .copied()
            .collect::<Vec<_>>()
        {
            app.engine.input(ch);
        }
        assert_eq!(app.engine.current_index, 5);
        assert_eq!(app.engine.typed.len(), 5);

        app.restart();

        // After restart, engine must be in a clean state
        assert_eq!(app.engine.current_index, 0, "cursor must reset to 0");
        assert!(app.engine.typed.is_empty(), "typed must be cleared");
        assert!(app.engine.end_time.is_none(), "end_time must be cleared");
        assert!(app.test_start.is_none(), "test_start must be cleared");
        assert!(app.last_results.is_none(), "last_results must be cleared");
        // Target is still a valid passage
        assert!(!app.engine.target.is_empty());
        assert_eq!(app.engine.statuses.len(), app.engine.target_chars().len());
    }

    #[test]
    fn app_restart_preserves_mode() {
        use crate::app::Mode;
        let mut app = App::new();
        app.settings.mode = Mode::Words(25);
        app.restart();
        assert!(matches!(app.settings.mode, Mode::Words(25)));
    }

    #[test]
    fn retire_passage_keeps_correct_chars_for_next_passage() {
        let mut app = App::new();
        app.engine.set_target("abcd".to_string());
        app.engine.input('a');
        app.engine.input('b');
        app.retire_passage();
        assert_eq!(app.correct_before_passage, 2);
        app.engine.set_target("xy".to_string());
        assert_eq!(app.session_correct_chars(), 2);
        app.engine.input('x');
        assert_eq!(app.session_correct_chars(), 3);
    }

    #[test]
    fn session_accuracy_counts_backspaced_mistakes() {
        let mut app = App::new();
        app.keystrokes = 4;
        app.errors = 1;
        assert!((app.session_accuracy() - 75.0).abs() < f64::EPSILON);
    }

    #[test]
    fn app_timer_tick_does_not_replace_passage() {
        let mut app = App::new();
        let target = app.engine.target.clone();
        for ch in target.chars().take(3) {
            app.engine.input(ch);
        }
        // Timer is removed; test verifies passage stability across frames.
        assert_eq!(
            app.engine.target, target,
            "passage must not change during simulated frame"
        );
        assert_eq!(app.engine.current_index, 3, "cursor must be preserved");
    }
}
