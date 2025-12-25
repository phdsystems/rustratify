//! Default VCS service implementation

use async_trait::async_trait;
use vcs_api::VcsService;
use vcs_spi::{wrap_sync_method, Commit, FileDiff, VcsError, VcsProvider, VcsStatus};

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
        wrap_sync_method!(mut self.provider => open(path: clone))
    }

    async fn status(&self) -> Result<VcsStatus, VcsError> {
        wrap_sync_method!(self.provider => status())
    }

    async fn stage(&self, paths: &[String]) -> Result<(), VcsError> {
        wrap_sync_method!(self.provider => stage(paths: clone_vec))
    }

    async fn unstage(&self, paths: &[String]) -> Result<(), VcsError> {
        wrap_sync_method!(self.provider => unstage(paths: clone_vec))
    }

    async fn commit(&self, message: &str) -> Result<Commit, VcsError> {
        wrap_sync_method!(self.provider => commit(message: clone))
    }

    async fn log(&self, limit: usize) -> Result<Vec<Commit>, VcsError> {
        wrap_sync_method!(self.provider => log(limit))
    }

    async fn diff(&self, path: Option<&str>) -> Result<Vec<FileDiff>, VcsError> {
        wrap_sync_method!(self.provider => diff(path: clone_option))
    }

    async fn get_description(&self) -> Result<Option<String>, VcsError> {
        wrap_sync_method!(self.provider => get_description())
    }

    async fn set_description(&self, description: &str) -> Result<(), VcsError> {
        wrap_sync_method!(self.provider => set_description(description: clone))
    }
}
