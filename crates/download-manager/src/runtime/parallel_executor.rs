//! Parallel executor for multi-threaded downloads.

use crate::cancellation::CancellationToken;
use crate::handle::DownloadComplete;
use download_manager_core::types::error::{DownloadError, DownloadResult};
use download_manager_core::types::id::DownloadId;
use std::thread;
use std::time::Instant;

/// Thread-pool based parallel executor
///
/// Spawns each download on a dedicated OS thread, suitable for
/// CPU-bound or blocking I/O workloads.
///
/// **Note:** This is currently a scaffold. The `submit` method creates the
/// thread infrastructure but does not perform an actual download. Wiring to
/// transports and writers will be added in a future phase.
#[derive(Debug, Clone)]
pub struct ParallelExecutor {
    thread_count: usize,
}

impl ParallelExecutor {
    /// Create a new parallel executor with the given thread count
    #[must_use]
    pub fn new(threads: usize) -> Self {
        Self {
            thread_count: threads,
        }
    }

    /// Return the configured thread count
    #[must_use]
    pub fn thread_count(&self) -> usize {
        self.thread_count
    }

    /// Submit a download to the thread pool, returning a `JoinHandle`
    ///
    /// **Scaffold:** Currently completes immediately with zero bytes.
    /// A future phase will spawn actual blocking download tasks.
    #[must_use]
    pub fn submit(
        &self,
        id: DownloadId,
        cancel_token: CancellationToken,
    ) -> thread::JoinHandle<DownloadResult<DownloadComplete>> {
        thread::spawn(move || {
            let start = Instant::now();
            // Stub — actual implementation will spawn blocking download tasks.
            if cancel_token.is_cancelled() {
                return Err(DownloadError::cancelled());
            }
            Ok(DownloadComplete {
                id,
                total_bytes: 0,
                duration: start.elapsed(),
            })
        })
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ParallelExecutor>();
};
