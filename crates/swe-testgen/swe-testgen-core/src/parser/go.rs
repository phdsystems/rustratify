//! Go parser implementation using tree-sitter.

use swe_testgen_common::error::TestGenError;
use swe_testgen_spi::*;
use tree_sitter::Parser;

/// Parser for Go code
pub struct GoParser {
    language: tree_sitter::Language,
}

impl GoParser {
    /// Create a new Go parser
    pub fn new() -> Self {
        Self {
            language: tree_sitter_go::language(),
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

    /// Extract parameter information from a parameter_list node
    fn extract_params(&self, params_node: &tree_sitter::Node, source: &str) -> Vec<ParamInfo> {
        let mut params = Vec::new();
        let source_bytes = source.as_bytes();

        let mut cursor = params_node.walk();
        for child in params_node.children(&mut cursor) {
            match child.kind() {
                "parameter_declaration" => {
                    // Parameter in Go can be: name type, name1, name2 type, or just type
                    let mut param_names = Vec::new();
                    let mut param_type = None;
                    let mut is_variadic = false;

                    let mut param_cursor = child.walk();
                    for param_child in child.children(&mut param_cursor) {
                        match param_child.kind() {
                            "identifier" => {
                                // Parameter name
                                param_names.push(
                                    param_child
                                        .utf8_text(source_bytes)
                                        .unwrap_or("")
                                        .to_string(),
                                );
                            }
                            "variadic_parameter_declaration" => {
                                is_variadic = true;
                                // Extract the type from variadic parameter
                                let mut variadic_cursor = param_child.walk();
                                for variadic_child in param_child.children(&mut variadic_cursor) {
                                    if variadic_child.kind() != "..." {
                                        param_type = Some(format!(
                                            "...{}",
                                            variadic_child
                                                .utf8_text(source_bytes)
                                                .unwrap_or("")
                                        ));
                                    }
                                }
                            }
                            _ if param_child.kind().contains("type")
                                || param_child.kind() == "pointer_type"
                                || param_child.kind() == "slice_type"
                                || param_child.kind() == "array_type"
                                || param_child.kind() == "map_type"
                                || param_child.kind() == "interface_type"
                                || param_child.kind() == "struct_type"
                                || param_child.kind() == "channel_type"
                                || param_child.kind() == "function_type"
                                || param_child.kind() == "qualified_type" =>
                            {
                                if !is_variadic {
                                    param_type = Some(
                                        param_child
                                            .utf8_text(source_bytes)
                                            .unwrap_or("")
                                            .to_string(),
                                    );
                                }
                            }
                            _ => {}
                        }
                    }

                    // If no names were found, this is a type-only parameter
                    if param_names.is_empty() {
                        if let Some(ref type_str) = param_type {
                            params.push(ParamInfo {
                                name: "_".to_string(), // Unnamed parameter
                                type_annotation: Some(type_str.clone()),
                                is_optional: false,
                            });
                        }
                    } else {
                        // Add a parameter for each name with the same type
                        for name in param_names {
                            params.push(ParamInfo {
                                name,
                                type_annotation: param_type.clone(),
                                is_optional: false,
                            });
                        }
                    }
                }
                "variadic_parameter_declaration" => {
                    // Handle top-level variadic parameters
                    let mut param_name = None;
                    let mut param_type = None;

                    let mut variadic_cursor = child.walk();
                    for variadic_child in child.children(&mut variadic_cursor) {
                        match variadic_child.kind() {
                            "identifier" => {
                                param_name = Some(
                                    variadic_child
                                        .utf8_text(source_bytes)
                                        .unwrap_or("")
                                        .to_string(),
                                );
                            }
                            "..." => {} // Skip the ellipsis marker
                            _ => {
                                // This should be the type
                                param_type = Some(format!(
                                    "...{}",
                                    variadic_child
                                        .utf8_text(source_bytes)
                                        .unwrap_or("")
                                ));
                            }
                        }
                    }

                    let name = param_name.unwrap_or_else(|| "_".to_string());
                    params.push(ParamInfo {
                        name,
                        type_annotation: param_type,
                        is_optional: false,
                    });
                }
                _ => {}
            }
        }

        params
    }

    /// Extract return types from a function
    fn extract_return_types(&self, node: &tree_sitter::Node, source: &str) -> Option<String> {
        let source_bytes = source.as_bytes();

        // Look for result type in the function signature
        if let Some(result) = node.child_by_field_name("result") {
            match result.kind() {
                "parameter_list" => {
                    // Multiple return values (or named returns)
                    let mut return_types = Vec::new();
                    let mut cursor = result.walk();

                    for child in result.children(&mut cursor) {
                        if child.kind() == "parameter_declaration" {
                            // Extract type from parameter declaration
                            let mut param_cursor = child.walk();
                            for param_child in child.children(&mut param_cursor) {
                                if param_child.kind() != "identifier" && param_child.kind() != "(" && param_child.kind() != ")" && param_child.kind() != "," {
                                    if let Ok(type_str) = param_child.utf8_text(source_bytes) {
                                        if !type_str.trim().is_empty() {
                                            return_types.push(type_str.trim().to_string());
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if !return_types.is_empty() {
                        return Some(format!("({})", return_types.join(", ")));
                    }
                }
                _ => {
                    // Single return type
                    if let Ok(type_str) = result.utf8_text(source_bytes) {
                        let cleaned = type_str.trim();
                        if !cleaned.is_empty() && cleaned != "()" {
                            return Some(cleaned.to_string());
                        }
                    }
                }
            }
        }

        None
    }

    /// Check if a function is at package level (not a method or nested)
    fn is_package_level(&self, node: &tree_sitter::Node) -> bool {
        let mut current = node.parent();
        while let Some(parent) = current {
            match parent.kind() {
                "source_file" => return true,
                "function_declaration" | "method_declaration" => return false,
                _ => current = parent.parent(),
            }
        }
        false
    }

    /// Check if a function/method is exported (starts with uppercase)
    fn is_exported(&self, name: &str) -> bool {
        name.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)
    }

    /// Extract receiver type from a method declaration
    fn extract_receiver(&self, receiver_node: &tree_sitter::Node, source: &str) -> Option<String> {
        let source_bytes = source.as_bytes();

        let mut cursor = receiver_node.walk();
        for child in receiver_node.children(&mut cursor) {
            if child.kind() == "parameter_declaration" {
                // Get the type from the parameter declaration
                let mut param_cursor = child.walk();
                for param_child in child.children(&mut param_cursor) {
                    if param_child.kind() != "identifier" && param_child.kind() != "(" && param_child.kind() != ")" {
                        if let Ok(type_str) = param_child.utf8_text(source_bytes) {
                            return Some(type_str.trim().to_string());
                        }
                    }
                }
            }
        }

        None
    }
}

impl LanguageParser for GoParser {
    fn language(&self) -> &str {
        "go"
    }

    fn extensions(&self) -> &[&str] {
        &["go"]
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

        // Walk the tree to find function declarations (not methods)
        let mut stack = vec![root];

        while let Some(node) = stack.pop() {
            if node.kind() == "function_declaration" && self.is_package_level(&node) {
                let name = node
                    .child_by_field_name("name")
                    .and_then(|n| n.utf8_text(source_bytes).ok())
                    .unwrap_or("")
                    .to_string();

                // Skip test functions and private functions (unless needed)
                if name.starts_with("Test") || name.starts_with("Benchmark") || name.starts_with("Example") {
                    continue;
                }

                let params_node = node.child_by_field_name("parameters");
                let params = params_node
                    .map(|p| self.extract_params(&p, &tree.source))
                    .unwrap_or_default();

                let return_type = self.extract_return_types(&node, &tree.source);
                let is_exported = self.is_exported(&name);

                functions.push(FunctionInfo {
                    name,
                    params,
                    return_type,
                    is_async: false, // Go doesn't have async/await
                    is_exported,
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

        // In Go, we look for type declarations with struct or interface
        // and then find their associated methods
        let mut type_names = std::collections::HashMap::new();

        // First pass: collect struct and interface types
        let mut stack = vec![root];

        while let Some(node) = stack.pop() {
            if node.kind() == "type_declaration" {
                // Look for type_spec children
                let mut type_cursor = node.walk();
                for child in node.children(&mut type_cursor) {
                    if child.kind() == "type_spec" {
                        // Get the type name
                        if let Some(name_node) = child.child_by_field_name("name") {
                            if let Ok(name) = name_node.utf8_text(source_bytes) {
                                let name_str = name.to_string();

                                // Check if it's a struct or interface
                                if let Some(type_node) = child.child_by_field_name("type") {
                                    if type_node.kind() == "struct_type" || type_node.kind() == "interface_type" {
                                        type_names.insert(name_str.clone(), Vec::new());
                                    }
                                }
                            }
                        }
                    }
                }
            }

            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                stack.push(child);
            }
        }

        // Second pass: collect methods for each type
        // Use a direct iteration to maintain source order
        let mut method_cursor = root.walk();
        for node in root.children(&mut method_cursor) {
            if node.kind() == "method_declaration" {
                // Extract receiver type
                if let Some(receiver) = node.child_by_field_name("receiver") {
                    if let Some(receiver_type) = self.extract_receiver(&receiver, &tree.source) {
                        // Clean up receiver type (remove pointer * and extract base type)
                        let clean_type = receiver_type.trim_start_matches('*').trim().to_string();

                        if type_names.contains_key(&clean_type) {
                            let name = node
                                .child_by_field_name("name")
                                .and_then(|n| n.utf8_text(source_bytes).ok())
                                .unwrap_or("")
                                .to_string();

                            let params_node = node.child_by_field_name("parameters");
                            let params = params_node
                                .map(|p| self.extract_params(&p, &tree.source))
                                .unwrap_or_default();

                            let return_type = self.extract_return_types(&node, &tree.source);
                            let is_exported = self.is_exported(&name);

                            let method_info = FunctionInfo {
                                name,
                                params,
                                return_type,
                                is_async: false,
                                is_exported,
                                start_line: node.start_position().row + 1,
                                end_line: node.end_position().row + 1,
                            };

                            if let Some(methods) = type_names.get_mut(&clean_type) {
                                methods.push(method_info);
                            }
                        }
                    }
                }
            }
        }

        // Convert to ClassInfo
        for (name, methods) in type_names {
            let is_exported = self.is_exported(&name);
            classes.push(ClassInfo {
                name,
                methods,
                is_exported,
            });
        }

        classes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_function() {
        let parser = GoParser::new();
        let source = r#"
package main

func Add(a int, b int) int {
    return a + b
}
        "#;

        let tree = parser.parse(source).unwrap();
        let functions = parser.extract_functions(&tree);

        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name, "Add");
        assert_eq!(functions[0].params.len(), 2);
        assert_eq!(functions[0].params[0].name, "a");
        assert_eq!(functions[0].params[0].type_annotation, Some("int".to_string()));
        assert_eq!(functions[0].params[1].name, "b");
        assert!(functions[0].is_exported);
    }

    #[test]
    fn test_parse_function_multiple_returns() {
        let parser = GoParser::new();
        let source = r#"
package main

func Divide(a, b float64) (float64, error) {
    if b == 0 {
        return 0, errors.New("division by zero")
    }
    return a / b, nil
}
        "#;

        let tree = parser.parse(source).unwrap();
        let functions = parser.extract_functions(&tree);

        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name, "Divide");
        assert_eq!(functions[0].params.len(), 2);
        assert!(functions[0].return_type.is_some());
        assert!(functions[0].is_exported);
    }

    #[test]
    fn test_parse_variadic_function() {
        let parser = GoParser::new();
        let source = r#"
package main

func Sum(nums ...int) int {
    total := 0
    for _, num := range nums {
        total += num
    }
    return total
}
        "#;

        let tree = parser.parse(source).unwrap();
        let functions = parser.extract_functions(&tree);

        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name, "Sum");
        assert_eq!(functions[0].params.len(), 1);
        assert_eq!(functions[0].params[0].name, "nums");
        assert!(functions[0]
            .params[0]
            .type_annotation
            .as_ref()
            .unwrap()
            .starts_with("..."));
    }

    #[test]
    fn test_parse_struct_with_methods() {
        let parser = GoParser::new();
        let source = r#"
package main

type Calculator struct {
    value int
}

func (c *Calculator) Add(n int) {
    c.value += n
}

func (c Calculator) GetValue() int {
    return c.value
}
        "#;

        let tree = parser.parse(source).unwrap();
        let classes = parser.extract_classes(&tree);

        assert_eq!(classes.len(), 1);
        assert_eq!(classes[0].name, "Calculator");
        assert_eq!(classes[0].methods.len(), 2);
        assert_eq!(classes[0].methods[0].name, "Add");
        assert_eq!(classes[0].methods[1].name, "GetValue");
        assert!(classes[0].is_exported);
    }

    #[test]
    fn test_parse_interface() {
        let parser = GoParser::new();
        let source = r#"
package main

type Reader interface {
    Read(p []byte) (n int, err error)
}

type MyReader struct{}

func (r MyReader) Read(p []byte) (int, error) {
    return 0, nil
}
        "#;

        let tree = parser.parse(source).unwrap();
        let classes = parser.extract_classes(&tree);

        // Should find MyReader with its method
        let my_reader = classes.iter().find(|c| c.name == "MyReader");
        assert!(my_reader.is_some());
        assert_eq!(my_reader.unwrap().methods.len(), 1);
        assert_eq!(my_reader.unwrap().methods[0].name, "Read");
    }

    #[test]
    fn test_unexported_function() {
        let parser = GoParser::new();
        let source = r#"
package main

func privateFunc() {
    // private function
}

func PublicFunc() {
    // public function
}
        "#;

        let tree = parser.parse(source).unwrap();
        let functions = parser.extract_functions(&tree);

        assert_eq!(functions.len(), 2);

        let private = functions.iter().find(|f| f.name == "privateFunc").unwrap();
        assert!(!private.is_exported);

        let public = functions.iter().find(|f| f.name == "PublicFunc").unwrap();
        assert!(public.is_exported);
    }

    #[test]
    fn test_skip_test_functions() {
        let parser = GoParser::new();
        let source = r#"
package main

func TestAdd(t *testing.T) {
    // test function
}

func Add(a, b int) int {
    return a + b
}
        "#;

        let tree = parser.parse(source).unwrap();
        let functions = parser.extract_functions(&tree);

        // Should only find Add, not TestAdd
        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name, "Add");
    }
}
