//! IVR engine implementation.
//!
//! Provides the core IVR service implementation with menu navigation
//! and input collection capabilities.

use async_trait::async_trait;
use pbx_api::{
    AudioPrompt, AudioSource, CallId, InputConfig, IvrAction, IvrError, IvrFlow,
    IvrFlowResult, IvrMenu, IvrResult, IvrSelection, IvrService,
};
use pbx_spi::{DtmfInputConfig, DtmfTone, PbxProvider};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, instrument};

/// IVR engine that manages menu navigation and input collection.
pub struct IvrEngine {
    /// Provider for telephony operations
    provider: Arc<dyn PbxProvider>,
    /// Active IVR sessions (call_id -> session state)
    sessions: RwLock<HashMap<String, IvrSession>>,
}

/// State of an IVR session.
#[derive(Debug, Clone)]
#[allow(dead_code)]
struct IvrSession {
    /// Current menu ID
    current_menu: String,
    /// Navigation history
    history: Vec<String>,
    /// Retry count for current menu
    retry_count: u32,
    /// Collected data (reserved for future use)
    collected_data: HashMap<String, String>,
}

impl IvrEngine {
    /// Create a new IVR engine with the given provider.
    pub fn new(provider: Arc<dyn PbxProvider>) -> Self {
        Self {
            provider,
            sessions: RwLock::new(HashMap::new()),
        }
    }

    /// Get or create session for a call.
    async fn get_or_create_session(&self, call_id: &CallId, entry_menu: &str) -> IvrSession {
        let mut sessions = self.sessions.write().await;
        sessions
            .entry(call_id.as_str().to_string())
            .or_insert_with(|| IvrSession {
                current_menu: entry_menu.to_string(),
                history: vec![entry_menu.to_string()],
                retry_count: 0,
                collected_data: HashMap::new(),
            })
            .clone()
    }

    /// Update session state.
    async fn update_session(&self, call_id: &CallId, session: IvrSession) {
        let mut sessions = self.sessions.write().await;
        sessions.insert(call_id.as_str().to_string(), session);
    }

    /// Remove session for a call.
    async fn remove_session(&self, call_id: &CallId) {
        let mut sessions = self.sessions.write().await;
        sessions.remove(call_id.as_str());
    }

    /// Play audio and wait for completion.
    async fn play_and_wait(&self, call_id: &CallId, audio: &AudioSource) -> IvrResult<()> {
        let _playback_id = self
            .provider
            .play_audio(call_id, audio)
            .await
            .map_err(|e| IvrError::PromptFailed(e.to_string()))?;

        // In a real implementation, we'd wait for playback completion event
        // For now, just simulate with a delay based on audio type
        match audio {
            AudioSource::Tts { text, .. } => {
                // Rough estimate: 150ms per character
                let duration = std::time::Duration::from_millis((text.len() * 150) as u64);
                tokio::time::sleep(duration).await;
            }
            AudioSource::Silence(duration) => {
                tokio::time::sleep(*duration).await;
            }
            _ => {
                // Default 2 second wait for other audio types
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            }
        }

        Ok(())
    }

    /// Collect DTMF input.
    async fn collect_input(
        &self,
        call_id: &CallId,
        config: &InputConfig,
    ) -> IvrResult<String> {
        let dtmf_config = DtmfInputConfig {
            max_digits: config.max_digits,
            terminator: config.terminator.and_then(DtmfTone::from_char),
            first_digit_timeout: config.first_digit_timeout,
            inter_digit_timeout: config.inter_digit_timeout,
        };

        self.provider
            .collect_dtmf(call_id, &dtmf_config)
            .await
            .map_err(|e| IvrError::InvalidInput(e.to_string()))
    }

    /// Find a menu in a flow by ID.
    fn find_menu<'a>(&self, flow: &'a IvrFlow, menu_id: &str) -> Option<&'a IvrMenu> {
        flow.menus.iter().find(|m| m.id == menu_id)
    }

    /// Find option in menu by digit.
    fn find_option<'a>(&self, menu: &'a IvrMenu, digit: &str) -> Option<&'a pbx_api::IvrOption> {
        menu.options.iter().find(|o| o.digits == digit)
    }
}

#[async_trait]
impl IvrService for IvrEngine {
    #[instrument(skip(self, menu))]
    async fn start_menu(&self, call_id: &CallId, menu: &IvrMenu) -> IvrResult<IvrSelection> {
        info!(call_id = %call_id, menu_id = %menu.id, "Starting IVR menu");

        let mut retry_count = 0;

        loop {
            // Play menu prompt
            self.play_and_wait(call_id, &menu.prompt).await?;

            // Collect single digit
            let config = InputConfig {
                max_digits: 1,
                min_digits: 1,
                terminator: None,
                first_digit_timeout: menu.timeout,
                inter_digit_timeout: menu.timeout,
                ..Default::default()
            };

            match self.collect_input(call_id, &config).await {
                Ok(digit) if !digit.is_empty() => {
                    // Check if valid option
                    if let Some(option) = self.find_option(menu, &digit) {
                        return Ok(IvrSelection {
                            menu_id: menu.id.clone(),
                            digits: digit,
                            label: option.label.clone(),
                        });
                    } else {
                        // Invalid input
                        retry_count += 1;
                        if retry_count >= menu.max_retries {
                            return Err(IvrError::MaxRetriesExceeded);
                        }
                        debug!(call_id = %call_id, digit = %digit, "Invalid menu selection");
                    }
                }
                Ok(_) | Err(IvrError::InputTimeout) => {
                    // Timeout - no input
                    retry_count += 1;
                    if retry_count >= menu.max_retries {
                        return Err(IvrError::InputTimeout);
                    }
                    debug!(call_id = %call_id, "Menu input timeout");
                }
                Err(e) => return Err(e),
            }
        }
    }

    #[instrument(skip(self, prompt, config))]
    async fn prompt_input(
        &self,
        call_id: &CallId,
        prompt: &AudioPrompt,
        config: InputConfig,
    ) -> IvrResult<String> {
        let mut retry_count = 0;

        loop {
            // Play prompt
            self.play_and_wait(call_id, &prompt.source).await?;

            // Collect input
            match self.collect_input(call_id, &config).await {
                Ok(input) if input.len() >= config.min_digits => {
                    // Validate against pattern if provided
                    if let Some(pattern) = &config.pattern {
                        let re = regex::Regex::new(pattern)
                            .map_err(|e| IvrError::InvalidInput(e.to_string()))?;
                        if re.is_match(&input) {
                            return Ok(input);
                        }
                    } else {
                        return Ok(input);
                    }

                    // Invalid pattern
                    retry_count += 1;
                    if retry_count >= config.max_retries {
                        return Err(IvrError::MaxRetriesExceeded);
                    }
                }
                Ok(_) => {
                    // Too few digits
                    retry_count += 1;
                    if retry_count >= config.max_retries {
                        return Err(IvrError::InvalidInput("Too few digits".to_string()));
                    }
                }
                Err(IvrError::InputTimeout) => {
                    retry_count += 1;
                    if retry_count >= config.max_retries {
                        return Err(IvrError::InputTimeout);
                    }
                }
                Err(e) => return Err(e),
            }

            // Play retry prompt if available
            if let Some(retry_prompt) = &config.retry_prompt {
                self.play_and_wait(call_id, &retry_prompt.source).await?;
            }
        }
    }

    #[instrument(skip(self, audio), fields(call_id = %call_id))]
    async fn play_message(&self, call_id: &CallId, audio: &AudioSource) -> IvrResult<()> {
        self.play_and_wait(call_id, audio).await
    }

    #[instrument(skip(self, audio), fields(call_id = %call_id))]
    async fn play_with_barge_in(
        &self,
        call_id: &CallId,
        audio: &AudioSource,
    ) -> IvrResult<Option<char>> {
        // Start playback
        let playback_id = self
            .provider
            .play_audio(call_id, audio)
            .await
            .map_err(|e| IvrError::PromptFailed(e.to_string()))?;

        // Try to collect a digit during playback
        let config = DtmfInputConfig {
            max_digits: 1,
            terminator: None,
            first_digit_timeout: std::time::Duration::from_secs(30),
            inter_digit_timeout: std::time::Duration::from_secs(1),
        };

        match self.provider.collect_dtmf(call_id, &config).await {
            Ok(digit) if !digit.is_empty() => {
                // Stop playback on barge-in
                let _ = self.provider.stop_playback(call_id, &playback_id).await;
                Ok(digit.chars().next())
            }
            _ => Ok(None),
        }
    }

    #[instrument(skip(self, prompt), fields(call_id = %call_id))]
    async fn confirm(&self, call_id: &CallId, prompt: &AudioPrompt) -> IvrResult<bool> {
        self.play_and_wait(call_id, &prompt.source).await?;

        let config = InputConfig {
            max_digits: 1,
            min_digits: 1,
            terminator: None,
            first_digit_timeout: std::time::Duration::from_secs(10),
            inter_digit_timeout: std::time::Duration::from_secs(5),
            ..Default::default()
        };

        let input = self.collect_input(call_id, &config).await?;
        Ok(input == "1" || input.to_lowercase() == "y")
    }

    #[instrument(skip(self, flow))]
    async fn run_flow(&self, call_id: &CallId, flow: &IvrFlow) -> IvrResult<IvrFlowResult> {
        info!(call_id = %call_id, flow_id = %flow.id, "Starting IVR flow");

        let mut session = self.get_or_create_session(call_id, &flow.entry_menu).await;
        let mut collected_input = None;

        loop {
            let menu = self
                .find_menu(flow, &session.current_menu)
                .ok_or_else(|| {
                    IvrError::NavigationError(format!("Menu not found: {}", session.current_menu))
                })?
                .clone();

            match self.start_menu(call_id, &menu).await {
                Ok(selection) => {
                    let option = self
                        .find_option(&menu, &selection.digits)
                        .ok_or_else(|| IvrError::InvalidInput(selection.digits.clone()))?;

                    match &option.action {
                        IvrAction::GoToMenu(next_menu) => {
                            session.current_menu = next_menu.clone();
                            session.history.push(next_menu.clone());
                            session.retry_count = 0;
                            self.update_session(call_id, session.clone()).await;
                        }
                        IvrAction::Transfer(destination) => {
                            self.remove_session(call_id).await;
                            return Ok(IvrFlowResult {
                                selection: Some(selection),
                                collected_input,
                                action: IvrAction::Transfer(destination.clone()),
                                path: session.history,
                            });
                        }
                        IvrAction::CollectInput {
                            prompt,
                            max_digits,
                            terminator,
                        } => {
                            let config = InputConfig {
                                max_digits: *max_digits,
                                min_digits: 1,
                                terminator: *terminator,
                                ..Default::default()
                            };
                            let audio_prompt = AudioPrompt::new(prompt.clone());
                            collected_input =
                                Some(self.prompt_input(call_id, &audio_prompt, config).await?);
                        }
                        IvrAction::Hangup => {
                            self.remove_session(call_id).await;
                            return Ok(IvrFlowResult {
                                selection: Some(selection),
                                collected_input,
                                action: IvrAction::Hangup,
                                path: session.history,
                            });
                        }
                        IvrAction::Return(value) => {
                            self.remove_session(call_id).await;
                            return Ok(IvrFlowResult {
                                selection: Some(selection),
                                collected_input: Some(value.clone()),
                                action: IvrAction::Return(value.clone()),
                                path: session.history,
                            });
                        }
                        IvrAction::PlayMessage(audio) => {
                            self.play_message(call_id, audio).await?;
                        }
                        IvrAction::Repeat => {
                            // Continue loop to repeat current menu
                        }
                        IvrAction::Callback { url, data } => {
                            self.remove_session(call_id).await;
                            return Ok(IvrFlowResult {
                                selection: Some(selection),
                                collected_input,
                                action: IvrAction::Callback {
                                    url: url.clone(),
                                    data: data.clone(),
                                },
                                path: session.history,
                            });
                        }
                    }
                }
                Err(IvrError::MaxRetriesExceeded) | Err(IvrError::InputTimeout) => {
                    // Handle timeout/retry exceeded based on menu config
                    match &menu.timeout_action {
                        IvrAction::Hangup => {
                            self.remove_session(call_id).await;
                            return Ok(IvrFlowResult {
                                selection: None,
                                collected_input,
                                action: IvrAction::Hangup,
                                path: session.history,
                            });
                        }
                        IvrAction::Transfer(dest) => {
                            self.remove_session(call_id).await;
                            return Ok(IvrFlowResult {
                                selection: None,
                                collected_input,
                                action: IvrAction::Transfer(dest.clone()),
                                path: session.history,
                            });
                        }
                        _ => {
                            return Err(IvrError::MaxRetriesExceeded);
                        }
                    }
                }
                Err(e) => {
                    self.remove_session(call_id).await;
                    return Err(e);
                }
            }
        }
    }
}
