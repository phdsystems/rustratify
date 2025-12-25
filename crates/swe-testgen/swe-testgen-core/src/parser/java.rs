//! Java parser implementation using tree-sitter.

use swe_testgen_common::error::TestGenError;
use swe_testgen_spi::*;
use tree_sitter::Parser;

/// Parser for Java code
pub struct JavaParser {
    language: tree_sitter::Language,
}

impl JavaParser {
    /// Create a new Java parser
    pub fn new() -> Self {
        Self {
            language: tree_sitter_java::language(),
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

    /// Extract parameter information from a formal_parameters node
    fn extract_params(&self, params_node: &tree_sitter::Node, source: &str) -> Vec<ParamInfo> {
        let mut params = Vec::new();
        let source_bytes = source.as_bytes();

        let mut cursor = params_node.walk();
        for child in params_node.children(&mut cursor) {
            if child.kind() == "formal_parameter" {
                // Get parameter name
                let name = child
                    .child_by_field_name("name")
                    .and_then(|n| n.utf8_text(source_bytes).ok())
                    .unwrap_or("")
                    .to_string();

                // Get parameter type
                let type_node = child.child_by_field_name("type");
                let type_annotation = type_node
                    .and_then(|n| n.utf8_text(source_bytes).ok())
                    .map(|s| s.to_string());

                // Check if this is a varargs parameter by looking for "..."
                let is_varargs = type_node
                    .map(|_| {
                        let full_text = child.utf8_text(source_bytes).unwrap_or("");
                        full_text.contains("...")
                    })
                    .unwrap_or(false);

                if !name.is_empty() {
                    params.push(ParamInfo {
                        name,
                        type_annotation,
                        is_optional: is_varargs, // Varargs are optional
                    });
                }
            } else if child.kind() == "spread_parameter" {
                // Handle varargs (e.g., String... args)
                // spread_parameter structure: type_identifier "..." variable_declarator
                let mut spread_cursor = child.walk();
                let mut type_str = None;
                let mut name_str = None;

                for spread_child in child.children(&mut spread_cursor) {
                    match spread_child.kind() {
                        "type_identifier" | "generic_type" => {
                            // This is the type
                            type_str = spread_child.utf8_text(source_bytes).ok().map(|s| s.to_string());
                        }
                        "variable_declarator" => {
                            // The name is inside the variable_declarator
                            name_str = spread_child.utf8_text(source_bytes).ok().map(|s| s.to_string());
                        }
                        "..." => {
                            // Skip the ellipsis
                        }
                        _ => {}
                    }
                }

                if let Some(name) = name_str {
                    params.push(ParamInfo {
                        name,
                        type_annotation: type_str,
                        is_optional: true, // Varargs are technically optional
                    });
                }
            }
        }

        params
    }

    /// Extract modifiers from a method/class declaration
    fn extract_modifiers(&self, node: &tree_sitter::Node, source: &str) -> Vec<String> {
        let mut modifiers = Vec::new();
        let source_bytes = source.as_bytes();

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "modifiers" {
                let mut mod_cursor = child.walk();
                for modifier in child.children(&mut mod_cursor) {
                    if let Ok(text) = modifier.utf8_text(source_bytes) {
                        modifiers.push(text.to_string());
                    }
                }
            }
        }

        modifiers
    }

    /// Extract annotations from a method/class declaration
    fn extract_annotations(&self, node: &tree_sitter::Node, source: &str) -> Vec<String> {
        let mut annotations = Vec::new();
        let source_bytes = source.as_bytes();

        // Look at previous siblings for annotations
        let mut current = node.prev_sibling();
        while let Some(sibling) = current {
            if sibling.kind() == "marker_annotation" || sibling.kind() == "annotation" {
                if let Ok(text) = sibling.utf8_text(source_bytes) {
                    annotations.push(text.to_string());
                }
                current = sibling.prev_sibling();
            } else if sibling.kind() == "modifiers" {
                // Skip modifiers
                current = sibling.prev_sibling();
            } else if sibling.kind() == "line_comment" || sibling.kind() == "block_comment" {
                // Skip comments
                current = sibling.prev_sibling();
            } else {
                break;
            }
        }

        annotations.reverse(); // Restore original order
        annotations
    }

    /// Check if a method is static based on modifiers
    #[allow(dead_code)]
    fn is_static(&self, modifiers: &[String]) -> bool {
        modifiers.iter().any(|m| m == "static")
    }

    /// Check if a method/class is public based on modifiers
    fn is_public(&self, modifiers: &[String]) -> bool {
        modifiers.iter().any(|m| m == "public")
    }

    /// Check if a method/class is protected based on modifiers
    #[allow(dead_code)]
    fn is_protected(&self, modifiers: &[String]) -> bool {
        modifiers.iter().any(|m| m == "protected")
    }

    /// Check if a method/class is private based on modifiers
    fn is_private(&self, modifiers: &[String]) -> bool {
        modifiers.iter().any(|m| m == "private")
    }

    /// Check if the class/method is at top level (not nested)
    fn is_top_level(&self, node: &tree_sitter::Node) -> bool {
        let mut current = node.parent();
        while let Some(parent) = current {
            match parent.kind() {
                "program" => return true,
                "class_declaration" | "interface_declaration" | "enum_declaration" => {
                    // If we hit a class/interface/enum, check if we're inside a method
                    return false;
                }
                "class_body" => {
                    // We're inside a class body, this is a method or nested class
                    if let Some(grandparent) = parent.parent() {
                        // Check if the class itself is top-level
                        return self.is_top_level(&grandparent);
                    }
                    return false;
                }
                _ => current = parent.parent(),
            }
        }
        false
    }
}

impl LanguageParser for JavaParser {
    fn language(&self) -> &str {
        "java"
    }

    fn extensions(&self) -> &[&str] {
        &["java"]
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

        // Walk the tree to find method declarations at module level (outside classes)
        let mut stack = vec![root];

        while let Some(node) = stack.pop() {
            match node.kind() {
                "method_declaration" => {
                    // Only include top-level methods (not inside classes)
                    // Note: In Java, methods are typically inside classes, but we'll
                    // extract them here for completeness. In practice, most Java methods
                    // will be extracted through extract_classes.
                    if self.is_top_level(&node) {
                        let name = node
                            .child_by_field_name("name")
                            .and_then(|n| n.utf8_text(source_bytes).ok())
                            .unwrap_or("")
                            .to_string();

                        let modifiers = self.extract_modifiers(&node, &tree.source);

                        // Skip private methods at top level
                        if self.is_private(&modifiers) {
                            continue;
                        }

                        let params_node = node.child_by_field_name("parameters");
                        let params = params_node
                            .map(|p| self.extract_params(&p, &tree.source))
                            .unwrap_or_default();

                        let return_type = node
                            .child_by_field_name("type")
                            .and_then(|n| n.utf8_text(source_bytes).ok())
                            .map(|s| s.to_string());

                        let is_async = false; // Java doesn't have native async/await
                        let is_exported = self.is_public(&modifiers);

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

        // Walk the tree to find class and interface declarations
        let mut stack = vec![root];

        while let Some(node) = stack.pop() {
            match node.kind() {
                "class_declaration" | "interface_declaration" => {
                    if self.is_top_level(&node) {
                        let name = node
                            .child_by_field_name("name")
                            .and_then(|n| n.utf8_text(source_bytes).ok())
                            .unwrap_or("")
                            .to_string();

                        let modifiers = self.extract_modifiers(&node, &tree.source);

                        // Skip private classes
                        if self.is_private(&modifiers) {
                            continue;
                        }

                        let is_exported = self.is_public(&modifiers);

                        // Extract methods from class/interface body
                        let mut methods = Vec::new();
                        if let Some(body) = node.child_by_field_name("body") {
                            let mut body_cursor = body.walk();
                            for child in body.children(&mut body_cursor) {
                                if child.kind() == "method_declaration" {
                                    let method_name = child
                                        .child_by_field_name("name")
                                        .and_then(|n| n.utf8_text(source_bytes).ok())
                                        .unwrap_or("")
                                        .to_string();

                                    let method_modifiers = self.extract_modifiers(&child, &tree.source);

                                    // Skip private methods unless they're test methods
                                    let annotations = self.extract_annotations(&child, &tree.source);
                                    let is_test = annotations.iter().any(|a| a.contains("@Test"));

                                    if self.is_private(&method_modifiers) && !is_test {
                                        continue;
                                    }

                                    let params_node = child.child_by_field_name("parameters");
                                    let params = params_node
                                        .map(|p| self.extract_params(&p, &tree.source))
                                        .unwrap_or_default();

                                    let return_type = child
                                        .child_by_field_name("type")
                                        .and_then(|n| n.utf8_text(source_bytes).ok())
                                        .map(|s| s.to_string());

                                    let is_async = false; // Java doesn't have native async/await

                                    methods.push(FunctionInfo {
                                        name: method_name,
                                        params,
                                        return_type,
                                        is_async,
                                        is_exported: false, // Methods inherit class export status
                                        start_line: child.start_position().row + 1,
                                        end_line: child.end_position().row + 1,
                                    });
                                } else if child.kind() == "constructor_declaration" {
                                    // Handle constructors
                                    let constructor_name = child
                                        .child_by_field_name("name")
                                        .and_then(|n| n.utf8_text(source_bytes).ok())
                                        .unwrap_or(&name)
                                        .to_string();

                                    let method_modifiers = self.extract_modifiers(&child, &tree.source);

                                    // Skip private constructors
                                    if self.is_private(&method_modifiers) {
                                        continue;
                                    }

                                    let params_node = child.child_by_field_name("parameters");
                                    let params = params_node
                                        .map(|p| self.extract_params(&p, &tree.source))
                                        .unwrap_or_default();

                                    methods.push(FunctionInfo {
                                        name: constructor_name,
                                        params,
                                        return_type: None, // Constructors don't have return types
                                        is_async: false,
                                        is_exported: false,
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
                }
                _ => {}
            }

            // Add children to stack (but not for class bodies, we handle those separately)
            if node.kind() != "class_declaration" && node.kind() != "interface_declaration" {
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    stack.push(child);
                }
            }
        }

        classes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_method() {
        let parser = JavaParser::new();
        let source = r#"
public class Calculator {
    public int add(int a, int b) {
        return a + b;
    }
}
        "#;

        let tree = parser.parse(source).unwrap();
        let classes = parser.extract_classes(&tree);

        assert_eq!(classes.len(), 1);
        assert_eq!(classes[0].name, "Calculator");
        assert_eq!(classes[0].methods.len(), 1);
        assert_eq!(classes[0].methods[0].name, "add");
        assert_eq!(classes[0].methods[0].params.len(), 2);
        assert_eq!(classes[0].methods[0].params[0].name, "a");
        assert_eq!(classes[0].methods[0].params[0].type_annotation, Some("int".to_string()));
    }

    #[test]
    fn test_parse_class_with_constructor() {
        let parser = JavaParser::new();
        let source = r#"
public class Person {
    private String name;
    private int age;

    public Person(String name, int age) {
        this.name = name;
        this.age = age;
    }

    public String getName() {
        return name;
    }
}
        "#;

        let tree = parser.parse(source).unwrap();
        let classes = parser.extract_classes(&tree);

        assert_eq!(classes.len(), 1);
        assert_eq!(classes[0].name, "Person");
        assert!(classes[0].is_exported);
        assert_eq!(classes[0].methods.len(), 2); // Constructor + getName
        assert_eq!(classes[0].methods[0].name, "Person");
        assert_eq!(classes[0].methods[0].params.len(), 2);
        assert_eq!(classes[0].methods[1].name, "getName");
    }

    #[test]
    fn test_parse_interface() {
        let parser = JavaParser::new();
        let source = r#"
public interface Calculator {
    int add(int a, int b);
    int subtract(int a, int b);
}
        "#;

        let tree = parser.parse(source).unwrap();
        let classes = parser.extract_classes(&tree);

        assert_eq!(classes.len(), 1);
        assert_eq!(classes[0].name, "Calculator");
        assert!(classes[0].is_exported);
        assert_eq!(classes[0].methods.len(), 2);
    }

    #[test]
    fn test_parse_static_method() {
        let parser = JavaParser::new();
        let source = r#"
public class MathUtils {
    public static int multiply(int a, int b) {
        return a * b;
    }
}
        "#;

        let tree = parser.parse(source).unwrap();
        let classes = parser.extract_classes(&tree);

        assert_eq!(classes.len(), 1);
        assert_eq!(classes[0].methods.len(), 1);
        assert_eq!(classes[0].methods[0].name, "multiply");
    }

    #[test]
    fn test_parse_varargs() {
        let parser = JavaParser::new();
        let source = r#"
public class StringUtils {
    public static String concat(String... strings) {
        return String.join("", strings);
    }
}
        "#;

        let tree = parser.parse(source).unwrap();
        let classes = parser.extract_classes(&tree);

        assert_eq!(classes.len(), 1);
        assert_eq!(classes[0].methods.len(), 1);
        assert_eq!(classes[0].methods[0].params.len(), 1);
        assert_eq!(classes[0].methods[0].params[0].name, "strings");
        assert!(classes[0].methods[0].params[0].is_optional);
    }

    #[test]
    fn test_skip_private_methods() {
        let parser = JavaParser::new();
        let source = r#"
public class MyClass {
    public void publicMethod() {}
    private void privateMethod() {}
    protected void protectedMethod() {}
}
        "#;

        let tree = parser.parse(source).unwrap();
        let classes = parser.extract_classes(&tree);

        assert_eq!(classes.len(), 1);
        // Should only include public and protected methods
        assert_eq!(classes[0].methods.len(), 2);
        assert_eq!(classes[0].methods[0].name, "publicMethod");
        assert_eq!(classes[0].methods[1].name, "protectedMethod");
    }
}
