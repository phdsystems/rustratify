//! Integration tests for EnvironmentRegistry
//!
//! Tests verify environment registration, retrieval, and iteration.

use std::sync::Arc;
use terminal_core::{default_registry, EnvironmentRegistry, LocalPtyEnvironment};
use terminal_spi::ExecutionEnvironment;

// =============================================================================
// Helper Functions
// =============================================================================

/// Create a new empty registry for testing
fn create_empty_registry() -> EnvironmentRegistry {
    EnvironmentRegistry::new()
}

/// Create a test LocalPtyEnvironment
fn create_test_environment() -> Arc<LocalPtyEnvironment> {
    Arc::new(LocalPtyEnvironment::new())
}

// =============================================================================
// Registry Creation Tests
// =============================================================================

#[test]
fn test_registry_creation() {
    let registry = create_empty_registry();
    assert!(registry.is_empty(), "New registry should be empty");
    assert_eq!(registry.len(), 0, "New registry should have length 0");
}

#[test]
fn test_registry_default() {
    let registry = EnvironmentRegistry::default();
    assert!(registry.is_empty(), "Default registry should be empty");
}

#[test]
fn test_default_registry() {
    let registry = default_registry();
    assert!(!registry.is_empty(), "Default registry should have LocalPty");
    assert_eq!(registry.len(), 1, "Default registry should have one environment");

    let env = registry.get("local-pty");
    assert!(env.is_some(), "Should find local-pty environment");
}

// =============================================================================
// Register Tests
// =============================================================================

#[test]
fn test_register_environment() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();

    registry.register(env);

    assert!(!registry.is_empty(), "Registry should not be empty after registration");
    assert_eq!(registry.len(), 1, "Registry should have one environment");
}

#[test]
fn test_register_multiple_environments() {
    let mut registry = create_empty_registry();

    let env1 = create_test_environment();
    registry.register(env1);

    let env2 = create_test_environment();
    registry.register(env2);

    // Note: Both environments have the same name "local-pty", so the second
    // registration will overwrite the first
    assert_eq!(
        registry.len(),
        1,
        "Registry should have one environment (overwritten)"
    );
}

#[test]
fn test_register_overwrites_existing() {
    let mut registry = create_empty_registry();

    let env1 = create_test_environment();
    registry.register(env1.clone());

    let env2 = create_test_environment();
    registry.register(env2.clone());

    // Second registration should overwrite the first
    assert_eq!(registry.len(), 1, "Registry should still have one environment");

    let retrieved = registry.get("local-pty");
    assert!(retrieved.is_some(), "Should find the environment");
}

// =============================================================================
// Get Tests
// =============================================================================

#[test]
fn test_get_existing_environment() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    let retrieved = registry.get("local-pty");
    assert!(retrieved.is_some(), "Should find registered environment");
}

#[test]
fn test_get_nonexistent_environment() {
    let registry = create_empty_registry();

    let retrieved = registry.get("nonexistent");
    assert!(retrieved.is_none(), "Should not find nonexistent environment");
}

#[test]
fn test_get_from_empty_registry() {
    let registry = create_empty_registry();

    let retrieved = registry.get("local-pty");
    assert!(retrieved.is_none(), "Should not find environment in empty registry");
}

#[test]
fn test_get_returns_arc() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    let retrieved1 = registry.get("local-pty");
    let retrieved2 = registry.get("local-pty");

    assert!(retrieved1.is_some(), "First retrieval should succeed");
    assert!(retrieved2.is_some(), "Second retrieval should succeed");

    // Both should be clones of the Arc
    assert!(
        Arc::ptr_eq(&retrieved1.unwrap(), &retrieved2.unwrap()),
        "Should return the same Arc instance"
    );
}

// =============================================================================
// Iteration Tests
// =============================================================================

#[test]
fn test_iter_empty_registry() {
    let registry = create_empty_registry();

    let count = registry.iter().count();
    assert_eq!(count, 0, "Empty registry should have no items to iterate");
}

#[test]
fn test_iter_registry() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    let count = registry.iter().count();
    assert_eq!(count, 1, "Registry should have one item");
}

#[test]
fn test_iter_provides_references() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    for env_ref in registry.iter() {
        use rustratify::Provider;
        assert_eq!(env_ref.name(), "local-pty", "Should iterate over environments");
    }
}

#[test]
fn test_iter_multiple_times() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    let count1 = registry.iter().count();
    let count2 = registry.iter().count();

    assert_eq!(count1, count2, "Multiple iterations should give same count");
    assert_eq!(count1, 1, "Should iterate over one environment");
}

// =============================================================================
// Length and Empty Tests
// =============================================================================

#[test]
fn test_len_empty() {
    let registry = create_empty_registry();
    assert_eq!(registry.len(), 0, "Empty registry should have length 0");
}

#[test]
fn test_len_after_register() {
    let mut registry = create_empty_registry();
    assert_eq!(registry.len(), 0, "Initial length should be 0");

    let env = create_test_environment();
    registry.register(env);

    assert_eq!(registry.len(), 1, "Length should be 1 after registration");
}

#[test]
fn test_is_empty() {
    let mut registry = create_empty_registry();
    assert!(registry.is_empty(), "New registry should be empty");

    let env = create_test_environment();
    registry.register(env);

    assert!(!registry.is_empty(), "Registry should not be empty after registration");
}

// =============================================================================
// Provider Integration Tests
// =============================================================================

#[test]
fn test_environment_provider_name() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    let retrieved = registry.get("local-pty").expect("Should find environment");

    use rustratify::Provider;
    assert_eq!(retrieved.name(), "local-pty", "Provider name should match");
}

#[test]
fn test_environment_as_any() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    let retrieved = registry.get("local-pty").expect("Should find environment");

    use rustratify::Provider;
    let any_ref = retrieved.as_any();
    assert!(
        any_ref.downcast_ref::<LocalPtyEnvironment>().is_some(),
        "Should be able to downcast to LocalPtyEnvironment"
    );
}

// =============================================================================
// Case Sensitivity Tests
// =============================================================================

#[test]
fn test_get_is_case_sensitive() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    let retrieved_correct = registry.get("local-pty");
    let retrieved_wrong_case = registry.get("Local-Pty");

    assert!(retrieved_correct.is_some(), "Should find with correct case");
    assert!(retrieved_wrong_case.is_none(), "Should not find with wrong case");
}

// =============================================================================
// Stress Tests
// =============================================================================

#[test]
fn test_register_same_environment_multiple_times() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();

    // Register same environment multiple times
    for _ in 0..10 {
        registry.register(env.clone());
    }

    // Should still have only one entry
    assert_eq!(registry.len(), 1, "Should have one environment");
}

#[test]
fn test_get_after_multiple_registrations() {
    let mut registry = create_empty_registry();

    // Register and re-register multiple times
    for _ in 0..5 {
        let env = create_test_environment();
        registry.register(env);
    }

    let retrieved = registry.get("local-pty");
    assert!(retrieved.is_some(), "Should still find environment");
}

// =============================================================================
// Thread Safety Tests (Arc behavior)
// =============================================================================

#[test]
fn test_arc_clone_behavior() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    let _env_clone = env.clone();

    registry.register(env);

    // Arc should be cloneable
    let retrieved = registry.get("local-pty").expect("Should find environment");
    let retrieved_clone = retrieved.clone();

    assert!(
        Arc::ptr_eq(&retrieved, &retrieved_clone),
        "Arc clones should point to same data"
    );
}

#[test]
fn test_multiple_gets_same_arc() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    // Get the same environment multiple times
    let envs: Vec<_> = (0..5).map(|_| registry.get("local-pty").unwrap()).collect();

    // All should point to the same Arc
    for i in 1..envs.len() {
        assert!(
            Arc::ptr_eq(&envs[0], &envs[i]),
            "All retrieved Arcs should point to same instance"
        );
    }
}

// =============================================================================
// Integration with ExecutionEnvironment Tests
// =============================================================================

#[test]
fn test_registry_stores_execution_environment() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    let retrieved = registry.get("local-pty").expect("Should find environment");

    // Should be able to use ExecutionEnvironment methods
    let config = retrieved.config();
    use terminal_common::EnvironmentConfig;
    match config {
        EnvironmentConfig::LocalPty(_) => {
            // Expected
        }
        _ => panic!("Config should be LocalPty variant"),
    }
}

#[test]
fn test_registry_iter_provides_execution_environments() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    for env_ref in registry.iter() {
        // Should be able to access ExecutionEnvironment trait methods
        let _config = env_ref.config();
        use rustratify::Provider;
        let _name = env_ref.name();
    }
}

// =============================================================================
// Edge Cases
// =============================================================================

#[test]
fn test_get_with_empty_string() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    let retrieved = registry.get("");
    assert!(retrieved.is_none(), "Should not find environment with empty string");
}

#[test]
fn test_get_with_whitespace() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    let retrieved = registry.get(" local-pty ");
    assert!(retrieved.is_none(), "Should not find environment with whitespace");
}

#[test]
fn test_registry_consistency() {
    let mut registry = create_empty_registry();
    let env = create_test_environment();
    registry.register(env);

    // Check that len(), is_empty(), iter().count(), and get() are all consistent
    assert_eq!(registry.len(), 1, "len() should be 1");
    assert!(!registry.is_empty(), "is_empty() should be false");
    assert_eq!(registry.iter().count(), 1, "iter().count() should be 1");
    assert!(registry.get("local-pty").is_some(), "get() should find environment");
}

// =============================================================================
// Documentation Examples
// =============================================================================

#[test]
fn test_basic_usage_example() {
    // Create a new registry
    let mut registry = EnvironmentRegistry::new();

    // Register an environment
    let local_pty = Arc::new(LocalPtyEnvironment::new());
    registry.register(local_pty);

    // Retrieve the environment
    let env = registry.get("local-pty");
    assert!(env.is_some(), "Should find registered environment");

    // Check registry state
    assert_eq!(registry.len(), 1);
    assert!(!registry.is_empty());
}

#[test]
fn test_default_registry_example() {
    // Use the default registry which includes LocalPty
    let registry = default_registry();

    // Verify it contains LocalPty
    let env = registry.get("local-pty");
    assert!(env.is_some(), "Default registry should have LocalPty");

    // Iterate over environments
    let mut count = 0;
    for _env in registry.iter() {
        count += 1;
    }
    assert_eq!(count, 1, "Should iterate over one environment");
}
