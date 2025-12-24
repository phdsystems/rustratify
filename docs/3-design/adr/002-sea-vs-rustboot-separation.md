# ADR-002: SEA Specializations vs Rustboot Utilities Separation

## Status

Accepted

## Context

As Rustratify has evolved, we've built multiple types of code:
- Domain-specific services (swe-llm, swe-docscan, swe-terminal)
- Foundational utilities (serialization, parsing, file I/O, caching)
- Framework primitives (Registry, Provider trait, streams)

Without clear guidance, there's ambiguity about where new code should live. This led to the initial creation of a "file-processor" SEA specialization that was actually just foundational utilities for file format handling - a misplacement that violated architectural principles.

**The core question**: When should code be a SEA specialization vs a Rustboot utility?

## Decision

We establish a clear architectural boundary between two types of code organization:

### SEA Specializations (swe-*)

**Definition**: Self-contained modular services for specific problem domains

**Criteria**:
- Domain-specific functionality (LLM operations, document scanning, code analysis)
- Implements the full 5-layer SEA pattern (Common, SPI, API, Core, Facade)
- Provides service-oriented capabilities with complex domain logic
- Has its own workspace with prefixed crates (e.g., `swe-docscan/crates/docscan-common/`)
- Benefits from clear API boundaries and extensibility through SPI

**Examples**:
- `swe-llm/` - LLM operations, prompt management, memory systems
- `swe-docscan/` - Document structure scanning and compliance checking
- `swe-terminal/` - Terminal emulation and interaction services
- `swe-testgen/` - Test generation from code analysis
- `swe-codeguard/` - Code quality analysis and enforcement

### Rustboot Utilities (rustboot-*)

**Definition**: Reusable foundational utilities usable across any Rust project

**Criteria**:
- Generic, domain-agnostic utilities
- Simple, focused functionality with minimal dependencies
- Does NOT require the full SEA pattern
- Can be used standalone without any framework
- Provides common building blocks (serialization, parsing, I/O, validation)

**Examples**:
- `rustboot-serialization/` - JSON, MessagePack, CSV, YAML serialization
- `rustboot-parsing/` - Document parsing and analysis (Markdown, etc.)
- `rustboot-validation/` - Data validation utilities
- `rustboot-cache/` - Caching abstractions with TTL support
- `rustboot-http/` - HTTP client abstractions
- `rustboot-fileio/` - File I/O utilities
- `rustboot-datetime/` - Date/time handling utilities

### Decision Tree

```
Is it a domain-specific service?
├─ YES → SEA Specialization (swe-*)
│         Examples: LLM service, doc scanner, test generator
│         Structure: Full 5-layer SEA pattern
│
└─ NO → Is it foundational utility code?
         ├─ YES → Rustboot (rustboot-*)
         │         Examples: JSON parsing, file I/O, caching
         │         Structure: Simple library crate
         │
         └─ NO → ⚠️ Common/Utils Antipattern
                   AVOID: Don't create catch-all utility crates
```

### Anti-Pattern: Common/Utils Crates

**DO NOT** create generic "common" or "utils" crates that accumulate unrelated utilities.

**Why this is harmful**:
- Violates Single Responsibility Principle
- Creates unnecessary coupling between unrelated code
- Makes it unclear where to find specific functionality
- Leads to "junk drawer" crates that grow indefinitely

**Instead**:
- Move foundational utilities to Rustboot with clear, purpose-driven names
- Keep domain-specific code in appropriate SEA specializations
- Each crate should have a single, well-defined purpose

**Reference**: See `/home/adentic/rustratify/doc/0-ideation/research/papers/common-utils-antipattern.md`

## Rationale

### Why This Separation Matters

1. **Clear Naming Convention**: Names immediately communicate purpose
   - `swe-llm` - "I can tell this has to do with LLM"
   - `swe-docscan` - "This has to do with document scanning"
   - `rustboot-serialization` - "This provides serialization utilities"

2. **Appropriate Architecture**: Not everything needs the full SEA pattern
   - Services benefit from layered architecture (SEA)
   - Utilities benefit from simplicity (Rustboot)

3. **Reusability**: Rustboot utilities can be used in any Rust project
   - No framework dependencies
   - Standalone, focused functionality
   - Lower barrier to adoption

4. **Maintainability**: Clear boundaries reduce confusion
   - Developers know where to find code
   - Easier to locate where new code belongs
   - Prevents architectural drift

### Case Study: File Processor Migration

**Original mistake**: Created `file-processor` as a SEA specialization
- Had full 5-layer structure (fileproc-common, fileproc-spi, etc.)
- But was actually just CSV/YAML/Markdown utilities
- Violated the principle: "SEA implementation is strictly for modular services, NOT common nor util code"

**Correction**: Migrated to Rustboot
- CSV/YAML → `rustboot-serialization` (typed data conversion)
- Markdown analysis → `rustboot-parsing` (document parsing)
- Now properly positioned as foundational utilities

## Consequences

### Positive

- **Clear decision-making**: Developers know where new code belongs
- **Better discoverability**: Purpose-driven names make code easy to find
- **Appropriate complexity**: Simple utilities stay simple, services get proper structure
- **Improved reusability**: Rustboot utilities usable in any project
- **Architectural consistency**: Enforces separation of concerns

### Negative

- **Two organizational patterns**: Developers must understand both SEA and Rustboot
- **Migration effort**: Existing misplaced code needs to be relocated
- **Documentation overhead**: Must maintain clarity on the distinction

### Mitigation

1. **Document in architecture.md**: Add decision tree to main architecture docs
2. **This ADR**: Permanent reference for the architectural decision
3. **Code reviews**: Enforce the pattern during PR reviews
4. **Examples**: Point to existing crates as examples for each category

## Implementation

1. ✅ **Migrated file-processor utilities to Rustboot**
   - CSV/YAML serialization → `rustboot-serialization`
   - Markdown parsing → `rustboot-parsing`
   - Removed `file-processor` SEA specialization

2. ✅ **Updated architecture.md**
   - Added "SEA Specializations vs Rustboot Utilities" section
   - Included decision guide and examples
   - Documented common/utils antipattern

3. **Future enforcement**:
   - Review new crates against this ADR during planning
   - Challenge any new "common" or "utils" crates
   - Ensure clear, purpose-driven naming for all new crates

## Alternatives Considered

### Alternative 1: Everything as SEA Specializations
**Decision**: Rejected
- Adds unnecessary complexity to simple utilities
- Full 5-layer pattern is overkill for serialization helpers
- Makes utilities harder to use standalone

### Alternative 2: Everything as Rustboot Utilities
**Decision**: Rejected
- Services benefit from SEA's layered architecture
- Need SPI extension points for services
- Domain-specific logic deserves proper boundaries

### Alternative 3: Allow "Common" Crates
**Decision**: Rejected
- Violates Single Responsibility Principle
- Creates junk drawer effect
- Poor discoverability and maintainability
- See common/utils antipattern research paper

## References

- [Architecture Guide](/home/adentic/rustratify/doc/architecture.md)
- [ADR-001: Crate Organization Strategy](./001-crate-organization-strategy.md)
- [Common/Utils Antipattern Research](/home/adentic/rustratify/doc/0-ideation/research/papers/common-utils-antipattern.md)
- User principle: "I like my clear naming convention" (swe-llm, swe-docscan communicate purpose immediately)

## Revision History

- 2025-12-24: Initial version (ADR-002)
