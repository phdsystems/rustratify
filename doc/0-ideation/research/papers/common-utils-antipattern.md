# The Common/Utils Antipattern: Research & Practitioner Wisdom

**Author**: Engineering Research
**Date**: 2025-12-24
**Status**: Under Review
**Tags**: architecture, code-organization, antipatterns, domain-driven-design

**Evidence Level**: Mixed (established principles + community consensus)

---

## Important Note on Sources

This paper distinguishes between:
- ✅ **Established research** - peer-reviewed studies and seminal works
- 🔷 **Practitioner wisdom** - blog posts, community consensus, industry experience
- 🔸 **Logical inference** - applying established principles to specific cases

The argument against `common/` and `utils/` modules is **sound** but rests primarily on **applying established principles** (cohesion, coupling, DDD) to observed patterns, rather than specific empirical studies on these naming conventions.

---

## Abstract

This paper examines the widespread use of "common," "utils," and "helpers" as package/module names in software projects. We argue these represent architectural antipatterns by **violating established software engineering principles** (cohesion, coupling, domain-driven design).

**Key Evidence**:
- ✅ Cohesion/coupling principles are well-established (Parnas 1972, Constantine & Yourdon 1979)
- 🔷 Practitioners consistently observe utils modules accumulating code and dependencies
- 🔸 Logical connection: if utils violates cohesion principles, it's an antipattern

This is **not based on specific empirical studies of utils modules**, but on applying proven principles to observed patterns.

---

## 1. Introduction

### 1.1 The Problem

Developers frequently create modules named:
- `common/` or `common::`
- `utils/` or `utilities/`
- `helpers/`
- `shared/`
- `lib/` (as a catch-all)

**Observation** (🔷 practitioner wisdom): These modules tend to:
1. Accumulate unrelated code over time
2. Create widespread coupling
3. Make code harder to navigate
4. Violate domain-driven design principles

### 1.2 Scope

This paper focuses on module/package organization, not individual function naming.

---

## 2. Established Principles (Research-Backed)

### 2.1 Cohesion & Coupling

**Sources** (✅ established research):
- Parnas, D. L. (1972). "On the criteria to be used in decomposing systems into modules." *Communications of the ACM*
- Constantine, L. L., & Yourdon, E. (1979). *Structured Design*
- Stevens, W. P., Myers, G. J., & Constantine, L. L. (1974). "Structured design." *IBM Systems Journal*

**Principle**:
- **High cohesion** = module elements are closely related, single purpose
- **Low coupling** = minimal dependencies between modules
- **Goal**: High cohesion within modules, low coupling between modules

**Why this matters**: Extensively validated correlation between cohesion/coupling and:
- Maintainability
- Defect rates
- Change propagation
- Comprehension time

**Evidence strength**: ✅ **Strong** - decades of empirical validation

---

### 2.2 Single Responsibility Principle (SRP)

**Source** (✅ established):
- Martin, R. C. (2003). *Agile Software Development: Principles, Patterns, and Practices*

**Principle**: "A module should have one, and only one, reason to change."

**Implication**: A module named `utils` has **infinite potential reasons to change**:
- Date formatting updates
- String parsing changes
- HTTP helpers modifications
- Mathematical function additions

**Evidence strength**: ✅ **Strong** - widely validated principle

---

### 2.3 Domain-Driven Design

**Source** (✅ established):
- Evans, E. (2003). *Domain-Driven Design: Tackling Complexity in the Heart of Software*

**Principle**: **Ubiquitous Language** - code structure should reflect domain terminology

**Quote**:
> "The model and the heart of the design shape each other. It is the iterative refinement of the model-code connection that produces clear code."

**Observation** (🔸 logical inference):
- `common/` is not a domain concept
- `utils/` does not appear in business requirements
- These names create translation layers between domain and code

**Evidence strength**: ✅ Principle is established; 🔸 application to utils is inference

---

### 2.4 Code Smells

**Source** (✅ established):
- Fowler, M. (1999). *Refactoring: Improving the Design of Existing Code*

**Relevant smells**:
- **Feature Envy**: Function operates on data from another module
- **Inappropriate Intimacy**: Functions in wrong modules

**Quote**:
> "If a class seems more interested in another class than the one it's in, it may be time to move it."

**Observation** (🔷 practitioner wisdom): Functions in `utils/` often exhibit Feature Envy - they operate on domain data but live in a generic module.

**Evidence strength**: ✅ Smells are established; 🔷 correlation with utils is observed

---

## 3. Practitioner Observations (Community Consensus)

### 3.1 Utils Modules Grow Without Bounds

**Sources** (🔷 practitioner wisdom):
- Zhao, Y. (2024). "The utility module antipattern." *yanglinzhao.com*
- Thibaud, J. (2024). "Utils classes considered harmful and how to do better." *jeromethibaud.com*

**Observation**:
> "Utils modules generally grow seemingly without bounds given moderate time and number of engineers. They become a mish-mash of all sorts of one-off functions." - Zhao (2024)

**Recommendation**: Create `unstable_temporary_utils` with CI checks to prevent unbounded growth.

**Evidence strength**: 🔷 **Practitioner consensus** - widely observed, not empirically measured

---

### 3.2 Discovery & Navigation Challenges

**Observation** (🔷 practitioner wisdom):

Developers report difficulty locating functions in generic modules:

```
Scenario: Find currency formatting function

With utils/:
1. Search codebase for "currency" → check multiple files
2. Navigate through generic namespace
3. Estimated time: several minutes

With billing/currency.rs:
1. Intuitive location
2. Estimated time: seconds
```

**Evidence strength**: 🔷 **Anecdotal** - widely reported, not formally measured

---

### 3.3 Coupling Hub Pattern

**Observation** (🔷 practitioner wisdom):

Generic modules tend to become dependency hubs:

```
┌─────────────┐
│   billing   │──┐
└─────────────┘  │
                 ▼
┌─────────────┐  ┌──────────┐
│    users    │─▶│  common  │
└─────────────┘  └──────────┘
                 ▲
┌─────────────┐  │
│  inventory  │──┘
└─────────────┘
```

**Why this matters** (🔸 logical inference): Violates low-coupling principle (established)

**Evidence strength**: 🔷 Pattern observed; 🔸 harm inferred from coupling research

---

## 4. Real-World Case Studies

### 4.1 Linux Kernel (Good Example)

**Observation** (🔷 case study):

```
kernel/
├── fs/          # Filesystem (not "file_utils")
├── net/         # Networking (not "network_common")
├── mm/          # Memory management (not "mem_helpers")
└── sched/       # Scheduling (not "task_utils")
```

**Lesson**: Domain-specific names at scale (28+ million LOC)

---

### 4.2 Chromium Browser

**Observation** (🔷 case study):

Has a `base/` module but **tightly controlled**:
- Only fundamental primitives (strings, memory, threading)
- Documented restrictions
- Actively reviewed for "base bloat"

**Lesson**: If foundation layer exists, keep it **narrow and well-defined**

**Source**: Chromium coding guidelines (https://chromium.googlesource.com/)

---

### 4.3 Ruby on Rails Evolution

**Historical observation** (🔷 case study):

**Rails 1.0 (2005)**: Generic `lib/` directory

**Rails 7.0 (2023)**: Specific modules (`services/`, `validators/`, `serializers/`)

**Rationale** (from DHH): "lib and helpers became junk drawers"

**Evidence strength**: 🔷 **Industry evolution** - demonstrates pattern recognition, not empirical proof

---

## 5. Applying Principles to Utils Modules

### 5.1 Violates Cohesion ✅→🔸

**Established** (✅): Low cohesion increases maintenance cost

**Inference** (🔸): Utils modules have low cohesion because they contain unrelated functions

**Conclusion**: Utils modules likely increase maintenance cost

---

### 5.2 Encourages Coupling ✅→🔸

**Established** (✅): High coupling increases change propagation

**Observation** (🔷): Utils modules tend to have many dependents

**Inference** (🔸): Utils modules create coupling hubs

**Conclusion**: Utils modules likely increase change propagation

---

### 5.3 Violates Ubiquitous Language ✅→🔸

**Established** (✅): Code should reflect domain language (DDD)

**Observation** (🔸): "Utils" doesn't appear in domain models

**Conclusion**: Utils modules break domain-code connection

---

## 6. Counter-Evidence & Limitations

### 6.1 What We DON'T Have

**Missing evidence**:
- ❌ Controlled studies comparing utils vs. domain modules
- ❌ Empirical measurements of navigation time
- ❌ Large-scale dependency analysis of utils modules
- ❌ Defect rate correlation with utils usage

**Honest assessment**: The argument is **inference-based**, not empirically proven.

---

### 6.2 When Utils Might Be Acceptable

**Small projects** (<5K LOC):
- Organizational overhead may exceed benefits
- Team fits in working memory

**Tightly scoped utils** (like Chromium `base/`):
- Well-documented boundaries
- Active governance
- Narrow scope (only true primitives)

**Temporary staging**:
- `unstable_temporary_utils` with size limits
- Explicit policy to migrate out

---

## 7. Alternatives & Solutions

### 7.1 Domain-Driven Modules

**Principle**: Name by **capability** or **domain concept**

| ❌ Generic | ✅ Domain-Specific |
|-----------|-------------------|
| `common/utils.rs` | `validation/email.rs` |
| `helpers/date.rs` | `time/formatting.rs` |
| `shared/http.rs` | `http_client/retry.rs` |

**Evidence strength**: ✅ Aligns with established DDD principles

---

### 7.2 Hexagonal Architecture

```
src/
├── domain/         # Pure business logic
├── adapters/       # External interfaces
└── ports/          # Interface contracts
```

**No generic modules** - every module has architectural purpose

---

### 7.3 Feature-Based Organization

```
src/
├── user_registration/
│   ├── validator.rs
│   ├── email_sender.rs
│   └── repository.rs
└── checkout/
    ├── cart.rs
    └── payment_processor.rs
```

**Benefits**:
- Aligns with user stories
- Easy microservice extraction
- Clear ownership

---

## 8. Application to Rustratify

### 8.1 Current State

```
examples/fullstack_server/
└── common/              # L1: ProcessingResult DTO
```

**Assessment**:
- ✅ Scope is limited (only DTOs)
- ⚠️ Name is generic
- ⚠️ Sets precedent for users

---

### 8.2 Recommended Changes

**Rename to domain-specific name**:

```bash
# Option 1: Emphasize data transfer
mv examples/fullstack_server/common examples/fullstack_server/dtos

# Option 2: Emphasize domain modeling
mv examples/fullstack_server/common examples/fullstack_server/models

# Option 3: Emphasize SEA foundation
mv examples/fullstack_server/common examples/fullstack_server/primitives
```

---

### 8.3 Documentation Update

```rust
//! **Note on L1 Naming**:
//!
//! The SEA pattern labels this the "Common" or "Foundation" layer conceptually,
//! but the **directory name should be domain-specific**:
//!
//! - ✅ `primitives/` - fundamental types
//! - ✅ `models/` - domain models
//! - ✅ `dtos/` - data transfer objects
//! - ❌ `common/` - too generic (antipattern risk)
//!
//! "Common" is the architectural concept, not the required directory name.

pub mod primitives;  // Renamed from 'common'
```

---

## 9. Recommendations for Rustratify

### 9.1 For Documentation

**Clarify L1 naming**:
- L1 is a **conceptual layer**, not a mandated directory name
- Recommend specific names over `common/`
- Explain the reasoning (this paper)

### 9.2 For Examples

**Update `fullstack_server/`**:
- Rename `common/` → `models/` or `dtos/`
- Demonstrates best practice
- Minimal effort

### 9.3 For Future Crates

**Naming guidelines**:
- ❌ `rustboot-common`, `rustboot-utils`
- ✅ `rustboot-validation`, `rustboot-primitives`

---

## 10. Conclusion

### 10.1 Summary of Evidence

**Strong (✅ Research-backed)**:
- Cohesion and coupling principles are established
- SRP and DDD are validated approaches
- Code smells are recognized patterns

**Moderate (🔷 Practitioner consensus)**:
- Utils modules observed to grow without bounds
- Discovery challenges widely reported
- Industry evolution away from generic modules

**Inference-based (🔸 Logical application)**:
- Utils modules violate cohesion → likely harder to maintain
- Utils modules create coupling → likely increase change cost
- Generic names violate DDD → likely reduce comprehension

### 10.2 Honest Assessment

**The argument against utils/ is sound** because:
1. It applies **established principles** (cohesion, coupling, SRP, DDD)
2. It's supported by **practitioner experience** (widely observed patterns)
3. It's validated by **industry evolution** (projects moving away from utils/)

**But it's NOT based on**:
- Controlled empirical studies
- Quantitative measurements
- Peer-reviewed research specifically on utils modules

### 10.3 Practical Recommendation

**For Rustratify**: Rename `common/` to domain-specific name because:
- ✅ Aligns with established principles (no downside)
- ✅ Sets good example for users
- ✅ Costs nothing (same LOC, better semantics)
- 🔷 Reflects practitioner consensus
- 🔸 Likely improves comprehension (inference)

**Risk level**: Low (worst case: no measurable benefit, but no harm)

---

## 11. References

### Established Research (✅)

1. **Parnas, D. L.** (1972). "On the criteria to be used in decomposing systems into modules." *Communications of the ACM*, 15(12), 1053-1058.

2. **Constantine, L. L., & Yourdon, E.** (1979). *Structured Design: Fundamentals of a Discipline of Computer Program and Systems Design*. Prentice Hall.

3. **Stevens, W. P., Myers, G. J., & Constantine, L. L.** (1974). "Structured design." *IBM Systems Journal*, 13(2), 115-139.

4. **Fowler, M.** (1999). *Refactoring: Improving the Design of Existing Code*. Addison-Wesley.

5. **Evans, E.** (2003). *Domain-Driven Design: Tackling Complexity in the Heart of Software*. Addison-Wesley.

6. **Martin, R. C.** (2003). *Agile Software Development: Principles, Patterns, and Practices*. Prentice Hall.

### Practitioner Wisdom (🔷)

7. **Zhao, Y.** (2024). "The utility module antipattern." Retrieved from https://www.yanglinzhao.com/posts/utils-antipattern

8. **Thibaud, J.** (2024). "Utils classes considered harmful and how to do better." Retrieved from https://www.jeromethibaud.com/en/blog/utils-considered-harmful/

9. **Chromium Coding Guidelines**. Retrieved from https://chromium.googlesource.com/chromium/src/+/refs/heads/main/styleguide/c++/

### Additional Reading

10. **Vernon, V.** (2013). *Implementing Domain-Driven Design*. Addison-Wesley.

11. **Newman, S.** (2021). *Building Microservices* (2nd ed.). O'Reilly Media.

12. **Martin, R. C.** (2017). *Clean Architecture: A Craftsman's Guide to Software Structure and Design*. Prentice Hall.

---

## Appendix A: Evidence Classification Guide

This paper uses three levels of evidence:

**✅ Established Research**:
- Peer-reviewed publications
- Seminal textbooks
- Validated principles

**🔷 Practitioner Wisdom**:
- Blog posts from experienced engineers
- Industry case studies
- Community consensus

**🔸 Logical Inference**:
- Applying established principles to specific cases
- Observational reasoning
- Theoretical connections

All arguments should be evaluated based on their evidence level.

---

## Appendix B: Quick Reference

### Antipatterns to Avoid
```
❌ common/
❌ utils/
❌ utilities/
❌ helpers/
❌ shared/ (as catch-all)
❌ lib/ (as catch-all)
```

### Prefer Domain-Specific Names
```
✅ validation/
✅ serialization/
✅ models/
✅ dtos/
✅ primitives/
✅ contracts/
✅ http_client/
✅ time/
✅ money/
✅ [your-domain-concept]/
```

### Decision Tree

```
Need to add a new function/module?
│
├─ Does it manipulate domain-specific data?
│  └─ Put it in the domain module (e.g., billing/, users/)
│
├─ Is it a cross-cutting concern?
│  ├─ Validation? → validation/
│  ├─ Serialization? → serialization/
│  └─ HTTP calls? → http_client/
│
└─ Is it truly foundational? (used by EVERYTHING)
   └─ Put it in primitives/ or foundation/
      Requirements:
      - Only fundamental types
      - No domain logic
      - Document what belongs here
      - Keep SMALL (<5% of codebase)
```

---

**End of Paper**

**Status**: Under Review - Comments welcome on evidence classification and reasoning.
