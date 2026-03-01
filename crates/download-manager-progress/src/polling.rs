//! Polling-based progress reporter.

use std::fmt;
use std::sync::{Arc, RwLock};

use download_manager_core::traits::progress::ProgressObserver;
use download_manager_core::types::progress::{DownloadProgress, ProgressEvent};

/// Reports progress by updating a shared snapshot that consumers can poll.
pub struct PollingReporter {
    progress: Arc<RwLock<DownloadProgress>>,
}

impl fmt::Debug for PollingReporter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PollingReporter").finish_non_exhaustive()
    }
}

/// Read-only handle for polling the latest progress snapshot.
#[derive(Clone)]
pub struct PollingHandle {
    progress: Arc<RwLock<DownloadProgress>>,
}

impl fmt::Debug for PollingHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PollingHandle").finish_non_exhaustive()
    }
}

impl PollingHandle {
    /// Returns a clone of the current progress snapshot.
    pub fn progress(&self) -> DownloadProgress {
        self.progress
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}

impl PollingReporter {
    /// Creates a new polling reporter seeded with the given initial snapshot,
    /// returning the reporter and a read-only [`PollingHandle`].
    pub fn new(initial: DownloadProgress) -> (Self, PollingHandle) {
        let progress = Arc::new(RwLock::new(initial));
        let handle = PollingHandle {
            progress: Arc::clone(&progress),
        };
        (Self { progress }, handle)
    }
}

impl ProgressObserver for PollingReporter {
    fn on_event(&self, event: &ProgressEvent) {
        let mut guard = self.progress.write().unwrap_or_else(|e| e.into_inner());
        apply_event(&mut guard, event);
    }
}

fn apply_event(progress: &mut DownloadProgress, event: &ProgressEvent) {
    match event {
        ProgressEvent::Started { id, total_bytes } => {
            progress.id = *id;
            progress.total_bytes = *total_bytes;
        }
        ProgressEvent::BytesReceived {
            bytes_downloaded,
            total_bytes,
            ..
        } => {
            progress.bytes_downloaded = *bytes_downloaded;
            progress.total_bytes = *total_bytes;
        }
        ProgressEvent::Completed {
            total_bytes,
            duration,
            ..
        } => {
            progress.bytes_downloaded = *total_bytes;
            progress.total_bytes = Some(*total_bytes);
            progress.elapsed = *duration;
            progress.status = download_manager_core::types::status::DownloadStatus::Completed;
        }
        ProgressEvent::Failed { error, .. } => {
            progress.status =
                download_manager_core::types::status::DownloadStatus::Failed(error.to_string());
        }
        ProgressEvent::Cancelled { .. } => {
            progress.status = download_manager_core::types::status::DownloadStatus::Cancelled;
        }
        _ => {}
    }
}
