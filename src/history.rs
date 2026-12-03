use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HistoryEntry {
    pub timestamp: String,
    pub wpm: f64,
    pub accuracy: f64,
    pub mode: String,
    pub target: u32,
    pub correct_chars: usize,
    pub total_typed: usize,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct History {
    pub entries: Vec<HistoryEntry>,
}

impl History {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let file_path = path.as_ref().join("history.json");
        if !file_path.exists() {
            return Ok(Self::default());
        }
        let content = fs::read_to_string(&file_path)
            .map_err(|e| format!("Failed to read history file: {e}"))?;
        let history: History = match serde_json::from_str(&content) {
            Ok(h) => h,
            Err(e) => {
                eprintln!(
                    "Warning: Failed to parse history file at {}: {}. Using empty history.",
                    file_path.display(),
                    e
                );
                Self::default()
            }
        };
        Ok(history)
    }

    #[allow(dead_code)]
    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<(), String> {
        let dir = path.as_ref();
        fs::create_dir_all(dir).map_err(|e| format!("Failed to create data directory: {e}"))?;
        let file_path = dir.join("history.json");
        let content = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize history: {e}"))?;
        fs::write(&file_path, content).map_err(|e| format!("Failed to write history file: {e}"))?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn add_entry(&mut self, entry: HistoryEntry) {
        self.entries.push(entry);
    }

    #[allow(dead_code)]
    pub fn highest_wpm(&self) -> f64 {
        self.entries.iter().map(|e| e.wpm).fold(0.0, f64::max)
    }

    #[allow(dead_code)]
    pub fn best_accuracy(&self) -> f64 {
        self.entries.iter().map(|e| e.accuracy).fold(0.0, f64::max)
    }

    #[allow(dead_code)]
    pub fn best_per_duration(&self) -> HashMap<u32, f64> {
        let mut map = HashMap::new();
        for entry in &self.entries {
            if entry.mode.starts_with("Time") {
                let current = map.entry(entry.target).or_insert(0.0);
                if entry.wpm > *current {
                    *current = entry.wpm;
                }
            }
        }
        map
    }

    #[allow(dead_code)]
    pub fn best_per_word(&self) -> HashMap<u32, f64> {
        let mut map = HashMap::new();
        for entry in &self.entries {
            if entry.mode.starts_with("Words") {
                let current = map.entry(entry.target).or_insert(0.0);
                if entry.wpm > *current {
                    *current = entry.wpm;
                }
            }
        }
        map
    }

    #[allow(dead_code)]
    pub fn best_wpm_overall(&self) -> Option<f64> {
        let max = self.highest_wpm();
        if max > 0.0 { Some(max) } else { None }
    }

    #[allow(dead_code)]
    pub fn best_accuracy_overall(&self) -> Option<f64> {
        let max = self.best_accuracy();
        if max > 0.0 { Some(max) } else { None }
    }

    #[allow(dead_code)]
    pub fn best_wpm_for_mode(&self, mode_filter: &str) -> Option<f64> {
        self.entries
            .iter()
            .filter(|e| e.mode == mode_filter)
            .map(|e| e.wpm)
            .fold(None, |acc, val| match acc {
                None => Some(val),
                Some(prev) => Some(f64::max(prev, val)),
            })
    }

    #[allow(dead_code)]
    pub fn sorted_newest_first(&self) -> Vec<&HistoryEntry> {
        let mut indexed: Vec<_> = self.entries.iter().enumerate().collect();
        indexed.sort_by_key(|a| std::cmp::Reverse(a.0));
        indexed.iter().map(|(_, e)| *e).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::PathBuf;

    fn temp_dir(name: &str) -> PathBuf {
        let p = PathBuf::from(format!("/tmp/type-tui-test-{name}"));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).expect("create temp dir");
        p
    }

    #[test]
    fn load_missing_file_returns_empty() {
        let dir = temp_dir("missing");
        let h = History::load(&dir).expect("load should succeed");
        assert!(h.entries.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_corrupt_file_returns_empty() {
        let dir = temp_dir("corrupt");
        let file = dir.join("history.json");
        fs::File::create(&file)
            .expect("create file")
            .write_all(b"not valid json{{{")
            .expect("write bytes");
        let h = History::load(&dir).expect("corrupt file should yield empty struct without error");
        assert!(h.entries.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_and_save_roundtrip() {
        let dir = temp_dir("roundtrip");
        let entry = HistoryEntry {
            timestamp: "2024-01-01T00:00:00".to_string(),
            wpm: 42.0,
            accuracy: 95.0,
            mode: "Time(60)".to_string(),
            target: 60,
            correct_chars: 210,
            total_typed: 220,
        };
        let h = History {
            entries: vec![entry.clone()],
        };
        h.save(&dir).expect("save");
        let loaded = History::load(&dir).expect("load");
        assert_eq!(loaded.entries.len(), 1);
        assert_eq!(loaded.entries[0], entry);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn best_wpm_filters_correctly() {
        let dir = temp_dir("best-wpm");
        let entry1 = HistoryEntry {
            timestamp: "2024-01-01".into(),
            wpm: 50.0,
            accuracy: 90.0,
            mode: "Time(60)".into(),
            target: 60,
            correct_chars: 0,
            total_typed: 0,
        };
        let entry2 = HistoryEntry {
            timestamp: "2024-01-02".into(),
            wpm: 75.0,
            accuracy: 88.0,
            mode: "Time(30)".into(),
            target: 30,
            correct_chars: 0,
            total_typed: 0,
        };
        let h = History {
            entries: vec![entry1, entry2],
        };
        h.save(&dir).expect("save");
        let loaded = History::load(&dir).expect("load");
        assert!((loaded.best_wpm_for_mode("Time(60)").unwrap() - 50.0).abs() < f64::EPSILON);
        assert!((loaded.best_wpm_for_mode("Time(30)").unwrap() - 75.0).abs() < f64::EPSILON);
        assert!(loaded.best_wpm_for_mode("Time(15)").is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
