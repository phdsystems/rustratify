use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AstNode {
    BinaryOp(Box<BinaryOp>),
    UnaryOp(Box<UnaryOp>),
    FieldExpr(FieldExpr),
    TextSearch(TextSearch),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BinaryOp {
    pub operator: BinaryOperator,
    pub left: AstNode,
    pub right: AstNode,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BinaryOperator {
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UnaryOp {
    pub operator: UnaryOperator,
    pub operand: AstNode,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UnaryOperator {
    Not,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldExpr {
    pub field: String,
    pub operator: FieldOperator,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FieldOperator {
    Equals,
    Contains,
    Matches,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextSearch {
    pub query: String,
    pub is_phrase: bool,
}

impl BinaryOp {
    pub fn new(operator: BinaryOperator, left: AstNode, right: AstNode) -> Self {
        Self {
            operator,
            left,
            right,
        }
    }
}

impl UnaryOp {
    pub fn new(operator: UnaryOperator, operand: AstNode) -> Self {
        Self { operator, operand }
    }
}

impl FieldExpr {
    pub fn new(field: String, operator: FieldOperator, value: String) -> Self {
        Self {
            field,
            operator,
            value,
        }
    }
}

impl TextSearch {
    pub fn new(query: String, is_phrase: bool) -> Self {
        Self { query, is_phrase }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field_expr_new() {
        let expr = FieldExpr::new(
            "path".to_string(),
            FieldOperator::Matches,
            "*.rs".to_string(),
        );
        assert_eq!(expr.field, "path");
        assert_eq!(expr.operator, FieldOperator::Matches);
        assert_eq!(expr.value, "*.rs");
    }

    #[test]
    fn test_field_operators() {
        assert_eq!(FieldOperator::Equals, FieldOperator::Equals);
        assert_eq!(FieldOperator::Contains, FieldOperator::Contains);
        assert_eq!(FieldOperator::Matches, FieldOperator::Matches);
        assert_ne!(FieldOperator::Equals, FieldOperator::Contains);
    }

    #[test]
    fn test_text_search_new() {
        let search = TextSearch::new("hello world".to_string(), true);
        assert_eq!(search.query, "hello world");
        assert!(search.is_phrase);

        let search2 = TextSearch::new("test".to_string(), false);
        assert!(!search2.is_phrase);
    }

    #[test]
    fn test_binary_op_new() {
        let left = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(),
            FieldOperator::Matches,
            "*.rs".to_string(),
        ));
        let right = AstNode::TextSearch(TextSearch::new("test".to_string(), false));

        let binary = BinaryOp::new(BinaryOperator::And, left.clone(), right.clone());
        assert_eq!(binary.operator, BinaryOperator::And);
    }

    #[test]
    fn test_unary_op_new() {
        let operand = AstNode::FieldExpr(FieldExpr::new(
            "ext".to_string(),
            FieldOperator::Equals,
            "txt".to_string(),
        ));

        let unary = UnaryOp::new(UnaryOperator::Not, operand);
        assert_eq!(unary.operator, UnaryOperator::Not);
    }

    #[test]
    fn test_binary_operators() {
        assert_eq!(BinaryOperator::And, BinaryOperator::And);
        assert_eq!(BinaryOperator::Or, BinaryOperator::Or);
        assert_ne!(BinaryOperator::And, BinaryOperator::Or);
    }

    #[test]
    fn test_ast_node_variants() {
        // Test FieldExpr variant
        let field_node = AstNode::FieldExpr(FieldExpr::new(
            "name".to_string(),
            FieldOperator::Contains,
            "test".to_string(),
        ));
        assert!(matches!(field_node, AstNode::FieldExpr(_)));

        // Test TextSearch variant
        let text_node = AstNode::TextSearch(TextSearch::new("search".to_string(), false));
        assert!(matches!(text_node, AstNode::TextSearch(_)));

        // Test BinaryOp variant
        let binary_node = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::Or,
            field_node.clone(),
            text_node.clone(),
        )));
        assert!(matches!(binary_node, AstNode::BinaryOp(_)));

        // Test UnaryOp variant
        let unary_node = AstNode::UnaryOp(Box::new(UnaryOp::new(UnaryOperator::Not, field_node)));
        assert!(matches!(unary_node, AstNode::UnaryOp(_)));
    }

    #[test]
    fn test_ast_node_clone() {
        let expr = FieldExpr::new("path".to_string(), FieldOperator::Equals, "src".to_string());
        let node = AstNode::FieldExpr(expr);
        let cloned = node.clone();
        assert_eq!(node, cloned);
    }

    #[test]
    fn test_complex_ast_tree() {
        // Build: (path:*.rs AND content:test) OR NOT ext:txt
        let path_expr = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(),
            FieldOperator::Matches,
            "*.rs".to_string(),
        ));
        let content_expr = AstNode::TextSearch(TextSearch::new("test".to_string(), false));
        let ext_expr = AstNode::FieldExpr(FieldExpr::new(
            "ext".to_string(),
            FieldOperator::Equals,
            "txt".to_string(),
        ));

        let and_node = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::And,
            path_expr,
            content_expr,
        )));

        let not_node = AstNode::UnaryOp(Box::new(UnaryOp::new(UnaryOperator::Not, ext_expr)));

        let or_node = AstNode::BinaryOp(Box::new(BinaryOp::new(
            BinaryOperator::Or,
            and_node,
            not_node,
        )));

        // Verify structure
        if let AstNode::BinaryOp(op) = or_node {
            assert_eq!(op.operator, BinaryOperator::Or);
            assert!(matches!(op.left, AstNode::BinaryOp(_)));
            assert!(matches!(op.right, AstNode::UnaryOp(_)));
        } else {
            panic!("Expected BinaryOp");
        }
    }

    #[test]
    fn test_ast_serialization() {
        let expr = FieldExpr::new("path".to_string(), FieldOperator::Matches, "*.rs".to_string());
        let node = AstNode::FieldExpr(expr);

        let json = serde_json::to_string(&node).unwrap();
        let deserialized: AstNode = serde_json::from_str(&json).unwrap();
        assert_eq!(node, deserialized);
    }

    #[test]
    fn test_binary_op_serialization() {
        let left = AstNode::TextSearch(TextSearch::new("foo".to_string(), false));
        let right = AstNode::TextSearch(TextSearch::new("bar".to_string(), true));
        let binary = BinaryOp::new(BinaryOperator::And, left, right);
        let node = AstNode::BinaryOp(Box::new(binary));

        let json = serde_json::to_string(&node).unwrap();
        let deserialized: AstNode = serde_json::from_str(&json).unwrap();
        assert_eq!(node, deserialized);
    }
}
