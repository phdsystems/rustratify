use std::path::Path;
use super::Language;

pub fn detect_language(path: &Path) -> Option<Language> {
    let ext = path.extension()?.to_str()?;

    match ext {
        "ts" | "tsx" => Some(Language::TypeScript),
        "js" | "jsx" | "mjs" => Some(Language::JavaScript),
        "rs" => Some(Language::Rust),
        "py" | "pyi" => Some(Language::Python),
        "java" => Some(Language::Java),
        "go" => Some(Language::Go),
        "cpp" | "cc" | "cxx" | "hpp" => Some(Language::Cpp),
        "c" | "h" => {
            // Try to distinguish C from C++ headers
            if let Ok(content) = std::fs::read_to_string(path) {
                if content.contains("class ") || content.contains("namespace ") {
                    Some(Language::Cpp)
                } else {
                    Some(Language::C)
                }
            } else {
                Some(Language::C)
            }
        }
        _ => None,
    }
}
