//! Helper macros for PBX provider implementations.
//!
//! These macros reduce boilerplate code when implementing PBX providers.

/// Generates standard provider initialization methods.
///
/// This macro generates:
/// - `name()` method returning the provider name
/// - `from_env()` constructor reading from environment variable
///
/// # Example
///
/// ```ignore
/// use pbx_spi::pbx_provider_init;
///
/// pub struct TwilioProvider {
///     api_key: String,
/// }
///
/// impl TwilioProvider {
///     pbx_provider_init!("twilio", "TWILIO_AUTH_TOKEN");
///
///     pub fn new(api_key: impl Into<String>) -> Self {
///         Self { api_key: api_key.into() }
///     }
/// }
/// ```
#[macro_export]
macro_rules! pbx_provider_init {
    ($name:literal, $env_key:expr) => {
        /// Returns the provider name.
        pub fn provider_name() -> &'static str {
            $name
        }

        /// Create provider from environment variable.
        pub fn from_env() -> $crate::ProviderResult<Self> {
            let api_key = std::env::var($env_key).map_err(|_| {
                $crate::ProviderError::Configuration(concat!($env_key, " not set").to_string())
            })?;
            Ok(Self::new(api_key))
        }
    };
}

/// Maps HTTP status codes to ProviderError.
///
/// Generates a `map_http_error` function for use in provider implementations.
///
/// # Example
///
/// ```ignore
/// use pbx_spi::map_pbx_http_error;
///
/// impl AsteriskProvider {
///     map_pbx_http_error!("asterisk");
///
///     async fn call_api(&self) -> ProviderResult<Response> {
///         let response = self.client.get(url).send().await?;
///         if !response.status().is_success() {
///             let status = response.status().as_u16();
///             let body = response.text().await.unwrap_or_default();
///             return Err(Self::map_http_error(status, &body));
///         }
///         Ok(response)
///     }
/// }
/// ```
#[macro_export]
macro_rules! map_pbx_http_error {
    ($provider:expr) => {
        /// Map HTTP status code to ProviderError.
        fn map_http_error(status: u16, body: &str) -> $crate::ProviderError {
            match status {
                401 => $crate::ProviderError::AuthenticationFailed(body.to_string()),
                403 => $crate::ProviderError::AuthenticationFailed(format!("Forbidden: {}", body)),
                404 => $crate::ProviderError::CallNotFound(body.to_string()),
                429 => $crate::ProviderError::ResourceExhausted(body.to_string()),
                408 | 504 => $crate::ProviderError::Timeout(body.to_string()),
                500..=599 => $crate::ProviderError::Internal(body.to_string()),
                _ => $crate::ProviderError::provider_specific($provider, Some(status.to_string()), body),
            }
        }
    };
}

/// Logs a PBX call event with structured fields.
///
/// # Example
///
/// ```ignore
/// use pbx_spi::log_call_event;
///
/// log_call_event!(info, call_id, "answered");
/// log_call_event!(debug, call_id, "dtmf_received", tone = %tone);
/// log_call_event!(warn, call_id, "transfer_failed", reason = %reason);
/// ```
#[macro_export]
macro_rules! log_call_event {
    ($level:ident, $call_id:expr, $event:literal) => {
        ::tracing::$level!(call_id = %$call_id, event = $event);
    };
    ($level:ident, $call_id:expr, $event:literal, $($key:ident = $value:expr),+ $(,)?) => {
        ::tracing::$level!(call_id = %$call_id, event = $event, $($key = $value),+);
    };
}

/// Implements standard call tracking methods for providers.
///
/// Generates `track_call` and `untrack_call` methods for managing
/// active call state.
///
/// # Requirements
///
/// The implementing struct must have a field of type `RwLock<HashMap<String, CallInfo>>`.
///
/// # Example
///
/// ```ignore
/// use std::collections::HashMap;
/// use tokio::sync::RwLock;
/// use pbx_spi::{impl_call_tracking, CallInfo};
///
/// pub struct MyProvider {
///     active_calls: RwLock<HashMap<String, CallInfo>>,
/// }
///
/// impl MyProvider {
///     impl_call_tracking!(active_calls);
/// }
/// ```
#[macro_export]
macro_rules! impl_call_tracking {
    ($field:ident) => {
        /// Track an active call.
        async fn track_call(&self, call_id: &$crate::CallId, info: $crate::CallInfo) {
            let mut calls = self.$field.write().await;
            calls.insert(call_id.as_str().to_string(), info);
        }

        /// Remove a call from tracking.
        async fn untrack_call(&self, call_id: &$crate::CallId) {
            let mut calls = self.$field.write().await;
            calls.remove(call_id.as_str());
        }

        /// Get tracked call info.
        async fn get_tracked_call(&self, call_id: &$crate::CallId) -> Option<$crate::CallInfo> {
            let calls = self.$field.read().await;
            calls.get(call_id.as_str()).cloned()
        }

        /// Get all tracked calls.
        async fn get_all_tracked_calls(&self) -> Vec<$crate::CallInfo> {
            let calls = self.$field.read().await;
            calls.values().cloned().collect()
        }
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_log_call_event_compiles() {
        // Just verify the macro compiles
        let call_id = "test-123";
        log_call_event!(info, call_id, "test_event");
        log_call_event!(debug, call_id, "test_event", extra = "value");
    }
}
