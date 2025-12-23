//! Lifecycle tests for Rustratify
//!
//! Tests for provider lifecycle management: init, shutdown, health checks.

use rustratify::prelude::*;
use rustratify::{HealthStatus, LifecycleEvent, ProviderLifecycle, ProviderResult};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

// =============================================================================
// Test Provider with Lifecycle
// =============================================================================

/// A provider that tracks lifecycle events
struct LifecycleTrackingProvider {
    name: String,
    init_called: Arc<AtomicBool>,
    shutdown_called: Arc<AtomicBool>,
    health_check_count: Arc<AtomicU32>,
    healthy: Arc<AtomicBool>,
}

impl LifecycleTrackingProvider {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            init_called: Arc::new(AtomicBool::new(false)),
            shutdown_called: Arc::new(AtomicBool::new(false)),
            health_check_count: Arc::new(AtomicU32::new(0)),
            healthy: Arc::new(AtomicBool::new(true)),
        }
    }

    fn was_initialized(&self) -> bool {
        self.init_called.load(Ordering::SeqCst)
    }

    fn was_shutdown(&self) -> bool {
        self.shutdown_called.load(Ordering::SeqCst)
    }

    fn health_check_count(&self) -> u32 {
        self.health_check_count.load(Ordering::SeqCst)
    }

    fn set_unhealthy(&self) {
        self.healthy.store(false, Ordering::SeqCst);
    }
}

#[async_trait]
impl ProviderLifecycle for LifecycleTrackingProvider {
    async fn on_init(&mut self) -> ProviderResult<()> {
        self.init_called.store(true, Ordering::SeqCst);
        Ok(())
    }

    async fn on_shutdown(&mut self) -> ProviderResult<()> {
        self.shutdown_called.store(true, Ordering::SeqCst);
        Ok(())
    }

    async fn health_check(&self) -> HealthStatus {
        self.health_check_count.fetch_add(1, Ordering::SeqCst);
        if self.healthy.load(Ordering::SeqCst) {
            HealthStatus::Healthy
        } else {
            HealthStatus::Unhealthy
        }
    }
}

// =============================================================================
// Lifecycle Trait Tests
// =============================================================================

#[tokio::test]
async fn test_lifecycle_init_called() {
    let mut provider = LifecycleTrackingProvider::new("test");
    
    assert!(!provider.was_initialized());
    
    provider.on_init().await.unwrap();
    
    assert!(provider.was_initialized());
}

#[tokio::test]
async fn test_lifecycle_shutdown_called() {
    let mut provider = LifecycleTrackingProvider::new("test");
    
    assert!(!provider.was_shutdown());
    
    provider.on_shutdown().await.unwrap();
    
    assert!(provider.was_shutdown());
}

#[tokio::test]
async fn test_lifecycle_full_sequence() {
    let mut provider = LifecycleTrackingProvider::new("test");
    
    // Full lifecycle sequence
    assert!(!provider.was_initialized());
    assert!(!provider.was_shutdown());
    
    // Initialize
    provider.on_init().await.unwrap();
    assert!(provider.was_initialized());
    assert!(!provider.was_shutdown());
    
    // Health check while running
    let status = provider.health_check().await;
    assert_eq!(status, HealthStatus::Healthy);
    assert_eq!(provider.health_check_count(), 1);
    
    // Shutdown
    provider.on_shutdown().await.unwrap();
    assert!(provider.was_initialized());
    assert!(provider.was_shutdown());
}

#[tokio::test]
async fn test_health_status_transitions() {
    let provider = LifecycleTrackingProvider::new("test");
    
    // Initially healthy
    assert_eq!(provider.health_check().await, HealthStatus::Healthy);
    
    // Set unhealthy
    provider.set_unhealthy();
    assert_eq!(provider.health_check().await, HealthStatus::Unhealthy);
    
    // Verify health check was called twice
    assert_eq!(provider.health_check_count(), 2);
}

#[tokio::test]
async fn test_multiple_health_checks() {
    let provider = LifecycleTrackingProvider::new("test");
    
    for i in 1..=10 {
        let _ = provider.health_check().await;
        assert_eq!(provider.health_check_count(), i);
    }
}

// =============================================================================
// HealthStatus Tests
// =============================================================================

#[test]
fn test_health_status_display() {
    assert_eq!(format!("{}", HealthStatus::Healthy), "Healthy");
    assert_eq!(format!("{}", HealthStatus::Degraded), "Degraded");
    assert_eq!(format!("{}", HealthStatus::Unhealthy), "Unhealthy");
}

#[test]
fn test_health_status_equality() {
    assert_eq!(HealthStatus::Healthy, HealthStatus::Healthy);
    assert_eq!(HealthStatus::Degraded, HealthStatus::Degraded);
    assert_eq!(HealthStatus::Unhealthy, HealthStatus::Unhealthy);
    
    assert_ne!(HealthStatus::Healthy, HealthStatus::Degraded);
    assert_ne!(HealthStatus::Healthy, HealthStatus::Unhealthy);
    assert_ne!(HealthStatus::Degraded, HealthStatus::Unhealthy);
}

#[test]
fn test_health_status_copy_clone() {
    let status = HealthStatus::Healthy;
    let copied = status; // Copy
    let cloned = status.clone();
    
    assert_eq!(status, copied);
    assert_eq!(status, cloned);
}

// =============================================================================
// LifecycleEvent Tests
// =============================================================================

#[test]
fn test_lifecycle_event_initialized() {
    let event = LifecycleEvent::Initialized("test-provider".to_string());
    let display = format!("{}", event);
    
    assert!(display.contains("test-provider"));
    assert!(display.contains("initialized"));
}

#[test]
fn test_lifecycle_event_shutdown() {
    let event = LifecycleEvent::Shutdown("test-provider".to_string());
    let display = format!("{}", event);
    
    assert!(display.contains("test-provider"));
    assert!(display.contains("shutdown"));
}

#[test]
fn test_lifecycle_event_health_check() {
    let event = LifecycleEvent::HealthCheck {
        name: "test-provider".to_string(),
        status: HealthStatus::Healthy,
    };
    let display = format!("{}", event);
    
    assert!(display.contains("test-provider"));
    assert!(display.contains("Healthy"));
}

#[test]
fn test_lifecycle_event_processing_started() {
    let event = LifecycleEvent::ProcessingStarted("test-provider".to_string());
    let display = format!("{}", event);
    
    assert!(display.contains("test-provider"));
    assert!(display.contains("processing started"));
}

#[test]
fn test_lifecycle_event_processing_completed_success() {
    let event = LifecycleEvent::ProcessingCompleted {
        name: "test-provider".to_string(),
        success: true,
    };
    let display = format!("{}", event);
    
    assert!(display.contains("test-provider"));
    assert!(display.contains("succeeded"));
}

#[test]
fn test_lifecycle_event_processing_completed_failure() {
    let event = LifecycleEvent::ProcessingCompleted {
        name: "test-provider".to_string(),
        success: false,
    };
    let display = format!("{}", event);
    
    assert!(display.contains("test-provider"));
    assert!(display.contains("failed"));
}

#[test]
fn test_lifecycle_event_clone() {
    let event = LifecycleEvent::HealthCheck {
        name: "test".to_string(),
        status: HealthStatus::Degraded,
    };
    let cloned = event.clone();
    
    assert_eq!(format!("{}", event), format!("{}", cloned));
}

// =============================================================================
// Default Implementations Tests
// =============================================================================

/// Minimal provider to test default implementations
struct MinimalLifecycleProvider;

#[async_trait]
impl ProviderLifecycle for MinimalLifecycleProvider {}

#[tokio::test]
async fn test_default_on_init_succeeds() {
    let mut provider = MinimalLifecycleProvider;
    let result = provider.on_init().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_default_on_shutdown_succeeds() {
    let mut provider = MinimalLifecycleProvider;
    let result = provider.on_shutdown().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_default_health_check_is_healthy() {
    let provider = MinimalLifecycleProvider;
    let status = provider.health_check().await;
    assert_eq!(status, HealthStatus::Healthy);
}

#[tokio::test]
async fn test_default_before_process_succeeds() {
    let provider = MinimalLifecycleProvider;
    let result = provider.on_before_process().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_default_after_process_succeeds() {
    let provider = MinimalLifecycleProvider;
    
    // Test with success
    let result = provider.on_after_process(true).await;
    assert!(result.is_ok());
    
    // Test with failure
    let result = provider.on_after_process(false).await;
    assert!(result.is_ok());
}
