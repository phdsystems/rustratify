# SWE TestGen - Architecture

> "From code to coverage, automatically"

## Overview

**SWE TestGen** is an AI-powered test generation engine that automatically generates unit, integration, and end-to-end tests for source code files. This document describes the architecture, data flow, and component interactions.

For branding guidelines, see: [SWE TestGen Branding](./branding.md)

## High-Level Architecture

```mermaid
flowchart TB
    subgraph Presentation["Presentation Layer"]
        UI[Test Generation UI<br/>React Component]
        Config[Configuration Panel<br/>Test Type, Coverage, Edge Cases]
    end

    subgraph Backend["Tauri Backend"]
        CMD[engineer_generate_tests<br/>Command Handler]
        Agent[SWE Studio Agent<br/>AI Integration]
    end

    subgraph Core["Test Generation Core"]
        Parser[AST Parser<br/>tree-sitter]
        Analyzer[Code Analyzer<br/>Extract Testable Units]
        Coverage[Coverage Analyzer<br/>Gap Detection]
        Templates[Template Engine<br/>Framework Templates]
        Generator[Test Generator<br/>AI + Templates]
    end

    subgraph Output["Generated Output"]
        Tests[Generated Tests<br/>Framework-specific Code]
        Report[Generation Report<br/>Coverage Estimate]
    end

    UI --> CMD
    Config --> CMD
    CMD --> Agent
    Agent --> Parser
    Agent --> Analyzer
    Agent --> Coverage
    Parser --> Analyzer
    Analyzer --> Generator
    Coverage --> Generator
    Templates --> Generator
    Generator --> Tests
    Generator --> Report
    Tests --> UI
    Report --> UI
```

## Test Generation Pipeline

```mermaid
flowchart LR
    subgraph Input["1. Input"]
        Source[Source Code]
        Opts[Options<br/>test_type<br/>coverage_target<br/>include_edge_cases]
    end

    subgraph Parse["2. Parse"]
        AST[AST Parser<br/>tree-sitter]
        Extract[Extract<br/>Functions<br/>Classes<br/>Methods]
    end

    subgraph Analyze["3. Analyze"]
        Gaps[Coverage<br/>Gap Analysis]
        Priority[Prioritize<br/>Targets]
        Context[Build<br/>Context]
    end

    subgraph Generate["4. Generate"]
        AI[AI Agent<br/>Generate Tests]
        Template[Apply<br/>Templates]
        Validate[Validate<br/>Syntax]
    end

    subgraph Output["5. Output"]
        Tests[Test Files]
        Summary[Summary<br/>Report]
    end

    Source --> AST
    Opts --> Priority
    AST --> Extract
    Extract --> Gaps
    Extract --> Context
    Gaps --> Priority
    Priority --> AI
    Context --> AI
    AI --> Template
    Template --> Validate
    Validate --> Tests
    Validate --> Summary
```

## Component Architecture

```mermaid
classDiagram
    class TestGenerationService {
        +generate_tests(request: GenerateTestsRequest) Result~GenerateTestsResponse~
        -parse_source(path: Path) AST
        -analyze_structure(ast: AST) CodeStructure
        -find_coverage_gaps(path: Path) Vec~CoverageGap~
        -generate_test_cases(targets: Vec~TestTarget~) Vec~GeneratedTest~
    }

    class ASTParser {
        -parser: tree_sitter::Parser
        -languages: HashMap~String, Language~
        +parse(source: str, language: str) Tree
        +query(tree: Tree, query: str) Vec~Match~
        +extract_functions(tree: Tree) Vec~FunctionInfo~
        +extract_classes(tree: Tree) Vec~ClassInfo~
    }

    class CodeAnalyzer {
        +analyze(ast: AST) CodeStructure
        +find_testable_units(structure: CodeStructure) Vec~TestableUnit~
        +extract_dependencies(unit: TestableUnit) Vec~Dependency~
        +infer_behavior(unit: TestableUnit) Vec~BehaviorHint~
    }

    class CoverageAnalyzer {
        +load_coverage(path: Path) CoverageReport
        +find_gaps(report: CoverageReport) Vec~CoverageGap~
        +calculate_priority(gaps: Vec~CoverageGap~) Vec~PrioritizedGap~
        +estimate_coverage(tests: Vec~GeneratedTest~) f64
    }

    class TemplateEngine {
        -templates: HashMap~TestFramework, TestTemplate~
        +get_template(framework: TestFramework) TestTemplate
        +render_test(template: TestTemplate, test_case: TestCase) String
        +render_suite(template: TestTemplate, tests: Vec~TestCase~) String
    }

    class AITestGenerator {
        -agent: SWEStudioAgent
        +generate(context: GenerationContext) Vec~GeneratedTest~
        -build_prompt(context: GenerationContext) String
        -parse_response(response: String) Vec~GeneratedTest~
        -validate_test(test: GeneratedTest) ValidationResult
    }

    TestGenerationService --> ASTParser
    TestGenerationService --> CodeAnalyzer
    TestGenerationService --> CoverageAnalyzer
    TestGenerationService --> TemplateEngine
    TestGenerationService --> AITestGenerator
    CodeAnalyzer --> ASTParser
    AITestGenerator --> TemplateEngine
```

## Data Flow Sequence

```mermaid
sequenceDiagram
    participant UI as Frontend UI
    participant CMD as Tauri Command
    participant SVC as TestGenerationService
    participant AST as ASTParser
    participant ANA as CodeAnalyzer
    participant COV as CoverageAnalyzer
    participant AI as AITestGenerator
    participant TPL as TemplateEngine

    UI->>CMD: generate_tests(request)
    CMD->>SVC: generate_tests(request)

    %% Parse Phase
    SVC->>AST: parse(source_code, language)
    AST-->>SVC: syntax_tree

    %% Analyze Phase
    SVC->>ANA: analyze(syntax_tree)
    ANA->>AST: extract_functions(tree)
    AST-->>ANA: functions[]
    ANA->>AST: extract_classes(tree)
    AST-->>ANA: classes[]
    ANA-->>SVC: code_structure

    %% Coverage Analysis (optional)
    opt has_coverage_data
        SVC->>COV: find_gaps(path)
        COV-->>SVC: coverage_gaps[]
    end

    %% Generation Phase
    SVC->>AI: generate(context)
    AI->>TPL: get_template(framework)
    TPL-->>AI: template

    loop for each testable_unit
        AI->>AI: build_prompt(unit, context)
        AI->>AI: call_llm(prompt)
        AI->>TPL: render_test(template, test_case)
        TPL-->>AI: formatted_test
        AI->>AI: validate_test(test)
    end

    AI-->>SVC: generated_tests[]

    %% Response
    SVC->>COV: estimate_coverage(tests)
    COV-->>SVC: coverage_estimate
    SVC-->>CMD: GenerateTestsResponse
    CMD-->>UI: response
```

## State Management

```mermaid
stateDiagram-v2
    [*] --> Idle

    Idle --> Configuring: User opens panel
    Configuring --> Idle: User cancels

    Configuring --> Parsing: User clicks Generate
    Parsing --> Analyzing: Parse complete
    Parsing --> Error: Parse failed

    Analyzing --> Generating: Analysis complete
    Analyzing --> Error: Analysis failed

    Generating --> Validating: Generation complete
    Generating --> Error: Generation failed

    Validating --> Complete: All tests valid
    Validating --> PartialComplete: Some tests invalid

    Complete --> Idle: User closes
    PartialComplete --> Idle: User closes
    Error --> Idle: User dismisses

    Complete --> Exporting: User exports
    PartialComplete --> Exporting: User exports
    Exporting --> Idle: Export complete
```

## Test Target Selection

```mermaid
flowchart TD
    subgraph Selection["Target Selection Strategy"]
        Input[Source File]

        Input --> Parse[Parse AST]
        Parse --> Extract[Extract All Units]

        Extract --> Filter{Filter by<br/>Request}

        Filter -->|specific functions| Specific[Selected Functions]
        Filter -->|all| All[All Testable Units]

        Specific --> Prioritize
        All --> CoverageCheck{Has Coverage<br/>Data?}

        CoverageCheck -->|yes| GapAnalysis[Identify Gaps]
        CoverageCheck -->|no| Prioritize

        GapAnalysis --> Prioritize[Prioritize by<br/>Importance]

        Prioritize --> Queue[Test Generation Queue]
    end

    subgraph Priority["Priority Factors"]
        P1[Public API = High]
        P2[Uncovered Code = High]
        P3[Complex Logic = Medium]
        P4[Edge Cases = Medium]
        P5[Internal Helpers = Low]
    end

    Prioritize -.-> Priority
```

## Multi-Language Support

```mermaid
flowchart TB
    subgraph Languages["Supported Languages"]
        JS[JavaScript]
        TS[TypeScript]
        PY[Python]
        RS[Rust]
        GO[Go]
    end

    subgraph Parsers["tree-sitter Grammars"]
        JS --> TSjs[tree-sitter-javascript]
        TS --> TSts[tree-sitter-typescript]
        PY --> TSpy[tree-sitter-python]
        RS --> TSrs[tree-sitter-rust]
        GO --> TSgo[tree-sitter-go]
    end

    subgraph Frameworks["Test Frameworks"]
        TSjs --> Jest
        TSjs --> Vitest
        TSts --> Jest
        TSts --> Vitest
        TSts --> Playwright
        TSpy --> Pytest
        TSpy --> Unittest
        TSrs --> RustTest[Rust #[test]]
        TSgo --> GoTest[Go testing]
    end

    subgraph Templates["Framework Templates"]
        Jest --> TplJest[jest.template]
        Vitest --> TplVitest[vitest.template]
        Playwright --> TplPW[playwright.template]
        Pytest --> TplPytest[pytest.template]
        RustTest --> TplRust[rust.template]
        GoTest --> TplGo[go.template]
    end
```

## Integration with SWE Studio

```mermaid
flowchart TB
    subgraph Studio["SWE Studio"]
        subgraph Editor["Editor Context"]
            OpenFile[Open File]
            Selection[Code Selection]
        end

        subgraph QA["QA Module"]
            TestGen[Test Generation]
            TestExec[Test Execution]
            Coverage[Coverage View]
        end

        subgraph Agent["Agent Context"]
            Engineer[Engineer Agent]
            Analyzer[Code Analyzer]
        end
    end

    subgraph External["External Tools"]
        TreeSitter[tree-sitter]
        C8[c8 Coverage]
        TestRunner[Test Runners<br/>Jest/Vitest/Pytest]
    end

    OpenFile -->|source| TestGen
    Selection -->|partial| TestGen
    TestGen -->|uses| Engineer
    TestGen -->|parses| TreeSitter
    TestGen -->|generates| Tests[Generated Tests]

    Tests -->|runs| TestExec
    TestExec -->|uses| TestRunner
    TestExec -->|collects| C8
    C8 -->|reports| Coverage
    Coverage -->|informs| TestGen
```

## Error Handling

```mermaid
flowchart TD
    subgraph Errors["Error Types"]
        ParseErr[Parse Error<br/>Invalid syntax]
        AnalyzeErr[Analysis Error<br/>Unsupported construct]
        GenErr[Generation Error<br/>AI failure]
        ValidErr[Validation Error<br/>Invalid test syntax]
        IOErr[I/O Error<br/>File access]
    end

    subgraph Handling["Error Handling Strategy"]
        ParseErr --> Skip[Skip file with warning]
        AnalyzeErr --> Partial[Partial analysis]
        GenErr --> Retry[Retry with simpler prompt]
        ValidErr --> Filter[Filter invalid tests]
        IOErr --> Abort[Abort with message]
    end

    subgraph Recovery["Recovery Actions"]
        Skip --> Continue[Continue with other files]
        Partial --> Continue
        Retry --> Fallback[Fallback to template-only]
        Filter --> Return[Return valid tests only]
        Abort --> Report[Report to user]
    end
```

## Configuration Schema

```mermaid
erDiagram
    GenerateTestsRequest {
        string path "File path to generate tests for"
        TestType test_type "unit | integration | e2e | all"
        int coverage_target "Target coverage percentage (0-100)"
        string[] functions "Specific functions to test (optional)"
        bool include_edge_cases "Generate edge case tests"
    }

    GenerateTestsResponse {
        bool success "Generation succeeded"
        string summary "Human-readable summary"
        GeneratedTest[] tests "Array of generated tests"
        float estimated_coverage "Projected coverage percentage"
        int duration_ms "Generation time"
    }

    GeneratedTest {
        string name "Test name"
        TestType type "Test type"
        string target "What is being tested"
        string code "Generated test code"
        bool is_edge_case "Is edge case test"
    }

    TestType {
        enum value "unit | integration | e2e | performance"
    }

    GenerateTestsRequest ||--o{ GeneratedTest : generates
    GenerateTestsResponse ||--|{ GeneratedTest : contains
    GeneratedTest }o--|| TestType : has
```

## Performance Considerations

### Parsing Performance

| Language | Files/sec | Memory | Notes |
|----------|-----------|--------|-------|
| JavaScript | ~1000 | Low | tree-sitter optimized |
| TypeScript | ~800 | Low | Slightly more complex grammar |
| Python | ~1200 | Low | Simple grammar |
| Rust | ~600 | Medium | Complex grammar |

### Generation Performance

| Factor | Impact | Mitigation |
|--------|--------|------------|
| File size | Linear | Chunk large files |
| Function count | Linear | Batch generation |
| AI latency | ~2-5s/test | Parallel generation |
| Template rendering | Negligible | Pre-compiled templates |

### Recommended Limits

- Max file size: 10,000 lines
- Max functions per request: 50
- Concurrent generations: 4
- Generation timeout: 60 seconds

## Future Enhancements

1. **Incremental Generation** - Only regenerate tests for changed code
2. **Test Maintenance** - Auto-update tests when code changes
3. **Learning from Feedback** - Improve generation based on user edits
4. **Custom Templates** - User-defined test templates
5. **IDE Integration** - Inline test generation from editor context menu

---

## References

- [Research Report](./research-report.md) - Detailed tool evaluation
- [ADR-0001: AST Parser Selection](./adr/0001-ast-parser-selection.md) - Parser decision record
- [tree-sitter Documentation](https://tree-sitter.github.io/)
- [SWE Studio Architecture](../../../../../doc/3-design/architecture.md) - Overall system architecture

---

## Document History

| Date | Version | Author | Changes |
|------|---------|--------|---------|
| 2025-12-16 | 1.0 | Development Team | Initial architecture document |
