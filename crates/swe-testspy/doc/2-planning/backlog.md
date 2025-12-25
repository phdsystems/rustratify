# swe-testspy Backlog

## Completed

- [x] Core type definitions (TestType, MockViolation, MockPatternType)
- [x] Test file classification based on naming conventions
- [x] Mock pattern detection for Rust (mockall)
- [x] Mock pattern detection for TypeScript/JavaScript (bun:test, jest, vitest)
- [x] File scanner with gitignore support
- [x] Terminal reporter with colored output
- [x] JSON reporter
- [x] GitHub Actions annotation format
- [x] CLI with clap (scan, list, stats commands)
- [x] README documentation
- [x] SDLC documentation

## Future Enhancements

### Pattern Detection
- [ ] Support for Python mock patterns (unittest.mock, pytest-mock)
- [ ] Support for Go mock patterns (gomock, testify/mock)
- [ ] Comment-aware detection (skip patterns in comments)
- [ ] String-literal-aware detection (skip patterns in strings)

### Output
- [ ] SARIF output format for code scanning integration
- [ ] JUnit XML output for test reporting tools
- [ ] HTML report generation

### Configuration
- [ ] Configuration file support (.testspy.toml)
- [ ] Custom pattern definitions
- [ ] Per-file/directory ignore rules
- [ ] Severity levels (error, warning)

### IDE Integration
- [ ] VS Code extension
- [ ] Language server protocol (LSP) support
- [ ] Real-time violation highlighting

### Performance
- [ ] Parallel file scanning
- [ ] Incremental scanning (only changed files)
- [ ] Caching of scan results

### CI/CD
- [ ] Pre-commit hook installer
- [ ] GitHub Action marketplace package
- [ ] GitLab CI template
