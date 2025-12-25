//! E2E test entry point for llm-provider
//!
//! These tests make actual API calls to LLM providers.
//! Run with: cargo test -p llm-provider --test e2e_tests
//!
//! Note: Tests require appropriate API keys to be set:
//! - OPENAI_API_KEY for OpenAI tests
//! - ANTHROPIC_API_KEY for Anthropic tests
//! - GEMINI_API_KEY for Gemini tests

mod e2e;
