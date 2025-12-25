use thiserror::Error;

#[derive(Error, Debug)]
pub enum SwqError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parse error: {0}")]
    Parse(String),
    #[error("Rule not found: {0}")]
    RuleNotFound(String),
    #[error("Language not supported: {0}")]
    UnsupportedLanguage(String),
    #[error("Configuration error: {0}")]
    Config(String),
    #[error("Analysis failed: {0}")]
    Analysis(String),
}
