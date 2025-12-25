//! TypeScript/JavaScript parser implementation using tree-sitter.

use swe_testgen_common::error::TestGenError;
use swe_testgen_spi::*;
use tree_sitter::Parser;

/// Parser for TypeScript and JavaScript code
pub struct TypeScriptParser {
    language: tree_sitter::Language,
}

impl TypeScriptParser {
    /// Create a new TypeScript parser
    pub fn new() -> Self {
        Self {
            language: tree_sitter_typescript::language_typescript(),
        }
    }

    /// Create a new JavaScript parser (uses TypeScript parser without types)
    #[allow(dead_code)]
    pub fn new_javascript() -> Self {
        Self {
            language: tree_sitter_typescript::language_tsx(),
        }
    }

    /// Helper to convert tree-sitter node to our Node type
    #[allow(clippy::only_used_in_recursion)]
    fn convert_node(node: &tree_sitter::Node, source: &str) -> Node {
        let children = (0..node.child_count())
            .filter_map(|i| node.child(i))
            .map(|child| Self::convert_node(&child, source))
            .collect();

        Node {
            kind: node.kind().to_string(),
            start: node.start_byte(),
            end: node.end_byte(),
            children,
        }
    }

    /// Extract parameter information from a parameters node
    fn extract_params(&self, params_node: &tree_sitter::Node, source: &str) -> Vec<ParamInfo> {
        let mut params = Vec::new();

        let mut cursor = params_node.walk();
        for child in params_node.children(&mut cursor) {
            match child.kind() {
                "required_parameter" | "optional_parameter" => {
                    let name = child
                        .child_by_field_name("pattern")
                        .or_else(|| child.child(0))
                        .and_then(|n| {
                            if n.kind() == "identifier" {
                                Some(n.utf8_text(source.as_bytes()).unwrap_or("").to_string())
                            } else {
                                None
                            }
                        })
                        .unwrap_or_default();

                    let type_annotation = child
                        .child_by_field_name("type")
                        .map(|n| n.utf8_text(source.as_bytes()).unwrap_or("").to_string());

                    let is_optional = child.kind() == "optional_parameter";

                    if !name.is_empty() {
                        params.push(ParamInfo {
                            name,
                            type_annotation,
                            is_optional,
                        });
                    }
                }
                _ => {}
            }
        }

        params
    }

    /// Check if a node is exported
    fn is_exported(&self, node: &tree_sitter::Node, source: &str) -> bool {
        // Check if parent is export_statement
        if let Some(parent) = node.parent() {
            if parent.kind() == "export_statement" {
                return true;
            }
        }

        // Check for export keyword in the same line
        let start = node.start_byte();
        if start >= 6 {
            let prefix = &source[start.saturating_sub(7)..start];
            if prefix.contains("export") {
                return true;
            }
        }

        false
    }

    /// Check if a function is async
    fn is_async(&self, node: &tree_sitter::Node, source: &str) -> bool {
        // Check for async keyword
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "async" {
                return true;
            }
        }

        // Also check text content
        let text = node.utf8_text(source.as_bytes()).unwrap_or("");
        text.starts_with("async")
    }
}

impl LanguageParser for TypeScriptParser {
    fn language(&self) -> &str {
        "typescript"
    }

    fn extensions(&self) -> &[&str] {
        &["ts", "tsx", "js", "jsx"]
    }

    fn parse(&self, source: &str) -> Result<SyntaxTree, TestGenError> {
        let mut parser = Parser::new();
        parser
            .set_language(self.language)
            .map_err(|e| TestGenError::ParseError(format!("Failed to set language: {}", e)))?;

        let tree = parser
            .parse(source, None)
            .ok_or_else(|| TestGenError::ParseError("Failed to parse source".into()))?;

        let root = Self::convert_node(&tree.root_node(), source);

        Ok(SyntaxTree {
            root,
            source: source.to_string(),
        })
    }

    fn extract_functions(&self, tree: &SyntaxTree) -> Vec<FunctionInfo> {
        let mut functions = Vec::new();

        let mut parser = Parser::new();
        if parser.set_language(self.language).is_err() {
            return functions;
        }

        let parsed_tree = match parser.parse(&tree.source, None) {
            Some(t) => t,
            None => return functions,
        };

        let root = parsed_tree.root_node();
        let source_bytes = tree.source.as_bytes();

        // Walk the tree to find function declarations
        let mut stack = vec![root];

        while let Some(node) = stack.pop() {
            match node.kind() {
                "function_declaration" => {
                    let name = node
                        .child_by_field_name("name")
                        .and_then(|n| n.utf8_text(source_bytes).ok())
                        .unwrap_or("")
                        .to_string();

                    let params_node = node.child_by_field_name("parameters");
                    let params = params_node
                        .map(|p| self.extract_params(&p, &tree.source))
                        .unwrap_or_default();

                    let return_type = node
                        .child_by_field_name("return_type")
                        .and_then(|n| n.utf8_text(source_bytes).ok())
                        .map(|s| s.to_string());

                    let is_async = self.is_async(&node, &tree.source);
                    let is_exported = self.is_exported(&node, &tree.source);

                    functions.push(FunctionInfo {
                        name,
                        params,
                        return_type,
                        is_async,
                        is_exported,
                        start_line: node.start_position().row + 1,
                        end_line: node.end_position().row + 1,
                    });
                }
                "lexical_declaration" => {
                    // Handle arrow functions assigned to const/let
                    let mut decl_cursor = node.walk();
                    for child in node.children(&mut decl_cursor) {
                        if child.kind() == "variable_declarator" {
                            if let Some(value) = child.child_by_field_name("value") {
                                if value.kind() == "arrow_function" {
                                    let name = child
                                        .child_by_field_name("name")
                                        .and_then(|n| n.utf8_text(source_bytes).ok())
                                        .unwrap_or("")
                                        .to_string();

                                    let params_node = value.child_by_field_name("parameters")
                                        .or_else(|| value.child_by_field_name("parameter"));
                                    let params = params_node
                                        .map(|p| self.extract_params(&p, &tree.source))
                                        .unwrap_or_default();

                                    let return_type = value
                                        .child_by_field_name("return_type")
                                        .and_then(|n| n.utf8_text(source_bytes).ok())
                                        .map(|s| s.to_string());

                                    let is_async = self.is_async(&value, &tree.source);
                                    let is_exported = self.is_exported(&node, &tree.source);

                                    functions.push(FunctionInfo {
                                        name,
                                        params,
                                        return_type,
                                        is_async,
                                        is_exported,
                                        start_line: child.start_position().row + 1,
                                        end_line: child.end_position().row + 1,
                                    });
                                }
                            }
                        }
                    }
                }
                _ => {}
            }

            // Add children to stack
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                stack.push(child);
            }
        }

        functions
    }

    fn extract_classes(&self, tree: &SyntaxTree) -> Vec<ClassInfo> {
        let mut classes = Vec::new();

        let mut parser = Parser::new();
        if parser.set_language(self.language).is_err() {
            return classes;
        }

        let parsed_tree = match parser.parse(&tree.source, None) {
            Some(t) => t,
            None => return classes,
        };

        let root = parsed_tree.root_node();
        let source_bytes = tree.source.as_bytes();

        // Walk the tree to find class declarations
        let mut stack = vec![root];

        while let Some(node) = stack.pop() {
            if node.kind() == "class_declaration" {
                let name = node
                    .child_by_field_name("name")
                    .and_then(|n| n.utf8_text(source_bytes).ok())
                    .unwrap_or("")
                    .to_string();

                let is_exported = self.is_exported(&node, &tree.source);

                // Extract methods from class body
                let mut methods = Vec::new();
                if let Some(body) = node.child_by_field_name("body") {
                    let mut body_cursor = body.walk();
                    for child in body.children(&mut body_cursor) {
                        if child.kind() == "method_definition" {
                            let method_name = child
                                .child_by_field_name("name")
                                .and_then(|n| n.utf8_text(source_bytes).ok())
                                .unwrap_or("")
                                .to_string();

                            let params_node = child.child_by_field_name("parameters");
                            let params = params_node
                                .map(|p| self.extract_params(&p, &tree.source))
                                .unwrap_or_default();

                            let return_type = child
                                .child_by_field_name("return_type")
                                .and_then(|n| n.utf8_text(source_bytes).ok())
                                .map(|s| s.to_string());

                            let is_async = self.is_async(&child, &tree.source);

                            methods.push(FunctionInfo {
                                name: method_name,
                                params,
                                return_type,
                                is_async,
                                is_exported: false, // Methods inherit class export status
                                start_line: child.start_position().row + 1,
                                end_line: child.end_position().row + 1,
                            });
                        }
                    }
                }

                classes.push(ClassInfo {
                    name,
                    methods,
                    is_exported,
                });
            }

            // Add children to stack
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                stack.push(child);
            }
        }

        classes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_function() {
        let parser = TypeScriptParser::new();
        let source = r#"
function hello(name: string): string {
    return `Hello, ${name}!`;
}
        "#;

        let tree = parser.parse(source).unwrap();
        let functions = parser.extract_functions(&tree);

        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name, "hello");
        assert_eq!(functions[0].params.len(), 1);
        assert_eq!(functions[0].params[0].name, "name");
    }

    #[test]
    fn test_parse_arrow_function() {
        let parser = TypeScriptParser::new();
        let source = r#"
const add = (a: number, b: number): number => a + b;
        "#;

        let tree = parser.parse(source).unwrap();
        let functions = parser.extract_functions(&tree);

        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name, "add");
        assert_eq!(functions[0].params.len(), 2);
    }

    #[test]
    fn test_parse_class() {
        let parser = TypeScriptParser::new();
        let source = r#"
export class Calculator {
    add(a: number, b: number): number {
        return a + b;
    }

    async multiply(a: number, b: number): Promise<number> {
        return a * b;
    }
}
        "#;

        let tree = parser.parse(source).unwrap();
        let classes = parser.extract_classes(&tree);

        assert_eq!(classes.len(), 1);
        assert_eq!(classes[0].name, "Calculator");
        assert!(classes[0].is_exported);
        assert_eq!(classes[0].methods.len(), 2);
        assert_eq!(classes[0].methods[0].name, "add");
        assert_eq!(classes[0].methods[1].name, "multiply");
        assert!(classes[0].methods[1].is_async);
    }
}
