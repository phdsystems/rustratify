//! Token types for GQL lexical analysis

use serde::{Deserialize, Serialize};

/// Span represents a range in the source text
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    pub fn len(&self) -> usize {
        self.end - self.start
    }

    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }
}

/// Token kinds for GQL
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TokenKind {
    // SQL Keywords
    Select,
    From,
    Where,
    Insert,
    Into,
    Update,
    Delete,
    Set,
    Values,
    Order,
    By,
    Asc,
    Desc,
    Limit,
    Offset,
    As,

    // Boolean operators
    And,
    Or,
    Not,

    // Comparison keywords
    Between,
    In,
    Like,
    Is,
    Null,

    // Git-specific keywords
    Rebase,
    On,
    Stash,
    Push,
    Pull,
    Fetch,
    Force,
    Prune,
    Pop,
    Apply,
    CherryPick,
    Bisect,
    Merge,
    Checkout,
    Reset,

    // Table names (Git entities)
    Commits,
    Branches,
    Tags,
    Diff,
    Blame,
    Status,
    Log,
    Remotes,
    Stashes,
    Files,

    // Literals
    Identifier(String),
    String(String),
    Number(i64),
    Float(f64),
    Date(String),
    CommitRef(String),
    True,
    False,

    // Operators
    Equals,        // =
    NotEquals,     // != or <>
    LessThan,      // <
    GreaterThan,   // >
    LessOrEqual,   // <=
    GreaterOrEqual,// >=

    // Delimiters
    Comma,         // ,
    Semicolon,     // ;
    Colon,         // :
    Dot,           // .
    Star,          // *
    OpenParen,     // (
    CloseParen,    // )
    OpenBracket,   // [
    CloseBracket,  // ]

    // Special
    Eof,
    Whitespace,
    Newline,
}

/// A token with its kind, value, and position
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    pub literal: String,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span, literal: impl Into<String>) -> Self {
        Self {
            kind,
            span,
            literal: literal.into(),
        }
    }

    pub fn eof(position: usize) -> Self {
        Self {
            kind: TokenKind::Eof,
            span: Span::new(position, position),
            literal: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_span_new() {
        let span = Span::new(0, 5);
        assert_eq!(span.start, 0);
        assert_eq!(span.end, 5);
        assert_eq!(span.len(), 5);
    }

    #[test]
    fn test_span_empty() {
        let span = Span::new(3, 3);
        assert!(span.is_empty());
    }

    #[test]
    fn test_token_new() {
        let token = Token::new(
            TokenKind::Select,
            Span::new(0, 6),
            "SELECT",
        );
        assert_eq!(token.kind, TokenKind::Select);
        assert_eq!(token.literal, "SELECT");
    }

    #[test]
    fn test_token_eof() {
        let token = Token::eof(100);
        assert_eq!(token.kind, TokenKind::Eof);
        assert_eq!(token.span.start, 100);
    }
}
