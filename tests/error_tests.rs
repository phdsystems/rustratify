//! Error tests for Rustratify
//!
//! Tests for error types, display implementations, and conversions.

use rustratify::{ProviderError, RegistryError, RustratifyError};

// =============================================================================
// ProviderError Tests
// =============================================================================

#[test]
fn test_provider_error_not_found() {
    let error = ProviderError::NotFound {
        key: "missing.txt".to_string(),
        checked_count: 5,
    };

    let msg = format!("{}", error);
    assert!(msg.contains("missing.txt"));
    assert!(msg.contains("5"));
    assert!(msg.contains("not found") || msg.contains("Not found"));
}

#[test]
fn test_provider_error_not_supported() {
    let error = ProviderError::NotSupported("xml format".to_string());

    let msg = format!("{}", error);
    assert!(msg.contains("xml format"));
    assert!(msg.contains("not support") || msg.contains("Not support"));
}

#[test]
fn test_provider_error_execution_failed() {
    let error = ProviderError::ExecutionFailed("connection timeout".to_string());

    let msg = format!("{}", error);
    assert!(msg.contains("connection timeout"));
    assert!(msg.contains("failed") || msg.contains("Failed"));
}

#[test]
fn test_provider_error_initialization_failed() {
    let error = ProviderError::InitializationFailed("missing config".to_string());

    let msg = format!("{}", error);
    assert!(msg.contains("missing config"));
    assert!(msg.contains("initialization") || msg.contains("Initialization"));
}

#[test]
fn test_provider_error_configuration_error() {
    let error = ProviderError::ConfigurationError("invalid timeout value".to_string());

    let msg = format!("{}", error);
    assert!(msg.contains("invalid timeout value"));
    assert!(msg.contains("configuration") || msg.contains("Configuration"));
}

#[test]
fn test_provider_error_io_error() {
    let error = ProviderError::IoError("file not found".to_string());

    let msg = format!("{}", error);
    assert!(msg.contains("file not found"));
}

#[test]
fn test_provider_error_timeout() {
    let error = ProviderError::Timeout(5000);

    let msg = format!("{}", error);
    assert!(msg.contains("5000"));
    assert!(msg.contains("timed out") || msg.contains("timeout") || msg.contains("Timeout"));
}

#[test]
fn test_provider_error_cancelled() {
    let error = ProviderError::Cancelled;

    let msg = format!("{}", error);
    assert!(msg.contains("cancelled") || msg.contains("Cancelled"));
}

#[test]
fn test_provider_error_clone() {
    let error = ProviderError::NotFound {
        key: "test".to_string(),
        checked_count: 3,
    };

    let cloned = error.clone();
    assert_eq!(format!("{}", error), format!("{}", cloned));
}

#[test]
fn test_provider_error_debug() {
    let error = ProviderError::Timeout(1000);
    let debug_str = format!("{:?}", error);

    assert!(debug_str.contains("Timeout"));
    assert!(debug_str.contains("1000"));
}

// =============================================================================
// ProviderError Conversions
// =============================================================================

#[test]
fn test_provider_error_from_io_error() {
    let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
    let provider_error: ProviderError = io_error.into();

    match provider_error {
        ProviderError::IoError(msg) => assert!(msg.contains("file not found")),
        other => panic!("Expected IoError, got: {:?}", other),
    }
}

#[test]
fn test_provider_error_from_string() {
    let error_msg = "something went wrong".to_string();
    let provider_error: ProviderError = error_msg.into();

    match provider_error {
        ProviderError::ExecutionFailed(msg) => assert!(msg.contains("something went wrong")),
        other => panic!("Expected ExecutionFailed, got: {:?}", other),
    }
}

#[test]
fn test_provider_error_from_str() {
    let error_msg = "static error message";
    let provider_error: ProviderError = error_msg.into();

    match provider_error {
        ProviderError::ExecutionFailed(msg) => assert!(msg.contains("static error message")),
        other => panic!("Expected ExecutionFailed, got: {:?}", other),
    }
}

// =============================================================================
// RegistryError Tests
// =============================================================================

#[test]
fn test_registry_error_already_registered() {
    let error = RegistryError::AlreadyRegistered("duplicate-provider".to_string());

    let msg = format!("{}", error);
    assert!(msg.contains("duplicate-provider"));
    assert!(msg.contains("already registered") || msg.contains("Already registered"));
}

#[test]
fn test_registry_error_no_matching_provider() {
    let error = RegistryError::NoMatchingProvider;

    let msg = format!("{}", error);
    assert!(msg.contains("no") || msg.contains("No"));
    assert!(msg.contains("matching") || msg.contains("found"));
}

#[test]
fn test_registry_error_empty() {
    let error = RegistryError::Empty;

    let msg = format!("{}", error);
    assert!(msg.contains("empty") || msg.contains("Empty"));
}

#[test]
fn test_registry_error_invalid_name() {
    let error = RegistryError::InvalidName("bad/name".to_string());

    let msg = format!("{}", error);
    assert!(msg.contains("bad/name"));
    assert!(msg.contains("invalid") || msg.contains("Invalid"));
}

#[test]
fn test_registry_error_clone() {
    let error = RegistryError::AlreadyRegistered("test".to_string());
    let cloned = error.clone();

    assert_eq!(format!("{}", error), format!("{}", cloned));
}

#[test]
fn test_registry_error_debug() {
    let error = RegistryError::Empty;
    let debug_str = format!("{:?}", error);

    assert!(debug_str.contains("Empty"));
}

// =============================================================================
// RustratifyError Tests
// =============================================================================

#[test]
fn test_rustratify_error_from_provider_error() {
    let provider_error = ProviderError::Timeout(1000);
    let error: RustratifyError = provider_error.into();

    let msg = format!("{}", error);
    assert!(msg.contains("Provider"));
}

#[test]
fn test_rustratify_error_from_registry_error() {
    let registry_error = RegistryError::Empty;
    let error: RustratifyError = registry_error.into();

    let msg = format!("{}", error);
    assert!(msg.contains("Registry"));
}

#[test]
fn test_rustratify_error_stream() {
    let error = RustratifyError::Stream("channel closed".to_string());

    let msg = format!("{}", error);
    assert!(msg.contains("channel closed") || msg.contains("Stream"));
}

#[test]
fn test_rustratify_error_other() {
    let error = RustratifyError::Other("unexpected error".to_string());

    let msg = format!("{}", error);
    assert!(msg.contains("unexpected error"));
}

#[test]
fn test_rustratify_error_debug() {
    let error = RustratifyError::Other("test".to_string());
    let debug_str = format!("{:?}", error);

    assert!(debug_str.contains("Other"));
    assert!(debug_str.contains("test"));
}

// =============================================================================
// Error Source Chain Tests
// =============================================================================

#[test]
fn test_provider_error_is_std_error() {
    fn assert_std_error<E: std::error::Error>() {}
    assert_std_error::<ProviderError>();
}

#[test]
fn test_registry_error_is_std_error() {
    fn assert_std_error<E: std::error::Error>() {}
    assert_std_error::<RegistryError>();
}

#[test]
fn test_rustratify_error_is_std_error() {
    fn assert_std_error<E: std::error::Error>() {}
    assert_std_error::<RustratifyError>();
}

// =============================================================================
// Result Type Tests
// =============================================================================

use rustratify::{ProviderResult, RegistryResult, RustratifyResult};

#[test]
fn test_provider_result_ok() {
    let result: ProviderResult<String> = Ok("success".to_string());
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "success");
}

#[test]
fn test_provider_result_err() {
    let result: ProviderResult<String> = Err(ProviderError::Cancelled);
    assert!(result.is_err());
}

#[test]
fn test_registry_result_ok() {
    let result: RegistryResult<()> = Ok(());
    assert!(result.is_ok());
}

#[test]
fn test_registry_result_err() {
    let result: RegistryResult<()> = Err(RegistryError::Empty);
    assert!(result.is_err());
}

#[test]
fn test_rustratify_result_ok() {
    let result: RustratifyResult<i32> = Ok(42);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), 42);
}

#[test]
fn test_rustratify_result_err() {
    let result: RustratifyResult<i32> = Err(RustratifyError::Other("error".to_string()));
    assert!(result.is_err());
}

// =============================================================================
// Error Matching Tests
// =============================================================================

#[test]
fn test_provider_error_pattern_matching() {
    let errors = vec![
        ProviderError::Timeout(100),
        ProviderError::Cancelled,
        ProviderError::ExecutionFailed("fail".to_string()),
    ];

    for error in errors {
        match &error {
            ProviderError::Timeout(ms) => assert_eq!(*ms, 100),
            ProviderError::Cancelled => {}
            ProviderError::ExecutionFailed(msg) => assert_eq!(msg, "fail"),
            _ => {}
        }
    }
}

#[test]
fn test_registry_error_pattern_matching() {
    let errors = vec![
        RegistryError::Empty,
        RegistryError::NoMatchingProvider,
        RegistryError::AlreadyRegistered("test".to_string()),
    ];

    for error in errors {
        match &error {
            RegistryError::Empty => {}
            RegistryError::NoMatchingProvider => {}
            RegistryError::AlreadyRegistered(name) => assert_eq!(name, "test"),
            RegistryError::InvalidName(_) => {}
            _ => {} // Handle any future variants (non-exhaustive)
        }
    }
}
