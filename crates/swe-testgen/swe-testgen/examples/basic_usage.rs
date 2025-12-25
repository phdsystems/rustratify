//! Basic usage example for SWE TestGen
//!
//! This example demonstrates how to use the public facade API.

use swe_testgen::{TestGen, TestType};

#[tokio::main]
async fn main() -> Result<(), swe_testgen::TestGenError> {
    println!("SWE TestGen - From code to coverage, automatically\n");

    // Example 1: Simple generation (default settings)
    println!("Example 1: Simple generation");
    println!("-----------------------------");
    match TestGen::generate("src/lib.rs").await {
        Ok(response) => {
            println!("Success: {}", response.summary);
            println!("Generated {} tests in {}ms", response.tests.len(), response.duration_ms);
        }
        Err(e) => println!("Error: {}", e),
    }
    println!();

    // Example 2: Using builder pattern with custom configuration
    println!("Example 2: Builder pattern with configuration");
    println!("---------------------------------------------");
    match TestGen::builder("src/lib.rs")
        .test_type(TestType::Unit)
        .coverage_target(90)
        .include_edge_cases(true)
        .generate()
        .await
    {
        Ok(response) => {
            println!("Success: {}", response.summary);
            println!("Generated {} tests", response.tests.len());
            println!("Estimated coverage: {:.1}%", response.estimated_coverage);

            for test in response.tests {
                println!("\nTest: {}", test.name);
                println!("  Target: {}", test.target);
                println!("  Edge case: {}", test.is_edge_case);
            }
        }
        Err(e) => println!("Error: {}", e),
    }
    println!();

    // Example 3: List supported languages
    println!("Example 3: Supported languages");
    println!("------------------------------");
    let languages = TestGen::supported_languages();
    if languages.is_empty() {
        println!("No languages currently registered (parsers not yet implemented)");
    } else {
        for lang in languages {
            println!("  - {}", lang);
        }
    }

    Ok(())
}
