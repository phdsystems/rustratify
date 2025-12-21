# Versioning Guide

This document explains how Rustratify follows Semantic Versioning.

## Semantic Versioning (SemVer)

Rustratify uses `MAJOR.MINOR.PATCH` versioning:

### MAJOR Version (x.0.0)

Increment when making **breaking changes**:
- Removing public APIs
- Changing function signatures
- Renaming public types or methods
- Changing behavior in incompatible ways
- Removing or changing trait requirements

**Example**: Changing `Provider::process()` signature → `2.0.0`

### MINOR Version (0.x.0)

Increment when adding **new features** (backward compatible):
- Adding new public APIs
- Adding new modules or types
- Adding new traits (with default implementations)
- Adding optional features
- Deprecating (but not removing) functionality

**Example**: Adding Cache, DI, StateMachine modules → `0.2.0` ✅

### PATCH Version (0.0.x)

Increment for **bug fixes and minor improvements**:
- Fixing bugs without API changes
- Improving documentation
- Performance improvements (no API changes)
- Internal refactoring

**Example**: Fixing bug in `Registry::find()` → `0.1.1`

---

## Pre-1.0 Versions (0.x.y)

Before reaching 1.0.0:
- **MINOR** versions (0.x.0) can introduce breaking changes
- API is considered unstable
- Once API is stable and battle-tested → release **1.0.0**

---

## Cargo Compatibility

Cargo uses caret requirements by default:

```toml
[dependencies]
rustratify = "0.1"    # Allows: 0.1.x (0.1.0, 0.1.1, etc.)
rustratify = "0.2"    # Allows: 0.2.x (NOT 0.1.x or 0.3.x)
rustratify = "1.5"    # Allows: 1.5.x through 1.y.z (NOT 2.0.0)
```

For exact versions:
```toml
rustratify = "=0.2.0"  # Only 0.2.0, no updates
```

---

## Release Checklist

Before releasing a new version:

### For MAJOR releases:
- [ ] Document all breaking changes in CHANGELOG
- [ ] Update migration guide
- [ ] Notify users in advance
- [ ] Update examples to new API
- [ ] Run full test suite

### For MINOR releases:
- [ ] Document new features in CHANGELOG
- [ ] Add examples for new features
- [ ] Update README if needed
- [ ] Run full test suite
- [ ] Update documentation

### For PATCH releases:
- [ ] Document fixes in CHANGELOG
- [ ] Verify no API changes
- [ ] Run full test suite

---

## Current Version

**Current**: `0.1.0`  
**Next**: `0.2.0` (major framework expansion)

See [CHANGELOG.md](../CHANGELOG.md) for version history.

---

## References

- [Semantic Versioning Specification](https://semver.org/)
- [Cargo Book - SemVer Compatibility](https://doc.rust-lang.org/cargo/reference/semver.html)
