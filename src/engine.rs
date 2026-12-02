#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharStatus {
    Correct,
    Incorrect,
    Untouched,
}

#[derive(Debug, Clone)]
pub struct Engine {
    pub target: String,
    pub typed: Vec<char>,
    pub statuses: Vec<CharStatus>,
    pub current_index: usize,
    pub start_time: Option<std::time::Instant>,
    pub end_time: Option<std::time::Instant>,
    /// Timestamp for each keystroke (including backspaces), used for consistency/burst metrics.
    pub keystroke_times: Vec<std::time::Instant>,
}

impl Engine {
    pub fn new(target: String) -> Self {
        let len = target.chars().count();
        Self {
            target,
            typed: Vec::new(),
            statuses: vec![CharStatus::Untouched; len],
            current_index: 0,
            start_time: None,
            end_time: None,
            keystroke_times: Vec::new(),
        }
    }

    pub fn target_chars(&self) -> Vec<char> {
        self.target.chars().collect()
    }

    pub fn input(&mut self, ch: char) {
        if self.start_time.is_none() {
            self.start_time = Some(std::time::Instant::now());
        }
        // Record timestamp for each keystroke (used for consistency/burst metrics)
        self.keystroke_times.push(std::time::Instant::now());
        let tc = self.target_chars();
        if self.current_index < tc.len() {
            self.typed.push(ch);
            self.statuses[self.current_index] = if ch == tc[self.current_index] {
                CharStatus::Correct
            } else {
                CharStatus::Incorrect
            };
            self.current_index += 1;
            if self.current_index >= tc.len() {
                self.end_time = Some(std::time::Instant::now());
            }
        }
    }

    pub fn backspace(&mut self) {
        if self.current_index > 0 {
            self.current_index -= 1;
            self.typed.pop();
            self.statuses[self.current_index] = CharStatus::Untouched;
            self.end_time = None;
            // Record timestamp for backspace as well (it's a keystroke)
            self.keystroke_times.push(std::time::Instant::now());
        }
    }

    pub fn is_complete(&self) -> bool {
        self.end_time.is_some() || self.current_index >= self.target_chars().len()
    }

    pub fn elapsed_seconds(&self) -> f64 {
        let Some(start) = self.start_time else {
            return 0.0;
        };
        let end = self.end_time.unwrap_or_else(std::time::Instant::now);
        end.duration_since(start).as_secs_f64()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_preserves_target() {
        let target = "The quick brown fox jumps over the lazy dog.";
        let mut engine = Engine::new(target.to_string());
        for ch in target.chars().take(20) {
            engine.input(ch);
        }
        assert_eq!(
            engine.target, target,
            "target must not change during typing"
        );
    }

    #[test]
    fn backspace_preserves_target() {
        let target = "The quick brown fox jumps over the lazy dog.";
        let mut engine = Engine::new(target.to_string());
        for ch in target.chars().take(10) {
            engine.input(ch);
        }
        engine.backspace();
        engine.backspace();
        assert_eq!(
            engine.target, target,
            "target must not change after backspace"
        );
    }

    #[test]
    fn incorrect_chars_preserve_target() {
        let target = "Hello world!";
        let mut engine = Engine::new(target.to_string());
        // Type completely wrong characters
        engine.input('z');
        engine.input('z');
        engine.input('z');
        assert_eq!(
            engine.target, target,
            "target must not change on incorrect characters"
        );
    }

    #[test]
    fn current_index_advances_correctly() {
        let target = "ABCDE";
        let mut engine = Engine::new(target.to_string());
        engine.input('A');
        engine.input('B');
        engine.input('C');
        assert_eq!(engine.current_index, 3);
        engine.backspace();
        assert_eq!(
            engine.current_index, 2,
            "backspace must decrement current_index"
        );
    }

    #[test]
    fn is_complete_only_after_full_target() {
        let target = "AB";
        let mut engine = Engine::new(target.to_string());
        assert!(!engine.is_complete());
        engine.input('A');
        assert!(!engine.is_complete());
        engine.input('B');
        assert!(
            engine.is_complete(),
            "complete only after all target chars typed"
        );
    }

    #[test]
    fn timer_tick_does_not_mutate_engine() {
        use crate::app::Mode;
        use crate::timer::Timer;
        let target = "The quick brown fox.";
        let mut engine = Engine::new(target.to_string());
        for ch in target.chars().take(5) {
            engine.input(ch);
        }
        let target_before = engine.target.clone();

        // Simulate timer tick — timer.rs does NOT call pick_passage()
        let mut timer = Timer::new(Mode::Time(60));
        timer.start(std::time::Duration::from_millis(0));
        let _ = timer.remaining(std::time::Duration::from_millis(500));
        let _ = timer.is_complete(std::time::Duration::from_millis(500), 2);

        assert_eq!(
            engine.target, target_before,
            "timer tick must not mutate the active passage"
        );
        assert_eq!(
            engine.current_index, 5,
            "cursor must remain unchanged during timer tick"
        );
    }

    #[test]
    fn restart_creates_clean_engine() {
        use crate::passages::pick_passage;
        let engine = Engine::new("deterministic passage one".to_string());
        let _before = engine.target.clone();

        // Simulate what App::restart() does: create a new engine with a fresh passage
        let new_passage = pick_passage();
        let engine2 = Engine::new(new_passage.clone());

        // New engine must be in a clean state
        assert_eq!(engine2.current_index, 0, "new engine must start at index 0");
        assert!(
            engine2.typed.is_empty(),
            "new engine must have no typed chars"
        );
        assert!(
            engine2.end_time.is_none(),
            "new engine must have no end_time"
        );
        assert!(!engine2.target.is_empty(), "new engine must have a target");
        assert_eq!(
            engine2.statuses.len(),
            engine2.target_chars().len(),
            "statuses length must match target length"
        );
    }

    #[test]
    fn backspace_on_empty_engine_noop() {
        let target = "hello";
        let mut engine = Engine::new(target.to_string());
        engine.backspace();
        assert_eq!(
            engine.current_index, 0,
            "backspace on empty engine is a no-op"
        );
        assert_eq!(engine.typed.len(), 0);
    }

    #[test]
    fn input_beyond_target_is_ignored() {
        let target = "AB";
        let mut engine = Engine::new(target.to_string());
        engine.input('A');
        engine.input('B');
        engine.input('C'); // beyond target length
        assert_eq!(engine.typed.len(), 2, "input past target must not push");
        assert_eq!(engine.current_index, 2);
    }

    #[test]
    fn target_chars_count_matches_length() {
        let target = "Hello, world!";
        let engine = Engine::new(target.to_string());
        assert_eq!(engine.target_chars().len(), target.chars().count());
        assert_eq!(engine.statuses.len(), target.chars().count());
    }
}
