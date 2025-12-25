//! LLM provider API key constants
//!
//! These constants define the environment variable names for API keys
//! used by different LLM and embedding providers. Use these with
//! `swe-secrets` to retrieve API keys.
//!
//! # Example
//!
//! ```rust,ignore
//! use llm_common::keys;
//! use swe_secrets::{from_env, SecretKey, SecretService};
//!
//! async fn get_openai_key() -> Result<String, Box<dyn std::error::Error>> {
//!     let secrets = from_env().await?;
//!     let secret = secrets.get(&SecretKey::new(keys::OPENAI_API_KEY)).await?;
//!     Ok(secret.value.expose().to_string())
//! }
//! ```

/// OpenAI API key for GPT models
pub const OPENAI_API_KEY: &str = "OPENAI_API_KEY";

/// Anthropic API key for Claude models
pub const ANTHROPIC_API_KEY: &str = "ANTHROPIC_API_KEY";

/// Google Gemini API key
pub const GEMINI_API_KEY: &str = "GEMINI_API_KEY";

/// Google API key (alternative for Gemini)
pub const GOOGLE_API_KEY: &str = "GOOGLE_API_KEY";

/// Voyage AI API key for embeddings
pub const VOYAGE_API_KEY: &str = "VOYAGE_API_KEY";

/// Cohere API key for embeddings and models
pub const COHERE_API_KEY: &str = "COHERE_API_KEY";

/// Azure OpenAI API key
pub const AZURE_OPENAI_API_KEY: &str = "AZURE_OPENAI_API_KEY";

/// Azure OpenAI endpoint URL
pub const AZURE_OPENAI_ENDPOINT: &str = "AZURE_OPENAI_ENDPOINT";

/// AWS Bedrock region
pub const AWS_BEDROCK_REGION: &str = "AWS_BEDROCK_REGION";

/// Ollama base URL (for local LLM inference)
pub const OLLAMA_BASE_URL: &str = "OLLAMA_BASE_URL";

/// Hugging Face API token
pub const HUGGINGFACE_API_TOKEN: &str = "HUGGINGFACE_API_TOKEN";

/// All well-known LLM API keys for validation
pub const ALL_KEYS: &[&str] = &[
    OPENAI_API_KEY,
    ANTHROPIC_API_KEY,
    GEMINI_API_KEY,
    GOOGLE_API_KEY,
    VOYAGE_API_KEY,
    COHERE_API_KEY,
    AZURE_OPENAI_API_KEY,
    AZURE_OPENAI_ENDPOINT,
    AWS_BEDROCK_REGION,
    OLLAMA_BASE_URL,
    HUGGINGFACE_API_TOKEN,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_constants() {
        assert_eq!(OPENAI_API_KEY, "OPENAI_API_KEY");
        assert_eq!(ANTHROPIC_API_KEY, "ANTHROPIC_API_KEY");
    }

    #[test]
    fn test_all_keys_contains_main_keys() {
        assert!(ALL_KEYS.contains(&OPENAI_API_KEY));
        assert!(ALL_KEYS.contains(&ANTHROPIC_API_KEY));
        assert!(ALL_KEYS.contains(&GEMINI_API_KEY));
    }
}
