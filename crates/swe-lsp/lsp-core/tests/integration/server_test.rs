//! Integration tests for LspServiceImpl
//!
//! These tests verify the LSP service layer works correctly with document operations,
//! provider management, and proper error handling.

use lsp_api::LspService;
use lsp_common::{Position, ServerConfig};
use lsp_core::{LspServiceImpl, ProviderRegistry};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

/// Helper function to create a test file
fn create_test_file(path: &Path, content: &str) {
    fs::write(path, content).expect("Failed to write test file");
}

#[tokio::test]
async fn test_service_initialization() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    // Service should start with no active servers
    let servers = service.active_servers().await;
    assert!(servers.is_empty(), "New service should have no active servers");

    // Shutdown should succeed
    let result = service.shutdown().await;
    assert!(result.is_ok(), "Shutdown should succeed");
}

#[tokio::test]
async fn test_service_with_custom_registry() {
    let temp = TempDir::new().unwrap();

    // Create a custom registry
    let mut registry = ProviderRegistry::new();
    registry.register_config(
        ServerConfig::new("custom-server", "custom-cmd").with_extensions(vec!["custom"]),
    );

    let service = LspServiceImpl::with_registry(temp.path().to_path_buf(), registry);

    // Should only recognize custom extension
    assert!(
        service.is_available(Path::new("file.custom")),
        "Should support custom extension"
    );
    assert!(
        !service.is_available(Path::new("file.rs")),
        "Should not support rs without registration"
    );

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_service_file_availability() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    // Test supported file types
    assert!(
        service.is_available(Path::new("main.rs")),
        "Rust files should be available"
    );
    assert!(
        service.is_available(Path::new("script.py")),
        "Python files should be available"
    );
    assert!(
        service.is_available(Path::new("app.ts")),
        "TypeScript files should be available"
    );
    assert!(
        service.is_available(Path::new("main.go")),
        "Go files should be available"
    );

    // Test unsupported file types
    assert!(
        !service.is_available(Path::new("style.css")),
        "CSS files should not be available"
    );
    assert!(
        !service.is_available(Path::new("index.html")),
        "HTML files should not be available"
    );
    assert!(
        !service.is_available(Path::new("Makefile")),
        "Files without extension should not be available"
    );

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_document_open_close_lifecycle() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    let file_path = temp.path().join("test.txt");
    create_test_file(&file_path, "test content");

    // Open document
    let result = service
        .open_document(&file_path, "plaintext", "test content")
        .await;
    assert!(result.is_ok(), "Open document should succeed");

    // Close document
    let result = service.close_document(&file_path).await;
    assert!(result.is_ok(), "Close document should succeed");

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_document_update() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    let file_path = temp.path().join("test.rs");
    create_test_file(&file_path, "fn main() {}");

    // Open document
    service
        .open_document(&file_path, "rust", "fn main() {}")
        .await
        .unwrap();

    // Update document
    let result = service
        .update_document(&file_path, "fn main() {\n    println!(\"Hello\");\n}")
        .await;
    assert!(result.is_ok(), "Update document should succeed");

    // Close document
    service.close_document(&file_path).await.unwrap();
    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_completions_without_provider() {
    let temp = TempDir::new().unwrap();
    // Use empty registry to avoid provider initialization
    let service = LspServiceImpl::with_registry(temp.path().to_path_buf(), ProviderRegistry::new());

    let file_path = temp.path().join("test.rs");
    create_test_file(&file_path, "fn main() {}");

    // Should return empty completions without an error
    let result = service.completions(&file_path, Position::new(0, 3)).await;
    assert!(result.is_ok(), "Completions should not error");
    assert!(result.unwrap().is_empty(), "Should return empty completions");

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_hover_without_provider() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::with_registry(temp.path().to_path_buf(), ProviderRegistry::new());

    let file_path = temp.path().join("test.py");
    create_test_file(&file_path, "def hello():\n    pass");

    let result = service.hover(&file_path, Position::new(0, 4)).await;
    assert!(result.is_ok(), "Hover should not error");
    assert!(result.unwrap().is_none(), "Should return None");

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_goto_definition_without_provider() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::with_registry(temp.path().to_path_buf(), ProviderRegistry::new());

    let file_path = temp.path().join("test.ts");
    create_test_file(&file_path, "function test() {}");

    let result = service
        .goto_definition(&file_path, Position::new(0, 9))
        .await;
    assert!(result.is_ok(), "Goto definition should not error");
    assert!(
        result.unwrap().is_empty(),
        "Should return empty locations"
    );

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_find_references_without_provider() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::with_registry(temp.path().to_path_buf(), ProviderRegistry::new());

    let file_path = temp.path().join("main.go");
    create_test_file(&file_path, "package main\n\nfunc main() {}");

    let result = service
        .find_references(&file_path, Position::new(2, 5))
        .await;
    assert!(result.is_ok(), "Find references should not error");
    assert!(
        result.unwrap().is_empty(),
        "Should return empty references"
    );

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_document_symbols_without_provider() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::with_registry(temp.path().to_path_buf(), ProviderRegistry::new());

    let file_path = temp.path().join("test.c");
    create_test_file(&file_path, "int main() {\n    return 0;\n}");

    let result = service.document_symbols(&file_path).await;
    assert!(result.is_ok(), "Document symbols should not error");
    assert!(result.unwrap().is_empty(), "Should return empty symbols");

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_format_without_provider() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::with_registry(temp.path().to_path_buf(), ProviderRegistry::new());

    let file_path = temp.path().join("test.rs");
    create_test_file(&file_path, "fn main(){println!(\"hello\");}");

    let result = service.format(&file_path).await;
    assert!(result.is_ok(), "Format should not error");
    assert!(result.unwrap().is_empty(), "Should return empty edits");

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_diagnostics_without_provider() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    let file_path = temp.path().join("test.rs");
    create_test_file(&file_path, "fn main() {}");

    // Should return empty diagnostics (no error)
    let diags = service.diagnostics(&file_path).await;
    assert!(diags.is_empty(), "Should return empty diagnostics");

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_diagnostics_unsupported_file() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    let file_path = temp.path().join("test.json");
    create_test_file(&file_path, r#"{"key": "value"}"#);

    let diags = service.diagnostics(&file_path).await;
    assert!(diags.is_empty(), "Should return empty diagnostics");

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_operations_on_unsupported_file() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    let file_path = temp.path().join("config.yaml");
    create_test_file(&file_path, "key: value");

    // All operations should return Ok with empty results
    assert!(!service.is_available(&file_path));

    let completions = service.completions(&file_path, Position::new(0, 0)).await;
    assert!(completions.is_ok());
    assert!(completions.unwrap().is_empty());

    let hover = service.hover(&file_path, Position::new(0, 0)).await;
    assert!(hover.is_ok());
    assert!(hover.unwrap().is_none());

    let definitions = service
        .goto_definition(&file_path, Position::new(0, 0))
        .await;
    assert!(definitions.is_ok());
    assert!(definitions.unwrap().is_empty());

    let references = service.find_references(&file_path, Position::new(0, 0)).await;
    assert!(references.is_ok());
    assert!(references.unwrap().is_empty());

    let symbols = service.document_symbols(&file_path).await;
    assert!(symbols.is_ok());
    assert!(symbols.unwrap().is_empty());

    let edits = service.format(&file_path).await;
    assert!(edits.is_ok());
    assert!(edits.unwrap().is_empty());

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_multiple_file_types_support() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    // Create files of different supported types
    let rust_file = temp.path().join("main.rs");
    let python_file = temp.path().join("script.py");
    let typescript_file = temp.path().join("app.ts");
    let javascript_file = temp.path().join("app.js");
    let go_file = temp.path().join("main.go");
    let c_file = temp.path().join("main.c");
    let cpp_file = temp.path().join("main.cpp");

    create_test_file(&rust_file, "fn main() {}");
    create_test_file(&python_file, "def main(): pass");
    create_test_file(&typescript_file, "function main() {}");
    create_test_file(&javascript_file, "function main() {}");
    create_test_file(&go_file, "package main");
    create_test_file(&c_file, "int main() { return 0; }");
    create_test_file(&cpp_file, "int main() { return 0; }");

    // All should be recognized as available
    assert!(service.is_available(&rust_file));
    assert!(service.is_available(&python_file));
    assert!(service.is_available(&typescript_file));
    assert!(service.is_available(&javascript_file));
    assert!(service.is_available(&go_file));
    assert!(service.is_available(&c_file));
    assert!(service.is_available(&cpp_file));

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_concurrent_operations_on_same_file() {
    let temp = TempDir::new().unwrap();
    let service = std::sync::Arc::new(LspServiceImpl::with_registry(
        temp.path().to_path_buf(),
        ProviderRegistry::new(),
    ));

    let file_path = temp.path().join("test.rs");
    create_test_file(&file_path, "fn main() {}");

    // Spawn multiple concurrent operations
    let mut handles = Vec::new();

    for _ in 0..5 {
        let svc = service.clone();
        let path = file_path.clone();
        handles.push(tokio::spawn(async move {
            svc.completions(&path, Position::new(0, 0)).await
        }));
    }

    // All operations should complete successfully
    for handle in handles {
        let result = handle.await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_ok());
    }

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_concurrent_operations_different_files() {
    let temp = TempDir::new().unwrap();
    let service = std::sync::Arc::new(LspServiceImpl::with_registry(
        temp.path().to_path_buf(),
        ProviderRegistry::new(),
    ));

    // Create multiple files
    let files: Vec<_> = (0..5)
        .map(|i| {
            let path = temp.path().join(format!("file{}.rs", i));
            create_test_file(&path, &format!("fn func{}() {{}}", i));
            path
        })
        .collect();

    // Spawn concurrent operations on different files
    let mut handles = Vec::new();

    for file in files {
        let svc = service.clone();
        handles.push(tokio::spawn(async move {
            svc.hover(&file, Position::new(0, 0)).await
        }));
    }

    // All should complete successfully
    for handle in handles {
        let result = handle.await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_ok());
    }

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_operations_on_nonexistent_file() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    let nonexistent = temp.path().join("does_not_exist.rs");

    // Operations should not panic
    let result = service.completions(&nonexistent, Position::new(0, 0)).await;
    assert!(result.is_ok() || result.is_err());

    let result = service.hover(&nonexistent, Position::new(0, 0)).await;
    assert!(result.is_ok() || result.is_err());

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_operations_on_empty_file() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::with_registry(temp.path().to_path_buf(), ProviderRegistry::new());

    let file_path = temp.path().join("empty.py");
    create_test_file(&file_path, "");

    // Operations should succeed with empty results
    let completions = service.completions(&file_path, Position::new(0, 0)).await;
    assert!(completions.is_ok());

    let hover = service.hover(&file_path, Position::new(0, 0)).await;
    assert!(hover.is_ok());

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_position_out_of_bounds() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::with_registry(temp.path().to_path_buf(), ProviderRegistry::new());

    let file_path = temp.path().join("test.rs");
    create_test_file(&file_path, "fn main() {}");

    // Position beyond file bounds should not panic
    let result = service.completions(&file_path, Position::new(999, 999)).await;
    assert!(result.is_ok(), "Large position should not panic");

    let result = service.hover(&file_path, Position::new(1000, 1000)).await;
    assert!(result.is_ok(), "Large position should not panic");

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_document_lifecycle_full_workflow() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::with_registry(temp.path().to_path_buf(), ProviderRegistry::new());

    let file_path = temp.path().join("test.rs");
    create_test_file(&file_path, "fn main() {}");

    // Open document
    let result = service
        .open_document(&file_path, "rust", "fn main() {}")
        .await;
    assert!(result.is_ok());

    // Update document
    let result = service
        .update_document(&file_path, "fn main() {\n    let x = 42;\n}")
        .await;
    assert!(result.is_ok());

    // Perform operations
    let _ = service.completions(&file_path, Position::new(1, 8)).await;
    let _ = service.hover(&file_path, Position::new(1, 8)).await;
    let _ = service.diagnostics(&file_path).await;

    // Update again
    let result = service
        .update_document(&file_path, "fn main() {\n    let y = 24;\n}")
        .await;
    assert!(result.is_ok());

    // Close document
    let result = service.close_document(&file_path).await;
    assert!(result.is_ok());

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_multiple_documents_lifecycle() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    // Create multiple files
    let file1 = temp.path().join("file1.rs");
    let file2 = temp.path().join("file2.py");
    let file3 = temp.path().join("file3.ts");

    create_test_file(&file1, "fn main() {}");
    create_test_file(&file2, "def main(): pass");
    create_test_file(&file3, "function main() {}");

    // Open all documents
    service
        .open_document(&file1, "rust", "fn main() {}")
        .await
        .unwrap();
    service
        .open_document(&file2, "python", "def main(): pass")
        .await
        .unwrap();
    service
        .open_document(&file3, "typescript", "function main() {}")
        .await
        .unwrap();

    // Perform operations on all files
    let _ = service.diagnostics(&file1).await;
    let _ = service.diagnostics(&file2).await;
    let _ = service.diagnostics(&file3).await;

    // Close all documents
    service.close_document(&file1).await.unwrap();
    service.close_document(&file2).await.unwrap();
    service.close_document(&file3).await.unwrap();

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_active_servers_tracking() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    // Initially no active servers
    let servers = service.active_servers().await;
    assert!(servers.is_empty(), "Should have no active servers initially");

    // After shutdown, should still be empty
    service.shutdown().await.unwrap();
    let servers = service.active_servers().await;
    assert!(
        servers.is_empty(),
        "Should have no active servers after shutdown"
    );
}

#[tokio::test]
async fn test_shutdown_idempotency() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    // Multiple shutdowns should not error
    assert!(service.shutdown().await.is_ok());
    assert!(service.shutdown().await.is_ok());
    assert!(service.shutdown().await.is_ok());
}

#[tokio::test]
async fn test_stress_many_operations() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::with_registry(temp.path().to_path_buf(), ProviderRegistry::new());

    // Create multiple files and perform many operations
    for i in 0..20 {
        let file_path = temp.path().join(format!("file{}.rs", i));
        create_test_file(&file_path, &format!("fn func{}() {{}}", i));

        // Perform various operations
        let _ = service.completions(&file_path, Position::new(0, 0)).await;
        let _ = service.hover(&file_path, Position::new(0, 0)).await;
        let _ = service.diagnostics(&file_path).await;
        let _ = service.goto_definition(&file_path, Position::new(0, 0)).await;
        let _ = service.find_references(&file_path, Position::new(0, 0)).await;
        let _ = service.document_symbols(&file_path).await;
        let _ = service.format(&file_path).await;
    }

    service.shutdown().await.unwrap();
}

#[tokio::test]
async fn test_file_extensions_edge_cases() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    // Test various extension cases
    assert!(service.is_available(Path::new("test.rs")));
    assert!(service.is_available(Path::new("test.py")));
    assert!(service.is_available(Path::new("test.pyi")));
    assert!(service.is_available(Path::new("test.ts")));
    assert!(service.is_available(Path::new("test.tsx")));
    assert!(service.is_available(Path::new("test.js")));
    assert!(service.is_available(Path::new("test.jsx")));
    assert!(service.is_available(Path::new("test.go")));
    assert!(service.is_available(Path::new("test.c")));
    assert!(service.is_available(Path::new("test.h")));
    assert!(service.is_available(Path::new("test.cpp")));
    assert!(service.is_available(Path::new("test.cc")));
    assert!(service.is_available(Path::new("test.cxx")));
    assert!(service.is_available(Path::new("test.hpp")));

    // Files without extensions
    assert!(!service.is_available(Path::new("Makefile")));
    assert!(!service.is_available(Path::new("Dockerfile")));
    assert!(!service.is_available(Path::new("README")));

    service.shutdown().await.unwrap();
}
