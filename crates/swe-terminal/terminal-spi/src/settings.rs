//! Terminal Settings Provider SPI - trait for settings persistence

use crate::config::ShellConfig;
use serde::{Deserialize, Serialize};

/// Complete terminal settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalSettings {
    /// Appearance settings (fonts, cursor, etc.)
    pub appearance: TerminalAppearance,
    /// Color theme
    pub theme: TerminalTheme,
    /// Behavior settings (scrollback, clipboard, etc.)
    pub behavior: TerminalBehavior,
    /// Shell configuration
    pub shell: ShellConfig,
}

impl Default for TerminalSettings {
    fn default() -> Self {
        Self {
            appearance: TerminalAppearance::default(),
            theme: TerminalTheme::dark(),
            behavior: TerminalBehavior::default(),
            shell: ShellConfig::default(),
        }
    }
}

/// Terminal appearance settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalAppearance {
    /// Font family (e.g., "Fira Code", "JetBrains Mono")
    pub font_family: String,
    /// Font size in points
    pub font_size: f32,
    /// Line height multiplier (1.0 = normal, 1.2 = 120%)
    pub line_height: f32,
    /// Cursor style
    pub cursor_style: CursorStyle,
    /// Whether the cursor should blink
    pub cursor_blink: bool,
}

impl Default for TerminalAppearance {
    fn default() -> Self {
        Self {
            font_family: "monospace".to_string(),
            font_size: 12.0,
            line_height: 1.2,
            cursor_style: CursorStyle::Block,
            cursor_blink: true,
        }
    }
}

/// Cursor style options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CursorStyle {
    /// Filled block cursor
    Block,
    /// Underline cursor
    Underline,
    /// Vertical bar cursor
    Bar,
}

/// Terminal color theme
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalTheme {
    /// Theme name
    pub name: String,
    /// Foreground (text) color
    pub foreground: String,
    /// Background color
    pub background: String,
    /// Cursor color
    pub cursor: String,
    /// Selection background color
    pub selection: String,
    /// ANSI black (normal)
    pub black: String,
    /// ANSI red (normal)
    pub red: String,
    /// ANSI green (normal)
    pub green: String,
    /// ANSI yellow (normal)
    pub yellow: String,
    /// ANSI blue (normal)
    pub blue: String,
    /// ANSI magenta (normal)
    pub magenta: String,
    /// ANSI cyan (normal)
    pub cyan: String,
    /// ANSI white (normal)
    pub white: String,
    /// ANSI bright black (bold)
    pub bright_black: String,
    /// ANSI bright red (bold)
    pub bright_red: String,
    /// ANSI bright green (bold)
    pub bright_green: String,
    /// ANSI bright yellow (bold)
    pub bright_yellow: String,
    /// ANSI bright blue (bold)
    pub bright_blue: String,
    /// ANSI bright magenta (bold)
    pub bright_magenta: String,
    /// ANSI bright cyan (bold)
    pub bright_cyan: String,
    /// ANSI bright white (bold)
    pub bright_white: String,
}

impl TerminalTheme {
    /// Create a dark theme (default)
    pub fn dark() -> Self {
        Self {
            name: "Dark".to_string(),
            foreground: "#d4d4d4".to_string(),
            background: "#1e1e1e".to_string(),
            cursor: "#d4d4d4".to_string(),
            selection: "#264f78".to_string(),
            black: "#000000".to_string(),
            red: "#cd3131".to_string(),
            green: "#0dbc79".to_string(),
            yellow: "#e5e510".to_string(),
            blue: "#2472c8".to_string(),
            magenta: "#bc3fbc".to_string(),
            cyan: "#11a8cd".to_string(),
            white: "#e5e5e5".to_string(),
            bright_black: "#666666".to_string(),
            bright_red: "#f14c4c".to_string(),
            bright_green: "#23d18b".to_string(),
            bright_yellow: "#f5f543".to_string(),
            bright_blue: "#3b8eea".to_string(),
            bright_magenta: "#d670d6".to_string(),
            bright_cyan: "#29b8db".to_string(),
            bright_white: "#e5e5e5".to_string(),
        }
    }

    /// Create a light theme
    pub fn light() -> Self {
        Self {
            name: "Light".to_string(),
            foreground: "#333333".to_string(),
            background: "#ffffff".to_string(),
            cursor: "#333333".to_string(),
            selection: "#add6ff".to_string(),
            black: "#000000".to_string(),
            red: "#cd3131".to_string(),
            green: "#00bc00".to_string(),
            yellow: "#949800".to_string(),
            blue: "#0451a5".to_string(),
            magenta: "#bc05bc".to_string(),
            cyan: "#0598bc".to_string(),
            white: "#555555".to_string(),
            bright_black: "#666666".to_string(),
            bright_red: "#cd3131".to_string(),
            bright_green: "#14ce14".to_string(),
            bright_yellow: "#b5ba00".to_string(),
            bright_blue: "#0451a5".to_string(),
            bright_magenta: "#bc05bc".to_string(),
            bright_cyan: "#0598bc".to_string(),
            bright_white: "#a5a5a5".to_string(),
        }
    }
}

impl Default for TerminalTheme {
    fn default() -> Self {
        Self::dark()
    }
}

/// Terminal behavior settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalBehavior {
    /// Number of lines to keep in scrollback buffer
    pub scrollback: usize,
    /// Copy to clipboard on selection
    pub copy_on_select: bool,
    /// Paste from clipboard on right click
    pub right_click_paste: bool,
    /// Bell notification style
    pub bell_style: BellStyle,
}

impl Default for TerminalBehavior {
    fn default() -> Self {
        Self {
            scrollback: 10000,
            copy_on_select: false,
            right_click_paste: true,
            bell_style: BellStyle::None,
        }
    }
}

/// Bell notification style
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BellStyle {
    /// No bell notification
    None,
    /// Visual bell (screen flash)
    Visual,
    /// Sound bell
    Sound,
    /// Both visual and sound
    Both,
}

/// Terminal settings provider trait
///
/// Defines the interface for managing terminal settings.
/// Implementors provide different ways to persist settings:
/// - `FileSettingsProvider` - Persist to TOML file (default)
/// - `MemorySettingsProvider` - In-memory only (testing)
/// - `DatabaseSettingsProvider` - Database persistence (future)
pub trait TerminalSettingsProvider: Send + Sync {
    /// Get the current terminal settings
    fn get_settings(&self) -> TerminalSettings;

    /// Update the terminal settings
    ///
    /// # Arguments
    /// * `settings` - The new settings to apply
    ///
    /// # Returns
    /// Ok(()) on success, Err with message on failure
    fn update_settings(&mut self, settings: TerminalSettings) -> Result<(), String>;

    /// Get a list of available themes
    ///
    /// Returns built-in and custom themes that can be applied.
    fn available_themes(&self) -> Vec<TerminalTheme>;

    /// Reset settings to default values
    fn reset_to_defaults(&mut self);
}
