# CodeGuard Overview

## Purpose

CodeGuard is a file change detection and import reference tracking system designed to prevent broken imports when refactoring code in SWE Studio.

## Problem Statement

When developers rename, move, or delete files, they often forget to update all the files that import or reference the changed file. This leads to:

- Build failures due to broken imports
- Runtime errors from missing modules
- Lost time debugging import issues
- Orphaned test files when source files move

## Solution

CodeGuard provides two layers of protection:

### 1. Pre-Operation Confirmation

Before any rename, move, or delete operation in ProjectExplorer:
- Analyze all files that reference the target file
- Show a confirmation dialog listing affected files
- Offer to automatically update import paths
- Warn about associated test files

### 2. External Change Detection

For changes made outside SWE Studio (terminal, git, other editors):
- Watch file system for changes in real-time
- Detect renames, moves, and deletes
- Show toast notifications for potential issues
- Add entries to Problems panel for broken imports
- Offer "Fix imports" action

## Goals

1. **Prevent broken imports** - Catch issues before they cause problems
2. **Reduce friction** - Don't slow down normal file operations
3. **Multi-language support** - Work with all common languages
4. **Non-intrusive** - Warnings, not blocks; user decides
5. **Fast analysis** - Sub-second response for typical projects

## Non-Goals

1. **AST-level accuracy** - Using regex, not full parsing (tradeoff for speed)
2. **Automatic refactoring** - User must confirm changes
3. **Cross-repository** - Only watches single project at a time
4. **Semantic analysis** - No type checking or dead code detection

## Scope

### In Scope

- Import statement detection (static imports)
- Test file association mapping
- File system watching with debouncing
- Import path transformation
- Multi-language pattern support

### Out of Scope

- Dynamic imports with variables (`import(pathVar)`)
- Side-effect only imports analysis
- Circular dependency detection
- Package.json/Cargo.toml dependency tracking
- Monorepo cross-package references

## Success Metrics

1. **Detection Rate**: >95% of static imports caught
2. **False Positive Rate**: <5% incorrect detections
3. **Performance**: <500ms analysis for projects under 10K files
4. **User Acceptance**: Users proceed with confirmation >80% of time
