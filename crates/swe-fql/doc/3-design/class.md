# FQL AST Node Structure

```mermaid
classDiagram
    class ASTNode {
        <<interface>>
        +nodeType: string
        +evaluate(context): boolean
    }

    class BinaryOp {
        +operator: AND | OR
        +left: ASTNode
        +right: ASTNode
    }

    class UnaryOp {
        +operator: NOT
        +operand: ASTNode
    }

    class FieldExpr {
        +field: string
        +operator: string
        +value: Value
    }

    class TextSearch {
        +query: string
        +isPhrase: boolean
    }

    class Value {
        <<interface>>
    }

    class StringValue {
        +value: string
    }

    class RegexValue {
        +pattern: string
        +flags: string
    }

    class GlobValue {
        +pattern: string
    }

    class RangeValue {
        +min: number
        +max: number
        +unit: string
    }

    ASTNode <|-- BinaryOp
    ASTNode <|-- UnaryOp
    ASTNode <|-- FieldExpr
    ASTNode <|-- TextSearch

    BinaryOp --> ASTNode : left
    BinaryOp --> ASTNode : right
    UnaryOp --> ASTNode : operand
    FieldExpr --> Value : value

    Value <|-- StringValue
    Value <|-- RegexValue
    Value <|-- GlobValue
    Value <|-- RangeValue
```

## Node Types

| Node | Purpose | Properties |
|------|---------|------------|
| `BinaryOp` | Combines two expressions | `operator` (AND/OR), `left`, `right` |
| `UnaryOp` | Negates an expression | `operator` (NOT), `operand` |
| `FieldExpr` | Field-specific filter | `field`, `operator`, `value` |
| `TextSearch` | Plain text search | `query`, `isPhrase` |

## Value Types

| Type | Purpose | Example |
|------|---------|---------|
| `StringValue` | Literal string match | `content:"hello"` |
| `RegexValue` | Regex pattern match | `content:/\w+/i` |
| `GlobValue` | Glob pattern match | `path:src/**/*.ts` |
| `RangeValue` | Numeric/date range | `size:1kb..10mb` |

## Example AST

Query: `path:src/*.ts AND content:"useState" NOT test`

```
BinaryOp (AND)
├── FieldExpr
│   ├── field: "path"
│   ├── operator: ":"
│   └── value: GlobValue("src/*.ts")
└── BinaryOp (AND)
    ├── FieldExpr
    │   ├── field: "content"
    │   ├── operator: ":"
    │   └── value: StringValue("useState")
    └── UnaryOp (NOT)
        └── TextSearch
            ├── query: "test"
            └── isPhrase: false
```
