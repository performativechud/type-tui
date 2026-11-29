use crate::{engine::Engine, history::HistoryEntry, timer::Timer};
use std::time::Instant;

#[derive(Clone, Debug)]
pub enum Screen {
    Typing,
    Results,
    History,
    Settings,
}

#[derive(Clone, Debug)]
pub enum Mode {
    Time(u32),
    #[allow(dead_code)]
    Words(u32),
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub mode: Mode,
}

#[derive(Debug)]
pub struct App {
    pub screen: Screen,
    pub settings: Settings,
    pub engine: Engine,
    pub timer: Timer,
    pub timer_start: Option<Instant>,
    pub last_results: Option<LastResults>,
    pub history: Vec<HistoryEntry>,
}

#[derive(Debug)]
pub struct LastResults {
    pub wpm: f64,
    pub accuracy: f64,
    #[expect(dead_code)]
    pub correct_chars: usize,
    #[expect(dead_code)]
    pub total_typed: usize,
}

impl App {
    pub fn new() -> Self {
        let mode = Mode::Time(60);
        Self {
            screen: Screen::Typing,
            settings: Settings { mode: mode.clone() },
            engine: Engine::new(crate::passages::pick_passage()),
            timer: Timer::new(mode),
            timer_start: None,
            last_results: None,
            history: Vec::new(),
        }
    }

    pub fn restart(&mut self) {
        let mode = self.settings.mode.clone();
        self.engine = Engine::new(crate::passages::pick_passage());
        self.timer = Timer::new(mode);
        self.timer_start = None;
        self.last_results = None;
    }
}
