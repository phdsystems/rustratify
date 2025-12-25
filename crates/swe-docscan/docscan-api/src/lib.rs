//! L3: Consumer traits for documentation scanner
//!
//! This crate defines the consumer-facing API that applications use.

mod error;
mod service;

pub use error::*;
pub use service::*;

// Re-export model types and config from SPI for convenience
pub use docscan_spi::{
    BrokenLink, BrokenLinkReason, DocumentationConfig, DocumentationReport, FileValidation,
    FolderViolation, FolderViolationType, LinkType, ModuleReport,
};
