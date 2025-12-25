//! E2E test entry point for embedding-core
//!
//! These tests make actual API calls to embedding providers.
//! Run with: cargo test -p embedding-core --test e2e_tests
//!
//! Note: Tests require appropriate API keys to be set:
//! - OPENAI_API_KEY for OpenAI tests
//! - VOYAGE_API_KEY for Voyage tests
//! - COHERE_API_KEY for Cohere tests

mod e2e;
