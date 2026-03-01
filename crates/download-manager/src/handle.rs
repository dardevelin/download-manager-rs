use crate::cancellation::CancellationToken;
use download_manager_core::types::error::{DownloadError, DownloadResult};
use download_manager_core::types::id::DownloadId;
use download_manager_core::types::progress::DownloadProgress;
use tokio::sync::watch;

/// Result of a completed download.
///
/// Returned by [`DownloadHandle::wait`] when the download finishes
/// successfully.
#[derive(Debug)]
pub struct DownloadComplete {
    /// The unique identifier of the completed download.
    pub id: DownloadId,
    /// Total number of bytes downloaded.
    pub total_bytes: u64,
    /// Wall-clock time from start to completion.
    pub duration: std::time::Duration,
}

/// Handle for a running download.
///
/// Provides methods to observe progress, cancel the download, and await its
/// completion. Obtained from [`DownloadManager::submit`](crate::DownloadManager::submit).
pub struct DownloadHandle {
    id: DownloadId,
    cancel_token: CancellationToken,
    progress_rx: watch::Receiver<DownloadProgress>,
    result_rx: tokio::sync::oneshot::Receiver<DownloadResult<DownloadComplete>>,
}

impl std::fmt::Debug for DownloadHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DownloadHandle")
            .field("id", &self.id)
            .field("cancelled", &self.cancel_token.is_cancelled())
            .finish_non_exhaustive()
    }
}

impl DownloadHandle {
    pub(crate) fn new(
        id: DownloadId,
        cancel_token: CancellationToken,
        progress_rx: watch::Receiver<DownloadProgress>,
        result_rx: tokio::sync::oneshot::Receiver<DownloadResult<DownloadComplete>>,
    ) -> Self {
        Self {
            id,
            cancel_token,
            progress_rx,
            result_rx,
        }
    }

    /// Return the unique identifier of this download.
    pub fn id(&self) -> DownloadId {
        self.id
    }

    /// Request cancellation of this download.
    pub fn cancel(&self) {
        self.cancel_token.cancel();
    }

    /// Check whether cancellation has been requested for this download.
    pub fn is_cancelled(&self) -> bool {
        self.cancel_token.is_cancelled()
    }

    /// Returns a snapshot of the current progress.
    pub fn progress(&self) -> DownloadProgress {
        self.progress_rx.borrow().clone()
    }

    /// Wait for the download to complete and return the result.
    ///
    /// If the executor or its result sender is dropped before the download
    /// completes, this returns an [`executor_dropped`](DownloadError::executor_dropped)
    /// error — not a cancellation.
    ///
    /// # Errors
    ///
    /// Returns [`DownloadError::executor_dropped`] if the executor (or its
    /// result sender) is dropped before the download completes.
    /// Returns any error the executor itself encountered during the download.
    pub async fn wait(self) -> DownloadResult<DownloadComplete> {
        match self.result_rx.await {
            Ok(result) => result,
            Err(_) => Err(DownloadError::executor_dropped()),
        }
    }
}
