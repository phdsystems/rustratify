//! Lexer for FQL - converts input string into tokens

use fql_common::{Token, TokenKind, Operator, Span, FqlError, ParseError};

/// Lexer that tokenizes FQL input
pub struct Lexer {
    input: String,
    position: usize,
    current_char: Option<char>,
}

impl Lexer {
    /// Create a new lexer from input string
    pub fn new(input: String) -> Self {
        let current_char = input.chars().next();
        Self {
            input,
            position: 0,
            current_char,
        }
    }

    /// Tokenize the entire input into a vector of tokens
    pub fn tokenize(&mut self) -> Result<Vec<Token>, FqlError> {
        let mut tokens = Vec::new();

        loop {
            self.skip_whitespace();

            if self.current_char.is_none() {
                break;
            }

            let token = self.next_token()?;
            tokens.push(token);
        }

        // Add EOF token
        tokens.push(Token {
            kind: TokenKind::Eof,
            value: String::new(),
            span: Span::new(self.position, self.position),
        });

        Ok(tokens)
    }

    /// Get the next token from the input
    fn next_token(&mut self) -> Result<Token, FqlError> {
        self.skip_whitespace();

        let start = self.position;
        let ch = match self.current_char {
            Some(c) => c,
            None => {
                return Ok(Token {
                    kind: TokenKind::Eof,
                    value: String::new(),
                    span: Span::new(self.position, self.position),
                })
            }
        };

        // Single character tokens
        let token = match ch {
            '(' => {
                self.advance();
                Token {
                    kind: TokenKind::OpenParen,
                    value: "(".to_string(),
                    span: Span::new(start, self.position),
                }
            }
            ')' => {
                self.advance();
                Token {
                    kind: TokenKind::CloseParen,
                    value: ")".to_string(),
                    span: Span::new(start, self.position),
                }
            }
            ':' => {
                self.advance();
                Token {
                    kind: TokenKind::Colon,
                    value: ":".to_string(),
                    span: Span::new(start, self.position),
                }
            }
            '"' | '\'' => self.read_string(start)?,
            '/' => self.read_regex(start)?,
            _ if ch.is_ascii_digit() => self.read_number(start)?,
            _ if ch.is_alphabetic() || ch == '_' => self.read_identifier(start)?,
            _ => {
                return Err(FqlError::Parse(ParseError::new(
                    format!("Invalid token: {}", ch),
                    Span::new(start, start + 1),
                )))
            }
        };

        Ok(token)
    }

    /// Skip whitespace characters
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    /// Read an identifier or keyword
    fn read_identifier(&mut self, start: usize) -> Result<Token, FqlError> {
        let mut value = String::new();

        while let Some(ch) = self.current_char {
            if ch.is_alphanumeric() || ch == '_' || ch == '-' {
                value.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        // Check if it's a keyword/operator
        let kind = match value.to_uppercase().as_str() {
            "AND" => TokenKind::Operator(Operator::And),
            "OR" => TokenKind::Operator(Operator::Or),
            "NOT" => TokenKind::Operator(Operator::Not),
            _ => TokenKind::Identifier,
        };

        Ok(Token {
            kind,
            value,
            span: Span::new(start, self.position),
        })
    }

    /// Read a string literal (quoted)
    fn read_string(&mut self, start: usize) -> Result<Token, FqlError> {
        let quote_char = self.current_char.unwrap();
        self.advance(); // skip opening quote

        let mut value = String::new();
        let mut escaped = false;

        loop {
            match self.current_char {
                None => {
                    return Err(FqlError::Parse(ParseError::new(
                        "Unterminated string literal".to_string(),
                        Span::new(start, self.position),
                    )));
                }
                Some(ch) if escaped => {
                    // Handle escape sequences
                    let escaped_char = match ch {
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        '\\' => '\\',
                        '\'' => '\'',
                        '"' => '"',
                        _ => ch,
                    };
                    value.push(escaped_char);
                    escaped = false;
                    self.advance();
                }
                Some('\\') => {
                    escaped = true;
                    self.advance();
                }
                Some(ch) if ch == quote_char => {
                    self.advance(); // skip closing quote
                    break;
                }
                Some(ch) => {
                    value.push(ch);
                    self.advance();
                }
            }
        }

        Ok(Token {
            kind: TokenKind::String,
            value,
            span: Span::new(start, self.position),
        })
    }

    /// Read a regex literal (between forward slashes)
    fn read_regex(&mut self, start: usize) -> Result<Token, FqlError> {
        self.advance(); // skip opening /

        let mut value = String::new();
        let mut escaped = false;

        loop {
            match self.current_char {
                None => {
                    return Err(FqlError::Parse(ParseError::new(
                        "Unterminated regex literal".to_string(),
                        Span::new(start, self.position),
                    )));
                }
                Some(ch) if escaped => {
                    value.push('\\');
                    value.push(ch);
                    escaped = false;
                    self.advance();
                }
                Some('\\') => {
                    escaped = true;
                    self.advance();
                }
                Some('/') => {
                    self.advance(); // skip closing /
                    break;
                }
                Some(ch) => {
                    value.push(ch);
                    self.advance();
                }
            }
        }

        Ok(Token {
            kind: TokenKind::Regex,
            value,
            span: Span::new(start, self.position),
        })
    }

    /// Read a number literal
    fn read_number(&mut self, start: usize) -> Result<Token, FqlError> {
        let mut value = String::new();

        while let Some(ch) = self.current_char {
            if ch.is_ascii_digit() {
                value.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        Ok(Token {
            kind: TokenKind::Number,
            value,
            span: Span::new(start, self.position),
        })
    }

    /// Advance to the next character
    fn advance(&mut self) {
        self.position += 1;
        self.current_char = self.input.chars().nth(self.position);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_simple() {
        let mut lexer = Lexer::new("path:\"*.rs\"".to_string());
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens.len(), 4); // path, :, "*.rs", EOF
    }

    #[test]
    fn test_tokenize_with_operators() {
        let mut lexer = Lexer::new("path:\"*.rs\" AND content:/TODO/".to_string());
        let tokens = lexer.tokenize().unwrap();
        assert!(tokens.iter().any(|t| matches!(t.kind, TokenKind::Operator(Operator::And))));
    }

    // ============= Token Types Tests =============

    #[test]
    fn test_tokenize_identifier() {
        let mut lexer = Lexer::new("path my_field field-name _underscore".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 5); // 4 identifiers + EOF
        assert!(matches!(tokens[0].kind, TokenKind::Identifier));
        assert_eq!(tokens[0].value, "path");
        assert!(matches!(tokens[1].kind, TokenKind::Identifier));
        assert_eq!(tokens[1].value, "my_field");
        assert!(matches!(tokens[2].kind, TokenKind::Identifier));
        assert_eq!(tokens[2].value, "field-name");
        assert!(matches!(tokens[3].kind, TokenKind::Identifier));
        assert_eq!(tokens[3].value, "_underscore");
    }

    #[test]
    fn test_tokenize_string_double_quotes() {
        let mut lexer = Lexer::new("\"hello world\"".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 2); // string + EOF
        assert!(matches!(tokens[0].kind, TokenKind::String));
        assert_eq!(tokens[0].value, "hello world");
    }

    #[test]
    fn test_tokenize_string_single_quotes() {
        let mut lexer = Lexer::new("'hello world'".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 2); // string + EOF
        assert!(matches!(tokens[0].kind, TokenKind::String));
        assert_eq!(tokens[0].value, "hello world");
    }

    #[test]
    fn test_tokenize_regex() {
        let mut lexer = Lexer::new("/[a-z]+/".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 2); // regex + EOF
        assert!(matches!(tokens[0].kind, TokenKind::Regex));
        assert_eq!(tokens[0].value, "[a-z]+");
    }

    #[test]
    fn test_tokenize_number() {
        let mut lexer = Lexer::new("42 123 0 999".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 5); // 4 numbers + EOF
        assert!(matches!(tokens[0].kind, TokenKind::Number));
        assert_eq!(tokens[0].value, "42");
        assert!(matches!(tokens[1].kind, TokenKind::Number));
        assert_eq!(tokens[1].value, "123");
        assert!(matches!(tokens[2].kind, TokenKind::Number));
        assert_eq!(tokens[2].value, "0");
        assert!(matches!(tokens[3].kind, TokenKind::Number));
        assert_eq!(tokens[3].value, "999");
    }

    #[test]
    fn test_tokenize_colon() {
        let mut lexer = Lexer::new("field:value".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 4); // identifier, colon, identifier, EOF
        assert!(matches!(tokens[1].kind, TokenKind::Colon));
        assert_eq!(tokens[1].value, ":");
    }

    #[test]
    fn test_tokenize_parentheses() {
        let mut lexer = Lexer::new("(a)".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 4); // open, identifier, close, EOF
        assert!(matches!(tokens[0].kind, TokenKind::OpenParen));
        assert_eq!(tokens[0].value, "(");
        assert!(matches!(tokens[2].kind, TokenKind::CloseParen));
        assert_eq!(tokens[2].value, ")");
    }

    // ============= Operators Tests =============

    #[test]
    fn test_tokenize_and_operator() {
        // Test case insensitive variants
        let mut lexer = Lexer::new("AND and And".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 4); // 3 ANDs + EOF
        assert!(matches!(tokens[0].kind, TokenKind::Operator(Operator::And)));
        assert_eq!(tokens[0].value, "AND");
        assert!(matches!(tokens[1].kind, TokenKind::Operator(Operator::And)));
        assert_eq!(tokens[1].value, "and");
        assert!(matches!(tokens[2].kind, TokenKind::Operator(Operator::And)));
        assert_eq!(tokens[2].value, "And");
    }

    #[test]
    fn test_tokenize_or_operator() {
        // Test case insensitive variants
        let mut lexer = Lexer::new("OR or Or".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 4); // 3 ORs + EOF
        assert!(matches!(tokens[0].kind, TokenKind::Operator(Operator::Or)));
        assert_eq!(tokens[0].value, "OR");
        assert!(matches!(tokens[1].kind, TokenKind::Operator(Operator::Or)));
        assert_eq!(tokens[1].value, "or");
        assert!(matches!(tokens[2].kind, TokenKind::Operator(Operator::Or)));
        assert_eq!(tokens[2].value, "Or");
    }

    #[test]
    fn test_tokenize_not_operator() {
        // Test case insensitive variants
        let mut lexer = Lexer::new("NOT not Not".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 4); // 3 NOTs + EOF
        assert!(matches!(tokens[0].kind, TokenKind::Operator(Operator::Not)));
        assert_eq!(tokens[0].value, "NOT");
        assert!(matches!(tokens[1].kind, TokenKind::Operator(Operator::Not)));
        assert_eq!(tokens[1].value, "not");
        assert!(matches!(tokens[2].kind, TokenKind::Operator(Operator::Not)));
        assert_eq!(tokens[2].value, "Not");
    }

    // ============= Edge Cases Tests =============

    #[test]
    fn test_tokenize_empty_input() {
        let mut lexer = Lexer::new("".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 1); // Only EOF
        assert!(matches!(tokens[0].kind, TokenKind::Eof));
    }

    #[test]
    fn test_tokenize_whitespace_only() {
        let mut lexer = Lexer::new("   \t\n  ".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 1); // Only EOF
        assert!(matches!(tokens[0].kind, TokenKind::Eof));
    }

    #[test]
    fn test_tokenize_escaped_quotes_in_string() {
        // Test double quotes with escaped quotes
        let mut lexer = Lexer::new("\"hello \\\"world\\\"\"".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 2); // string + EOF
        assert!(matches!(tokens[0].kind, TokenKind::String));
        assert_eq!(tokens[0].value, "hello \"world\"");

        // Test single quotes with escaped quotes
        let mut lexer = Lexer::new("'hello \\'world\\''".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 2); // string + EOF
        assert!(matches!(tokens[0].kind, TokenKind::String));
        assert_eq!(tokens[0].value, "hello 'world'");
    }

    #[test]
    fn test_tokenize_escape_sequences() {
        let mut lexer = Lexer::new("\"line1\\nline2\\ttab\\rcarriage\"".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 2); // string + EOF
        assert!(matches!(tokens[0].kind, TokenKind::String));
        assert_eq!(tokens[0].value, "line1\nline2\ttab\rcarriage");

        // Test escaped backslash
        let mut lexer = Lexer::new("\"path\\\\to\\\\file\"".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 2); // string + EOF
        assert!(matches!(tokens[0].kind, TokenKind::String));
        assert_eq!(tokens[0].value, "path\\to\\file");
    }

    #[test]
    fn test_tokenize_escaped_slash_in_regex() {
        let mut lexer = Lexer::new("/path\\/to\\/file/".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 2); // regex + EOF
        assert!(matches!(tokens[0].kind, TokenKind::Regex));
        assert_eq!(tokens[0].value, "path\\/to\\/file");
    }

    #[test]
    fn test_unterminated_string_error() {
        let mut lexer = Lexer::new("\"hello world".to_string());
        let result = lexer.tokenize();

        assert!(result.is_err());
        if let Err(FqlError::Parse(err)) = result {
            assert!(err.message.contains("Unterminated string literal"));
        } else {
            panic!("Expected ParseError for unterminated string");
        }
    }

    #[test]
    fn test_unterminated_regex_error() {
        let mut lexer = Lexer::new("/pattern".to_string());
        let result = lexer.tokenize();

        assert!(result.is_err());
        if let Err(FqlError::Parse(err)) = result {
            assert!(err.message.contains("Unterminated regex literal"));
        } else {
            panic!("Expected ParseError for unterminated regex");
        }
    }

    #[test]
    fn test_invalid_character_error() {
        let mut lexer = Lexer::new("path @ value".to_string());
        let result = lexer.tokenize();

        assert!(result.is_err());
        if let Err(FqlError::Parse(err)) = result {
            assert!(err.message.contains("Invalid token"));
        } else {
            panic!("Expected ParseError for invalid character");
        }
    }

    // ============= Complex Queries Tests =============

    #[test]
    fn test_tokenize_complex_query() {
        let mut lexer = Lexer::new(
            "path:\"src/*.rs\" AND (content:/TODO/ OR content:/FIXME/) AND NOT path:\"/test/\""
                .to_string(),
        );
        let tokens = lexer.tokenize().unwrap();

        // Verify the structure: path : "src/*.rs" AND ( content : /TODO/ OR content : /FIXME/ ) AND NOT path : "/test/" EOF
        assert_eq!(tokens.len(), 19);

        // Verify key tokens
        assert!(matches!(tokens[0].kind, TokenKind::Identifier));
        assert_eq!(tokens[0].value, "path");
        assert!(matches!(tokens[1].kind, TokenKind::Colon));
        assert!(matches!(tokens[2].kind, TokenKind::String));
        assert!(matches!(tokens[3].kind, TokenKind::Operator(Operator::And)));
        assert!(matches!(tokens[4].kind, TokenKind::OpenParen));
        assert!(matches!(tokens[8].kind, TokenKind::Operator(Operator::Or)));
        assert!(matches!(tokens[12].kind, TokenKind::CloseParen));
        assert!(matches!(tokens[13].kind, TokenKind::Operator(Operator::And)));
        assert!(matches!(tokens[14].kind, TokenKind::Operator(Operator::Not)));
        assert!(matches!(tokens[18].kind, TokenKind::Eof));
    }

    #[test]
    fn test_tokenize_nested_parentheses() {
        let mut lexer = Lexer::new("((a AND b) OR (c AND d))".to_string());
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 14); // (( a AND b ) OR ( c AND d )) EOF

        // Verify structure
        assert!(matches!(tokens[0].kind, TokenKind::OpenParen));
        assert!(matches!(tokens[1].kind, TokenKind::OpenParen));
        assert!(matches!(tokens[2].kind, TokenKind::Identifier));
        assert_eq!(tokens[2].value, "a");
        assert!(matches!(tokens[3].kind, TokenKind::Operator(Operator::And)));
        assert!(matches!(tokens[4].kind, TokenKind::Identifier));
        assert_eq!(tokens[4].value, "b");
        assert!(matches!(tokens[5].kind, TokenKind::CloseParen));
        assert!(matches!(tokens[6].kind, TokenKind::Operator(Operator::Or)));
        assert!(matches!(tokens[7].kind, TokenKind::OpenParen));
        assert!(matches!(tokens[8].kind, TokenKind::Identifier));
        assert_eq!(tokens[8].value, "c");
        assert!(matches!(tokens[9].kind, TokenKind::Operator(Operator::And)));
        assert!(matches!(tokens[10].kind, TokenKind::Identifier));
        assert_eq!(tokens[10].value, "d");
        assert!(matches!(tokens[11].kind, TokenKind::CloseParen));
        assert!(matches!(tokens[12].kind, TokenKind::CloseParen));
        assert!(matches!(tokens[13].kind, TokenKind::Eof));
    }

    // ============= Span Verification Tests =============

    #[test]
    fn test_token_spans_are_correct() {
        let input = "path:\"test\"".to_string();
        let mut lexer = Lexer::new(input.clone());
        let tokens = lexer.tokenize().unwrap();

        // path: span should be [0, 4)
        assert_eq!(tokens[0].span.start, 0);
        assert_eq!(tokens[0].span.end, 4);
        assert_eq!(&input[tokens[0].span.start..tokens[0].span.end], "path");

        // colon: span should be [4, 5)
        assert_eq!(tokens[1].span.start, 4);
        assert_eq!(tokens[1].span.end, 5);
        assert_eq!(&input[tokens[1].span.start..tokens[1].span.end], ":");

        // string: span should be [5, 11) - includes quotes
        assert_eq!(tokens[2].span.start, 5);
        assert_eq!(tokens[2].span.end, 11);
        assert_eq!(&input[tokens[2].span.start..tokens[2].span.end], "\"test\"");

        // Test with whitespace
        let input = "a AND b".to_string();
        let mut lexer = Lexer::new(input.clone());
        let tokens = lexer.tokenize().unwrap();

        // a: span [0, 1)
        assert_eq!(tokens[0].span.start, 0);
        assert_eq!(tokens[0].span.end, 1);

        // AND: span [2, 5) - after space
        assert_eq!(tokens[1].span.start, 2);
        assert_eq!(tokens[1].span.end, 5);
        assert_eq!(&input[tokens[1].span.start..tokens[1].span.end], "AND");

        // b: span [6, 7) - after space
        assert_eq!(tokens[2].span.start, 6);
        assert_eq!(tokens[2].span.end, 7);
    }
}
