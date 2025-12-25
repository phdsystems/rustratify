//! Embedding provider API key constants
//!
//! These constants define the environment variable names for API keys
//! used by different embedding providers.

/// OpenAI API key for embeddings
pub const OPENAI_API_KEY: &str = "OPENAI_API_KEY";

/// Voyage AI API key for embeddings
pub const VOYAGE_API_KEY: &str = "VOYAGE_API_KEY";

/// Cohere API key for embeddings
pub const COHERE_API_KEY: &str = "COHERE_API_KEY";

/// All well-known embedding API keys for validation
pub const ALL_KEYS: &[&str] = &[OPENAI_API_KEY, VOYAGE_API_KEY, COHERE_API_KEY];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_constants() {
        assert_eq!(OPENAI_API_KEY, "OPENAI_API_KEY");
        assert_eq!(VOYAGE_API_KEY, "VOYAGE_API_KEY");
        assert_eq!(COHERE_API_KEY, "COHERE_API_KEY");
    }

    #[test]
    fn test_all_keys_contains_main_keys() {
        assert!(ALL_KEYS.contains(&OPENAI_API_KEY));
        assert!(ALL_KEYS.contains(&VOYAGE_API_KEY));
        assert!(ALL_KEYS.contains(&COHERE_API_KEY));
    }
}
