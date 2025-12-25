//! L3: API - Consumer API contracts (trait definitions only).
//!
//! This layer defines trait contracts that Core (L4) implements.
//! It provides the interface between consumers and the framework's internal implementation.
//!
//! Depends ONLY on: L1 (common)
//!
//! **Important**: This layer contains ONLY trait definitions. Concrete implementations
//! (types, structs, functions) belong in Core (L4).
//!
//! ## SEA Pattern
//!
//! ```text
//! L3 API: Define WHAT (trait contracts)
//! L4 Core: Implement HOW (concrete types)
//! L5 Facade: Export to consumers
//! ```

// Currently, the main consumer API is the Registry itself (defined in L4 Core).
// Additional consumer-facing traits can be added here as the framework evolves.
//
// Example: A service layer trait that wraps Registry + additional business logic
//
// ```rust,ignore
// pub trait FileProcessingService {
//     fn process_file(&self, path: &str) -> Result<ProcessingResult>;
//     fn list_supported_formats(&self) -> Vec<String>;
// }
// ```
//
// This would be implemented by a type in L4 Core, then re-exported via L5 Facade.
