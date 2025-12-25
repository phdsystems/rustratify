//! GQL Optimizer - Cost-based query optimization

use gql_common::{
    BinaryExpr, BinaryOperator, ComparisonExpr, Expression, ExecutionPlan, PlanStep,
    SelectStatement, Statement,
};

/// Query optimizer for GQL
pub struct Optimizer;

impl Optimizer {
    /// Create a new optimizer
    pub fn new() -> Self {
        Self
    }

    /// Optimize a statement
    pub fn optimize(&self, stmt: &mut Statement) {
        match stmt {
            Statement::Select(select) => self.optimize_select(select),
            _ => {} // Other statements don't need optimization yet
        }
    }

    /// Generate an execution plan for a statement
    pub fn explain(&self, stmt: &Statement) -> ExecutionPlan {
        let mut plan = ExecutionPlan::new();

        match stmt {
            Statement::Select(select) => {
                self.explain_select(select, &mut plan);
            }
            Statement::Insert(_) => {
                plan.add_step(PlanStep::new("Insert", "Insert new row", 5.0));
            }
            Statement::Update(_) => {
                plan.add_step(PlanStep::new("Scan", "Scan table for matching rows", 10.0));
                plan.add_step(PlanStep::new("Update", "Update matching rows", 5.0));
            }
            Statement::Delete(_) => {
                plan.add_step(PlanStep::new("Scan", "Scan table for matching rows", 10.0));
                plan.add_step(PlanStep::new("Delete", "Delete matching rows", 3.0));
            }
            _ => {
                plan.add_step(PlanStep::new("Execute", "Execute git operation", 10.0));
            }
        }

        plan
    }

    fn optimize_select(&self, select: &mut SelectStatement) {
        // Optimize WHERE clause by reordering AND conditions
        if let Some(ref mut expr) = select.where_clause {
            self.optimize_expression(expr);
        }
    }

    fn optimize_expression(&self, expr: &mut Expression) {
        match expr {
            Expression::Binary(binary) => {
                // Recursively optimize children first
                self.optimize_expression(&mut binary.left);
                self.optimize_expression(&mut binary.right);

                // For AND operations, put cheaper conditions first
                if binary.operator == BinaryOperator::And {
                    let left_cost = self.estimate_cost(&binary.left);
                    let right_cost = self.estimate_cost(&binary.right);

                    // Swap if right is cheaper than left
                    if right_cost < left_cost {
                        std::mem::swap(&mut binary.left, &mut binary.right);
                    }
                }
            }
            Expression::Unary(unary) => {
                self.optimize_expression(&mut unary.operand);
            }
            _ => {}
        }
    }

    fn estimate_cost(&self, expr: &Expression) -> u32 {
        match expr {
            Expression::Comparison(comp) => self.estimate_comparison_cost(comp),
            Expression::Binary(binary) => {
                let left = self.estimate_cost(&binary.left);
                let right = self.estimate_cost(&binary.right);
                match binary.operator {
                    BinaryOperator::And => left + right, // Both must be evaluated
                    BinaryOperator::Or => left.min(right), // Short-circuit possible
                }
            }
            Expression::Unary(unary) => self.estimate_cost(&unary.operand),
            Expression::Like(_) => 4, // Pattern matching is expensive
            Expression::Between(_) => 2, // Two comparisons
            Expression::In(in_expr) => in_expr.list.len() as u32, // Depends on list size
            Expression::IsNull(_) => 1, // Very cheap
            Expression::Literal(_) | Expression::Column(_) => 0, // No cost
        }
    }

    fn estimate_comparison_cost(&self, comp: &ComparisonExpr) -> u32 {
        // Estimate cost based on the column being compared
        if let Expression::Column(col) = &*comp.left {
            match col.as_str() {
                // Index lookups (very cheap)
                "id" | "short_id" | "commit" => 1,
                // Ref lookups (cheap)
                "name" | "branch" | "tag" => 2,
                // Metadata (moderate)
                "author" | "author_email" | "date" => 3,
                // Content operations (expensive)
                "message" | "content" => 5,
                // Diff/blame (very expensive)
                "file" | "additions" | "deletions" => 8,
                _ => 4,
            }
        } else {
            4 // Default cost for non-column comparisons
        }
    }

    fn explain_select(&self, select: &SelectStatement, plan: &mut ExecutionPlan) {
        // Step 1: Table scan
        let table_name = format!("{:?}", select.from);
        let scan_cost = self.estimate_table_scan_cost(&select.from);
        plan.add_step(
            PlanStep::new("TableScan", format!("Scan {}", table_name), scan_cost)
                .with_rows(100), // Estimated rows
        );

        // Step 2: Filter (if WHERE clause exists)
        if let Some(ref where_clause) = select.where_clause {
            let filter_cost = self.estimate_cost(where_clause) as f64;
            plan.add_step(
                PlanStep::new("Filter", "Apply WHERE conditions", filter_cost)
                    .with_rows(10), // Estimated after filtering
            );
        }

        // Step 3: Sort (if ORDER BY exists)
        if select.order_by.is_some() {
            plan.add_step(
                PlanStep::new("Sort", "Sort results", 5.0)
                    .with_rows(10),
            );
        }

        // Step 4: Limit (if LIMIT exists)
        if let Some(limit) = select.limit {
            plan.add_step(
                PlanStep::new("Limit", format!("Return at most {} rows", limit), 0.1)
                    .with_rows(limit),
            );
        }
    }

    fn estimate_table_scan_cost(&self, table: &gql_common::Table) -> f64 {
        use gql_common::Table;
        match table {
            Table::Status => 1.0,      // Very cheap - working tree only
            Table::Branches => 2.0,    // Cheap - just refs
            Table::Tags => 2.0,        // Cheap - just refs
            Table::Remotes => 1.0,     // Cheap - config only
            Table::Stashes => 2.0,     // Cheap - ref log
            Table::Commits => 10.0,    // Moderate - need to walk history
            Table::Log => 10.0,        // Moderate - same as commits
            Table::Files { .. } => 5.0, // Moderate - tree walk
            Table::Diff { .. } => 15.0, // Expensive - compute diffs
            Table::Blame { .. } => 20.0, // Very expensive - full blame
        }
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
    fn test_optimizer_reorders_and() {
        // message comparisons are expensive, id comparisons are cheap
        let mut stmt = parse("SELECT * FROM commits WHERE message = 'foo' AND id = 'abc123'");

        let optimizer = Optimizer::new();
        optimizer.optimize(&mut stmt);

        // After optimization, id should come first
        if let Statement::Select(select) = stmt {
            if let Some(Expression::Binary(binary)) = select.where_clause {
                // The cheaper condition (id) should now be on the left
                if let Expression::Comparison(comp) = &binary.left {
                    if let Expression::Column(col) = &*comp.left {
                        assert_eq!(col, "id", "id comparison should be first");
                    }
                }
            }
        }
    }

    #[test]
    fn test_explain_select() {
        let stmt = parse("SELECT * FROM commits WHERE author = 'elvis' LIMIT 10");
        let optimizer = Optimizer::new();
        let plan = optimizer.explain(&stmt);

        assert!(plan.steps.len() >= 3); // Scan, Filter, Limit
        assert_eq!(plan.steps[0].operation, "TableScan");
    }

    #[test]
    fn test_cost_estimation() {
        let optimizer = Optimizer::new();

        // id comparison should be cheaper than message comparison
        let id_cost = optimizer.estimate_comparison_cost(&ComparisonExpr {
            left: Box::new(Expression::Column("id".to_string())),
            operator: gql_common::ComparisonOperator::Equals,
            right: Box::new(Expression::Literal(gql_common::Value::String("abc".to_string()))),
        });

        let message_cost = optimizer.estimate_comparison_cost(&ComparisonExpr {
            left: Box::new(Expression::Column("message".to_string())),
            operator: gql_common::ComparisonOperator::Equals,
            right: Box::new(Expression::Literal(gql_common::Value::String("foo".to_string()))),
        });

        assert!(id_cost < message_cost);
    }
}
