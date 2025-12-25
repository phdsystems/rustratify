//! GQL Lexer - Tokenizes query strings

use gql_common::{GqlError, Result, Span, Token, TokenKind};

/// Lexer for GQL queries
pub struct Lexer {
    input: Vec<char>,
    position: usize,
    read_position: usize,
    ch: Option<char>,
}

impl Lexer {
    /// Create a new lexer for the given input
    pub fn new(input: &str) -> Self {
        let chars: Vec<char> = input.chars().collect();
        let ch = chars.first().copied();
        Self {
            input: chars,
            position: 0,
            read_position: 1,
            ch,
        }
    }

    /// Tokenize the entire input
    pub fn tokenize(&mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();

        loop {
            let token = self.next_token()?;
            let is_eof = token.kind == TokenKind::Eof;
            tokens.push(token);
            if is_eof {
                break;
            }
        }

        Ok(tokens)
    }

    /// Get the next token
    pub fn next_token(&mut self) -> Result<Token> {
        self.skip_whitespace();

        let start = self.position;
        let token = match self.ch {
            None => Token::eof(self.position),
            Some(ch) => match ch {
                // Single character tokens
                ',' => self.single_char_token(TokenKind::Comma),
                ';' => self.single_char_token(TokenKind::Semicolon),
                ':' => self.single_char_token(TokenKind::Colon),
                '.' => self.single_char_token(TokenKind::Dot),
                '*' => self.single_char_token(TokenKind::Star),
                '(' => self.single_char_token(TokenKind::OpenParen),
                ')' => self.single_char_token(TokenKind::CloseParen),
                '[' => self.single_char_token(TokenKind::OpenBracket),
                ']' => self.single_char_token(TokenKind::CloseBracket),

                // Comparison operators
                '=' => self.single_char_token(TokenKind::Equals),
                '<' => self.read_less_than(),
                '>' => self.read_greater_than(),
                '!' => self.read_not_equals()?,

                // String literals
                '\'' | '"' => self.read_string()?,

                // Numbers
                c if c.is_ascii_digit() => self.read_number()?,
                '-' if self.peek_char().map(|c| c.is_ascii_digit()).unwrap_or(false) => {
                    self.read_number()?
                }

                // Identifiers and keywords
                c if c.is_alphabetic() || c == '_' => self.read_identifier(),

                _ => {
                    return Err(GqlError::parse(
                        format!("unexpected character: {}", ch),
                        Span::new(start, start + 1),
                    ))
                }
            },
        };

        Ok(token)
    }

    fn single_char_token(&mut self, kind: TokenKind) -> Token {
        let start = self.position;
        let ch = self.ch.unwrap();
        self.advance();
        Token::new(kind, Span::new(start, self.position), ch.to_string())
    }

    fn read_less_than(&mut self) -> Token {
        let start = self.position;
        self.advance();
        if self.ch == Some('=') {
            self.advance();
            Token::new(TokenKind::LessOrEqual, Span::new(start, self.position), "<=")
        } else if self.ch == Some('>') {
            self.advance();
            Token::new(TokenKind::NotEquals, Span::new(start, self.position), "<>")
        } else {
            Token::new(TokenKind::LessThan, Span::new(start, self.position), "<")
        }
    }

    fn read_greater_than(&mut self) -> Token {
        let start = self.position;
        self.advance();
        if self.ch == Some('=') {
            self.advance();
            Token::new(TokenKind::GreaterOrEqual, Span::new(start, self.position), ">=")
        } else {
            Token::new(TokenKind::GreaterThan, Span::new(start, self.position), ">")
        }
    }

    fn read_not_equals(&mut self) -> Result<Token> {
        let start = self.position;
        self.advance();
        if self.ch == Some('=') {
            self.advance();
            Ok(Token::new(TokenKind::NotEquals, Span::new(start, self.position), "!="))
        } else {
            Err(GqlError::parse(
                "expected '=' after '!'",
                Span::new(start, self.position),
            ))
        }
    }

    fn read_string(&mut self) -> Result<Token> {
        let start = self.position;
        let quote = self.ch.unwrap();
        self.advance(); // consume opening quote

        let mut value = String::new();
        while let Some(ch) = self.ch {
            if ch == quote {
                self.advance(); // consume closing quote
                return Ok(Token::new(
                    TokenKind::String(value.clone()),
                    Span::new(start, self.position),
                    value,
                ));
            } else if ch == '\\' {
                self.advance();
                if let Some(escaped) = self.ch {
                    let c = match escaped {
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        '\\' => '\\',
                        '\'' => '\'',
                        '"' => '"',
                        _ => escaped,
                    };
                    value.push(c);
                    self.advance();
                }
            } else {
                value.push(ch);
                self.advance();
            }
        }

        Err(GqlError::parse(
            "unterminated string literal",
            Span::new(start, self.position),
        ))
    }

    fn read_number(&mut self) -> Result<Token> {
        let start = self.position;
        let mut value = String::new();
        let mut is_float = false;

        // Handle negative sign
        if self.ch == Some('-') {
            value.push('-');
            self.advance();
        }

        // Read digits
        while let Some(ch) = self.ch {
            if ch.is_ascii_digit() {
                value.push(ch);
                self.advance();
            } else if ch == '.' && !is_float {
                is_float = true;
                value.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        let span = Span::new(start, self.position);
        if is_float {
            let n: f64 = value.parse().map_err(|_| {
                GqlError::parse(format!("invalid float: {}", value), span)
            })?;
            Ok(Token::new(TokenKind::Float(n), span, value))
        } else {
            let n: i64 = value.parse().map_err(|_| {
                GqlError::parse(format!("invalid integer: {}", value), span)
            })?;
            Ok(Token::new(TokenKind::Number(n), span, value))
        }
    }

    fn read_identifier(&mut self) -> Token {
        let start = self.position;
        let mut value = String::new();

        while let Some(ch) = self.ch {
            if ch.is_alphanumeric() || ch == '_' {
                value.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        let span = Span::new(start, self.position);
        let kind = self.keyword_or_identifier(&value);
        Token::new(kind, span, value)
    }

    fn keyword_or_identifier(&self, value: &str) -> TokenKind {
        match value.to_uppercase().as_str() {
            // SQL keywords
            "SELECT" => TokenKind::Select,
            "FROM" => TokenKind::From,
            "WHERE" => TokenKind::Where,
            "INSERT" => TokenKind::Insert,
            "INTO" => TokenKind::Into,
            "UPDATE" => TokenKind::Update,
            "DELETE" => TokenKind::Delete,
            "SET" => TokenKind::Set,
            "VALUES" => TokenKind::Values,
            "ORDER" => TokenKind::Order,
            "BY" => TokenKind::By,
            "ASC" => TokenKind::Asc,
            "DESC" => TokenKind::Desc,
            "LIMIT" => TokenKind::Limit,
            "OFFSET" => TokenKind::Offset,
            "AS" => TokenKind::As,
            "AND" => TokenKind::And,
            "OR" => TokenKind::Or,
            "NOT" => TokenKind::Not,
            "BETWEEN" => TokenKind::Between,
            "IN" => TokenKind::In,
            "LIKE" => TokenKind::Like,
            "IS" => TokenKind::Is,
            "NULL" => TokenKind::Null,
            "TRUE" => TokenKind::True,
            "FALSE" => TokenKind::False,

            // Git keywords
            "REBASE" => TokenKind::Rebase,
            "ON" => TokenKind::On,
            "STASH" => TokenKind::Stash,
            "PUSH" => TokenKind::Push,
            "PULL" => TokenKind::Pull,
            "FETCH" => TokenKind::Fetch,
            "FORCE" => TokenKind::Force,
            "PRUNE" => TokenKind::Prune,
            "POP" => TokenKind::Pop,
            "APPLY" => TokenKind::Apply,
            "CHERRY_PICK" | "CHERRYPICK" => TokenKind::CherryPick,
            "BISECT" => TokenKind::Bisect,
            "MERGE" => TokenKind::Merge,
            "CHECKOUT" => TokenKind::Checkout,
            "RESET" => TokenKind::Reset,

            // Table names
            "COMMITS" => TokenKind::Commits,
            "BRANCHES" => TokenKind::Branches,
            "TAGS" => TokenKind::Tags,
            "DIFF" => TokenKind::Diff,
            "BLAME" => TokenKind::Blame,
            "STATUS" => TokenKind::Status,
            "LOG" => TokenKind::Log,
            "REMOTES" => TokenKind::Remotes,
            "STASHES" => TokenKind::Stashes,
            "FILES" => TokenKind::Files,

            _ => TokenKind::Identifier(value.to_string()),
        }
    }

    fn advance(&mut self) {
        self.position = self.read_position;
        self.ch = self.input.get(self.position).copied();
        self.read_position += 1;
    }

    fn peek_char(&self) -> Option<char> {
        self.input.get(self.read_position).copied()
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.ch {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_select() {
        let mut lexer = Lexer::new("SELECT * FROM commits");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 5); // SELECT, *, FROM, commits, EOF
        assert_eq!(tokens[0].kind, TokenKind::Select);
        assert_eq!(tokens[1].kind, TokenKind::Star);
        assert_eq!(tokens[2].kind, TokenKind::From);
        assert_eq!(tokens[3].kind, TokenKind::Commits);
        assert_eq!(tokens[4].kind, TokenKind::Eof);
    }

    #[test]
    fn test_where_clause() {
        let mut lexer = Lexer::new("WHERE author = 'elvis'");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Where);
        assert!(matches!(tokens[1].kind, TokenKind::Identifier(_)));
        assert_eq!(tokens[2].kind, TokenKind::Equals);
        assert!(matches!(tokens[3].kind, TokenKind::String(ref s) if s == "elvis"));
    }

    #[test]
    fn test_comparison_operators() {
        let mut lexer = Lexer::new("< > <= >= != <>");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::LessThan);
        assert_eq!(tokens[1].kind, TokenKind::GreaterThan);
        assert_eq!(tokens[2].kind, TokenKind::LessOrEqual);
        assert_eq!(tokens[3].kind, TokenKind::GreaterOrEqual);
        assert_eq!(tokens[4].kind, TokenKind::NotEquals);
        assert_eq!(tokens[5].kind, TokenKind::NotEquals);
    }

    #[test]
    fn test_numbers() {
        let mut lexer = Lexer::new("42 -10 3.14");
        let tokens = lexer.tokenize().unwrap();

        assert!(matches!(tokens[0].kind, TokenKind::Number(42)));
        assert!(matches!(tokens[1].kind, TokenKind::Number(-10)));
        assert!(matches!(tokens[2].kind, TokenKind::Float(f) if (f - 3.14).abs() < 0.001));
    }

    #[test]
    fn test_git_keywords() {
        let mut lexer = Lexer::new("REBASE feature ON main");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Rebase);
        assert!(matches!(tokens[1].kind, TokenKind::Identifier(_)));
        assert_eq!(tokens[2].kind, TokenKind::On);
        assert!(matches!(tokens[3].kind, TokenKind::Identifier(_)));
    }

    #[test]
    fn test_string_escapes() {
        let mut lexer = Lexer::new(r#"'hello\nworld'"#);
        let tokens = lexer.tokenize().unwrap();

        assert!(matches!(&tokens[0].kind, TokenKind::String(s) if s == "hello\nworld"));
    }

    #[test]
    fn test_push_pull_fetch_keywords() {
        let mut lexer = Lexer::new("PUSH PULL FETCH FORCE PRUNE");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Push);
        assert_eq!(tokens[1].kind, TokenKind::Pull);
        assert_eq!(tokens[2].kind, TokenKind::Fetch);
        assert_eq!(tokens[3].kind, TokenKind::Force);
        assert_eq!(tokens[4].kind, TokenKind::Prune);
    }
}
