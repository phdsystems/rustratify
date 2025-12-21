# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.0.0] - 2025-12-21

### Breaking Changes

- **Module reorganization**: Removed `common` module
  - `rustratify::common::Config` → `rustratify::Config`
  - `rustratify::common::error::*` → `rustratify::*`
- All types now re-exported from root for cleaner imports

### Added

**Phase 1 - Core Infrastructure:**
- Validation framework with fluent builders (`Validator`, `StringValidationBuilder`, `NumericValidationBuilder`)
- Middleware pipeline pattern (`Middleware`, `Pipeline`)
- Built-in middleware (`LoggingMiddleware`, `TimingMiddleware`, `MetricsMiddleware`)
- Observability layer:
  - Metrics (`Counter`, `Gauge`, `InMemoryMetrics`)
  - Structured logging (`Logger`, `TracingLogger`)
  - Distributed tracing (`Span`, `TraceContext`)

**Phase 2 - Provider Extensions:**
- `AsyncProvider` trait for I/O-bound operations
- `ProviderLifecycle` with init/shutdown/health hooks

**Phase 3 - Developer Experience:**
- `MockProvider` with call tracking for testing
- `TestRegistryBuilder` for easy test setup
- Test fixtures and utilities

**Phase 4 - Infrastructure Abstractions:**
- Caching with TTL support (`Cache`, `InMemoryCache`)
- Dependency injection (`Container`, `Injectable`)
- State machines (`StateMachine` with transitions and guards)

**Phase 5 - Advanced Infrastructure:**
- Database abstraction (`Database`, `Transaction`, `Repository` traits)
- HTTP client (`HttpClient`, `Request`, `Response`)
- Messaging (`Publisher`, `Subscriber`, `InMemoryBus`)

### Changed

- Reorganized codebase to SEA (Stratified Encapsulation Architecture)
- Moved provider types to `spi/` module
- Enhanced type safety across all modules

### Dependencies

- Added `serde` and `serde_json` for serialization
- Added `uuid` for tracing support
- Added `tracing-subscriber` for logging

### Migration

See [MIGRATION.md](./docs/6-deployment/MIGRATION.md) for upgrade guide from v0.1.0.

---

## [0.1.0] - 2025-12-15

### Added

- Initial release
- Basic provider registry pattern
- Configuration management
- Event streaming
- Core error types

[2.0.0]: https://github.com/your-username/rustratify/compare/v0.1.0...v2.0.0
[0.1.0]: https://github.com/your-username/rustratify/releases/tag/v0.1.0
