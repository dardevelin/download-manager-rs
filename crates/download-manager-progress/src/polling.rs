//! Polling-based progress reporter

use std::fmt;
use std::sync::{Arc, RwLock};

use download_manager_core::traits::progress::ProgressObserver;
use download_manager_core::types::progress::{DownloadProgress, ProgressEvent};

/// Reports progress by updating a shared snapshot that consumers can poll
pub struct PollingReporter {
    progress: Arc<RwLock<DownloadProgress>>,
}

impl fmt::Debug for PollingReporter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PollingReporter").finish_non_exhaustive()
    }
}

/// Read-only handle for polling the latest progress snapshot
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
    /// Returns a clone of the current progress snapshot
    #[must_use]
    pub fn progress(&self) -> DownloadProgress {
        self.progress
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl Clone for PollingReporter {
    fn clone(&self) -> Self {
        Self {
            progress: Arc::clone(&self.progress),
        }
    }
}

impl PollingReporter {
    /// Creates a new polling reporter seeded with the given initial snapshot,
    /// returning the reporter and a read-only [`PollingHandle`]
    ///
    /// # Examples
    ///
    /// ```
    /// use download_manager_progress::PollingReporter;
    /// use download_manager_core::types::progress::DownloadProgress;
    /// use download_manager_core::types::status::DownloadStatus;
    /// use download_manager_core::types::id::DownloadId;
    ///
    /// let initial = DownloadProgress::builder(DownloadId::from_raw(1), DownloadStatus::Queued).build();
    /// let (reporter, handle) = PollingReporter::new(initial);
    /// ```
    #[must_use]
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
        let mut guard = self
            .progress
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        apply_event(&mut guard, event);
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<PollingReporter>();
    assert_send_sync::<PollingHandle>();
};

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
        #[expect(
            clippy::match_same_arms,
            reason = "explicit arms document which events are intentionally ignored"
        )]
        ProgressEvent::ChunkCompleted { .. } | ProgressEvent::Retrying { .. } => {
            // These events do not affect the aggregate progress snapshot.
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use download_manager_core::traits::progress::ProgressObserver;
    use download_manager_core::types::error::DownloadError;
    use download_manager_core::types::id::DownloadId;
    use download_manager_core::types::progress::{DownloadProgress, ProgressEvent};
    use download_manager_core::types::status::DownloadStatus;

    use super::PollingReporter;

    fn default_progress() -> DownloadProgress {
        DownloadProgress::builder(DownloadId::from_raw(0), DownloadStatus::Queued).build()
    }

    #[test]
    fn started_updates_total_bytes() {
        let (reporter, handle) = PollingReporter::new(default_progress());

        reporter.on_event(&ProgressEvent::Started {
            id: DownloadId::from_raw(1),
            total_bytes: Some(4096),
        });

        let snap = handle.progress();
        assert_eq!(snap.id, DownloadId::from_raw(1));
        assert_eq!(snap.total_bytes, Some(4096));
    }

    #[test]
    fn bytes_received_updates_progress() {
        let (reporter, handle) = PollingReporter::new(default_progress());

        reporter.on_event(&ProgressEvent::BytesReceived {
            id: DownloadId::from_raw(1),
            bytes_downloaded: 512,
            total_bytes: Some(1024),
        });

        let snap = handle.progress();
        assert_eq!(snap.bytes_downloaded, 512);
        assert_eq!(snap.total_bytes, Some(1024));
    }

    #[test]
    fn completed_sets_status() {
        let (reporter, handle) = PollingReporter::new(default_progress());

        reporter.on_event(&ProgressEvent::Completed {
            id: DownloadId::from_raw(1),
            total_bytes: 2048,
            duration: Duration::from_secs(5),
        });

        let snap = handle.progress();
        assert_eq!(snap.status, DownloadStatus::Completed);
        assert_eq!(snap.bytes_downloaded, 2048);
        assert_eq!(snap.total_bytes, Some(2048));
        assert_eq!(snap.elapsed, Duration::from_secs(5));
    }

    #[test]
    fn failed_sets_status() {
        let (reporter, handle) = PollingReporter::new(default_progress());

        reporter.on_event(&ProgressEvent::Failed {
            id: DownloadId::from_raw(1),
            error: DownloadError::cancelled(),
        });

        let snap = handle.progress();
        assert!(matches!(snap.status, DownloadStatus::Failed(_)));
    }

    #[test]
    fn cancelled_sets_status() {
        let (reporter, handle) = PollingReporter::new(default_progress());

        reporter.on_event(&ProgressEvent::Cancelled {
            id: DownloadId::from_raw(1),
        });

        let snap = handle.progress();
        assert_eq!(snap.status, DownloadStatus::Cancelled);
    }

    #[test]
    fn cloned_handle_sees_same_state() {
        let (reporter, handle) = PollingReporter::new(default_progress());
        let handle2 = handle.clone();

        reporter.on_event(&ProgressEvent::BytesReceived {
            id: DownloadId::from_raw(1),
            bytes_downloaded: 256,
            total_bytes: Some(512),
        });

        assert_eq!(handle.progress(), handle2.progress());
    }
}
