//! Rust parser implementation using tree-sitter.

use swe_testgen_common::error::TestGenError;
use swe_testgen_spi::*;
use tree_sitter::Parser;

/// Parser for Rust code
pub struct RustParser {
    language: tree_sitter::Language,
}

impl RustParser {
    /// Create a new Rust parser
    pub fn new() -> Self {
        Self {
            language: tree_sitter_rust::language(),
        }
    }

    /// Helper to convert tree-sitter node to our Node type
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
        let source_bytes = source.as_bytes();

        let mut cursor = params_node.walk();
        for child in params_node.children(&mut cursor) {
            match child.kind() {
                "parameter" => {
                    // Regular parameter
                    let mut param_name = String::new();
                    let mut param_type = None;
                    let mut is_mutable = false;

                    let mut param_cursor = child.walk();
                    for param_child in child.children(&mut param_cursor) {
                        match param_child.kind() {
                            "mut_pattern" => {
                                is_mutable = true;
                                // Get the identifier from mut pattern
                                if let Some(ident) = param_child.child(1) {
                                    if ident.kind() == "identifier" {
                                        param_name = ident
                                            .utf8_text(source_bytes)
                                            .unwrap_or("")
                                            .to_string();
                                    }
                                }
                            }
                            "identifier" => {
                                if param_name.is_empty() {
                                    param_name = param_child
                                        .utf8_text(source_bytes)
                                        .unwrap_or("")
                                        .to_string();
                                }
                            }
                            _ if param_child.kind().contains("type") ||
                                 param_child.kind() == "reference_type" ||
                                 param_child.kind() == "generic_type" => {
                                param_type = Some(
                                    param_child
                                        .utf8_text(source_bytes)
                                        .unwrap_or("")
                                        .to_string()
                                );
                            }
                            _ => {}
                        }
                    }

                    // Get type from field if not found
                    if param_type.is_none() {
                        param_type = child
                            .child_by_field_name("type")
                            .and_then(|n| n.utf8_text(source_bytes).ok())
                            .map(|s| s.to_string());
                    }

                    if !param_name.is_empty() {
                        // Add mut prefix if mutable
                        let display_name = if is_mutable {
                            format!("mut {}", param_name)
                        } else {
                            param_name
                        };

                        params.push(ParamInfo {
                            name: display_name,
                            type_annotation: param_type,
                            is_optional: false, // Rust doesn't have truly optional params
                        });
                    }
                }
                "self_parameter" => {
                    // Skip self parameter
                    continue;
                }
                _ => {}
            }
        }

        params
    }

    /// Check if a function is async
    fn is_async(&self, node: &tree_sitter::Node, source: &str) -> bool {
        let source_bytes = source.as_bytes();

        // Check for async keyword in function modifiers
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "async" {
                return true;
            }
            if let Ok(text) = child.utf8_text(source_bytes) {
                if text == "async" {
                    return true;
                }
            }
        }

        false
    }

    /// Check if a function is public
    fn is_public(&self, node: &tree_sitter::Node, source: &str) -> bool {
        let source_bytes = source.as_bytes();

        // Check for visibility modifier
        if let Some(vis) = node.child_by_field_name("visibility") {
            if let Ok(text) = vis.utf8_text(source_bytes) {
                return text.contains("pub");
            }
        }

        // Check children for visibility
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "visibility_modifier" {
                if let Ok(text) = child.utf8_text(source_bytes) {
                    return text.contains("pub");
                }
            }
        }

        false
    }

    /// Extract return type from function
    fn extract_return_type(&self, node: &tree_sitter::Node, source: &str) -> Option<String> {
        let source_bytes = source.as_bytes();

        // Look for return type after ->
        let mut cursor = node.walk();
        let mut found_arrow = false;

        for child in node.children(&mut cursor) {
            if let Ok(text) = child.utf8_text(source_bytes) {
                if text == "->" {
                    found_arrow = true;
                    continue;
                }
            }

            if found_arrow && (child.kind().contains("type") || child.kind() == "identifier") {
                return child.utf8_text(source_bytes).ok().map(|s| s.to_string());
            }
        }

        None
    }
}

impl LanguageParser for RustParser {
    fn language(&self) -> &str {
        "rust"
    }

    fn extensions(&self) -> &[&str] {
        &["rs"]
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

        // Walk the tree to find function items
        let mut stack = vec![root];

        while let Some(node) = stack.pop() {
            if node.kind() == "function_item" {
                let name = node
                    .child_by_field_name("name")
                    .and_then(|n| n.utf8_text(source_bytes).ok())
                    .unwrap_or("")
                    .to_string();

                // Only include public functions or test functions
                let is_public = self.is_public(&node, &tree.source);
                let is_test = name.starts_with("test_") ||
                             node.utf8_text(source_bytes)
                                 .unwrap_or("")
                                 .contains("#[test]");

                if !is_public && !is_test {
                    // Skip private non-test functions
                    continue;
                }

                let params_node = node.child_by_field_name("parameters");
                let params = params_node
                    .map(|p| self.extract_params(&p, &tree.source))
                    .unwrap_or_default();

                let return_type = self.extract_return_type(&node, &tree.source);

                let is_async = self.is_async(&node, &tree.source);

                functions.push(FunctionInfo {
                    name,
                    params,
                    return_type,
                    is_async,
                    is_exported: is_public,
                    start_line: node.start_position().row + 1,
                    end_line: node.end_position().row + 1,
                });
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

        // In Rust, we treat impl blocks as "classes" for the purposes of test generation
        let mut stack = vec![root];

        // First collect struct names
        let mut struct_names = std::collections::HashSet::new();
        let mut temp_stack = vec![root];

        while let Some(node) = temp_stack.pop() {
            if node.kind() == "struct_item" {
                if let Some(name_node) = node.child_by_field_name("name") {
                    if let Ok(name) = name_node.utf8_text(source_bytes) {
                        struct_names.insert(name.to_string());
                    }
                }
            }

            let mut temp_cursor = node.walk();
            for child in node.children(&mut temp_cursor) {
                temp_stack.push(child);
            }
        }

        // Now find impl blocks
        while let Some(node) = stack.pop() {
            if node.kind() == "impl_item" {
                let type_name = node
                    .child_by_field_name("type")
                    .and_then(|n| n.utf8_text(source_bytes).ok())
                    .unwrap_or("")
                    .to_string();

                // Only process impl blocks for structs we found
                if type_name.is_empty() || !struct_names.contains(&type_name) {
                    // Add children to stack and continue
                    let mut cursor = node.walk();
                    for child in node.children(&mut cursor) {
                        stack.push(child);
                    }
                    continue;
                }

                let is_exported = true; // If the impl is visible, consider it exported

                // Extract methods from impl block
                let mut methods = Vec::new();
                if let Some(body) = node.child_by_field_name("body") {
                    let mut body_cursor = body.walk();
                    for child in body.children(&mut body_cursor) {
                        if child.kind() == "function_item" {
                            let method_name = child
                                .child_by_field_name("name")
                                .and_then(|n| n.utf8_text(source_bytes).ok())
                                .unwrap_or("")
                                .to_string();

                            // Only include public methods
                            if !self.is_public(&child, &tree.source) {
                                continue;
                            }

                            let params_node = child.child_by_field_name("parameters");
                            let params = params_node
                                .map(|p| self.extract_params(&p, &tree.source))
                                .unwrap_or_default();

                            let return_type = self.extract_return_type(&child, &tree.source);
                            let is_async = self.is_async(&child, &tree.source);

                            methods.push(FunctionInfo {
                                name: method_name,
                                params,
                                return_type,
                                is_async,
                                is_exported: false, // Methods inherit impl export status
                                start_line: child.start_position().row + 1,
                                end_line: child.end_position().row + 1,
                            });
                        }
                    }
                }

                if !methods.is_empty() {
                    classes.push(ClassInfo {
                        name: type_name,
                        methods,
                        is_exported,
                    });
                }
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
        let parser = RustParser::new();
        let source = r#"
pub fn hello(name: &str) -> String {
    format!("Hello, {}!", name)
}
        "#;

        let tree = parser.parse(source).unwrap();
        let functions = parser.extract_functions(&tree);

        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name, "hello");
        assert_eq!(functions[0].params.len(), 1);
        assert!(functions[0].is_exported);
    }

    #[test]
    fn test_parse_async_function() {
        let parser = RustParser::new();
        let source = r#"
pub async fn fetch_data(url: &str) -> Result<String, Error> {
    Ok(String::new())
}
        "#;

        let tree = parser.parse(source).unwrap();
        let functions = parser.extract_functions(&tree);

        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name, "fetch_data");
        assert!(functions[0].is_async);
    }

    #[test]
    fn test_parse_impl_block() {
        let parser = RustParser::new();
        let source = r#"
struct Calculator;

impl Calculator {
    pub fn add(&self, a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn subtract(&self, a: i32, b: i32) -> i32 {
        a - b
    }
}
        "#;

        let tree = parser.parse(source).unwrap();
        let classes = parser.extract_classes(&tree);

        assert_eq!(classes.len(), 1);
        assert_eq!(classes[0].name, "Calculator");
        assert_eq!(classes[0].methods.len(), 2);
        assert_eq!(classes[0].methods[0].name, "add");
        assert_eq!(classes[0].methods[1].name, "subtract");
    }

    #[test]
    fn test_parse_mutable_params() {
        let parser = RustParser::new();
        let source = r#"
pub fn increment(mut x: i32) -> i32 {
    x += 1;
    x
}
        "#;

        let tree = parser.parse(source).unwrap();
        let functions = parser.extract_functions(&tree);

        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].params.len(), 1);
    }
}
