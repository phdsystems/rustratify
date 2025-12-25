# Code Review Process

This document defines the code review process for swe-testgen, with emphasis on parser correctness and AI integration patterns.

## Review Checklist

### 1. Parser Implementation

#### Tree-sitter Usage

**Checklist:**
- [ ] Parser initialized with correct language
- [ ] Queries use correct node types for language
- [ ] Handle parse errors gracefully
- [ ] Release tree resources after use

**Good Pattern:**
```rust
fn parse(&self, source: &str, language: &str) -> Result<Tree, ParseError> {
    let lang = self.get_language(language)?;
    let mut parser = Parser::new();
    parser.set_language(lang)?;

    parser.parse(source, None)
        .ok_or(ParseError::Failed)
}
```

#### Query Correctness

**Checklist:**
- [ ] Queries tested against sample files
- [ ] Node types match language grammar
- [ ] Captures named appropriately
- [ ] Handle missing optional nodes

### 2. Code Analysis

#### Testable Unit Extraction

**Checklist:**
- [ ] Public functions identified
- [ ] Class methods extracted with context
- [ ] Dependencies tracked
- [ ] Edge cases documented

#### Coverage Gap Detection

**Checklist:**
- [ ] Coverage data parsed correctly
- [ ] Uncovered lines mapped to functions
- [ ] Priority calculation is deterministic
- [ ] Handle missing coverage gracefully

### 3. Test Generation

#### AI Prompt Construction

**Checklist:**
- [ ] Prompts include sufficient context
- [ ] Function signatures included
- [ ] Dependencies listed
- [ ] Expected behavior described

#### Output Validation

**Checklist:**
- [ ] Generated code is syntactically valid
- [ ] Test names follow conventions
- [ ] Assertions are meaningful
- [ ] Edge cases covered

### 4. Error Handling

**Checklist:**
- [ ] Use `TestGenError` enum
- [ ] Errors include context
- [ ] Partial success handled
- [ ] User-friendly messages

### 5. Feature Flags

**Checklist:**
- [ ] Language features properly gated
- [ ] No compile errors with any feature combination
- [ ] Default features documented
- [ ] Optional dependencies correct

## Common Issues

| Issue | Detection | Prevention |
|-------|-----------|------------|
| Wrong node type | Test with sample files | Test each language |
| Memory leak in parser | Valgrind/ASAN | Use RAII patterns |
| Invalid generated syntax | Syntax validation | Parse generated code |
| Missing edge cases | Code review | Require edge case tests |

## Pre-Review Self-Check

Before submitting PR:

1. [ ] Run `cargo clippy -p swe-testgen-core`
2. [ ] Run `cargo test -p swe-testgen-core`
3. [ ] Test with `--features all-languages`
4. [ ] Verify generated tests compile
5. [ ] Check parser against sample files

## Language-Specific Reviews

### TypeScript/JavaScript
- Check for ESM vs CommonJS handling
- Verify type annotation extraction
- Test async function detection

### Python
- Check decorator handling
- Verify class method extraction
- Test docstring parsing

### Rust
- Check trait implementation detection
- Verify generic type handling
- Test macro-annotated functions

### Go
- Check interface detection
- Verify method receiver extraction
- Test embedded struct handling
