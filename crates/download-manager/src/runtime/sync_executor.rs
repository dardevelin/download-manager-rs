//! Synchronous blocking executor.

use crate::handle::DownloadComplete;
use download_manager_core::types::error::DownloadResult;
use download_manager_core::types::id::DownloadId;
use std::time::Instant;

/// Synchronous download executor — blocks the calling thread
///
/// Suitable for CLI tools or environments without an async runtime.
///
/// **Note:** This is currently a scaffold. The `execute_blocking` method
/// creates the result infrastructure but does not perform an actual download.
/// Wiring to transports and writers will be added in a future phase.
#[derive(Debug, Clone)]
pub struct SyncExecutor;

impl SyncExecutor {
    /// Create a new synchronous executor
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Execute a blocking download. Returns when complete
    ///
    /// **Scaffold:** Currently completes immediately with zero bytes.
    /// A future phase will wire this to a blocking transport.
    ///
    /// # Errors
    ///
    /// Returns [`DownloadError::cancelled`](download_manager_core::types::error::DownloadError::cancelled)
    /// if the download was cancelled. Currently a scaffold that always succeeds
    pub fn execute_blocking(&self, id: DownloadId) -> DownloadResult<DownloadComplete> {
        let start = Instant::now();
        // Stub — actual implementation will use a blocking transport.
        Ok(DownloadComplete {
            id,
            total_bytes: 0,
            duration: start.elapsed(),
        })
    }
}

impl Default for SyncExecutor {
    fn default() -> Self {
        Self::new()
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<SyncExecutor>();
};
