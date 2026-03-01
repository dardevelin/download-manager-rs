use crate::cancellation::CancellationToken;
use crate::handle::{DownloadComplete, DownloadHandle};
use download_manager_core::types::id::DownloadId;
use download_manager_core::types::progress::DownloadProgress;
use download_manager_core::types::status::DownloadStatus;
use std::time::{Duration, Instant};
use tokio::sync::{oneshot, watch};

/// Manages asynchronous download execution on a tokio runtime.
///
/// **Note:** This is currently a scaffold. The `execute` method creates the
/// handle infrastructure but does not perform an actual download. Wiring to
/// transports and writers will be added in a future phase.
#[derive(Debug)]
pub struct AsyncExecutor {
    runtime_handle: Option<tokio::runtime::Handle>,
}

impl AsyncExecutor {
    /// Create a new async executor, optionally bound to a specific runtime handle.
    pub fn new(runtime_handle: Option<tokio::runtime::Handle>) -> Self {
        Self { runtime_handle }
    }

    /// Execute a download, returning a handle for progress/cancellation.
    ///
    /// **Scaffold:** Currently completes immediately with zero bytes.
    /// A future phase will wire this to the transport/writer pipeline.
    pub fn execute(
        &self,
        id: DownloadId,
        cancel_token: CancellationToken,
    ) -> DownloadHandle {
        let initial_progress = DownloadProgress {
            id,
            status: DownloadStatus::Queued,
            bytes_downloaded: 0,
            total_bytes: None,
            speed_bytes_per_sec: 0.0,
            elapsed: Duration::ZERO,
            eta: None,
        };

        let (progress_tx, progress_rx) = watch::channel(initial_progress);
        let (result_tx, result_rx) = oneshot::channel();

        let handle = DownloadHandle::new(id, cancel_token.clone(), progress_rx, result_rx);

        let task = async move {
            let start = Instant::now();
            // The actual download loop will be implemented when we wire transports.
            // For now, immediately complete.
            drop(progress_tx);
            let _ = result_tx.send(Ok(DownloadComplete {
                id,
                total_bytes: 0,
                duration: start.elapsed(),
            }));
        };

        // Spawn on provided runtime or current.
        if let Some(rt) = &self.runtime_handle {
            rt.spawn(task);
        } else {
            tokio::spawn(task);
        }

        handle
    }
}
