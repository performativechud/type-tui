//! Configuration management for type-tui.
//! Handles loading/saving TOML config from XDG config directory.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Application configuration persisted to disk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Mode: "time" or "words"
    #[serde(default = "default_mode")]
    pub mode: String,
    /// Duration in seconds for time mode
    #[serde(default = "default_duration")]
    pub duration: u32,
    /// Word count for words mode
    #[serde(default = "default_word_count")]
    pub word_count: u32,
    /// Theme name (for future use)
    #[serde(default = "default_theme")]
    pub theme: String,
    /// Optional path to custom passage file
    #[serde(default = "default_custom_passage")]
    pub custom_passage: String,
}

fn default_mode() -> String {
    "time".to_string()
}
fn default_duration() -> u32 {
    30
}
fn default_word_count() -> u32 {
    50
}
fn default_theme() -> String {
    "default".to_string()
}
fn default_custom_passage() -> String {
    "".to_string()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: "time".to_string(),
            duration: 30,
            word_count: 50,
            theme: "default".to_string(),
            custom_passage: "".to_string(),
        }
    }
}

impl Config {
    /// Get the config file path following XDG spec.
    fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|dir| dir.join("type-tui").join("config.toml"))
    }

    /// Load config from disk, or return defaults if missing/invalid.
    pub fn load() -> Self {
        let path = match Self::config_path() {
            Some(p) => p,
            None => return Self::default(),
        };

        if !path.exists() {
            return Self::default();
        }

        let content = match fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => return Self::default(),
        };

        match toml::from_str(&content) {
            Ok(cfg) => cfg,
            Err(e) => {
                eprintln!("Warning: Failed to parse config file at {}: {}. Using defaults.", path.display(), e);
                Self::default()
            }
        }
    }

    /// Load config from a specific path, or return defaults if missing/invalid.
    #[allow(dead_code)]
    pub fn load_from(path: &Path) -> Self {
        if !path.exists() {
            return Self::default();
        }

        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => return Self::default(),
        };

        match toml::from_str(&content) {
            Ok(cfg) => cfg,
            Err(e) => {
                eprintln!("Warning: Failed to parse config file at {}: {}. Using defaults.", path.display(), e);
                Self::default()
            }
        }
    }

    /// Save config to a specific path, creating parent directories if needed.
    #[allow(dead_code)]
    pub fn save_to(&self, path: &Path) -> Result<(), std::io::Error> {
        let path = path.to_path_buf();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = toml::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(path, content)
    }

    /// Save config to the XDG config directory.
    pub fn save(&self) -> Result<(), std::io::Error> {
        let path = match Self::config_path() {
            Some(p) => p,
            None => return Ok(()), // silently succeed if no config dir
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(path, content)
    }

    /// Get the effective mode as a Mode enum.
    pub fn get_mode(&self) -> crate::app::Mode {
        match self.mode.as_str() {
            "words" => crate::app::Mode::Words(self.word_count),
            _ => crate::app::Mode::Time(self.duration),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::fs;

    static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    fn with_temp_config_dir<F>(f: F)
    where
        F: FnOnce(&std::path::Path),
    {
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let temp_dir = env::temp_dir().join(format!("type-tui-test-{}", n));
        fs::create_dir_all(&temp_dir).unwrap();
        // Override XDG_CONFIG_HOME for this test
        unsafe { env::set_var("XDG_CONFIG_HOME", &temp_dir) };
        f(&temp_dir);
        fs::remove_dir_all(&temp_dir).ok();
        unsafe { env::remove_var("XDG_CONFIG_HOME") };
    }

    #[test]
    fn default_config_has_expected_values() {
        let cfg = Config::default();
        assert_eq!(cfg.mode, "time");
        assert_eq!(cfg.duration, 30);
        assert_eq!(cfg.word_count, 50);
        assert_eq!(cfg.theme, "default");
        assert_eq!(cfg.custom_passage, "");
    }

    #[test]
    fn load_returns_default_when_no_config() {
        with_temp_config_dir(|dir| {
            let config_file = dir.join("type-tui").join("config.toml");
            let cfg = Config::load_from(&config_file);
            assert_eq!(cfg.mode, "time");
            assert_eq!(cfg.duration, 30);
        });
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn save_and_load_roundtrip() {
        with_temp_config_dir(|dir| {
            let cfg = Config {
                mode: "words".to_string(),
                duration: 45,
                word_count: 100,
                theme: "catppuccin".to_string(),
                custom_passage: "/home/user/passage.txt".to_string(),
            };

            let config_file = dir.join("type-tui").join("config.toml");
            cfg.save_to(&config_file).unwrap();

            let loaded = Config::load_from(&config_file);
            assert_eq!(loaded.mode, "words");
            assert_eq!(loaded.duration, 45);
            assert_eq!(loaded.word_count, 100);
            assert_eq!(loaded.theme, "catppuccin");
            assert_eq!(loaded.custom_passage, "/home/user/passage.txt");

            // Verify file exists at expected path
            assert!(config_file.exists());
        });
    }

    #[test]
    fn load_handles_malformed_toml_gracefully() {
        with_temp_config_dir(|dir| {
            let config_file = dir.join("type-tui").join("config.toml");
            fs::create_dir_all(config_file.parent().unwrap()).unwrap();
            fs::write(&config_file, "not valid toml [[[").unwrap();

            let cfg = Config::load_from(config_file.as_path());
            // Should fall back to defaults
            assert_eq!(cfg.mode, "time");
            assert_eq!(cfg.duration, 30);
        });
    }

    #[test]
    fn load_handles_partial_config() {
        with_temp_config_dir(|dir| {
            let config_file = dir.join("type-tui").join("config.toml");
            fs::create_dir_all(config_file.parent().unwrap()).unwrap();
            // Only specify mode, rest should be defaults
            fs::write(&config_file, "mode = \"words\"\n").unwrap();

            let cfg = Config::load_from(config_file.as_path());
            assert_eq!(cfg.mode, "words");
            assert_eq!(cfg.duration, 30); // default
            assert_eq!(cfg.word_count, 50); // default
        });
    }

    #[test]
    fn get_mode_returns_correct_enum() {
        let cfg = Config {
            mode: "time".to_string(),
            duration: 60,
            ..Default::default()
        };
        assert!(matches!(cfg.get_mode(), crate::app::Mode::Time(60)));

        let cfg = Config {
            mode: "words".to_string(),
            word_count: 25,
            ..Default::default()
        };
        assert!(matches!(cfg.get_mode(), crate::app::Mode::Words(25)));
    }
}
