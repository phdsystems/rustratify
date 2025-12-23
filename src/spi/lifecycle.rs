//! Provider lifecycle hooks (L2: SPI).
//!
//! Lifecycle management for providers with initialization, shutdown, and health checks.

use crate::core::error::ProviderResult;
use async_trait::async_trait;
use std::fmt;

/// Health status of a provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    /// Provider is healthy and ready.
    Healthy,
    /// Provider is degraded but functional.
    Degraded,
    /// Provider is unhealthy and not functional.
    Unhealthy,
}

impl fmt::Display for HealthStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HealthStatus::Healthy => write!(f, "Healthy"),
            HealthStatus::Degraded => write!(f, "Degraded"),
            HealthStatus::Unhealthy => write!(f, "Unhealthy"),
        }
    }
}

/// Lifecycle management for providers.
///
/// Providers can implement this trait to handle initialization,
/// shutdown, and health check operations.
#[async_trait]
pub trait ProviderLifecycle: Send + Sync {
    /// Initialize the provider.
    ///
    /// Called once when the provider is registered or application starts.
    async fn on_init(&mut self) -> ProviderResult<()> {
        Ok(())
    }

    /// Shutdown the provider.
    ///
    /// Called when the provider is being removed or application shuts down.
    async fn on_shutdown(&mut self) -> ProviderResult<()> {
        Ok(())
    }

    /// Check the health of the provider.
    ///
    /// Can be called periodically to monitor provider health.
    async fn health_check(&self) -> HealthStatus {
        HealthStatus::Healthy
    }

    /// Called before processing to ensure provider is ready.
    async fn on_before_process(&self) -> ProviderResult<()> {
        Ok(())
    }

    /// Called after processing completes (success or failure).
    async fn on_after_process(&self, _success: bool) -> ProviderResult<()> {
        Ok(())
    }
}

/// Lifecycle events that can be monitored.
#[derive(Debug, Clone)]
pub enum LifecycleEvent {
    /// Provider initialized.
    Initialized(String),
    /// Provider shutdown.
    Shutdown(String),
    /// Health check performed.
    HealthCheck {
        /// Name of the provider that was checked.
        name: String,
        /// Health status result.
        status: HealthStatus,
    },
    /// Processing started.
    ProcessingStarted(String),
    /// Processing completed.
    ProcessingCompleted {
        /// Name of the provider that completed processing.
        name: String,
        /// Whether processing was successful.
        success: bool,
    },
}

impl fmt::Display for LifecycleEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LifecycleEvent::Initialized(name) => write!(f, "Provider '{}' initialized", name),
            LifecycleEvent::Shutdown(name) => write!(f, "Provider '{}' shutdown", name),
            LifecycleEvent::HealthCheck { name, status } => {
                write!(f, "Provider '{}' health: {}", name, status)
            }
            LifecycleEvent::ProcessingStarted(name) => {
                write!(f, "Provider '{}' processing started", name)
            }
            LifecycleEvent::ProcessingCompleted { name, success } => {
                write!(
                    f,
                    "Provider '{}' processing {}",
                    name,
                    if *success { "succeeded" } else { "failed" }
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestProvider {
        initialized: bool,
    }

    #[async_trait]
    impl ProviderLifecycle for TestProvider {
        async fn on_init(&mut self) -> ProviderResult<()> {
            self.initialized = true;
            Ok(())
        }

        async fn on_shutdown(&mut self) -> ProviderResult<()> {
            self.initialized = false;
            Ok(())
        }

        async fn health_check(&self) -> HealthStatus {
            if self.initialized {
                HealthStatus::Healthy
            } else {
                HealthStatus::Unhealthy
            }
        }
    }

    #[tokio::test]
    async fn test_lifecycle() {
        let mut provider = TestProvider {
            initialized: false,
        };

        assert_eq!(provider.health_check().await, HealthStatus::Unhealthy);

        provider.on_init().await.unwrap();
        assert_eq!(provider.health_check().await, HealthStatus::Healthy);

        provider.on_shutdown().await.unwrap();
        assert_eq!(provider.health_check().await, HealthStatus::Unhealthy);
    }

    #[test]
    fn test_health_status_display() {
        assert_eq!(HealthStatus::Healthy.to_string(), "Healthy");
        assert_eq!(HealthStatus::Degraded.to_string(), "Degraded");
        assert_eq!(HealthStatus::Unhealthy.to_string(), "Unhealthy");
    }
}
