# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed
- **BREAKING INTERNAL**: Restructured codebase into proper SEA 5-layer architecture
  - `common/` (L1): Error types and config trait definitions
  - `spi/` (L2): Provider trait (external extension point)
  - `api/` (L3): API trait contracts (trait definitions only)
  - `core/` (L4): ALL implementations (Registry, DefaultConfig, streams)
  - `lib.rs` (L5): Facade re-exports
- **Public API unchanged**: No breaking changes for consumers
- Moved stream utilities from `api/` to `core/` (concrete implementations belong in Core)
- Updated `doc/architecture.md` to reflect actual implementation

### Added
- None

### Fixed
- None

### Security
- None

## [0.1.0] - 2024-12-21

### Added
- Initial release with SEA framework primitives
- `Provider` trait for extension points
- `Registry` for provider management with type safety
- Async `EventStream` utilities for event-driven APIs
- Configuration system with `Config`, `FileConfig`, `MergeableConfig` traits
- Comprehensive error types (`ProviderError`, `RegistryError`, `RustratifyError`)
- Complete SEA module example in `examples/sea_module.rs`
- Integration tests covering all major features
- Documentation in README.md and doc/architecture.md
