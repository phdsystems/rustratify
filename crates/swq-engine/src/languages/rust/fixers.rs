use async_trait::async_trait;
use crate::api::{
    fixer::{AutoFixer, FileDiff, FixResult},
    violation::Violation,
};

pub struct UnwrapFixer;

impl UnwrapFixer {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl AutoFixer for UnwrapFixer {
    fn name(&self) -> &str {
        "unwrap-fixer"
    }

    fn priority(&self) -> i32 {
        100
    }

    fn can_fix(&self, violation: &Violation) -> bool {
        violation.rule_id == "RS-001"
    }

    async fn fix(&self, violation: &Violation) -> FixResult {
        // For unwrap, we suggest but don't auto-fix as it requires context
        FixResult {
            success: false,
            violation: violation.clone(),
            applied_fix: None,
            error: Some("Manual fix required - replace .unwrap() with proper error handling".to_string()),
        }
    }

    async fn preview_fix(&self, violation: &Violation) -> Option<FileDiff> {
        let location = violation.location.as_ref()?;
        let line = location.line?;

        let original = std::fs::read_to_string(&location.file_path).ok()?;
        let lines: Vec<&str> = original.lines().collect();

        if line > 0 && line <= lines.len() {
            let old_line = lines[line - 1];
            let new_line = old_line.replace(".unwrap()", ".expect(\"TODO: handle error\")");

            let mut new_lines: Vec<&str> = lines.clone();
            let leaked = Box::leak(new_line.into_boxed_str());
            new_lines[line - 1] = leaked;

            let modified = new_lines.join("\n");
            let diff = similar::TextDiff::from_lines(&original, &modified)
                .unified_diff()
                .to_string();

            Some(FileDiff {
                file_path: location.file_path.clone(),
                original,
                modified,
                diff,
            })
        } else {
            None
        }
    }
}

impl Default for UnwrapFixer {
    fn default() -> Self {
        Self::new()
    }
}

pub struct PrintlnFixer;

impl PrintlnFixer {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl AutoFixer for PrintlnFixer {
    fn name(&self) -> &str {
        "println-fixer"
    }

    fn priority(&self) -> i32 {
        50
    }

    fn can_fix(&self, violation: &Violation) -> bool {
        violation.rule_id == "RS-003"
    }

    async fn fix(&self, violation: &Violation) -> FixResult {
        let location = match &violation.location {
            Some(loc) => loc,
            None => {
                return FixResult {
                    success: false,
                    violation: violation.clone(),
                    applied_fix: None,
                    error: Some("No location information".to_string()),
                };
            }
        };

        let line = match location.line {
            Some(l) => l,
            None => {
                return FixResult {
                    success: false,
                    violation: violation.clone(),
                    applied_fix: None,
                    error: Some("No line information".to_string()),
                };
            }
        };

        match std::fs::read_to_string(&location.file_path) {
            Ok(content) => {
                let lines: Vec<&str> = content.lines().collect();
                if line > 0 && line <= lines.len() {
                    let old_line = lines[line - 1];
                    // Replace println! with tracing::info!
                    let new_line = old_line.replace("println!", "tracing::info!");

                    let mut new_lines: Vec<String> = lines.iter().map(|s| s.to_string()).collect();
                    new_lines[line - 1] = new_line;

                    let new_content = new_lines.join("\n");
                    if std::fs::write(&location.file_path, &new_content).is_ok() {
                        return FixResult {
                            success: true,
                            violation: violation.clone(),
                            applied_fix: Some("Replaced println! with tracing::info!".to_string()),
                            error: None,
                        };
                    }
                }

                FixResult {
                    success: false,
                    violation: violation.clone(),
                    applied_fix: None,
                    error: Some("Could not apply fix".to_string()),
                }
            }
            Err(e) => FixResult {
                success: false,
                violation: violation.clone(),
                applied_fix: None,
                error: Some(e.to_string()),
            },
        }
    }

    async fn preview_fix(&self, violation: &Violation) -> Option<FileDiff> {
        let location = violation.location.as_ref()?;
        let line = location.line?;

        let original = std::fs::read_to_string(&location.file_path).ok()?;
        let lines: Vec<&str> = original.lines().collect();

        if line > 0 && line <= lines.len() {
            let old_line = lines[line - 1];
            let new_line = old_line.replace("println!", "tracing::info!");

            let mut new_lines: Vec<String> = lines.iter().map(|s| s.to_string()).collect();
            new_lines[line - 1] = new_line;

            let modified = new_lines.join("\n");
            let diff = similar::TextDiff::from_lines(&original, &modified)
                .unified_diff()
                .to_string();

            Some(FileDiff {
                file_path: location.file_path.clone(),
                original,
                modified,
                diff,
            })
        } else {
            None
        }
    }
}

impl Default for PrintlnFixer {
    fn default() -> Self {
        Self::new()
    }
}
