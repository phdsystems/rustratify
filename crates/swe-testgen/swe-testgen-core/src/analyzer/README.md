# Coverage Analyzer

The `CoverageAnalyzer` component provides comprehensive coverage analysis functionality for identifying gaps in test coverage and prioritizing test generation.

## Features

- **Multi-format Support**: Load coverage data from LCOV, c8/V8 JSON, and Istanbul JSON formats
- **Gap Detection**: Identify uncovered lines, branches, and functions
- **Priority Calculation**: Automatically prioritize coverage gaps based on multiple factors
- **Coverage Estimation**: Estimate coverage improvement from new tests

## Supported Coverage Formats

### 1. LCOV Format (.info files)

The LCOV format is widely used by tools like Jest, c8, and nyc.

```
TN:
SF:/path/to/file.js
FN:1,myFunction
FNDA:5,myFunction
DA:1,5
DA:2,0
end_of_record
```

### 2. Istanbul JSON Format (coverage-final.json)

Used by Istanbul and nyc for storing coverage data.

```json
{
  "/path/to/file.js": {
    "s": { "1": 5, "2": 0 },
    "b": { "0": 1, "1": 0 },
    "f": {
      "myFunction": { "line": 1, "hitCount": 5 }
    }
  }
}
```

### 3. V8/c8 JSON Format

Native V8 coverage format used by c8 and Chrome DevTools.

```json
{
  "result": [
    {
      "url": "file:///path/to/file.js",
      "functions": [
        {
          "functionName": "myFunction",
          "ranges": [
            { "startOffset": 1, "endOffset": 10, "count": 5 }
          ],
          "isBlockCoverage": true
        }
      ]
    }
  ]
}
```

## Usage Example

```rust
use std::path::Path;
use swe_testgen_core::analyzers::{CoverageAnalyzer, GapType};
use swe_testgen_spi::TestCase;

// Create analyzer
let analyzer = CoverageAnalyzer::new();

// Load coverage data (auto-detects format)
let report = analyzer.load_coverage(Path::new("coverage/lcov.info"))?;

// Find coverage gaps
let gaps = analyzer.find_gaps(&report);
println!("Found {} coverage gaps", gaps.len());

// Calculate priorities
let prioritized = analyzer.calculate_priority(&gaps);
for gap in prioritized.iter().take(5) {
    println!(
        "Priority {:.1}: {} at {}:{}-{}",
        gap.priority_score,
        gap.gap.context,
        gap.gap.file_path,
        gap.gap.start_line,
        gap.gap.end_line
    );
}

// Estimate coverage after generating tests
let new_tests = vec![
    TestCase {
        name: "test_uncovered_function".to_string(),
        target: "uncoveredFunc".to_string(),
        setup: None,
        action: "uncoveredFunc()".to_string(),
        assertions: vec!["expect(result).toBeDefined()".to_string()],
        teardown: None,
    }
];

let estimated = analyzer.estimate_coverage(&report, &new_tests);
println!("Estimated coverage after tests: {:.1}%", estimated);
```

## Priority Scoring

The `CoverageAnalyzer` calculates priority scores for coverage gaps based on:

1. **Gap Type** (base score):
   - Functions: 10 points (highest priority)
   - Branches: 7 points (important for edge cases)
   - Lines: 5 points (baseline)

2. **Gap Size**: +1 to +10 points based on number of lines

3. **Complexity Indicators**:
   - Error handling: +5 points
   - Async code: +3 points

### Example Priority Scores

- Uncovered error handling function: ~15-20 points
- Uncovered async branch: ~10-12 points
- Uncovered regular function: ~10-11 points
- Small uncovered line range: ~5-8 points

## API Reference

### CoverageAnalyzer

Main analyzer struct for coverage operations.

#### Methods

- `new() -> Self`: Create a new analyzer instance
- `load_coverage(&self, path: &Path) -> Result<CoverageReport, CoverageError>`: Load coverage from file
- `find_gaps(&self, report: &CoverageReport) -> Vec<CoverageGap>`: Find all coverage gaps
- `calculate_priority(&self, gaps: &[CoverageGap]) -> Vec<PrioritizedGap>`: Calculate priorities
- `estimate_coverage(&self, existing: &CoverageReport, new_tests: &[TestCase]) -> f64`: Estimate coverage

### Data Types

#### CoverageReport

Contains coverage data for all files.

```rust
pub struct CoverageReport {
    pub files: HashMap<String, FileCoverage>,
}
```

#### FileCoverage

Coverage data for a single file.

```rust
pub struct FileCoverage {
    pub lines: HashMap<usize, usize>,      // line -> hit count
    pub branches: HashMap<String, usize>,   // branch_id -> hit count
    pub functions: HashMap<String, FunctionCoverage>,
}
```

#### CoverageGap

Represents an uncovered code region.

```rust
pub struct CoverageGap {
    pub file_path: String,
    pub gap_type: GapType,
    pub start_line: usize,
    pub end_line: usize,
    pub context: String,
}
```

#### PrioritizedGap

A coverage gap with priority information.

```rust
pub struct PrioritizedGap {
    pub gap: CoverageGap,
    pub priority_score: f64,
    pub reason: String,
}
```

#### GapType

Type of coverage gap.

```rust
pub enum GapType {
    Line,
    Branch,
    Function,
}
```

## Integration

The CoverageAnalyzer is designed to integrate seamlessly with the test generation pipeline:

1. **Input**: Coverage reports from test runs
2. **Analysis**: Identify and prioritize gaps
3. **Generation**: Focus test generation on high-priority gaps
4. **Estimation**: Predict coverage improvement

## Testing

The module includes comprehensive unit tests covering:

- LCOV format parsing
- Istanbul JSON parsing
- V8 JSON parsing
- Gap detection
- Priority calculation
- Coverage estimation
- Edge cases and error handling

Run tests with:

```bash
cargo test --lib analyzers::coverage_analyzer
```

## Error Handling

The analyzer uses `CoverageError` for error handling:

```rust
pub enum CoverageError {
    IoError(std::io::Error),
    ParseError(String),
    UnsupportedFormat(String),
    InvalidData(String),
}
```

All errors implement the `Error` trait and can be propagated using `?`.
