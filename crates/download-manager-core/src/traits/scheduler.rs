//! Download scheduler trait.
//!
//! Implement [`DownloadScheduler`] to customise the order in which queued
//! downloads are started.  The default implementation uses priority with
//! FIFO tie-breaking.

use crate::types::id::DownloadId;
use crate::types::priority::Priority;

/// Metadata about a queued download, provided to the scheduler.
#[derive(Debug, Clone)]
pub struct QueuedDownload {
    /// Unique download identifier.
    pub id: DownloadId,
    /// Scheduling priority.
    pub priority: Priority,
    /// Epoch-millisecond timestamp when the download was enqueued.
    pub queued_at_epoch_ms: u64,
}

/// Controls the order in which queued downloads are started.
///
/// The default implementation is a priority-based scheduler that
/// breaks ties by queue order (FIFO within the same priority).
pub trait DownloadScheduler: Send + Sync {
    /// Given a slice of pending downloads, return the ID of the next one to start.
    fn next(&self, pending: &[QueuedDownload]) -> Option<DownloadId>;

    /// Notify the scheduler that a download has completed or been cancelled.
    fn notify_completed(&mut self, id: DownloadId);
}
