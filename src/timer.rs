use std::time::Duration;

use crate::app::Mode;

#[derive(Debug, Clone)]
pub struct Timer {
    pub mode: Mode,
    started_at: Option<Duration>,
}

impl Timer {
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            started_at: None,
        }
    }

    /// Starts the timer if not already running. Accepts a wall timestamp
    /// instead of calling `Instant::now()` so tests can inject fake time.
    #[allow(dead_code)]
    pub fn start(&mut self, now: Duration) {
        if self.started_at.is_none() {
            self.started_at = Some(now);
        }
    }

    /// Remaining time in seconds for time-mode timers, or `None` if complete/word mode.
    #[allow(dead_code)]
    pub fn remaining(&self, now: Duration) -> Option<f64> {
        let start = self.started_at?;
        match &self.mode {
            Mode::Time(seconds) => {
                let elapsed = (now - start).as_secs_f64();
                let remaining = (*seconds as f64) - elapsed;
                if remaining > 0.0 {
                    Some(remaining)
                } else {
                    Some(0.0)
                }
            }
            Mode::Words(_) | Mode::Zen => None,
        }
    }

    /// Whether the test is complete given the number of words typed so far.
    #[allow(dead_code)]
    pub fn is_complete(&self, now: Duration, words_typed: usize) -> bool {
        let start = match self.started_at {
            Some(s) => s,
            None => return false,
        };
        let elapsed = (now - start).as_secs_f64();
        match &self.mode {
            Mode::Time(seconds) => elapsed >= *seconds as f64,
            Mode::Words(target) => words_typed >= *target as usize,
            Mode::Zen => false, // Zen mode never auto-completes
        }
    }

    #[allow(dead_code)]
    pub fn reset(&mut self) {
        self.started_at = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_timer_completes() {
        let mut t = Timer::new(Mode::Time(5));
        assert!(!t.is_complete(Duration::ZERO, 0));
        t.start(Duration::ZERO);
        assert!(!t.is_complete(Duration::from_secs(4), 0));
        assert!(t.is_complete(Duration::from_secs(5), 0));
        assert!(t.is_complete(Duration::from_secs(10), 0));
    }

    #[test]
    fn word_timer_completes() {
        let mut t = Timer::new(Mode::Words(10));
        t.start(Duration::ZERO);
        assert!(!t.is_complete(Duration::ZERO, 5));
        assert!(t.is_complete(Duration::ZERO, 10));
        assert!(t.is_complete(Duration::ZERO, 15));
    }

    #[test]
    fn remaining_time_decreases() {
        let mut t = Timer::new(Mode::Time(60));
        t.start(Duration::ZERO);
        assert!((t.remaining(Duration::from_secs(30)).unwrap() - 30.0).abs() < f64::EPSILON);
        assert!((t.remaining(Duration::from_secs(55)).unwrap() - 5.0).abs() < f64::EPSILON);
        assert!((t.remaining(Duration::from_secs(65)).unwrap() - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn word_mode_no_remaining() {
        let t = Timer::new(Mode::Words(25));
        assert!(t.remaining(Duration::ZERO).is_none());
    }

    #[test]
    fn not_started_returns_false() {
        let t = Timer::new(Mode::Time(30));
        assert!(!t.is_complete(Duration::from_secs(100), 0));
    }

    #[test]
    fn reset_clears_state() {
        let mut t = Timer::new(Mode::Time(10));
        t.start(Duration::ZERO);
        t.reset();
        assert!(t.remaining(Duration::from_secs(5)).is_none());
        assert!(!t.is_complete(Duration::from_secs(5), 0));
    }
}
