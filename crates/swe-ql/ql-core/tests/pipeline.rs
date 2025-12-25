//! Integration tests for the full query processing pipeline.
//!
//! These tests verify the complete flow: Lexer -> Parser -> Optimizer
//! using real components (no mocking per testing strategy).

use ql_core::{Lexer, Parser, Optimizer, Statement};
use ql_api::QlError;

/// Helper to run the full pipeline
fn process_query(query: &str) -> Result<Statement, QlError> {
    let mut lexer = Lexer::new(query);
    let tokens = lexer.tokenize()?;
    let mut parser = Parser::new(tokens);
    let mut stmt = parser.parse()?;
    let optimizer = Optimizer::new();
    optimizer.optimize(&mut stmt);
    Ok(stmt)
}

// =============================================================================
// SELECT Statement Integration Tests
// =============================================================================

#[test]
fn test_full_pipeline_simple_select() {
    let stmt = process_query("SELECT * FROM commits").unwrap();
    assert!(matches!(stmt, Statement::Select(_)));
}

#[test]
fn test_full_pipeline_select_with_where() {
    let stmt = process_query("SELECT * FROM commits WHERE author = 'elvis'").unwrap();
    if let Statement::Select(s) = stmt {
        assert!(s.where_clause.is_some());
    } else {
        panic!("Expected SELECT");
    }
}

#[test]
fn test_full_pipeline_select_with_complex_where() {
    let query = "SELECT id, message FROM commits WHERE author = 'elvis' AND date > '2025-01-01' ORDER BY date DESC LIMIT 10 OFFSET 5";
    let stmt = process_query(query).unwrap();
    if let Statement::Select(s) = stmt {
        assert!(s.where_clause.is_some());
        assert!(s.order_by.is_some());
        assert_eq!(s.limit, Some(10));
        assert_eq!(s.offset, Some(5));
    } else {
        panic!("Expected SELECT");
    }
}

#[test]
fn test_full_pipeline_select_with_like() {
    let stmt = process_query("SELECT * FROM commits WHERE message LIKE '%fix%'").unwrap();
    assert!(matches!(stmt, Statement::Select(_)));
}

#[test]
fn test_full_pipeline_select_with_or() {
    let stmt = process_query("SELECT * FROM commits WHERE author = 'elvis' OR author = 'bob'").unwrap();
    assert!(matches!(stmt, Statement::Select(_)));
}

// =============================================================================
// Git Operation Integration Tests
// =============================================================================

#[test]
fn test_full_pipeline_push() {
    let stmt = process_query("PUSH origin main").unwrap();
    if let Statement::Push(p) = stmt {
        assert_eq!(p.remote, Some("origin".to_string()));
        assert_eq!(p.branch, Some("main".to_string()));
        assert!(!p.force);
    } else {
        panic!("Expected PUSH");
    }
}

#[test]
fn test_full_pipeline_push_force() {
    let stmt = process_query("PUSH FORCE origin feature").unwrap();
    if let Statement::Push(p) = stmt {
        assert!(p.force);
    } else {
        panic!("Expected PUSH");
    }
}

#[test]
fn test_full_pipeline_pull() {
    let stmt = process_query("PULL origin main").unwrap();
    if let Statement::Pull(p) = stmt {
        assert_eq!(p.remote, Some("origin".to_string()));
        assert!(!p.rebase);
    } else {
        panic!("Expected PULL");
    }
}

#[test]
fn test_full_pipeline_pull_rebase() {
    let stmt = process_query("PULL REBASE origin main").unwrap();
    if let Statement::Pull(p) = stmt {
        assert!(p.rebase);
    } else {
        panic!("Expected PULL");
    }
}

#[test]
fn test_full_pipeline_fetch() {
    let stmt = process_query("FETCH origin").unwrap();
    if let Statement::Fetch(f) = stmt {
        assert_eq!(f.remote, Some("origin".to_string()));
        assert!(!f.prune);
    } else {
        panic!("Expected FETCH");
    }
}

#[test]
fn test_full_pipeline_fetch_prune() {
    let stmt = process_query("FETCH PRUNE").unwrap();
    if let Statement::Fetch(f) = stmt {
        assert!(f.prune);
    } else {
        panic!("Expected FETCH");
    }
}

#[test]
fn test_full_pipeline_rebase() {
    let stmt = process_query("REBASE feature ON main").unwrap();
    if let Statement::Rebase(r) = stmt {
        assert_eq!(r.branch, "feature");
        assert_eq!(r.onto, "main");
    } else {
        panic!("Expected REBASE");
    }
}

#[test]
fn test_full_pipeline_merge() {
    let stmt = process_query("MERGE feature").unwrap();
    if let Statement::Merge(m) = stmt {
        assert_eq!(m.branch, "feature");
    } else {
        panic!("Expected MERGE");
    }
}

#[test]
fn test_full_pipeline_checkout() {
    let stmt = process_query("CHECKOUT main").unwrap();
    if let Statement::Checkout(c) = stmt {
        assert_eq!(c.target, "main");
    } else {
        panic!("Expected CHECKOUT");
    }
}

#[test]
fn test_full_pipeline_stash_push() {
    let stmt = process_query("STASH PUSH 'WIP changes'").unwrap();
    assert!(matches!(stmt, Statement::Stash(_)));
}

#[test]
fn test_full_pipeline_stash_pop() {
    let stmt = process_query("STASH POP").unwrap();
    assert!(matches!(stmt, Statement::Stash(_)));
}

#[test]
fn test_full_pipeline_cherry_pick() {
    let stmt = process_query("CHERRY_PICK abc123, def456").unwrap();
    if let Statement::CherryPick(c) = stmt {
        assert_eq!(c.commits.len(), 2);
    } else {
        panic!("Expected CHERRY_PICK");
    }
}

// =============================================================================
// Error Propagation Tests (Mutation Testing Pattern)
// =============================================================================

#[test]
fn test_error_propagation_lexer_invalid_char() {
    // MUTANT: Lexer encounters invalid character
    let result = process_query("SELECT @ FROM commits");
    assert!(result.is_err());
    if let Err(e) = result {
        assert!(matches!(e, QlError::Parse { .. }));
    }
}

#[test]
fn test_error_propagation_lexer_unterminated_string() {
    // MUTANT: Lexer encounters unterminated string
    let result = process_query("SELECT * FROM commits WHERE author = 'elvis");
    assert!(result.is_err());
}

#[test]
fn test_error_propagation_parser_missing_from() {
    // MUTANT: Parser missing FROM keyword
    let result = process_query("SELECT *");
    assert!(result.is_err());
    if let Err(e) = result {
        assert!(matches!(e, QlError::Parse { .. }));
    }
}

#[test]
fn test_error_propagation_parser_invalid_statement() {
    // MUTANT: Parser receives invalid statement type
    let result = process_query("INVALID QUERY");
    assert!(result.is_err());
}

#[test]
fn test_error_propagation_parser_missing_rebase_on() {
    // MUTANT: Parser missing ON keyword in REBASE
    let result = process_query("REBASE feature main");
    assert!(result.is_err());
}

#[test]
fn test_error_propagation_parser_unexpected_token() {
    // MUTANT: Parser encounters unexpected token
    let result = process_query("SELECT * FROM commits WHERE");
    assert!(result.is_err());
}

#[test]
fn test_error_propagation_incomplete_not_equals() {
    // MUTANT: Incomplete != operator
    let result = process_query("SELECT * FROM commits WHERE id ! 5");
    assert!(result.is_err());
}

// =============================================================================
// All Tables Integration Tests
// =============================================================================

#[test]
fn test_full_pipeline_all_gql_tables() {
    let tables = ["commits", "branches", "tags", "diff", "blame", "status", "remotes", "stashes"];
    for table in tables {
        let query = format!("SELECT * FROM {}", table);
        let result = process_query(&query);
        assert!(result.is_ok(), "Failed to parse SELECT from {}", table);
    }
}

#[test]
fn test_full_pipeline_all_fql_tables() {
    let tables = ["files", "symbols", "references", "imports"];
    for table in tables {
        let query = format!("SELECT * FROM {}", table);
        let result = process_query(&query);
        assert!(result.is_ok(), "Failed to parse SELECT from {}", table);
    }
}

// =============================================================================
// Edge Cases Integration Tests
// =============================================================================

#[test]
fn test_full_pipeline_with_semicolon() {
    let stmt = process_query("SELECT * FROM commits;").unwrap();
    assert!(matches!(stmt, Statement::Select(_)));
}

#[test]
fn test_full_pipeline_case_insensitive() {
    let stmt = process_query("select * from commits where author = 'elvis'").unwrap();
    assert!(matches!(stmt, Statement::Select(_)));
}

#[test]
fn test_full_pipeline_multiple_order_columns() {
    let stmt = process_query("SELECT * FROM commits ORDER BY date DESC, author ASC").unwrap();
    if let Statement::Select(s) = stmt {
        let order = s.order_by.unwrap();
        assert_eq!(order.len(), 2);
        assert!(order[0].desc);
        assert!(!order[1].desc);
    } else {
        panic!("Expected SELECT");
    }
}
