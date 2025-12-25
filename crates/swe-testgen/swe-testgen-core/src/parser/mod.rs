//! Language parser implementations.
//!
//! This module contains concrete implementations of the LanguageParser trait
//! for various programming languages using tree-sitter.

use swe_testgen_common::error::TestGenError;
use swe_testgen_spi::*;

// Parser modules - conditionally compiled based on features
#[cfg(feature = "typescript")]
mod typescript;
#[cfg(feature = "typescript")]
pub use typescript::TypeScriptParser;

#[cfg(feature = "python")]
mod python;
#[cfg(feature = "python")]
pub use python::PythonParser;

#[cfg(feature = "rust")]
mod rust_lang;
#[cfg(feature = "rust")]
pub use rust_lang::RustParser;

#[cfg(feature = "java")]
mod java;
#[cfg(feature = "java")]
pub use java::JavaParser;

#[cfg(feature = "go")]
mod go;
#[cfg(feature = "go")]
pub use go::GoParser;

/// Multi-language parser that delegates to language-specific parsers
///
/// This struct provides a unified interface for parsing multiple languages.
/// It automatically selects the appropriate parser based on file extension.
pub struct MultiLanguageParser {
    parsers: Vec<Box<dyn LanguageParser>>,
}

impl MultiLanguageParser {
    /// Create a new MultiLanguageParser with all available parsers
    pub fn new() -> Self {
        let mut parsers: Vec<Box<dyn LanguageParser>> = Vec::new();

        // Register parsers based on enabled features
        #[cfg(feature = "typescript")]
        {
            parsers.push(Box::new(TypeScriptParser::new()));
        }

        #[cfg(feature = "python")]
        {
            parsers.push(Box::new(PythonParser::new()));
        }

        #[cfg(feature = "rust")]
        {
            parsers.push(Box::new(RustParser::new()));
        }

        #[cfg(feature = "java")]
        {
            parsers.push(Box::new(JavaParser::new()));
        }

        #[cfg(feature = "go")]
        {
            parsers.push(Box::new(GoParser::new()));
        }

        Self { parsers }
    }

    /// Get parser for a specific language by name
    pub fn get_parser(&self, language: &str) -> Option<&dyn LanguageParser> {
        self.parsers
            .iter()
            .find(|p| p.language() == language)
            .map(|p| p.as_ref())
    }

    /// Get parser for a file extension
    pub fn get_parser_for_extension(&self, ext: &str) -> Option<&dyn LanguageParser> {
        self.parsers
            .iter()
            .find(|p| p.extensions().contains(&ext))
            .map(|p| p.as_ref())
    }

    /// Get list of all supported languages
    pub fn supported_languages(&self) -> Vec<&str> {
        self.parsers
            .iter()
            .map(|p| p.language())
            .collect()
    }

    /// Get list of all supported file extensions
    pub fn supported_extensions(&self) -> Vec<&str> {
        self.parsers
            .iter()
            .flat_map(|p| p.extensions())
            .copied()
            .collect()
    }

    /// Parse source code using the appropriate parser for the given language
    pub fn parse_with_language(
        &self,
        source: &str,
        language: &str,
    ) -> Result<SyntaxTree, TestGenError> {
        let parser = self
            .get_parser(language)
            .ok_or_else(|| TestGenError::UnsupportedLanguage(language.to_string()))?;

        parser.parse(source)
    }

    /// Parse source code using the appropriate parser for the given file extension
    pub fn parse_with_extension(
        &self,
        source: &str,
        ext: &str,
    ) -> Result<SyntaxTree, TestGenError> {
        let parser = self
            .get_parser_for_extension(ext)
            .ok_or_else(|| TestGenError::UnsupportedLanguage(ext.to_string()))?;

        parser.parse(source)
    }

    /// Extract functions from source code
    pub fn extract_functions_from_source(
        &self,
        source: &str,
        language: &str,
    ) -> Result<Vec<FunctionInfo>, TestGenError> {
        let tree = self.parse_with_language(source, language)?;
        let parser = self
            .get_parser(language)
            .ok_or_else(|| TestGenError::UnsupportedLanguage(language.to_string()))?;

        Ok(parser.extract_functions(&tree))
    }

    /// Extract classes from source code
    pub fn extract_classes_from_source(
        &self,
        source: &str,
        language: &str,
    ) -> Result<Vec<ClassInfo>, TestGenError> {
        let tree = self.parse_with_language(source, language)?;
        let parser = self
            .get_parser(language)
            .ok_or_else(|| TestGenError::UnsupportedLanguage(language.to_string()))?;

        Ok(parser.extract_classes(&tree))
    }
}

impl Default for MultiLanguageParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multi_language_parser_creation() {
        let parser = MultiLanguageParser::new();
        let languages = parser.supported_languages();

        // At least one language should be supported based on default features
        assert!(!languages.is_empty());
    }

    #[test]
    #[cfg(feature = "typescript")]
    fn test_typescript_parser_available() {
        let parser = MultiLanguageParser::new();
        assert!(parser.get_parser("typescript").is_some());
        assert!(parser.get_parser_for_extension("ts").is_some());
        assert!(parser.get_parser_for_extension("tsx").is_some());
    }

    #[test]
    #[cfg(feature = "python")]
    fn test_python_parser_available() {
        let parser = MultiLanguageParser::new();
        assert!(parser.get_parser("python").is_some());
        assert!(parser.get_parser_for_extension("py").is_some());
    }

    #[test]
    #[cfg(feature = "rust")]
    fn test_rust_parser_available() {
        let parser = MultiLanguageParser::new();
        assert!(parser.get_parser("rust").is_some());
        assert!(parser.get_parser_for_extension("rs").is_some());
    }

    #[test]
    #[cfg(feature = "java")]
    fn test_java_parser_available() {
        let parser = MultiLanguageParser::new();
        assert!(parser.get_parser("java").is_some());
        assert!(parser.get_parser_for_extension("java").is_some());
    }

    #[test]
    #[cfg(feature = "go")]
    fn test_go_parser_available() {
        let parser = MultiLanguageParser::new();
        assert!(parser.get_parser("go").is_some());
        assert!(parser.get_parser_for_extension("go").is_some());
    }

    #[test]
    #[cfg(feature = "typescript")]
    fn test_parse_typescript() {
        let parser = MultiLanguageParser::new();
        let source = r#"
function hello(name: string): string {
    return `Hello, ${name}!`;
}
        "#;

        let result = parser.parse_with_language(source, "typescript");
        assert!(result.is_ok());

        let functions = parser
            .extract_functions_from_source(source, "typescript")
            .unwrap();
        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name, "hello");
    }

    #[test]
    #[cfg(feature = "python")]
    fn test_parse_python() {
        let parser = MultiLanguageParser::new();
        let source = r#"
def hello(name: str) -> str:
    return f"Hello, {name}!"
        "#;

        let result = parser.parse_with_language(source, "python");
        assert!(result.is_ok());

        let functions = parser
            .extract_functions_from_source(source, "python")
            .unwrap();
        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name, "hello");
    }

    #[test]
    fn test_unsupported_language() {
        let parser = MultiLanguageParser::new();
        let source = "some code";

        let result = parser.parse_with_language(source, "unsupported");
        assert!(result.is_err());
    }

    #[test]
    fn test_unsupported_extension() {
        let parser = MultiLanguageParser::new();
        let source = "some code";

        let result = parser.parse_with_extension(source, "xyz");
        assert!(result.is_err());
    }
}
