use tree_sitter::{Parser, Tree, Node};
use crate::api::SwqError;

pub struct TypeScriptParser {
    parser: Parser,
}

impl TypeScriptParser {
    pub fn new() -> Result<Self, SwqError> {
        let mut parser = Parser::new();
        parser.set_language(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into())
            .map_err(|e| SwqError::Parse(e.to_string()))?;
        Ok(Self { parser })
    }

    pub fn parse(&mut self, source: &str) -> Result<Tree, SwqError> {
        self.parser.parse(source, None)
            .ok_or_else(|| SwqError::Parse("Failed to parse TypeScript".into()))
    }

    pub fn find_nodes<'a>(&self, tree: &'a Tree, source: &'a str, node_type: &str) -> Vec<NodeInfo<'a>> {
        let mut nodes = Vec::new();
        let mut cursor = tree.walk();

        Self::traverse_tree(&mut cursor, source, node_type, &mut nodes);
        nodes
    }

    fn traverse_tree<'a>(
        cursor: &mut tree_sitter::TreeCursor<'a>,
        source: &'a str,
        target_type: &str,
        results: &mut Vec<NodeInfo<'a>>,
    ) {
        loop {
            let node = cursor.node();

            if node.kind() == target_type {
                results.push(NodeInfo {
                    node,
                    text: &source[node.byte_range()],
                });
            }

            if cursor.goto_first_child() {
                Self::traverse_tree(cursor, source, target_type, results);
                cursor.goto_parent();
            }

            if !cursor.goto_next_sibling() {
                break;
            }
        }
    }
}

pub struct NodeInfo<'a> {
    pub node: Node<'a>,
    pub text: &'a str,
}
