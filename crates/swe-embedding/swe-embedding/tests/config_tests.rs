//! Integration tests for configuration-driven embedding provider selection
//!
//! These tests verify that the config-driven approach works correctly.

use embedding_common::provider_config::{
    provider_id, EmbeddingAppConfig, ProviderSpec, ProvidersConfig,
};
use std::collections::HashMap;

// =============================================================================
// EmbeddingAppConfig Tests
// =============================================================================

#[test]
fn test_default_provider_is_openai() {
    let config = EmbeddingAppConfig::default();
    assert_eq!(config.embedding.provider, provider_id::OPENAI);
}

#[test]
fn test_from_env_respects_embedding_provider() {
    // Set provider via environment
    std::env::set_var("EMBEDDING_PROVIDER", "voyage");

    let config = EmbeddingAppConfig::from_env();
    assert_eq!(config.embedding.provider, "voyage");

    std::env::remove_var("EMBEDDING_PROVIDER");
}

#[test]
fn test_from_env_lowercases_provider() {
    std::env::set_var("EMBEDDING_PROVIDER", "COHERE");

    let config = EmbeddingAppConfig::from_env();
    assert_eq!(config.embedding.provider, "cohere");

    std::env::remove_var("EMBEDDING_PROVIDER");
}

#[test]
fn test_from_env_respects_default_model() {
    std::env::set_var("EMBEDDING_DEFAULT_MODEL", "text-embedding-3-large");

    let config = EmbeddingAppConfig::from_env();
    assert_eq!(
        config.embedding.default_model,
        Some("text-embedding-3-large".to_string())
    );

    std::env::remove_var("EMBEDDING_DEFAULT_MODEL");
}

// =============================================================================
// Provider Registry Tests
// =============================================================================

#[test]
fn test_default_providers_registered() {
    let config = ProvidersConfig::default();

    assert!(config.has(provider_id::OPENAI));
    assert!(config.has(provider_id::VOYAGE));
    assert!(config.has(provider_id::COHERE));
}

#[test]
fn test_provider_spec_has_correct_env_vars() {
    let config = ProvidersConfig::default();

    let openai = config.get(provider_id::OPENAI).unwrap();
    assert_eq!(openai.api_key_env, "OPENAI_API_KEY");

    let voyage = config.get(provider_id::VOYAGE).unwrap();
    assert_eq!(voyage.api_key_env, "VOYAGE_API_KEY");

    let cohere = config.get(provider_id::COHERE).unwrap();
    assert_eq!(cohere.api_key_env, "COHERE_API_KEY");
}

#[test]
fn test_provider_spec_has_default_models() {
    let config = ProvidersConfig::default();

    let openai = config.get(provider_id::OPENAI).unwrap();
    assert_eq!(
        openai.default_model,
        Some("text-embedding-3-small".to_string())
    );

    let voyage = config.get(provider_id::VOYAGE).unwrap();
    assert_eq!(voyage.default_model, Some("voyage-code-2".to_string()));

    let cohere = config.get(provider_id::COHERE).unwrap();
    assert_eq!(cohere.default_model, Some("embed-english-v3.0".to_string()));
}

#[test]
fn test_provider_list() {
    let config = ProvidersConfig::default();
    let providers = config.list();

    assert_eq!(providers.len(), 3);
    assert!(providers.contains(&"openai"));
    assert!(providers.contains(&"voyage"));
    assert!(providers.contains(&"cohere"));
}

// =============================================================================
// API Key Resolution Tests
// =============================================================================

#[test]
fn test_resolve_api_key_from_env() {
    std::env::set_var("TEST_EMBED_KEY", "sk-embed-123");

    let mut config = EmbeddingAppConfig::default();
    config.embedding.provider = "test-provider".to_string();
    config.providers.providers.insert(
        "test-provider".to_string(),
        ProviderSpec {
            api_key_env: "TEST_EMBED_KEY".to_string(),
            base_url_env: None,
            default_base_url: None,
            default_model: None,
            extra: HashMap::new(),
        },
    );

    let key = config.resolve_api_key();
    assert_eq!(key, Some("sk-embed-123".to_string()));

    std::env::remove_var("TEST_EMBED_KEY");
}

#[test]
fn test_resolve_api_key_returns_none_when_missing() {
    std::env::remove_var("NONEXISTENT_EMBED_KEY");

    let mut config = EmbeddingAppConfig::default();
    config.embedding.provider = "test-provider".to_string();
    config.providers.providers.insert(
        "test-provider".to_string(),
        ProviderSpec {
            api_key_env: "NONEXISTENT_EMBED_KEY".to_string(),
            base_url_env: None,
            default_base_url: None,
            default_model: None,
            extra: HashMap::new(),
        },
    );

    let key = config.resolve_api_key();
    assert!(key.is_none());
}

// =============================================================================
// Base URL Resolution Tests
// =============================================================================

#[test]
fn test_resolve_base_url_from_env() {
    std::env::set_var("TEST_EMBED_URL", "https://custom.embed.api.com/v1");

    let mut config = EmbeddingAppConfig::default();
    config.embedding.provider = "test-provider".to_string();
    config.providers.providers.insert(
        "test-provider".to_string(),
        ProviderSpec {
            api_key_env: "API_KEY".to_string(),
            base_url_env: Some("TEST_EMBED_URL".to_string()),
            default_base_url: Some("https://default.embed.api.com/v1".to_string()),
            default_model: None,
            extra: HashMap::new(),
        },
    );

    let url = config.resolve_base_url();
    assert_eq!(url, Some("https://custom.embed.api.com/v1".to_string()));

    std::env::remove_var("TEST_EMBED_URL");
}

#[test]
fn test_resolve_base_url_falls_back_to_default() {
    std::env::remove_var("TEST_MISSING_EMBED_URL");

    let mut config = EmbeddingAppConfig::default();
    config.embedding.provider = "test-provider".to_string();
    config.providers.providers.insert(
        "test-provider".to_string(),
        ProviderSpec {
            api_key_env: "API_KEY".to_string(),
            base_url_env: Some("TEST_MISSING_EMBED_URL".to_string()),
            default_base_url: Some("https://default.embed.api.com/v1".to_string()),
            default_model: None,
            extra: HashMap::new(),
        },
    );

    let url = config.resolve_base_url();
    assert_eq!(url, Some("https://default.embed.api.com/v1".to_string()));
}

// =============================================================================
// Default Model Resolution Tests
// =============================================================================

#[test]
fn test_resolve_default_model_from_config() {
    let mut config = EmbeddingAppConfig::default();
    config.embedding.default_model = Some("custom-model".to_string());

    let model = config.resolve_default_model();
    assert_eq!(model, Some("custom-model".to_string()));
}

#[test]
fn test_resolve_default_model_from_provider() {
    let config = EmbeddingAppConfig::default(); // OpenAI provider

    let model = config.resolve_default_model();
    assert_eq!(model, Some("text-embedding-3-small".to_string()));
}

#[test]
fn test_resolve_default_model_config_takes_precedence() {
    let mut config = EmbeddingAppConfig::default();
    config.embedding.default_model = Some("override-model".to_string());

    let model = config.resolve_default_model();
    assert_eq!(model, Some("override-model".to_string())); // Config wins over provider default
}

// =============================================================================
// Validation Tests
// =============================================================================

#[test]
fn test_validate_unknown_provider() {
    let mut config = EmbeddingAppConfig::default();
    config.embedding.provider = "unknown-embed-provider".to_string();

    let result = config.validate();
    assert!(result.is_err());

    let err = result.unwrap_err();
    let err_str = err.to_string();
    assert!(err_str.contains("unknown-embed-provider"));
}

#[test]
fn test_validate_missing_api_key() {
    // Ensure no API key is set
    std::env::remove_var("OPENAI_API_KEY");

    let config = EmbeddingAppConfig::default(); // Uses openai as default

    let result = config.validate();
    assert!(result.is_err());

    let err = result.unwrap_err();
    let err_str = err.to_string();
    assert!(err_str.contains("Missing API key"));
    assert!(err_str.contains("OPENAI_API_KEY"));
}

// =============================================================================
// YAML Parsing Tests
// =============================================================================

#[test]
fn test_parse_yaml_basic() {
    let yaml = r#"
embedding:
  provider: voyage
  default_model: voyage-large-2
  timeout_ms: 90000
"#;

    let config = EmbeddingAppConfig::from_yaml(yaml).unwrap();
    assert_eq!(config.embedding.provider, "voyage");
    assert_eq!(
        config.embedding.default_model,
        Some("voyage-large-2".to_string())
    );
    assert_eq!(config.embedding.timeout_ms, 90000);
}

#[test]
fn test_parse_yaml_with_custom_provider() {
    let yaml = r#"
embedding:
  provider: custom-embed

providers:
  custom-embed:
    api_key_env: CUSTOM_EMBED_KEY
    default_base_url: https://custom.embed.api/v1
    default_model: custom-embed-model
"#;

    let config = EmbeddingAppConfig::from_yaml(yaml).unwrap();
    assert_eq!(config.embedding.provider, "custom-embed");

    let provider = config.providers.get("custom-embed").unwrap();
    assert_eq!(provider.api_key_env, "CUSTOM_EMBED_KEY");
    assert_eq!(
        provider.default_base_url,
        Some("https://custom.embed.api/v1".to_string())
    );
    assert_eq!(
        provider.default_model,
        Some("custom-embed-model".to_string())
    );
}

#[test]
fn test_parse_yaml_invalid() {
    let yaml = r#"
embedding:
  provider: [invalid array here]
"#;

    let result = EmbeddingAppConfig::from_yaml(yaml);
    assert!(result.is_err());
}

// =============================================================================
// Active Provider Tests
// =============================================================================

#[test]
fn test_active_provider_returns_correct_spec() {
    let config = EmbeddingAppConfig::default();

    let provider = config.active_provider();
    assert!(provider.is_some());

    let spec = provider.unwrap();
    assert_eq!(spec.api_key_env, "OPENAI_API_KEY");
}

#[test]
fn test_active_provider_changes_with_config() {
    let mut config = EmbeddingAppConfig::default();
    config.embedding.provider = provider_id::VOYAGE.to_string();

    let provider = config.active_provider();
    assert!(provider.is_some());

    let spec = provider.unwrap();
    assert_eq!(spec.api_key_env, "VOYAGE_API_KEY");
}

#[test]
fn test_active_provider_returns_none_for_unknown() {
    let mut config = EmbeddingAppConfig::default();
    config.embedding.provider = "nonexistent-provider".to_string();

    let provider = config.active_provider();
    assert!(provider.is_none());
}

// =============================================================================
// Provider ID Constants Tests
// =============================================================================

#[test]
fn test_provider_id_constants() {
    assert_eq!(provider_id::OPENAI, "openai");
    assert_eq!(provider_id::VOYAGE, "voyage");
    assert_eq!(provider_id::COHERE, "cohere");
}

// =============================================================================
// Keys Module Tests
// =============================================================================

#[test]
fn test_keys_constants() {
    use embedding_common::keys;

    assert_eq!(keys::OPENAI_API_KEY, "OPENAI_API_KEY");
    assert_eq!(keys::VOYAGE_API_KEY, "VOYAGE_API_KEY");
    assert_eq!(keys::COHERE_API_KEY, "COHERE_API_KEY");
}

#[test]
fn test_all_keys_list() {
    use embedding_common::keys;

    assert!(keys::ALL_KEYS.contains(&keys::OPENAI_API_KEY));
    assert!(keys::ALL_KEYS.contains(&keys::VOYAGE_API_KEY));
    assert!(keys::ALL_KEYS.contains(&keys::COHERE_API_KEY));
}

// =============================================================================
// Secrets Integration Tests (feature: secrets)
// =============================================================================

#[cfg(feature = "secrets")]
mod secrets_tests {
    use super::*;
    use swe_secrets::{from_env, SecretService};

    #[tokio::test]
    async fn test_resolve_api_key_with_secrets() {
        std::env::set_var("TEST_EMBED_SECRET_KEY", "sk-embed-secrets-123");

        let secrets = from_env().await.unwrap();

        let mut config = EmbeddingAppConfig::default();
        config.embedding.provider = "test-provider".to_string();
        config.providers.providers.insert(
            "test-provider".to_string(),
            ProviderSpec {
                api_key_env: "TEST_EMBED_SECRET_KEY".to_string(),
                base_url_env: None,
                default_base_url: None,
                default_model: None,
                extra: HashMap::new(),
            },
        );

        let key = config.resolve_api_key_with_secrets(&secrets).await.unwrap();
        assert_eq!(key, Some("sk-embed-secrets-123".to_string()));

        std::env::remove_var("TEST_EMBED_SECRET_KEY");
    }

    #[tokio::test]
    async fn test_resolve_api_key_with_secrets_not_found() {
        std::env::remove_var("NONEXISTENT_EMBED_SECRET");

        let secrets = from_env().await.unwrap();

        let mut config = EmbeddingAppConfig::default();
        config.embedding.provider = "test-provider".to_string();
        config.providers.providers.insert(
            "test-provider".to_string(),
            ProviderSpec {
                api_key_env: "NONEXISTENT_EMBED_SECRET".to_string(),
                base_url_env: None,
                default_base_url: None,
                default_model: None,
                extra: HashMap::new(),
            },
        );

        let key = config.resolve_api_key_with_secrets(&secrets).await.unwrap();
        assert!(key.is_none());
    }

    #[tokio::test]
    async fn test_resolve_base_url_with_secrets() {
        std::env::set_var("TEST_EMBED_SECRET_URL", "https://embed-secret.api.com/v1");

        let secrets = from_env().await.unwrap();

        let mut config = EmbeddingAppConfig::default();
        config.embedding.provider = "test-provider".to_string();
        config.providers.providers.insert(
            "test-provider".to_string(),
            ProviderSpec {
                api_key_env: "API_KEY".to_string(),
                base_url_env: Some("TEST_EMBED_SECRET_URL".to_string()),
                default_base_url: Some("https://default.embed.api.com/v1".to_string()),
                default_model: None,
                extra: HashMap::new(),
            },
        );

        let url = config.resolve_base_url_with_secrets(&secrets).await.unwrap();
        assert_eq!(url, Some("https://embed-secret.api.com/v1".to_string()));

        std::env::remove_var("TEST_EMBED_SECRET_URL");
    }

    #[tokio::test]
    async fn test_resolve_base_url_with_secrets_fallback() {
        std::env::remove_var("MISSING_EMBED_SECRET_URL");

        let secrets = from_env().await.unwrap();

        let mut config = EmbeddingAppConfig::default();
        config.embedding.provider = "test-provider".to_string();
        config.providers.providers.insert(
            "test-provider".to_string(),
            ProviderSpec {
                api_key_env: "API_KEY".to_string(),
                base_url_env: Some("MISSING_EMBED_SECRET_URL".to_string()),
                default_base_url: Some("https://default.embed.api.com/v1".to_string()),
                default_model: None,
                extra: HashMap::new(),
            },
        );

        let url = config.resolve_base_url_with_secrets(&secrets).await.unwrap();
        assert_eq!(url, Some("https://default.embed.api.com/v1".to_string())); // Falls back to default
    }

    #[tokio::test]
    async fn test_validate_with_secrets_unknown_provider() {
        let secrets = from_env().await.unwrap();

        let mut config = EmbeddingAppConfig::default();
        config.embedding.provider = "unknown-embed-secret-provider".to_string();

        let result = config.validate_with_secrets(&secrets).await;
        assert!(result.is_err());

        let err = result.unwrap_err();
        let err_str = err.to_string();
        assert!(err_str.contains("unknown-embed-secret-provider"));
    }

    #[tokio::test]
    async fn test_validate_with_secrets_missing_key() {
        std::env::remove_var("OPENAI_API_KEY");

        let secrets = from_env().await.unwrap();
        let config = EmbeddingAppConfig::default();

        let result = config.validate_with_secrets(&secrets).await;
        assert!(result.is_err());

        let err = result.unwrap_err();
        let err_str = err.to_string();
        assert!(err_str.contains("Missing API key"));
    }
}
