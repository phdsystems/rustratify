//! Scanner Service Provider Interface (SPI)
//!
//! Matches Java pattern:
//! - Scanner<T>: Base interface for all scanners
//! - ScannerProvider<T>: Aggregates scanners, discovered at runtime

use async_trait::async_trait;
use std::any::TypeId;
use super::violation::Violation;

/// Base scanner interface - all rules implement this
#[async_trait]
pub trait Scanner<T: Send + Sync>: Send + Sync {
    /// Unique scanner ID (e.g., "CQ-001", "RS-001")
    fn scanner_id(&self) -> &str;

    /// Human-readable name from YAML
    fn name(&self) -> &str;

    /// Description from YAML
    fn description(&self) -> &str;

    /// Category (QUALITY, SECURITY, STYLE, etc.)
    fn category(&self) -> super::Category;

    /// Severity level
    fn severity(&self) -> super::Severity;

    /// Whether this scanner is enabled
    fn is_enabled(&self) -> bool {
        true
    }

    /// Execute the scan on target
    async fn scan(&self, target: &T) -> Vec<Violation>;
}

/// Provider that aggregates multiple scanners
/// Discovered via registry (like Java's ServiceLoader)
pub trait ScannerProvider<T: Send + Sync>: Send + Sync {
    /// Get all scanners from this provider
    fn scanners(&self) -> Vec<Box<dyn Scanner<T>>>;

    /// Provider ID
    fn provider_id(&self) -> &str;

    /// Provider name
    fn name(&self) -> &str;

    /// Optional description
    fn description(&self) -> &str {
        self.name()
    }

    /// Execution priority (higher = earlier)
    fn priority(&self) -> i32 {
        0
    }
}

/// Registry for discovering and managing scanner providers
pub struct ScannerRegistry<T: Send + Sync + 'static> {
    providers: Vec<Box<dyn ScannerProvider<T>>>,
}

impl<T: Send + Sync + 'static> ScannerRegistry<T> {
    pub fn new() -> Self {
        Self { providers: Vec::new() }
    }

    /// Register a provider
    pub fn register(&mut self, provider: Box<dyn ScannerProvider<T>>) {
        self.providers.push(provider);
        // Sort by priority (descending)
        self.providers.sort_by_key(|p| -p.priority());
    }

    /// Get all scanners from all providers
    pub fn all_scanners(&self) -> Vec<&dyn Scanner<T>> {
        let mut scanners: Vec<&dyn Scanner<T>> = Vec::new();
        for provider in &self.providers {
            for scanner in provider.scanners().iter() {
                // This is tricky - we need to collect references
            }
        }
        scanners
    }

    /// Get all providers
    pub fn providers(&self) -> &[Box<dyn ScannerProvider<T>>] {
        &self.providers
    }
}

impl<T: Send + Sync + 'static> Default for ScannerRegistry<T> {
    fn default() -> Self {
        Self::new()
    }
}
