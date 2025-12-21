# Release Management Guide

This document outlines the process for releasing new versions of Rustratify.

## Release Types

### Patch Release (0.x.Y)
**When**: Bug fixes, documentation updates, minor improvements  
**Frequency**: As needed  
**Examples**: 0.2.1, 0.2.2

### Minor Release (0.X.0)
**When**: New features, backward-compatible changes  
**Frequency**: Every 2-4 weeks for active development  
**Examples**: 0.2.0, 0.3.0

### Major Release (X.0.0)
**When**: Breaking changes, major API redesigns  
**Frequency**: Infrequent, well-planned  
**Examples**: 1.0.0, 2.0.0

---

## Release Process

### 1. Pre-Release Preparation

#### Update Version Number
```bash
# Edit Cargo.toml
version = "0.2.0"
```

#### Update CHANGELOG.md
```markdown
## [0.2.0] - 2025-12-21

### Added
- Validation framework with fluent builders
- Middleware pipeline pattern
- Caching with TTL support
- (list all new features)

### Changed
- (list any changes to existing features)

### Fixed
- (list bug fixes)

### Deprecated
- (list deprecations)
```

#### Run Full Test Suite
```bash
cargo test --all-features
cargo test --no-default-features
cargo clippy -- -D warnings
cargo fmt --check
```

#### Update Documentation
```bash
cargo doc --no-deps --open
# Review generated docs
```

#### Check Examples
```bash
cargo check --examples
cargo run --example basic_usage
```

---

### 2. Create Release Commit

```bash
# Stage changes
git add Cargo.toml CHANGELOG.md

# Commit with conventional commit message
git commit -m "chore(release): prepare v0.2.0"
```

---

### 3. Tag the Release

```bash
# Create annotated tag
git tag -a v0.2.0 -m "Release v0.2.0

Major framework expansion with 15 new features:
- Validation framework
- Middleware pattern
- Observability layer
- Caching, DI, state machines
- Database, HTTP, messaging abstractions"

# Verify tag
git tag -l -n9 v0.2.0
```

---

### 4. Publish to crates.io

#### Dry Run First
```bash
cargo publish --dry-run
```

#### Publish
```bash
cargo publish
```

> **Note**: You need a crates.io account and API token.  
> Set token: `cargo login <your-token>`

---

### 5. Push to GitHub

```bash
# Push commits
git push origin master

# Push tags
git push origin v0.2.0

# Or push all tags
git push --tags
```

---

### 6. Create GitHub Release

1. Go to `https://github.com/your-username/rustratify/releases/new`
2. Select the tag: `v0.2.0`
3. Release title: `v0.2.0 - Major Framework Expansion`
4. Description: Copy from CHANGELOG.md
5. Click "Publish release"

---

## Automation (Optional)

### Using GitHub Actions

Create `.github/workflows/release.yml`:

```yaml
name: Release

on:
  push:
    tags:
      - 'v*'

jobs:
  release:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          
      - name: Run tests
        run: cargo test --all-features
        
      - name: Publish to crates.io
        run: cargo publish --token ${{ secrets.CARGO_TOKEN }}
        
      - name: Create GitHub Release
        uses: softprops/action-gh-release@v1
        with:
          body_path: CHANGELOG.md
```

---

## Rollback Procedure

If a release has critical issues:

### Yank from crates.io
```bash
cargo yank --vers 0.2.0
```

### Publish Fixed Version
```bash
# Fix the issue
# Update version to 0.2.1
cargo publish
```

> **Never delete tags or releases** - use yanking and patch versions instead.

---

## Pre-Release Versions

For testing before official release:

```toml
# In Cargo.toml
version = "0.2.0-rc.1"  # Release candidate
version = "0.2.0-beta.1" # Beta
version = "0.2.0-alpha.1" # Alpha
```

Publish as pre-release:
```bash
cargo publish
```

---

## Release Checklist

Before each release:

- [ ] Update version in `Cargo.toml`
- [ ] Update `CHANGELOG.md`
- [ ] Run full test suite
- [ ] Update documentation
- [ ] Check examples compile
- [ ] Run `cargo publish --dry-run`
- [ ] Commit with "chore(release): prepare vX.Y.Z"
- [ ] Create annotated git tag
- [ ] Publish to crates.io
- [ ] Push commits and tags
- [ ] Create GitHub release
- [ ] Announce on relevant channels (Reddit, Discord, etc.)

---

## Versioning Strategy

**Current Phase**: Pre-1.0 (0.x.y)
- Breaking changes allowed in MINOR versions
- Move fast, iterate quickly
- Gather user feedback

**After 1.0.0**:
- Strict SemVer compliance
- Breaking changes only in MAJOR versions
- Stability is priority

---

## Communication

### Release Announcement Template

```markdown
# Rustratify v0.2.0 Released! 🎉

We're excited to announce Rustratify v0.2.0, a major framework expansion!

## New Features
- ✨ Validation framework with fluent builders
- ✨ Middleware pipeline pattern
- ✨ Observability layer (metrics, logging, tracing)
- ✨ Caching with TTL support
- ✨ And 11 more features!

## Install
cargo add rustratify@0.2

## Documentation
https://docs.rs/rustratify/0.2.0

## Changelog
[Full changelog](https://github.com/your-username/rustratify/blob/master/CHANGELOG.md)

Feedback welcome!
```

---

## Support Policy

- **Latest version**: Full support, new features
- **Previous MINOR**: Security fixes only (6 months)
- **Older versions**: No support

---

## References

- [Cargo Publishing Guide](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [Semantic Versioning](https://semver.org/)
- [Keep a Changelog](https://keepachangelog.com/)
- [Conventional Commits](https://www.conventionalcommits.org/)
