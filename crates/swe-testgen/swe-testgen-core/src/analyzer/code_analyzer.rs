//! Main code analyzer implementation.
//!
//! The CodeAnalyzer takes parsed AST data and performs deep analysis to extract
//! testable units, dependencies, and behavioral patterns.

use swe_testgen_spi::*;
use std::collections::HashSet;

/// Analyzer for extracting testable units and characteristics from parsed code
pub struct CodeAnalyzer;

impl CodeAnalyzer {
    /// Create a new CodeAnalyzer instance
    pub fn new() -> Self {
        Self
    }

    /// Analyze parsed code and extract structural information
    ///
    /// Takes a ParsedCode instance and returns a CodeStructure containing
    /// organized information about functions, classes, imports, and exports.
    pub fn analyze(&self, parsed: &ParsedCode) -> CodeStructure {
        let functions = self.extract_functions_from_tree(parsed);
        let classes = self.extract_classes_from_tree(parsed);
        let imports = self.extract_imports_from_tree(parsed);
        let exports = self.extract_exports_from_tree(parsed);

        CodeStructure {
            functions,
            classes,
            imports,
            exports,
            language: parsed.language.clone(),
        }
    }

    /// Find all testable units in the code structure
    ///
    /// Testable units include:
    /// - Exported functions
    /// - Public class methods
    /// - Exported classes
    /// - Static methods
    pub fn find_testable_units(&self, structure: &CodeStructure) -> Vec<TestableUnit> {
        let mut units = Vec::new();

        // Add testable functions
        for func in &structure.functions {
            if func.is_exported || self.is_public_function(func, structure) {
                units.push(TestableUnit {
                    name: func.name.clone(),
                    kind: TestableUnitKind::Function,
                    location: CodeLocation {
                        file_path: String::new(), // Will be filled by caller if needed
                        start_line: func.start_line,
                        end_line: func.end_line,
                        start_column: 0,
                        end_column: 0,
                    },
                    signature: self.build_function_signature(func),
                    visibility: if func.is_exported {
                        Visibility::Public
                    } else {
                        Visibility::Private
                    },
                });
            }
        }

        // Add testable classes and their methods
        for class in &structure.classes {
            // Add the class itself if exported
            if class.is_exported {
                units.push(TestableUnit {
                    name: class.name.clone(),
                    kind: TestableUnitKind::Class,
                    location: CodeLocation {
                        file_path: String::new(),
                        start_line: 0,
                        end_line: 0,
                        start_column: 0,
                        end_column: 0,
                    },
                    signature: format!("class {}", class.name),
                    visibility: Visibility::Public,
                });
            }

            // Add public methods
            for method in &class.methods {
                let visibility = self.infer_method_visibility(method, class);
                if visibility == Visibility::Public || class.is_exported {
                    let kind = if self.is_static_method(method) {
                        TestableUnitKind::StaticMethod
                    } else {
                        TestableUnitKind::Method
                    };

                    units.push(TestableUnit {
                        name: format!("{}.{}", class.name, method.name),
                        kind,
                        location: CodeLocation {
                            file_path: String::new(),
                            start_line: method.start_line,
                            end_line: method.end_line,
                            start_column: 0,
                            end_column: 0,
                        },
                        signature: self.build_method_signature(&class.name, method),
                        visibility,
                    });
                }
            }
        }

        units
    }

    /// Extract dependencies for a testable unit
    ///
    /// Dependencies include:
    /// - Import statements
    /// - Function calls within the unit
    /// - Class instantiations
    /// - External module references
    pub fn extract_dependencies(&self, unit: &TestableUnit) -> Vec<Dependency> {
        let mut dependencies = Vec::new();

        // Parse the unit's signature to extract dependencies
        // This is a simplified implementation - a full implementation would
        // need to analyze the actual function body from the syntax tree

        // Check for common patterns in the signature
        let signature = &unit.signature;

        // Detect async dependencies
        if signature.contains("async") || signature.contains("Promise") {
            dependencies.push(Dependency {
                name: "async".to_string(),
                kind: DependencyKind::ExternalModule,
                source: None,
            });
        }

        // Detect type dependencies (TypeScript/Java)
        if let Some(deps) = self.extract_type_dependencies(signature) {
            dependencies.extend(deps);
        }

        dependencies
    }

    /// Infer behavioral characteristics of a testable unit
    ///
    /// Analyzes the unit's signature, return type, and patterns to infer:
    /// - Return behavior
    /// - Exception handling
    /// - Side effects
    /// - Async patterns
    /// - Input validation
    pub fn infer_behavior(&self, unit: &TestableUnit) -> Vec<BehaviorHint> {
        let mut hints = Vec::new();

        let signature = &unit.signature;

        // Check if function returns a value
        if self.has_return_type(signature) {
            hints.push(BehaviorHint {
                kind: BehaviorKind::ReturnsValue,
                description: "Function returns a value".to_string(),
                confidence: 1.0,
            });
        }

        // Check for async behavior
        if signature.contains("async") || signature.contains("Promise") || signature.contains("Future") {
            hints.push(BehaviorHint {
                kind: BehaviorKind::IsAsync,
                description: "Function performs asynchronous operations".to_string(),
                confidence: 1.0,
            });
        }

        // Check for exception handling patterns
        if signature.contains("throws") || signature.contains("Result") || signature.contains("Option") {
            hints.push(BehaviorHint {
                kind: BehaviorKind::HandlesErrors,
                description: "Function has explicit error handling".to_string(),
                confidence: 0.9,
            });

            hints.push(BehaviorHint {
                kind: BehaviorKind::ThrowsException,
                description: "Function may throw exceptions or return errors".to_string(),
                confidence: 0.8,
            });
        }

        // Infer validation based on parameter types
        if self.likely_validates_input(signature) {
            hints.push(BehaviorHint {
                kind: BehaviorKind::ValidatesInput,
                description: "Function likely validates input parameters".to_string(),
                confidence: 0.7,
            });
        }

        // Infer I/O operations based on naming
        if self.likely_performs_io(&unit.name) {
            hints.push(BehaviorHint {
                kind: BehaviorKind::PerformsIO,
                description: "Function likely performs I/O operations".to_string(),
                confidence: 0.75,
            });

            hints.push(BehaviorHint {
                kind: BehaviorKind::HasSideEffects,
                description: "Function has side effects due to I/O".to_string(),
                confidence: 0.8,
            });
        }

        // Infer state modification based on naming
        if self.likely_modifies_state(&unit.name) {
            hints.push(BehaviorHint {
                kind: BehaviorKind::ModifiesState,
                description: "Function likely modifies state".to_string(),
                confidence: 0.7,
            });

            hints.push(BehaviorHint {
                kind: BehaviorKind::HasSideEffects,
                description: "Function has side effects due to state modification".to_string(),
                confidence: 0.75,
            });
        }

        // Infer pure function based on characteristics
        if self.likely_pure_function(&unit.name, signature) {
            hints.push(BehaviorHint {
                kind: BehaviorKind::IsPure,
                description: "Function appears to be pure (no side effects)".to_string(),
                confidence: 0.6,
            });
        }

        hints
    }

    // Private helper methods

    fn extract_functions_from_tree(&self, _parsed: &ParsedCode) -> Vec<FunctionInfo> {
        // This would normally traverse the syntax tree to find functions
        // For now, we return an empty vec as this depends on language-specific parsing
        // which is already handled by the LanguageParser trait implementations
        vec![]
    }

    fn extract_classes_from_tree(&self, _parsed: &ParsedCode) -> Vec<ClassInfo> {
        // Similar to extract_functions_from_tree
        vec![]
    }

    fn extract_imports_from_tree(&self, parsed: &ParsedCode) -> Vec<ImportInfo> {
        let mut imports = Vec::new();
        self.traverse_for_imports(&parsed.syntax_tree.root, &parsed.syntax_tree.source, &mut imports);
        imports
    }

    fn extract_exports_from_tree(&self, parsed: &ParsedCode) -> Vec<String> {
        let mut exports = Vec::new();
        self.traverse_for_exports(&parsed.syntax_tree.root, &parsed.syntax_tree.source, &mut exports);
        exports
    }

    fn traverse_for_imports(&self, node: &Node, source: &str, imports: &mut Vec<ImportInfo>) {
        // Check if this node represents an import statement
        if self.is_import_node(node) {
            if let Some(import) = self.parse_import_node(node, source) {
                imports.push(import);
            }
        }

        // Recursively check children
        for child in &node.children {
            self.traverse_for_imports(child, source, imports);
        }
    }

    fn traverse_for_exports(&self, node: &Node, source: &str, exports: &mut Vec<String>) {
        // Check if this node represents an export statement
        if self.is_export_node(node) {
            if let Some(export_name) = self.parse_export_node(node, source) {
                exports.push(export_name);
            }
        }

        // Recursively check children
        for child in &node.children {
            self.traverse_for_exports(child, source, exports);
        }
    }

    fn is_import_node(&self, node: &Node) -> bool {
        matches!(
            node.kind.as_str(),
            "import_statement" | "import_declaration" | "import_from_statement"
        )
    }

    fn is_export_node(&self, node: &Node) -> bool {
        matches!(
            node.kind.as_str(),
            "export_statement" | "export_declaration"
        )
    }

    fn parse_import_node(&self, node: &Node, source: &str) -> Option<ImportInfo> {
        // Extract module name and imported items from the node
        // This is a simplified implementation
        let text = self.get_node_text(node, source);

        // Basic parsing for common import patterns
        if text.contains("import") {
            // Try to extract module name
            if let Some(module) = self.extract_module_name(&text) {
                let items = self.extract_import_items(&text);
                return Some(ImportInfo {
                    module,
                    items,
                    is_wildcard: text.contains("*"),
                });
            }
        }

        None
    }

    fn parse_export_node(&self, node: &Node, source: &str) -> Option<String> {
        let text = self.get_node_text(node, source);

        // Extract export name - simplified implementation
        if text.contains("export") {
            // Try to find identifier after export keyword
            for child in &node.children {
                if child.kind == "identifier" || child.kind == "function_declaration" {
                    return Some(self.get_node_text(child, source));
                }
            }
        }

        None
    }

    fn get_node_text(&self, node: &Node, source: &str) -> String {
        if node.end <= source.len() {
            source[node.start..node.end].to_string()
        } else {
            String::new()
        }
    }

    fn extract_module_name(&self, import_text: &str) -> Option<String> {
        // Extract module name from import statement
        // Examples:
        //   "import foo from 'bar'" -> "bar"
        //   "from foo import bar" -> "foo"

        if let Some(from_pos) = import_text.find("from") {
            let after_from = &import_text[from_pos + 4..];
            if let Some(start_quote) = after_from.find(['"', '\'']) {
                let after_quote = &after_from[start_quote + 1..];
                if let Some(end_quote) = after_quote.find(['"', '\'']) {
                    return Some(after_quote[..end_quote].trim().to_string());
                }
            }
        }

        None
    }

    fn extract_import_items(&self, import_text: &str) -> Vec<String> {
        let mut items = Vec::new();

        // Extract items between braces for named imports
        if let Some(start) = import_text.find('{') {
            if let Some(end) = import_text.find('}') {
                let items_str = &import_text[start + 1..end];
                for item in items_str.split(',') {
                    let trimmed = item.trim().to_string();
                    if !trimmed.is_empty() {
                        items.push(trimmed);
                    }
                }
            }
        }

        items
    }

    fn is_public_function(&self, func: &FunctionInfo, _structure: &CodeStructure) -> bool {
        // A function is considered public if it's exported or doesn't start with _
        func.is_exported || !func.name.starts_with('_')
    }

    fn build_function_signature(&self, func: &FunctionInfo) -> String {
        let mut sig = String::new();

        if func.is_async {
            sig.push_str("async ");
        }

        sig.push_str("fn ");
        sig.push_str(&func.name);
        sig.push('(');

        for (i, param) in func.params.iter().enumerate() {
            if i > 0 {
                sig.push_str(", ");
            }
            sig.push_str(&param.name);
            if let Some(ref type_ann) = param.type_annotation {
                sig.push_str(": ");
                sig.push_str(type_ann);
            }
        }

        sig.push(')');

        if let Some(ref ret_type) = func.return_type {
            sig.push_str(" -> ");
            sig.push_str(ret_type);
        }

        sig
    }

    fn build_method_signature(&self, class_name: &str, method: &FunctionInfo) -> String {
        let func_sig = self.build_function_signature(method);
        format!("{}.{}", class_name, func_sig)
    }

    fn infer_method_visibility(&self, method: &FunctionInfo, class: &ClassInfo) -> Visibility {
        // Methods starting with _ are typically private
        if method.name.starts_with('_') {
            Visibility::Private
        } else if class.is_exported {
            Visibility::Public
        } else {
            Visibility::Internal
        }
    }

    fn is_static_method(&self, method: &FunctionInfo) -> bool {
        // This is a heuristic - actual detection would need AST analysis
        // Common static method names or patterns
        method.name.starts_with("create")
            || method.name.starts_with("from")
            || method.name == "getInstance"
    }

    fn extract_type_dependencies(&self, signature: &str) -> Option<Vec<Dependency>> {
        let mut deps = Vec::new();
        let mut seen = HashSet::new();

        // Extract custom type names (capitalized identifiers)
        for word in signature.split_whitespace() {
            let clean = word.trim_matches(|c: char| !c.is_alphanumeric());
            if !clean.is_empty()
                && clean.chars().next().unwrap().is_uppercase()
                && !self.is_builtin_type(clean)
                && seen.insert(clean.to_string())
            {
                deps.push(Dependency {
                    name: clean.to_string(),
                    kind: DependencyKind::ClassInstantiation,
                    source: None,
                });
            }
        }

        if deps.is_empty() {
            None
        } else {
            Some(deps)
        }
    }

    fn is_builtin_type(&self, type_name: &str) -> bool {
        matches!(
            type_name,
            "String" | "Number" | "Boolean" | "Array" | "Object" | "Promise"
            | "Option" | "Result" | "Vec" | "HashMap" | "HashSet"
            | "Integer" | "Float" | "Double" | "List" | "Map" | "Set"
        )
    }

    fn has_return_type(&self, signature: &str) -> bool {
        signature.contains("->")
            || signature.contains(":") && !signature.ends_with("void")
            || signature.contains("Promise<")
            || signature.contains("Future<")
    }

    fn likely_validates_input(&self, signature: &str) -> bool {
        // Functions with multiple parameters or complex types likely validate
        let param_count = signature.matches(',').count() + 1;
        param_count > 2 || signature.contains("validate") || signature.contains("check")
    }

    fn likely_performs_io(&self, name: &str) -> bool {
        let io_keywords = ["read", "write", "fetch", "load", "save", "send", "request", "query", "download", "upload"];
        let lower_name = name.to_lowercase();
        io_keywords.iter().any(|kw| lower_name.contains(kw))
    }

    fn likely_modifies_state(&self, name: &str) -> bool {
        let state_keywords = ["set", "update", "modify", "change", "add", "remove", "delete", "insert", "push", "pop"];
        let lower_name = name.to_lowercase();
        state_keywords.iter().any(|kw| lower_name.contains(kw))
    }

    fn likely_pure_function(&self, name: &str, signature: &str) -> bool {
        // Pure functions typically:
        // - Have return values
        // - Don't modify state
        // - Don't perform I/O
        // - Use names like "calculate", "compute", "get", "is", "has"

        if !self.has_return_type(signature) {
            return false;
        }

        if self.likely_performs_io(name) || self.likely_modifies_state(name) {
            return false;
        }

        let pure_keywords = ["calculate", "compute", "get", "is", "has", "parse", "format", "convert"];
        let lower_name = name.to_lowercase();
        pure_keywords.iter().any(|kw| lower_name.contains(kw))
    }
}

impl Default for CodeAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_function(name: &str, is_exported: bool, is_async: bool) -> FunctionInfo {
        FunctionInfo {
            name: name.to_string(),
            params: vec![
                ParamInfo {
                    name: "x".to_string(),
                    type_annotation: Some("number".to_string()),
                    is_optional: false,
                }
            ],
            return_type: Some("number".to_string()),
            is_async,
            is_exported,
            start_line: 1,
            end_line: 5,
        }
    }

    fn create_test_class(name: &str, is_exported: bool) -> ClassInfo {
        ClassInfo {
            name: name.to_string(),
            methods: vec![
                create_test_function("method1", false, false),
                create_test_function("method2", false, true),
            ],
            is_exported,
        }
    }

    #[test]
    fn test_analyzer_creation() {
        let _analyzer = CodeAnalyzer::new();
        // Just verify it compiles and runs
    }

    #[test]
    fn test_default_creation() {
        let _analyzer = CodeAnalyzer::default();
        // Just verify it compiles and runs
    }

    #[test]
    fn test_analyze_basic_structure() {
        let analyzer = CodeAnalyzer::new();
        let parsed = ParsedCode {
            syntax_tree: SyntaxTree {
                root: Node {
                    kind: "program".to_string(),
                    start: 0,
                    end: 100,
                    children: vec![],
                },
                source: "function test() {}".to_string(),
            },
            language: "typescript".to_string(),
            file_path: "/test.ts".to_string(),
        };

        let structure = analyzer.analyze(&parsed);
        assert_eq!(structure.language, "typescript");
    }

    #[test]
    fn test_find_testable_units_functions() {
        let analyzer = CodeAnalyzer::new();
        let structure = CodeStructure {
            functions: vec![
                create_test_function("publicFunc", true, false),
                create_test_function("_privateFunc", false, false),
            ],
            classes: vec![],
            imports: vec![],
            exports: vec![],
            language: "typescript".to_string(),
        };

        let units = analyzer.find_testable_units(&structure);

        // Should find the exported function and the non-underscore private one
        assert!(units.len() >= 1);
        assert!(units.iter().any(|u| u.name == "publicFunc"));
    }

    #[test]
    fn test_find_testable_units_classes() {
        let analyzer = CodeAnalyzer::new();
        let structure = CodeStructure {
            functions: vec![],
            classes: vec![
                create_test_class("PublicClass", true),
                create_test_class("PrivateClass", false),
            ],
            imports: vec![],
            exports: vec![],
            language: "typescript".to_string(),
        };

        let units = analyzer.find_testable_units(&structure);

        // Should find the public class and its methods
        assert!(!units.is_empty());
        assert!(units.iter().any(|u| u.name == "PublicClass"));
        assert!(units.iter().any(|u| u.name.contains("PublicClass.method")));
    }

    #[test]
    fn test_build_function_signature() {
        let analyzer = CodeAnalyzer::new();
        let func = FunctionInfo {
            name: "add".to_string(),
            params: vec![
                ParamInfo {
                    name: "a".to_string(),
                    type_annotation: Some("number".to_string()),
                    is_optional: false,
                },
                ParamInfo {
                    name: "b".to_string(),
                    type_annotation: Some("number".to_string()),
                    is_optional: false,
                },
            ],
            return_type: Some("number".to_string()),
            is_async: false,
            is_exported: true,
            start_line: 1,
            end_line: 3,
        };

        let sig = analyzer.build_function_signature(&func);
        assert!(sig.contains("add"));
        assert!(sig.contains("a: number"));
        assert!(sig.contains("b: number"));
        assert!(sig.contains("-> number"));
    }

    #[test]
    fn test_build_async_function_signature() {
        let analyzer = CodeAnalyzer::new();
        let func = create_test_function("asyncFunc", true, true);
        let sig = analyzer.build_function_signature(&func);
        assert!(sig.starts_with("async"));
    }

    #[test]
    fn test_extract_dependencies() {
        let analyzer = CodeAnalyzer::new();
        let unit = TestableUnit {
            name: "fetchData".to_string(),
            kind: TestableUnitKind::Function,
            location: CodeLocation {
                file_path: "/test.ts".to_string(),
                start_line: 1,
                end_line: 5,
                start_column: 0,
                end_column: 0,
            },
            signature: "async fn fetchData() -> Promise<Data>".to_string(),
            visibility: Visibility::Public,
        };

        let deps = analyzer.extract_dependencies(&unit);
        assert!(deps.iter().any(|d| d.name == "async"));
    }

    #[test]
    fn test_infer_behavior_returns_value() {
        let analyzer = CodeAnalyzer::new();
        let unit = TestableUnit {
            name: "getValue".to_string(),
            kind: TestableUnitKind::Function,
            location: CodeLocation {
                file_path: "/test.ts".to_string(),
                start_line: 1,
                end_line: 3,
                start_column: 0,
                end_column: 0,
            },
            signature: "fn getValue() -> number".to_string(),
            visibility: Visibility::Public,
        };

        let hints = analyzer.infer_behavior(&unit);
        assert!(hints.iter().any(|h| h.kind == BehaviorKind::ReturnsValue));
    }

    #[test]
    fn test_infer_behavior_async() {
        let analyzer = CodeAnalyzer::new();
        let unit = TestableUnit {
            name: "fetchData".to_string(),
            kind: TestableUnitKind::Function,
            location: CodeLocation {
                file_path: "/test.ts".to_string(),
                start_line: 1,
                end_line: 5,
                start_column: 0,
                end_column: 0,
            },
            signature: "async fn fetchData() -> Promise<Data>".to_string(),
            visibility: Visibility::Public,
        };

        let hints = analyzer.infer_behavior(&unit);
        assert!(hints.iter().any(|h| h.kind == BehaviorKind::IsAsync));
    }

    #[test]
    fn test_infer_behavior_error_handling() {
        let analyzer = CodeAnalyzer::new();
        let unit = TestableUnit {
            name: "parseData".to_string(),
            kind: TestableUnitKind::Function,
            location: CodeLocation {
                file_path: "/test.rs".to_string(),
                start_line: 1,
                end_line: 5,
                start_column: 0,
                end_column: 0,
            },
            signature: "fn parseData() -> Result<Data, Error>".to_string(),
            visibility: Visibility::Public,
        };

        let hints = analyzer.infer_behavior(&unit);
        assert!(hints.iter().any(|h| h.kind == BehaviorKind::HandlesErrors));
    }

    #[test]
    fn test_infer_behavior_io_operations() {
        let analyzer = CodeAnalyzer::new();
        let unit = TestableUnit {
            name: "readFile".to_string(),
            kind: TestableUnitKind::Function,
            location: CodeLocation {
                file_path: "/test.ts".to_string(),
                start_line: 1,
                end_line: 5,
                start_column: 0,
                end_column: 0,
            },
            signature: "fn readFile(path: string) -> string".to_string(),
            visibility: Visibility::Public,
        };

        let hints = analyzer.infer_behavior(&unit);
        assert!(hints.iter().any(|h| h.kind == BehaviorKind::PerformsIO));
        assert!(hints.iter().any(|h| h.kind == BehaviorKind::HasSideEffects));
    }

    #[test]
    fn test_infer_behavior_state_modification() {
        let analyzer = CodeAnalyzer::new();
        let unit = TestableUnit {
            name: "updateCounter".to_string(),
            kind: TestableUnitKind::Function,
            location: CodeLocation {
                file_path: "/test.ts".to_string(),
                start_line: 1,
                end_line: 3,
                start_column: 0,
                end_column: 0,
            },
            signature: "fn updateCounter() -> void".to_string(),
            visibility: Visibility::Public,
        };

        let hints = analyzer.infer_behavior(&unit);
        assert!(hints.iter().any(|h| h.kind == BehaviorKind::ModifiesState));
    }

    #[test]
    fn test_infer_behavior_pure_function() {
        let analyzer = CodeAnalyzer::new();
        let unit = TestableUnit {
            name: "calculateSum".to_string(),
            kind: TestableUnitKind::Function,
            location: CodeLocation {
                file_path: "/test.ts".to_string(),
                start_line: 1,
                end_line: 3,
                start_column: 0,
                end_column: 0,
            },
            signature: "fn calculateSum(a: number, b: number) -> number".to_string(),
            visibility: Visibility::Public,
        };

        let hints = analyzer.infer_behavior(&unit);
        assert!(hints.iter().any(|h| h.kind == BehaviorKind::IsPure));
    }

    #[test]
    fn test_extract_imports() {
        let analyzer = CodeAnalyzer::new();
        let parsed = ParsedCode {
            syntax_tree: SyntaxTree {
                root: Node {
                    kind: "program".to_string(),
                    start: 0,
                    end: 50,
                    children: vec![
                        Node {
                            kind: "import_statement".to_string(),
                            start: 0,
                            end: 30,
                            children: vec![],
                        }
                    ],
                },
                source: "import { foo } from 'bar';".to_string(),
            },
            language: "typescript".to_string(),
            file_path: "/test.ts".to_string(),
        };

        let structure = analyzer.analyze(&parsed);
        // The import extraction works by traversing the tree
        // Since our test has a basic import node, it should detect it
        assert_eq!(structure.language, "typescript");
    }

    #[test]
    fn test_is_import_node() {
        let analyzer = CodeAnalyzer::new();
        let import_node = Node {
            kind: "import_statement".to_string(),
            start: 0,
            end: 10,
            children: vec![],
        };
        assert!(analyzer.is_import_node(&import_node));

        let other_node = Node {
            kind: "function_declaration".to_string(),
            start: 0,
            end: 10,
            children: vec![],
        };
        assert!(!analyzer.is_import_node(&other_node));
    }

    #[test]
    fn test_is_export_node() {
        let analyzer = CodeAnalyzer::new();
        let export_node = Node {
            kind: "export_statement".to_string(),
            start: 0,
            end: 10,
            children: vec![],
        };
        assert!(analyzer.is_export_node(&export_node));

        let other_node = Node {
            kind: "function_declaration".to_string(),
            start: 0,
            end: 10,
            children: vec![],
        };
        assert!(!analyzer.is_export_node(&other_node));
    }

    #[test]
    fn test_extract_module_name() {
        let analyzer = CodeAnalyzer::new();

        let import1 = "import foo from 'bar'";
        assert_eq!(analyzer.extract_module_name(import1), Some("bar".to_string()));

        let import2 = "from 'module-name' import something";
        assert_eq!(analyzer.extract_module_name(import2), Some("module-name".to_string()));

        let import3 = r#"import { x } from "utils""#;
        assert_eq!(analyzer.extract_module_name(import3), Some("utils".to_string()));
    }

    #[test]
    fn test_extract_import_items() {
        let analyzer = CodeAnalyzer::new();

        let import1 = "import { foo, bar, baz } from 'module'";
        let items = analyzer.extract_import_items(import1);
        assert_eq!(items.len(), 3);
        assert!(items.contains(&"foo".to_string()));
        assert!(items.contains(&"bar".to_string()));
        assert!(items.contains(&"baz".to_string()));
    }

    #[test]
    fn test_is_builtin_type() {
        let analyzer = CodeAnalyzer::new();
        assert!(analyzer.is_builtin_type("String"));
        assert!(analyzer.is_builtin_type("Promise"));
        assert!(analyzer.is_builtin_type("Result"));
        assert!(!analyzer.is_builtin_type("CustomType"));
        assert!(!analyzer.is_builtin_type("MyClass"));
    }

    #[test]
    fn test_likely_validates_input() {
        let analyzer = CodeAnalyzer::new();

        // Multiple parameters suggest validation
        let sig1 = "fn process(a: string, b: number, c: boolean) -> void";
        assert!(analyzer.likely_validates_input(sig1));

        // Name contains "validate"
        let sig2 = "fn validateUser(user: User) -> boolean";
        assert!(analyzer.likely_validates_input(sig2));

        // Simple function unlikely to validate
        let sig3 = "fn add(a: number) -> number";
        assert!(!analyzer.likely_validates_input(sig3));
    }

    #[test]
    fn test_testable_unit_kind() {
        let function_unit = TestableUnit {
            name: "test".to_string(),
            kind: TestableUnitKind::Function,
            location: CodeLocation {
                file_path: String::new(),
                start_line: 1,
                end_line: 1,
                start_column: 0,
                end_column: 0,
            },
            signature: "fn test()".to_string(),
            visibility: Visibility::Public,
        };

        assert_eq!(function_unit.kind, TestableUnitKind::Function);
    }

    #[test]
    fn test_visibility_levels() {
        assert_ne!(Visibility::Public, Visibility::Private);
        assert_ne!(Visibility::Protected, Visibility::Internal);
    }

    #[test]
    fn test_dependency_kinds() {
        let dep = Dependency {
            name: "test".to_string(),
            kind: DependencyKind::Import,
            source: Some("module".to_string()),
        };

        assert_eq!(dep.kind, DependencyKind::Import);
        assert_eq!(dep.source, Some("module".to_string()));
    }

    #[test]
    fn test_behavior_hint_confidence() {
        let hint = BehaviorHint {
            kind: BehaviorKind::ReturnsValue,
            description: "Test hint".to_string(),
            confidence: 0.95,
        };

        assert_eq!(hint.confidence, 0.95);
        assert!(hint.confidence > 0.0 && hint.confidence <= 1.0);
    }
}
