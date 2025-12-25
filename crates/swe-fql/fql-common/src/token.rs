use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TokenKind {
    Identifier,
    String,
    Regex,
    Number,
    Operator(Operator),
    Field,
    Colon,
    OpenParen,
    CloseParen,
    Glob,
    Eof,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Operator {
    And,
    Or,
    Not,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Token {
    pub kind: TokenKind,
    pub value: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Token {
    pub fn new(kind: TokenKind, value: String, start: usize, end: usize) -> Self {
        Self {
            kind,
            value,
            span: Span { start, end },
        }
    }
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// Returns the length of the span
    pub fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Returns true if the span is empty
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_span_new() {
        let span = Span::new(0, 10);
        assert_eq!(span.start, 0);
        assert_eq!(span.end, 10);
    }

    #[test]
    fn test_span_len() {
        let span = Span::new(5, 15);
        assert_eq!(span.len(), 10);
    }

    #[test]
    fn test_span_is_empty() {
        let empty_span = Span::new(5, 5);
        assert!(empty_span.is_empty());

        let non_empty = Span::new(0, 1);
        assert!(!non_empty.is_empty());
    }

    #[test]
    fn test_token_new() {
        let token = Token::new(TokenKind::Identifier, "test".to_string(), 0, 4);
        assert_eq!(token.kind, TokenKind::Identifier);
        assert_eq!(token.value, "test");
        assert_eq!(token.span.start, 0);
        assert_eq!(token.span.end, 4);
    }

    #[test]
    fn test_token_kinds() {
        // Test all token kinds
        let kinds = vec![
            TokenKind::Identifier,
            TokenKind::String,
            TokenKind::Regex,
            TokenKind::Number,
            TokenKind::Operator(Operator::And),
            TokenKind::Operator(Operator::Or),
            TokenKind::Operator(Operator::Not),
            TokenKind::Field,
            TokenKind::Colon,
            TokenKind::OpenParen,
            TokenKind::CloseParen,
            TokenKind::Glob,
            TokenKind::Eof,
        ];

        for kind in kinds {
            let token = Token::new(kind.clone(), "".to_string(), 0, 0);
            assert_eq!(token.kind, kind);
        }
    }

    #[test]
    fn test_operator_equality() {
        assert_eq!(Operator::And, Operator::And);
        assert_eq!(Operator::Or, Operator::Or);
        assert_eq!(Operator::Not, Operator::Not);
        assert_ne!(Operator::And, Operator::Or);
    }

    #[test]
    fn test_token_clone() {
        let token = Token::new(TokenKind::String, "hello".to_string(), 0, 5);
        let cloned = token.clone();
        assert_eq!(token, cloned);
    }

    #[test]
    fn test_span_serialization() {
        let span = Span::new(10, 20);
        let json = serde_json::to_string(&span).unwrap();
        let deserialized: Span = serde_json::from_str(&json).unwrap();
        assert_eq!(span, deserialized);
    }

    #[test]
    fn test_token_serialization() {
        let token = Token::new(TokenKind::Identifier, "foo".to_string(), 0, 3);
        let json = serde_json::to_string(&token).unwrap();
        let deserialized: Token = serde_json::from_str(&json).unwrap();
        assert_eq!(token, deserialized);
    }
}
