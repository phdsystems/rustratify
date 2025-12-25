//! Remediation module for auto-fixing code quality violations
//!
//! Provides safe file modification with transaction support and rollback capabilities.

pub mod registry;
pub mod transaction;

pub use registry::FixerRegistry;
pub use transaction::FileTransaction;
