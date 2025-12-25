//! Query optimizer

use crate::Statement;

pub struct Optimizer;

impl Optimizer {
    pub fn new() -> Self {
        Self
    }

    /// Optimize a statement (reorder conditions, etc.)
    pub fn optimize(&self, _stmt: &mut Statement) {
        // TODO: Implement cost-based optimization
        // - Reorder WHERE conditions by selectivity
        // - Push down predicates
        // - Optimize JOINs (future)
    }
}

impl Default for Optimizer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Lexer, Parser};

    fn parse(query: &str) -> Statement {
        let mut lexer = Lexer::new(query);
        let tokens = lexer.tokenize().unwrap();
        let mut parser = Parser::new(tokens);
        parser.parse().unwrap()
    }

    #[test]
    fn test_optimizer_new() {
        let optimizer = Optimizer::new();
        // Just ensure it can be created
        let _ = optimizer;
    }

    #[test]
    fn test_optimizer_default() {
        let optimizer = Optimizer::default();
        let _ = optimizer;
    }

    #[test]
    fn test_optimize_select() {
        let mut stmt = parse("SELECT * FROM commits WHERE author = 'elvis'");
        let optimizer = Optimizer::new();
        optimizer.optimize(&mut stmt);
        // Optimizer is a no-op for now, just ensure it doesn't panic
        assert!(matches!(stmt, Statement::Select(_)));
    }

    #[test]
    fn test_optimize_select_with_limit() {
        let mut stmt = parse("SELECT * FROM commits LIMIT 10");
        let optimizer = Optimizer::new();
        optimizer.optimize(&mut stmt);
        if let Statement::Select(s) = stmt {
            assert_eq!(s.limit, Some(10));
        } else {
            panic!("expected SELECT");
        }
    }

    #[test]
    fn test_optimize_git_statement() {
        let mut stmt = parse("PUSH origin main");
        let optimizer = Optimizer::new();
        optimizer.optimize(&mut stmt);
        // Git statements should pass through unchanged
        assert!(matches!(stmt, Statement::Push(_)));
    }

    #[test]
    fn test_optimize_preserves_columns() {
        let mut stmt = parse("SELECT name, author FROM commits");
        let optimizer = Optimizer::new();
        optimizer.optimize(&mut stmt);
        if let Statement::Select(s) = stmt {
            assert_eq!(s.columns.len(), 2);
        } else {
            panic!("expected SELECT");
        }
    }
}
