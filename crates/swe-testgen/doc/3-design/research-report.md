# SWE TestGen - Research Report

> "From code to coverage, automatically"

## Executive Summary

This document presents research findings on tools and technologies for **SWE TestGen** - the AI-powered test generation engine in SWE Studio. The research covers three key areas:

1. **AST Parsing Libraries** - For understanding code structure
2. **Test Framework Templates** - For generating framework-specific test code
3. **Code Coverage Analysis** - For identifying untested code and measuring generation quality

## 1. AST Parsing Libraries

### Overview

Abstract Syntax Tree (AST) parsing is fundamental to understanding code structure before generating tests. The parser extracts functions, classes, methods, parameters, return types, and dependencies - all essential information for intelligent test generation.

### Evaluated Options

| Library | Language | Speed | Multi-Language | Best For |
|---------|----------|-------|----------------|----------|
| **tree-sitter** | Rust/C | Fast | 50+ languages | Multi-language IDE, incremental parsing |
| **SWC** | Rust | 20x faster than Babel | JS/TS only | Pure JS/TS projects |
| **Oxc** | Rust | Fastest | JS/TS only | Performance-critical JS/TS tooling |
| **TypeScript Compiler API** | TypeScript | Good | TS only | Full type information needed |
| **@babel/parser** | JavaScript | Moderate | JS/TS/JSX/Flow | Plugin ecosystem, ESTree compatible |
| **Acorn** | JavaScript | Fast | JS only | Lightweight, ESLint base |

### Detailed Analysis

#### tree-sitter

**Description:** Incremental parsing library that builds concrete syntax trees for source files. Used by GitHub, VS Code, Neovim, Zed, and many modern editors.

**Pros:**
- Supports 50+ programming languages with consistent API
- Incremental parsing - only re-parses changed portions
- Error-tolerant - produces valid AST even for incomplete/invalid code
- Rust-native - perfect for SWE Studio's backend
- Query language for pattern matching in ASTs
- Battle-tested in production editors

**Cons:**
- Produces Concrete Syntax Tree (CST), not pure AST
- Query language has learning curve
- Language grammars vary in quality/completeness

**Example Usage:**
```rust
use tree_sitter::{Parser, Language};

extern "C" { fn tree_sitter_typescript() -> Language; }

fn extract_functions(source: &str) -> Vec<FunctionInfo> {
    let mut parser = Parser::new();
    let language = unsafe { tree_sitter_typescript() };
    parser.set_language(language).unwrap();

    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();

    // Use tree-sitter queries to find all functions
    let query = Query::new(language, "(function_declaration name: (identifier) @name)").unwrap();
    // ... extract function information
}
```

#### SWC (Speedy Web Compiler)

**Description:** Super-fast TypeScript/JavaScript compiler written in Rust, adopted by Next.js, Remix, Parcel.

**Pros:**
- 20x faster than Babel
- Full TypeScript support with type information
- Active development, backed by Vercel
- Can transform code, not just parse

**Cons:**
- JavaScript/TypeScript only
- AST format is SWC-specific (not ESTree)
- Serialization overhead when crossing Rust/JS boundary

#### Oxc (Oxidation Compiler)

**Description:** Suite of high-performance JavaScript/TypeScript tools claiming fastest parser.

**Pros:**
- Fastest parser available
- Full TypeScript support
- Growing ecosystem (linter, formatter, transformer)

**Cons:**
- Newer, less battle-tested
- JS/TS only
- Smaller community

#### TypeScript Compiler API

**Description:** Official TypeScript parser with full type information.

**Pros:**
- Complete type information
- Official, always up-to-date with TS features
- Can resolve imports and analyze dependencies

**Cons:**
- TypeScript only
- Slower than Rust alternatives
- Heavy dependency

### Recommendation

**Primary: tree-sitter** - Best choice for SWE Studio due to:
- Multi-language support aligns with IDE use case
- Rust-native integration with existing backend
- Incremental parsing for real-time analysis
- Error tolerance crucial for incomplete code during development

**Secondary: SWC** - For cases requiring deep TypeScript type analysis

---

## 2. Test Framework Templates

### Overview

Generated tests must conform to specific framework conventions. A template system ensures generated code follows best practices for each framework.

### Supported Frameworks

#### JavaScript/TypeScript

##### Jest
```typescript
describe('ModuleName', () => {
  beforeEach(() => {
    // Setup
  });

  afterEach(() => {
    // Teardown
  });

  describe('functionName', () => {
    it('should return expected value for valid input', () => {
      const result = functionName(validInput);
      expect(result).toBe(expectedValue);
    });

    it('should throw error for invalid input', () => {
      expect(() => functionName(invalidInput)).toThrow(ExpectedError);
    });

    it('should handle edge case: empty input', () => {
      expect(functionName('')).toBe(defaultValue);
    });
  });
});
```

##### Vitest
```typescript
import { describe, it, expect, beforeEach } from 'vitest';

describe('ModuleName', () => {
  beforeEach(() => {
    // Setup
  });

  it('should handle normal case', () => {
    expect(fn(input)).toBe(expected);
  });

  it.each([
    [input1, expected1],
    [input2, expected2],
  ])('should return %s for input %s', (input, expected) => {
    expect(fn(input)).toBe(expected);
  });
});
```

##### Playwright (E2E)
```typescript
import { test, expect } from '@playwright/test';

test.describe('Feature Name', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/path');
  });

  test('user can complete primary action', async ({ page }) => {
    // Arrange
    await page.fill('[data-testid="input"]', 'value');

    // Act
    await page.click('[data-testid="submit"]');

    // Assert
    await expect(page.locator('.result')).toBeVisible();
    await expect(page.locator('.result')).toHaveText('Expected text');
  });

  test('handles error state gracefully', async ({ page }) => {
    await page.route('**/api/endpoint', route =>
      route.fulfill({ status: 500 })
    );

    await page.click('[data-testid="submit"]');
    await expect(page.locator('.error')).toBeVisible();
  });
});
```

#### Python

##### pytest
```python
import pytest
from module import function_name

class TestFunctionName:
    @pytest.fixture
    def setup_data(self):
        return {"key": "value"}

    def test_returns_expected_for_valid_input(self, setup_data):
        result = function_name(setup_data)
        assert result == expected_value

    def test_raises_error_for_invalid_input(self):
        with pytest.raises(ValueError):
            function_name(invalid_input)

    @pytest.mark.parametrize("input,expected", [
        ("input1", "expected1"),
        ("input2", "expected2"),
    ])
    def test_parametrized_cases(self, input, expected):
        assert function_name(input) == expected
```

#### Rust

##### Standard Rust Tests
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_returns_expected_value() {
        let result = function_name(valid_input);
        assert_eq!(result, expected_value);
    }

    #[test]
    #[should_panic(expected = "error message")]
    fn test_function_panics_on_invalid_input() {
        function_name(invalid_input);
    }

    #[test]
    fn test_edge_case_empty_input() {
        let result = function_name("");
        assert!(result.is_none());
    }
}
```

### Template System Design

```rust
pub enum TestFramework {
    Jest,
    Vitest,
    Playwright,
    Pytest,
    RustTest,
    Go,
}

pub struct TestTemplate {
    pub framework: TestFramework,
    pub imports: Vec<String>,
    pub setup_template: Option<String>,
    pub teardown_template: Option<String>,
    pub test_case_template: String,
    pub assertion_patterns: Vec<AssertionPattern>,
}

pub struct AssertionPattern {
    pub name: String,           // e.g., "equality", "throws", "contains"
    pub template: String,       // e.g., "expect({actual}).toBe({expected})"
    pub applicable_to: Vec<TestType>,
}
```

---

## 3. Code Coverage Analysis

### Overview

Code coverage tools help identify untested code, prioritize test generation targets, and validate the quality of generated tests.

### Evaluated Tools

| Tool | Type | Speed | Integration |
|------|------|-------|-------------|
| **c8** | V8 native | Fast (10% overhead) | Node.js, Istanbul format output |
| **V8 Coverage** | Native | Fastest | Direct V8 API |
| **Istanbul/nyc** | Instrumentation | Slow (300% overhead) | Most compatible |
| **Vitest Coverage** | V8 or Istanbul | Fast | Built-in, AST-remapped |

### Detailed Analysis

#### c8

**Description:** Node.js code coverage tool using V8's built-in coverage with Istanbul reporting.

**How it works:**
1. Sets `NODE_V8_COVERAGE` environment variable
2. V8 collects coverage during execution
3. c8 converts V8 format to Istanbul format
4. Generates reports (text, HTML, lcov, etc.)

**Pros:**
- No instrumentation overhead
- ~10% performance penalty (vs 300% for Istanbul)
- Outputs standard Istanbul format
- Works with any test runner

**Cons:**
- Node.js/V8 only
- Requires post-processing

**Usage:**
```bash
c8 npm test
c8 report --reporter=html
```

#### V8 Coverage (Native)

**Description:** Direct access to V8's coverage capabilities.

**Pros:**
- Fastest possible
- Fine-grained control
- Two modes: best-effort (minimal impact) and precise

**Cons:**
- Low-level API
- V8 environments only
- Requires custom tooling

#### Istanbul/nyc

**Description:** Industry-standard JavaScript coverage tool using source instrumentation.

**Pros:**
- Works everywhere (browsers, Node, etc.)
- Mature ecosystem
- Source-mapped coverage for transpiled code
- Rich reporting options

**Cons:**
- 300% performance overhead
- Requires instrumentation step
- Can alter code behavior in edge cases

### Coverage Metrics

| Metric | Description | Use Case |
|--------|-------------|----------|
| **Line Coverage** | % of executed lines | Basic coverage metric |
| **Branch Coverage** | % of executed branches (if/else) | Logic path coverage |
| **Function Coverage** | % of called functions | API surface coverage |
| **Statement Coverage** | % of executed statements | Fine-grained coverage |

### Integration for Test Generation

Coverage data helps the test generator by:

1. **Identifying Gaps:** Find functions/branches with 0% coverage
2. **Prioritizing Targets:** Focus on critical uncovered code
3. **Validating Generation:** Confirm generated tests increase coverage
4. **Feedback Loop:** Iteratively improve test quality

```typescript
interface CoverageGap {
  file: string;
  type: 'function' | 'branch' | 'line';
  location: { start: number; end: number };
  name?: string;
  importance: 'critical' | 'high' | 'medium' | 'low';
}

async function findCoverageGaps(coverageData: CoverageReport): Promise<CoverageGap[]> {
  const gaps: CoverageGap[] = [];

  for (const file of coverageData.files) {
    // Find uncovered functions
    for (const fn of file.functions) {
      if (fn.coverage === 0) {
        gaps.push({
          file: file.path,
          type: 'function',
          location: fn.location,
          name: fn.name,
          importance: calculateImportance(fn),
        });
      }
    }

    // Find uncovered branches
    for (const branch of file.branches) {
      if (branch.coverage === 0) {
        gaps.push({
          file: file.path,
          type: 'branch',
          location: branch.location,
          importance: 'medium',
        });
      }
    }
  }

  return gaps.sort((a, b) => importanceOrder[a.importance] - importanceOrder[b.importance]);
}
```

---

## 4. AI Test Generation Landscape

### Current Market Leaders

| Tool | Approach | Languages | Integration |
|------|----------|-----------|-------------|
| **EarlyAI** | AI-powered unit test generation | JS/TS/Python | IDE plugin |
| **Tusk** | PR-based test generation | Multiple | GitHub/GitLab |
| **testRigor** | Natural language test creation | Web apps | SaaS platform |
| **Codium AI** | Context-aware test suggestions | Multiple | IDE plugin |
| **EvoMaster** | Evolutionary algorithm API testing | REST/GraphQL | Standalone |

### Key Insights

1. **Context is crucial:** Best tools analyze surrounding code, dependencies, and usage patterns
2. **Self-healing:** Tests that auto-update when code changes reduce maintenance
3. **Framework awareness:** Generated tests must follow framework conventions
4. **Edge case detection:** AI excels at identifying boundary conditions
5. **Hybrid approach:** AI + AST analysis produces better results than either alone

---

## 5. Recommendations Summary

### Immediate Actions

1. **Integrate tree-sitter** into the Rust backend for multi-language AST parsing
2. **Create test template system** with pluggable framework support
3. **Add c8 integration** for JavaScript/TypeScript coverage analysis

### Architecture

See [architecture.md](./architecture.md) for the proposed test generation pipeline architecture.

### Decision Records

See [ADR-0001: AST Parser Selection](./adr/0001-ast-parser-selection.md) for the detailed decision record on choosing tree-sitter.

---

## References

- [AST Explorer](https://astexplorer.net/) - Interactive AST visualization
- [tree-sitter](https://tree-sitter.github.io/) - Official documentation
- [SWC](https://swc.rs/) - Speedy Web Compiler
- [V8 Code Coverage](https://v8.dev/blog/javascript-code-coverage) - V8 team blog
- [c8](https://github.com/bcoe/c8) - Native V8 coverage tool
- [Istanbul](https://istanbul.js.org/) - JavaScript coverage tooling
- [Vitest Coverage Guide](https://vitest.dev/guide/coverage) - Vitest documentation

---

## Document History

| Date | Version | Author | Changes |
|------|---------|--------|---------|
| 2025-12-16 | 1.0 | Development Team | Initial research report |
