//! Query optimizer for FQL - reorders operations for better performance

use fql_common::{AstNode, BinaryOperator};

/// Optimizer that reorders query operations for better performance
pub struct Optimizer;

impl Optimizer {
    /// Create a new optimizer
    pub fn new() -> Self {
        Self
    }

    /// Optimize an AST by reordering operations
    ///
    /// Strategy:
    /// 1. Path filters first (fastest, reduces file set)
    /// 2. Metadata filters next (fast, no file I/O)
    /// 3. Content searches last (slowest, requires reading files)
    pub fn optimize(&self, ast: AstNode) -> AstNode {
        self.reorder_operations(ast)
    }

    /// Recursively reorder operations in the AST
    fn reorder_operations(&self, node: AstNode) -> AstNode {
        match node {
            AstNode::BinaryOp(boxed_op) => {
                let mut op = *boxed_op;
                op.left = self.reorder_operations(op.left);
                op.right = self.reorder_operations(op.right);

                // For AND operations, put cheaper operations first
                if matches!(op.operator, BinaryOperator::And) {
                    let left_cost = self.estimate_cost(&op.left);
                    let right_cost = self.estimate_cost(&op.right);

                    if left_cost <= right_cost {
                        AstNode::BinaryOp(Box::new(op))
                    } else {
                        // Swap to put cheaper operation first
                        AstNode::BinaryOp(Box::new(fql_common::BinaryOp {
                            operator: op.operator,
                            left: op.right,
                            right: op.left,
                        }))
                    }
                } else {
                    // For OR operations, keep original order
                    AstNode::BinaryOp(Box::new(op))
                }
            }
            AstNode::UnaryOp(boxed_op) => {
                let mut op = *boxed_op;
                op.operand = self.reorder_operations(op.operand);
                AstNode::UnaryOp(Box::new(op))
            }
            // Leaf nodes don't need reordering
            node => node,
        }
    }

    /// Estimate the cost of executing a query node
    ///
    /// Cost hierarchy (lower is better):
    /// - Path filters: 1 (glob matching, no I/O)
    /// - Metadata filters: 2 (stat calls, minimal I/O)
    /// - Symbol searches: 3 (requires parsing, moderate I/O)
    /// - Content searches: 4 (requires reading entire files)
    fn estimate_cost(&self, node: &AstNode) -> u32 {
        match node {
            AstNode::FieldExpr(field) => match field.field.as_str() {
                "path" | "name" | "ext" | "extension" => 1,
                "size" | "modified" | "created" | "type" => 2,
                "symbol" | "function" | "class" | "import" => 3,
                "content" | "contains" => 4,
                _ => 4, // Unknown fields default to expensive
            },
            AstNode::BinaryOp(op) => {
                let left_cost = self.estimate_cost(&op.left);
                let right_cost = self.estimate_cost(&op.right);

                match op.operator {
                    // AND: cost is the sum (both must execute)
                    BinaryOperator::And => left_cost + right_cost,
                    // OR: cost is the minimum (early exit possible)
                    BinaryOperator::Or => left_cost.min(right_cost),
                }
            }
            AstNode::UnaryOp(op) => self.estimate_cost(&op.operand),
            AstNode::TextSearch(_) => 4, // Text searches are expensive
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
    use fql_common::{BinaryOp, FieldExpr, FieldOperator, TextSearch, UnaryOp, UnaryOperator};

    #[test]
    fn test_cost_estimation() {
        let optimizer = Optimizer::new();

        let path_node = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(),
            FieldOperator::Matches,
            "*.rs".to_string(),
        ));

        let content_node = AstNode::FieldExpr(FieldExpr::new(
            "content".to_string(),
            FieldOperator::Contains,
            "TODO".to_string(),
        ));

        assert_eq!(optimizer.estimate_cost(&path_node), 1);
        assert_eq!(optimizer.estimate_cost(&content_node), 4);
    }

    #[test]
    fn test_reorder_and_operation() {
        let optimizer = Optimizer::new();

        // Create: content:TODO AND path:*.rs
        // Should be reordered to: path:*.rs AND content:TODO
        let ast = AstNode::BinaryOp(Box::new(fql_common::BinaryOp {
            operator: BinaryOperator::And,
            left: AstNode::FieldExpr(FieldExpr::new(
                "content".to_string(),
                FieldOperator::Contains,
                "TODO".to_string(),
            )),
            right: AstNode::FieldExpr(FieldExpr::new(
                "path".to_string(),
                FieldOperator::Matches,
                "*.rs".to_string(),
            )),
        }));

        let optimized = optimizer.optimize(ast);

        match optimized {
            AstNode::BinaryOp(op) => {
                match op.left {
                    AstNode::FieldExpr(field) => {
                        // After optimization, path should be first
                        assert_eq!(field.field, "path");
                    }
                    _ => panic!("Expected FieldExpr"),
                }
            }
            _ => panic!("Expected BinaryOp"),
        }
    }

    // Cost estimation tests for different field types

    #[test]
    fn test_cost_path_field() {
        let optimizer = Optimizer::new();
        let path_node = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(),
            FieldOperator::Matches,
            "src/**/*.rs".to_string(),
        ));
        assert_eq!(optimizer.estimate_cost(&path_node), 1);
    }

    #[test]
    fn test_cost_name_field() {
        let optimizer = Optimizer::new();
        let name_node = AstNode::FieldExpr(FieldExpr::new(
            "name".to_string(),
            FieldOperator::Contains,
            "test".to_string(),
        ));
        assert_eq!(optimizer.estimate_cost(&name_node), 1);
    }

    #[test]
    fn test_cost_ext_field() {
        let optimizer = Optimizer::new();
        let ext_node = AstNode::FieldExpr(FieldExpr::new(
            "ext".to_string(),
            FieldOperator::Equals,
            "rs".to_string(),
        ));
        assert_eq!(optimizer.estimate_cost(&ext_node), 1);
    }

    #[test]
    fn test_cost_extension_field() {
        let optimizer = Optimizer::new();
        let extension_node = AstNode::FieldExpr(FieldExpr::new(
            "extension".to_string(),
            FieldOperator::Equals,
            "txt".to_string(),
        ));
        assert_eq!(optimizer.estimate_cost(&extension_node), 1);
    }

    #[test]
    fn test_cost_metadata_field() {
        let optimizer = Optimizer::new();

        let size_node = AstNode::FieldExpr(FieldExpr::new(
            "size".to_string(),
            FieldOperator::Equals,
            "1000".to_string(),
        ));
        assert_eq!(optimizer.estimate_cost(&size_node), 2);

        let modified_node = AstNode::FieldExpr(FieldExpr::new(
            "modified".to_string(),
            FieldOperator::Equals,
            "2024-01-01".to_string(),
        ));
        assert_eq!(optimizer.estimate_cost(&modified_node), 2);
    }

    #[test]
    fn test_cost_symbol_field() {
        let optimizer = Optimizer::new();

        let symbol_node = AstNode::FieldExpr(FieldExpr::new(
            "symbol".to_string(),
            FieldOperator::Contains,
            "MyClass".to_string(),
        ));
        assert_eq!(optimizer.estimate_cost(&symbol_node), 3);

        let function_node = AstNode::FieldExpr(FieldExpr::new(
            "function".to_string(),
            FieldOperator::Equals,
            "main".to_string(),
        ));
        assert_eq!(optimizer.estimate_cost(&function_node), 3);

        let class_node = AstNode::FieldExpr(FieldExpr::new(
            "class".to_string(),
            FieldOperator::Contains,
            "Optimizer".to_string(),
        ));
        assert_eq!(optimizer.estimate_cost(&class_node), 3);
    }

    #[test]
    fn test_cost_content_field() {
        let optimizer = Optimizer::new();

        let content_node = AstNode::FieldExpr(FieldExpr::new(
            "content".to_string(),
            FieldOperator::Contains,
            "TODO".to_string(),
        ));
        assert_eq!(optimizer.estimate_cost(&content_node), 4);

        let contains_node = AstNode::FieldExpr(FieldExpr::new(
            "contains".to_string(),
            FieldOperator::Contains,
            "search text".to_string(),
        ));
        assert_eq!(optimizer.estimate_cost(&contains_node), 4);
    }

    #[test]
    fn test_cost_unknown_field() {
        let optimizer = Optimizer::new();
        let unknown_node = AstNode::FieldExpr(FieldExpr::new(
            "unknown_field".to_string(),
            FieldOperator::Equals,
            "value".to_string(),
        ));
        // Unknown fields default to expensive (4)
        assert_eq!(optimizer.estimate_cost(&unknown_node), 4);
    }

    #[test]
    fn test_cost_text_search() {
        let optimizer = Optimizer::new();
        let text_search = AstNode::TextSearch(TextSearch::new("search query".to_string(), false));
        assert_eq!(optimizer.estimate_cost(&text_search), 4);

        let phrase_search = AstNode::TextSearch(TextSearch::new("exact phrase".to_string(), true));
        assert_eq!(optimizer.estimate_cost(&phrase_search), 4);
    }

    // Binary operation cost tests

    #[test]
    fn test_cost_and_operation() {
        let optimizer = Optimizer::new();

        // path (cost 1) AND content (cost 4) = cost 5
        let and_node = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::And,
            AstNode::FieldExpr(FieldExpr::new(
                "path".to_string(),
                FieldOperator::Matches,
                "*.rs".to_string(),
            )),
            AstNode::FieldExpr(FieldExpr::new(
                "content".to_string(),
                FieldOperator::Contains,
                "test".to_string(),
            )),
        )));

        assert_eq!(optimizer.estimate_cost(&and_node), 5);
    }

    #[test]
    fn test_cost_or_operation() {
        let optimizer = Optimizer::new();

        // path (cost 1) OR content (cost 4) = cost 1 (minimum)
        let or_node = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::Or,
            AstNode::FieldExpr(FieldExpr::new(
                "path".to_string(),
                FieldOperator::Matches,
                "*.rs".to_string(),
            )),
            AstNode::FieldExpr(FieldExpr::new(
                "content".to_string(),
                FieldOperator::Contains,
                "test".to_string(),
            )),
        )));

        assert_eq!(optimizer.estimate_cost(&or_node), 1);
    }

    // Reordering tests

    #[test]
    fn test_no_reorder_when_already_optimal() {
        let optimizer = Optimizer::new();

        // path:*.rs AND content:TODO (already in optimal order)
        let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::And,
            AstNode::FieldExpr(FieldExpr::new(
                "path".to_string(),
                FieldOperator::Matches,
                "*.rs".to_string(),
            )),
            AstNode::FieldExpr(FieldExpr::new(
                "content".to_string(),
                FieldOperator::Contains,
                "TODO".to_string(),
            )),
        )));

        let optimized = optimizer.optimize(ast);

        match optimized {
            AstNode::BinaryOp(op) => {
                match op.left {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "path");
                    }
                    _ => panic!("Expected FieldExpr"),
                }
                match op.right {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "content");
                    }
                    _ => panic!("Expected FieldExpr"),
                }
            }
            _ => panic!("Expected BinaryOp"),
        }
    }

    #[test]
    fn test_reorder_nested_and_operations() {
        let optimizer = Optimizer::new();

        // (content:TODO AND size:1000) AND path:*.rs
        // Should reorder inner AND first, then outer
        let inner_and = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::And,
            AstNode::FieldExpr(FieldExpr::new(
                "content".to_string(),
                FieldOperator::Contains,
                "TODO".to_string(),
            )),
            AstNode::FieldExpr(FieldExpr::new(
                "size".to_string(),
                FieldOperator::Equals,
                "1000".to_string(),
            )),
        )));

        let outer_and = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::And,
            inner_and,
            AstNode::FieldExpr(FieldExpr::new(
                "path".to_string(),
                FieldOperator::Matches,
                "*.rs".to_string(),
            )),
        )));

        let optimized = optimizer.optimize(outer_and);

        // After optimization, path should be on the left of outer AND
        match optimized {
            AstNode::BinaryOp(op) => {
                match op.left {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "path");
                    }
                    _ => panic!("Expected FieldExpr on left after optimization"),
                }
            }
            _ => panic!("Expected BinaryOp"),
        }
    }

    #[test]
    fn test_or_operations_not_reordered() {
        let optimizer = Optimizer::new();

        // content:TODO OR path:*.rs (OR operations keep original order)
        let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::Or,
            AstNode::FieldExpr(FieldExpr::new(
                "content".to_string(),
                FieldOperator::Contains,
                "TODO".to_string(),
            )),
            AstNode::FieldExpr(FieldExpr::new(
                "path".to_string(),
                FieldOperator::Matches,
                "*.rs".to_string(),
            )),
        )));

        let optimized = optimizer.optimize(ast);

        match optimized {
            AstNode::BinaryOp(op) => {
                // Should maintain original order for OR
                match op.left {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "content");
                    }
                    _ => panic!("Expected FieldExpr"),
                }
                match op.right {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "path");
                    }
                    _ => panic!("Expected FieldExpr"),
                }
            }
            _ => panic!("Expected BinaryOp"),
        }
    }

    #[test]
    fn test_unary_not_passthrough() {
        let optimizer = Optimizer::new();

        // NOT path:*.rs
        let ast = AstNode::UnaryOp(Box::new(UnaryOp::new(
            UnaryOperator::Not,
            AstNode::FieldExpr(FieldExpr::new(
                "path".to_string(),
                FieldOperator::Matches,
                "*.rs".to_string(),
            )),
        )));

        let optimized = optimizer.optimize(ast);

        // Should still be a UnaryOp with the same operand
        match optimized {
            AstNode::UnaryOp(op) => {
                match op.operand {
                    AstNode::FieldExpr(field) => {
                        assert_eq!(field.field, "path");
                    }
                    _ => panic!("Expected FieldExpr"),
                }
            }
            _ => panic!("Expected UnaryOp"),
        }
    }

    // Default trait test

    #[test]
    fn test_optimizer_default() {
        let optimizer = Optimizer::default();
        let ast = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(),
            FieldOperator::Matches,
            "*.rs".to_string(),
        ));

        // Should work the same as Optimizer::new()
        let optimized = optimizer.optimize(ast);
        assert!(matches!(optimized, AstNode::FieldExpr(_)));
    }
}
