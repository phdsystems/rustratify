use async_trait::async_trait;
use super::violation::Violation;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct FixResult {
    pub success: bool,
    pub violation: Violation,
    pub applied_fix: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct FileDiff {
    pub file_path: PathBuf,
    pub original: String,
    pub modified: String,
    pub diff: String,
}

#[async_trait]
pub trait AutoFixer: Send + Sync {
    fn name(&self) -> &str;
    fn priority(&self) -> i32;
    fn can_fix(&self, violation: &Violation) -> bool;
    async fn fix(&self, violation: &Violation) -> FixResult;
    async fn preview_fix(&self, violation: &Violation) -> Option<FileDiff>;
}
