//! Default PBX service implementation.
//!
//! Orchestrates providers and routes calls through the appropriate backend.

use async_trait::async_trait;
use pbx_api::{
    AudioSource, CallHandle, CallId, CallInfo, CallRequest, CallSummary, InputConfig, IvrFlow,
    IvrFlowResult, IvrService, PbxError, PbxEvent, PbxResult, PbxService,
};
use pbx_spi::PbxProvider;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tracing::{debug, error, info, instrument, warn};

/// Default implementation of `PbxService`.
pub struct DefaultPbxService {
    /// Registered providers
    providers: RwLock<Vec<Arc<dyn PbxProvider>>>,
    /// Active call to provider mapping
    call_providers: RwLock<HashMap<String, String>>,
    /// Event broadcaster
    event_tx: broadcast::Sender<PbxEvent>,
    /// Default provider name
    default_provider: RwLock<Option<String>>,
    /// IVR service implementation
    ivr_service: Arc<dyn IvrService>,
}

impl DefaultPbxService {
    /// Create a new PBX service.
    pub fn new(ivr_service: Arc<dyn IvrService>) -> Self {
        let (event_tx, _) = broadcast::channel(1024);
        Self {
            providers: RwLock::new(Vec::new()),
            call_providers: RwLock::new(HashMap::new()),
            event_tx,
            default_provider: RwLock::new(None),
            ivr_service,
        }
    }

    /// Register a provider.
    #[instrument(skip(self, provider), fields(provider_name))]
    pub async fn register_provider(&self, provider: Arc<dyn PbxProvider>) {
        let name = provider.name().to_string();
        tracing::Span::current().record("provider_name", &name);
        info!(provider = %name, "Registering PBX provider");

        let mut providers = self.providers.write().await;
        providers.push(provider);

        // Set as default if first provider
        let mut default = self.default_provider.write().await;
        if default.is_none() {
            *default = Some(name);
        }
    }

    /// Set the default provider.
    #[instrument(skip(self))]
    pub async fn set_default_provider(&self, name: &str) -> PbxResult<()> {
        let providers = self.providers.read().await;
        if providers.iter().any(|p| p.name() == name) {
            let mut default = self.default_provider.write().await;
            *default = Some(name.to_string());
            Ok(())
        } else {
            Err(PbxError::Configuration(format!(
                "Provider not found: {}",
                name
            )))
        }
    }

    /// Get provider by name.
    async fn get_provider(&self, name: &str) -> Option<Arc<dyn PbxProvider>> {
        let providers = self.providers.read().await;
        providers.iter().find(|p| p.name() == name).cloned()
    }

    /// Get the default provider.
    async fn get_default_provider(&self) -> PbxResult<Arc<dyn PbxProvider>> {
        let default_name = self.default_provider.read().await.clone();
        match default_name {
            Some(name) => self
                .get_provider(&name)
                .await
                .ok_or(PbxError::NoProvider),
            None => Err(PbxError::NoProvider),
        }
    }

    /// Get provider for a call.
    async fn get_call_provider(&self, call_id: &CallId) -> PbxResult<Arc<dyn PbxProvider>> {
        let call_providers = self.call_providers.read().await;
        let provider_name = call_providers
            .get(call_id.as_str())
            .ok_or_else(|| PbxError::CallNotFound(call_id.to_string()))?;
        self.get_provider(provider_name)
            .await
            .ok_or(PbxError::NoProvider)
    }

    /// Track a call to a provider.
    async fn track_call(&self, call_id: &CallId, provider: &str) {
        let mut call_providers = self.call_providers.write().await;
        call_providers.insert(call_id.as_str().to_string(), provider.to_string());
    }

    /// Untrack a call.
    async fn untrack_call(&self, call_id: &CallId) {
        let mut call_providers = self.call_providers.write().await;
        call_providers.remove(call_id.as_str());
    }

    /// Connect all registered providers.
    #[instrument(skip(self))]
    pub async fn connect_all(&self) -> PbxResult<()> {
        let providers = self.providers.read().await;
        for provider in providers.iter() {
            if let Err(e) = provider.connect().await {
                error!(provider = %provider.name(), error = %e, "Failed to connect provider");
                return Err(e.into());
            }
            info!(provider = %provider.name(), "Provider connected");
        }
        Ok(())
    }

    /// Disconnect all providers.
    #[instrument(skip(self))]
    pub async fn disconnect_all(&self) -> PbxResult<()> {
        let providers = self.providers.read().await;
        for provider in providers.iter() {
            if let Err(e) = provider.disconnect().await {
                warn!(provider = %provider.name(), error = %e, "Error disconnecting provider");
            }
        }
        Ok(())
    }
}

#[async_trait]
impl PbxService for DefaultPbxService {
    #[instrument(skip(self))]
    async fn make_call(&self, request: CallRequest) -> PbxResult<CallHandle> {
        let provider = self.get_default_provider().await?;

        if !provider.is_connected() {
            return Err(PbxError::NotConnected(provider.name().to_string()));
        }

        let from = request.from.as_deref().unwrap_or("unknown");
        debug!(to = %request.to, from = %from, provider = %provider.name(), "Making call");

        let call_id = provider.originate_call(&request.to, from).await?;
        self.track_call(&call_id, provider.name()).await;

        let info = provider.get_call_info(&call_id).await?;

        Ok(CallHandle {
            call_id,
            provider: provider.name().to_string(),
            info,
        })
    }

    #[instrument(skip(self), fields(call_id = %call_id))]
    async fn answer_call(&self, call_id: &CallId) -> PbxResult<()> {
        let provider = self.get_call_provider(call_id).await?;
        provider.answer(call_id).await?;
        Ok(())
    }

    #[instrument(skip(self), fields(call_id = %call_id))]
    async fn hangup(&self, call_id: &CallId) -> PbxResult<()> {
        let provider = self.get_call_provider(call_id).await?;
        provider.hangup(call_id).await?;
        self.untrack_call(call_id).await;
        Ok(())
    }

    #[instrument(skip(self), fields(call_id = %call_id))]
    async fn hold(&self, call_id: &CallId) -> PbxResult<()> {
        let provider = self.get_call_provider(call_id).await?;
        provider.hold(call_id).await?;
        Ok(())
    }

    #[instrument(skip(self), fields(call_id = %call_id))]
    async fn resume(&self, call_id: &CallId) -> PbxResult<()> {
        let provider = self.get_call_provider(call_id).await?;
        provider.unhold(call_id).await?;
        Ok(())
    }

    #[instrument(skip(self), fields(call_id = %call_id))]
    async fn transfer(&self, call_id: &CallId, to: &str) -> PbxResult<()> {
        let provider = self.get_call_provider(call_id).await?;
        provider.transfer(call_id, to).await?;
        Ok(())
    }

    #[instrument(skip(self), fields(call_id = %call_id))]
    async fn get_call(&self, call_id: &CallId) -> PbxResult<CallInfo> {
        let provider = self.get_call_provider(call_id).await?;
        let info = provider.get_call_info(call_id).await?;
        Ok(info)
    }

    #[instrument(skip(self))]
    async fn get_active_calls(&self) -> PbxResult<Vec<CallInfo>> {
        let providers = self.providers.read().await;
        let mut all_calls = Vec::new();

        for provider in providers.iter() {
            if provider.is_connected() {
                match provider.get_active_calls().await {
                    Ok(calls) => all_calls.extend(calls),
                    Err(e) => {
                        warn!(
                            provider = %provider.name(),
                            error = %e,
                            error_code = %e.code(),
                            "Failed to get active calls from provider"
                        );
                    }
                }
            }
        }

        Ok(all_calls)
    }

    #[instrument(skip(self))]
    async fn get_call_summary(&self) -> PbxResult<CallSummary> {
        let calls = self.get_active_calls().await?;
        let mut summary = CallSummary {
            total: calls.len(),
            inbound: 0,
            outbound: 0,
            on_hold: 0,
        };

        for call in &calls {
            match call.direction {
                pbx_spi::CallDirection::Inbound => summary.inbound += 1,
                pbx_spi::CallDirection::Outbound => summary.outbound += 1,
                pbx_spi::CallDirection::Internal => {}
            }
            if call.state == pbx_spi::CallState::OnHold {
                summary.on_hold += 1;
            }
        }

        Ok(summary)
    }

    #[instrument(skip(self, audio), fields(call_id = %call_id))]
    async fn play(&self, call_id: &CallId, audio: AudioSource) -> PbxResult<String> {
        let provider = self.get_call_provider(call_id).await?;
        let playback_id = provider.play_audio(call_id, &audio).await?;
        Ok(playback_id)
    }

    #[instrument(skip(self), fields(call_id = %call_id))]
    async fn stop_playback(&self, call_id: &CallId, playback_id: &str) -> PbxResult<()> {
        let provider = self.get_call_provider(call_id).await?;
        provider.stop_playback(call_id, playback_id).await?;
        Ok(())
    }

    #[instrument(skip(self), fields(call_id = %call_id))]
    async fn send_dtmf(&self, call_id: &CallId, digits: &str) -> PbxResult<()> {
        let provider = self.get_call_provider(call_id).await?;
        provider.send_dtmf(call_id, digits).await?;
        Ok(())
    }

    #[instrument(skip(self, config), fields(call_id = %call_id))]
    async fn collect_digits(&self, call_id: &CallId, config: InputConfig) -> PbxResult<String> {
        let provider = self.get_call_provider(call_id).await?;
        let dtmf_config = pbx_spi::DtmfInputConfig {
            max_digits: config.max_digits,
            terminator: config.terminator.and_then(pbx_spi::DtmfTone::from_char),
            first_digit_timeout: config.first_digit_timeout,
            inter_digit_timeout: config.inter_digit_timeout,
        };
        let digits = provider.collect_dtmf(call_id, &dtmf_config).await?;
        Ok(digits)
    }

    #[instrument(skip(self), fields(call_id = %call_id))]
    async fn start_recording(&self, call_id: &CallId) -> PbxResult<String> {
        let provider = self.get_call_provider(call_id).await?;
        let recording_id = provider.start_recording(call_id).await?;
        Ok(recording_id)
    }

    #[instrument(skip(self), fields(call_id = %call_id))]
    async fn stop_recording(&self, call_id: &CallId, recording_id: &str) -> PbxResult<()> {
        let provider = self.get_call_provider(call_id).await?;
        provider.stop_recording(call_id, recording_id).await?;
        Ok(())
    }

    fn subscribe(&self) -> broadcast::Receiver<PbxEvent> {
        self.event_tx.subscribe()
    }

    #[instrument(skip(self, flow), fields(call_id = %call_id))]
    async fn run_ivr(&self, call_id: &CallId, flow: IvrFlow) -> PbxResult<IvrFlowResult> {
        let result = self.ivr_service.run_flow(call_id, &flow).await?;
        Ok(result)
    }
}
