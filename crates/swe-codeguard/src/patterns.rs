//! Language-specific import pattern definitions.
//!
//! This module defines regex patterns for detecting import statements
//! across multiple programming languages.

use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Supported programming languages
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    TypeScript,
    JavaScript,
    Rust,
    Python,
    Go,
    Java,
}

impl Language {
    /// Detect language from file extension
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?;
        match ext {
            "ts" | "tsx" | "mts" | "cts" => Some(Language::TypeScript),
            "js" | "jsx" | "mjs" | "cjs" => Some(Language::JavaScript),
            "rs" => Some(Language::Rust),
            "py" | "pyi" => Some(Language::Python),
            "go" => Some(Language::Go),
            "java" => Some(Language::Java),
            _ => None,
        }
    }

    /// Get file extensions for this language
    pub fn extensions(&self) -> &'static [&'static str] {
        match self {
            Language::TypeScript => &["ts", "tsx", "mts", "cts"],
            Language::JavaScript => &["js", "jsx", "mjs", "cjs"],
            Language::Rust => &["rs"],
            Language::Python => &["py", "pyi"],
            Language::Go => &["go"],
            Language::Java => &["java"],
        }
    }

    /// Get test file patterns for this language
    pub fn test_patterns(&self, base_name: &str) -> Vec<String> {
        match self {
            Language::TypeScript | Language::JavaScript => {
                let ext = if matches!(self, Language::TypeScript) {
                    "tsx"
                } else {
                    "jsx"
                };
                vec![
                    // Standard test patterns
                    format!("{}.test.{}", base_name, ext),
                    format!("{}.spec.{}", base_name, ext),
                    format!("__tests__/{}.{}", base_name, ext),
                    format!("{}.test.ts", base_name),
                    format!("{}.spec.ts", base_name),
                    format!("{}.test.js", base_name),
                    format!("{}.spec.js", base_name),
                    // Underscore patterns
                    format!("{}_test.{}", base_name, ext),
                    format!("{}_test.ts", base_name),
                    format!("{}_test.js", base_name),
                    // E2E test patterns
                    format!("{}.e2e.{}", base_name, ext),
                    format!("{}.e2e.ts", base_name),
                    format!("{}.e2e.js", base_name),
                    format!("{}_e2e.{}", base_name, ext),
                    format!("{}_e2e.ts", base_name),
                    format!("{}_e2e.js", base_name),
                    // Integration test patterns
                    format!("{}.integration.{}", base_name, ext),
                    format!("{}.integration.ts", base_name),
                    format!("{}.integration.js", base_name),
                    format!("{}_integration.{}", base_name, ext),
                    format!("{}_integration.ts", base_name),
                    format!("{}_integration.js", base_name),
                ]
            }
            Language::Rust => {
                vec![
                    format!("{}_test.rs", base_name),
                    format!("{}_e2e.rs", base_name),
                    format!("{}_integration.rs", base_name),
                    format!("tests/{}.rs", base_name),
                    format!("tests/{}_test.rs", base_name),
                    format!("tests/{}_e2e.rs", base_name),
                    format!("tests/{}_integration.rs", base_name),
                ]
            }
            Language::Python => {
                vec![
                    format!("test_{}.py", base_name),
                    format!("{}_test.py", base_name),
                    format!("{}_e2e.py", base_name),
                    format!("{}_integration.py", base_name),
                    format!("tests/test_{}.py", base_name),
                    format!("tests/{}_test.py", base_name),
                    format!("tests/{}_e2e.py", base_name),
                    format!("tests/{}_integration.py", base_name),
                    format!("e2e/test_{}.py", base_name),
                    format!("integration/test_{}.py", base_name),
                ]
            }
            Language::Go => {
                vec![
                    format!("{}_test.go", base_name),
                    format!("{}_e2e_test.go", base_name),
                    format!("{}_integration_test.go", base_name),
                ]
            }
            Language::Java => {
                vec![
                    format!("{}Test.java", base_name),
                    format!("{}Tests.java", base_name),
                    format!("{}E2ETest.java", base_name),
                    format!("{}IntegrationTest.java", base_name),
                    format!("{}IT.java", base_name),  // Common Maven integration test suffix
                ]
            }
        }
    }
}

/// Import pattern with its regex and reference type
#[derive(Debug)]
pub struct ImportPattern {
    /// The compiled regex pattern
    pub regex: Regex,
    /// Human-readable description
    pub description: &'static str,
    /// Capture group index for the path (1-indexed)
    pub path_group: usize,
}

/// Collection of import patterns for a language
#[derive(Debug)]
pub struct LanguagePatterns {
    pub language: Language,
    pub patterns: Vec<ImportPattern>,
}

/// All language patterns, lazily initialized
pub static LANGUAGE_PATTERNS: Lazy<Vec<LanguagePatterns>> = Lazy::new(|| {
    vec![
        // TypeScript/JavaScript patterns
        LanguagePatterns {
            language: Language::TypeScript,
            patterns: vec![
                ImportPattern {
                    regex: Regex::new(
                        r#"import\s+(?:type\s+)?(?:\{[^}]*\}|\*\s+as\s+\w+|\w+(?:\s*,\s*\{[^}]*\})?)\s+from\s+['"]([^'"]+)['"]"#,
                    )
                    .unwrap(),
                    description: "ES6 import",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(r#"import\s+['"]([^'"]+)['"]"#).unwrap(),
                    description: "Side-effect import",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(
                        r#"export\s+(?:type\s+)?(?:\{[^}]*\}|\*)\s+from\s+['"]([^'"]+)['"]"#,
                    )
                    .unwrap(),
                    description: "Re-export",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(r#"require\s*\(\s*['"]([^'"]+)['"]\s*\)"#).unwrap(),
                    description: "CommonJS require",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(r#"import\s*\(\s*['"]([^'"]+)['"]\s*\)"#).unwrap(),
                    description: "Dynamic import",
                    path_group: 1,
                },
            ],
        },
        LanguagePatterns {
            language: Language::JavaScript,
            patterns: vec![
                ImportPattern {
                    regex: Regex::new(
                        r#"import\s+(?:\{[^}]*\}|\*\s+as\s+\w+|\w+(?:\s*,\s*\{[^}]*\})?)\s+from\s+['"]([^'"]+)['"]"#,
                    )
                    .unwrap(),
                    description: "ES6 import",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(r#"import\s+['"]([^'"]+)['"]"#).unwrap(),
                    description: "Side-effect import",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(r#"export\s+(?:\{[^}]*\}|\*)\s+from\s+['"]([^'"]+)['"]"#)
                        .unwrap(),
                    description: "Re-export",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(r#"require\s*\(\s*['"]([^'"]+)['"]\s*\)"#).unwrap(),
                    description: "CommonJS require",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(r#"import\s*\(\s*['"]([^'"]+)['"]\s*\)"#).unwrap(),
                    description: "Dynamic import",
                    path_group: 1,
                },
            ],
        },
        // Rust patterns
        LanguagePatterns {
            language: Language::Rust,
            patterns: vec![
                ImportPattern {
                    regex: Regex::new(r#"use\s+((?:crate|super|self)(?:::\w+)+)"#).unwrap(),
                    description: "Rust use statement",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(r#"use\s+(\w+(?:::\w+)*)"#).unwrap(),
                    description: "Rust external use",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(r#"mod\s+(\w+)\s*;"#).unwrap(),
                    description: "Rust mod declaration",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(r#"pub\s+use\s+((?:crate|super|self)(?:::\w+)+)"#).unwrap(),
                    description: "Rust pub use re-export",
                    path_group: 1,
                },
            ],
        },
        // Python patterns
        LanguagePatterns {
            language: Language::Python,
            patterns: vec![
                ImportPattern {
                    regex: Regex::new(r#"from\s+(\.{0,2}\w+(?:\.\w+)*)\s+import"#).unwrap(),
                    description: "Python from import",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(r#"import\s+(\w+(?:\.\w+)*)"#).unwrap(),
                    description: "Python import",
                    path_group: 1,
                },
            ],
        },
        // Go patterns
        LanguagePatterns {
            language: Language::Go,
            patterns: vec![
                ImportPattern {
                    regex: Regex::new(r#"import\s+"([^"]+)""#).unwrap(),
                    description: "Go single import",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(r#"import\s+\w+\s+"([^"]+)""#).unwrap(),
                    description: "Go aliased import",
                    path_group: 1,
                },
                ImportPattern {
                    regex: Regex::new(r#"^\s*"([^"]+)""#).unwrap(),
                    description: "Go grouped import",
                    path_group: 1,
                },
            ],
        },
        // Java patterns
        LanguagePatterns {
            language: Language::Java,
            patterns: vec![
                ImportPattern {
                    regex: Regex::new(r#"import\s+(?:static\s+)?(\w+(?:\.\w+)*(?:\.\*)?)\s*;"#)
                        .unwrap(),
                    description: "Java import",
                    path_group: 1,
                },
            ],
        },
    ]
});

/// Get patterns for a specific language
pub fn get_patterns(language: Language) -> Option<&'static LanguagePatterns> {
    LANGUAGE_PATTERNS.iter().find(|p| p.language == language)
}

/// Check if a path matches the target file (handles relative paths)
pub fn path_matches_target(import_path: &str, target_path: &str, source_dir: &Path) -> bool {
    // Remove file extension from target for comparison
    let target_stem = Path::new(target_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(target_path);

    // Handle relative paths
    if import_path.starts_with("./") || import_path.starts_with("../") {
        // Resolve the import path relative to source file's directory
        let resolved = source_dir.join(import_path);
        if let Ok(canonical) = resolved.canonicalize() {
            let target_canonical = Path::new(target_path).canonicalize().ok();
            if let Some(target_can) = target_canonical {
                return canonical == target_can;
            }
        }

        // Fallback: check if the import path ends with target stem
        let import_stem = Path::new(import_path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(import_path);
        return import_stem == target_stem || import_path.ends_with(target_path);
    }

    // For non-relative paths, check if it ends with the target
    import_path.ends_with(target_path) || import_path.ends_with(target_stem)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_from_path() {
        assert_eq!(
            Language::from_path(Path::new("foo.ts")),
            Some(Language::TypeScript)
        );
        assert_eq!(
            Language::from_path(Path::new("foo.tsx")),
            Some(Language::TypeScript)
        );
        assert_eq!(
            Language::from_path(Path::new("foo.js")),
            Some(Language::JavaScript)
        );
        assert_eq!(
            Language::from_path(Path::new("foo.rs")),
            Some(Language::Rust)
        );
        assert_eq!(
            Language::from_path(Path::new("foo.py")),
            Some(Language::Python)
        );
        assert_eq!(
            Language::from_path(Path::new("foo.go")),
            Some(Language::Go)
        );
        assert_eq!(
            Language::from_path(Path::new("foo.java")),
            Some(Language::Java)
        );
        assert_eq!(Language::from_path(Path::new("foo.txt")), None);
    }

    #[test]
    fn test_typescript_import_patterns() {
        let patterns = get_patterns(Language::TypeScript).unwrap();

        // ES6 import
        let code = r#"import { Button } from './components/Button'"#;
        let matched = patterns.patterns[0].regex.captures(code);
        assert!(matched.is_some());
        assert_eq!(
            matched.unwrap().get(1).unwrap().as_str(),
            "./components/Button"
        );

        // Re-export
        let code = r#"export { Button } from './Button'"#;
        let matched = patterns.patterns[2].regex.captures(code);
        assert!(matched.is_some());
        assert_eq!(matched.unwrap().get(1).unwrap().as_str(), "./Button");

        // Dynamic import
        let code = r#"const mod = import('./lazy')"#;
        let matched = patterns.patterns[4].regex.captures(code);
        assert!(matched.is_some());
        assert_eq!(matched.unwrap().get(1).unwrap().as_str(), "./lazy");
    }

    #[test]
    fn test_rust_import_patterns() {
        let patterns = get_patterns(Language::Rust).unwrap();

        // use crate::
        let code = "use crate::utils::parser;";
        let matched = patterns.patterns[0].regex.captures(code);
        assert!(matched.is_some());
        assert_eq!(
            matched.unwrap().get(1).unwrap().as_str(),
            "crate::utils::parser"
        );

        // mod declaration
        let code = "mod parser;";
        let matched = patterns.patterns[2].regex.captures(code);
        assert!(matched.is_some());
        assert_eq!(matched.unwrap().get(1).unwrap().as_str(), "parser");
    }

    #[test]
    fn test_python_import_patterns() {
        let patterns = get_patterns(Language::Python).unwrap();

        // from import
        let code = "from utils.helpers import parse";
        let matched = patterns.patterns[0].regex.captures(code);
        assert!(matched.is_some());
        assert_eq!(matched.unwrap().get(1).unwrap().as_str(), "utils.helpers");

        // regular import
        let code = "import os.path";
        let matched = patterns.patterns[1].regex.captures(code);
        assert!(matched.is_some());
        assert_eq!(matched.unwrap().get(1).unwrap().as_str(), "os.path");
    }

    #[test]
    fn test_go_import_patterns() {
        let patterns = get_patterns(Language::Go).unwrap();

        let code = r#"import "github.com/user/repo/pkg""#;
        let matched = patterns.patterns[0].regex.captures(code);
        assert!(matched.is_some());
        assert_eq!(
            matched.unwrap().get(1).unwrap().as_str(),
            "github.com/user/repo/pkg"
        );
    }

    #[test]
    fn test_java_import_patterns() {
        let patterns = get_patterns(Language::Java).unwrap();

        let code = "import com.example.utils.StringHelper;";
        let matched = patterns.patterns[0].regex.captures(code);
        assert!(matched.is_some());
        assert_eq!(
            matched.unwrap().get(1).unwrap().as_str(),
            "com.example.utils.StringHelper"
        );
    }

    #[test]
    fn test_test_patterns() {
        // TypeScript patterns
        let patterns = Language::TypeScript.test_patterns("Button");
        assert!(patterns.contains(&"Button.test.tsx".to_string()));
        assert!(patterns.contains(&"Button.spec.tsx".to_string()));
        assert!(patterns.contains(&"__tests__/Button.tsx".to_string()));
        // New underscore, e2e, and integration patterns
        assert!(patterns.contains(&"Button_test.tsx".to_string()));
        assert!(patterns.contains(&"Button.e2e.tsx".to_string()));
        assert!(patterns.contains(&"Button_e2e.tsx".to_string()));
        assert!(patterns.contains(&"Button.integration.tsx".to_string()));
        assert!(patterns.contains(&"Button_integration.tsx".to_string()));

        // Python patterns
        let patterns = Language::Python.test_patterns("helper");
        assert!(patterns.contains(&"test_helper.py".to_string()));
        assert!(patterns.contains(&"helper_test.py".to_string()));
        assert!(patterns.contains(&"helper_e2e.py".to_string()));
        assert!(patterns.contains(&"helper_integration.py".to_string()));

        // Rust patterns
        let patterns = Language::Rust.test_patterns("parser");
        assert!(patterns.contains(&"parser_test.rs".to_string()));
        assert!(patterns.contains(&"tests/parser.rs".to_string()));
        assert!(patterns.contains(&"parser_e2e.rs".to_string()));
        assert!(patterns.contains(&"parser_integration.rs".to_string()));

        // Go patterns
        let patterns = Language::Go.test_patterns("service");
        assert!(patterns.contains(&"service_test.go".to_string()));
        assert!(patterns.contains(&"service_e2e_test.go".to_string()));
        assert!(patterns.contains(&"service_integration_test.go".to_string()));

        // Java patterns
        let patterns = Language::Java.test_patterns("User");
        assert!(patterns.contains(&"UserTest.java".to_string()));
        assert!(patterns.contains(&"UserE2ETest.java".to_string()));
        assert!(patterns.contains(&"UserIntegrationTest.java".to_string()));
        assert!(patterns.contains(&"UserIT.java".to_string()));
    }
}
