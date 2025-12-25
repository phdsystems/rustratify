//! Default VCS service implementation

use async_trait::async_trait;
use tokio::task;
use vcs_api::VcsService;
use vcs_spi::{Commit, FileDiff, VcsError, VcsProvider, VcsStatus};

/// Default VCS service implementation
///
/// Wraps a VcsProvider and provides async operations by running
/// sync operations in a blocking task pool.
pub struct DefaultVcsService<P: VcsProvider + 'static> {
    provider: tokio::sync::Mutex<P>,
}

impl<P: VcsProvider + 'static> DefaultVcsService<P> {
    pub fn new(provider: P) -> Self {
        Self {
            provider: tokio::sync::Mutex::new(provider),
        }
    }
}

#[async_trait]
impl<P: VcsProvider + 'static> VcsService for DefaultVcsService<P> {
    async fn open(&mut self, path: &str) -> Result<(), VcsError> {
        let path = path.to_string();
        let mut provider = self.provider.lock().await;
        task::block_in_place(|| provider.open(&path))
    }

    async fn status(&self) -> Result<VcsStatus, VcsError> {
        let provider = self.provider.lock().await;
        task::block_in_place(|| provider.status())
    }

    async fn stage(&self, paths: &[String]) -> Result<(), VcsError> {
        let paths = paths.to_vec();
        let provider = self.provider.lock().await;
        task::block_in_place(|| provider.stage(&paths))
    }

    async fn unstage(&self, paths: &[String]) -> Result<(), VcsError> {
        let paths = paths.to_vec();
        let provider = self.provider.lock().await;
        task::block_in_place(|| provider.unstage(&paths))
    }

    async fn commit(&self, message: &str) -> Result<Commit, VcsError> {
        let message = message.to_string();
        let provider = self.provider.lock().await;
        task::block_in_place(|| provider.commit(&message))
    }

    async fn log(&self, limit: usize) -> Result<Vec<Commit>, VcsError> {
        let provider = self.provider.lock().await;
        task::block_in_place(|| provider.log(limit))
    }

    async fn diff(&self, path: Option<&str>) -> Result<Vec<FileDiff>, VcsError> {
        let path = path.map(|s| s.to_string());
        let provider = self.provider.lock().await;
        task::block_in_place(|| provider.diff(path.as_deref()))
    }

    async fn get_description(&self) -> Result<Option<String>, VcsError> {
        let provider = self.provider.lock().await;
        task::block_in_place(|| provider.get_description())
    }

    async fn set_description(&self, description: &str) -> Result<(), VcsError> {
        let description = description.to_string();
        let provider = self.provider.lock().await;
        task::block_in_place(|| provider.set_description(&description))
    }
}
