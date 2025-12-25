use thiserror::Error;

#[derive(Error, Debug)]
pub enum VcsError {
    #[error("Not a git repository")]
    NotARepository,

    #[error("No repository opened")]
    NoRepositoryOpened,

    #[error("Failed to open repository: {0}")]
    FailedToOpen(String),

    #[error("Failed to get index: {0}")]
    FailedToGetIndex(String),

    #[error("Failed to stage file {path}: {error}")]
    FailedToStage { path: String, error: String },

    #[error("Failed to write index: {0}")]
    FailedToWriteIndex(String),

    #[error("Failed to get signature: {0}")]
    FailedToGetSignature(String),

    #[error("Failed to write tree: {0}")]
    FailedToWriteTree(String),

    #[error("Failed to find tree: {0}")]
    FailedToFindTree(String),

    #[error("Failed to commit: {0}")]
    FailedToCommit(String),

    #[error("Failed to create revwalk: {0}")]
    FailedToCreateRevwalk(String),

    #[error("Failed to push HEAD: {0}")]
    FailedToPushHead(String),

    #[error("Git2 error: {0}")]
    Git2Error(#[from] git2::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
