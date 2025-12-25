# swe-testspy Architecture

## Overview

swe-testspy is designed as a modular, single-pass scanner that classifies test files and detects mock patterns in a single directory traversal.

## Module Structure

```
swe-testspy/
├── src/
│   ├── lib.rs        # Public API exports
│   ├── main.rs       # CLI entry point
│   ├── types.rs      # Core data structures
│   ├── classifier.rs # Test file classification
│   ├── detector.rs   # Mock pattern detection
│   ├── scanner.rs    # File walking orchestration
│   └── reporter.rs   # Output formatting
└── tests/
    └── detection_test.rs
```

## Data Flow

```
Directory Path
     │
     ▼
┌─────────────────┐
│    Scanner      │  ← Uses `ignore` crate for gitignore support
└─────────────────┘
     │
     ▼ For each file
┌─────────────────┐
│  is_test_file() │  ← Check file extension and naming patterns
└─────────────────┘
     │ yes
     ▼
┌─────────────────┐
│ classify_test() │  ← Determine TestType from path/name
└─────────────────┘
     │
     ▼ If mocks prohibited
┌─────────────────┐
│ MockDetector    │  ← Regex-based pattern matching
└─────────────────┘
     │
     ▼
┌─────────────────┐
│   ScanResult    │  ← Accumulated violations + file counts
└─────────────────┘
     │
     ▼
┌─────────────────┐
│   Reporter      │  ← Format output (terminal/JSON/GitHub)
└─────────────────┘
```

## Key Types

### TestType
Enum representing the test category:
- `Unit` - Mocks allowed
- `Integration` - Mocks prohibited
- `E2e` - Mocks allowed (fixtures)
- `Contract` - Mocks prohibited
- `Unknown` - Mocks allowed (conservative)

### MockPatternType
Enum for the type of mock pattern detected:
- `Import` - Mock library imports
- `MacroInvocation` - mock! or jest.mock()
- `Instantiation` - MockService::new()
- `ExpectCall` - .expect_*() methods

### MockViolation
Full violation record with:
- File path
- Line and column number
- Pattern type
- Code snippet
- Human-readable message

### ScanResult
Aggregated result containing:
- Root path scanned
- List of violations
- File counts by test type

## Pattern Detection Strategy

The detector uses compiled regex patterns for each mock type. This approach was chosen over AST-based detection for:
1. **Simplicity** - No parser dependencies per language
2. **Speed** - Regex is fast enough for this use case
3. **Accuracy** - Mock patterns have distinctive syntax

### Limitations
- May match patterns in comments or strings
- Cannot detect dynamic mock construction
- Limited to known mock library patterns

## Extension Points

### Adding New Patterns
1. Add regex to `MockDetector::new()`
2. Add detection logic in `detect_rust()` or `detect_typescript()`
3. Add tests in `detector.rs`

### Adding New Languages
1. Add variant to `Language` enum in `types.rs`
2. Add extension mapping in `Language::from_extension()`
3. Add detection method in `detector.rs`
4. Update classification logic if needed

### Adding Output Formats
1. Add variant to `OutputFormat` enum
2. Implement reporter function in `reporter.rs`
3. Wire up in main CLI match
