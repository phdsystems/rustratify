//! Rule definition matching Java swq-engine YAML structure

use serde::{Deserialize, Serialize};
use crate::api::violation::Severity;
use crate::languages::Language;

/// Rule definition loaded from YAML
/// Matches Java RuleDefinition class
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleDefinition {
    /// Unique rule ID (e.g., "RS-001", "TS-001")
    #[serde(default)]
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Detailed description
    pub description: String,

    /// Category (QUALITY, SECURITY, STYLE, etc.)
    pub category: RuleCategory,

    /// Severity level
    pub severity: Severity,

    /// Whether rule is enabled
    #[serde(default = "default_enabled")]
    pub enabled: bool,

    /// Target modules/patterns this rule applies to
    #[serde(rename = "targetModules", default)]
    pub target_modules: Vec<String>,

    /// Detection configuration
    pub detection: DetectionConfig,

    /// Why this rule exists
    #[serde(default)]
    pub reason: String,

    /// Fix suggestion
    #[serde(default)]
    pub fix: String,

    /// Reference documentation URL
    #[serde(default)]
    pub reference: String,
}

fn default_enabled() -> bool {
    true
}

/// Rule category matching Java enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum RuleCategory {
    Quality,
    Security,
    Dependencies,
    Structure,
    Style,
    Testing,
    Performance,
    Naming,
}

/// Detection configuration
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DetectionConfig {
    /// Whether this uses AST-based detection
    #[serde(rename = "astBased", default)]
    pub ast_based: bool,

    /// Requires semantic/type analysis
    #[serde(rename = "requiresSemanticAnalysis", default)]
    pub requires_semantic_analysis: bool,

    /// Requires type information
    #[serde(rename = "requiresTypeInfo", default)]
    pub requires_type_info: bool,

    /// AST patterns to match
    #[serde(default)]
    pub patterns: Vec<AstPattern>,

    /// Import patterns to check
    #[serde(rename = "importPatterns", default)]
    pub import_patterns: Option<ImportPatterns>,
}

/// AST pattern for detection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AstPattern {
    /// Tree-sitter node type
    #[serde(rename = "nodeType")]
    pub node_type: String,

    /// Method/function name to match
    #[serde(rename = "methodName", default)]
    pub method_name: Option<String>,

    /// Macro name to match
    #[serde(rename = "macroName", default)]
    pub macro_name: Option<String>,

    /// Object name (for member access)
    #[serde(rename = "objectName", default)]
    pub object_name: Option<String>,

    /// Type name to match
    #[serde(rename = "typeName", default)]
    pub type_name: Option<String>,

    /// Declaration kind (var, let, const)
    #[serde(default)]
    pub kind: Option<String>,

    /// Function path for qualified calls
    #[serde(rename = "functionPath", default)]
    pub function_path: Option<String>,

    /// Whether body should be empty
    #[serde(rename = "bodyEmpty", default)]
    pub body_empty: Option<bool>,

    /// Receiver must implement trait
    #[serde(rename = "receiverImplements", default)]
    pub receiver_implements: Option<String>,

    /// Requires preceding comment
    #[serde(rename = "requiresPrecedingComment", default)]
    pub requires_preceding_comment: Option<String>,

    /// Regex pattern
    #[serde(default)]
    pub regex: Option<String>,
}

/// Import pattern constraints
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportPatterns {
    /// Imports that must not be present
    #[serde(rename = "mustNotContain", default)]
    pub must_not_contain: Vec<String>,

    /// Imports that must be present
    #[serde(rename = "mustContain", default)]
    pub must_contain: Vec<String>,
}

/// Wrapper for rules YAML file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RulesFile {
    pub rules: std::collections::HashMap<String, RuleDefinition>,
}
