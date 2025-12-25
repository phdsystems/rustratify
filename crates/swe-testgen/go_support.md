# Go Language Support for swe-testgen

This document describes the Go language support added to the swe-testgen project.

## Overview

The Go language support consists of:
1. **Go Parser** (`swe-testgen-core/src/parsers/go.rs`) - Parses Go source code using tree-sitter-go
2. **Go Test Template** (`swe-testgen-core/src/templates/go_test.rs`) - Generates Go testing package tests

## Features

### Parser Features (go.rs)

The Go parser extracts the following from Go source code:

#### Functions
- Regular functions: `func Name(params) returns`
- Exported vs unexported detection (capitalization)
- Multiple return values: `func Divide(a, b float64) (float64, error)`
- Variadic parameters: `func Sum(nums ...int) int`
- Test function filtering (skips TestXxx, BenchmarkXxx, ExampleXxx)

#### Structs and Interfaces
- Type declarations with struct/interface types
- Methods (with receiver types)
- Pointer receivers: `func (c *Calculator) Method()`
- Value receivers: `func (c Calculator) Method()`
- Method association with their struct types

#### Parameter Parsing
- Named parameters: `func Add(a int, b int)`
- Grouped parameters: `func Add(a, b int)`
- Type-only parameters (unnamed)
- Pointer types: `*Type`
- Slice types: `[]Type`
- Map types: `map[K]V`
- Channel types: `chan Type`
- Interface types
- Struct types

### Template Features (go_test.rs)

The Go test template generates standard Go testing package tests:

#### Test Structure
- Package naming: `package name_test`
- Import statements: `import "testing"`
- Test functions: `func TestXxx(t *testing.T)`
- Subtests: `t.Run("description", func(t *testing.T) { ... })`

#### Test Patterns
- **Basic tests**: Simple assertion-based tests
- **Table-driven tests**: Supports structured test data iteration
- **Setup/teardown**: Uses `t.Cleanup()` for cleanup operations
- **Error handling**: Proper error assertion patterns

#### Assertion Styles
- Auto-wrapped assertions: `result == expected` → `if !(result == expected) { t.Errorf(...) }`
- Custom assertions: `t.Error(err)`, `t.Fatalf(...)` (used as-is)
- Multiple assertions per test

#### Organization
- Tests grouped by target function
- Multiple subtests per test function
- Descriptive subtest names

## Usage

### Enabling Go Support

Add the `go` feature when building or testing:

```bash
# Build with Go support
cargo build --features go

# Test with Go support
cargo test --features go

# Build with all languages
cargo build --features all-languages
```

### Using the Parser

```rust
use swe_testgen_core::parsers::GoParser;
use swe_testgen_spi::LanguageParser;

let parser = GoParser::new();
let source = r#"
package main

func Add(a, b int) int {
    return a + b
}

type Calculator struct {
    value int
}

func (c *Calculator) Add(n int) {
    c.value += n
}
"#;

// Parse and extract
let tree = parser.parse(source)?;
let functions = parser.extract_functions(&tree);
let classes = parser.extract_classes(&tree);

println!("Found {} functions", functions.len());
println!("Found {} structs with methods", classes.len());
```

### Using the Template

```rust
use swe_testgen_core::templates::GoTestTemplate;
use swe_testgen_spi::{FrameworkTemplate, TestCase};

let template = GoTestTemplate::new();

let test_case = TestCase {
    name: "adds two numbers".to_string(),
    target: "Add".to_string(),
    setup: None,
    action: "result := Add(2, 3)".to_string(),
    assertions: vec!["result == 5".to_string()],
    teardown: None,
};

let test_code = template.render_test(&test_case);
println!("{}", test_code);
```

### Using MultiLanguageParser

```rust
use swe_testgen_core::parsers::MultiLanguageParser;

let parser = MultiLanguageParser::new();

// Parse Go code
let source = "package main\n\nfunc Hello() string { return \"Hello\" }";
let tree = parser.parse_with_language(source, "go")?;

// Or by file extension
let tree = parser.parse_with_extension(source, "go")?;

// Extract functions
let functions = parser.extract_functions_from_source(source, "go")?;
```

## Implementation Details

### File Locations

```
swe-testgen-core/
├── Cargo.toml                    # Added tree-sitter-go dependency and go feature
├── src/
│   ├── parsers/
│   │   ├── mod.rs               # Registered GoParser
│   │   └── go.rs                # Go parser implementation (NEW)
│   └── templates/
│       ├── mod.rs               # Registered GoTestTemplate
│       └── go_test.rs           # Go test template (NEW)
└── examples/
    ├── go_example.go            # Example Go code
    └── go_test_output.txt       # Example generated test

```

### Dependencies

Added to `Cargo.toml`:
```toml
[dependencies]
tree-sitter-go = { version = "0.20", optional = true }

[features]
go = ["tree-sitter", "tree-sitter-go"]
all-languages = ["typescript", "python", "rust", "java", "go"]
```

## Testing

### Test Coverage

The implementation includes comprehensive unit tests:

#### Parser Tests (7 tests)
- `test_parse_function` - Basic function parsing
- `test_parse_function_multiple_returns` - Multiple return values
- `test_parse_variadic_function` - Variadic parameters
- `test_parse_struct_with_methods` - Struct with methods
- `test_parse_interface` - Interface and implementation
- `test_unexported_function` - Exported vs unexported detection
- `test_skip_test_functions` - Test function filtering

#### Template Tests (11 tests)
- `test_framework_name` - Framework identifier
- `test_language` - Language identifier
- `test_to_test_fn_name` - Test function naming
- `test_to_subtest_name` - Subtest naming
- `test_to_test_module_name` - Module naming
- `test_render_simple_test` - Basic test rendering
- `test_render_test_with_setup_teardown` - Setup/cleanup
- `test_render_test_with_custom_assertion` - Custom assertions
- `test_render_suite` - Suite generation
- `test_render_suite_multiple_targets` - Multiple test functions
- `test_table_driven_pattern` - Table-driven tests

#### Integration Tests
- `test_go_parser_available` - Parser registration
- All tests pass with `--features go`
- All tests pass with `--features all-languages`

### Running Tests

```bash
# Run only Go tests
cargo test --features go --lib parsers::go
cargo test --features go --lib templates::go_test

# Run all tests with Go support
cargo test --features go --lib

# Run with all languages
cargo test --features all-languages --lib
```

## Example Output

See `examples/go_test_output.txt` for a complete example of generated test code.

## Go-Specific Patterns

### Variadic Parameters
```go
func Sum(nums ...int) int
```
Parsed as parameter with type annotation: `...int`

### Multiple Return Values
```go
func Divide(a, b float64) (float64, error)
```
Return type: `(float64, error)`

### Named Return Values
```go
func Process() (result int, err error)
```
Extracts both the types and maintains the structure.

### Methods with Receivers
```go
func (c *Calculator) Add(n int)  // pointer receiver
func (c Calculator) Value() int   // value receiver
```
Both are associated with the Calculator struct.

### Exported vs Unexported
```go
func PublicFunc()   // Exported (is_exported: true)
func privateFunc()  // Unexported (is_exported: false)
```
Detection based on first character capitalization.

## Limitations and Future Work

### Current Limitations
1. Does not parse embedded interface methods
2. Does not extract type aliases (type NewType OldType)
3. Does not parse generic type parameters (Go 1.18+)
4. Method ordering depends on source order

### Future Enhancements
- Support for Go generics (type parameters)
- Context extraction for better test generation
- Error wrapping pattern detection
- Interface satisfaction checking
- Package-level variable extraction
- Constant extraction

## Contributing

When adding Go-related features:
1. Add tests to the respective test module
2. Follow existing parser patterns (see python.rs, rust_lang.rs)
3. Follow existing template patterns (see pytest.rs, rust_test.rs)
4. Update this documentation
5. Ensure all tests pass with `--features go`

## References

- [Go Testing Package](https://pkg.go.dev/testing)
- [tree-sitter-go](https://github.com/tree-sitter/tree-sitter-go)
- [Go Code Review Comments](https://github.com/golang/go/wiki/CodeReviewComments)
- [Table-driven tests in Go](https://dave.cheney.net/2019/05/07/prefer-table-driven-tests)
