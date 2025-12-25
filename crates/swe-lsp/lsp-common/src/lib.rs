//! LSP Common - Shared types for the LSP module

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// LSP error types
#[derive(Error, Debug)]
pub enum LspError {
    #[error("Server not started: {0}")]
    ServerNotStarted(String),

    #[error("Server not initialized")]
    NotInitialized,

    #[error("IO error: {0}")]
    Io(String),

    #[error("JSON error: {0}")]
    Json(String),

    #[error("Protocol error: {0}")]
    Protocol(String),

    #[error("Request timeout")]
    Timeout,

    #[error("Server not found for language: {0}")]
    ServerNotFound(String),
}

/// A position in a text document (0-indexed)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Position {
    pub line: u32,
    pub character: u32,
}

impl Position {
    pub fn new(line: u32, character: u32) -> Self {
        Self { line, character }
    }
}

/// A range in a text document
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

impl Range {
    pub fn new(start: Position, end: Position) -> Self {
        Self { start, end }
    }

    pub fn single_line(line: u32, start_char: u32, end_char: u32) -> Self {
        Self {
            start: Position::new(line, start_char),
            end: Position::new(line, end_char),
        }
    }
}

/// A location in a text document
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Location {
    pub uri: String,
    pub range: Range,
}

/// Diagnostic severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Information,
    Hint,
}

impl fmt::Display for DiagnosticSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DiagnosticSeverity::Error => write!(f, "Error"),
            DiagnosticSeverity::Warning => write!(f, "Warning"),
            DiagnosticSeverity::Information => write!(f, "Info"),
            DiagnosticSeverity::Hint => write!(f, "Hint"),
        }
    }
}

/// A diagnostic message (error, warning, etc.)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub range: Range,
    pub severity: Option<DiagnosticSeverity>,
    pub code: Option<String>,
    pub source: Option<String>,
    pub message: String,
}

/// Completion item kind
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompletionItemKind {
    Text,
    Method,
    Function,
    Constructor,
    Field,
    Variable,
    Class,
    Interface,
    Module,
    Property,
    Unit,
    Value,
    Enum,
    Keyword,
    Snippet,
    Color,
    File,
    Reference,
    Folder,
    EnumMember,
    Constant,
    Struct,
    Event,
    Operator,
    TypeParameter,
}

impl fmt::Display for CompletionItemKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

/// A completion item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionItem {
    pub label: String,
    pub kind: Option<CompletionItemKind>,
    pub detail: Option<String>,
    pub documentation: Option<String>,
    pub insert_text: Option<String>,
    pub sort_text: Option<String>,
}

/// Hover information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hover {
    pub contents: String,
    pub range: Option<Range>,
}

/// A text edit for document changes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextEdit {
    pub range: Range,
    pub new_text: String,
}

/// Symbol kind for document symbols
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SymbolKind {
    File,
    Module,
    Namespace,
    Package,
    Class,
    Method,
    Property,
    Field,
    Constructor,
    Enum,
    Interface,
    Function,
    Variable,
    Constant,
    String,
    Number,
    Boolean,
    Array,
    Object,
    Key,
    Null,
    EnumMember,
    Struct,
    Event,
    Operator,
    TypeParameter,
}

/// A document symbol
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentSymbol {
    pub name: String,
    pub kind: SymbolKind,
    pub range: Range,
    pub selection_range: Range,
    pub detail: Option<String>,
    pub children: Vec<DocumentSymbol>,
}

/// Server capabilities
#[derive(Debug, Clone, Default)]
pub struct ServerCapabilities {
    pub completion: bool,
    pub hover: bool,
    pub signature_help: bool,
    pub definition: bool,
    pub references: bool,
    pub document_highlight: bool,
    pub document_symbol: bool,
    pub code_action: bool,
    pub formatting: bool,
    pub rename: bool,
    pub diagnostics: bool,
}

impl ServerCapabilities {
    pub fn all() -> Self {
        Self {
            completion: true,
            hover: true,
            signature_help: true,
            definition: true,
            references: true,
            document_highlight: true,
            document_symbol: true,
            code_action: true,
            formatting: true,
            rename: true,
            diagnostics: true,
        }
    }
}

/// Configuration for a language server
#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub file_extensions: Vec<String>,
    pub root_patterns: Vec<String>,
    pub enabled: bool,
}

impl ServerConfig {
    pub fn new(name: impl Into<String>, command: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            command: command.into(),
            args: Vec::new(),
            file_extensions: Vec::new(),
            root_patterns: Vec::new(),
            enabled: true,
        }
    }

    pub fn with_args(mut self, args: Vec<String>) -> Self {
        self.args = args;
        self
    }

    pub fn with_extensions(mut self, extensions: Vec<&str>) -> Self {
        self.file_extensions = extensions.into_iter().map(String::from).collect();
        self
    }

    pub fn with_root_patterns(mut self, patterns: Vec<&str>) -> Self {
        self.root_patterns = patterns.into_iter().map(String::from).collect();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Position tests
    #[test]
    fn test_position_new() {
        let pos = Position::new(10, 20);
        assert_eq!(pos.line, 10);
        assert_eq!(pos.character, 20);
    }

    #[test]
    fn test_position_default() {
        let pos = Position::default();
        assert_eq!(pos.line, 0);
        assert_eq!(pos.character, 0);
    }

    #[test]
    fn test_position_equality() {
        let pos1 = Position::new(5, 10);
        let pos2 = Position::new(5, 10);
        let pos3 = Position::new(5, 11);
        assert_eq!(pos1, pos2);
        assert_ne!(pos1, pos3);
    }

    #[test]
    fn test_position_clone() {
        let pos1 = Position::new(5, 10);
        let pos2 = pos1;
        assert_eq!(pos1, pos2);
    }

    // Range tests
    #[test]
    fn test_range_new() {
        let start = Position::new(1, 0);
        let end = Position::new(1, 10);
        let range = Range::new(start, end);
        assert_eq!(range.start, start);
        assert_eq!(range.end, end);
    }

    #[test]
    fn test_range_single_line() {
        let range = Range::single_line(5, 10, 20);
        assert_eq!(range.start.line, 5);
        assert_eq!(range.start.character, 10);
        assert_eq!(range.end.line, 5);
        assert_eq!(range.end.character, 20);
    }

    #[test]
    fn test_range_default() {
        let range = Range::default();
        assert_eq!(range.start, Position::default());
        assert_eq!(range.end, Position::default());
    }

    #[test]
    fn test_range_multiline() {
        let range = Range::new(Position::new(1, 5), Position::new(10, 0));
        assert_eq!(range.start.line, 1);
        assert_eq!(range.end.line, 10);
    }

    // Location tests
    #[test]
    fn test_location() {
        let loc = Location {
            uri: "file:///test.rs".to_string(),
            range: Range::single_line(10, 0, 5),
        };
        assert_eq!(loc.uri, "file:///test.rs");
        assert_eq!(loc.range.start.line, 10);
    }

    // DiagnosticSeverity tests
    #[test]
    fn test_diagnostic_severity_display() {
        assert_eq!(DiagnosticSeverity::Error.to_string(), "Error");
        assert_eq!(DiagnosticSeverity::Warning.to_string(), "Warning");
        assert_eq!(DiagnosticSeverity::Information.to_string(), "Info");
        assert_eq!(DiagnosticSeverity::Hint.to_string(), "Hint");
    }

    #[test]
    fn test_diagnostic_severity_equality() {
        assert_eq!(DiagnosticSeverity::Error, DiagnosticSeverity::Error);
        assert_ne!(DiagnosticSeverity::Error, DiagnosticSeverity::Warning);
    }

    // Diagnostic tests
    #[test]
    fn test_diagnostic_creation() {
        let diag = Diagnostic {
            range: Range::single_line(5, 0, 10),
            severity: Some(DiagnosticSeverity::Error),
            code: Some("E0001".to_string()),
            source: Some("rust-analyzer".to_string()),
            message: "undefined variable".to_string(),
        };
        assert_eq!(diag.message, "undefined variable");
        assert_eq!(diag.severity, Some(DiagnosticSeverity::Error));
        assert_eq!(diag.code, Some("E0001".to_string()));
    }

    #[test]
    fn test_diagnostic_without_optional_fields() {
        let diag = Diagnostic {
            range: Range::default(),
            severity: None,
            code: None,
            source: None,
            message: "error".to_string(),
        };
        assert!(diag.severity.is_none());
        assert!(diag.code.is_none());
    }

    // CompletionItemKind tests
    #[test]
    fn test_completion_item_kind_display() {
        assert_eq!(CompletionItemKind::Function.to_string(), "Function");
        assert_eq!(CompletionItemKind::Variable.to_string(), "Variable");
        assert_eq!(CompletionItemKind::Class.to_string(), "Class");
    }

    // CompletionItem tests
    #[test]
    fn test_completion_item() {
        let item = CompletionItem {
            label: "my_function".to_string(),
            kind: Some(CompletionItemKind::Function),
            detail: Some("fn my_function()".to_string()),
            documentation: Some("Does something".to_string()),
            insert_text: Some("my_function()".to_string()),
            sort_text: Some("0000".to_string()),
        };
        assert_eq!(item.label, "my_function");
        assert_eq!(item.kind, Some(CompletionItemKind::Function));
    }

    // Hover tests
    #[test]
    fn test_hover() {
        let hover = Hover {
            contents: "fn main()".to_string(),
            range: Some(Range::single_line(5, 0, 4)),
        };
        assert_eq!(hover.contents, "fn main()");
        assert!(hover.range.is_some());
    }

    #[test]
    fn test_hover_without_range() {
        let hover = Hover {
            contents: "documentation".to_string(),
            range: None,
        };
        assert!(hover.range.is_none());
    }

    // TextEdit tests
    #[test]
    fn test_text_edit() {
        let edit = TextEdit {
            range: Range::single_line(5, 0, 10),
            new_text: "replacement".to_string(),
        };
        assert_eq!(edit.new_text, "replacement");
        assert_eq!(edit.range.start.line, 5);
    }

    // DocumentSymbol tests
    #[test]
    fn test_document_symbol() {
        let symbol = DocumentSymbol {
            name: "main".to_string(),
            kind: SymbolKind::Function,
            range: Range::new(Position::new(0, 0), Position::new(10, 1)),
            selection_range: Range::single_line(0, 3, 7),
            detail: Some("fn main()".to_string()),
            children: vec![],
        };
        assert_eq!(symbol.name, "main");
        assert_eq!(symbol.kind, SymbolKind::Function);
    }

    #[test]
    fn test_document_symbol_with_children() {
        let child = DocumentSymbol {
            name: "inner".to_string(),
            kind: SymbolKind::Variable,
            range: Range::single_line(5, 0, 10),
            selection_range: Range::single_line(5, 4, 9),
            detail: None,
            children: vec![],
        };
        let parent = DocumentSymbol {
            name: "outer".to_string(),
            kind: SymbolKind::Function,
            range: Range::new(Position::new(0, 0), Position::new(10, 1)),
            selection_range: Range::single_line(0, 3, 8),
            detail: None,
            children: vec![child],
        };
        assert_eq!(parent.children.len(), 1);
        assert_eq!(parent.children[0].name, "inner");
    }

    // ServerCapabilities tests
    #[test]
    fn test_server_capabilities_default() {
        let caps = ServerCapabilities::default();
        assert!(!caps.completion);
        assert!(!caps.hover);
    }

    #[test]
    fn test_server_capabilities_all() {
        let caps = ServerCapabilities::all();
        assert!(caps.completion);
        assert!(caps.hover);
        assert!(caps.definition);
        assert!(caps.references);
        assert!(caps.formatting);
        assert!(caps.diagnostics);
    }

    // ServerConfig tests
    #[test]
    fn test_server_config_new() {
        let config = ServerConfig::new("test-server", "test-cmd");
        assert_eq!(config.name, "test-server");
        assert_eq!(config.command, "test-cmd");
        assert!(config.args.is_empty());
        assert!(config.enabled);
    }

    #[test]
    fn test_server_config_builder() {
        let config = ServerConfig::new("rust-analyzer", "rust-analyzer")
            .with_args(vec!["--stdio".to_string()])
            .with_extensions(vec!["rs"])
            .with_root_patterns(vec!["Cargo.toml", "rust-project.json"]);

        assert_eq!(config.name, "rust-analyzer");
        assert_eq!(config.args, vec!["--stdio"]);
        assert!(config.file_extensions.contains(&"rs".to_string()));
        assert!(config.root_patterns.contains(&"Cargo.toml".to_string()));
    }

    #[test]
    fn test_server_config_multiple_extensions() {
        let config = ServerConfig::new("typescript", "tsserver")
            .with_extensions(vec!["ts", "tsx", "js", "jsx"]);

        assert_eq!(config.file_extensions.len(), 4);
        assert!(config.file_extensions.contains(&"tsx".to_string()));
    }

    // LspError tests
    #[test]
    fn test_lsp_error_display() {
        let err = LspError::ServerNotStarted("connection refused".to_string());
        assert!(err.to_string().contains("connection refused"));

        let err = LspError::NotInitialized;
        assert!(err.to_string().contains("not initialized"));

        let err = LspError::Timeout;
        assert!(err.to_string().contains("timeout"));
    }

    #[test]
    fn test_lsp_error_variants() {
        let _ = LspError::Io("io error".to_string());
        let _ = LspError::Json("parse error".to_string());
        let _ = LspError::Protocol("invalid message".to_string());
        let _ = LspError::ServerNotFound("python".to_string());
    }
}
