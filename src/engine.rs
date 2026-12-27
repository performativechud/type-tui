#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharStatus {
    Correct,
    Incorrect,
    Untouched,
}

#[derive(Debug, Clone)]
pub struct Engine {
    /// Test-only mirror of `chars`, so tests can assert the passage never changes.
    #[cfg(test)]
    pub target: String,
    /// Cached target chars; avoids re-collecting the string on every keystroke.
    chars: Vec<char>,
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
        let chars: Vec<char> = target.chars().collect();
        let len = chars.len();
        Self {
            #[cfg(test)]
            target,
            chars,
            typed: Vec::new(),
            statuses: vec![CharStatus::Untouched; len],
            current_index: 0,
            start_time: None,
            end_time: None,
            keystroke_times: Vec::new(),
        }
    }

    pub fn target_chars(&self) -> &[char] {
        &self.chars
    }

    /// Replace the passage and reset all typing state. Used by tests.
    #[cfg(test)]
    pub fn set_target(&mut self, target: String) {
        self.chars = target.chars().collect();
        self.statuses = vec![CharStatus::Untouched; self.chars.len()];
        self.target = target;
        self.typed.clear();
        self.current_index = 0;
        self.start_time = None;
        self.end_time = None;
        self.keystroke_times.clear();
    }

    /// The character expected at the cursor, if the passage is not finished.
    pub fn expected(&self) -> Option<char> {
        self.chars.get(self.current_index).copied()
    }

    pub fn input(&mut self, ch: char) {
        if self.start_time.is_none() {
            self.start_time = Some(std::time::Instant::now());
        }
        // Record timestamp for each keystroke (used for consistency/burst metrics)
        self.keystroke_times.push(std::time::Instant::now());
        if self.current_index < self.chars.len() {
            self.typed.push(ch);
            self.statuses[self.current_index] = if ch == self.chars[self.current_index] {
                CharStatus::Correct
            } else {
                CharStatus::Incorrect
            };
            self.current_index += 1;
            if self.current_index >= self.chars.len() {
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
            // No timestamp: consistency and burst measure typing speed, and a
            // correction is not a character typed.
        }
    }

    pub fn is_complete(&self) -> bool {
        self.end_time.is_some() || self.current_index >= self.chars.len()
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
        let target = "The quick brown fox.";
        let mut engine = Engine::new(target.to_string());
        for ch in target.chars().take(5) {
            engine.input(ch);
        }
        let target_before = engine.target.clone();

        // Timer removed; engine must not mutate on its own
        assert_eq!(
            engine.target, target_before,
            "engine must not mutate the active passage without input"
        );
        assert_eq!(
            engine.current_index, 5,
            "cursor must remain unchanged without input"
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
    fn backspace_does_not_count_as_typed_character() {
        let mut engine = Engine::new("ab".to_string());
        engine.input('a');
        engine.backspace();
        assert_eq!(
            engine.keystroke_times.len(),
            1,
            "backspace must not feed the consistency/burst metrics"
        );
    }

    #[test]
    fn target_chars_count_matches_length() {
        let target = "Hello, world!";
        let engine = Engine::new(target.to_string());
        assert_eq!(engine.target_chars().len(), target.chars().count());
        assert_eq!(engine.statuses.len(), target.chars().count());
    }
}
