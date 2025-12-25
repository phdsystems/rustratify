//! AST nodes for GQL queries
//!
//! Following the SEA pattern, AST types are in SPI as they define
//! the contract between parser and executor.

use serde::{Deserialize, Serialize};

/// Root statement types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Statement {
    Select(SelectStatement),
    Insert(InsertStatement),
    Update(UpdateStatement),
    Delete(DeleteStatement),
    // Git-specific statements
    Rebase(RebaseStatement),
    Stash(StashStatement),
    CherryPick(CherryPickStatement),
    Merge(MergeStatement),
    Checkout(CheckoutStatement),
    Push(PushStatement),
    Pull(PullStatement),
    Fetch(FetchStatement),
}

/// SELECT statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SelectStatement {
    pub columns: Vec<Column>,
    pub from: Table,
    pub where_clause: Option<Expression>,
    pub order_by: Option<OrderBy>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

/// Column selection
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Column {
    Star,
    Named(String),
    Aliased { name: String, alias: String },
}

/// Table (Git entity) to query
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Table {
    Commits,
    Branches,
    Tags,
    Diff { commit: Option<String> },
    Blame { file: String },
    Status,
    Log,
    Remotes,
    Stashes,
    Files { commit: Option<String> },
}

/// ORDER BY clause
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderBy {
    pub columns: Vec<OrderByColumn>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderByColumn {
    pub name: String,
    pub direction: OrderDirection,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OrderDirection {
    Asc,
    Desc,
}

/// INSERT statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InsertStatement {
    pub table: Table,
    pub columns: Vec<String>,
    pub values: Vec<Value>,
}

/// UPDATE statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdateStatement {
    pub table: Table,
    pub assignments: Vec<Assignment>,
    pub where_clause: Option<Expression>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Assignment {
    pub column: String,
    pub value: Value,
}

/// DELETE statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeleteStatement {
    pub table: Table,
    pub where_clause: Option<Expression>,
}

/// Git-specific: REBASE statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RebaseStatement {
    pub branch: String,
    pub onto: String,
    pub interactive: bool,
}

/// Git-specific: STASH statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StashStatement {
    pub operation: StashOperation,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StashOperation {
    Push { message: Option<String> },
    Pop { index: Option<usize> },
    Apply { index: Option<usize> },
    Drop { index: Option<usize> },
    List,
}

/// Git-specific: CHERRY_PICK statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CherryPickStatement {
    pub commits: Vec<String>,
}

/// Git-specific: MERGE statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeStatement {
    pub branch: String,
    pub no_ff: bool,
    pub message: Option<String>,
}

/// Git-specific: CHECKOUT statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckoutStatement {
    pub target: CheckoutTarget,
    pub create: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CheckoutTarget {
    Branch(String),
    Commit(String),
    File(String),
}

/// Git-specific: PUSH statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PushStatement {
    pub remote: Option<String>,
    pub branch: Option<String>,
    pub force: bool,
}

/// Git-specific: PULL statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PullStatement {
    pub remote: Option<String>,
    pub branch: Option<String>,
    pub rebase: bool,
}

/// Git-specific: FETCH statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FetchStatement {
    pub remote: Option<String>,
    pub prune: bool,
}

/// Expression types for WHERE clauses
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expression {
    Binary(Box<BinaryExpr>),
    Unary(Box<UnaryExpr>),
    Comparison(ComparisonExpr),
    Between(BetweenExpr),
    In(InExpr),
    Like(LikeExpr),
    IsNull(IsNullExpr),
    Literal(Value),
    Column(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BinaryExpr {
    pub left: Expression,
    pub operator: BinaryOperator,
    pub right: Expression,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BinaryOperator {
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UnaryExpr {
    pub operator: UnaryOperator,
    pub operand: Expression,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UnaryOperator {
    Not,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparisonExpr {
    pub left: Box<Expression>,
    pub operator: ComparisonOperator,
    pub right: Box<Expression>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ComparisonOperator {
    Equals,
    NotEquals,
    LessThan,
    GreaterThan,
    LessOrEqual,
    GreaterOrEqual,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetweenExpr {
    pub expr: Box<Expression>,
    pub low: Box<Expression>,
    pub high: Box<Expression>,
    pub negated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InExpr {
    pub expr: Box<Expression>,
    pub list: Vec<Expression>,
    pub negated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LikeExpr {
    pub expr: Box<Expression>,
    pub pattern: String,
    pub negated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IsNullExpr {
    pub expr: Box<Expression>,
    pub negated: bool,
}

/// Literal values
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Value {
    String(String),
    Number(i64),
    Float(f64),
    Boolean(bool),
    Null,
    Array(Vec<Value>),
    Date(String),
    CommitRef(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_select_statement() {
        let stmt = SelectStatement {
            columns: vec![Column::Star],
            from: Table::Commits,
            where_clause: None,
            order_by: None,
            limit: Some(10),
            offset: None,
        };
        assert_eq!(stmt.columns.len(), 1);
        assert_eq!(stmt.limit, Some(10));
    }

    #[test]
    fn test_expression_comparison() {
        let expr = Expression::Comparison(ComparisonExpr {
            left: Box::new(Expression::Column("author".to_string())),
            operator: ComparisonOperator::Equals,
            right: Box::new(Expression::Literal(Value::String("elvis".to_string()))),
        });

        if let Expression::Comparison(comp) = expr {
            assert_eq!(comp.operator, ComparisonOperator::Equals);
        } else {
            panic!("Expected Comparison expression");
        }
    }

    #[test]
    fn test_rebase_statement() {
        let stmt = RebaseStatement {
            branch: "feature".to_string(),
            onto: "main".to_string(),
            interactive: false,
        };
        assert_eq!(stmt.branch, "feature");
        assert_eq!(stmt.onto, "main");
    }
}
