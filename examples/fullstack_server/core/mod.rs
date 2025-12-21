//! Core Layer (L4) - Implementation
//!
//! This layer contains the business logic and is NOT exported directly.
//! Only the Facade layer should use Core layer types.
//!
//! Dependencies: spi, common

mod app_state;

pub use app_state::AppState;
