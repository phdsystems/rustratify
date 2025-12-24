# Research Papers

This directory contains research papers, literature reviews, and evidence-based arguments for architectural decisions in Rustratify and related projects.

## Available Papers

### [The Common/Utils Antipattern](./common-utils-antipattern.md)
**Date**: 2025-12-24
**Status**: Under Review
**Evidence Level**: Mixed (established principles + practitioner wisdom)

Examines why "common" and "utils" module names are considered antipatterns by applying established software engineering principles to observed patterns.

**Evidence Classification**:
- ✅ **Research-backed**: Cohesion/coupling (Parnas 1972), SRP (Martin), DDD (Evans)
- 🔷 **Practitioner wisdom**: Blog posts (Zhao, Thibaud), industry case studies (Linux, Chromium, Rails)
- 🔸 **Logical inference**: Applying established principles to utils modules

**Key Findings**:
- Utils modules violate low cohesion and high coupling principles (established research)
- Practitioners observe unbounded growth and navigation challenges (community consensus)
- Generic names break domain-driven design's ubiquitous language (logical inference)
- **Honest limitation**: No specific empirical studies on utils antipattern

**Recommendations for Rustratify**:
- Rename `common/` to domain-specific names (`models/`, `dtos/`, `primitives/`)
- Document L1 as conceptual layer, not required directory name
- Low risk, aligns with established principles

**Applies to**: SEA L1 naming, module organization, crate design

---

## Guidelines for Adding Papers

When adding new research papers to this directory:

1. **File Naming**: Use kebab-case (e.g., `dependency-injection-patterns.md`)

2. **Required Sections**:
   - Abstract
   - Introduction
   - Evidence/Research
   - Analysis
   - Recommendations
   - References

3. **Metadata Header**:
   ```markdown
   **Author**: [Name/Team]
   **Date**: YYYY-MM-DD
   **Status**: [Draft|Under Review|Accepted|Deprecated]
   **Tags**: [tag1, tag2, tag3]
   ```

4. **Update This README**: Add summary with key findings

5. **Link from ADRs**: If paper influences an ADR, link it

---

## Index by Topic

### Architecture & Design
- [The Common/Utils Antipattern](./common-utils-antipattern.md)

### Code Organization
- [The Common/Utils Antipattern](./common-utils-antipattern.md)

### Domain-Driven Design
- [The Common/Utils Antipattern](./common-utils-antipattern.md)

---

## Contribution

Research papers should be:
- **Evidence-based**: Cite sources, studies, or industry analysis
- **Actionable**: Include concrete recommendations
- **Relevant**: Apply to Rustratify, Rustboot, or SEA architecture
- **Well-structured**: Easy to reference and cite

Papers may challenge existing decisions - critical analysis is encouraged.
