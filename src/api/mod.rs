//! L3: API - Consumer API contracts (trait definitions only).
//!
//! This layer defines trait contracts that Core (L4) implements.
//! It provides the interface between consumers and the framework's internal implementation.
//!
//! Depends on: L1 (common)
//!
//! **Important**: This layer contains ONLY trait definitions. Concrete implementations
//! (types, structs, functions) belong in Core (L4).
//!
//! ## Example Pattern
//!
//! The traits in this module define what capabilities the framework provides to consumers.
//! Core (L4) implements these traits with concrete types.
//!
//! ```rust,ignore
//! // In API (L3):
//! pub trait Executor {
//!     fn execute(&self, task: Task) -> Result<Output>;
//! }
//!
//! // In Core (L4):
//! pub struct DefaultExecutor { ... }
//! impl Executor for DefaultExecutor { ... }
//!
//! // In Facade (L5):
//! pub use core::DefaultExecutor;
//! ```

// Example API trait demonstrating the pattern
// Users can add their own API traits here following the same pattern

/// Example trait showing the API layer pattern.
///
/// This demonstrates how to define API contracts that Core implements.
/// Remove or replace this with your actual API traits.
#[allow(dead_code)]
pub trait Example {
    /// Example method showing trait contract.
    fn example_method(&self) -> String;
}
