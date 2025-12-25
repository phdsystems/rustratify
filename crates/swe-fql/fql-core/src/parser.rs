//! Parser for FQL - converts tokens into an Abstract Syntax Tree (AST)

use fql_common::{
    Token, TokenKind, Operator, FqlError, ParseError, Span,
    AstNode, BinaryOp, BinaryOperator, UnaryOp, UnaryOperator,
    FieldExpr, FieldOperator,
};

/// Parser that builds an AST from tokens
pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    /// Create a new parser from tokens
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    /// Parse tokens into an AST
    pub fn parse(&mut self) -> Result<AstNode, FqlError> {
        self.parse_expression()
    }

    /// Parse an expression (handles OR operations)
    fn parse_expression(&mut self) -> Result<AstNode, FqlError> {
        let mut left = self.parse_term()?;

        while self.current_token_is_operator(Operator::Or) {
            self.advance();
            let right = self.parse_term()?;
            left = AstNode::BinaryOp(Box::new(BinaryOp::new(
                BinaryOperator::Or,
                left,
                right,
            )));
        }

        Ok(left)
    }

    /// Parse a term (handles AND operations)
    fn parse_term(&mut self) -> Result<AstNode, FqlError> {
        let mut left = self.parse_factor()?;

        while self.current_token_is_operator(Operator::And) {
            self.advance();
            let right = self.parse_factor()?;
            left = AstNode::BinaryOp(Box::new(BinaryOp::new(
                BinaryOperator::And,
                left,
                right,
            )));
        }

        Ok(left)
    }

    /// Parse a factor (handles NOT operations)
    fn parse_factor(&mut self) -> Result<AstNode, FqlError> {
        if self.current_token_is_operator(Operator::Not) {
            self.advance();
            let operand = self.parse_factor()?;
            return Ok(AstNode::UnaryOp(Box::new(UnaryOp::new(
                UnaryOperator::Not,
                operand,
            ))));
        }

        self.parse_primary()
    }

    /// Parse a primary expression (field expressions or parenthesized expressions)
    fn parse_primary(&mut self) -> Result<AstNode, FqlError> {
        // Handle parenthesized expressions
        if self.current_token_is(TokenKind::OpenParen) {
            self.advance();
            let expr = self.parse_expression()?;
            self.expect(TokenKind::CloseParen)?;
            return Ok(expr);
        }

        // Handle field expressions
        if self.current_token_is(TokenKind::Identifier) {
            return self.parse_field_expr();
        }

        Err(FqlError::Parse(ParseError::new(
            "Expected identifier or '('".to_string(),
            self.current_token().span.clone(),
        )))
    }

    /// Parse a field expression (e.g., path:"*.rs", content:/regex/)
    fn parse_field_expr(&mut self) -> Result<AstNode, FqlError> {
        let field_token = self.current_token().clone();
        let field_name = field_token.value.clone();
        self.advance();

        self.expect(TokenKind::Colon)?;

        let value_token = self.current_token().clone();
        let (value, operator) = match value_token.kind {
            TokenKind::String => {
                self.advance();
                // Check if it's a glob pattern or exact match
                if value_token.value.contains('*') || value_token.value.contains('?') {
                    (value_token.value, FieldOperator::Matches)
                } else {
                    (value_token.value, FieldOperator::Equals)
                }
            }
            TokenKind::Regex => {
                self.advance();
                (value_token.value, FieldOperator::Matches)
            }
            TokenKind::Number => {
                self.advance();
                (value_token.value, FieldOperator::Equals)
            }
            _ => {
                return Err(FqlError::Parse(ParseError::new(
                    "Expected string, regex, or number".to_string(),
                    value_token.span,
                )));
            }
        };

        Ok(AstNode::FieldExpr(FieldExpr::new(
            field_name,
            operator,
            value,
        )))
    }

    /// Check if current token matches the expected type
    fn current_token_is(&self, token_kind: TokenKind) -> bool {
        if self.position >= self.tokens.len() {
            return false;
        }
        self.tokens[self.position].kind == token_kind
    }

    /// Check if current token is a specific operator
    fn current_token_is_operator(&self, op: Operator) -> bool {
        if self.position >= self.tokens.len() {
            return false;
        }
        match &self.tokens[self.position].kind {
            TokenKind::Operator(token_op) => token_op == &op,
            _ => false,
        }
    }

    /// Get the current token
    fn current_token(&self) -> &Token {
        if self.position >= self.tokens.len() {
            // Return a default EOF token
            static EOF_TOKEN: Token = Token {
                kind: TokenKind::Eof,
                value: String::new(),
                span: Span { start: 0, end: 0 },
            };
            &EOF_TOKEN
        } else {
            &self.tokens[self.position]
        }
    }

    /// Advance to the next token
    fn advance(&mut self) {
        if self.position < self.tokens.len() {
            self.position += 1;
        }
    }

    /// Expect a specific token type and consume it
    fn expect(&mut self, token_kind: TokenKind) -> Result<(), FqlError> {
        if self.current_token_is(token_kind.clone()) {
            self.advance();
            Ok(())
        } else {
            Err(FqlError::Parse(ParseError::new(
                format!("Expected {:?}", token_kind),
                self.current_token().span.clone(),
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn parse(query: &str) -> Result<AstNode, FqlError> {
        let mut lexer = Lexer::new(query.to_string());
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        parser.parse()
    }

    #[test]
    fn test_parse_simple_field() {
        let mut lexer = Lexer::new("path:\"*.rs\"".to_string());
        let tokens = lexer.tokenize().unwrap();
        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AstNode::FieldExpr(field) => {
                assert_eq!(field.field, "path");
                assert_eq!(field.value, "*.rs");
            }
            _ => panic!("Expected FieldExpr"),
        }
    }

    #[test]
    fn test_parse_and_expression() {
        let mut lexer = Lexer::new("path:\"*.rs\" AND content:/TODO/".to_string());
        let tokens = lexer.tokenize().unwrap();
        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();

        match ast {
            AstNode::BinaryOp(op) => {
                assert_eq!(op.operator, BinaryOperator::And);
            }
            _ => panic!("Expected BinaryOp"),
        }
    }

    // Field expression tests

    #[test]
    fn test_parse_field_with_string_glob() {
        let ast = parse("path:\"*.rs\"").unwrap();
        match ast {
            AstNode::FieldExpr(field) => {
                assert_eq!(field.field, "path");
                assert_eq!(field.value, "*.rs");
                assert_eq!(field.operator, FieldOperator::Matches);
            }
            _ => panic!("Expected FieldExpr"),
        }
    }

    #[test]
    fn test_parse_field_with_string_exact() {
        let ast = parse("name:\"test.rs\"").unwrap();
        match ast {
            AstNode::FieldExpr(field) => {
                assert_eq!(field.field, "name");
                assert_eq!(field.value, "test.rs");
                assert_eq!(field.operator, FieldOperator::Equals);
            }
            _ => panic!("Expected FieldExpr"),
        }
    }

    #[test]
    fn test_parse_field_with_regex() {
        let ast = parse("content:/TODO|FIXME/").unwrap();
        match ast {
            AstNode::FieldExpr(field) => {
                assert_eq!(field.field, "content");
                assert_eq!(field.value, "TODO|FIXME");
                assert_eq!(field.operator, FieldOperator::Matches);
            }
            _ => panic!("Expected FieldExpr"),
        }
    }

    #[test]
    fn test_parse_field_with_number() {
        let ast = parse("size:1024").unwrap();
        match ast {
            AstNode::FieldExpr(field) => {
                assert_eq!(field.field, "size");
                assert_eq!(field.value, "1024");
                assert_eq!(field.operator, FieldOperator::Equals);
            }
            _ => panic!("Expected FieldExpr"),
        }
    }

    // Binary operation tests

    #[test]
    fn test_parse_or_expression() {
        let ast = parse("path:\"*.rs\" OR path:\"*.toml\"").unwrap();
        match ast {
            AstNode::BinaryOp(op) => {
                assert_eq!(op.operator, BinaryOperator::Or);
                match &op.left {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "path");
                        assert_eq!(field.value, "*.rs");
                    }
                    _ => panic!("Expected FieldExpr on left"),
                }
                match &op.right {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "path");
                        assert_eq!(field.value, "*.toml");
                    }
                    _ => panic!("Expected FieldExpr on right"),
                }
            }
            _ => panic!("Expected BinaryOp"),
        }
    }

    #[test]
    fn test_parse_multiple_and() {
        let ast = parse("path:\"*.rs\" AND content:/TODO/ AND size:100").unwrap();
        match ast {
            AstNode::BinaryOp(op1) => {
                assert_eq!(op1.operator, BinaryOperator::And);
                match &op1.left {
                    AstNode::BinaryOp(op2) => {
                        assert_eq!(op2.operator, BinaryOperator::And);
                        match &op2.left {
                            AstNode::FieldExpr(field) => {
                                assert_eq!(field.field, "path");
                                assert_eq!(field.value, "*.rs");
                            }
                            _ => panic!("Expected FieldExpr"),
                        }
                        match &op2.right {
                            AstNode::FieldExpr(field) => {
                                assert_eq!(field.field, "content");
                                assert_eq!(field.value, "TODO");
                            }
                            _ => panic!("Expected FieldExpr"),
                        }
                    }
                    _ => panic!("Expected BinaryOp on left"),
                }
                match &op1.right {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "size");
                        assert_eq!(field.value, "100");
                    }
                    _ => panic!("Expected FieldExpr on right"),
                }
            }
            _ => panic!("Expected BinaryOp"),
        }
    }

    #[test]
    fn test_parse_multiple_or() {
        let ast = parse("path:\"*.rs\" OR path:\"*.toml\" OR path:\"*.md\"").unwrap();
        match ast {
            AstNode::BinaryOp(op1) => {
                assert_eq!(op1.operator, BinaryOperator::Or);
                match &op1.left {
                    AstNode::BinaryOp(op2) => {
                        assert_eq!(op2.operator, BinaryOperator::Or);
                    }
                    _ => panic!("Expected BinaryOp on left"),
                }
                match &op1.right {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "path");
                        assert_eq!(field.value, "*.md");
                    }
                    _ => panic!("Expected FieldExpr on right"),
                }
            }
            _ => panic!("Expected BinaryOp"),
        }
    }

    #[test]
    fn test_parse_and_or_precedence() {
        // AND binds tighter than OR, so this should parse as: a OR (b AND c)
        let ast = parse("a:\"1\" OR b:\"2\" AND c:\"3\"").unwrap();
        match ast {
            AstNode::BinaryOp(op) => {
                assert_eq!(op.operator, BinaryOperator::Or);
                // Left should be a:\"1\"
                match &op.left {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "a");
                        assert_eq!(field.value, "1");
                    }
                    _ => panic!("Expected FieldExpr on left"),
                }
                // Right should be (b:\"2\" AND c:\"3\")
                match &op.right {
                    AstNode::BinaryOp(and_op) => {
                        assert_eq!(and_op.operator, BinaryOperator::And);
                    }
                    _ => panic!("Expected BinaryOp on right"),
                }
            }
            _ => panic!("Expected BinaryOp"),
        }
    }

    // Unary operation tests

    #[test]
    fn test_parse_not_expression() {
        let ast = parse("NOT path:\"*.rs\"").unwrap();
        match ast {
            AstNode::UnaryOp(op) => {
                assert_eq!(op.operator, UnaryOperator::Not);
                match &op.operand {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "path");
                        assert_eq!(field.value, "*.rs");
                    }
                    _ => panic!("Expected FieldExpr"),
                }
            }
            _ => panic!("Expected UnaryOp"),
        }
    }

    #[test]
    fn test_parse_double_not() {
        let ast = parse("NOT NOT path:\"*.rs\"").unwrap();
        match ast {
            AstNode::UnaryOp(op1) => {
                assert_eq!(op1.operator, UnaryOperator::Not);
                match &op1.operand {
                    AstNode::UnaryOp(op2) => {
                        assert_eq!(op2.operator, UnaryOperator::Not);
                        match &op2.operand {
                            AstNode::FieldExpr(field) => {
                                assert_eq!(field.field, "path");
                                assert_eq!(field.value, "*.rs");
                            }
                            _ => panic!("Expected FieldExpr"),
                        }
                    }
                    _ => panic!("Expected UnaryOp"),
                }
            }
            _ => panic!("Expected UnaryOp"),
        }
    }

    #[test]
    fn test_parse_not_with_and() {
        let ast = parse("NOT path:\"*.rs\" AND content:/TODO/").unwrap();
        match ast {
            AstNode::BinaryOp(op) => {
                assert_eq!(op.operator, BinaryOperator::And);
                match &op.left {
                    AstNode::UnaryOp(not_op) => {
                        assert_eq!(not_op.operator, UnaryOperator::Not);
                    }
                    _ => panic!("Expected UnaryOp on left"),
                }
                match &op.right {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "content");
                    }
                    _ => panic!("Expected FieldExpr on right"),
                }
            }
            _ => panic!("Expected BinaryOp"),
        }
    }

    // Parenthesized expression tests

    #[test]
    fn test_parse_parenthesized() {
        let ast = parse("(path:\"*.rs\")").unwrap();
        match ast {
            AstNode::FieldExpr(field) => {
                assert_eq!(field.field, "path");
                assert_eq!(field.value, "*.rs");
            }
            _ => panic!("Expected FieldExpr"),
        }
    }

    #[test]
    fn test_parse_nested_parentheses() {
        let ast = parse("((path:\"*.rs\"))").unwrap();
        match ast {
            AstNode::FieldExpr(field) => {
                assert_eq!(field.field, "path");
                assert_eq!(field.value, "*.rs");
            }
            _ => panic!("Expected FieldExpr"),
        }
    }

    #[test]
    fn test_parse_parentheses_change_precedence() {
        // Without parens: a OR (b AND c)
        // With parens: (a OR b) AND c
        let ast = parse("(a:\"1\" OR b:\"2\") AND c:\"3\"").unwrap();
        match ast {
            AstNode::BinaryOp(op) => {
                assert_eq!(op.operator, BinaryOperator::And);
                // Left should be (a:\"1\" OR b:\"2\")
                match &op.left {
                    AstNode::BinaryOp(or_op) => {
                        assert_eq!(or_op.operator, BinaryOperator::Or);
                    }
                    _ => panic!("Expected BinaryOp on left"),
                }
                // Right should be c:\"3\"
                match &op.right {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "c");
                        assert_eq!(field.value, "3");
                    }
                    _ => panic!("Expected FieldExpr on right"),
                }
            }
            _ => panic!("Expected BinaryOp"),
        }
    }

    // Error handling tests

    #[test]
    fn test_parse_missing_colon_error() {
        let result = parse("path\"*.rs\"");
        assert!(result.is_err());
        match result.unwrap_err() {
            FqlError::Parse(err) => {
                assert!(err.message.contains("Expected"));
            }
            _ => panic!("Expected ParseError"),
        }
    }

    #[test]
    fn test_parse_missing_value_error() {
        let result = parse("path:");
        assert!(result.is_err());
        match result.unwrap_err() {
            FqlError::Parse(err) => {
                assert!(err.message.contains("Expected string, regex, or number"));
            }
            _ => panic!("Expected ParseError"),
        }
    }

    #[test]
    fn test_parse_unclosed_paren_error() {
        let result = parse("(path:\"*.rs\"");
        assert!(result.is_err());
        match result.unwrap_err() {
            FqlError::Parse(err) => {
                assert!(err.message.contains("Expected"));
            }
            _ => panic!("Expected ParseError"),
        }
    }

    #[test]
    fn test_parse_empty_input_error() {
        let result = parse("");
        assert!(result.is_err());
        match result.unwrap_err() {
            FqlError::Parse(err) => {
                assert!(err.message.contains("Expected"));
            }
            _ => panic!("Expected ParseError"),
        }
    }

    // Complex query tests

    #[test]
    fn test_parse_complex_mixed_operators() {
        // Complex query: (path:\"*.rs\" OR path:\"*.toml\") AND NOT content:/FIXME/ AND size:1000
        let ast = parse("(path:\"*.rs\" OR path:\"*.toml\") AND NOT content:/FIXME/ AND size:1000").unwrap();
        match ast {
            AstNode::BinaryOp(op1) => {
                assert_eq!(op1.operator, BinaryOperator::And);
                // Left side should be another AND operation
                match &op1.left {
                    AstNode::BinaryOp(op2) => {
                        assert_eq!(op2.operator, BinaryOperator::And);
                        // Left of that should be the parenthesized OR
                        match &op2.left {
                            AstNode::BinaryOp(or_op) => {
                                assert_eq!(or_op.operator, BinaryOperator::Or);
                            }
                            _ => panic!("Expected BinaryOp with OR"),
                        }
                        // Right of that should be NOT content:/FIXME/
                        match &op2.right {
                            AstNode::UnaryOp(not_op) => {
                                assert_eq!(not_op.operator, UnaryOperator::Not);
                            }
                            _ => panic!("Expected UnaryOp with NOT"),
                        }
                    }
                    _ => panic!("Expected BinaryOp"),
                }
                // Right side should be size:1000
                match &op1.right {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "size");
                        assert_eq!(field.value, "1000");
                    }
                    _ => panic!("Expected FieldExpr"),
                }
            }
            _ => panic!("Expected BinaryOp"),
        }
    }
}
