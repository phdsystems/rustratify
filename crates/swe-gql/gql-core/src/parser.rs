//! GQL Parser - Constructs AST from tokens

use gql_common::{
    Assignment, BinaryExpr, BinaryOperator, BetweenExpr, CheckoutStatement, CheckoutTarget,
    CherryPickStatement, Column, ComparisonExpr, ComparisonOperator, DeleteStatement, Expression,
    FetchStatement, GqlError, InExpr, InsertStatement, IsNullExpr, LikeExpr, MergeStatement,
    OrderBy, OrderByColumn, OrderDirection, PullStatement, PushStatement, RebaseStatement, Result,
    SelectStatement, Span, StashOperation, StashStatement, Statement, Table, Token, TokenKind,
    UnaryExpr, UnaryOperator, UpdateStatement, Value,
};

/// Parser for GQL queries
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

    /// Parse the tokens into a statement
    pub fn parse(&mut self) -> Result<Statement> {
        let stmt = self.parse_statement()?;

        // Expect EOF or semicolon
        if !self.is_at_end() && !self.check(&TokenKind::Semicolon) {
            return Err(GqlError::parse(
                "unexpected token after statement",
                self.current_span(),
            ));
        }

        Ok(stmt)
    }

    fn parse_statement(&mut self) -> Result<Statement> {
        match self.current_kind() {
            TokenKind::Select => self.parse_select(),
            TokenKind::Insert => self.parse_insert(),
            TokenKind::Update => self.parse_update(),
            TokenKind::Delete => self.parse_delete(),
            TokenKind::Rebase => self.parse_rebase(),
            TokenKind::Stash => self.parse_stash(),
            TokenKind::CherryPick => self.parse_cherry_pick(),
            TokenKind::Merge => self.parse_merge(),
            TokenKind::Checkout => self.parse_checkout(),
            TokenKind::Push => self.parse_push(),
            TokenKind::Pull => self.parse_pull(),
            TokenKind::Fetch => self.parse_fetch(),
            _ => Err(GqlError::parse(
                format!("unexpected token: {:?}", self.current_kind()),
                self.current_span(),
            )),
        }
    }

    // ========================================
    // SELECT statement
    // ========================================

    fn parse_select(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Select)?;

        let columns = self.parse_columns()?;

        self.expect(&TokenKind::From)?;
        let from = self.parse_table()?;

        let where_clause = if self.check(&TokenKind::Where) {
            self.advance();
            Some(self.parse_expression()?)
        } else {
            None
        };

        let order_by = if self.check(&TokenKind::Order) {
            Some(self.parse_order_by()?)
        } else {
            None
        };

        let limit = if self.check(&TokenKind::Limit) {
            self.advance();
            Some(self.parse_integer()? as usize)
        } else {
            None
        };

        let offset = if self.check(&TokenKind::Offset) {
            self.advance();
            Some(self.parse_integer()? as usize)
        } else {
            None
        };

        Ok(Statement::Select(SelectStatement {
            columns,
            from,
            where_clause,
            order_by,
            limit,
            offset,
        }))
    }

    fn parse_columns(&mut self) -> Result<Vec<Column>> {
        let mut columns = Vec::new();

        loop {
            if self.check(&TokenKind::Star) {
                self.advance();
                columns.push(Column::Star);
            } else if let TokenKind::Identifier(name) = self.current_kind().clone() {
                self.advance();
                if self.check(&TokenKind::As) {
                    self.advance();
                    let alias = self.parse_identifier()?;
                    columns.push(Column::Aliased { name, alias });
                } else {
                    columns.push(Column::Named(name));
                }
            } else {
                break;
            }

            if !self.check(&TokenKind::Comma) {
                break;
            }
            self.advance(); // consume comma
        }

        Ok(columns)
    }

    fn parse_table(&mut self) -> Result<Table> {
        let table = match self.current_kind() {
            TokenKind::Commits => {
                self.advance();
                Table::Commits
            }
            TokenKind::Branches => {
                self.advance();
                Table::Branches
            }
            TokenKind::Tags => {
                self.advance();
                Table::Tags
            }
            TokenKind::Diff => {
                self.advance();
                let commit = if self.check(&TokenKind::OpenParen) {
                    self.advance();
                    let c = self.parse_string_or_identifier()?;
                    self.expect(&TokenKind::CloseParen)?;
                    Some(c)
                } else {
                    None
                };
                Table::Diff { commit }
            }
            TokenKind::Blame => {
                self.advance();
                self.expect(&TokenKind::OpenParen)?;
                let file = self.parse_string_or_identifier()?;
                self.expect(&TokenKind::CloseParen)?;
                Table::Blame { file }
            }
            TokenKind::Status => {
                self.advance();
                Table::Status
            }
            TokenKind::Log => {
                self.advance();
                Table::Log
            }
            TokenKind::Remotes => {
                self.advance();
                Table::Remotes
            }
            TokenKind::Stashes => {
                self.advance();
                Table::Stashes
            }
            TokenKind::Files => {
                self.advance();
                let commit = if self.check(&TokenKind::OpenParen) {
                    self.advance();
                    let c = self.parse_string_or_identifier()?;
                    self.expect(&TokenKind::CloseParen)?;
                    Some(c)
                } else {
                    None
                };
                Table::Files { commit }
            }
            _ => {
                return Err(GqlError::UnknownTable(format!("{:?}", self.current_kind())));
            }
        };
        Ok(table)
    }

    fn parse_order_by(&mut self) -> Result<OrderBy> {
        self.expect(&TokenKind::Order)?;
        self.expect(&TokenKind::By)?;

        let mut columns = Vec::new();
        loop {
            let name = self.parse_identifier()?;
            let direction = if self.check(&TokenKind::Desc) {
                self.advance();
                OrderDirection::Desc
            } else {
                if self.check(&TokenKind::Asc) {
                    self.advance();
                }
                OrderDirection::Asc
            };
            columns.push(OrderByColumn { name, direction });

            if !self.check(&TokenKind::Comma) {
                break;
            }
            self.advance();
        }

        Ok(OrderBy { columns })
    }

    // ========================================
    // INSERT statement
    // ========================================

    fn parse_insert(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Insert)?;
        self.expect(&TokenKind::Into)?;

        let table = self.parse_table()?;

        self.expect(&TokenKind::OpenParen)?;
        let columns = self.parse_identifier_list()?;
        self.expect(&TokenKind::CloseParen)?;

        self.expect(&TokenKind::Values)?;
        self.expect(&TokenKind::OpenParen)?;
        let values = self.parse_value_list()?;
        self.expect(&TokenKind::CloseParen)?;

        Ok(Statement::Insert(InsertStatement {
            table,
            columns,
            values,
        }))
    }

    // ========================================
    // UPDATE statement
    // ========================================

    fn parse_update(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Update)?;

        let table = self.parse_table()?;

        self.expect(&TokenKind::Set)?;
        let assignments = self.parse_assignments()?;

        let where_clause = if self.check(&TokenKind::Where) {
            self.advance();
            Some(self.parse_expression()?)
        } else {
            None
        };

        Ok(Statement::Update(UpdateStatement {
            table,
            assignments,
            where_clause,
        }))
    }

    fn parse_assignments(&mut self) -> Result<Vec<Assignment>> {
        let mut assignments = Vec::new();

        loop {
            let column = self.parse_identifier()?;
            self.expect(&TokenKind::Equals)?;
            let value = self.parse_value()?;
            assignments.push(Assignment { column, value });

            if !self.check(&TokenKind::Comma) {
                break;
            }
            self.advance();
        }

        Ok(assignments)
    }

    // ========================================
    // DELETE statement
    // ========================================

    fn parse_delete(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Delete)?;
        self.expect(&TokenKind::From)?;

        let table = self.parse_table()?;

        let where_clause = if self.check(&TokenKind::Where) {
            self.advance();
            Some(self.parse_expression()?)
        } else {
            None
        };

        Ok(Statement::Delete(DeleteStatement {
            table,
            where_clause,
        }))
    }

    // ========================================
    // Git-specific statements
    // ========================================

    fn parse_rebase(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Rebase)?;
        let branch = self.parse_identifier()?;
        self.expect(&TokenKind::On)?;
        let onto = self.parse_identifier()?;

        Ok(Statement::Rebase(RebaseStatement {
            branch,
            onto,
            interactive: false,
        }))
    }

    fn parse_stash(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Stash)?;

        let operation = match self.current_kind() {
            TokenKind::Push => {
                self.advance();
                let message = if let TokenKind::String(s) = self.current_kind().clone() {
                    self.advance();
                    Some(s)
                } else {
                    None
                };
                StashOperation::Push { message }
            }
            TokenKind::Pop => {
                self.advance();
                let index = self.try_parse_integer();
                StashOperation::Pop { index: index.map(|i| i as usize) }
            }
            TokenKind::Apply => {
                self.advance();
                let index = self.try_parse_integer();
                StashOperation::Apply { index: index.map(|i| i as usize) }
            }
            _ => StashOperation::List,
        };

        Ok(Statement::Stash(StashStatement { operation }))
    }

    fn parse_cherry_pick(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::CherryPick)?;

        let mut commits = Vec::new();
        loop {
            let commit = self.parse_string_or_identifier()?;
            commits.push(commit);

            if !self.check(&TokenKind::Comma) {
                break;
            }
            self.advance();
        }

        Ok(Statement::CherryPick(CherryPickStatement { commits }))
    }

    fn parse_merge(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Merge)?;
        let branch = self.parse_identifier()?;

        Ok(Statement::Merge(MergeStatement {
            branch,
            no_ff: false,
            message: None,
        }))
    }

    fn parse_checkout(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Checkout)?;
        let target_str = self.parse_identifier()?;

        Ok(Statement::Checkout(CheckoutStatement {
            target: CheckoutTarget::Branch(target_str),
            create: false,
        }))
    }

    fn parse_push(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Push)?;

        // Check for FORCE flag
        let force = if self.check(&TokenKind::Force) {
            self.advance();
            true
        } else {
            false
        };

        // Parse optional remote
        let remote = if let TokenKind::Identifier(name) = self.current_kind().clone() {
            self.advance();
            Some(name)
        } else {
            None
        };

        // Parse optional branch (only if remote was specified)
        let branch = if remote.is_some() {
            if let TokenKind::Identifier(name) = self.current_kind().clone() {
                self.advance();
                Some(name)
            } else {
                None
            }
        } else {
            None
        };

        Ok(Statement::Push(PushStatement {
            remote,
            branch,
            force,
        }))
    }

    fn parse_pull(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Pull)?;

        // Check for REBASE flag
        let rebase = if self.check(&TokenKind::Rebase) {
            self.advance();
            true
        } else {
            false
        };

        // Parse optional remote
        let remote = if let TokenKind::Identifier(name) = self.current_kind().clone() {
            self.advance();
            Some(name)
        } else {
            None
        };

        // Parse optional branch (only if remote was specified)
        let branch = if remote.is_some() {
            if let TokenKind::Identifier(name) = self.current_kind().clone() {
                self.advance();
                Some(name)
            } else {
                None
            }
        } else {
            None
        };

        Ok(Statement::Pull(PullStatement {
            remote,
            branch,
            rebase,
        }))
    }

    fn parse_fetch(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Fetch)?;

        // Check for PRUNE flag
        let prune = if self.check(&TokenKind::Prune) {
            self.advance();
            true
        } else {
            false
        };

        // Parse optional remote
        let remote = if let TokenKind::Identifier(name) = self.current_kind().clone() {
            self.advance();
            Some(name)
        } else {
            None
        };

        Ok(Statement::Fetch(FetchStatement { remote, prune }))
    }

    // ========================================
    // Expression parsing
    // ========================================

    fn parse_expression(&mut self) -> Result<Expression> {
        self.parse_or_expression()
    }

    fn parse_or_expression(&mut self) -> Result<Expression> {
        let mut left = self.parse_and_expression()?;

        while self.check(&TokenKind::Or) {
            self.advance();
            let right = self.parse_and_expression()?;
            left = Expression::Binary(Box::new(BinaryExpr {
                left,
                operator: BinaryOperator::Or,
                right,
            }));
        }

        Ok(left)
    }

    fn parse_and_expression(&mut self) -> Result<Expression> {
        let mut left = self.parse_not_expression()?;

        while self.check(&TokenKind::And) {
            self.advance();
            let right = self.parse_not_expression()?;
            left = Expression::Binary(Box::new(BinaryExpr {
                left,
                operator: BinaryOperator::And,
                right,
            }));
        }

        Ok(left)
    }

    fn parse_not_expression(&mut self) -> Result<Expression> {
        if self.check(&TokenKind::Not) {
            self.advance();
            let operand = self.parse_not_expression()?;
            return Ok(Expression::Unary(Box::new(UnaryExpr {
                operator: UnaryOperator::Not,
                operand,
            })));
        }

        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Result<Expression> {
        let left = self.parse_primary()?;

        // Check for comparison operators
        let operator = match self.current_kind() {
            TokenKind::Equals => {
                self.advance();
                Some(ComparisonOperator::Equals)
            }
            TokenKind::NotEquals => {
                self.advance();
                Some(ComparisonOperator::NotEquals)
            }
            TokenKind::LessThan => {
                self.advance();
                Some(ComparisonOperator::LessThan)
            }
            TokenKind::GreaterThan => {
                self.advance();
                Some(ComparisonOperator::GreaterThan)
            }
            TokenKind::LessOrEqual => {
                self.advance();
                Some(ComparisonOperator::LessOrEqual)
            }
            TokenKind::GreaterOrEqual => {
                self.advance();
                Some(ComparisonOperator::GreaterOrEqual)
            }
            TokenKind::Like => {
                self.advance();
                let negated = false;
                let pattern = self.parse_string()?;
                return Ok(Expression::Like(LikeExpr {
                    expr: Box::new(left),
                    pattern,
                    negated,
                }));
            }
            TokenKind::Between => {
                self.advance();
                let low = self.parse_primary()?;
                self.expect(&TokenKind::And)?;
                let high = self.parse_primary()?;
                return Ok(Expression::Between(BetweenExpr {
                    expr: Box::new(left),
                    low: Box::new(low),
                    high: Box::new(high),
                    negated: false,
                }));
            }
            TokenKind::In => {
                self.advance();
                self.expect(&TokenKind::OpenParen)?;
                let list = self.parse_expression_list()?;
                self.expect(&TokenKind::CloseParen)?;
                return Ok(Expression::In(InExpr {
                    expr: Box::new(left),
                    list,
                    negated: false,
                }));
            }
            TokenKind::Is => {
                self.advance();
                let negated = if self.check(&TokenKind::Not) {
                    self.advance();
                    true
                } else {
                    false
                };
                self.expect(&TokenKind::Null)?;
                return Ok(Expression::IsNull(IsNullExpr {
                    expr: Box::new(left),
                    negated,
                }));
            }
            _ => None,
        };

        if let Some(op) = operator {
            let right = self.parse_primary()?;
            Ok(Expression::Comparison(ComparisonExpr {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
            }))
        } else {
            Ok(left)
        }
    }

    fn parse_primary(&mut self) -> Result<Expression> {
        match self.current_kind().clone() {
            TokenKind::OpenParen => {
                self.advance();
                let expr = self.parse_expression()?;
                self.expect(&TokenKind::CloseParen)?;
                Ok(expr)
            }
            TokenKind::String(s) => {
                self.advance();
                Ok(Expression::Literal(Value::String(s)))
            }
            TokenKind::Number(n) => {
                self.advance();
                Ok(Expression::Literal(Value::Number(n)))
            }
            TokenKind::Float(f) => {
                self.advance();
                Ok(Expression::Literal(Value::Float(f)))
            }
            TokenKind::True => {
                self.advance();
                Ok(Expression::Literal(Value::Boolean(true)))
            }
            TokenKind::False => {
                self.advance();
                Ok(Expression::Literal(Value::Boolean(false)))
            }
            TokenKind::Null => {
                self.advance();
                Ok(Expression::Literal(Value::Null))
            }
            TokenKind::Identifier(name) => {
                self.advance();
                Ok(Expression::Column(name))
            }
            _ => Err(GqlError::parse(
                format!("unexpected token in expression: {:?}", self.current_kind()),
                self.current_span(),
            )),
        }
    }

    // ========================================
    // Helper methods
    // ========================================

    fn parse_identifier(&mut self) -> Result<String> {
        if let TokenKind::Identifier(name) = self.current_kind().clone() {
            self.advance();
            Ok(name)
        } else {
            Err(GqlError::parse(
                format!("expected identifier, found {:?}", self.current_kind()),
                self.current_span(),
            ))
        }
    }

    fn parse_string(&mut self) -> Result<String> {
        if let TokenKind::String(s) = self.current_kind().clone() {
            self.advance();
            Ok(s)
        } else {
            Err(GqlError::parse(
                format!("expected string, found {:?}", self.current_kind()),
                self.current_span(),
            ))
        }
    }

    fn parse_string_or_identifier(&mut self) -> Result<String> {
        match self.current_kind().clone() {
            TokenKind::String(s) => {
                self.advance();
                Ok(s)
            }
            TokenKind::Identifier(s) => {
                self.advance();
                Ok(s)
            }
            _ => Err(GqlError::parse(
                format!("expected string or identifier, found {:?}", self.current_kind()),
                self.current_span(),
            )),
        }
    }

    fn parse_integer(&mut self) -> Result<i64> {
        if let TokenKind::Number(n) = self.current_kind() {
            let n = *n;
            self.advance();
            Ok(n)
        } else {
            Err(GqlError::parse(
                format!("expected integer, found {:?}", self.current_kind()),
                self.current_span(),
            ))
        }
    }

    fn try_parse_integer(&mut self) -> Option<i64> {
        if let TokenKind::Number(n) = self.current_kind() {
            let n = *n;
            self.advance();
            Some(n)
        } else {
            None
        }
    }

    fn parse_value(&mut self) -> Result<Value> {
        match self.current_kind().clone() {
            TokenKind::String(s) => {
                self.advance();
                Ok(Value::String(s))
            }
            TokenKind::Number(n) => {
                self.advance();
                Ok(Value::Number(n))
            }
            TokenKind::Float(f) => {
                self.advance();
                Ok(Value::Float(f))
            }
            TokenKind::True => {
                self.advance();
                Ok(Value::Boolean(true))
            }
            TokenKind::False => {
                self.advance();
                Ok(Value::Boolean(false))
            }
            TokenKind::Null => {
                self.advance();
                Ok(Value::Null)
            }
            TokenKind::OpenBracket => {
                self.advance();
                let values = self.parse_value_list()?;
                self.expect(&TokenKind::CloseBracket)?;
                Ok(Value::Array(values))
            }
            _ => Err(GqlError::parse(
                format!("expected value, found {:?}", self.current_kind()),
                self.current_span(),
            )),
        }
    }

    fn parse_identifier_list(&mut self) -> Result<Vec<String>> {
        let mut list = Vec::new();
        loop {
            list.push(self.parse_identifier()?);
            if !self.check(&TokenKind::Comma) {
                break;
            }
            self.advance();
        }
        Ok(list)
    }

    fn parse_value_list(&mut self) -> Result<Vec<Value>> {
        let mut list = Vec::new();
        loop {
            list.push(self.parse_value()?);
            if !self.check(&TokenKind::Comma) {
                break;
            }
            self.advance();
        }
        Ok(list)
    }

    fn parse_expression_list(&mut self) -> Result<Vec<Expression>> {
        let mut list = Vec::new();
        loop {
            list.push(self.parse_primary()?);
            if !self.check(&TokenKind::Comma) {
                break;
            }
            self.advance();
        }
        Ok(list)
    }

    fn expect(&mut self, kind: &TokenKind) -> Result<()> {
        if self.check(kind) {
            self.advance();
            Ok(())
        } else {
            Err(GqlError::unexpected_token(
                format!("{:?}", kind),
                format!("{:?}", self.current_kind()),
                self.current_span(),
            ))
        }
    }

    fn check(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(self.current_kind()) == std::mem::discriminant(kind)
    }

    fn advance(&mut self) {
        if !self.is_at_end() {
            self.position += 1;
        }
    }

    fn is_at_end(&self) -> bool {
        matches!(self.current_kind(), TokenKind::Eof)
    }

    fn current_kind(&self) -> &TokenKind {
        self.tokens
            .get(self.position)
            .map(|t| &t.kind)
            .unwrap_or(&TokenKind::Eof)
    }

    fn current_span(&self) -> Span {
        self.tokens
            .get(self.position)
            .map(|t| t.span)
            .unwrap_or(Span::new(0, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Lexer;

    fn parse(query: &str) -> Result<Statement> {
        let mut lexer = Lexer::new(query);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        parser.parse()
    }

    #[test]
    fn test_simple_select() {
        let stmt = parse("SELECT * FROM commits").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.columns, vec![Column::Star]);
            assert_eq!(s.from, Table::Commits);
        } else {
            panic!("Expected SELECT statement");
        }
    }

    #[test]
    fn test_select_with_where() {
        let stmt = parse("SELECT * FROM commits WHERE author = 'elvis'").unwrap();
        if let Statement::Select(s) = stmt {
            assert!(s.where_clause.is_some());
        } else {
            panic!("Expected SELECT statement");
        }
    }

    #[test]
    fn test_select_with_limit() {
        let stmt = parse("SELECT * FROM commits LIMIT 10").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.limit, Some(10));
        } else {
            panic!("Expected SELECT statement");
        }
    }

    #[test]
    fn test_rebase() {
        let stmt = parse("REBASE feature ON main").unwrap();
        if let Statement::Rebase(r) = stmt {
            assert_eq!(r.branch, "feature");
            assert_eq!(r.onto, "main");
        } else {
            panic!("Expected REBASE statement");
        }
    }

    #[test]
    fn test_stash_push() {
        let stmt = parse("STASH PUSH 'WIP'").unwrap();
        if let Statement::Stash(s) = stmt {
            assert!(matches!(s.operation, StashOperation::Push { message: Some(_) }));
        } else {
            panic!("Expected STASH statement");
        }
    }

    #[test]
    fn test_push_simple() {
        let stmt = parse("PUSH").unwrap();
        if let Statement::Push(p) = stmt {
            assert!(p.remote.is_none());
            assert!(p.branch.is_none());
            assert!(!p.force);
        } else {
            panic!("Expected PUSH statement");
        }
    }

    #[test]
    fn test_push_with_remote_branch() {
        let stmt = parse("PUSH origin main").unwrap();
        if let Statement::Push(p) = stmt {
            assert_eq!(p.remote, Some("origin".to_string()));
            assert_eq!(p.branch, Some("main".to_string()));
            assert!(!p.force);
        } else {
            panic!("Expected PUSH statement");
        }
    }

    #[test]
    fn test_push_force() {
        let stmt = parse("PUSH FORCE origin main").unwrap();
        if let Statement::Push(p) = stmt {
            assert_eq!(p.remote, Some("origin".to_string()));
            assert_eq!(p.branch, Some("main".to_string()));
            assert!(p.force);
        } else {
            panic!("Expected PUSH statement");
        }
    }

    #[test]
    fn test_pull_simple() {
        let stmt = parse("PULL").unwrap();
        if let Statement::Pull(p) = stmt {
            assert!(p.remote.is_none());
            assert!(p.branch.is_none());
            assert!(!p.rebase);
        } else {
            panic!("Expected PULL statement");
        }
    }

    #[test]
    fn test_pull_with_remote_branch() {
        let stmt = parse("PULL origin main").unwrap();
        if let Statement::Pull(p) = stmt {
            assert_eq!(p.remote, Some("origin".to_string()));
            assert_eq!(p.branch, Some("main".to_string()));
            assert!(!p.rebase);
        } else {
            panic!("Expected PULL statement");
        }
    }

    #[test]
    fn test_pull_rebase() {
        let stmt = parse("PULL REBASE origin main").unwrap();
        if let Statement::Pull(p) = stmt {
            assert_eq!(p.remote, Some("origin".to_string()));
            assert_eq!(p.branch, Some("main".to_string()));
            assert!(p.rebase);
        } else {
            panic!("Expected PULL statement");
        }
    }

    #[test]
    fn test_fetch_simple() {
        let stmt = parse("FETCH").unwrap();
        if let Statement::Fetch(f) = stmt {
            assert!(f.remote.is_none());
            assert!(!f.prune);
        } else {
            panic!("Expected FETCH statement");
        }
    }

    #[test]
    fn test_fetch_with_remote() {
        let stmt = parse("FETCH origin").unwrap();
        if let Statement::Fetch(f) = stmt {
            assert_eq!(f.remote, Some("origin".to_string()));
            assert!(!f.prune);
        } else {
            panic!("Expected FETCH statement");
        }
    }

    #[test]
    fn test_fetch_prune() {
        let stmt = parse("FETCH PRUNE origin").unwrap();
        if let Statement::Fetch(f) = stmt {
            assert_eq!(f.remote, Some("origin".to_string()));
            assert!(f.prune);
        } else {
            panic!("Expected FETCH statement");
        }
    }
}
