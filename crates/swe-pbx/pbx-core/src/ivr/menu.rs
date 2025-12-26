//! IVR menu runner utilities.
//!
//! Helper functions and types for running IVR menus.

use pbx_api::{AudioSource, IvrAction, IvrMenu, IvrOption};
use std::time::Duration;

/// Builder for creating IVR menus programmatically.
#[derive(Debug, Clone, Default)]
pub struct MenuRunner {
    menu: IvrMenu,
}

impl MenuRunner {
    /// Create a new menu runner.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            menu: IvrMenu {
                id: id.into(),
                ..Default::default()
            },
        }
    }

    /// Set the menu prompt as TTS.
    pub fn prompt_tts(mut self, text: impl Into<String>) -> Self {
        self.menu.prompt = AudioSource::Tts {
            text: text.into(),
            voice: None,
        };
        self
    }

    /// Set the menu prompt as audio URL.
    pub fn prompt_url(mut self, url: impl Into<String>) -> Self {
        self.menu.prompt = AudioSource::Url(url.into());
        self
    }

    /// Set the menu prompt as audio file.
    pub fn prompt_file(mut self, path: impl Into<String>) -> Self {
        self.menu.prompt = AudioSource::File(path.into());
        self
    }

    /// Add a menu option that transfers to another destination.
    pub fn transfer_option(
        mut self,
        digit: char,
        label: impl Into<String>,
        destination: impl Into<String>,
    ) -> Self {
        self.menu.options.push(IvrOption {
            digits: digit.to_string(),
            label: label.into(),
            action: IvrAction::Transfer(destination.into()),
        });
        self
    }

    /// Add a menu option that goes to another menu.
    pub fn submenu_option(
        mut self,
        digit: char,
        label: impl Into<String>,
        menu_id: impl Into<String>,
    ) -> Self {
        self.menu.options.push(IvrOption {
            digits: digit.to_string(),
            label: label.into(),
            action: IvrAction::GoToMenu(menu_id.into()),
        });
        self
    }

    /// Add a menu option that collects input.
    pub fn input_option(
        mut self,
        digit: char,
        label: impl Into<String>,
        prompt: impl Into<String>,
        max_digits: usize,
    ) -> Self {
        self.menu.options.push(IvrOption {
            digits: digit.to_string(),
            label: label.into(),
            action: IvrAction::CollectInput {
                prompt: AudioSource::Tts {
                    text: prompt.into(),
                    voice: None,
                },
                max_digits,
                terminator: Some('#'),
            },
        });
        self
    }

    /// Add a menu option that plays a message.
    pub fn message_option(
        mut self,
        digit: char,
        label: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        self.menu.options.push(IvrOption {
            digits: digit.to_string(),
            label: label.into(),
            action: IvrAction::PlayMessage(AudioSource::Tts {
                text: message.into(),
                voice: None,
            }),
        });
        self
    }

    /// Add a menu option that hangs up.
    pub fn hangup_option(mut self, digit: char, label: impl Into<String>) -> Self {
        self.menu.options.push(IvrOption {
            digits: digit.to_string(),
            label: label.into(),
            action: IvrAction::Hangup,
        });
        self
    }

    /// Add a menu option that repeats the menu.
    pub fn repeat_option(mut self, digit: char, label: impl Into<String>) -> Self {
        self.menu.options.push(IvrOption {
            digits: digit.to_string(),
            label: label.into(),
            action: IvrAction::Repeat,
        });
        self
    }

    /// Add a custom action option.
    pub fn custom_option(
        mut self,
        digit: char,
        label: impl Into<String>,
        action: IvrAction,
    ) -> Self {
        self.menu.options.push(IvrOption {
            digits: digit.to_string(),
            label: label.into(),
            action,
        });
        self
    }

    /// Set menu timeout.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.menu.timeout = timeout;
        self
    }

    /// Set maximum retries.
    pub fn max_retries(mut self, retries: u32) -> Self {
        self.menu.max_retries = retries;
        self
    }

    /// Enable or disable barge-in.
    pub fn barge_in(mut self, enabled: bool) -> Self {
        self.menu.barge_in = enabled;
        self
    }

    /// Set action for invalid input.
    pub fn on_invalid(mut self, action: IvrAction) -> Self {
        self.menu.invalid_action = action;
        self
    }

    /// Set action for timeout.
    pub fn on_timeout(mut self, action: IvrAction) -> Self {
        self.menu.timeout_action = action;
        self
    }

    /// Build the menu.
    pub fn build(self) -> IvrMenu {
        self.menu
    }
}

/// Create a simple support menu.
///
/// # Example
/// ```ignore
/// let menu = support_menu("main", "support@company.com");
/// ```
#[allow(dead_code)]
pub fn support_menu(id: impl Into<String>, support_extension: impl Into<String>) -> IvrMenu {
    MenuRunner::new(id)
        .prompt_tts(
            "Welcome to support. \
            Press 1 for technical support. \
            Press 2 for billing. \
            Press 3 for sales. \
            Press 0 to speak with an operator.",
        )
        .submenu_option('1', "Technical Support", "tech-support")
        .submenu_option('2', "Billing", "billing")
        .submenu_option('3', "Sales", "sales")
        .transfer_option('0', "Operator", support_extension)
        .repeat_option('*', "Repeat menu")
        .timeout(Duration::from_secs(10))
        .max_retries(3)
        .on_timeout(IvrAction::Transfer("operator".to_string()))
        .build()
}

/// Create a simple confirmation menu.
#[allow(dead_code)]
pub fn confirmation_menu(id: impl Into<String>, message: impl Into<String>) -> IvrMenu {
    MenuRunner::new(id)
        .prompt_tts(format!(
            "{}. Press 1 to confirm, or 2 to cancel.",
            message.into()
        ))
        .custom_option('1', "Confirm", IvrAction::Return("confirmed".to_string()))
        .custom_option('2', "Cancel", IvrAction::Return("cancelled".to_string()))
        .timeout(Duration::from_secs(15))
        .max_retries(2)
        .on_timeout(IvrAction::Return("timeout".to_string()))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_menu_builder() {
        let menu = MenuRunner::new("test")
            .prompt_tts("Press 1 or 2")
            .transfer_option('1', "Sales", "sales@company.com")
            .submenu_option('2', "Support", "support-menu")
            .timeout(Duration::from_secs(5))
            .max_retries(2)
            .build();

        assert_eq!(menu.id, "test");
        assert_eq!(menu.options.len(), 2);
        assert_eq!(menu.max_retries, 2);
    }

    #[test]
    fn test_support_menu() {
        let menu = support_menu("main", "operator@company.com");
        assert_eq!(menu.options.len(), 5);
    }
}
