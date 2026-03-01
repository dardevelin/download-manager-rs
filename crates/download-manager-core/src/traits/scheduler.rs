//! Download scheduler trait.
//!
//! Implement [`DownloadScheduler`] to customise the order in which queued
//! downloads are started.  The default implementation uses priority with
//! FIFO tie-breaking.

use crate::types::id::DownloadId;
use crate::types::priority::Priority;

/// Metadata about a queued download, provided to the scheduler
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct QueuedDownload {
    /// Unique download identifier.
    pub id: DownloadId,
    /// Scheduling priority.
    pub priority: Priority,
    /// Epoch-millisecond timestamp when the download was enqueued.
    pub queued_at_epoch_ms: u64,
}

impl QueuedDownload {
    /// Creates a new queued download entry
    #[must_use]
    pub fn new(id: DownloadId, priority: Priority, queued_at_epoch_ms: u64) -> Self {
        Self {
            id,
            priority,
            queued_at_epoch_ms,
        }
    }
}

/// Controls the order in which queued downloads are started
///
/// The default implementation is a priority-based scheduler that
/// breaks ties by queue order (FIFO within the same priority)
///
/// # Examples
///
/// ```
/// use download_manager_core::traits::scheduler::{DownloadScheduler, QueuedDownload};
///
/// struct FifoScheduler {
///     queue: std::collections::VecDeque<QueuedDownload>,
/// }
///
/// impl DownloadScheduler for FifoScheduler {
///     fn next(&self, pending: &[QueuedDownload]) -> Option<download_manager_core::types::id::DownloadId> {
///         pending.first().map(|d| d.id)
///     }
///
///     fn notify_completed(&mut self, _id: download_manager_core::types::id::DownloadId) {}
/// }
/// ```
pub trait DownloadScheduler: Send + Sync {
    /// Given a slice of pending downloads, return the ID of the next one to start
    #[must_use]
    fn next(&self, pending: &[QueuedDownload]) -> Option<DownloadId>;

    /// Notify the scheduler that a download has completed or been cancelled
    fn notify_completed(&mut self, id: DownloadId);
}

// ── Send + Sync assertion ───────────────────────────────────────────

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<QueuedDownload>();
};
