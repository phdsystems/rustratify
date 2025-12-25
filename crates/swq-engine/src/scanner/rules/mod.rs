//! Concrete rule implementations
//!
//! Each rule loads metadata from YAML and implements scanning logic

pub mod rust;
pub mod typescript;

pub use rust::RustRuleProvider;
pub use typescript::TypeScriptRuleProvider;
