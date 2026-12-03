//! Configuration management for type-tui.
//! Handles loading/saving TOML config from XDG config directory.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// A color theme for the TUI.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Theme {
    /// Background color (nearly black)
    pub bg: Color,
    /// Normal text color
    pub text: Color,
    /// Untyped characters color
    pub untyped: Color,
    /// Wrong characters color
    pub wrong: Color,
    /// Accent color (cursor, selected/focus only)
    pub accent: Color,
}

/// RGB color for serialization.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn to_ratatui(&self) -> ratatui::style::Color {
        ratatui::style::Color::Rgb(self.r, self.g, self.b)
    }
}

/// Built-in theme presets.
pub fn builtin_themes() -> std::collections::HashMap<String, Theme> {
    use std::collections::HashMap;
    let mut themes = HashMap::new();

    // Default theme (current colors)
    themes.insert(
        "default".to_string(),
        Theme {
            bg: Color::new(8, 9, 11),           // #08090B
            text: Color::new(218, 220, 224),    // #DADCE0
            untyped: Color::new(102, 107, 117), // #666B75
            wrong: Color::new(224, 82, 82),     // #E05252
            accent: Color::new(65, 105, 225),   // #4169E1 (Royal Blue)
        },
    );

    // Catppuccin Mocha
    themes.insert(
        "catppuccin".to_string(),
        Theme {
            bg: Color::new(30, 30, 46),         // #1E1E2E
            text: Color::new(205, 214, 244),    // #CDD6F4
            untyped: Color::new(108, 112, 134), // #6C7086
            wrong: Color::new(243, 139, 168),   // #F38BA8
            accent: Color::new(137, 180, 250),  // #89B4FA (Blue)
        },
    );

    // Monokai
    themes.insert(
        "monokai".to_string(),
        Theme {
            bg: Color::new(39, 40, 34),        // #272822
            text: Color::new(248, 248, 242),   // #F8F8F2
            untyped: Color::new(117, 113, 94), // #75715E
            wrong: Color::new(249, 38, 114),   // #F92672
            accent: Color::new(102, 217, 239), // #66D9EF (Cyan)
        },
    );

    // Dracula
    themes.insert(
        "dracula".to_string(),
        Theme {
            bg: Color::new(40, 42, 54),        // #282A36
            text: Color::new(248, 248, 242),   // #F8F8F2
            untyped: Color::new(98, 114, 164), // #6272A4
            wrong: Color::new(255, 85, 85),    // #FF5555
            accent: Color::new(189, 147, 249), // #BD93F9 (Purple)
        },
    );

    // Nord
    themes.insert(
        "nord".to_string(),
        Theme {
            bg: Color::new(46, 52, 64),        // #2E3440
            text: Color::new(216, 222, 233),   // #D8DEE9
            untyped: Color::new(76, 86, 106),  // #4C566A
            wrong: Color::new(191, 97, 106),   // #BF616A
            accent: Color::new(136, 192, 208), // #88C0D0 (Cyan/Blue)
        },
    );

    themes
}

/// Get a theme by name, falling back to default.
pub fn get_theme(name: &str) -> Theme {
    builtin_themes()
        .get(name)
        .cloned()
        .unwrap_or_else(|| builtin_themes()["default"].clone())
}

/// Passage source type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PassageSource {
    Bundled,
    CustomFile,
    RandomWords,
}

/// Character filter options for passage generation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct CharFilters {
    /// Exclude capital letters (convert to lowercase)
    #[serde(default)]
    pub no_capitals: bool,
    /// Exclude punctuation marks
    #[serde(default)]
    pub no_punctuation: bool,
    /// Exclude numbers
    #[serde(default)]
    pub no_numbers: bool,
    /// Only include basic ASCII letters (a-z)
    #[serde(default)]
    pub letters_only: bool,
}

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
    /// Theme name
    #[serde(default = "default_theme")]
    pub theme: String,
    /// Passage source: "bundled", "custom_file", "random_words"
    #[serde(default = "default_passage_source")]
    pub passage_source: PassageSource,
    /// Optional path to custom passage file (used when passage_source = "custom_file")
    #[serde(default = "default_custom_passage")]
    pub custom_passage: String,
    /// Character filters for passage generation
    #[serde(default)]
    pub char_filters: CharFilters,
    /// Zen mode: no timer, type until you stop
    #[serde(default)]
    pub zen_mode: bool,
    /// Punctuation mode: include extra punctuation in random words
    #[serde(default)]
    pub punctuation_mode: bool,
    /// Numbers mode: include numbers in random words
    #[serde(default)]
    pub numbers_mode: bool,
    /// Show live WPM/accuracy during test
    #[serde(default = "default_true")]
    pub show_live_stats: bool,
    /// Smooth cursor animation
    #[serde(default)]
    pub smooth_caret: bool,
    /// Play sound on keystroke (terminal bell)
    #[serde(default)]
    pub sound: bool,
    /// Keyboard layout for key highlighting (future use)
    #[serde(default = "default_keyboard_layout")]
    pub keyboard_layout: String,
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
fn default_passage_source() -> PassageSource {
    PassageSource::Bundled
}
fn default_true() -> bool {
    true
}
fn default_keyboard_layout() -> String {
    "qwerty".to_string()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: "time".to_string(),
            duration: 30,
            word_count: 50,
            theme: "default".to_string(),
            passage_source: PassageSource::Bundled,
            custom_passage: "".to_string(),
            char_filters: CharFilters::default(),
            zen_mode: false,
            punctuation_mode: false,
            numbers_mode: false,
            show_live_stats: true,
            smooth_caret: false,
            sound: false,
            keyboard_layout: "qwerty".to_string(),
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
                eprintln!(
                    "Warning: Failed to parse config file at {}: {}. Using defaults.",
                    path.display(),
                    e
                );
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
                eprintln!(
                    "Warning: Failed to parse config file at {}: {}. Using defaults.",
                    path.display(),
                    e
                );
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
        if self.zen_mode {
            crate::app::Mode::Zen
        } else {
            match self.mode.as_str() {
                "words" => crate::app::Mode::Words(self.word_count),
                _ => crate::app::Mode::Time(self.duration),
            }
        }
    }

    /// Get passage source.
    pub fn get_passage_source(&self) -> &PassageSource {
        &self.passage_source
    }

    /// Get character filters.
    pub fn get_char_filters(&self) -> &CharFilters {
        &self.char_filters
    }

    /// Check if zen mode is enabled.
    pub fn is_zen_mode(&self) -> bool {
        self.zen_mode
    }

    /// Check if punctuation mode is enabled.
    pub fn is_punctuation_mode(&self) -> bool {
        self.punctuation_mode
    }

    /// Check if numbers mode is enabled.
    pub fn is_numbers_mode(&self) -> bool {
        self.numbers_mode
    }

    /// Check if live stats should be shown.
    pub fn show_live_stats(&self) -> bool {
        self.show_live_stats
    }

    /// Check if smooth caret is enabled.
    pub fn smooth_caret(&self) -> bool {
        self.smooth_caret
    }

    /// Check if sound is enabled.
    pub fn sound_enabled(&self) -> bool {
        self.sound
    }

    /// Get keyboard layout.
    pub fn keyboard_layout(&self) -> &str {
        &self.keyboard_layout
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
                ..Default::default()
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

        // Test zen mode
        let cfg = Config {
            zen_mode: true,
            ..Default::default()
        };
        assert!(matches!(cfg.get_mode(), crate::app::Mode::Zen));
    }
}
