//! E2E tests for swe-testgen.
//!
//! These tests verify the complete workflow from source code parsing
//! through extraction and validation.
//!
//! Run with: cargo test -p swe-testgen-core --test e2e_tests

use swe_testgen_core::MultiLanguageParser;

const FIXTURES_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

fn read_fixture(filename: &str) -> String {
    let path = format!("{}/{}", FIXTURES_DIR, filename);
    std::fs::read_to_string(&path).expect(&format!("Failed to read fixture: {}", path))
}

// =============================================================================
// E2E: Parse → Extract → Validate roundtrip
// =============================================================================

#[test]
#[cfg(feature = "typescript")]
fn e2e_typescript_full_extraction_workflow() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.ts");

    // Step 1: Parse and extract functions
    let functions = parser
        .extract_functions_from_source(&source, "typescript")
        .expect("Failed to extract functions");

    assert!(!functions.is_empty(), "Should extract functions");

    // Step 2: Extract classes
    let classes = parser
        .extract_classes_from_source(&source, "typescript")
        .expect("Failed to extract classes");

    // Step 3: Verify extracted data is meaningful
    let add_fn = functions.iter().find(|f| f.name == "add");
    assert!(add_fn.is_some(), "Should find 'add' function");

    let add = add_fn.unwrap();
    assert!(!add.params.is_empty(), "Function should have parameters");

    // Step 4: Verify async functions are detected
    let async_fn = functions.iter().find(|f| f.is_async);
    assert!(async_fn.is_some(), "Should detect async function");

    // Step 5: Verify class extraction
    if !classes.is_empty() {
        let calc = classes.iter().find(|c| c.name == "Calculator");
        if let Some(calc) = calc {
            assert!(!calc.methods.is_empty(), "Class should have methods");
        }
    }

    println!(
        "E2E TypeScript: Extracted {} functions, {} classes",
        functions.len(),
        classes.len()
    );
}

#[test]
#[cfg(feature = "python")]
fn e2e_python_full_extraction_workflow() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.py");

    // Step 1: Extract functions
    let functions = parser
        .extract_functions_from_source(&source, "python")
        .expect("Failed to extract functions");

    assert!(!functions.is_empty(), "Should extract functions");

    // Step 2: Extract classes
    let classes = parser
        .extract_classes_from_source(&source, "python")
        .expect("Failed to extract classes");

    // Step 3: Verify function details
    let add_fn = functions.iter().find(|f| f.name == "add");
    assert!(add_fn.is_some(), "Should find 'add' function");

    // Step 4: Verify async detection
    let fetch_fn = functions.iter().find(|f| f.name == "fetch_data");
    if let Some(fetch) = fetch_fn {
        assert!(fetch.is_async, "fetch_data should be async");
    }

    println!(
        "E2E Python: Extracted {} functions, {} classes",
        functions.len(),
        classes.len()
    );
}

#[test]
#[cfg(feature = "go")]
fn e2e_go_full_extraction_workflow() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.go");

    // Step 1: Extract functions
    let functions = parser
        .extract_functions_from_source(&source, "go")
        .expect("Failed to extract functions");

    assert!(!functions.is_empty(), "Should extract functions");

    // Step 2: Extract structs as classes
    let classes = parser
        .extract_classes_from_source(&source, "go")
        .expect("Failed to extract structs");

    // Step 3: Verify Go-specific features
    let divide_fn = functions.iter().find(|f| f.name == "Divide");
    if let Some(divide) = divide_fn {
        // Go functions often return (result, error)
        assert!(
            divide.return_type.is_some(),
            "Divide should have return type"
        );
    }

    // Step 4: Verify struct methods
    if !classes.is_empty() {
        let calc = classes.iter().find(|c| c.name == "Calculator");
        if let Some(calc) = calc {
            assert!(!calc.methods.is_empty(), "Calculator struct should have methods");
        }
    }

    println!(
        "E2E Go: Extracted {} functions, {} structs",
        functions.len(),
        classes.len()
    );
}

#[test]
#[cfg(feature = "rust")]
fn e2e_rust_full_extraction_workflow() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.rs");

    // Step 1: Extract functions
    let functions = parser
        .extract_functions_from_source(&source, "rust")
        .expect("Failed to extract functions");

    assert!(!functions.is_empty(), "Should extract functions");

    // Step 2: Extract impl blocks as classes
    let classes = parser
        .extract_classes_from_source(&source, "rust")
        .expect("Failed to extract impl blocks");

    // Step 3: Verify function details
    let add_fn = functions.iter().find(|f| f.name == "add");
    assert!(add_fn.is_some(), "Should find 'add' function");

    // Step 4: Verify impl block extraction
    if !classes.is_empty() {
        let calc = classes.iter().find(|c| c.name == "Calculator");
        if let Some(calc) = calc {
            assert!(!calc.methods.is_empty(), "Impl should have methods");

            // Check for 'new' constructor
            let has_new = calc.methods.iter().any(|m| m.name == "new");
            assert!(has_new, "Calculator should have 'new' method");
        }
    }

    println!(
        "E2E Rust: Extracted {} functions, {} impl blocks",
        functions.len(),
        classes.len()
    );
}

#[test]
#[cfg(feature = "java")]
fn e2e_java_full_extraction_workflow() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.java");

    // Step 1: Extract classes (Java is class-centric)
    let classes = parser
        .extract_classes_from_source(&source, "java")
        .expect("Failed to extract classes");

    assert!(!classes.is_empty(), "Should extract classes");

    // Step 2: Verify class has methods
    let class_with_methods = classes.iter().find(|c| !c.methods.is_empty());
    assert!(
        class_with_methods.is_some(),
        "At least one class should have methods"
    );

    println!("E2E Java: Extracted {} classes", classes.len());
}

// =============================================================================
// E2E: Cross-language consistency
// =============================================================================

#[test]
#[cfg(all(feature = "typescript", feature = "python", feature = "rust"))]
fn e2e_cross_language_extraction_consistency() {
    let parser = MultiLanguageParser::new();

    // All sample files have an 'add' function
    let ts_funcs = parser
        .extract_functions_from_source(&read_fixture("sample.ts"), "typescript")
        .expect("TS parse failed");

    let py_funcs = parser
        .extract_functions_from_source(&read_fixture("sample.py"), "python")
        .expect("Python parse failed");

    let rs_funcs = parser
        .extract_functions_from_source(&read_fixture("sample.rs"), "rust")
        .expect("Rust parse failed");

    // All should find 'add'
    assert!(
        ts_funcs.iter().any(|f| f.name == "add"),
        "TypeScript should have 'add'"
    );
    assert!(
        py_funcs.iter().any(|f| f.name == "add"),
        "Python should have 'add'"
    );
    assert!(
        rs_funcs.iter().any(|f| f.name == "add"),
        "Rust should have 'add'"
    );

    // Verify params are extracted for each
    for funcs in [&ts_funcs, &py_funcs, &rs_funcs] {
        let add = funcs.iter().find(|f| f.name == "add").unwrap();
        assert!(
            add.params.len() >= 2,
            "add() should have at least 2 parameters"
        );
    }
}

// =============================================================================
// E2E: Error handling
// =============================================================================

#[test]
fn e2e_graceful_error_handling() {
    let parser = MultiLanguageParser::new();

    // Test unsupported language
    let result = parser.parse_with_language("code", "cobol");
    assert!(result.is_err(), "Should error on unsupported language");

    // Test empty input (should not error)
    #[cfg(feature = "typescript")]
    {
        let result = parser.extract_functions_from_source("", "typescript");
        assert!(result.is_ok(), "Empty input should not error");
        assert!(result.unwrap().is_empty(), "Empty input yields no functions");
    }
}

// =============================================================================
// E2E: Performance sanity check
// =============================================================================

#[test]
#[cfg(feature = "typescript")]
fn e2e_parse_performance_sanity() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.ts");

    let start = std::time::Instant::now();

    // Parse 100 times
    for _ in 0..100 {
        let _ = parser.extract_functions_from_source(&source, "typescript");
    }

    let elapsed = start.elapsed();

    // Should complete 100 parses in under 5 seconds
    assert!(
        elapsed.as_secs() < 5,
        "100 parses took {:?}, should be under 5s",
        elapsed
    );

    println!("E2E Performance: 100 parses in {:?}", elapsed);
}
