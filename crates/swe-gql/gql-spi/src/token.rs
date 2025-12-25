//! Token types for GQL lexical analysis
//!
//! Following the SEA pattern, token types are in SPI as they define
//! the contract between lexer and parser.

use serde::{Deserialize, Serialize};

use crate::Span;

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
