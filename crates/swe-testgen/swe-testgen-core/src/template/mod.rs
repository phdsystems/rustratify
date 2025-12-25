//! Test framework template implementations.
//!
//! This module contains concrete implementations of the FrameworkTemplate trait
//! for various testing frameworks.

mod jest;
mod vitest;
mod playwright;
mod pytest;
mod rust_test;
mod junit;
mod mockito;
mod go_test;

pub use jest::JestTemplate;
pub use vitest::VitestTemplate;
pub use playwright::PlaywrightTemplate;
pub use pytest::PytestTemplate;
pub use rust_test::RustTestTemplate;
pub use junit::JUnitTemplate;
pub use mockito::MockitoTemplate;
pub use go_test::GoTestTemplate;
