//! Fullstack Server Example - SEA Module Structure
//!
//! This module demonstrates proper Stratified Encapsulation Architecture (SEA)
//! with clear layer separation and dependency control.
//!
//! ## Layer Dependencies
//!
//! ```text
//! L5 (facade)  → L4 (core) → L3 (api) → L1 (common)
//!                          → L2 (spi) → L1 (common)
//! ```
//!
//! The core layer (L4) is NOT exported - only the facade is public.

// L1: Common - Foundation (no dependencies)
pub mod common;

// L2: SPI - Service Provider Interface (depends on: common)
pub mod spi;

// L3: API - Consumer contracts (depends on: common)
pub mod api;

// L4: Core - Implementation (NOT exported, depends on: spi, common)
pub(crate) mod core;

// L5: Facade - Public interface (depends on: core, transitively all layers)
pub mod facade;

// For convenience, re-export core types needed by main
// This violates pure SEA but is necessary for example structure
pub use core::AppState;
