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
        }
    }

    pub fn target_chars(&self) -> Vec<char> {
        self.target.chars().collect()
    }

    pub fn input(&mut self, ch: char) {
        if self.start_time.is_none() {
            self.start_time = Some(std::time::Instant::now());
        }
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
        }
    }

    pub fn is_complete(&self) -> bool {
        self.end_time.is_some() || self.current_index >= self.target_chars().len()
    }

    pub fn elapsed_seconds(&self) -> f64 {
        let start = match self.start_time {
            Some(t) => t,
            None => std::time::Instant::now(),
        };
        let end = self.end_time.unwrap_or_else(std::time::Instant::now);
        end.duration_since(start).as_secs_f64()
    }
}
