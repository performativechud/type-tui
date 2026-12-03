use crate::{
    config::{Config, get_theme},
    engine::Engine,
    history::HistoryEntry,
    timer::Timer,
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
    /// Passage source
    pub passage_source: crate::config::PassageSource,
    /// Character filters
    pub char_filters: crate::config::CharFilters,
    /// Zen mode
    pub zen_mode: bool,
    /// Punctuation mode
    pub punctuation_mode: bool,
    /// Numbers mode
    pub numbers_mode: bool,
    /// Show live stats
    pub show_live_stats: bool,
    /// Smooth caret
    pub smooth_caret: bool,
    /// Sound enabled
    pub sound: bool,
    /// Keyboard layout
    pub keyboard_layout: String,
}

#[derive(Debug)]
pub struct App {
    pub screen: Screen,
    pub settings: Settings,
    pub engine: Engine,
    pub timer: Timer,
    /// Wall-clock instant when the test started; None while idle/not-started.
    pub test_start: Option<Instant>,
    pub last_results: Option<LastResults>,
    pub history: Vec<HistoryEntry>,
    /// Cumulative word count across passages in word mode (for auto-advance)
    pub words_before_passage: usize,
    /// Flag to request test finalization (used in Zen mode)
    pub finalize_requested: bool,
}

#[derive(Debug)]
pub struct LastResults {
    pub wpm: f64,
    pub accuracy: f64,
    pub raw_wpm: f64,
    pub consistency: f64,
    pub burst_wpm: f64,
    #[expect(dead_code)]
    pub correct_chars: usize,
    #[expect(dead_code)]
    pub total_typed: usize,
}

impl App {
    pub fn new() -> Self {
        let cfg = Config::load();
        let mode = cfg.get_mode();
        let custom_passage = cfg.custom_passage.clone();
        let theme = get_theme(&cfg.theme);
        let passage_source = cfg.get_passage_source().clone();
        let char_filters = cfg.get_char_filters().clone();
        let zen_mode = cfg.is_zen_mode();
        let punctuation_mode = cfg.is_punctuation_mode();
        let numbers_mode = cfg.is_numbers_mode();
        let show_live_stats = cfg.show_live_stats();
        let smooth_caret = cfg.smooth_caret();
        let sound = cfg.sound_enabled();
        let keyboard_layout = cfg.keyboard_layout().to_string();
        // Clone for fresh_passage call
        let passage_source_for_passage = passage_source.clone();
        let char_filters_for_passage = char_filters.clone();
        Self {
            screen: Screen::Typing,
            settings: Settings {
                mode: mode.clone(),
                custom_passage: custom_passage.clone(),
                theme,
                passage_source,
                char_filters,
                zen_mode,
                punctuation_mode,
                numbers_mode,
                show_live_stats,
                smooth_caret,
                sound,
                keyboard_layout,
            },
            engine: Engine::new(Self::fresh_passage(
                &custom_passage,
                &passage_source_for_passage,
                &char_filters_for_passage,
                punctuation_mode,
                numbers_mode,
                cfg.word_count,
            )),
            timer: Timer::new(mode),
            test_start: None,
            last_results: None,
            history: Vec::new(),
            words_before_passage: 0,
            finalize_requested: false,
        }
    }

    pub fn restart(&mut self) {
        let mode = self.settings.mode.clone();
        let custom_passage = self.settings.custom_passage.clone();
        let theme = self.settings.theme.clone();
        let passage_source = self.settings.passage_source.clone();
        let char_filters = self.settings.char_filters.clone();
        let zen_mode = self.settings.zen_mode;
        let punctuation_mode = self.settings.punctuation_mode;
        let numbers_mode = self.settings.numbers_mode;
        let show_live_stats = self.settings.show_live_stats;
        let smooth_caret = self.settings.smooth_caret;
        let sound = self.settings.sound;
        let keyboard_layout = self.settings.keyboard_layout.clone();
        // Clone for fresh_passage call
        let passage_source_for_passage = passage_source.clone();
        let char_filters_for_passage = char_filters.clone();
        self.engine = Engine::new(Self::fresh_passage(
            &custom_passage,
            &passage_source_for_passage,
            &char_filters_for_passage,
            punctuation_mode,
            numbers_mode,
            match &mode {
                Mode::Words(w) => *w,
                _ => 50, // default word count
            },
        ));
        self.timer = Timer::new(mode);
        self.test_start = None;
        self.last_results = None;
        self.words_before_passage = 0;
        self.finalize_requested = false;
        self.settings.theme = theme;
        self.settings.passage_source = passage_source;
        self.settings.char_filters = char_filters;
        self.settings.zen_mode = zen_mode;
        self.settings.punctuation_mode = punctuation_mode;
        self.settings.numbers_mode = numbers_mode;
        self.settings.show_live_stats = show_live_stats;
        self.settings.smooth_caret = smooth_caret;
        self.settings.sound = sound;
        self.settings.keyboard_layout = keyboard_layout;
    }

    /// Persist current settings to the config file on disk.
    pub fn save_config(&self) {
        let (mode_str, duration, word_count) = match &self.settings.mode {
            Mode::Time(d) => ("time", *d, 0),
            Mode::Words(w) => ("words", 0, *w),
            Mode::Zen => ("time", 0, 0), // zen mode saves as time mode, zen_mode flag stored separately
        };
        let cfg = Config::load();
        let cfg = Config {
            mode: mode_str.to_string(),
            duration,
            word_count,
            theme: cfg.theme,
            passage_source: self.settings.passage_source.clone(),
            custom_passage: cfg.custom_passage,
            char_filters: self.settings.char_filters.clone(),
            zen_mode: self.settings.zen_mode,
            punctuation_mode: self.settings.punctuation_mode,
            numbers_mode: self.settings.numbers_mode,
            show_live_stats: self.settings.show_live_stats,
            smooth_caret: self.settings.smooth_caret,
            sound: self.settings.sound,
            keyboard_layout: self.settings.keyboard_layout.clone(),
        };
        let _ = cfg.save();
    }

    #[allow(clippy::collapsible_if)]
    pub fn fresh_passage(
        custom_passage: &str,
        passage_source: &crate::config::PassageSource,
        char_filters: &crate::config::CharFilters,
        punctuation_mode: bool,
        numbers_mode: bool,
        word_count: u32,
    ) -> String {
        match passage_source {
            crate::config::PassageSource::Bundled => {
                if !custom_passage.is_empty()
                    && let Ok(text) = std::fs::read_to_string(custom_passage)
                {
                    if let Some(first_line) = text.lines().next() {
                        let t = first_line.trim();
                        if !t.is_empty() {
                            return crate::passages::apply_filters(t, char_filters);
                        }
                    }
                }
                crate::passages::pick_passage_with_filters(char_filters)
            }
            crate::config::PassageSource::CustomFile => {
                if !custom_passage.is_empty()
                    && let Ok(text) = std::fs::read_to_string(custom_passage)
                {
                    if let Some(first_line) = text.lines().next() {
                        let t = first_line.trim();
                        if !t.is_empty() {
                            return crate::passages::apply_filters(t, char_filters);
                        }
                    }
                }
                // Fallback to bundled
                crate::passages::pick_passage_with_filters(char_filters)
            }
            crate::config::PassageSource::RandomWords => crate::passages::generate_random_words(
                word_count as usize,
                char_filters,
                punctuation_mode,
                numbers_mode,
            ),
        }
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
    fn app_restart_resets_engine_state() {
        let mut app = App::new();
        let _ = app.engine.target.clone();
        // Type a few chars to build engine state
        for ch in app.engine.target_chars().iter().take(5) {
            app.engine.input(*ch);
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
    fn app_timer_tick_does_not_replace_passage() {
        use crate::app::Mode;
        use crate::timer::Timer;
        let mut app = App::new();
        let target = app.engine.target.clone();
        for ch in target.chars().take(3) {
            app.engine.input(ch);
        }
        // Simulate timer tick (no pick_passage call)
        let mut timer = Timer::new(Mode::Time(60));
        timer.start(std::time::Duration::from_millis(0));
        let _ = timer.remaining(std::time::Duration::from_millis(1000));
        assert_eq!(
            app.engine.target, target,
            "timer tick must not replace the active passage"
        );
        assert_eq!(app.engine.current_index, 3, "cursor must be preserved");
    }
}
